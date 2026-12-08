//! Hands the terminal to a child process (a shell command, an external
//! program, `sudo`) and takes it back afterwards.
//!
//! A handover is counted: the first [`suspend`] leaves raw mode and the
//! alternate screen (popping the kitty keyboard flags first, see
//! [`super::keyboard`]), the last [`Suspended`] to go away (resumed or dropped,
//! on an error path too) enters them again. Handovers that overlap — two
//! at once, or one inside another — therefore leave the terminal exactly
//! as the TUI had it, never with one side undone (crossterm keeps its own
//! record of raw mode, so an unpaired "enter raw mode" is silently a
//! no-op). Once the TUI has the terminal back, [`take_repaint`] says the
//! whole screen must be painted again: the alternate screen comes back
//! empty, whatever ratatui remembers.

use super::{keyboard, mouse};
use crossterm::cursor::Show;
use crossterm::event::{
    DisableBracketedPaste, DisableFocusChange, EnableBracketedPaste, EnableFocusChange,
};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use std::io;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

/// Set while a child owns the terminal.
static SUSPENDED: AtomicBool = AtomicBool::new(false);

/// Set when the TUI took the terminal back and has not repainted yet.
static REPAINT: AtomicBool = AtomicBool::new(false);

/// The handovers of the real terminal.
static TERMINAL: Mutex<Handover<Crossterm>> = Mutex::new(Handover::new(Crossterm));

/// `true` while a child process owns the terminal. Ctrl+C (and Ctrl+backslash /
/// Ctrl+Break) then interrupts the child, which shares the foreground
/// process group / console: the signal handlers must not end Pairee too.
pub fn child_owns_terminal() -> bool {
    SUSPENDED.load(Ordering::SeqCst)
}

/// Whether the terminal came back from a child since the last call: the
/// next frame must clear the screen and paint everything.
pub fn take_repaint() -> bool {
    REPAINT.swap(false, Ordering::SeqCst)
}

/// The terminal modes a handover releases and restores.
trait Modes {
    /// Gives the terminal to a child; returns whether the mouse was
    /// captured. Every step runs even when one fails.
    fn release(&mut self) -> io::Result<bool>;
    /// Takes the terminal back, capturing the mouse again if `mouse`.
    fn restore(&mut self, mouse: bool) -> io::Result<()>;
}

/// The real terminal, through crossterm.
struct Crossterm;

impl Modes for Crossterm {
    /// Leaves raw mode and the alternate screen, and releases mouse capture
    /// so the child does not receive mouse escape sequences.
    fn release(&mut self) -> io::Result<bool> {
        SUSPENDED.store(true, Ordering::SeqCst);
        let mouse = mouse::is_captured();
        let released = mouse::set_capture(false);
        // Terminal-wide modes: the child would read `ESC[200~` around pastes
        // and `ESC[I` / `ESC[O` on focus changes (best effort: some consoles
        // do not support them).
        let _ = execute!(io::stdout(), DisableBracketedPaste, DisableFocusChange);
        // The kitty keyboard flags live on the alternate screen's stack: a
        // child entering it (`less`, `vim`) would find them and get every
        // key as an escape code. Popped before the screen is left.
        let keys = keyboard::suspend();
        let raw = disable_raw_mode();
        let screen = execute!(io::stdout(), LeaveAlternateScreen, Show);
        released.and(keys).and(raw).and(screen)?;
        Ok(mouse)
    }

    /// Re-enters raw mode and the alternate screen, pushes the keyboard
    /// flags again, and captures the mouse again if it was captured before.
    fn restore(&mut self, mouse: bool) -> io::Result<()> {
        SUSPENDED.store(false, Ordering::SeqCst);
        let raw = enable_raw_mode();
        let screen = execute!(io::stdout(), EnterAlternateScreen);
        // After entering the alternate screen, as at start-up.
        let keys = keyboard::resume();
        let _ = execute!(io::stdout(), EnableBracketedPaste, EnableFocusChange);
        let captured = mouse::set_capture(mouse);
        REPAINT.store(true, Ordering::SeqCst);
        raw.and(screen).and(keys).and(captured)
    }
}

/// How many children hold the terminal, and what to restore once none does.
struct Handover<M> {
    depth: usize,
    mouse: bool,
    modes: M,
}

impl<M: Modes> Handover<M> {
    const fn new(modes: M) -> Self {
        Self {
            depth: 0,
            mouse: false,
            modes,
        }
    }

    /// One more holder; the first releases the terminal. A release that
    /// failed is undone and counts no holder.
    fn enter(&mut self) -> io::Result<()> {
        if self.depth == 0 {
            match self.modes.release() {
                Ok(mouse) => self.mouse = mouse,
                Err(e) => {
                    let _ = self.modes.restore(self.mouse);
                    return Err(e);
                }
            }
        }
        self.depth += 1;
        Ok(())
    }

    /// One holder less; the last restores the terminal.
    fn leave(&mut self) -> io::Result<()> {
        match self.depth {
            // Nothing to give back.
            0 => Ok(()),
            1 => {
                self.depth = 0;
                self.modes.restore(self.mouse)
            }
            _ => {
                self.depth -= 1;
                Ok(())
            }
        }
    }
}

/// The child's hold on the terminal. [`Suspended::resume`] (or dropping
/// it, e.g. when an error returns early) gives it back to the TUI.
#[must_use = "dropping it gives the terminal back at once"]
pub struct Suspended(Hold<'static, Crossterm>);

/// Leaves raw mode and the alternate screen and releases the mouse,
/// unless an earlier [`Suspended`] still holds the terminal.
pub fn suspend() -> io::Result<Suspended> {
    Hold::take(&TERMINAL).map(Suspended)
}

impl Suspended {
    /// Gives the terminal back to the TUI (raw mode, alternate screen and
    /// mouse capture as they were), once no other child holds it. The
    /// next frame repaints the whole screen.
    pub fn resume(self) -> io::Result<()> {
        self.0.give_back()
    }
}

/// One hold on a [`Handover`]; given back when dropped.
struct Hold<'a, M: Modes> {
    handover: &'a Mutex<Handover<M>>,
    given_back: bool,
}

impl<'a, M: Modes> Hold<'a, M> {
    fn take(handover: &'a Mutex<Handover<M>>) -> io::Result<Self> {
        lock(handover).enter()?;
        Ok(Self {
            handover,
            given_back: false,
        })
    }

    fn give_back(mut self) -> io::Result<()> {
        self.given_back = true;
        lock(self.handover).leave()
    }
}

impl<M: Modes> Drop for Hold<'_, M> {
    fn drop(&mut self) {
        if !self.given_back {
            let _ = lock(self.handover).leave();
        }
    }
}

fn lock<M>(handover: &Mutex<Handover<M>>) -> std::sync::MutexGuard<'_, Handover<M>> {
    // A panic while holding the lock leaves the count as it was: go on.
    handover.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Counts the switches instead of making them.
    #[derive(Default)]
    struct Counter {
        released: usize,
        restored: usize,
        fail_release: bool,
        /// The mouse capture last restored.
        mouse: bool,
    }

    impl Modes for Counter {
        fn release(&mut self) -> io::Result<bool> {
            self.released += 1;
            if self.fail_release {
                return Err(io::Error::other("no terminal"));
            }
            Ok(true)
        }
        fn restore(&mut self, mouse: bool) -> io::Result<()> {
            self.mouse = mouse;
            self.restored += 1;
            Ok(())
        }
    }

    fn counter() -> Mutex<Handover<Counter>> {
        Mutex::new(Handover::new(Counter::default()))
    }

    fn counts(handover: &Mutex<Handover<Counter>>) -> (usize, usize, usize) {
        let h = lock(handover);
        (h.modes.released, h.modes.restored, h.depth)
    }

    /// QA-26: two handovers that overlap (a sudo started while another ran)
    /// switch the terminal once each way: the first out, the last back.
    #[test]
    fn overlapping_handovers_switch_once_each_way() {
        let terminal = counter();
        let first = Hold::take(&terminal).unwrap();
        let second = Hold::take(&terminal).unwrap();
        assert_eq!(counts(&terminal), (1, 0, 2));
        first.give_back().unwrap();
        assert_eq!(counts(&terminal), (1, 0, 1), "the other child still runs");
        second.give_back().unwrap();
        assert_eq!(counts(&terminal), (1, 1, 0));
        assert!(lock(&terminal).modes.mouse, "the mouse is captured again");
        // A later handover switches again.
        Hold::take(&terminal).unwrap().give_back().unwrap();
        assert_eq!(counts(&terminal), (2, 2, 0));
    }

    /// A hold dropped without being given back (an error returned early,
    /// a panic) still gives the terminal back.
    #[test]
    fn a_dropped_hold_gives_the_terminal_back() {
        let terminal = counter();
        let run = || -> io::Result<()> {
            let _hold = Hold::take(&terminal)?;
            Err(io::Error::other("sudo is not installed"))
        };
        assert!(run().is_err());
        assert_eq!(counts(&terminal), (1, 1, 0));
    }

    /// A release that fails is undone and leaves nothing to give back.
    #[test]
    fn a_failed_release_is_undone() {
        let terminal = counter();
        lock(&terminal).modes.fail_release = true;
        assert!(Hold::take(&terminal).is_err());
        assert_eq!(counts(&terminal), (1, 1, 0));
        lock(&terminal).modes.fail_release = false;
        Hold::take(&terminal).unwrap().give_back().unwrap();
        assert_eq!(counts(&terminal), (2, 2, 0));
    }

    /// An extra leave switches nothing and never drives the count below
    /// zero (which would skip the restore of the next handover).
    #[test]
    fn an_unpaired_leave_is_harmless() {
        let terminal = counter();
        lock(&terminal).leave().unwrap();
        assert_eq!(counts(&terminal), (0, 0, 0));
        let hold = Hold::take(&terminal).unwrap();
        assert_eq!(counts(&terminal), (1, 0, 1));
        hold.give_back().unwrap();
        assert_eq!(counts(&terminal), (1, 1, 0));
    }
}
