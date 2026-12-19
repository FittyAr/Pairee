//! Zip format: reading entries (Strategy for [`ArchiveReader`]); new
//! archives are written by [`super::create`].

use anyhow::Result;
use std::fs;
use std::io::Read;
use std::path::Path;
use std::time::SystemTime;
use zip::ZipArchive;

use super::edit::{ArchiveEdit, OnAdded};
use super::format::{ArchiveReader, EntryKind, EntryMeta, Visit, Visitor, unix_time};

pub struct ZipReader;

fn open(archive: &Path) -> Result<ZipArchive<fs::File>> {
    Ok(ZipArchive::new(fs::File::open(archive)?)?)
}

/// The modification time of a zip entry: its extended timestamp (UTC
/// seconds, written by Info-ZIP and others) when it has one, its DOS time
/// otherwise, which is local time by convention.
fn entry_time<R: Read>(file: &zip::read::ZipFile<'_, R>) -> Option<SystemTime> {
    let extended = file.extra_data_fields().find_map(|field| match field {
        zip::ExtraField::ExtendedTimestamp(stamp) => stamp.mod_time(),
        _ => None,
    });
    match extended {
        Some(secs) => Some(unix_time(secs.into())),
        None => file
            .last_modified()
            .and_then(|dt| dos_time_in(dt, &chrono::Local)),
    }
}

/// The instant a DOS date and time names in the time zone `zone` (the
/// earliest one when a clock change repeats it, the hour after when it
/// skips it).
pub(super) fn dos_time_in<Tz: chrono::TimeZone>(
    dt: zip::DateTime,
    zone: &Tz,
) -> Option<SystemTime> {
    let date =
        chrono::NaiveDate::from_ymd_opt(dt.year().into(), dt.month().into(), dt.day().into())?;
    let time = date.and_hms_opt(dt.hour().into(), dt.minute().into(), dt.second().into())?;
    let local = zone.from_local_datetime(&time).earliest().or_else(|| {
        zone.from_local_datetime(&(time + chrono::TimeDelta::hours(1)))
            .earliest()
    })?;
    Some(local.into())
}

fn meta<R: Read>(file: &zip::read::ZipFile<'_, R>) -> Result<EntryMeta> {
    Ok(EntryMeta {
        name: file.name()?.into_owned(),
        // Links are stored as small files holding the target; they are
        // extracted as such, never as links.
        kind: if file.is_dir() {
            EntryKind::Dir
        } else {
            EntryKind::File
        },
        size: file.size(),
        modified: entry_time(file),
        mode: super::format::usable_mode(file.unix_mode()),
    })
}

impl ArchiveReader for ZipReader {
    fn entries(&self, archive: &Path) -> Result<Vec<EntryMeta>> {
        let mut zip = open(archive)?;
        (0..zip.len())
            .map(|i| meta(&zip.by_index_raw(i)?))
            .collect()
    }

    fn visit(&self, archive: &Path, visit: &mut Visitor) -> Result<()> {
        let mut zip = open(archive)?;
        for i in 0..zip.len() {
            let mut file = zip.by_index(i)?;
            if visit(&meta(&file)?, &mut file)? == Visit::Stop {
                break;
            }
        }
        Ok(())
    }

    fn count_hint(&self, archive: &Path) -> usize {
        open(archive).map_or(0, |zip| zip.len())
    }

    fn writable(&self) -> bool {
        true
    }

    fn rewrite(&self, archive: &Path, edit: &ArchiveEdit, on_added: &mut OnAdded) -> Result<()> {
        super::zip_write::rewrite_zip(archive, edit, on_added)
    }
}

/// Packs `sources` into the new zip `dest_archive` at the usual level, as
/// [`super::create::create_archive`] does (tests).
#[cfg(test)]
pub fn compress_zip(
    sources: Vec<std::path::PathBuf>,
    dest_archive: &Path,
    report: &mut crate::fs::progress::ArchiveReport,
) -> Result<()> {
    super::create::create_archive(
        &sources,
        dest_archive,
        &super::create::CompressOptions::default(),
        report,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fs::archive::extract_archive;
    use crate::fs::archive::test_fixtures::write_zip;
    use crate::fs::progress::ArchiveReport;

    #[test]
    fn extract_does_not_overwrite_existing_files() {
        let dir = tempfile::tempdir().unwrap();
        let archive = dir.path().join("a.zip");
        write_zip(&archive, &[("keep.txt", b"new"), ("sub/new.txt", b"hello")]);
        let dest = dir.path().join("out");
        fs::create_dir(&dest).unwrap();
        fs::write(dest.join("keep.txt"), b"original").unwrap();

        extract_archive(&archive, &dest, &mut ArchiveReport::detached(false)).unwrap();
        assert_eq!(fs::read(dest.join("keep.txt")).unwrap(), b"original");
        assert_eq!(
            fs::read(dest.join("sub").join("new.txt")).unwrap(),
            b"hello"
        );
    }

    #[test]
    fn compress_never_replaces_an_existing_archive() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("a.txt");
        fs::write(&src, b"data").unwrap();
        let dest = dir.path().join("a.zip");
        fs::write(&dest, b"precious").unwrap();

        let result = compress_zip(vec![src], &dest, &mut ArchiveReport::detached(false));
        assert!(result.is_err());
        assert_eq!(fs::read(&dest).unwrap(), b"precious");
    }

    #[test]
    fn cancelled_compress_leaves_no_archive() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("folder");
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("a.txt"), b"data").unwrap();
        let dest = dir.path().join("out.zip");

        let result = compress_zip(vec![folder], &dest, &mut ArchiveReport::detached(true));
        assert!(result.is_err());
        assert!(!dest.exists());
        assert!(!crate::fs::transfer::part::part_path(&dest).exists());
    }

    #[test]
    fn compress_into_the_packed_folder_skips_itself() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("folder");
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("a.txt"), b"data").unwrap();
        let dest = folder.join("self.zip");

        compress_zip(vec![folder], &dest, &mut ArchiveReport::detached(false)).unwrap();
        let names = crate::fs::archive::list_archive_files(&dest).unwrap();
        assert!(names.iter().all(|n| !n.contains("self.zip")), "{names:?}");
        assert!(names.iter().any(|n| n == "folder/a.txt"), "{names:?}");
    }

    #[test]
    fn extract_rejects_traversal_entries() {
        let dir = tempfile::tempdir().unwrap();
        let archive = dir.path().join("evil.zip");
        write_zip(&archive, &[("../evil.txt", b"x")]);
        let dest = dir.path().join("out");

        assert!(extract_archive(&archive, &dest, &mut ArchiveReport::detached(false)).is_err());
        assert!(!dir.path().join("evil.txt").exists());
    }

    /// QA-14: 2026-12-07 14:06:24 UTC, 11:06:24 at -03:00.
    fn qa_instant() -> SystemTime {
        unix_time(1_796_652_384)
    }

    fn minus_three() -> chrono::FixedOffset {
        chrono::FixedOffset::west_opt(3 * 3600).unwrap()
    }

    #[test]
    fn dos_times_are_local_times() {
        let dos = zip::DateTime::from_date_and_time(2026, 12, 7, 11, 6, 24).unwrap();
        assert_eq!(dos_time_in(dos, &minus_three()), Some(qa_instant()));
        let written = super::super::zip_write::zip_time_in(qa_instant(), &minus_three()).unwrap();
        assert_eq!((written.hour(), written.minute()), (11, 6));
        assert_eq!(written, dos);
    }

    /// The extended timestamp (UTC) wins over the DOS time when an entry
    /// has both; without it the DOS time is read as local time.
    #[test]
    fn entries_read_their_extended_timestamp_first() {
        use std::io::Write;
        let dir = tempfile::tempdir().unwrap();
        let archive = dir.path().join("t.zip");
        let dos = zip::DateTime::from_date_and_time(2001, 2, 3, 4, 5, 6).unwrap();
        let mut zip = zip::ZipWriter::new(fs::File::create(&archive).unwrap());
        let stamped = zip::write::FullFileOptions::default()
            .last_modified_time(dos)
            .with_extended_timestamp(Some(1_796_652_384), None, None)
            .unwrap();
        zip.start_file("stamped.txt", stamped).unwrap();
        zip.write_all(b"x").unwrap();
        let plain = zip::write::SimpleFileOptions::default().last_modified_time(dos);
        zip.start_file("plain.txt", plain).unwrap();
        zip.write_all(b"y").unwrap();
        zip.finish().unwrap();

        let entries = ZipReader.entries(&archive).unwrap();
        assert_eq!(entries[0].modified, Some(qa_instant()));
        assert_eq!(entries[1].modified, dos_time_in(dos, &chrono::Local));
    }

    /// Compressing keeps each file's time, in local time, and extracting
    /// gives it back.
    #[test]
    fn compress_and_extract_keep_file_times() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("data.json");
        fs::write(&src, b"{}").unwrap();
        crate::fs::set_modified(&src, qa_instant()).unwrap();
        let archive = dir.path().join("pack.zip");
        compress_zip(vec![src], &archive, &mut ArchiveReport::detached(false)).unwrap();

        let mut zip = open(&archive).unwrap();
        let stored = zip.by_index_raw(0).unwrap().last_modified().unwrap();
        let expected = super::super::zip_write::zip_time_in(qa_instant(), &chrono::Local);
        assert_eq!(Some(stored), expected);

        let dest = dir.path().join("out");
        fs::create_dir(&dest).unwrap();
        extract_archive(&archive, &dest, &mut ArchiveReport::detached(false)).unwrap();
        let modified = fs::metadata(dest.join("data.json"))
            .unwrap()
            .modified()
            .unwrap();
        assert_eq!(modified, qa_instant());
    }
}
