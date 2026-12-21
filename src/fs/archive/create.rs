//! New archives (Compress, Shift+F1): zip, tar.gz, tar.zst or 7z, at a
//! chosen level, zip and 7z optionally with a password (AES-256). Every
//! format packs the same items in the same order, and the archive is
//! written to a temporary file that only takes its name once complete.

use anyhow::Result;
use std::fs;
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

use super::edit::EntrySource;
use super::tar_ops::TarCompression;
use crate::fs::progress::ArchiveReport;
use crate::fs::vfs::LocalVfs;
use crate::fs::walk::{WalkOptions, Walker};

/// The format of a new archive.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CompressFormat {
    #[default]
    Zip,
    TarGz,
    TarZst,
    SevenZ,
}

impl CompressFormat {
    pub const ALL: [Self; 4] = [Self::Zip, Self::TarGz, Self::TarZst, Self::SevenZ];

    /// The extension the archive name gets.
    pub fn extension(self) -> &'static str {
        match self {
            Self::Zip => ".zip",
            Self::TarGz => ".tar.gz",
            Self::TarZst => ".tar.zst",
            Self::SevenZ => ".7z",
        }
    }

    /// Whether the format can be encrypted with a password.
    pub fn takes_password(self) -> bool {
        matches!(self, Self::Zip | Self::SevenZ)
    }

    /// The next format (wrapping), or the previous one.
    pub fn step(self, forward: bool) -> Self {
        let at = Self::ALL.iter().position(|f| *f == self).unwrap_or(0);
        let len = Self::ALL.len();
        Self::ALL[if forward {
            (at + 1) % len
        } else {
            (at + len - 1) % len
        }]
    }
}

/// How hard the archive is compressed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CompressLevel {
    Fast,
    #[default]
    Normal,
    Maximum,
}

impl CompressLevel {
    pub const ALL: [Self; 3] = [Self::Fast, Self::Normal, Self::Maximum];

    pub fn label_key(self) -> &'static str {
        match self {
            Self::Fast => "compress_level_fast",
            Self::Normal => "compress_level_normal",
            Self::Maximum => "compress_level_max",
        }
    }

    /// The next level (wrapping), or the previous one.
    pub fn step(self, forward: bool) -> Self {
        let at = Self::ALL.iter().position(|l| *l == self).unwrap_or(1);
        let len = Self::ALL.len();
        Self::ALL[if forward {
            (at + 1) % len
        } else {
            (at + len - 1) % len
        }]
    }

    /// The level number of `format`'s compressor.
    fn number(self, format: CompressFormat) -> u32 {
        let [fast, normal, max] = match format {
            // Deflate and gzip 1–9, LZMA2 presets 0–9.
            CompressFormat::Zip | CompressFormat::TarGz => [1, 6, 9],
            CompressFormat::SevenZ => [1, 5, 9],
            // Zstandard 1–19 (above 19 needs far more memory).
            CompressFormat::TarZst => [1, 3, 19],
        };
        match self {
            Self::Fast => fast,
            Self::Normal => normal,
            Self::Maximum => max,
        }
    }
}

/// A password, wiped from memory when dropped and never printed.
#[derive(Clone)]
pub struct ArchivePassword(Zeroizing<String>);

impl ArchivePassword {
    /// `None` for an empty password.
    pub fn new(text: &str) -> Option<Self> {
        (!text.is_empty()).then(|| Self(Zeroizing::new(text.to_string())))
    }

    fn text(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for ArchivePassword {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ArchivePassword(…)")
    }
}

/// What the Compress dialog chose.
#[derive(Debug, Clone, Default)]
pub struct CompressOptions {
    pub format: CompressFormat,
    pub level: CompressLevel,
    /// Only for the formats that [take one](CompressFormat::takes_password).
    pub password: Option<ArchivePassword>,
}

/// Packs `sources` (files, and folders with everything below them; links
/// are stored as what they point to) into the new archive `dest`. An
/// unreadable file or folder fails the compression instead of being left
/// out, and an existing `dest` is never replaced.
pub fn create_archive(
    sources: &[PathBuf],
    dest: &Path,
    options: &CompressOptions,
    report: &mut ArchiveReport,
) -> Result<()> {
    if fs::symlink_metadata(dest).is_ok() {
        anyhow::bail!(crate::config::localization::t_fill(
            "archive_destination_exists",
            &[&dest.display().to_string()]
        ));
    }
    crate::fs::transfer::part::write_atomically(
        dest,
        |part| write(sources, (part, dest), options, report).map_err(io::Error::other),
        |from, to| fs::rename(from, to),
        crate::fs::transfer::part::discard,
    )?;
    Ok(())
}

/// Writes the archive to `part`, the temporary file of `dest`.
fn write(
    sources: &[PathBuf],
    (part, dest): (&Path, &Path),
    options: &CompressOptions,
    report: &mut ArchiveReport,
) -> Result<()> {
    let level = options.level.number(options.format);
    let password = options
        .password
        .as_ref()
        .filter(|_| options.format.takes_password());
    match options.format {
        CompressFormat::Zip => write_zip(sources, (part, dest), level, password, report),
        CompressFormat::TarGz => {
            write_tar(sources, (part, dest), TarCompression::Gzip, level, report)
        }
        CompressFormat::TarZst => {
            write_tar(sources, (part, dest), TarCompression::Zstd, level, report)
        }
        CompressFormat::SevenZ => write_7z(sources, (part, dest), level, password, report),
    }
}

/// One thing to pack: its name in the archive (`/` between folders), the
/// local path and whether it is a folder.
struct Item<'a> {
    name: String,
    path: &'a Path,
    is_dir: bool,
}

/// Calls `add` for every item of `sources` in order: each source, then
/// what lies below a folder. `out` (the archive being written, when it lies
/// inside a packed folder) is left out. Stops at a cancel.
fn each_item(
    sources: &[PathBuf],
    out: &Path,
    report: &mut ArchiveReport,
    mut add: impl FnMut(&mut ArchiveReport, Item<'_>) -> Result<()>,
) -> Result<()> {
    let cancel = report.cancel_flag();
    let cancelled = || cancel.load(std::sync::atomic::Ordering::Relaxed);
    for src in sources {
        report.ensure_running()?;
        let top = src.file_name().unwrap_or_default().to_os_string();
        let top_name = top.to_string_lossy().into_owned();
        let Some(is_dir) = packable(src, report)? else {
            continue;
        };
        add(
            report,
            Item {
                name: top_name.clone(),
                path: src,
                is_dir,
            },
        )?;
        if !is_dir {
            continue;
        }
        for item in Walker::new(&LocalVfs, src, WalkOptions::default()).with_cancel(&cancelled) {
            let item = item?;
            if item.path() == out {
                continue;
            }
            let rel = item.path().strip_prefix(src).unwrap_or(item.path());
            let name = std::iter::once(top_name.clone())
                .chain(
                    rel.components()
                        .map(|c| c.as_os_str().to_string_lossy().into_owned()),
                )
                .collect::<Vec<_>>()
                .join("/");
            let Some(is_dir) = packable(item.path(), report)? else {
                continue;
            };
            add(
                report,
                Item {
                    name,
                    path: item.path(),
                    is_dir,
                },
            )?;
        }
    }
    report.ensure_running()
}

/// Whether `path` (followed when it is a link) is a folder, `None` for a
/// pipe, socket or device: those are reported as skipped, since reading
/// one would wait forever or never end.
fn packable(path: &Path, report: &mut ArchiveReport) -> Result<Option<bool>> {
    let meta = fs::metadata(path)?;
    if meta.is_dir() || meta.is_file() {
        return Ok(Some(meta.is_dir()));
    }
    report.special(path);
    Ok(None)
}

/// Reports the file `item` as packed (folders are not counted).
fn counted(
    report: &mut ArchiveReport,
    item: &Item<'_>,
    dest: &Path,
    added: &mut usize,
    total: usize,
) {
    if !item.is_dir {
        report.entry(item.path, dest.join(&item.name), *added, total);
        *added += 1;
    }
}

fn write_zip(
    sources: &[PathBuf],
    (part, dest): (&Path, &Path),
    level: u32,
    password: Option<&ArchivePassword>,
    report: &mut ArchiveReport,
) -> Result<()> {
    use super::zip_write::options_from;
    let mut zip = zip::ZipWriter::new(fs::File::create(part)?);
    let (mut added, total) = (0, sources.len());
    each_item(sources, part, report, |report, item| {
        let meta = fs::metadata(item.path)?;
        if item.is_dir {
            zip.add_directory(&item.name, options_from(&meta))?;
            return Ok(());
        }
        let mut options = options_from(&meta).compression_level(Some(i64::from(level)));
        if let Some(password) = password {
            options = options.with_aes_encryption(zip::AesMode::Aes256, password.text());
        }
        zip.start_file(&item.name, options)?;
        io::copy(&mut fs::File::open(item.path)?, &mut zip)?;
        counted(report, &item, dest, &mut added, total);
        Ok(())
    })?;
    zip.finish()?;
    Ok(())
}

fn write_tar(
    sources: &[PathBuf],
    (part, dest): (&Path, &Path),
    compression: TarCompression,
    level: u32,
    report: &mut ArchiveReport,
) -> Result<()> {
    use super::tar_write::{Encoder, add_entry};
    let out = BufWriter::new(fs::File::create(part)?);
    let mut tar = tar::Builder::new(Encoder::with_level(compression, out, Some(level))?);
    let (mut added, total) = (0, sources.len());
    each_item(sources, part, report, |report, item| {
        let source = EntrySource::File(item.path.to_path_buf());
        add_entry(&mut tar, Path::new(&item.name), &source)?;
        counted(report, &item, dest, &mut added, total);
        Ok(())
    })?;
    tar.into_inner()?.finish()?.flush()?;
    Ok(())
}

fn write_7z(
    sources: &[PathBuf],
    (part, dest): (&Path, &Path),
    level: u32,
    password: Option<&ArchivePassword>,
    report: &mut ArchiveReport,
) -> Result<()> {
    use super::sevenz_ops::human;
    use sevenz_rust2::encoder_options::{AesEncoderOptions, Lzma2Options};
    let mut out = sevenz_rust2::ArchiveWriter::create(part).map_err(human)?;
    let mut methods = Vec::new();
    if let Some(password) = password {
        // The names are encrypted too (the writer's default).
        methods.push(AesEncoderOptions::new(password.text().into()).into());
    }
    methods.push(Lzma2Options::from_level(level).into());
    out.set_content_methods(methods);
    let (mut added, total) = (0, sources.len());
    each_item(sources, part, report, |report, item| {
        let source = EntrySource::File(item.path.to_path_buf());
        super::sevenz_write::add_entry(&mut out, Path::new(&item.name), &source)?;
        counted(report, &item, dest, &mut added, total);
        Ok(())
    })?;
    out.finish()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fs::archive::browsable_reader;
    use crate::fs::archive::format::EntryKind;

    fn sample() -> (tempfile::TempDir, Vec<PathBuf>) {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("docs");
        fs::create_dir_all(folder.join("sub")).unwrap();
        fs::write(folder.join("a.txt"), "alpha ".repeat(200)).unwrap();
        fs::write(folder.join("sub").join("b.txt"), "beta").unwrap();
        let single = dir.path().join("note.md");
        fs::write(&single, "# note").unwrap();
        (dir, vec![folder, single])
    }

    fn files(archive: &Path) -> Vec<String> {
        let reader = browsable_reader(archive).expect("Pairee reads what it writes");
        let mut names: Vec<String> = reader
            .entries(archive)
            .unwrap()
            .into_iter()
            .filter(|e| e.kind == EntryKind::File)
            .map(|e| e.name)
            .collect();
        names.sort();
        names
    }

    #[test]
    fn every_format_packs_the_same_files_at_every_level() {
        let (dir, sources) = sample();
        for format in CompressFormat::ALL {
            for level in CompressLevel::ALL {
                let dest = dir
                    .path()
                    .join(format!("out-{level:?}{}", format.extension()));
                let options = CompressOptions {
                    format,
                    level,
                    password: None,
                };
                create_archive(
                    &sources,
                    &dest,
                    &options,
                    &mut ArchiveReport::detached(false),
                )
                .unwrap_or_else(|e| panic!("{format:?} {level:?}: {e}"));
                assert_eq!(
                    files(&dest),
                    ["docs/a.txt", "docs/sub/b.txt", "note.md"],
                    "{format:?} {level:?}"
                );
            }
        }
    }

    #[test]
    fn a_password_encrypts_zip_and_7z() {
        let (dir, sources) = sample();
        for format in [CompressFormat::Zip, CompressFormat::SevenZ] {
            let dest = dir.path().join(format!("secret{}", format.extension()));
            let options = CompressOptions {
                format,
                level: CompressLevel::Fast,
                password: ArchivePassword::new("s3cret"),
            };
            create_archive(
                &sources,
                &dest,
                &options,
                &mut ArchiveReport::detached(false),
            )
            .unwrap();
            let bytes = fs::read(&dest).unwrap();
            assert!(
                !bytes.windows(6).any(|w| w == b"alpha "),
                "{format:?}: the data is not readable without the password"
            );
        }
        // The right password opens the zip.
        let zip_path = dir.path().join("secret.zip");
        let mut zip = zip::ZipArchive::new(fs::File::open(zip_path).unwrap()).unwrap();
        let index = zip.index_for_name("docs/sub/b.txt").unwrap();
        let mut text = String::new();
        io::Read::read_to_string(
            &mut zip.by_index_decrypt(index, b"s3cret").unwrap(),
            &mut text,
        )
        .unwrap();
        assert_eq!(text, "beta");
        assert_eq!(
            format!("{:?}", ArchivePassword::new("x").unwrap()),
            "ArchivePassword(…)"
        );
    }

    #[test]
    fn a_7z_opens_only_with_its_password() {
        use sevenz_rust2::{ArchiveReader, Password};
        let (dir, sources) = sample();
        let dest = dir.path().join("locked.7z");
        let options = CompressOptions {
            format: CompressFormat::SevenZ,
            level: CompressLevel::Fast,
            password: ArchivePassword::new("s3cret"),
        };
        create_archive(
            &sources,
            &dest,
            &options,
            &mut ArchiveReport::detached(false),
        )
        .unwrap();
        // The names are encrypted too: nothing lists without the password.
        for wrong in ["", "nope"] {
            let file = fs::File::open(&dest).unwrap();
            assert!(
                ArchiveReader::new(file, Password::from(wrong)).is_err(),
                "{wrong:?}"
            );
        }
        let file = fs::File::open(&dest).unwrap();
        let mut reader = ArchiveReader::new(file, Password::from("s3cret")).unwrap();
        assert_eq!(reader.read_file("docs/sub/b.txt").unwrap(), b"beta");
    }

    #[cfg(unix)]
    #[test]
    fn pipes_are_skipped_instead_of_waited_on() {
        let (dir, sources) = sample();
        let fifo = sources[0].join("pipe");
        let c_path = std::ffi::CString::new(fifo.to_string_lossy().as_bytes()).unwrap();
        // SAFETY: a valid NUL-terminated path.
        assert_eq!(unsafe { libc::mkfifo(c_path.as_ptr(), 0o600) }, 0);
        for format in CompressFormat::ALL {
            let dest = dir.path().join(format!("with-pipe{}", format.extension()));
            let options = CompressOptions {
                format,
                ..Default::default()
            };
            let mut report = ArchiveReport::detached(false);
            create_archive(&sources, &dest, &options, &mut report).unwrap();
            assert_eq!(
                files(&dest),
                ["docs/a.txt", "docs/sub/b.txt", "note.md"],
                "{format:?}"
            );
            assert_eq!(report.results().skipped_files.len(), 1, "{format:?}");
        }
    }

    #[test]
    fn an_existing_archive_is_never_replaced() {
        let (dir, sources) = sample();
        let dest = dir.path().join("taken.tar.zst");
        fs::write(&dest, "keep").unwrap();
        let options = CompressOptions {
            format: CompressFormat::TarZst,
            ..Default::default()
        };
        assert!(
            create_archive(
                &sources,
                &dest,
                &options,
                &mut ArchiveReport::detached(false)
            )
            .is_err()
        );
        assert_eq!(fs::read_to_string(&dest).unwrap(), "keep");
        assert_eq!(CompressFormat::Zip.step(false), CompressFormat::SevenZ);
        assert_eq!(CompressLevel::Maximum.step(true), CompressLevel::Fast);
    }
}
