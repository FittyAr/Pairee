//! Listing a folder the user cannot read, through an elevated helper:
//! on Windows a static PowerShell script run with UAC (it gets the folder
//! as a parameter, never as code); elsewhere Pairee itself, run with
//! `sudo` as `--elevated-helper` (nothing else needs to be installed).

use crate::fs::entry::FileEntry;
use anyhow::Result;
use std::path::Path;
use std::time::{Duration, SystemTime};

/// Writes `body` as `name` in a new private temporary folder (0700 on
/// Unix) and returns both: the elevated helper runs exactly this script.
/// A fixed script in the shared temp folder could be planted beforehand by
/// another user and would then run as root / Administrator.
#[cfg(any(target_os = "windows", test))]
fn private_script(name: &str, body: &str) -> Result<(tempfile::TempDir, std::path::PathBuf)> {
    let dir = crate::fs::privileges::private_temp_dir("pairee-admin-")?;
    let script = dir.path().join(name);
    std::fs::write(&script, body)
        .map_err(|e| anyhow::anyhow!("Failed to write admin-listing script: {}", e))?;
    Ok((dir, script))
}

/// One entry of the helper's output: `name|size|<kind>|<time>` with
/// `fields` fields after the name (a name may itself hold `|`). Bytes, not
/// text: a Unix name need not be UTF-8.
fn split_line(line: &[u8], fields: usize) -> Option<(&[u8], Vec<&[u8]>)> {
    let mut parts: Vec<&[u8]> = line.rsplitn(fields + 1, |&b| b == b'|').collect();
    if parts.len() != fields + 1 {
        return None;
    }
    let name = parts.pop()?;
    parts.reverse();
    Some((name, parts))
}

/// A numeric field of the helper's output (`default` when unreadable).
fn number<T: std::str::FromStr + Default>(field: &[u8]) -> T {
    std::str::from_utf8(field)
        .ok()
        .and_then(|text| text.trim().parse().ok())
        .unwrap_or_default()
}

#[cfg(target_os = "windows")]
pub(super) fn read_directory_as_admin(path: &Path) -> Result<Vec<FileEntry>> {
    // Static script: the folder and the output file arrive as parameters.
    let script_body = r#"param(
    [Parameter(Mandatory = $true, Position = 0)]
    [string] $Path,
    [Parameter(Mandatory = $true, Position = 1)]
    [string] $OutputFile
)

$ErrorActionPreference = 'Stop'
$utf8NoBom = New-Object System.Text.UTF8Encoding($false)
$writer = New-Object System.IO.StreamWriter($OutputFile, $false, $utf8NoBom)

try {
    Get-ChildItem -LiteralPath $Path -Force -ErrorAction Stop | ForEach-Object {
        $name = $_.Name
        $length = $_.Length
        $mode = $_.Mode
        $ticks = $_.LastWriteTime.Ticks
        $writer.WriteLine(("{0}|{1}|{2}|{3}" -f $name, $length, $mode, $ticks))
    }
} finally {
    $writer.Close()
}
"#;
    let (private, script) = private_script("ListDirectory.ps1", script_body)?;
    let temp_file = private.path().join("listing.txt");
    // A folder ending in `\` would escape the closing quote of its argument
    // on the helper's command line: `C:\` is passed as `C:\.`.
    let mut listed = path.as_os_str().to_owned();
    if listed.to_string_lossy().ends_with('\\') {
        listed.push(".");
    }
    // `Start-Process` joins the arguments with spaces: each path is quoted
    // for the helper's command line, and `-File` passes them as plain text.
    let status = crate::fs::privileges::powershell(
        "Start-Process powershell -ArgumentList @('-NoProfile','-ExecutionPolicy','Bypass','-File',('\"' + $v0 + '\"'),'-Path',('\"' + $v1 + '\"'),'-OutputFile',('\"' + $v2 + '\"')) -Verb RunAs -WindowStyle Hidden -Wait",
        &[script.as_os_str(), &listed, temp_file.as_os_str()],
    )?
    .status()?;

    if !(status.success() && temp_file.exists()) {
        anyhow::bail!("Failed to read directory as admin")
    }
    let content = std::fs::read_to_string(&temp_file)?;
    let mut entries = Vec::new();
    for line in content.lines() {
        let Some((name, fields)) = split_line(line.as_bytes(), 3) else {
            continue;
        };
        let name = String::from_utf8_lossy(name);
        let size: u64 = number(fields[0]);
        let mode = String::from_utf8_lossy(fields[1]);
        let ticks: i64 = number(fields[2]);
        // .NET ticks (100 ns since 0001-01-01) to Unix time.
        let unix_ticks = ticks - 621_355_968_000_000_000i64;
        let modified = (ticks > 0 && unix_ticks > 0).then(|| {
            SystemTime::UNIX_EPOCH + Duration::from_secs((unix_ticks / 10_000_000) as u64)
        });
        entries.push(FileEntry {
            name: name.to_string(),
            path: path.join(&*name),
            size,
            is_dir: mode.contains('d') || mode.contains('D'),
            is_symlink: mode.contains('l') || mode.contains('L'),
            modified,
            ..Default::default()
        });
    }
    Ok(entries)
}

/// Lists `path` as root: Pairee's own elevated helper writes the entries
/// to a file of a private folder, through `sudo -n` (cached credentials:
/// nothing is asked, nothing is written on the terminal). Runs on a
/// background job, so it never asks for the password: without cached
/// credentials it fails with
/// [`NeedsAdminPassword`](crate::fs::privileges::NeedsAdminPassword) and
/// the panel asks the user.
#[cfg(not(target_os = "windows"))]
pub(super) fn read_directory_as_admin(path: &Path) -> Result<Vec<FileEntry>> {
    let exe = std::env::current_exe()?;
    read_with_sudo(&crate::fs::privileges::Sudo::system(), &exe, path)
}

/// [`read_directory_as_admin`] with `sudo` running `exe` as the helper.
#[cfg(not(target_os = "windows"))]
fn read_with_sudo(
    sudo: &crate::fs::privileges::Sudo,
    exe: &Path,
    path: &Path,
) -> Result<Vec<FileEntry>> {
    use crate::fs::privileges::{FsOperation, private_temp_dir, write_operations};
    let private = private_temp_dir("pairee-admin-")?;
    let listing = private.path().join("listing.txt");
    let ops = [FsOperation::List {
        path: path.to_path_buf(),
        output: listing.clone(),
    }];
    let ops_file = write_operations(private.path(), &ops)?;
    crate::fs::privileges::run_helper_with_sudo(sudo, exe, &ops_file, false)?;
    Ok(parse_listing(path, &std::fs::read(&listing)?))
}

/// The entries of the helper's listing of `dir`.
#[cfg(not(target_os = "windows"))]
fn parse_listing(dir: &Path, listing: &[u8]) -> Vec<FileEntry> {
    use std::os::unix::ffi::OsStrExt;
    let mut entries = Vec::new();
    for line in listing.split(|&b| b == b'\n') {
        let Some((name, fields)) = split_line(line, 4) else {
            continue;
        };
        let mtime: u64 = number(fields[3]);
        let os_name = std::ffi::OsStr::from_bytes(name);
        entries.push(FileEntry {
            name: os_name.to_string_lossy().into_owned(),
            path: dir.join(os_name),
            size: number(fields[0]),
            is_dir: fields[1] == b"1",
            is_symlink: fields[2] == b"1",
            modified: (mtime > 0).then(|| SystemTime::UNIX_EPOCH + Duration::from_secs(mtime)),
            ..Default::default()
        });
    }
    entries
}

/// The elevated helper's side: writes the entries of `dir` to `output`,
/// one `name|size|is_dir|is_symlink|mtime` line each, as a local panel
/// sees them (a link shows what it points to). `output` must not exist
/// and must not be a link: the helper runs as root. Names go out as the
/// raw bytes the filesystem has; a name with a line break cannot be told
/// apart in the output and is left out.
#[cfg(unix)]
pub(crate) fn write_listing(dir: &Path, output: &Path) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::OpenOptionsExt;
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o644)
        .custom_flags(libc::O_NOFOLLOW)
        .open(output)?;
    let mut out = std::io::BufWriter::new(file);
    for entry in std::fs::read_dir(dir)? {
        let Ok(entry) = entry else {
            continue;
        };
        let name = entry.file_name();
        let name = name.as_bytes();
        if name.contains(&b'\n') || name.contains(&b'\r') {
            continue;
        }
        let Ok(link) = entry.metadata() else {
            continue;
        };
        let is_symlink = link.file_type().is_symlink();
        let meta = if is_symlink {
            std::fs::metadata(entry.path()).unwrap_or(link)
        } else {
            link
        };
        let mtime = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_secs());
        out.write_all(name)?;
        writeln!(
            out,
            "|{}|{}|{}|{}",
            meta.len(),
            u8::from(meta.is_dir()),
            u8::from(is_symlink),
            mtime
        )?;
    }
    out.flush()
}

/// Windows lists through its own script (see above).
#[cfg(not(unix))]
pub(crate) fn write_listing(_dir: &Path, _output: &Path) -> std::io::Result<()> {
    Err(std::io::ErrorKind::Unsupported.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_may_hold_the_separator() {
        let (name, fields) = split_line(b"a|b.txt|12|0|0|99", 4).unwrap();
        assert_eq!(name, b"a|b.txt");
        assert_eq!(fields, [&b"12"[..], b"0", b"0", b"99"]);
        assert!(split_line(b"short|1", 4).is_none());
    }

    /// A name that is not UTF-8 survives the split, byte for byte.
    #[test]
    fn names_may_be_arbitrary_bytes() {
        let (name, fields) = split_line(b"caf\xe9|3|0|0|7", 4).unwrap();
        assert_eq!(name, b"caf\xe9");
        assert_eq!(number::<u64>(fields[0]), 3);
        assert_eq!(number::<u64>(b"x"), 0);
    }

    #[test]
    fn scripts_live_in_a_private_folder() {
        let (dir, script) = private_script("s.py", "print(1)").unwrap();
        assert!(script.starts_with(dir.path()));
        assert_eq!(std::fs::read_to_string(&script).unwrap(), "print(1)");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(dir.path()).unwrap().permissions().mode();
            assert_eq!(mode & 0o077, 0, "{mode:o}");
        }
    }

    /// QA-24: the helper lists with Pairee itself (no `python3`): files,
    /// folders, links (as what they point to) and names that are not
    /// UTF-8 come back as they are; a name with a line break is left out.
    /// APFS refuses names that are not UTF-8 ("Illegal byte sequence"), so
    /// on macOS the odd name is a valid UTF-8 one.
    #[cfg(unix)]
    #[test]
    fn the_helpers_listing_round_trips() {
        use std::os::unix::ffi::OsStrExt;
        #[cfg(not(target_os = "macos"))]
        const ODD: &[u8] = b"caf\xe9|x";
        #[cfg(target_os = "macos")]
        const ODD: &[u8] = "café|x".as_bytes();
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("root-only");
        std::fs::create_dir(&root).unwrap();
        std::fs::write(root.join("secret.txt"), b"abc").unwrap();
        std::fs::create_dir(root.join("sub")).unwrap();
        std::os::unix::fs::symlink(root.join("sub"), root.join("link")).unwrap();
        std::fs::write(root.join(std::ffi::OsStr::from_bytes(ODD)), b"").unwrap();
        std::fs::write(root.join("two\nlines"), b"").unwrap();
        let output = dir.path().join("listing.txt");
        write_listing(&root, &output).unwrap();
        let mut entries = parse_listing(&root, &std::fs::read(&output).unwrap());
        entries.sort_by(|a, b| a.path.cmp(&b.path));
        let seen: Vec<_> = entries
            .iter()
            .map(|e| (e.path.clone(), e.size, e.is_dir, e.is_symlink))
            .collect();
        let odd = root.join(std::ffi::OsStr::from_bytes(ODD));
        let link_size = std::fs::metadata(root.join("sub")).unwrap().len();
        assert_eq!(
            seen,
            [
                (odd, 0, false, false),
                (root.join("link"), link_size, true, true),
                (root.join("secret.txt"), 3, false, false),
                (root.join("sub"), link_size, true, false),
            ]
        );
        assert!(entries[2].modified.is_some());
        // Root never writes through a file (or link) planted beforehand.
        assert!(write_listing(&root, &output).is_err());
    }

    /// QA-24: in the background the listing runs through `sudo -n`; when
    /// sudo needs the password it asks nothing and says so.
    #[cfg(not(target_os = "windows"))]
    #[test]
    fn listing_as_admin_uses_cached_credentials_or_says_it_needs_them() {
        use crate::fs::privileges::{Sudo, fake, needs_admin_password};
        let dir = tempfile::tempdir().unwrap();
        let helper = fake::helper(
            dir.path(),
            "printf 'secret.txt|3|0|0|7\\n' > \"$DIR/listing.txt\"",
        );
        let target = Path::new("/srv/root-only");

        let sudo = fake::sudo(dir.path(), true);
        let sudo = Sudo {
            program: sudo.as_os_str(),
        };
        let entries = read_with_sudo(&sudo, &helper, target).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].path, target.join("secret.txt"));
        assert_eq!(entries[0].size, 3);
        let calls = fake::calls(dir.path());
        assert!(calls.iter().all(|c| c.starts_with("-n ")), "{calls:?}");

        let sudo = fake::sudo(dir.path(), false);
        let sudo = Sudo {
            program: sudo.as_os_str(),
        };
        let err = read_with_sudo(&sudo, &helper, target).unwrap_err();
        assert!(needs_admin_password(&err), "{err:#}");
    }
}
