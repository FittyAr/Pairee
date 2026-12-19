//! Find file dialog and its results list.

use crate::app::context::AppContext;
use crate::app::form::{FormKey, FormLayout};
use crate::app::list_nav::{ListKey, ListKeys, list_key};
use crate::app::state::popup::SearchPrompt;
use crate::app::state::popup::SearchResults;
use crate::app::state::popup::{Dialog, KeyHandler};
use crate::app::state::{AppState, PopupType};
use crate::app::text_input::TextField;
use crate::config::localization::t;
use crate::keybindings::Action;
use crossterm::event::{KeyCode, KeyEvent};
use std::path::PathBuf;

/// Folder, name pattern, content, case, target, then [OK] [Cancel].
pub const SEARCH_FORM: FormLayout = FormLayout::new(7, 5);
pub const ROW_FOLDER: usize = 0;
pub const ROW_NAME: usize = 1;
pub const ROW_CONTENT: usize = 2;
const ROW_CASE: usize = 3;
const ROW_TARGET: usize = 4;
const BUTTON_CANCEL: usize = 6;

pub fn handle(
    state: &mut AppState,
    key: KeyEvent,
    context: &mut AppContext,
) -> Result<Option<Action>, ()> {
    match state.dialogs.top() {
        Some(PopupType::SearchPrompt(_)) => handle_prompt(state, key),
        Some(PopupType::SearchResults(_)) => handle_results(state, key, context),
        _ => Err(()),
    }
}

fn handle_prompt(state: &mut AppState, key: KeyEvent) -> Result<Option<Action>, ()> {
    let Some(prompt) = state.dialogs.top_mut_as::<SearchPrompt>() else {
        return Err(());
    };
    if prompt.cursor_idx == ROW_TARGET && matches!(key.code, KeyCode::Left | KeyCode::Right) {
        prompt.search_target = prompt.search_target.cycle(key.code == KeyCode::Right);
        return Ok(None);
    }
    let SearchPrompt {
        search_root,
        query,
        content_query,
        case_sensitive,
        search_target,
        cursor_idx,
        ..
    } = prompt;
    let field = match *cursor_idx {
        ROW_FOLDER => Some(search_root),
        ROW_NAME => Some(query),
        ROW_CONTENT => Some(content_query),
        _ => None,
    };
    match SEARCH_FORM.handle(cursor_idx, field, &key) {
        FormKey::Toggle(ROW_CASE) => *case_sensitive = !*case_sensitive,
        FormKey::Toggle(ROW_TARGET) => *search_target = search_target.cycle(true),
        FormKey::Activate(BUTTON_CANCEL) | FormKey::Cancel => state.dialogs.clear(),
        FormKey::Activate(_) => start_search(state),
        FormKey::Toggle(_) | FormKey::Handled => {}
        FormKey::Other => return Err(()),
    }
    Ok(None)
}

/// The folder typed in the dialog: `~` is the home folder, a relative path
/// is read from the panel's folder.
fn search_folder(prompt: &SearchPrompt) -> Option<PathBuf> {
    let home = crate::app::session::restore::home_dir();
    crate::app::input::cli_cd::resolve(
        prompt.search_root.text().trim(),
        &prompt.panel_folder,
        None,
        &home,
    )
}

/// Starts the background search and shows the (filling) results list.
fn start_search(state: &mut AppState) {
    let Some(prompt) = state.dialogs.top_as::<SearchPrompt>() else {
        return;
    };
    let (name, content) = (
        prompt.query.text().to_string(),
        prompt.content_query.text().to_string(),
    );
    if name.is_empty() && content.is_empty() {
        state.dialogs.clear();
        return;
    }
    let root = match search_folder(prompt).filter(|dir| dir.is_dir()) {
        Some(root) => root,
        None => {
            let message = t("search_folder_missing").replace("{}", prompt.search_root.text());
            state.dialogs.push(PopupType::error(message));
            return;
        }
    };
    let name_glob = if name.is_empty() || name.contains(['*', '?']) {
        name.clone()
    } else {
        format!("*{}*", name)
    };
    let search = crate::fs::search::SearchQuery {
        name_glob,
        content: (!content.is_empty()).then(|| content.clone()),
        root: root.clone(),
        case_sensitive: prompt.case_sensitive,
        target: prompt.search_target,
    };
    crate::app::jobs::file_search::start(&mut state.search, search);
    state.dialogs.replace(SearchResults {
        name,
        content,
        root,
        results: Vec::new(),
        cursor_idx: 0,
        searching: true,
    });
}

fn handle_results(
    state: &mut AppState,
    key: KeyEvent,
    context: &AppContext,
) -> Result<Option<Action>, ()> {
    let Some(SearchResults {
        results,
        cursor_idx,
        ..
    }) = state.dialogs.top_mut_as::<SearchResults>()
    else {
        return Err(());
    };
    let selected = results.get(*cursor_idx).cloned();
    // View and edit keep the list: it is there again when the viewer or
    // the editor is closed.
    match context.resolver.single_action(key) {
        Some(Action::View) => {
            if let Some(hit) = selected.filter(|hit| !hit.is_dir) {
                state.open_viewer(hit.path, &context.config.settings, false);
            }
            return Ok(None);
        }
        Some(Action::Edit) => {
            if let Some(hit) = selected.filter(|hit| !hit.is_dir) {
                crate::app::editor::open::open_in_editor(state, hit.path, &context.config.settings);
            }
            return Ok(None);
        }
        _ => {}
    }
    if matches!(key.code, KeyCode::Char('p' | 'P')) {
        send_to_panel(state, context);
        return Ok(None);
    }
    match list_key(ListKeys::ARROWS, key.code, cursor_idx, results.len()) {
        ListKey::Moved => {}
        ListKey::Close => {
            // Esc also cancels a search still running.
            state.search.cancel();
            state.dialogs.clear();
        }
        ListKey::Activate(_) => {
            let Some(hit) = selected else {
                return Ok(None);
            };
            state.search.cancel();
            // The search walks the local disk: a folder is opened, a file
            // is shown with the cursor on it.
            let panel = state.get_active_panel_mut();
            if hit.is_dir || hit.path.parent().is_none() {
                panel.open_local(hit.path);
            } else {
                panel.source = crate::fs::vfs::PanelSource::Local;
                panel.reveal(&hit.path);
            }
            state.dialogs.clear();
            state.refresh_both_panels(context.config.settings.show_hidden);
        }
        ListKey::Other => return Err(()),
    }
    Ok(None)
}

/// Lists the results in the active panel, each named by its path below the
/// folder searched (Far's "Panel"): they can be copied, deleted, viewed...
/// like any files. Leaving the folder ends the list.
fn send_to_panel(state: &mut AppState, context: &AppContext) {
    let Some(results) = state.dialogs.pop_as::<SearchResults>() else {
        return;
    };
    state.search.cancel();
    state.dialogs.clear();
    let paths = results.results.into_iter().map(|hit| hit.path).collect();
    state.get_active_panel_mut().show_found(results.root, paths);
    state.refresh_both_panels(context.config.settings.show_hidden);
}

impl Dialog for SearchPrompt {
    fn key_handler(&self) -> KeyHandler {
        handle
    }
    fn focused_field_mut(&mut self) -> Option<&mut TextField> {
        match self.cursor_idx {
            ROW_FOLDER => Some(&mut self.search_root),
            ROW_NAME => Some(&mut self.query),
            ROW_CONTENT => Some(&mut self.content_query),
            _ => None,
        }
    }
}

impl Dialog for SearchResults {
    fn key_handler(&self) -> KeyHandler {
        handle
    }
    fn resizable(&self) -> bool {
        true
    }
}
