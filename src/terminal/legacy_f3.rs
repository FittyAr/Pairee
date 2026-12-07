//! `F3` with modifiers on terminals without the kitty keyboard protocol.
//!
//! xterm and the terminals that copy it (VTE, Alacritty, Konsole, foot in
//! legacy mode, Terminal.app...) send `F1`…`F4` with modifiers as
//! `CSI 1 ; <modifiers> P` … `S`. For `F3` that is `CSI 1 ; m R`, exactly
//! a cursor position report ("the cursor is on row 1, column m"):
//! `Shift+F3` is `ESC [ 1 ; 2 R`, `Alt+F3` `ESC [ 1 ; 3 R`, `Ctrl+F3`
//! `ESC [ 1 ; 5 R`. crossterm reads every such sequence as a position
//! report and keeps it for `cursor::position()`, so those keys never
//! arrived (`Ctrl+F4` … `Ctrl+F12`, `CSI 1;5S` and `CSI 15;5~` …, are not
//! ambiguous and always did).
//!
//! Pairee never asks for the cursor position, so every report it gets is
//! one of those keys. The input thread notices input that gave no event
//! and takes the queued reports out with [`drain`]: it asks for the
//! position once, with the cursor moved home for that moment (the answer,
//! `ESC [ 1 ; 1 R`, is the [`Report::Marker`]: no key reports column 1),
//! then takes reports without asking (the request goes nowhere) until the
//! marker comes, so no answer is left behind.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::io;

/// A position report taken from crossterm, as crossterm gives it:
/// 0-based column and row.
pub type Position = (u16, u16);

/// What a position report is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Report {
    /// `F3` with modifiers (`CSI 1 ; m R`, m ≥ 2).
    Key(KeyEvent),
    /// The answer to Pairee's own request (`CSI 1 ; 1 R`).
    Marker,
    /// Anything else (not a key: ignored).
    Other,
}

/// What the report at `(column, row)` is: `CSI 1 ; m R` is column `m - 1`,
/// row 0, and `m - 1` holds the modifier bits (1 Shift, 2 Alt, 4 Ctrl,
/// 8 Super, 16 Hyper, 32 Meta).
pub fn classify((column, row): Position) -> Report {
    match (column, row) {
        (0, 0) => Report::Marker,
        (bits @ 1..=63, 0) => Report::Key(KeyEvent::new(KeyCode::F(3), modifiers(bits))),
        _ => Report::Other,
    }
}

fn modifiers(bits: u16) -> KeyModifiers {
    [
        (1, KeyModifiers::SHIFT),
        (2, KeyModifiers::ALT),
        (4, KeyModifiers::CONTROL),
        (8, KeyModifiers::SUPER),
        (16, KeyModifiers::HYPER),
        (32, KeyModifiers::META),
    ]
    .into_iter()
    .filter(|(bit, _)| bits & bit != 0)
    .fold(KeyModifiers::NONE, |all, (_, m)| all | m)
}

/// Where the position reports crossterm keeps come from.
pub trait Reports {
    /// Asks the terminal for the position with the cursor home (the
    /// answer is the marker) and takes the oldest report.
    fn ask(&mut self) -> io::Result<Position>;
    /// Takes the oldest report without asking.
    fn take(&mut self) -> io::Result<Position>;
}

/// Reports taken in one [`drain`] before it gives up (keys held down are
/// a few dozen a second).
const MOST: usize = 256;

/// The `F3` keys among the reports queued before Pairee's own request, in
/// the order they were pressed. Stops at the marker, so nothing it asked
/// for is left to be read later.
pub fn drain(reports: &mut dyn Reports) -> io::Result<Vec<KeyEvent>> {
    let mut keys = Vec::new();
    let mut report = reports.ask()?;
    for _ in 0..MOST {
        match classify(report) {
            Report::Marker => return Ok(keys),
            Report::Key(key) => keys.push(key),
            Report::Other => {}
        }
        report = reports.take()?;
    }
    Ok(keys)
}

#[cfg(unix)]
pub use unix::{InputWatch, Terminal};

#[cfg(unix)]
mod unix {
    use super::{Position, Reports};
    use rustix::event::{FdSetElement, Timespec, fd_set_insert, fd_set_num_elements, select};
    use std::fs::File;
    use std::io::{self, Write};
    use std::os::fd::{AsFd, AsRawFd, BorrowedFd, OwnedFd};
    use std::time::Duration;

    /// The real terminal: requests go to standard output, answers are
    /// read by crossterm.
    pub struct Terminal {
        dev_null: File,
    }

    impl Terminal {
        pub fn new() -> io::Result<Self> {
            Ok(Self {
                dev_null: File::options().write(true).open("/dev/null")?,
            })
        }
    }

    impl Reports for Terminal {
        fn ask(&mut self) -> io::Result<Position> {
            // Held throughout, so nothing else is written in between (the
            // main loop holds it while it paints a frame).
            let stdout = io::stdout();
            let mut out = stdout.lock();
            // Save the cursor, go home, ask (crossterm writes `CSI 6n`),
            // restore: the screen and the cursor stay as they were.
            out.write_all(b"\x1b7\x1b[H")?;
            out.flush()?;
            let position = crossterm::cursor::position();
            out.write_all(b"\x1b8")?;
            out.flush()?;
            position
        }

        fn take(&mut self) -> io::Result<Position> {
            let stdout = io::stdout();
            let mut out = stdout.lock();
            out.flush()?;
            // crossterm always writes a request first: send it nowhere.
            let saved: OwnedFd = rustix::io::dup(rustix::stdio::stdout())?;
            rustix::stdio::dup2_stdout(&self.dev_null)?;
            let position = crossterm::cursor::position();
            let flushed = out.flush();
            rustix::stdio::dup2_stdout(&saved)?;
            flushed?;
            position
        }
    }

    /// Waits for input on the terminal crossterm reads: standard input
    /// when it is a terminal, else `/dev/tty` (as crossterm chooses).
    pub struct InputWatch {
        tty: Option<OwnedFd>,
    }

    impl InputWatch {
        pub fn new() -> io::Result<Self> {
            let tty = if rustix::termios::isatty(rustix::stdio::stdin()) {
                None
            } else {
                Some(File::open("/dev/tty")?.into())
            };
            Ok(Self { tty })
        }

        fn fd(&self) -> BorrowedFd<'_> {
            match &self.tty {
                Some(fd) => fd.as_fd(),
                None => rustix::stdio::stdin(),
            }
        }

        /// Whether input arrived within `timeout` (an interrupted wait
        /// counts as none). `select`, not `poll`: macOS's `poll` does not
        /// take terminals.
        pub fn wait(&self, timeout: Duration) -> bool {
            let fd = self.fd().as_raw_fd();
            let mut set = vec![FdSetElement::default(); fd_set_num_elements(1, fd + 1)];
            fd_set_insert(&mut set, fd);
            let timeout = Timespec::try_from(timeout).ok();
            // SAFETY: the only fd in the set is open while `self` lives.
            let ready = unsafe { select(fd + 1, Some(&mut set), None, None, timeout.as_ref()) };
            matches!(ready, Ok(n) if n > 0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    /// crossterm's position (0-based column, row) for the bytes
    /// `ESC [ row ; column R` a terminal sends, as crossterm parses them.
    fn report(bytes: &[u8]) -> Position {
        let text = std::str::from_utf8(bytes).unwrap();
        let body = text
            .strip_prefix("\x1b[")
            .unwrap()
            .strip_suffix('R')
            .unwrap();
        let (row, column) = body.split_once(';').unwrap();
        (
            column.parse::<u16>().unwrap() - 1,
            row.parse::<u16>().unwrap() - 1,
        )
    }

    fn key(modifiers: KeyModifiers) -> Report {
        Report::Key(KeyEvent::new(KeyCode::F(3), modifiers))
    }

    #[test]
    fn xterm_f3_with_modifiers_is_told_from_the_marker() {
        let ctrl = KeyModifiers::CONTROL;
        let shift = KeyModifiers::SHIFT;
        let alt = KeyModifiers::ALT;
        assert_eq!(classify(report(b"\x1b[1;2R")), key(shift));
        assert_eq!(classify(report(b"\x1b[1;3R")), key(alt));
        assert_eq!(classify(report(b"\x1b[1;5R")), key(ctrl));
        assert_eq!(classify(report(b"\x1b[1;6R")), key(ctrl | shift));
        assert_eq!(classify(report(b"\x1b[1;7R")), key(ctrl | alt));
        assert_eq!(classify(report(b"\x1b[1;8R")), key(ctrl | alt | shift));
        // Pairee's own request, answered with the cursor home.
        assert_eq!(classify(report(b"\x1b[1;1R")), Report::Marker);
        // A real position elsewhere is no key.
        assert_eq!(classify(report(b"\x1b[24;80R")), Report::Other);
        assert_eq!(classify(report(b"\x1b[2;2R")), Report::Other);
    }

    /// crossterm's queue of reports and the terminal behind it: a request
    /// adds the marker after the reports already queued.
    struct Fake {
        queued: VecDeque<Position>,
        asked: usize,
    }

    impl Reports for Fake {
        fn ask(&mut self) -> io::Result<Position> {
            self.asked += 1;
            self.queued.push_back((0, 0));
            self.take()
        }
        fn take(&mut self) -> io::Result<Position> {
            self.queued
                .pop_front()
                .ok_or_else(|| io::Error::from(io::ErrorKind::TimedOut))
        }
    }

    #[test]
    fn drain_takes_every_queued_key_and_leaves_no_answer_behind() {
        let mut fake = Fake {
            queued: [b"\x1b[1;2R".as_slice(), b"\x1b[5;9R", b"\x1b[1;5R"]
                .into_iter()
                .map(report)
                .collect(),
            asked: 0,
        };
        let keys = drain(&mut fake).unwrap();
        assert_eq!(
            keys,
            [
                KeyEvent::new(KeyCode::F(3), KeyModifiers::SHIFT),
                KeyEvent::new(KeyCode::F(3), KeyModifiers::CONTROL),
            ]
        );
        assert_eq!(fake.asked, 1, "one request");
        assert!(fake.queued.is_empty(), "its answer was taken too");

        // Input that was not a report: one round trip, nothing found.
        let mut fake = Fake {
            queued: VecDeque::new(),
            asked: 0,
        };
        assert!(drain(&mut fake).unwrap().is_empty());
        assert!(fake.queued.is_empty());
    }

    #[test]
    fn a_terminal_that_does_not_answer_is_an_error() {
        struct Silent;
        impl Reports for Silent {
            fn ask(&mut self) -> io::Result<Position> {
                Err(io::ErrorKind::TimedOut.into())
            }
            fn take(&mut self) -> io::Result<Position> {
                Err(io::ErrorKind::TimedOut.into())
            }
        }
        assert!(drain(&mut Silent).is_err());
    }
}
