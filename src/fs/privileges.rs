#[cfg(target_os = "windows")]
use anyhow::Context;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum FsOperation {
    Delete {
        path: PathBuf,
    },
    MkDir {
        path: PathBuf,
    },
    Copy {
        src: PathBuf,
        dst: PathBuf,
    },
    /// Creates the folder `dst` (and its parents) for the source folder
    /// `src`, which a copy or move of the files below it is about to fill.
    /// When this creates `dst`, it gets the mode and times of `src` once
    /// the whole batch has run, as a folder copied whole does.
    CopyDir {
        src: PathBuf,
        dst: PathBuf,
    },
    Move {
        src: PathBuf,
        dst: PathBuf,
    },
    Chmod {
        path: PathBuf,
        mode: u32,
    },
    /// Writes the entries of the folder `path` to `output` (a new file in
    /// the caller's private folder): see `fs::list::write_listing`. Not
    /// used on Windows, which lists through a PowerShell script.
    #[cfg_attr(target_os = "windows", allow(dead_code))]
    List {
        path: PathBuf,
        output: PathBuf,
    },
    /// Copies at most `limit` bytes of the regular file `path` to `output`
    /// (a new file in the caller's private folder), for the viewer. Linux
    /// and macOS only.
    #[cfg_attr(target_os = "windows", allow(dead_code))]
    ReadFile {
        path: PathBuf,
        output: PathBuf,
        limit: u64,
    },
}

#[cfg(target_os = "windows")]
pub fn is_elevated() -> bool {
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn IsUserAnAdmin() -> i32;
    }
    unsafe { IsUserAnAdmin() != 0 }
}

#[cfg(not(target_os = "windows"))]
pub fn is_elevated() -> bool {
    unsafe extern "C" {
        fn geteuid() -> u32;
    }
    unsafe { geteuid() == 0 }
}

/// The error of an elevated step that would have to ask for the sudo
/// password where no one can type it (a background panel reread): the
/// caller asks the user first, then authenticates with [`authenticate`].
#[derive(Debug)]
#[cfg_attr(target_os = "windows", allow(dead_code))]
pub struct NeedsAdminPassword;

impl std::fmt::Display for NeedsAdminPassword {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&crate::config::localization::t("admin_password_needed"))
    }
}

impl std::error::Error for NeedsAdminPassword {}

/// Whether `error` (or its cause) is [`NeedsAdminPassword`].
pub fn needs_admin_password(error: &anyhow::Error) -> bool {
    error.chain().any(|cause| cause.is::<NeedsAdminPassword>())
}

/// `sudo` as Pairee runs it. Tests point `program` at a fake.
#[cfg(not(target_os = "windows"))]
pub(crate) struct Sudo<'a> {
    pub program: &'a std::ffi::OsStr,
}

#[cfg(not(target_os = "windows"))]
impl Sudo<'static> {
    /// The system's `sudo`, found on `PATH`.
    pub(crate) fn system() -> Self {
        Self {
            program: std::ffi::OsStr::new("sudo"),
        }
    }
}

#[cfg(not(target_os = "windows"))]
impl Sudo<'_> {
    /// `sudo args`; a missing `sudo` says so in the user's language.
    fn status(&self, command: &mut Command) -> std::io::Result<std::process::ExitStatus> {
        command.status().map_err(|e| self.not_started(e))
    }

    fn not_started(&self, e: std::io::Error) -> std::io::Error {
        if e.kind() == std::io::ErrorKind::NotFound {
            std::io::Error::new(
                e.kind(),
                crate::config::localization::t("admin_sudo_missing"),
            )
        } else {
            e
        }
    }

    /// Whether sudo runs commands without asking for a password: the
    /// credentials of an earlier prompt are still cached (or the sudoers
    /// rules need none). Asks nothing and touches no terminal.
    pub(crate) fn has_credentials(&self) -> std::io::Result<bool> {
        use std::process::Stdio;
        let status = self.status(
            Command::new(self.program)
                .args(["-n", "true"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null()),
        )?;
        Ok(status.success())
    }

    /// `sudo -n args`: never asks for a password and never writes on the
    /// terminal (what the command prints is returned).
    pub(crate) fn run_quietly(
        &self,
        args: &[&std::ffi::OsStr],
    ) -> std::io::Result<std::process::Output> {
        use std::process::Stdio;
        Command::new(self.program)
            .arg("-n")
            .args(args)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| self.not_started(e))
    }

    /// Hands the terminal to `sudo sudo_args` (after printing `message`)
    /// so it can ask for the password, and takes it back afterwards: the
    /// TUI is repainted in full. Call it from the UI thread only.
    fn run_on_terminal(
        &self,
        message: &str,
        sudo_args: &[&std::ffi::OsStr],
    ) -> std::io::Result<std::process::ExitStatus> {
        use std::io::Write;
        use std::process::Stdio;

        let _ = std::io::stdout().flush();
        let suspended = crate::terminal::suspend::suspend()?;
        let mut stdout = std::io::stdout();
        let _ = writeln!(stdout, "\n{message}");
        let _ = stdout.flush();
        let status = self.status(
            Command::new(self.program)
                .args(sudo_args)
                .stdin(Stdio::inherit())
                .stdout(Stdio::inherit())
                .stderr(Stdio::inherit()),
        );
        suspended.resume()?;
        status
    }

    /// Runs `args` as root: quietly when sudo has cached credentials,
    /// otherwise on the terminal so sudo can ask for the password (only
    /// with `prompt`; without it the error is [`NeedsAdminPassword`]).
    /// sudo exits with 1 both when it refused and when the command failed:
    /// what the command left behind tells them apart (see
    /// [`HelperOutcome`]).
    fn run(&self, message: &str, args: &[&std::ffi::OsStr], prompt: bool) -> Result<SudoExit> {
        if self.has_credentials()? {
            let output = self.run_quietly(args)?;
            return Ok(SudoExit {
                success: output.status.success(),
                said: String::from_utf8_lossy(&output.stderr).trim().to_string(),
            });
        }
        if !prompt {
            return Err(NeedsAdminPassword.into());
        }
        let status = self.run_on_terminal(message, args)?;
        // What sudo said is already on the terminal.
        Ok(SudoExit {
            success: status.success(),
            said: String::new(),
        })
    }
}

/// How a `sudo` run ended.
#[cfg(not(target_os = "windows"))]
struct SudoExit {
    success: bool,
    /// Its standard error, when it ran quietly.
    said: String,
}

/// sudo did not run the helper (no password typed, the prompt timed out
/// or was cancelled, a wrong password, a user who may not use sudo):
/// nothing was done. `said` is what sudo said, if anything.
#[cfg(not(target_os = "windows"))]
fn sudo_denied(said: &str) -> anyhow::Error {
    let message = crate::config::localization::t("admin_sudo_denied");
    if said.is_empty() {
        anyhow::anyhow!(message)
    } else {
        anyhow::anyhow!("{message} {said}")
    }
}

/// Asks for the sudo password on the terminal (TUI suspended, then
/// repainted) so later elevated steps run without asking. `Ok(false)` when
/// the password was refused or the prompt cancelled; already cached
/// credentials ask nothing. Call it from the UI thread only.
#[cfg(not(target_os = "windows"))]
pub fn authenticate(message: &str) -> std::io::Result<bool> {
    let sudo = Sudo::system();
    if sudo.has_credentials()? {
        return Ok(true);
    }
    Ok(sudo
        .run_on_terminal(message, &[std::ffi::OsStr::new("-v")])?
        .success())
}

/// Whether sudo now runs commands without asking (see
/// [`Sudo::has_credentials`]); `false` when it cannot be run at all.
#[cfg(not(target_os = "windows"))]
pub fn has_sudo_credentials() -> bool {
    Sudo::system().has_credentials().unwrap_or(false)
}

/// A new temporary folder only the user can enter (0700 on Unix; the
/// user's own temp folder on Windows), removed on drop. Elevated helpers
/// read and write their files there, out of other users' reach.
pub(crate) fn private_temp_dir(prefix: &str) -> std::io::Result<tempfile::TempDir> {
    let mut builder = tempfile::Builder::new();
    builder.prefix(prefix);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(std::fs::Permissions::from_mode(0o700));
    }
    builder.tempdir()
}

pub fn run_in_elevated_helper(ops: Vec<FsOperation>) -> Result<()> {
    // The operations and the helper's result live in a private folder of
    // their own (0700 on Unix, random name): in the shared temp folder a
    // local attacker could swap the operations, or plant a link where the
    // helper — running as root — writes its result.
    let private = private_temp_dir("pairee-op-")?;
    let temp_file_path = write_operations(private.path(), &ops)?;

    let current_exe = std::env::current_exe()?;

    // The folder (with whatever the helper left in it) goes away on drop.
    run_helper_process(&current_exe, &temp_file_path)
}

/// Writes `ops` as `ops.json` in `dir` (a private folder) for the
/// elevated helper; returns the file.
pub(crate) fn write_operations(dir: &Path, ops: &[FsOperation]) -> Result<PathBuf> {
    let file = dir.join("ops.json");
    std::fs::write(&file, serde_json::to_string(ops)?)?;
    Ok(file)
}

/// Runs the elevated helper (`exe`, that is Pairee itself) on the
/// operations in `temp_file` through `sudo`: without a prompt when sudo
/// has cached credentials; otherwise on the terminal when `prompt`, else
/// failing with [`NeedsAdminPassword`].
#[cfg(not(target_os = "windows"))]
pub(crate) fn run_helper_with_sudo(
    sudo: &Sudo,
    exe: &Path,
    temp_file: &Path,
    prompt: bool,
) -> Result<()> {
    let args = [
        exe.as_os_str(),
        std::ffi::OsStr::new("--elevated-helper"),
        temp_file.as_os_str(),
    ];
    let message = crate::config::localization::t("admin_sudo_requesting");
    let exit = sudo.run(&message, &args, prompt)?;
    HelperOutcome::read(temp_file, exit.success)?.into_result(|| sudo_denied(&exit.said))
}

/// At most `limit` bytes of the file `path`, read as root by the elevated
/// helper through `sudo -n`: it never asks for the password (it runs on a
/// background job), so without cached credentials it fails with
/// [`NeedsAdminPassword`] and the caller asks the user first.
#[cfg(not(target_os = "windows"))]
// Tests read through a fake that never runs sudo.
#[cfg_attr(test, allow(dead_code))]
pub fn read_file_as_admin(path: &Path, limit: u64) -> Result<Vec<u8>> {
    let exe = std::env::current_exe()?;
    read_file_with_sudo(&Sudo::system(), &exe, path, limit)
}

/// [`read_file_as_admin`] with `sudo` running `exe` as the helper.
#[cfg(not(target_os = "windows"))]
fn read_file_with_sudo(sudo: &Sudo, exe: &Path, path: &Path, limit: u64) -> Result<Vec<u8>> {
    let private = private_temp_dir("pairee-view-")?;
    let output = private.path().join("content");
    let ops = [FsOperation::ReadFile {
        path: path.to_path_buf(),
        output: output.clone(),
        limit,
    }];
    let ops_file = write_operations(private.path(), &ops)?;
    run_helper_with_sudo(sudo, exe, &ops_file, false)?;
    let mut bytes = std::fs::read(&output)?;
    bytes.truncate(usize::try_from(limit).unwrap_or(usize::MAX));
    Ok(bytes)
}

/// A PowerShell single-quoted literal of `value`: nothing inside it is
/// evaluated. PowerShell also takes the typographic quotes U+2018 to
/// U+201B for single quotes, so they are doubled as well.
#[cfg(any(target_os = "windows", test))]
pub(crate) fn ps_literal(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('\'');
    for c in value.chars() {
        if matches!(c, '\'' | '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}') {
            out.push(c);
        }
        out.push(c);
    }
    out.push('\'');
    out
}

/// A PowerShell process that runs `script` with `values` bound to `$v0`,
/// `$v1`, ... as literals. The code goes in `-EncodedCommand`: whatever
/// follows `-Command` on a command line is code, so paths passed there as
/// "arguments" were run (and `$args` stayed empty).
#[cfg(target_os = "windows")]
pub(crate) fn powershell(script: &str, values: &[&std::ffi::OsStr]) -> Result<Command> {
    use base64::Engine as _;
    let mut code = String::new();
    for (i, value) in values.iter().enumerate() {
        let value = value
            .to_str()
            .ok_or_else(|| anyhow::anyhow!("Path is not valid Unicode: {value:?}"))?;
        code.push_str(&format!("$v{i} = {}; ", ps_literal(value)));
    }
    code.push_str(script);
    let utf16: Vec<u8> = code.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let encoded = base64::engine::general_purpose::STANDARD.encode(utf16);
    let mut command = Command::new("powershell");
    command
        .arg("-NoProfile")
        .arg("-NonInteractive")
        .arg("-EncodedCommand")
        .arg(encoded);
    Ok(command)
}

#[cfg(target_os = "windows")]
fn run_helper_process(exe: &Path, temp_file: &Path) -> Result<()> {
    // `Start-Process` joins the argument list with spaces: the path is
    // quoted for the helper's own command line.
    let status = powershell(
        "Start-Process -FilePath $v0 -ArgumentList @('--elevated-helper', ('\"' + $v1 + '\"')) -Verb RunAs -WindowStyle Hidden -Wait",
        &[exe.as_os_str(), temp_file.as_os_str()],
    )?
    .status()
    .context("Failed to run elevated helper via PowerShell")?;

    HelperOutcome::read(temp_file, status.success())?.into_result(|| {
        anyhow::anyhow!(
            "Failed to acquire Administrator privileges (UAC prompt declined or failed)"
        )
    })
}

#[cfg(not(target_os = "windows"))]
fn run_helper_process(exe: &Path, temp_file: &Path) -> Result<()> {
    run_helper_with_sudo(&Sudo::system(), exe, temp_file, true)
}

/// How the elevated helper's run ended, from the files it writes next to
/// its operations file: `.started` as soon as it runs, `.res` at the end
/// (`OK`, or the error). sudo (and UAC) report a refusal and a failed
/// operation alike, so these files are what tells them apart.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum HelperOutcome {
    /// Every operation was done.
    Done,
    /// The helper ran and an operation failed: its message.
    Failed(String),
    /// The helper started but left no result (killed, crashed): the
    /// operations may be partly done.
    NoResult,
    /// The helper never ran: administrator rights were not granted (no
    /// password typed, the prompt timed out or was cancelled, a wrong
    /// password), so nothing was done.
    NotAuthorized,
}

impl HelperOutcome {
    /// The outcome from the helper's `result` (the `.res` file, if any),
    /// whether it `started`, and whether sudo (or UAC) reported success.
    pub(crate) fn classify(result: Option<String>, started: bool, ran_ok: bool) -> Self {
        match result {
            Some(result) if result == "OK" => Self::Done,
            Some(error) => Self::Failed(error),
            None if started || ran_ok => Self::NoResult,
            None => Self::NotAuthorized,
        }
    }

    /// Reads (and removes) the helper's files next to `temp_file`;
    /// `ran_ok` is whether sudo (or UAC) reported success.
    fn read(temp_file: &Path, ran_ok: bool) -> std::io::Result<Self> {
        let started_file = temp_file.with_extension("started");
        let started = started_file.exists();
        let _ = std::fs::remove_file(&started_file);
        let res_file = temp_file.with_extension("res");
        let result = match std::fs::read_to_string(&res_file) {
            Ok(result) => {
                let _ = std::fs::remove_file(&res_file);
                Some(result)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(e),
        };
        Ok(Self::classify(result, started, ran_ok))
    }

    /// `Ok` when done; otherwise the error to show, `denied` when the
    /// rights were not granted.
    fn into_result(self, denied: impl FnOnce() -> anyhow::Error) -> Result<()> {
        use crate::config::localization::t;
        match self {
            Self::Done => Ok(()),
            Self::Failed(error) => Err(anyhow::anyhow!("{} {error}", t("admin_op_failed"))),
            Self::NoResult => Err(anyhow::anyhow!(t("admin_helper_no_result"))),
            Self::NotAuthorized => Err(denied()),
        }
    }
}

/// Fake `sudo` and helper programs for tests: shell scripts in a temp
/// folder, so no test ever runs the real `sudo`.
#[cfg(all(test, not(target_os = "windows")))]
pub(crate) mod fake {
    use std::io::Write;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};

    /// The executable shell script `name` in `dir` running `body`.
    ///
    /// A child process writes it: had this process opened it for writing,
    /// a child another test thread forks meanwhile would hold that
    /// descriptor until its `exec`, and running the script then fails with
    /// "Text file busy" (ETXTBSY).
    pub fn script(dir: &Path, name: &str, body: &str) -> PathBuf {
        let path = dir.join(name);
        let mut writer = Command::new("/bin/sh")
            .args(["-c", "cat > \"$1\" && chmod 755 \"$1\"", "sh"])
            .arg(&path)
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        let mut stdin = writer.stdin.take().unwrap();
        stdin
            .write_all(format!("#!/bin/sh\n{body}\n").as_bytes())
            .unwrap();
        drop(stdin);
        assert!(writer.wait().unwrap().success(), "writing {path:?}");
        path
    }

    /// A `sudo` that appends its arguments to `dir/sudo.log` (one line per
    /// call) and runs the command after `-n`; with `cached` false, `-n`
    /// fails as when sudo needs a password.
    pub fn sudo(dir: &Path, cached: bool) -> PathBuf {
        let log = dir.join("sudo.log");
        let body = format!(
            "echo \"$*\" >> '{}'\n\
             if [ \"$1\" = -n ]; then\n\
               {}\n\
               shift\n\
             fi\n\
             exec \"$@\"",
            log.display(),
            if cached {
                ":"
            } else {
                "echo 'sudo: a password is required' >&2; exit 1"
            },
        );
        script(dir, "sudo", &body)
    }

    /// The calls the fake `sudo` in `dir` received.
    pub fn calls(dir: &Path) -> Vec<String> {
        std::fs::read_to_string(dir.join("sudo.log"))
            .unwrap_or_default()
            .lines()
            .map(str::to_string)
            .collect()
    }

    /// A fake Pairee: as `--elevated-helper <ops>` it runs `body` (with
    /// `$OPS` the operations file and `$DIR` its folder) and reports OK.
    pub fn helper(dir: &Path, body: &str) -> PathBuf {
        let body = format!(
            "OPS=\"$2\"; DIR=$(dirname \"$2\")\n{body}\nprintf OK > \"${{OPS%.json}}.res\""
        );
        script(dir, "pairee", &body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn powershell_literals_never_evaluate() {
        assert_eq!(ps_literal("C:\\a b"), "'C:\\a b'");
        assert_eq!(ps_literal("it's"), "'it''s'");
        assert_eq!(ps_literal("x\u{2019}y"), "'x\u{2019}\u{2019}y'");
        assert_eq!(ps_literal("$(calc)"), "'$(calc)'");
    }

    /// Values reach the script as data, whatever they contain.
    #[cfg(target_os = "windows")]
    #[test]
    fn powershell_values_arrive_unchanged() {
        let value = std::ffi::OsStr::new("a'b $(exit 7) \u{2018}c");
        let status = powershell(
            "if ($v0 -ceq ('a''b $(exit 7) ' + [char]0x2018 + 'c')) { exit 0 } else { exit 3 }",
            &[value],
        )
        .unwrap()
        .status()
        .unwrap();
        assert_eq!(status.code(), Some(0));
    }

    /// QD-06: what the helper left behind tells a refusal (nothing done)
    /// from a failed operation, though sudo exits with 1 for both.
    #[test]
    fn the_helpers_files_tell_a_refusal_from_a_failure() {
        use HelperOutcome::*;
        let ok = || Some("OK".to_string());
        assert_eq!(HelperOutcome::classify(ok(), true, true), Done);
        // A helper that reported OK, whatever sudo's exit status.
        assert_eq!(HelperOutcome::classify(ok(), true, false), Done);
        let failed = HelperOutcome::classify(Some("disk on fire".into()), true, false);
        assert_eq!(failed, Failed("disk on fire".into()));
        // The prompt timed out, was cancelled or the password was wrong:
        // sudo failed and the helper never started.
        assert_eq!(HelperOutcome::classify(None, false, false), NotAuthorized);
        // Started but killed before reporting: maybe partly done.
        assert_eq!(HelperOutcome::classify(None, true, false), NoResult);
        assert_eq!(HelperOutcome::classify(None, false, true), NoResult);
    }

    /// Each outcome has its own message: a refusal says nothing was done,
    /// a failure says it ran as administrator and gives the reason.
    #[test]
    fn each_outcome_says_what_happened() {
        use crate::config::localization::t;
        let denied = || anyhow::anyhow!("denied");
        assert!(HelperOutcome::Done.into_result(denied).is_ok());
        let err = HelperOutcome::NotAuthorized
            .into_result(denied)
            .unwrap_err();
        assert_eq!(err.to_string(), "denied");
        let err = HelperOutcome::Failed("disk on fire".into())
            .into_result(denied)
            .unwrap_err()
            .to_string();
        assert_eq!(err, format!("{} disk on fire", t("admin_op_failed")));
        let err = HelperOutcome::NoResult.into_result(denied).unwrap_err();
        assert_eq!(err.to_string(), t("admin_helper_no_result"));
    }

    #[test]
    fn test_operation_serialization() {
        let ops = vec![
            FsOperation::MkDir {
                path: PathBuf::from("test/dir"),
            },
            FsOperation::Delete {
                path: PathBuf::from("test/file"),
            },
            FsOperation::Copy {
                src: PathBuf::from("test/src"),
                dst: PathBuf::from("test/dst"),
            },
        ];
        let json = serde_json::to_string(&ops).expect("serialize");
        let parsed: Vec<FsOperation> = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(parsed.len(), 3);
        match &parsed[0] {
            FsOperation::MkDir { path } => assert_eq!(path, Path::new("test/dir")),
            _ => panic!("Expected MkDir"),
        }
    }

    #[cfg(not(target_os = "windows"))]
    mod sudo {
        use super::super::*;
        use crate::config::localization::t;

        fn ops_file(dir: &Path) -> PathBuf {
            let ops = [FsOperation::MkDir {
                path: dir.join("x"),
            }];
            write_operations(dir, &ops).unwrap()
        }

        /// QA-24: without cached credentials, an elevation that may not ask
        /// (a background reread) only checks: nothing is run, no prompt.
        #[test]
        fn without_cached_credentials_nothing_is_asked() {
            let dir = tempfile::tempdir().unwrap();
            let sudo = fake::sudo(dir.path(), false);
            let helper = fake::helper(dir.path(), "touch \"$DIR/ran\"");
            let sudo = Sudo {
                program: sudo.as_os_str(),
            };
            let err =
                run_helper_with_sudo(&sudo, &helper, &ops_file(dir.path()), false).unwrap_err();
            assert!(needs_admin_password(&err), "{err:#}");
            assert_eq!(fake::calls(dir.path()), ["-n true"]);
            assert!(!dir.path().join("ran").exists());
        }

        /// QA-24: with cached credentials the helper runs through `sudo -n`,
        /// without handing the terminal over or asking again.
        #[test]
        fn cached_credentials_run_the_helper_without_asking() {
            let dir = tempfile::tempdir().unwrap();
            let sudo = fake::sudo(dir.path(), true);
            let helper = fake::helper(dir.path(), "touch \"$DIR/ran\"");
            let sudo = Sudo {
                program: sudo.as_os_str(),
            };
            let ops = ops_file(dir.path());
            run_helper_with_sudo(&sudo, &helper, &ops, true).unwrap();
            assert!(dir.path().join("ran").exists());
            let expected = format!(
                "-n {} --elevated-helper {}",
                helper.display(),
                ops.display()
            );
            assert_eq!(fake::calls(dir.path()), ["-n true".to_string(), expected]);
        }

        /// What the helper reports is the error shown.
        #[test]
        fn the_helpers_error_is_reported() {
            let dir = tempfile::tempdir().unwrap();
            let sudo = fake::sudo(dir.path(), true);
            let helper = fake::script(
                dir.path(),
                "pairee",
                "printf 'disk on fire' > \"${2%.json}.res\"; exit 1",
            );
            let sudo = Sudo {
                program: sudo.as_os_str(),
            };
            let err =
                run_helper_with_sudo(&sudo, &helper, &ops_file(dir.path()), true).unwrap_err();
            assert!(format!("{err:#}").contains("disk on fire"), "{err:#}");
        }

        /// QD-06: sudo that does not run the helper (here the cached
        /// credentials expired before it ran) says nothing was done, with
        /// what sudo said; not that the operation failed.
        #[test]
        fn a_refused_sudo_says_nothing_was_done() {
            let dir = tempfile::tempdir().unwrap();
            let sudo = fake::script(
                dir.path(),
                "sudo",
                "[ \"$2\" = true ] && exit 0\n\
                 echo 'sudo: a password is required' >&2; exit 1",
            );
            let helper = fake::helper(dir.path(), "touch \"$DIR/ran\"");
            let sudo = Sudo {
                program: sudo.as_os_str(),
            };
            let err = run_helper_with_sudo(&sudo, &helper, &ops_file(dir.path()), true)
                .unwrap_err()
                .to_string();
            assert!(!dir.path().join("ran").exists());
            assert_eq!(
                err,
                format!("{} sudo: a password is required", t("admin_sudo_denied"))
            );
        }

        /// A helper that ran and failed is reported as such, even when it
        /// left only its start mark.
        #[test]
        fn a_helper_that_ran_is_not_a_refusal() {
            let dir = tempfile::tempdir().unwrap();
            let sudo = fake::sudo(dir.path(), true);
            let helper = fake::script(dir.path(), "pairee", ": > \"${2%.json}.started\"; exit 1");
            let sudo = Sudo {
                program: sudo.as_os_str(),
            };
            let ops = ops_file(dir.path());
            let err = run_helper_with_sudo(&sudo, &helper, &ops, true).unwrap_err();
            assert_eq!(err.to_string(), t("admin_helper_no_result"));
            assert!(!ops.with_extension("started").exists(), "cleaned up");
        }

        /// The viewer's read goes through `sudo -n` and returns what the
        /// helper copied; without cached credentials nothing runs.
        #[test]
        fn a_file_is_read_through_the_helper_only_with_cached_credentials() {
            let dir = tempfile::tempdir().unwrap();
            let helper = fake::helper(dir.path(), "printf 'root only' > \"$DIR/content\"");
            let target = dir.path().join("secret.txt");

            let locked = fake::sudo(dir.path(), false);
            let sudo = Sudo {
                program: locked.as_os_str(),
            };
            let err = read_file_with_sudo(&sudo, &helper, &target, 100).unwrap_err();
            assert!(needs_admin_password(&err), "{err:#}");

            let cached = fake::sudo(dir.path(), true);
            let sudo = Sudo {
                program: cached.as_os_str(),
            };
            let bytes = read_file_with_sudo(&sudo, &helper, &target, 100).unwrap();
            assert_eq!(bytes, b"root only");
            let bytes = read_file_with_sudo(&sudo, &helper, &target, 4).unwrap();
            assert_eq!(bytes, b"root", "never more than the limit");
        }

        /// QA-24: a system without sudo says so.
        #[test]
        fn a_missing_sudo_says_so() {
            let dir = tempfile::tempdir().unwrap();
            let missing = dir.path().join("no-sudo-here");
            let sudo = Sudo {
                program: missing.as_os_str(),
            };
            let err = sudo.has_credentials().unwrap_err();
            assert_eq!(err.to_string(), t("admin_sudo_missing"));
        }
    }
}
