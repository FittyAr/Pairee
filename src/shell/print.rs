//! "Print file": sends files to the default printer through the system's
//! print service — `lp` (or the older `lpr`) on Unix and macOS, the
//! "print" handler of each file's type on Windows. File names are argv
//! entries (or a single `ShellExecuteW` argument), never a shell string.

use crate::config::localization::t_fill;
use std::io;
use std::path::PathBuf;

/// Print commands tried in this order: CUPS / System V, then BSD.
#[cfg(unix)]
const PRINT_COMMANDS: [&str; 2] = ["lp", "lpr"];

/// Sends `files` (absolute paths) to the default printer and waits until
/// the print service took them. The error says why in the user's language:
/// no print command, or what the command reported.
pub fn print_files(files: &[PathBuf]) -> io::Result<()> {
    #[cfg(unix)]
    {
        print_with(files, std::env::var_os("PATH"))
    }
    #[cfg(windows)]
    {
        files.iter().try_for_each(|file| print_one(file))
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = files;
        Err(no_command())
    }
}

/// No print command is installed.
#[cfg(not(windows))]
fn no_command() -> io::Error {
    let message = crate::config::localization::t("print_no_command");
    io::Error::new(io::ErrorKind::NotFound, message)
}

/// [`print_files`] with the first print command of the folders in `path`
/// (a `PATH` value).
#[cfg(unix)]
fn print_with(files: &[PathBuf], path: Option<std::ffi::OsString>) -> io::Result<()> {
    let command = path.and_then(|path| {
        std::env::split_paths(&path)
            .flat_map(|dir| PRINT_COMMANDS.iter().map(move |name| dir.join(name)))
            .find(|candidate| candidate.is_file())
    });
    let Some(command) = command else {
        return Err(no_command());
    };
    // The paths are absolute, so none can be read as an option.
    let output = std::process::Command::new(&command)
        .args(files)
        .stdin(std::process::Stdio::null())
        .output()?;
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let reason = match stderr.trim() {
        "" => output.status.to_string(),
        text => text.to_string(),
    };
    let name = command.file_name().unwrap_or_default().to_string_lossy();
    Err(io::Error::other(t_fill("print_failed", &[&name, &reason])))
}

/// Prints `file` with the program registered for its type.
#[cfg(windows)]
fn print_one(file: &std::path::Path) -> io::Result<()> {
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE;
    /// `SE_ERR_NOASSOC`: no program is associated with the verb.
    const NO_ASSOCIATION: usize = 31;
    super::open::shell_execute(file, "print", SW_HIDE).map_err(|code| {
        let name = file.display().to_string();
        match code {
            NO_ASSOCIATION => io::Error::other(t_fill("print_no_handler", &[&name])),
            code => io::Error::other(t_fill(
                "print_failed",
                &[&name, &format!("ShellExecuteW error {code}")],
            )),
        }
    })
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::config::localization::t;
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;

    /// A fake print command in `dir` running the shell `script`.
    fn fake_command(dir: &Path, name: &str, script: &str) {
        let path = dir.join(name);
        std::fs::write(&path, format!("#!/bin/sh\n{script}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[test]
    fn without_a_print_command_it_says_so() {
        let empty = tempfile::tempdir().unwrap();
        let err =
            print_with(&[PathBuf::from("/tmp/a.txt")], Some(empty.path().into())).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
        assert_eq!(err.to_string(), t("print_no_command"));
        let err = print_with(&[PathBuf::from("/tmp/a.txt")], None).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
    }

    #[test]
    fn files_go_to_lp_as_arguments() {
        let bin = tempfile::tempdir().unwrap();
        let log = bin.path().join("args");
        let script = format!("printf '%s\\n' \"$@\" > '{}'", log.display());
        fake_command(bin.path(), "lpr", "exit 1");
        fake_command(bin.path(), "lp", &script);
        let files = [PathBuf::from("/x/a b.txt"), PathBuf::from("/x/$(c).txt")];
        print_with(&files, Some(bin.path().into())).unwrap();
        let args = std::fs::read_to_string(&log).unwrap();
        assert_eq!(args, "/x/a b.txt\n/x/$(c).txt\n");
    }

    #[test]
    fn lpr_is_used_without_lp_and_its_error_is_shown() {
        let bin = tempfile::tempdir().unwrap();
        fake_command(
            bin.path(),
            "lpr",
            "echo 'lpr: no default destination' >&2; exit 1",
        );
        let err = print_with(&[PathBuf::from("/x/a.txt")], Some(bin.path().into())).unwrap_err();
        let text = err.to_string();
        assert!(
            text.contains("lpr") && text.contains("no default destination"),
            "{text}"
        );
    }
}
