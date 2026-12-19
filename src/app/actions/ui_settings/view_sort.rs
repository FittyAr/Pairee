//! View mode and sorting actions for UI settings.

use crate::app::context::AppContext;
use crate::app::state::popup::SortModesDialog;
use crate::app::state::popup::YaziSortPopup;
use crate::app::state::popup::YaziViewPopup;
use crate::app::state::{AppState, PanelState, PanelViewMode, PopupType, SortField};
use crate::keybindings::Action;

/// Maps a `PanelView*` action to its view mode.
fn view_mode_for(action: &Action) -> Option<PanelViewMode> {
    Some(match action {
        Action::PanelViewBrief => PanelViewMode::Brief,
        Action::PanelViewMedium => PanelViewMode::Medium,
        Action::PanelViewFull => PanelViewMode::Full,
        Action::PanelViewWide => PanelViewMode::Wide,
        Action::PanelViewDetailed => PanelViewMode::Detailed,
        Action::PanelViewDescriptions => PanelViewMode::Descriptions,
        Action::PanelViewFileOwners => PanelViewMode::FileOwners,
        Action::PanelViewFileLinks => PanelViewMode::FileLinks,
        Action::PanelViewAltFull => PanelViewMode::AltFull,
        _ => return None,
    })
}

/// Switches the active panel's view mode; modes showing owners/permissions/
/// links trigger a background reread so their attributes are loaded.
fn set_active_view_mode(state: &mut AppState, mode: PanelViewMode, show_hidden: bool) {
    let panel = state.get_active_panel_mut();
    panel.view_mode = mode;
    if mode.needs_attrs() && panel.attrs.is_empty() && panel.source.is_local() {
        let side = state.panels.active;
        state.refresh_panel(side, show_hidden, true);
    }
}

/// The one-key sort and view-mode pickers (yazi workflow `s` / `v`).
pub fn open_picker(state: &mut AppState, action: &Action) -> bool {
    let popup = match action {
        Action::SortMenu => PopupType::YaziSortPopup(YaziSortPopup),
        Action::ViewModeMenu => PopupType::YaziViewPopup(YaziViewPopup),
        _ => return false,
    };
    state.dialogs.replace(popup);
    true
}

/// `cycle_panel_view` / `cycle_sort`: one key steps through the modes.
pub fn cycle_action(state: &mut AppState, action: &Action, context: &AppContext) -> bool {
    let show_hidden = context.config.settings.show_hidden;
    match action {
        Action::CyclePanelView => {
            let next = state.get_active_panel().view_mode.next();
            set_active_view_mode(state, next, show_hidden);
        }
        Action::CycleSort => {
            let panel = state.get_active_panel_mut();
            panel.sort_field = panel.sort_field.next();
            state.refresh_both_panels(show_hidden);
        }
        _ => return false,
    }
    true
}

/// Sorts `panel` by `field`. With *Allow reverse sort modes* on, choosing
/// the field it already sorts by reverses the order instead, and choosing
/// another one sorts by it in ascending order (as in Far).
fn choose_sort_field(panel: &mut PanelState, field: SortField, allow_reverse: bool) {
    if allow_reverse && panel.sort_field == field {
        panel.sort_reverse = !panel.sort_reverse;
    } else {
        if allow_reverse {
            panel.sort_reverse = false;
        }
        panel.sort_field = field;
    }
}

pub fn handle_view_sort_action(
    state: &mut AppState,
    action: &Action,
    context: &mut AppContext,
) -> bool {
    if let Some(field) = SortField::for_action(action) {
        let allow_reverse = context.config.settings.allow_reverse_sort;
        choose_sort_field(state.get_active_panel_mut(), field, allow_reverse);
        state.refresh_panel(
            state.panels.active,
            context.config.settings.show_hidden,
            true,
        );
        return true;
    }
    match action {
        Action::PanelViewBrief
        | Action::PanelViewMedium
        | Action::PanelViewFull
        | Action::PanelViewWide
        | Action::PanelViewDetailed
        | Action::PanelViewDescriptions
        | Action::PanelViewFileOwners
        | Action::PanelViewFileLinks
        | Action::PanelViewAltFull => {
            if let Some(mode) = view_mode_for(action) {
                set_active_view_mode(state, mode, context.config.settings.show_hidden);
            }
            true
        }
        Action::TogglePanelLeft => {
            state.panels.left_visible = !state.panels.left_visible;
            true
        }
        Action::TogglePanelRight => {
            state.panels.right_visible = !state.panels.right_visible;
            true
        }
        Action::ToggleBothPanels => {
            state.panels.both_hidden = !state.panels.both_hidden;
            true
        }
        Action::ToggleLongNames => {
            let panel = state.get_active_panel_mut();
            panel.show_long_names = !panel.show_long_names;
            true
        }
        Action::QuickView => {
            state.panels.quick_view_active = !state.panels.quick_view_active;
            // The passive panel shows one of them at a time.
            state.panels.info_active &= !state.panels.quick_view_active;
            if !state.panels.quick_view_active {
                if let Some(PopupType::QuickViewPanel(_)) = state.dialogs.top() {
                    state.dialogs.clear();
                }
            } else {
                state.update_quick_view_images(context.config.settings.image_preview_enabled);
            }
            true
        }
        Action::SortModes => {
            let current = state.get_active_panel().sort_field;
            let reverse = state.get_active_panel().sort_reverse;
            state.dialogs.replace(SortModesDialog {
                current,
                reverse,
                cursor_idx: 0,
            });
            true
        }
        // Only the active panel's order changes: the other one (maybe on a
        // server) is not read again.
        Action::ToggleSortReverse => {
            let panel = state.get_active_panel_mut();
            panel.sort_reverse = !panel.sort_reverse;
            state.refresh_panel(
                state.panels.active,
                context.config.settings.show_hidden,
                true,
            );
            true
        }
        Action::CompareFolder => {
            crate::app::sync::start_compare(state, context);
            true
        }
        Action::SyncDirs => {
            crate::app::sync::open_dialog(state, context);
            true
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn choosing_the_current_sort_again_reverses_only_when_allowed() {
        let mut panel = PanelState::new(PathBuf::from("/"));
        panel.sort_field = SortField::Name;

        choose_sort_field(&mut panel, SortField::Name, false);
        assert!(
            !panel.sort_reverse,
            "off: repeating the order changes nothing"
        );

        choose_sort_field(&mut panel, SortField::Name, true);
        assert!(panel.sort_reverse);
        choose_sort_field(&mut panel, SortField::Name, true);
        assert!(!panel.sort_reverse, "a third time sorts ascending again");

        // QA-28: another field sorts ascending (Ctrl+F3 from X▼ gives N▲).
        panel.sort_reverse = true;
        choose_sort_field(&mut panel, SortField::Size, true);
        assert_eq!(panel.sort_field, SortField::Size);
        assert!(!panel.sort_reverse);

        // Off, the direction is the one set in the Sort modes dialog (or
        // with its own key): changing the field keeps it.
        panel.sort_reverse = true;
        choose_sort_field(&mut panel, SortField::Name, false);
        assert_eq!(panel.sort_field, SortField::Name);
        assert!(panel.sort_reverse);
    }
}
