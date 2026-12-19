//! Short messages that report a success without stopping the user: shown
//! over a corner of the screen for a few seconds, they take no keys and
//! go away by themselves (ratatui-free; drawn by `ui::toasts`).

use std::time::{Duration, Instant};

/// How long a message stays on screen.
pub const TOAST_DURATION: Duration = Duration::from_secs(4);

/// Messages on screen at once; an older one gives way to a newer one.
const MAX_TOASTS: usize = 3;

/// One message and when it goes away.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Toast {
    pub text: String,
    pub until: Instant,
}

/// The messages on screen, oldest first.
#[derive(Debug, Default)]
pub struct Toasts {
    items: Vec<Toast>,
}

impl Toasts {
    /// Shows `text` from `now` on. The same text shown again only stays
    /// longer, it is not repeated.
    pub fn push(&mut self, text: impl Into<String>, now: Instant) {
        self.push_for(text, now, TOAST_DURATION);
    }

    /// [`Self::push`] for `duration` instead of [`TOAST_DURATION`].
    pub fn push_for(&mut self, text: impl Into<String>, now: Instant, duration: Duration) {
        let text = text.into();
        self.items.retain(|toast| toast.text != text);
        self.items.push(Toast {
            text,
            until: now + duration,
        });
        let extra = self.items.len().saturating_sub(MAX_TOASTS);
        self.items.drain(..extra);
    }

    /// Drops the messages whose time is up; `true` when one went away
    /// (the screen must be painted again).
    pub fn expire(&mut self, now: Instant) -> bool {
        let before = self.items.len();
        self.items.retain(|toast| toast.until > now);
        self.items.len() != before
    }

    /// The messages on screen, oldest first.
    pub fn items(&self) -> &[Toast] {
        &self.items
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_expire_and_never_pile_up() {
        let now = Instant::now();
        let mut toasts = Toasts::default();
        toasts.push("saved", now);
        toasts.push("saved", now);
        assert_eq!(toasts.items().len(), 1, "the same text is not repeated");
        for i in 0..5 {
            toasts.push(format!("m{i}"), now);
        }
        let texts: Vec<&str> = toasts.items().iter().map(|t| t.text.as_str()).collect();
        assert_eq!(texts, ["m2", "m3", "m4"]);
        assert!(!toasts.expire(now + TOAST_DURATION / 2));
        assert!(toasts.expire(now + TOAST_DURATION));
        assert!(toasts.is_empty());
    }
}
