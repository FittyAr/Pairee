use crate::app::context::AppContext;
use crate::app::list_nav::{ListKey, ListKeys, ScrollKeys, list_key, scroll_key};
use crate::app::state::popup::{
    CompareFoldersResult, Dialog, DialogScroll, ErrorMessage, InfoMessage, InfoPanel, KeyHandler,
    KeyOutcome, QuickViewDialog, WarningMessage,
};
use crate::app::state::{AppState, PopupType};
use crate::ui::scrollbar::ScrollTargetId;
use crossterm::event::{KeyCode, KeyEvent};

/// Esc / Enter close a message (back to the dialog under it, if any).
pub fn handle(state: &mut AppState, key: KeyEvent, _context: &mut AppContext) -> KeyOutcome {
    if !matches!(key.code, KeyCode::Esc | KeyCode::Enter) {
        return Err(());
    }
    if state.dialogs.depth() > 1 {
        state.dialogs.pop();
    } else {
        state.dialogs.clear();
    }
    Ok(None)
}

/// Keys of the file information window (`Ctrl+L`): it closes like a
/// message, and also with the key that opened it, so that key toggles it.
fn handle_info_panel(state: &mut AppState, key: KeyEvent, context: &mut AppContext) -> KeyOutcome {
    if context.resolver.single_action(key) == Some(crate::keybindings::Action::InfoPanel) {
        return handle(state, KeyEvent::from(KeyCode::Esc), context);
    }
    handle(state, key, context)
}

/// Keys of the Compare folders results: the list keys (arrows, PgUp / PgDn,
/// Home / End) move the cursor through the differences, Esc / Enter close.
fn handle_compare_results(
    state: &mut AppState,
    key: KeyEvent,
    context: &mut AppContext,
) -> KeyOutcome {
    let Some(PopupType::CompareFoldersResult(result)) = state.dialogs.top_mut() else {
        return Err(());
    };
    let len = result.diff.len();
    match list_key(ListKeys::FULL, key.code, &mut result.cursor_idx, len) {
        ListKey::Moved => Ok(None),
        ListKey::Activate(_) | ListKey::Close => handle(state, key, context),
        ListKey::Other => Err(()),
    }
}

/// Keys of the quick view: Esc closes it, PgUp / PgDn scroll it.
fn handle_quick_view(state: &mut AppState, key: KeyEvent, _context: &mut AppContext) -> KeyOutcome {
    let last = quick_view_last_offset(state);
    let Some(PopupType::QuickViewPanel(qv)) = state.dialogs.top_mut() else {
        return Err(());
    };
    match key.code {
        // A command line being typed is cleared first, as without the
        // quick view; the next Esc closes the quick view.
        KeyCode::Esc if state.cli.is_active() => return Err(()),
        KeyCode::Esc => {
            state.dialogs.clear();
            state.panels.quick_view_active = false;
        }
        KeyCode::PageUp | KeyCode::PageDown if qv.plugin.as_ref().is_some_and(|p| p.seekable) => {
            let page = QUICK_VIEW_SCROLL.page as i64;
            let units = if key.code == KeyCode::PageUp {
                -page
            } else {
                page
            };
            if let Some(preview) = &qv.plugin {
                crate::app::state::quick_view::plugin_preview::seek_plugin_preview(
                    &qv.path, preview, units,
                );
            }
        }
        KeyCode::PageUp | KeyCode::PageDown => {
            scroll_key(QUICK_VIEW_SCROLL, key.code, &mut qv.scroll, last);
        }
        _ => return Err(()),
    }
    Ok(None)
}

/// The furthest the quick view scrolls, from what the last frame painted:
/// its scrollbar records the content length (text lines, or the rows of a
/// plugin's paragraph, list or table) and the real viewport. Nothing
/// recorded means everything fits (a scaled image, a short file, a widget
/// that does not scroll), so the view stays at the top.
fn quick_view_last_offset(state: &AppState) -> usize {
    state
        .hits
        .scrollbars()
        .into_iter()
        .find(|bar| bar.id == ScrollTargetId::QuickView)
        .map_or(0, |bar| bar.content_len.saturating_sub(bar.viewport_len))
}

const QUICK_VIEW_SCROLL: ScrollKeys = ScrollKeys {
    vim: false,
    home_end: false,
    page: 15,
};

/// Messages close on Esc / Enter, and warnings and notes also on a click
/// outside them. An error does not: the click that brings the terminal back
/// into focus (after a sudo prompt, say) would close it unread.
macro_rules! message_dialog {
    ($($ty:ty: resizable $resizable:literal, outside_click $outside:literal),*) => {$(
        impl Dialog for $ty {
            fn key_handler(&self) -> KeyHandler {
                handle
            }
            fn closes_on_outside_click(&self) -> bool {
                $outside
            }
            fn resizable(&self) -> bool {
                $resizable
            }
        }
    )*};
}
message_dialog!(
    ErrorMessage: resizable false, outside_click false,
    WarningMessage: resizable false, outside_click true,
    InfoMessage: resizable false, outside_click true
);

impl Dialog for InfoPanel {
    fn key_handler(&self) -> KeyHandler {
        handle_info_panel
    }
    fn closes_on_outside_click(&self) -> bool {
        true
    }
    fn resizable(&self) -> bool {
        true
    }
}

impl Dialog for CompareFoldersResult {
    fn key_handler(&self) -> KeyHandler {
        handle_compare_results
    }
    fn resizable(&self) -> bool {
        true
    }
    fn scroll_mut(&mut self, id: ScrollTargetId) -> Option<DialogScroll<'_>> {
        let len = self.diff.len();
        (id == ScrollTargetId::CompareResults)
            .then_some(DialogScroll::Cursor(&mut self.cursor_idx, len))
    }
}

impl Dialog for QuickViewDialog {
    fn key_handler(&self) -> KeyHandler {
        handle_quick_view
    }
    fn scroll_mut(&mut self, id: ScrollTargetId) -> Option<DialogScroll<'_>> {
        (id == ScrollTargetId::QuickView).then_some(DialogScroll::Offset(&mut self.scroll))
    }
    fn reads_raw_keys(&self) -> bool {
        true
    }
    fn passes_other_keys(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// QD-06: the click that focuses the terminal again (after a sudo
    /// prompt, say) must not close an error before it is read.
    #[test]
    fn an_error_stays_open_on_a_click_outside_it() {
        assert!(!ErrorMessage("x".into()).closes_on_outside_click());
        assert!(WarningMessage("x".into()).closes_on_outside_click());
        assert!(InfoMessage("x".into()).closes_on_outside_click());
    }
}
