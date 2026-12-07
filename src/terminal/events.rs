use crossterm::event::{self, Event as CrossEvent, KeyEvent, KeyModifiers, MouseEvent};
use std::time::Duration;
use tokio::sync::mpsc;

#[derive(Debug, Clone)]
pub enum Event {
    /// Keyboard key pressed
    Key(KeyEvent),
    /// Mouse action occurred
    Mouse(MouseEvent),
    /// Terminal window resized
    Resize(u16, u16),
    /// Modifier state changed (poll on tick)
    ModifiersChanged(crossterm::event::KeyModifiers),
    /// Bracketed-paste payload (single string, not per-character key events).
    Paste(String),
    /// Signal-requested application termination (SIGINT, SIGTERM, SIGHUP, SIGQUIT on Unix)
    Terminate,
    /// Periodic tick event for UI updates
    Tick,
}

pub struct EventHandler {
    receiver: mpsc::Receiver<Event>,
}

impl EventHandler {
    /// Starts a background thread polling Crossterm input events and returns the handler.
    pub fn new(tick_rate: Duration) -> Self {
        let (sender, receiver) = mpsc::channel(100);

        #[cfg(unix)]
        {
            let sig_sender = sender.clone();
            let _ = crate::terminal::signals::spawn_signal_listener(sig_sender);
        }

        #[cfg(windows)]
        {
            let sig_sender = sender.clone();
            crate::terminal::signals_windows::setup_windows_ctrl_handler(sig_sender);
        }

        std::thread::spawn(move || {
            InputPump {
                sender,
                last_modifiers: KeyModifiers::empty(),
                has_focus: true,
            }
            .run(tick_rate)
        });

        Self { receiver }
    }

    /// Asynchronously receives the next terminal input or tick event.
    pub async fn next(&mut self) -> Option<Event> {
        self.receiver.recv().await
    }
}

/// Input thread state: forwards Crossterm events and, on each tick, the
/// modifier keys held down (where the platform can report them).
struct InputPump {
    sender: mpsc::Sender<Event>,
    last_modifiers: KeyModifiers,
    // Only read by the Windows/Linux modifier polling.
    #[cfg_attr(not(any(windows, target_os = "linux")), allow(dead_code))]
    has_focus: bool,
}

impl InputPump {
    fn run(mut self, tick_rate: Duration) {
        use crate::terminal::suspend::child_owns_terminal;
        loop {
            // While a child (a shell command, sudo, the "press Enter"
            // prompt) owns the terminal, its input is left to it.
            if child_owns_terminal() {
                std::thread::sleep(tick_rate);
                continue;
            }
            // Poll for new input event with timeout
            let keep_going = match event::poll(tick_rate) {
                Ok(true) if child_owns_terminal() => true,
                Ok(true) => match event::read() {
                    Ok(ev) => self.forward(ev),
                    Err(e) => self.read_failed(&e),
                },
                // Timeout reached, check modifiers then send Tick event
                Ok(false) => self.tick(),
                Err(e) => {
                    self.read_failed(&e);
                    false
                }
            };
            if !keep_going {
                break;
            }
        }
    }

    /// Reading the terminal failed. A closed terminal window quits Pairee
    /// as `SIGHUP` does (which may not come: the shell sends it). Returns
    /// whether to keep reading.
    fn read_failed(&self, err: &std::io::Error) -> bool {
        if !super::is_terminal_gone(err) {
            return true;
        }
        let _ = self.sender.blocking_send(Event::Terminate);
        false
    }

    /// Forwards one Crossterm event. Returns `false` once the receiver is gone.
    fn forward(&mut self, ev: CrossEvent) -> bool {
        let event = match ev {
            CrossEvent::FocusGained => {
                self.has_focus = true;
                return true;
            }
            CrossEvent::FocusLost => {
                // A modifier released in another window never reaches us
                // (neither the poll nor a kitty release event): drop it.
                self.has_focus = false;
                self.last_modifiers = KeyModifiers::empty();
                return self
                    .sender
                    .blocking_send(Event::ModifiersChanged(self.last_modifiers))
                    .is_ok();
            }
            CrossEvent::Key(key) => Event::Key(super::key_input::normalize(key)),
            CrossEvent::Mouse(mouse) => Event::Mouse(mouse),
            CrossEvent::Resize(w, h) => Event::Resize(w, h),
            CrossEvent::Paste(text) => Event::Paste(text),
        };
        self.sender.blocking_send(event).is_ok()
    }

    /// Reports changed modifiers, then a tick. Returns `false` once the receiver is gone.
    fn tick(&mut self) -> bool {
        #[cfg(any(windows, target_os = "linux"))]
        if self.has_focus
            && let Some(current_modifiers) = held_modifiers()
            && current_modifiers != self.last_modifiers
        {
            self.last_modifiers = current_modifiers;
            let _ = self
                .sender
                .blocking_send(Event::ModifiersChanged(current_modifiers));
        }
        self.sender.blocking_send(Event::Tick).is_ok()
    }
}

/// Modifier keys currently held down (Windows: `GetAsyncKeyState`).
#[cfg(windows)]
fn held_modifiers() -> Option<KeyModifiers> {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, VK_CONTROL, VK_MENU, VK_SHIFT,
    };
    let keys = [
        (VK_CONTROL, KeyModifiers::CONTROL),
        (VK_MENU, KeyModifiers::ALT),
        (VK_SHIFT, KeyModifiers::SHIFT),
    ];
    let mut current_modifiers = KeyModifiers::empty();
    for (vk, modifier) in keys {
        // SAFETY: GetAsyncKeyState only reads the keyboard state.
        if (unsafe { GetAsyncKeyState(vk as i32) } as u16 & 0x8000) != 0 {
            current_modifiers |= modifier;
        }
    }
    Some(current_modifiers)
}

/// Modifier keys currently held down (Linux: X11 query, when available).
#[cfg(target_os = "linux")]
fn held_modifiers() -> Option<KeyModifiers> {
    super::x11_poll::get_x11_modifiers()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::text_input::TextField;
    use crossterm::event::KeyCode;

    #[test]
    fn shifted_keys_reach_the_text_boxes_as_typed() {
        let (sender, mut receiver) = mpsc::channel(16);
        let mut pump = InputPump {
            sender,
            last_modifiers: KeyModifiers::empty(),
            has_focus: true,
        };
        // A kitty-protocol terminal: Shift+h without the alternate key
        // (`CSI 104;2u`), then Shift+i and Shift+1 with it (`CSI 105:73;2u`,
        // `CSI 49:33;2u`), as crossterm decodes them.
        let shift = KeyModifiers::SHIFT;
        let none = KeyModifiers::NONE;
        for (c, modifiers) in [('h', shift), ('I', none), ('!', none), ('a', none)] {
            assert!(pump.forward(CrossEvent::Key(KeyEvent::new(KeyCode::Char(c), modifiers))));
        }
        let mut field = TextField::default();
        while let Ok(Event::Key(key)) = receiver.try_recv() {
            assert!(field.handle_key(&key).consumed(), "{key:?}");
        }
        assert_eq!(field.text(), "HI!a");
    }
}
