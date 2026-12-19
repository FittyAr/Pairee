use crate::app::context::AppContext;
use crate::app::state::{AppState, Screen};
use crate::config::localization::t;
use crate::keybindings::Action;
use crate::keybindings::keymap::ContextKeymap;
use crate::keybindings::registry::is_global;
use crate::keybindings::screens::{ScreenCommand, TerminalAction, ViewerAction};
use crate::text_width::{grapheme_width, pad_to_width};
use crate::ui::viewer::{ViewerMode, ViewerState};
use crossterm::event::KeyModifiers;
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};
use unicode_segmentation::UnicodeSegmentation;

/// F-key bar label (localization key) of each action that can sit on an
/// F-key. The panel rows are built from the live keymap through this table,
/// so the bar always shows what `F<n>`, `Shift+F<n>`, `Ctrl+F<n>` and
/// `Alt+F<n>` really do.
const ACTION_LABELS: &[(Action, &str)] = &[
    (Action::Help, "fkey_help"),
    (Action::UserMenu, "fkey_user"),
    (Action::View, "fkey_view"),
    (Action::ViewAlt, "fkey_alt_view"),
    (Action::Edit, "fkey_edit"),
    (Action::Copy, "fkey_copy"),
    (Action::Move, "fkey_move"),
    (Action::Rename, "fkey_rename"),
    (Action::MkDir, "fkey_mkdir"),
    (Action::Delete, "fkey_delete"),
    (Action::Menu, "fkey_menu"),
    (Action::Quit, "fkey_quit"),
    (Action::PluginMenu, "fkey_plugin"),
    (Action::ScreensList, "fkey_screen"),
    (Action::CompressFiles, "fkey_sh_pack"),
    (Action::ExtractArchive, "fkey_sh_unpack"),
    (Action::ArchiveCommands, "fkey_sh_arccmd"),
    (Action::MultiRename, "fkey_sh_mrename"),
    (Action::NewFile, "fkey_sh_new"),
    (Action::SaveSetup, "fkey_sh_save"),
    (Action::ContextMenu, "fkey_sh_context"),
    (Action::TogglePanelLeft, "fkey_ctrl_left"),
    (Action::TogglePanelRight, "fkey_ctrl_right"),
    (Action::SortByName, "fkey_ctrl_name"),
    (Action::SortByExtension, "fkey_ctrl_extens"),
    (Action::SortByWriteTime, "fkey_ctrl_time"),
    (Action::SortBySize, "fkey_ctrl_size"),
    (Action::SortUnsorted, "fkey_ctrl_unsort"),
    (Action::SortByCreationTime, "fkey_ctrl_creatn"),
    (Action::SortByAccessTime, "fkey_ctrl_access"),
    (Action::SortByDescription, "fkey_ctrl_descr"),
    (Action::SortByOwner, "fkey_ctrl_owner"),
    (Action::SortModes, "fkey_ctrl_sort"),
    (Action::DriveSelectLeft, "fkey_alt_left"),
    (Action::DriveSelectRight, "fkey_alt_right"),
    (Action::PrintFile, "fkey_alt_print"),
    (Action::CreateLink, "fkey_alt_mklink"),
    (Action::FindFile, "fkey_alt_find"),
    (Action::CommandHistory, "fkey_alt_history"),
    (Action::VideoMode, "fkey_alt_video"),
    (Action::TreeView, "fkey_alt_tree"),
    (Action::FileViewHistory, "fkey_alt_viewhs"),
    (Action::FoldersHistory, "fkey_alt_foldhs"),
];

/// Localization key of the F-key bar label of `action`, if it has one.
fn action_label(action: Action) -> Option<&'static str> {
    ACTION_LABELS
        .iter()
        .find(|(a, _)| *a == action)
        .map(|(_, key)| *key)
}

/// Chord prefix of the held modifiers, in `keybinds` order (`Ctrl+Alt+Shift+`).
fn modifier_prefix(modifiers: KeyModifiers) -> String {
    [
        (KeyModifiers::CONTROL, "Ctrl+"),
        (KeyModifiers::ALT, "Alt+"),
        (KeyModifiers::SHIFT, "Shift+"),
    ]
    .iter()
    .filter(|(m, _)| modifiers.contains(*m))
    .map(|(_, name)| *name)
    .collect()
}

/// Panel row for the held modifiers, read from the keymap: the label of the
/// action bound to `<prefix>F<n>`, empty when the key is unbound.
fn keymap_cells(context: &AppContext, prefix: &str) -> Vec<(String, String)> {
    cells(|slot| {
        context
            .resolver
            .resolve_for_key_string(&format!("{prefix}F{}", slot + 1))
            .and_then(action_label)
            .map(t)
            .unwrap_or_default()
    })
}

/// Editor / viewer row for the held modifiers: the F-key label of the
/// command `keymap` binds to `<prefix>F<n>`, else of a global panel action
/// (help, screens) bound there.
/// `label_of` gives the label of a command in the screen's present state
/// (`None` hides a key that does nothing there).
fn screen_cells<B: ScreenCommand>(
    keymap: &ContextKeymap<B>,
    context: &AppContext,
    prefix: &str,
    label_of: impl Fn(B) -> Option<&'static str>,
) -> Vec<(String, String)> {
    cells(|slot| {
        let chord = format!("{prefix}F{}", slot + 1);
        keymap
            .resolve_key_string(&chord)
            .and_then(&label_of)
            .or_else(|| {
                context
                    .resolver
                    .resolve_for_key_string(&chord)
                    .filter(|action| is_global(*action))
                    .and_then(action_label)
            })
            .map(t)
            .unwrap_or_default()
    })
}

/// The viewer's label of `command`: F4 names the mode it switches to, and
/// an image hides the keys that only work on text.
fn viewer_label(vw: &ViewerState, command: ViewerAction) -> Option<&'static str> {
    match command {
        ViewerAction::ToggleHex | ViewerAction::Search | ViewerAction::Encoding
            if vw.mode == ViewerMode::Image =>
        {
            None
        }
        ViewerAction::ToggleHex if vw.mode == ViewerMode::Hex => Some("fkey_vw_text"),
        other => other.def().fkey,
    }
}

/// `(key number, label)` cells of the twelve F-keys, labels produced by
/// `label` from the slot index (empty for an unlabeled key).
fn cells(label: impl Fn(usize) -> String) -> Vec<(String, String)> {
    (0..12).map(|i| ((i + 1).to_string(), label(i))).collect()
}

/// The cells shown for the active screen and held modifier keys.
fn bar_cells(context: &AppContext, state: &AppState) -> Vec<(String, String)> {
    let modifiers = bar_modifiers(state);
    let prefix = modifier_prefix(modifiers);
    match Some(state.screens.active()) {
        Some(Screen::Editor(_)) => {
            screen_cells(&context.resolver.editor, context, &prefix, |c| c.def().fkey)
        }
        Some(Screen::Viewer(vw)) => screen_cells(&context.resolver.viewer, context, &prefix, |c| {
            viewer_label(vw, c)
        }),
        Some(Screen::Terminal(ts)) => {
            screen_cells(&context.resolver.terminal, context, &prefix, |c| match c {
                TerminalAction::Kill if !ts.is_running() => None,
                other => other.def().fkey,
            })
        }
        _ => {
            let mut row = keymap_cells(context, &prefix);
            if modifiers == KeyModifiers::SHIFT && is_dev_plugin_dir(context, state) {
                row[10].1 = t("plugin_install_dev");
            }
            row
        }
    }
}

/// Modifiers whose row the bar shows.
fn bar_modifiers(state: &AppState) -> KeyModifiers {
    state.key_bar.pinned.unwrap_or(state.key_bar.held)
}

/// `Shift+F11` installs the plugin under the cursor in developer mode.
/// Plugins are local folders: the current one is checked in its listing,
/// the folder under the cursor on the disk (one lookup, local panels only).
fn is_dev_plugin_dir(context: &AppContext, state: &AppState) -> bool {
    context.config.settings.plugins_developer_mode && {
        let active_panel = state.get_active_panel();
        active_panel.source.is_local()
            && (active_panel
                .entries
                .iter()
                .any(|e| !e.is_dir && e.name == "manifest.toml")
                || active_panel
                    .entries
                    .get(active_panel.cursor_index)
                    .is_some_and(|e| e.is_dir && e.path.join("manifest.toml").exists()))
    }
}

/// Label part of a cell `width` columns wide: a space, then `text` clipped
/// to the remaining columns by display width (whole graphemes, so `Menú` or a
/// CJK label is never cut mid-character) and padded to at least `" {:<6}"`.
fn cell_label(text: &str, width: usize) -> String {
    let room = width.saturating_sub(1);
    let mut clipped = String::new();
    let mut used = 0;
    for g in text.graphemes(true) {
        let w = grapheme_width(g);
        if used + w > room {
            break;
        }
        clipped.push_str(g);
        used += w;
    }
    format!(" {}", pad_to_width(&clipped, room.max(6)))
}

pub fn render_fkeys(f: &mut Frame, area: Rect, context: &AppContext, state: &AppState) {
    let theme = &context.theme();
    let fkeys = bar_cells(context, state);

    // Divide the row into 12 equal columns
    let constraints = vec![Constraint::Ratio(1, 12); 12];
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(constraints)
        .split(area);

    let num_style = Style::default().bg(theme.fkey_bg).fg(theme.fkey_num_fg);

    let text_style = Style::default().bg(theme.ui.muted).fg(theme.fkey_text_fg);

    let modifiers = bar_modifiers(state);
    for (i, (num, text)) in fkeys.iter().enumerate() {
        let block_area = columns[i];
        crate::ui::hit::register(
            block_area,
            crate::ui::hit::HitTarget::FKey {
                number: i as u8 + 1,
                modifiers,
            },
        );

        // Compose block as " 1 Help   "
        let number = format!(" {:>2}", num);
        let label_width = usize::from(block_area.width).saturating_sub(number.len());
        let line = Line::from(vec![
            Span::styled(number, num_style),
            Span::styled(cell_label(text, label_width), text_style),
        ]);

        let paragraph = Paragraph::new(line);
        f.render_widget(paragraph, block_area);
    }

    // Update-available badge: render on top of the last fkey cell
    if state.update.available.is_some() {
        let last_col = columns[11];
        // Build the badge text (fits in the 9-char fkey cell)
        let badge = Span::styled(
            t("fkey_update_badge"),
            Style::default()
                .fg(theme.ui.badge_fg)
                .bg(theme.ui.warning)
                .add_modifier(Modifier::BOLD),
        );
        let badge_line = Line::from(badge);
        let badge_paragraph = Paragraph::new(badge_line);
        // Overlay on the last (F12) key column
        f.render_widget(badge_paragraph, last_col);
        crate::ui::hit::register(
            last_col,
            crate::ui::hit::HitTarget::Action(Action::CheckForUpdates),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::editor::EditorState;
    use crate::config::AppConfig;
    use std::path::PathBuf;

    fn label(cells: &[(String, String)], key: usize) -> &str {
        &cells[key - 1].1
    }

    fn panel_cells(modifiers: KeyModifiers) -> Vec<(String, String)> {
        let context = AppContext::new(AppConfig::default());
        let mut state = AppState::new(PathBuf::from("."), PathBuf::from("."));
        state.key_bar.pinned = Some(modifiers);
        bar_cells(&context, &state)
    }

    #[test]
    fn editor_bar_shows_save_as_with_shift() {
        let context = AppContext::new(AppConfig::default());
        let mut state = AppState::new(PathBuf::from("."), PathBuf::from("."));
        state.push_screen(Screen::Editor(Box::new(EditorState::from_text("x"))));
        let plain = bar_cells(&context, &state);
        assert_eq!(label(&plain, 2), t("fkey_ed_save"));
        assert_eq!(label(&plain, 3), t("fkey_ed_next"));
        assert_eq!(label(&plain, 4), t("fkey_ed_hex"));
        state.key_bar.pinned = Some(KeyModifiers::SHIFT);
        let shifted = bar_cells(&context, &state);
        assert_eq!(label(&shifted, 2), t("fkey_ed_save_as"));
        assert_eq!(label(&shifted, 7), t("fkey_ed_next"));
        assert_eq!(label(&shifted, 1), "");
    }

    #[test]
    fn shift_f11_installs_a_plugin_folder_in_developer_mode() {
        let mut config = AppConfig::default();
        config.settings.plugins_developer_mode = true;
        let context = AppContext::new(config);
        let mut state = AppState::new(PathBuf::from("."), PathBuf::from("."));
        state.key_bar.pinned = Some(KeyModifiers::SHIFT);
        let plain = label(&bar_cells(&context, &state), 11).to_string();
        assert_ne!(plain, t("plugin_install_dev"));
        // The plugin's manifest is in the listing of the current folder.
        let panel = state.panels.side_mut(state.panels.active);
        panel.entries.push(crate::fs::FileEntry {
            name: "manifest.toml".into(),
            path: PathBuf::from("./manifest.toml"),
            size: 1,
            is_dir: false,
            is_symlink: false,
            modified: None,
            ..Default::default()
        });
        assert_eq!(
            label(&bar_cells(&context, &state), 11),
            t("plugin_install_dev")
        );
    }

    #[test]
    fn cell_labels_are_clipped_by_display_width() {
        // Regression: Spanish F9 showed "Men" instead of "Menú".
        assert_eq!(cell_label("Menú", 5), " Menú  ");
        assert_eq!(cell_label("Menú", 5).trim_end(), " Menú");
        assert_eq!(cell_label("Renombrar", 7).trim_end(), " Renomb");
        // Wide (2-column) characters are never split.
        assert_eq!(cell_label("メニュー", 6).trim_end(), " メニ");
        assert_eq!(cell_label("Ayuda", 0).trim_end(), "");
    }

    #[test]
    fn spanish_bar_cell_shows_the_whole_menu_label() {
        // F9 in a 120-column terminal: 10 columns, " 9" plus the label.
        let es: crate::config::localization::types::LanguageFile =
            toml::from_str(include_str!("../../lang/es.toml")).unwrap();
        let menu = &es.translations["fkey_menu"];
        assert_eq!(menu, "Menú");
        assert_eq!(cell_label(menu, 10 - 3).trim(), "Menú");
    }

    #[test]
    fn every_row_has_twelve_numbered_cells() {
        let cells = panel_cells(KeyModifiers::NONE);
        assert_eq!(cells.len(), 12);
        assert_eq!(cells[11].0, "12");
    }

    #[test]
    fn panel_rows_follow_the_keymap() {
        let plain = panel_cells(KeyModifiers::NONE);
        assert_eq!(label(&plain, 5), t("fkey_copy"));
        assert_eq!(label(&plain, 11), t("fkey_plugin"), "F11: Far's plugins");
        let shift = panel_cells(KeyModifiers::SHIFT);
        assert_eq!(label(&shift, 1), t("fkey_sh_pack"));
        assert_eq!(label(&shift, 6), t("fkey_rename"));
        let ctrl = panel_cells(KeyModifiers::CONTROL);
        assert_eq!(label(&ctrl, 3), t("fkey_ctrl_name"));
        let alt = panel_cells(KeyModifiers::ALT);
        assert_eq!(label(&alt, 7), t("fkey_alt_find"));
        assert_eq!(label(&alt, 12), t("fkey_alt_foldhs"));
    }

    #[test]
    fn every_bound_function_key_has_a_label() {
        let context = AppContext::new(AppConfig::default());
        let unlabeled: Vec<String> = context
            .resolver
            .rows()
            .iter()
            .map(|row| (row.seq.to_string(), row.command))
            .filter(|(chord, _)| {
                let key = chord.rsplit('+').next().unwrap_or_default();
                key.len() > 1 && key.starts_with('F') && key[1..].parse::<u8>().is_ok()
            })
            .filter(|(_, action)| action_label(*action).is_none())
            .map(|(chord, action)| format!("{chord} {action:?}"))
            .collect();
        assert!(unlabeled.is_empty(), "F-keys without label: {unlabeled:?}");
    }
}
