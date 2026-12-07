//! Native 7z format using `sevenz-rust2` (Strategy for [`ArchiveReader`]).

use anyhow::{Result, anyhow};
use std::path::Path;

use super::format::{ArchiveReader, EntryKind, EntryMeta, Visit, Visitor};
use crate::config::localization::{t, t_fill};

pub struct SevenZReader;

/// Why `sevenz-rust2` failed, in words: its own `Display` prints the
/// `Debug` form (`BadSignature([45, 173, ...])`).
pub(super) fn describe(error: &sevenz_rust2::Error) -> String {
    use sevenz_rust2::Error as E;
    match error {
        E::BadSignature(_) => t("archive_7z_err_signature"),
        E::UnsupportedVersion { major, minor } => {
            t_fill("archive_7z_err_version", &[&format!("{major}.{minor}")])
        }
        E::ChecksumVerificationFailed | E::NextHeaderCrcMismatch => t("archive_7z_err_checksum"),
        E::Io(e, context) if !context.is_empty() => format!("{context}: {e}"),
        E::FileOpen(e, name) if !name.is_empty() => format!("{name}: {e}"),
        E::Io(e, _) | E::FileOpen(e, _) => e.to_string(),
        E::UnsupportedCompressionMethod(method) => t_fill("archive_7z_err_method", &[method]),
        E::PasswordRequired => t("archive_7z_err_password"),
        E::MaybeBadPassword(_) => t("archive_7z_err_bad_password"),
        E::Other(message) | E::Unsupported(message) if !message.is_empty() => message.to_string(),
        E::MaxMemLimited { .. }
        | E::EntryLimitExceeded { .. }
        | E::TotalSizeLimitExceeded { .. } => t("archive_7z_err_too_large"),
        E::FileNotFound => t("archive_7z_err_not_found"),
        _ => t("archive_7z_err_damaged"),
    }
}

/// [`describe`] as an error, for `?`.
pub(super) fn human(error: sevenz_rust2::Error) -> anyhow::Error {
    anyhow!(describe(&error))
}

fn meta(entry: &sevenz_rust2::ArchiveEntry) -> EntryMeta {
    EntryMeta {
        name: entry.name().to_string(),
        kind: if entry.is_directory() {
            EntryKind::Dir
        } else {
            EntryKind::File
        },
        size: entry.size(),
        modified: entry
            .has_last_modified_date
            .then(|| entry.last_modified_date.into()),
        mode: super::format::usable_mode(
            (entry.has_windows_attributes
                && entry.windows_attributes & super::sevenz_write::UNIX_EXTENSION != 0)
                .then_some(entry.windows_attributes >> 16),
        ),
    }
}

impl ArchiveReader for SevenZReader {
    fn entries(&self, archive: &Path) -> Result<Vec<EntryMeta>> {
        let archive = sevenz_rust2::Archive::open(archive)
            .map_err(|e| anyhow!(t_fill("archive_7z_open_failed", &[&describe(&e)])))?;
        Ok(archive.files.iter().map(meta).collect())
    }

    fn visit(&self, archive: &Path, visit: &mut Visitor) -> Result<()> {
        let mut reader =
            sevenz_rust2::ArchiveReader::open(archive, sevenz_rust2::Password::empty())
                .map_err(|e| anyhow!(t_fill("archive_7z_open_failed", &[&describe(&e)])))?;
        // The callback must return a `sevenz_rust2::Error`; keep the real
        // cause here so the user sees why reading stopped.
        let mut failure: Option<anyhow::Error> = None;
        let mut stopped = false;
        let result = reader.for_each_entries(|entry, data| {
            if stopped {
                return Ok(false);
            }
            match visit(&meta(entry), data) {
                // What the visitor left unread is read to its end: the
                // checksum of a solid block covers every entry in it, so an
                // entry passed over would fail the whole block.
                Ok(Visit::Continue) => match std::io::copy(data, &mut std::io::sink()) {
                    Ok(_) => Ok(true),
                    Err(e) => Err(sevenz_rust2::Error::Io(e, "".into())),
                },
                Ok(Visit::Stop) => {
                    stopped = true;
                    Ok(false)
                }
                Err(e) => {
                    let msg = e.to_string();
                    failure = Some(e);
                    Err(sevenz_rust2::Error::Other(msg.into()))
                }
            }
        });
        if let Some(e) = failure {
            return Err(e);
        }
        result.map_err(|e| anyhow!(t_fill("archive_7z_read_failed", &[&describe(&e)])))
    }

    fn count_hint(&self, archive: &Path) -> usize {
        sevenz_rust2::Archive::open(archive).map_or(0, |a| a.files.len())
    }

    fn writable(&self) -> bool {
        true
    }

    fn rewrite(
        &self,
        archive: &Path,
        edit: &super::edit::ArchiveEdit,
        on_added: &mut super::edit::OnAdded,
    ) -> Result<()> {
        super::sevenz_write::rewrite_7z(archive, edit, on_added)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_that_is_not_7z_is_described_in_words() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("fake.7z");
        std::fs::write(&path, b"-\xad not a 7z archive at all, just some text").unwrap();
        for error in [
            SevenZReader.entries(&path).unwrap_err(),
            SevenZReader
                .visit(&path, &mut |_, _| Ok(Visit::Continue))
                .unwrap_err(),
        ] {
            let message = error.to_string();
            assert!(!message.contains("BadSignature"), "{message}");
            assert!(
                message.contains(&t("archive_7z_err_signature")),
                "{message}"
            );
        }
    }
}
