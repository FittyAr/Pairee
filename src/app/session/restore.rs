//! Rebuilds the panels from a saved [`SessionFile`] and applies the start
//! folders given on the command line.

use crate::app::state::tabs::spec::{SourceKind, TabSpec};
use crate::app::state::tabs::{PanelTabs, PendingRemote, Tab};
use crate::app::state::{ActivePanel, AppState};
use crate::config::localization::t;
use crate::config::session::SessionFile;
use crate::config::settings::{Settings, StartFolder};
use std::path::{Path, PathBuf};

/// The user's home folder (the current folder, then the filesystem root,
/// when it cannot be determined).
pub fn home_dir() -> PathBuf {
    directories::BaseDirs::new()
        .map(|dirs| dirs.home_dir().to_path_buf())
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from(std::path::MAIN_SEPARATOR_STR))
}

/// The folder itself, else its nearest existing ancestor, else home.
pub fn nearest_existing_dir(path: &Path) -> PathBuf {
    path.ancestors()
        .find(|p| !p.as_os_str().is_empty() && p.is_dir())
        .map(Path::to_path_buf)
        .unwrap_or_else(home_dir)
}

/// Replaces both sides with the saved tabs and layout. Returns the notices
/// to show (SSH tabs that cannot be reopened).
pub fn restore(state: &mut AppState, session: &SessionFile, settings: &Settings) -> Vec<String> {
    let mut notices = Vec::new();
    for side in [ActivePanel::Left, ActivePanel::Right] {
        let saved = session.side(side);
        let tabs = saved
            .tabs
            .iter()
            .map(|spec| restore_tab(spec, settings, &mut notices))
            .collect();
        if let Some(tabs) = PanelTabs::from_tabs(tabs, saved.active) {
            *state.panels.tabs_mut(side) = tabs;
        }
    }
    let panels = &mut state.panels;
    panels.active = session.active_side;
    panels.left_visible = session.left_visible;
    panels.right_visible = session.right_visible;
    panels.quick_view_active = session.quick_view;
    notices
}

/// One saved tab. Its folder is not looked at here (it may be on an
/// offline network share): the tab's background listing falls back to the
/// nearest readable ancestor when it is gone (`state::restore_check`). SSH
/// tabs wait (at home) until they are shown.
fn restore_tab(spec: &TabSpec, settings: &Settings, notices: &mut Vec<String>) -> Tab {
    let mut spec = spec.clone();
    let remote = match spec.source {
        SourceKind::Remote => remote_target(&spec, settings, notices),
        // An archive tab is reopened as such (its listing falls back to the
        // folder holding it when the archive is gone).
        SourceKind::Archive | SourceKind::Local => None,
    };
    if spec.source == SourceKind::Remote {
        spec.path = home_dir();
        spec.cursor = None;
        // Locked to its remote folder once connected, not to home (a lock
        // there would split the tab when the connection arrives).
        spec.locked = false;
    }
    let mut tab = Tab::from_spec(&spec);
    if spec.source != SourceKind::Remote {
        let check = crate::app::state::restore_check::RestoreCheck::new(spec.path.clone());
        tab.panel.restore_check = Some(check);
    }
    tab.pending_remote = remote;
    tab
}

/// The connection to reopen for a saved remote tab, or `None` (with a
/// notice) when the saved connection is gone or remote connections are off.
fn remote_target(
    spec: &TabSpec,
    settings: &Settings,
    notices: &mut Vec<String>,
) -> Option<PendingRemote> {
    let name = spec.connection.as_deref().unwrap_or_default();
    let known = settings.connections.iter().any(|c| c.name == name);
    if settings.ssh_enabled && known {
        return Some(PendingRemote {
            connection: name.to_string(),
            path: spec.path.clone(),
            cursor: spec.cursor.clone(),
            connecting: false,
            locked: spec.locked,
        });
    }
    notices.push(t("session_connection_missing").replace("{}", name));
    None
}

/// Opens each side's start folder (`left_start_folder`,
/// `right_start_folder`) in its shown tab. A side that starts where it was
/// left keeps the restored tab, or (session restore off) takes the folder
/// its shown tab had; with nothing saved it opens home.
pub fn apply_start_folders(
    state: &mut AppState,
    settings: &Settings,
    session: Option<&SessionFile>,
    launch: &Path,
) {
    for side in [ActivePanel::Left, ActivePanel::Right] {
        let folder = match settings.start_folder(side) {
            StartFolder::Home => home_dir(),
            StartFolder::Launch => launch.to_path_buf(),
            StartFolder::Last if settings.restore_session && session.is_some() => continue,
            StartFolder::Last => match session.and_then(|s| last_local_folder(s, side)) {
                // Not looked at here (a dead network share would hang the
                // start): the listing falls back to the nearest readable
                // folder, as a restored tab does.
                Some(folder) => {
                    open_in_shown_tab(state, side, folder.clone(), None);
                    let check = crate::app::state::restore_check::RestoreCheck::new(folder);
                    let tab = state.panels.tabs_mut(side).active_mut();
                    tab.panel.restore_check = Some(check);
                    continue;
                }
                None => home_dir(),
            },
        };
        open_in_shown_tab(state, side, folder, None);
    }
}

/// The local folder the shown tab of `side` had in `session`.
fn last_local_folder(session: &SessionFile, side: ActivePanel) -> Option<PathBuf> {
    let saved = session.side(side);
    saved
        .tabs
        .get(saved.active)
        .filter(|spec| spec.source == SourceKind::Local)
        .map(|spec| spec.path.clone())
}

/// Replaces the shown tab of `side` with a local one at `folder`, keeping
/// its view settings.
fn open_in_shown_tab(
    state: &mut AppState,
    side: ActivePanel,
    folder: PathBuf,
    cursor: Option<String>,
) {
    let tab = state.panels.tabs_mut(side).active_mut();
    let mut spec = tab.spec();
    spec.path = folder;
    spec.cursor = cursor;
    spec.source = SourceKind::Local;
    spec.connection = None;
    spec.locked = false;
    *tab = Tab::from_spec(&spec);
}

/// Points the shown tab of the left (then right) side at the folders given
/// on the command line. A file opens its folder with the cursor on it.
pub fn apply_start_paths(state: &mut AppState, paths: &[PathBuf]) {
    for (side, path) in [ActivePanel::Left, ActivePanel::Right]
        .into_iter()
        .zip(paths)
    {
        let (folder, cursor) = start_target(path);
        open_in_shown_tab(state, side, folder, cursor);
    }
}

/// Folder to open for a command-line path, and the entry to focus in it.
fn start_target(path: &Path) -> (PathBuf, Option<String>) {
    let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    if absolute.is_file()
        && let Some(parent) = absolute.parent()
    {
        let name = absolute
            .file_name()
            .map(|n| n.to_string_lossy().into_owned());
        return (parent.to_path_buf(), name);
    }
    (nearest_existing_dir(&absolute), None)
}
