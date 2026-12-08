//! The kitty keyboard protocol flags Pairee pushes, and when they are on
//! the terminal.
//!
//! The protocol keeps a stack of flags per screen. Pairee pushes
//! [`KEYBOARD_FLAGS`](super::key_input::KEYBOARD_FLAGS) on the alternate
//! screen; a child given the terminal (an external viewer or editor, a
//! file association, `sudo`) that enters the alternate screen itself would
//! find them there and read `q` as `CSI 113 u`. So the flags are popped
//! before the alternate screen is left and pushed again after it is
//! entered: on a handover ([`super::suspend`]), on exit and in the panic
//! hook. Like mouse capture, this is process-wide terminal state, kept
//! here because those paths have no [`super::TerminalBackend`] at hand.

use crossterm::event::{PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags};
use crossterm::execute;
use std::io;
use std::sync::atomic::{AtomicU8, Ordering};

/// Where the flags stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum State {
    /// Not used: the terminal does not speak the protocol, or Pairee gave
    /// the terminal back for good.
    Off = 0,
    /// Pushed on the terminal.
    Pushed = 1,
    /// In use, but popped while a child owns the terminal.
    Suspended = 2,
}

impl State {
    fn from_u8(value: u8) -> Self {
        match value {
            1 => Self::Pushed,
            2 => Self::Suspended,
            _ => Self::Off,
        }
    }
}

/// What a switch asks of the terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Push,
    Pop,
}

/// The switches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Switch {
    /// A child takes the terminal.
    Suspend,
    /// The TUI takes it back.
    Resume,
    /// Pairee gives the terminal back for good (exit, panic).
    Release,
}

/// The state after `switch` and the sequence to send, if any. The flags
/// are popped only when they are on the terminal and pushed again only
/// when Pairee uses them, so a terminal without the protocol never sees
/// either sequence.
fn next(state: State, switch: Switch) -> (State, Option<Step>) {
    match (state, switch) {
        (State::Pushed, Switch::Suspend) => (State::Suspended, Some(Step::Pop)),
        (State::Suspended, Switch::Resume) => (State::Pushed, Some(Step::Push)),
        (State::Pushed, Switch::Release) => (State::Off, Some(Step::Pop)),
        (State::Suspended, Switch::Release) => (State::Off, None),
        (state, _) => (state, None),
    }
}

static STATE: AtomicU8 = AtomicU8::new(State::Off as u8);

fn state() -> State {
    State::from_u8(STATE.load(Ordering::SeqCst))
}

fn set_state(state: State) {
    STATE.store(state as u8, Ordering::SeqCst);
}

fn send(step: Step) -> io::Result<()> {
    match step {
        Step::Push => execute!(
            io::stdout(),
            PushKeyboardEnhancementFlags(super::key_input::KEYBOARD_FLAGS)
        ),
        Step::Pop => execute!(io::stdout(), PopKeyboardEnhancementFlags),
    }
}

/// Pushes the flags (the terminal is on the alternate screen). Returns
/// whether the terminal took them; only then does Pairee use them.
pub fn push() -> bool {
    let pushed = send(Step::Push).is_ok();
    if pushed {
        set_state(State::Pushed);
    }
    pushed
}

/// `true` while Pairee uses the protocol (also while a child owns the
/// terminal).
pub fn is_enabled() -> bool {
    state() != State::Off
}

fn switch(switch: Switch) -> io::Result<()> {
    let (after, step) = next(state(), switch);
    let sent = step.map_or(Ok(()), send);
    // A sequence that could not be written did not reach the terminal:
    // the flags stay as they were. Teardown gives them up all the same.
    if sent.is_ok() || switch == Switch::Release {
        set_state(after);
    }
    sent
}

/// Pops the flags before a child is given the terminal; call it before
/// leaving the alternate screen.
pub fn suspend() -> io::Result<()> {
    switch(Switch::Suspend)
}

/// Pushes the flags again when the TUI takes the terminal back; call it
/// after entering the alternate screen.
pub fn resume() -> io::Result<()> {
    switch(Switch::Resume)
}

/// Best-effort pop for teardown paths (exit, panic); call it before
/// leaving the alternate screen.
pub fn release() {
    let _ = switch(Switch::Release);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// QC-03: a handover pops the flags and the return pushes them again,
    /// once each way.
    #[test]
    fn a_handover_pops_and_pushes_again() {
        let (state, step) = next(State::Pushed, Switch::Suspend);
        assert_eq!((state, step), (State::Suspended, Some(Step::Pop)));
        assert_eq!(next(state, Switch::Suspend), (State::Suspended, None));
        let (state, step) = next(state, Switch::Resume);
        assert_eq!((state, step), (State::Pushed, Some(Step::Push)));
        assert_eq!(next(state, Switch::Resume), (State::Pushed, None));
    }

    /// A terminal without the protocol never gets either sequence.
    #[test]
    fn a_terminal_without_the_protocol_gets_nothing() {
        for switch in [Switch::Suspend, Switch::Resume, Switch::Release] {
            assert_eq!(next(State::Off, switch), (State::Off, None));
        }
    }

    /// Exit pops what is on the terminal, and only that: flags already
    /// popped for a child (a panic while it runs) are not popped twice.
    #[test]
    fn release_pops_only_what_is_pushed() {
        assert_eq!(
            next(State::Pushed, Switch::Release),
            (State::Off, Some(Step::Pop))
        );
        assert_eq!(next(State::Suspended, Switch::Release), (State::Off, None));
    }

    #[test]
    fn the_state_round_trips_through_its_byte() {
        for state in [State::Off, State::Pushed, State::Suspended] {
            assert_eq!(State::from_u8(state as u8), state);
        }
    }
}
