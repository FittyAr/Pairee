//! Remote sessions nothing shows any more: an SSH session stays open while
//! a panel or tab shows its connection; once none does and it has had no
//! traffic for [`IDLE_CLOSE`], it is closed (it opens again, without
//! asking, if an undo or another remembered use needs it). Transfers and
//! commands still running on it count as traffic and keep it open.

use super::AppState;
use std::collections::HashSet;
use std::time::Duration;

/// How long an SSH session no panel shows stays open: long enough for a
/// quick trip back (a history step, a tab closed by mistake), short enough
/// not to leave logins open on the server.
pub const IDLE_CLOSE: Duration = Duration::from_secs(30);

/// How often the sessions are checked.
const CHECK_EVERY: Duration = Duration::from_secs(5);

impl AppState {
    /// Whether a panel or tab shows the connection with
    /// [`crate::fs::remote::RemoteConn::id`] `id`.
    pub fn shows_connection(&self, id: usize) -> bool {
        self.panels
            .all_tabs()
            .any(|(_, tab)| tab.panel.source.remote().is_some_and(|c| c.id() == id))
    }

    /// The SSH clients panels and tabs show.
    fn shown_ssh_clients(&self) -> HashSet<usize> {
        self.panels
            .all_tabs()
            .filter_map(|(_, tab)| tab.panel.source.remote()?.ssh_id())
            .collect()
    }

    /// Closes the SSH sessions no panel or tab shows that were idle for
    /// [`IDLE_CLOSE`] (checked every few seconds; never blocks).
    pub fn poll_idle_sessions(&mut self) {
        let now = std::time::Instant::now();
        if self
            .idle_sessions_checked
            .is_some_and(|at| now.duration_since(at) < CHECK_EVERY)
        {
            return;
        }
        self.idle_sessions_checked = Some(now);
        let closed = crate::fs::ssh::close_idle(&self.shown_ssh_clients(), IDLE_CLOSE);
        if closed > 0 {
            log::debug!("Closed {closed} idle SSH session(s)");
        }
    }
}
