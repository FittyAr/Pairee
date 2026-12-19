use crate::app::state::ProcessEntry;
use std::path::PathBuf;

/// How a process is asked to end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndSignal {
    /// `SIGTERM` (Windows: `taskkill` without `/F`, a close request): the
    /// process may save its work and clean up first.
    Terminate,
    /// `SIGKILL` (Windows: `taskkill /F`): ends it at once.
    Kill,
}

/// Sends `signal` to process `pid`. Does not wait for it to end (see
/// [`wait_for_exit`]).
pub fn end_process(pid: u32, signal: EndSignal) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use rustix::process::Signal;
        let signal = match signal {
            EndSignal::Terminate => Signal::TERM,
            EndSignal::Kill => Signal::KILL,
        };
        rustix::process::kill_process(unix_pid(pid)?, signal)?;
        Ok(())
    }
    #[cfg(not(unix))]
    {
        let mut command = std::process::Command::new("taskkill");
        if signal == EndSignal::Kill {
            command.arg("/F");
        }
        let output = command.arg("/PID").arg(pid.to_string()).output()?;
        if output.status.success() {
            Ok(())
        } else {
            let err_msg = String::from_utf8_lossy(&output.stderr);
            Err(std::io::Error::other(format!(
                "taskkill failed: {}",
                err_msg.trim()
            )))
        }
    }
}

/// `pid` as a Unix process id (never 0, which would mean "my group").
#[cfg(unix)]
fn unix_pid(pid: u32) -> std::io::Result<rustix::process::Pid> {
    i32::try_from(pid)
        .ok()
        .and_then(rustix::process::Pid::from_raw)
        .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::InvalidInput))
}

/// `true` while process `pid` exists (one of another user included).
pub fn process_exists(pid: u32) -> bool {
    #[cfg(unix)]
    {
        let Ok(pid) = unix_pid(pid) else {
            return false;
        };
        match rustix::process::test_kill_process(pid) {
            Ok(()) => true,
            // It exists, but belongs to someone else.
            Err(e) => e == rustix::io::Errno::PERM,
        }
    }
    #[cfg(not(unix))]
    {
        std::process::Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
            .output()
            .is_ok_and(|output| {
                String::from_utf8_lossy(&output.stdout)
                    .lines()
                    .filter_map(parse_tasklist_line)
                    .any(|p| p.pid == pid)
            })
    }
}

/// Waits up to `timeout` for process `pid` to end. Returns `true` once it
/// is gone.
pub fn wait_for_exit(pid: u32, timeout: std::time::Duration) -> bool {
    let deadline = std::time::Instant::now() + timeout;
    loop {
        if !process_exists(pid) {
            return true;
        }
        if std::time::Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

/// Returns a list of running OS processes.
/// On Linux reads from /proc; on other platforms returns an empty list.
pub fn get_process_list() -> Vec<ProcessEntry> {
    #[allow(unused_mut)]
    let mut processes = Vec::new();

    #[cfg(target_os = "linux")]
    {
        if let Ok(read_dir) = std::fs::read_dir("/proc") {
            for entry in read_dir.flatten() {
                let name = entry.file_name();
                let name_str = name.to_string_lossy();
                // /proc/<pid> directories have purely numeric names
                if let Ok(pid) = name_str.parse::<u32>() {
                    let comm_path = entry.path().join("comm");
                    let proc_name = std::fs::read_to_string(&comm_path)
                        .unwrap_or_default()
                        .trim()
                        .to_string();
                    // Read VmRSS from status for memory approximation
                    let memory_kb = read_proc_memory(pid);
                    let stat = std::fs::read_to_string(entry.path().join("stat"))
                        .ok()
                        .and_then(|text| parse_proc_stat(&text));
                    processes.push(ProcessEntry {
                        pid,
                        name: if proc_name.is_empty() {
                            format!("[{}]", pid)
                        } else {
                            proc_name
                        },
                        memory_kb,
                        cpu_ticks: stat.map(|s| s.ticks),
                        kernel_thread: stat.is_some_and(|s| s.kernel_thread),
                        cpu_percent: None,
                    });
                }
            }
        }
        processes.sort_by_key(|p| p.pid);
    }

    #[cfg(target_os = "windows")]
    {
        use std::process::Command;
        if let Ok(output) = Command::new("tasklist")
            .args(["/FO", "CSV", "/NH"])
            .output()
        {
            let stdout = String::from_utf8_lossy(&output.stdout);
            processes.extend(stdout.lines().filter_map(parse_tasklist_line));
        }
        processes.sort_by_key(|p| p.pid);
    }

    processes
}

/// What the task list reads from `/proc/<pid>/stat`.
#[cfg(any(target_os = "linux", test))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProcStat {
    /// Processor time in user and kernel mode, in clock ticks.
    pub ticks: u64,
    /// The `PF_KTHREAD` flag: a kernel thread.
    pub kernel_thread: bool,
}

/// Parses `/proc/<pid>/stat`. The name, in parentheses, may itself hold
/// spaces and parentheses, so the fields are counted after its last `)`.
#[cfg(any(target_os = "linux", test))]
pub fn parse_proc_stat(text: &str) -> Option<ProcStat> {
    const PF_KTHREAD: u64 = 0x0020_0000;
    let fields: Vec<&str> = text
        .get(text.rfind(')')? + 1..)?
        .split_whitespace()
        .collect();
    // After the name: state (3), ppid (4) ... flags (9) ... utime (14), stime (15).
    let field = |n: usize| fields.get(n - 3)?.parse::<u64>().ok();
    Some(ProcStat {
        ticks: field(14)? + field(15)?,
        kernel_thread: field(9)? & PF_KTHREAD != 0,
    })
}

/// Clock ticks per second of the processor times in `/proc`.
#[cfg(target_os = "linux")]
pub fn clock_ticks_per_second() -> f32 {
    // SAFETY: `sysconf` only reads a system constant.
    let ticks = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
    if ticks > 0 { ticks as f32 } else { 100.0 }
}

#[cfg(not(target_os = "linux"))]
pub fn clock_ticks_per_second() -> f32 {
    100.0
}

#[cfg(target_os = "linux")]
fn read_proc_memory(pid: u32) -> u64 {
    let status_path = format!("/proc/{}/status", pid);
    if let Ok(content) = std::fs::read_to_string(&status_path) {
        for line in content.lines() {
            if line.starts_with("VmRSS:") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if let Some(kb_str) = parts.get(1) {
                    return kb_str.parse::<u64>().unwrap_or(0);
                }
            }
        }
    }
    0
}

#[cfg(target_os = "linux")]
fn get_process_restart_info(pid: u32) -> Option<(String, Vec<String>, Option<PathBuf>)> {
    let cmdline_bytes = std::fs::read(format!("/proc/{}/cmdline", pid)).ok()?;
    if cmdline_bytes.is_empty() {
        return None;
    }
    let mut args = Vec::new();
    let mut current = Vec::new();
    for &b in &cmdline_bytes {
        if b == 0 {
            if !current.is_empty() {
                if let Ok(s) = String::from_utf8(current.clone()) {
                    args.push(s);
                }
                current.clear();
            }
        } else {
            current.push(b);
        }
    }
    if !current.is_empty()
        && let Ok(s) = String::from_utf8(current)
    {
        args.push(s);
    }
    if args.is_empty() {
        return None;
    }
    let executable = args[0].clone();
    let remaining_args = args[1..].to_vec();
    let cwd = std::fs::read_link(format!("/proc/{}/cwd", pid)).ok();
    Some((executable, remaining_args, cwd))
}

#[cfg(target_os = "windows")]
fn get_process_restart_info(pid: u32) -> Option<(String, Vec<String>, Option<PathBuf>)> {
    use std::process::Command;
    let ps_cmd = format!(
        "Get-CimInstance Win32_Process -Filter 'ProcessId = {}' | ForEach-Object {{ $_.Path + '|' + $_.CommandLine + '|' + $_.WorkingDirectory }}",
        pid
    );
    let output = Command::new("powershell")
        .args(["-Command", &ps_cmd])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let line = stdout.trim();
    if line.is_empty() {
        return None;
    }
    let parts: Vec<&str> = line.split('|').collect();
    if parts.len() >= 2 {
        let _executable = parts[0].to_string();
        let cmd_line = parts[1].to_string();
        let cwd_str = parts.get(2).map(|s| s.to_string());

        let executable = "cmd".to_string();
        let args = vec!["/C".to_string(), cmd_line];
        let cwd = cwd_str.filter(|s| !s.trim().is_empty()).map(PathBuf::from);

        Some((executable, args, cwd))
    } else {
        None
    }
}

#[cfg(all(unix, not(target_os = "linux")))]
fn get_process_restart_info(pid: u32) -> Option<(String, Vec<String>, Option<PathBuf>)> {
    use std::process::Command;
    let output = Command::new("ps")
        .args(["-p", &pid.to_string(), "-o", "comm="])
        .output()
        .ok()?;
    if output.status.success() {
        let name = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !name.is_empty() {
            return Some((name, Vec::new(), None));
        }
    }
    None
}

/// How long a restart waits for the old process to end before giving up.
const RESTART_WAIT: std::time::Duration = std::time::Duration::from_secs(3);

/// Ends process `pid` with `signal` and starts its command line again, in
/// its folder, detached from Pairee (see [`crate::shell::spawn_detached`]):
/// it never writes over the interface and outlives Pairee. Nothing is
/// started when the process does not end in time. Returns the new PID.
pub fn restart_process(pid: u32, signal: EndSignal) -> std::io::Result<u32> {
    let info = get_process_restart_info(pid).ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "Process info not found or already terminated",
        )
    })?;

    end_process(pid, signal)?;
    if !wait_for_exit(pid, RESTART_WAIT) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            "the process is still running; it was not started again",
        ));
    }

    let mut cmd = std::process::Command::new(&info.0);
    cmd.args(&info.1);
    if let Some(cwd) = info.2 {
        cmd.current_dir(cwd);
    }
    crate::shell::spawn_detached(&mut cmd)
}

/// Refreshes the current process environment variables from the registry on Windows.
pub fn refresh_env_vars() {
    #[cfg(target_os = "windows")]
    {
        use std::process::Command;
        let cmd = "foreach ($s in 'Machine','User') { [Environment]::GetEnvironmentVariables($s).GetEnumerator() | % { \"$s`t$($_.Key)=$($_.Value)\" } }";
        if let Ok(output) = Command::new("powershell")
            .args(["-NoProfile", "-Command", cmd])
            .output()
            && output.status.success()
        {
            for (key, val) in merge_env_scopes(&String::from_utf8_lossy(&output.stdout)) {
                // SAFETY: called on the UI thread before spawning a program;
                // no other thread reads the environment at that moment.
                unsafe {
                    std::env::set_var(key, val);
                }
            }
        }
    }
}

/// The variables of `listing` (`Machine<TAB>KEY=VALUE` and `User<TAB>...`
/// lines) as Windows builds a new process environment: user values win,
/// except `Path`, which is the machine one followed by the user one.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
fn merge_env_scopes(listing: &str) -> Vec<(String, String)> {
    let mut merged: Vec<(String, String)> = Vec::new();
    for line in listing.lines() {
        let Some((scope, pair)) = line.split_once('\t') else {
            continue;
        };
        let Some((key, value)) = pair.split_once('=').filter(|(k, _)| !k.is_empty()) else {
            continue;
        };
        match merged.iter_mut().find(|(k, _)| k.eq_ignore_ascii_case(key)) {
            Some((_, existing)) if scope == "User" && key.eq_ignore_ascii_case("path") => {
                if !value.is_empty() {
                    existing.push(';');
                    existing.push_str(value);
                }
            }
            Some((_, existing)) => *existing = value.to_string(),
            None => merged.push((key.to_string(), value.to_string())),
        }
    }
    merged
}

/// A `tasklist /FO CSV /NH` row (`"name","pid","session","#","1,234 K"`).
#[cfg_attr(not(any(test, windows)), allow(dead_code))]
fn parse_tasklist_line(line: &str) -> Option<ProcessEntry> {
    let line = line.trim();
    let parts: Vec<&str> = match line
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
    {
        Some(inner) => inner.split("\",\"").collect(),
        None => line.split(',').collect(),
    };
    if parts.len() < 5 {
        return None;
    }
    let digits_only: String = parts[4].chars().filter(char::is_ascii_digit).collect();
    let pid = parts[1].parse::<u32>().unwrap_or(0);
    Some(ProcessEntry {
        pid,
        name: parts[0].to_string(),
        memory_kb: digits_only.parse::<u64>().unwrap_or(0),
        // "System Idle Process" and "System" are the kernel.
        kernel_thread: matches!(pid, 0 | 4),
        ..Default::default()
    })
}

#[cfg(test)]
mod env_tests {
    use super::parse_tasklist_line;

    #[test]
    fn tasklist_rows_parse_and_a_lone_quote_does_not_panic() {
        let row = parse_tasklist_line("\"a.exe\",\"42\",\"Console\",\"1\",\"1,234 K\"").unwrap();
        assert_eq!(
            (row.pid, row.name.as_str(), row.memory_kb),
            (42, "a.exe", 1234)
        );
        for junk in ["\"", "\"\"", "", "a,b"] {
            assert!(parse_tasklist_line(junk).is_none(), "{junk:?}");
        }
    }

    use super::merge_env_scopes;

    #[test]
    fn user_path_extends_the_machine_path() {
        let listing = "Machine\tPath=C:\\Windows\nMachine\tTEMP=C:\\T\nUser\tPATH=C:\\Tools\nUser\tTEMP=C:\\U\nbroken line\n";
        let merged = merge_env_scopes(listing);
        assert_eq!(
            merged,
            [
                ("Path".to_string(), "C:\\Windows;C:\\Tools".to_string()),
                ("TEMP".to_string(), "C:\\U".to_string()),
            ]
        );
    }
}

#[cfg(all(test, unix))]
mod signal_tests {
    use super::*;
    use std::os::unix::process::ExitStatusExt;

    /// The signal that ended a `sleep` sent `signal`.
    fn ended_by(signal: EndSignal) -> Option<i32> {
        let mut child = std::process::Command::new("sleep")
            .arg("30")
            .spawn()
            .unwrap();
        end_process(child.id(), signal).unwrap();
        child.wait().unwrap().signal()
    }

    #[test]
    fn ending_asks_first_and_forcing_kills() {
        assert_eq!(ended_by(EndSignal::Terminate), Some(15), "SIGTERM");
        assert_eq!(ended_by(EndSignal::Kill), Some(9), "SIGKILL");
    }

    #[test]
    fn pid_zero_is_refused() {
        // `kill(0, ...)` would signal Pairee's whole process group.
        assert!(end_process(0, EndSignal::Terminate).is_err());
        assert!(!process_exists(0));
    }

    /// The command line of `pid` once its `exec` has finished. `spawn`
    /// returns as soon as `execve` is past its point of no return, before
    /// the kernel has laid out the new program's arguments: until then
    /// `/proc/<pid>/cmdline` is empty.
    #[cfg(target_os = "linux")]
    fn started_cmdline(pid: u32) -> Vec<u8> {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        loop {
            let cmdline = std::fs::read(format!("/proc/{pid}/cmdline")).unwrap();
            if !cmdline.is_empty() || std::time::Instant::now() >= deadline {
                return cmdline;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_restarted_process_runs_detached_with_the_same_command() {
        let old =
            crate::shell::spawn_detached(std::process::Command::new("sleep").arg("30")).unwrap();
        assert_eq!(started_cmdline(old), b"sleep\x0030\x00");
        let new = restart_process(old, EndSignal::Terminate).unwrap();
        assert!(!process_exists(old), "the old one ended first");
        assert_eq!(started_cmdline(new), b"sleep\x0030\x00");
        let raw = rustix::process::Pid::from_raw(new as i32).unwrap();
        assert_eq!(rustix::process::getsid(Some(raw)).unwrap(), raw);
        end_process(new, EndSignal::Kill).unwrap();
        assert!(wait_for_exit(new, std::time::Duration::from_secs(5)));
    }
}

#[cfg(test)]
mod stat_tests {
    use super::*;

    #[test]
    fn stat_lines_give_the_ticks_and_the_kernel_flag() {
        // A name with spaces and a parenthesis, as `comm` allows.
        let user = "4242 (my (odd) app) S 1 4242 4242 0 -1 4194560 100 0 0 0 30 12 0 0 20 0 1";
        assert_eq!(
            parse_proc_stat(user),
            Some(ProcStat {
                ticks: 42,
                kernel_thread: false
            })
        );
        let kernel = "57 (kworker/0:1) I 2 0 0 0 -1 69238880 0 0 0 0 0 7 0 0 20 0 1";
        assert!(parse_proc_stat(kernel).unwrap().kernel_thread);
        assert_eq!(parse_proc_stat("garbage"), None);
    }
}
