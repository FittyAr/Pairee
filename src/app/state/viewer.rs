//! Internal viewer (F3): background open, background search and encoding
//! selection for the viewer screens.

use super::AppState;
use super::types::Screen;
use crate::app::jobs::{JobQueue, JobSlot};
use crate::config::localization::t;
use crate::config::settings::Settings;
use crate::fs::text::{EncodingPolicy, encoding_by_name};
use crate::ui::viewer::{ViewerMode, ViewerState};
use std::path::{Path, PathBuf};

/// Outcome of a background viewer search.
#[derive(Debug)]
pub struct SearchHit {
    path: PathBuf,
    query: String,
    line: Option<u64>,
}

/// Background work of the viewer screens.
#[derive(Debug, Default)]
pub struct ViewerJobs {
    /// Opening files (encoding detection, image decoding), one after the
    /// other: a second F3 must not leave the first viewer loading forever.
    load: JobQueue<ViewerState>,
    /// The running search, with its progress in percent.
    search: JobSlot<SearchHit, u8>,
    /// Status values last painted, to repaint only when they change.
    seen: (Option<u8>, u64, Option<u8>),
}

impl ViewerJobs {
    /// Progress of the running search, if any.
    pub fn search_progress(&self) -> Option<u8> {
        self.search
            .is_running()
            .then(|| self.search.progress().unwrap_or(0))
    }
}

/// How the viewer reads a file as administrator: Pairee's elevated helper
/// through `sudo -n` (Linux and macOS). Tests never run sudo: there it
/// always needs the password.
#[cfg(all(not(target_os = "windows"), not(test)))]
fn admin_reader() -> Option<crate::ui::viewer::AdminReader> {
    Some(crate::fs::privileges::read_file_as_admin)
}

#[cfg(all(not(target_os = "windows"), test))]
fn admin_reader() -> Option<crate::ui::viewer::AdminReader> {
    Some(|_, _| Err(crate::fs::privileges::NeedsAdminPassword.into()))
}

/// Windows: the viewer does not elevate.
#[cfg(target_os = "windows")]
fn admin_reader() -> Option<crate::ui::viewer::AdminReader> {
    None
}

/// Encoding choice for newly opened files, from the viewer settings.
pub fn encoding_policy(settings: &Settings) -> EncodingPolicy {
    if settings.viewer_autodetect_codepage {
        return EncodingPolicy::Detect;
    }
    EncodingPolicy::Fixed(
        encoding_by_name(&settings.viewer_default_codepage).unwrap_or(encoding_rs::UTF_8),
    )
}

impl AppState {
    /// Opens the internal viewer on `path`. The file is opened by a
    /// background job; a "Loading…" viewer is shown meanwhile.
    pub fn open_viewer(&mut self, path: PathBuf, settings: &Settings, hex: bool) {
        self.push_screen(Screen::Viewer(Box::new(ViewerState::loading(path.clone()))));
        self.load_viewer(path, settings, hex);
    }

    /// Opens `path` again in its viewer screen, as administrator: sudo
    /// now has the password (see `ConfirmRetryAsAdmin`).
    pub fn reopen_viewer_as_admin(&mut self, path: PathBuf, settings: &Settings) {
        let Some(slot) = self.viewer_for(&path, false) else {
            return;
        };
        *slot = ViewerState::loading(path.clone());
        self.load_viewer(path, settings, false);
    }

    /// Starts the background job that fills the "Loading…" viewer of
    /// `path`. With "Request administrator rights: For reading" on, a
    /// local file this user may not read is read as administrator.
    fn load_viewer(&mut self, path: PathBuf, settings: &Settings, hex: bool) {
        let allow_image = settings.image_preview_enabled;
        let policy = encoding_policy(settings);
        let syntax = crate::syntax::SyntaxLimits::from_settings(settings);
        let panel = self.get_active_panel();
        let local = matches!(panel.source, crate::fs::vfs::PanelSource::Local)
            || !panel.entries.iter().any(|e| e.path == path);
        let vfs = self.vfs_of_listed(&path);
        let admin = (settings.req_admin_reading && local)
            .then(admin_reader)
            .flatten();
        self.viewer.load.push(move || {
            let mut viewer =
                ViewerState::load_with_admin(vfs.as_ref(), path, allow_image, policy, admin);
            viewer.detect_syntax(&syntax);
            if hex {
                viewer.mode = ViewerMode::Hex;
            }
            viewer
        });
        self.poll_viewer();
    }

    /// The filesystem holding `path`: the active panel's source when the
    /// path is one of its entries (archive, SFTP), the local disk otherwise.
    pub fn vfs_of_listed(&self, path: &Path) -> std::sync::Arc<dyn crate::fs::vfs::Vfs> {
        let panel = self.get_active_panel();
        if panel.entries.iter().any(|e| e.path == path) {
            panel.source.vfs_for(path)
        } else {
            std::sync::Arc::new(crate::fs::vfs::LocalVfs)
        }
    }

    /// The viewer on the active screen.
    pub fn active_viewer_mut(&mut self) -> Option<&mut ViewerState> {
        match self.screens.active_mut() {
            Screen::Viewer(vw) => Some(vw),
            _ => None,
        }
    }

    /// First viewer screen showing `path` (`loading` placeholders only when asked).
    fn viewer_for(&mut self, path: &Path, loading: bool) -> Option<&mut ViewerState> {
        self.screens.iter_mut().find_map(|s| match s {
            Screen::Viewer(v) if v.path == path && (!loading || v.loading) => Some(v.as_mut()),
            _ => None,
        })
    }

    /// Applies finished viewer jobs and repaints when the status line
    /// (indexing or search progress) changed. Returns `true` on a change.
    pub fn poll_viewer(&mut self) -> bool {
        let mut changed = false;
        if let Some(mut loaded) = self.viewer.load.poll()
            && let Some(slot) = self.viewer_for(&loaded.path.clone(), true)
        {
            if let Some(limits) = slot.pending_syntax.take() {
                loaded.detect_syntax(&limits);
            }
            let refused = loaded.needs_admin.then(|| loaded.path.clone());
            loaded.needs_admin = false;
            *slot = loaded;
            changed = true;
            if let Some(path) = refused {
                self.dialogs.replace(super::popup::ConfirmRetryAsAdmin {
                    paths: vec![path],
                    op_kind: super::AdminOpKind::View,
                });
            }
        }
        if let Some(hit) = self.viewer.search.poll() {
            apply_search_hit(self, hit);
            changed = true;
        }
        let search = self.viewer.search_progress();
        let seen = match Some(self.screens.active()) {
            Some(Screen::Viewer(vw)) => (vw.doc.index_progress(), vw.doc.line_count(), search),
            _ => (None, 0, search),
        };
        if seen != self.viewer.seen {
            self.viewer.seen = seen;
            changed = true;
        }
        if changed {
            self.mark_ui_dirty();
        }
        changed
    }

    /// Searches the active viewer for `query` in the background, from the
    /// current line (the line after it when repeating the last search),
    /// wrapping to the top; `backward` finds the match above the current
    /// line instead, wrapping to the bottom.
    pub fn search_viewer(&mut self, query: String, case_sensitive: bool, backward: bool) {
        if query.is_empty() {
            return;
        }
        let Some(vw) = self.active_viewer_mut() else {
            return;
        };
        let is_repeat = vw.last_search.as_ref() == Some(&query);
        // From the cursor line when it is in view (it moves to each hit),
        // else from the top of the page.
        let start = if vw.is_painted(vw.cursor) {
            vw.cursor
        } else {
            vw.scroll
        };
        let from = if is_repeat && !backward {
            start + 1
        } else {
            start
        };
        vw.last_search = Some(query.clone());
        vw.last_case_sensitive = case_sensitive;
        vw.notice = None;
        if vw.mode != ViewerMode::Text {
            return;
        }
        let Some(job) = vw.doc.search(from as u64, &query, case_sensitive) else {
            vw.notice = Some(t("viewer_search_wait"));
            return;
        };
        let path = vw.path.clone();
        self.viewer.search.start(move |ctx| {
            let (cancelled, progress) = (|| ctx.is_cancelled(), |pct| ctx.report(pct));
            let line = match backward {
                true => job.run_backward(&cancelled, &progress),
                false => job.run(&cancelled, &progress),
            };
            SearchHit { path, query, line }
        });
        self.poll_viewer();
    }

    /// Repeats the active viewer's last search, to the next match (F3)
    /// or the previous one (Shift+F3). With no search yet, asks for one.
    pub fn repeat_viewer_search(&mut self, backward: bool) {
        let Some(vw) = self.active_viewer_mut() else {
            return;
        };
        match vw.last_search.clone() {
            Some(query) => {
                let case_sensitive = vw.last_case_sensitive;
                self.search_viewer(query, case_sensitive, backward);
            }
            None => self
                .dialogs
                .replace(super::PopupType::ViewerSearchPrompt(Default::default())),
        }
    }

    /// Stops a running viewer search. Returns `false` when none was running.
    pub fn cancel_viewer_search(&mut self) -> bool {
        if !self.viewer.search.is_running() {
            return false;
        }
        self.viewer.search.cancel();
        self.mark_ui_dirty();
        true
    }
}

fn apply_search_hit(state: &mut AppState, hit: SearchHit) {
    let Some(vw) = state.viewer_for(&hit.path, false) else {
        return;
    };
    match hit.line {
        Some(line) => {
            let line = line as usize;
            // A hit already on the page only moves the cursor to it.
            if !vw.is_painted(line) {
                vw.scroll = line;
            }
            vw.cursor = line;
            vw.selection = None;
        }
        None => vw.notice = Some(t("viewer_search_not_found").replacen("{}", &hit.query, 1)),
    }
}

#[cfg(test)]
mod tests {
    use crate::app::state::{AppState, Screen};
    use crate::config::settings::Settings;

    fn open(text: &str, hex: bool) -> AppState {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("v.txt");
        std::fs::write(&path, text).unwrap();
        let mut state = AppState::new(dir.path().into(), dir.path().into());
        state.open_viewer(path, &Settings::default(), hex);
        state
    }

    /// F3 on a local file this user may not read, with "Request
    /// administrator rights: For reading" on, asks to read it with sudo
    /// (which, in tests, always needs the password); Enter elevates.
    #[cfg(unix)]
    #[test]
    fn a_refused_file_offers_to_be_read_as_administrator() {
        use crate::app::state::AdminOpKind;
        use crate::app::state::popup::ConfirmRetryAsAdmin;
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
        use std::os::unix::fs::PermissionsExt;
        if crate::fs::is_elevated() {
            return; // root reads it anyway
        }
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("shadow");
        std::fs::write(&path, "root:x\n").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).unwrap();
        let mut settings = Settings::default();

        let mut state = AppState::new(dir.path().into(), dir.path().into());
        state.open_viewer(path.clone(), &settings, false);
        assert!(
            state.dialogs.top_as::<ConfirmRetryAsAdmin>().is_none(),
            "off"
        );

        settings.req_admin_reading = true;
        let mut state = AppState::new(dir.path().into(), dir.path().into());
        state.open_viewer(path.clone(), &settings, false);
        let offer = state.dialogs.top_as::<ConfirmRetryAsAdmin>().expect("asks");
        assert!(matches!(offer.op_kind, AdminOpKind::View));
        assert_eq!(offer.paths, [path]);
        let vw = state.active_viewer_mut().unwrap();
        assert!(!vw.needs_admin, "asked once");

        crate::app::input_popup::confirm_dialogs::ELEVATED.take();
        let mut context = crate::app::context::AppContext::new(Default::default());
        let handler = state.dialogs.top().unwrap().dialog().key_handler();
        let enter = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
        let _ = handler(&mut state, enter, &mut context);
        let elevated = crate::app::input_popup::confirm_dialogs::ELEVATED.take();
        assert!(matches!(elevated[..], [AdminOpKind::View]), "{elevated:?}");
    }

    #[test]
    fn open_viewer_replaces_loading_placeholder() {
        let mut state = open("hello", true);
        let vw = state.active_viewer_mut().expect("viewer screen");
        assert!(!vw.loading);
        assert_eq!(vw.doc.lines(0, 5), ["hello"]);
        assert_eq!(vw.mode, crate::ui::viewer::ViewerMode::Hex);
        assert!(matches!(state.screens.last(), Some(Screen::Viewer(_))));
    }

    #[test]
    fn highlighting_changed_while_loading_applies_on_arrival() {
        use crate::syntax::SyntaxLimits;
        use crate::ui::viewer::ViewerState;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.rs");
        std::fs::write(&path, "fn main() {}").unwrap();
        let mut state = AppState::new(dir.path().into(), dir.path().into());
        state.push_screen(Screen::Viewer(Box::new(ViewerState::loading(path.clone()))));
        let on = SyntaxLimits {
            enabled: true,
            max_bytes: 1 << 20,
        };
        state.screens.apply_syntax_limits(&on);
        // The job was started with highlighting off.
        state.viewer.load.push(move || {
            let policy = crate::fs::text::EncodingPolicy::Detect;
            ViewerState::load_with_images(&crate::fs::vfs::LocalVfs, path, false, policy)
        });
        state.poll_viewer();
        let vw = state.active_viewer_mut().expect("viewer screen");
        assert!(!vw.loading);
        assert!(vw.syntax.borrow().is_some(), "the new limits applied");
        assert!(vw.pending_syntax.is_none());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_second_viewer_does_not_leave_the_first_one_loading() {
        let dir = tempfile::tempdir().unwrap();
        let (a, b) = (dir.path().join("a.txt"), dir.path().join("b.txt"));
        std::fs::write(&a, "first").unwrap();
        std::fs::write(&b, "second").unwrap();
        let mut state = AppState::new(dir.path().into(), dir.path().into());
        let settings = Settings::default();
        state.open_viewer(a, &settings, false);
        state.open_viewer(b, &settings, false);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while state.viewer.load.is_running() {
            assert!(std::time::Instant::now() < deadline, "loads lost");
            state.poll_viewer();
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
        let loading = state
            .screens
            .iter()
            .filter(|s| matches!(s, Screen::Viewer(vw) if vw.loading))
            .count();
        assert_eq!(loading, 0);
    }

    #[test]
    fn search_scrolls_repeats_and_reports_not_found() {
        let mut state = open("alpha\nbeta\ngamma\nbeta again\n", false);
        state.search_viewer("BETA".into(), false, false);
        assert_eq!(state.active_viewer_mut().unwrap().scroll, 1);
        state.repeat_viewer_search(false);
        assert_eq!(state.active_viewer_mut().unwrap().scroll, 3);
        state.repeat_viewer_search(false);
        assert_eq!(state.active_viewer_mut().unwrap().scroll, 1, "wraps");
        // Backward: above the current line, wrapping to the bottom.
        state.repeat_viewer_search(true);
        assert_eq!(state.active_viewer_mut().unwrap().scroll, 3, "wraps up");
        state.repeat_viewer_search(true);
        assert_eq!(state.active_viewer_mut().unwrap().scroll, 1);
        state.search_viewer("zeta".into(), false, false);
        let vw = state.active_viewer_mut().unwrap();
        assert_eq!(vw.scroll, 1);
        assert!(vw.notice.as_deref().unwrap_or_default().contains("zeta"));
        assert!(!state.cancel_viewer_search());
    }

    #[test]
    fn search_next_without_a_search_asks_for_one() {
        let mut state = open("alpha\n", false);
        state.repeat_viewer_search(false);
        assert!(matches!(
            state.dialogs.top(),
            Some(crate::app::state::PopupType::ViewerSearchPrompt(_))
        ));
    }
}
