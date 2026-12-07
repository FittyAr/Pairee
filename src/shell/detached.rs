//! Programs started on their own, away from Pairee's terminal (a restarted
//! process, a graphical program opened with a file association).

use std::io;
use std::process::{Command, Stdio};

/// Starts `command` detached from Pairee: stdin, stdout and stderr are
/// null, so it can neither write over the interface nor read the keys;
/// on Unix it runs in a session of its own (`setsid`), so closing Pairee's
/// terminal does not end it; on Windows it gets no console. A thread waits
/// for it, so it is never left a zombie. Returns its PID.
pub fn spawn_detached(command: &mut Command) -> io::Result<u32> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // SAFETY: the hook runs in the forked child before exec and only
        // makes one raw syscall (`setsid`), which is async-signal-safe.
        unsafe {
            command.pre_exec(|| {
                rustix::process::setsid()?;
                Ok(())
            });
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        command.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }
    let mut child = command.spawn()?;
    let pid = child.id();
    let waiter = std::thread::Builder::new()
        .name("pairee-detached-wait".to_string())
        .spawn(move || {
            let _ = child.wait();
        });
    if let Err(e) = waiter {
        log::warn!("Cannot wait for process {pid}: {e}");
    }
    Ok(pid)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::app::sys_helpers::{EndSignal, end_process, wait_for_exit};
    use std::time::Duration;

    #[test]
    fn a_detached_program_has_its_own_session_and_is_reaped() {
        let pid = spawn_detached(Command::new("sleep").arg("30")).unwrap();
        let raw = rustix::process::Pid::from_raw(pid as i32).unwrap();
        // `setsid` runs before exec: the session is the child's own.
        assert_eq!(rustix::process::getsid(Some(raw)).unwrap(), raw);
        end_process(pid, EndSignal::Terminate).unwrap();
        // Gone, not a zombie: the waiter thread reaped it.
        assert!(wait_for_exit(pid, Duration::from_secs(5)));
    }
}
