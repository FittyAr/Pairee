//! Telling the user that a plugin failed.
//!
//! A Lua error in a plugin's code (a hook, a command, a preview, loading
//! `main.lua`) is logged in `app.log`; on its own the user would see
//! nothing. The main loop shows it in an error box, naming the plugin and
//! the first line of the error, but sparingly: at most one box per plugin
//! every [`MIN_GAP`], the same message not again for [`SAME_MESSAGE_GAP`],
//! and none when the plugin itself just told the user about an error with
//! `pairee.notify` (level `error` or `warn`).

use crate::plugin::manager::PluginRequest;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

/// Least time between two error boxes of one plugin.
const MIN_GAP: Duration = Duration::from_secs(10);
/// Least time before the same message of one plugin is shown again.
const SAME_MESSAGE_GAP: Duration = Duration::from_secs(300);
/// An error this soon after the plugin's own error notice is its own.
const SELF_REPORTED_WINDOW: Duration = Duration::from_secs(10);
/// Longest message shown (in characters); the log has the whole error.
const MAX_MESSAGE_CHARS: usize = 240;

/// When the plugin of this Lua state last notified an error or warning.
struct SelfReported(Instant);

/// Records that the plugin of `lua` told the user about a problem itself
/// (`pairee.notify` with level `level`).
pub fn note_notify(lua: &mlua::Lua, level: Option<&str>) {
    if matches!(level, Some("error" | "warn" | "warning")) {
        lua.set_app_data(SelfReported(Instant::now()));
    }
}

/// Whether the plugin of `lua` reported a problem itself a moment ago.
fn self_reported(lua: &mlua::Lua, now: Instant) -> bool {
    lua.app_data_ref::<SelfReported>()
        .is_some_and(|at| now.saturating_duration_since(at.0) < SELF_REPORTED_WINDOW)
}

/// The first line of an error, without mlua's `runtime error: ` prefix
/// and the stack traceback, cut to [`MAX_MESSAGE_CHARS`].
pub fn short_message(error: &str) -> String {
    let line = error
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or_default();
    let line = line.strip_prefix("runtime error: ").unwrap_or(line);
    match line.char_indices().nth(MAX_MESSAGE_CHARS) {
        Some((cut, _)) => format!("{}…", &line[..cut]),
        None => line.to_string(),
    }
}

/// The error boxes already shown for one plugin.
#[derive(Default)]
pub struct Alerts {
    last: Option<Instant>,
    shown: HashMap<String, Instant>,
}

impl Alerts {
    /// Whether `message` may be shown at `now`; if so it counts as shown.
    fn admit(&mut self, message: &str, now: Instant) -> bool {
        let since = |at: Instant| now.saturating_duration_since(at);
        if self.last.is_some_and(|at| since(at) < MIN_GAP)
            || self
                .shown
                .get(message)
                .is_some_and(|&at| since(at) < SAME_MESSAGE_GAP)
        {
            return false;
        }
        self.shown.retain(|_, at| since(*at) < SAME_MESSAGE_GAP);
        self.shown.insert(message.to_string(), now);
        self.last = Some(now);
        true
    }
}

/// Asks the main loop to show that `plugin` failed with `error`, unless
/// `alerts` (the plugin's own record) or the plugin's own notice says not
/// to.
pub fn alert(
    tx: &mpsc::Sender<PluginRequest>,
    lua: &mlua::Lua,
    alerts: &std::sync::Mutex<Alerts>,
    plugin: &str,
    error: &str,
) {
    let now = Instant::now();
    if self_reported(lua, now) {
        return;
    }
    let message = short_message(error);
    let mut alerts = alerts.lock().unwrap_or_else(|e| e.into_inner());
    if alerts.admit(&message, now) {
        // A full channel drops the box; the error is in the log anyway.
        let _ = tx.try_send(PluginRequest::PluginFailed {
            plugin: plugin.to_string(),
            message,
        });
    }
}

/// Asks the main loop to show that `plugin` could not be loaded.
pub fn alert_load(tx: &mpsc::Sender<PluginRequest>, plugin: &str, error: &str) {
    let _ = tx.try_send(PluginRequest::PluginFailed {
        plugin: plugin.to_string(),
        message: short_message(error),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_message_is_the_first_line_without_the_prefix() {
        let error = "runtime error: qahola/main.lua:27: attempt to index a nil value\n\
                     stack traceback:\n\t[C]: in ?";
        assert_eq!(
            short_message(error),
            "qahola/main.lua:27: attempt to index a nil value"
        );
        let long = "x".repeat(MAX_MESSAGE_CHARS + 10);
        assert_eq!(short_message(&long).chars().count(), MAX_MESSAGE_CHARS + 1);
    }

    #[test]
    fn alerts_are_spaced_and_not_repeated() {
        let mut alerts = Alerts::default();
        let t0 = Instant::now();
        assert!(alerts.admit("a", t0));
        assert!(!alerts.admit("b", t0 + Duration::from_secs(1)), "too soon");
        assert!(alerts.admit("b", t0 + MIN_GAP));
        assert!(
            !alerts.admit("a", t0 + MIN_GAP * 3),
            "the same message waits longer"
        );
        assert!(alerts.admit("a", t0 + SAME_MESSAGE_GAP + MIN_GAP));
    }

    #[test]
    fn a_plugin_that_reported_the_problem_itself_gets_no_box() {
        let lua = mlua::Lua::new();
        let now = Instant::now();
        assert!(!self_reported(&lua, now));
        note_notify(&lua, Some("info"));
        assert!(!self_reported(&lua, now));
        note_notify(&lua, Some("error"));
        assert!(self_reported(&lua, Instant::now()));
        assert!(!self_reported(&lua, Instant::now() + SELF_REPORTED_WINDOW));
    }
}
