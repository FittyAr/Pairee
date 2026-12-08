pub mod backend;
pub mod events;
pub mod key_input;
pub mod keyboard;
pub mod keys;
// Only Unix terminals need it (Windows gets key events from the console).
#[cfg(unix)]
pub mod legacy_f3;
pub mod mouse;
pub mod panic_hook;
pub mod pty;
pub mod pty_cmd;
pub mod pty_control;
#[cfg(unix)]
pub mod signals;
#[cfg(windows)]
pub mod signals_windows;
pub mod standalone;
pub mod suspend;
pub mod vt;
#[cfg(target_os = "linux")]
pub mod x11_poll;

pub use backend::TerminalBackend;
pub use events::{Event, EventHandler};

/// Pairee saved what it keeps and restored the terminal: on Windows, a
/// console close, logoff or shutdown held until now may end the process.
pub fn cleanup_finished() {
    #[cfg(windows)]
    signals_windows::cleanup_finished();
}

/// `true` when `err` says the terminal is gone: its window was closed (the
/// pseudo-terminal answers `EIO` / `ENXIO`) or the other end of a pipe
/// closed. Pairee then quits as on `SIGHUP`, quietly: it is not a failure.
pub fn is_terminal_gone(err: &std::io::Error) -> bool {
    use std::io::ErrorKind;
    if matches!(
        err.kind(),
        ErrorKind::BrokenPipe | ErrorKind::UnexpectedEof | ErrorKind::NotConnected
    ) {
        return true;
    }
    #[cfg(unix)]
    {
        use rustix::io::Errno;
        let code = err.raw_os_error();
        code == Some(Errno::IO.raw_os_error()) || code == Some(Errno::NXIO.raw_os_error())
    }
    #[cfg(not(unix))]
    {
        // ERROR_NO_DATA: "The pipe is being closed."
        err.raw_os_error() == Some(232)
    }
}

/// [`is_terminal_gone`] for any I/O error in the chain of `err`.
pub fn lost_terminal(err: &anyhow::Error) -> bool {
    err.chain()
        .filter_map(|cause| cause.downcast_ref::<std::io::Error>())
        .any(is_terminal_gone)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    #[test]
    fn a_closed_terminal_is_told_from_other_errors() {
        assert!(is_terminal_gone(&io::Error::from(
            io::ErrorKind::BrokenPipe
        )));
        #[cfg(unix)]
        {
            assert!(is_terminal_gone(&io::Error::from_raw_os_error(5)), "EIO");
            let wrapped = anyhow::Error::new(io::Error::from_raw_os_error(5)).context("draw");
            assert!(lost_terminal(&wrapped));
        }
        assert!(!is_terminal_gone(&io::Error::from(
            io::ErrorKind::PermissionDenied
        )));
        assert!(!lost_terminal(&anyhow::anyhow!("config broken")));
    }
}
