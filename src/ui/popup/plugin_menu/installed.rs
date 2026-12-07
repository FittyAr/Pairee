use super::detail::{field_line, pane_block, render_details, row_style, text_style};
use super::{Pane, spinner_frame};
use crate::app::state::PluginMenuState;
use crate::config::localization::t;
use crate::plugin::installed::InstalledPlugin;
use ratatui::{
    Frame,
    style::{Modifier as StyleModifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, List, ListItem},
};

pub fn render_installed(f: &mut Frame, pane: &Pane, menu: &PluginMenuState) {
    let installed = menu.installed.as_slice();
    let loading = menu.installed_loading && installed.is_empty();
    // Scrolled to keep the cursor in view when there are more plugins than rows.
    let rows = pane.list_area.inner(ratatui::layout::Margin::new(1, 1));
    let start = crate::ui::scrollbar::centered_scroll(
        menu.cursor_idx,
        installed.len(),
        rows.height as usize,
    );

    let list_items = if loading {
        vec![ListItem::new(Line::from(vec![Span::styled(
            format!("  {} {}", spinner_frame(), menu.installed_loading_status),
            Style::default().fg(pane.theme.ui.warning),
        )]))]
    } else {
        installed
            .iter()
            .enumerate()
            .skip(start)
            .map(|(i, plugin)| plugin_item(pane, plugin, i == menu.cursor_idx))
            .collect()
    };
    let list = List::new(list_items).block(pane_block(pane, t("plugin_title")));
    f.render_widget(list, pane.list_area);
    if !loading {
        crate::ui::popup::kit::mouse::list_rows(rows, start, installed.len(), menu.cursor_idx);
    }

    if loading {
        render_loading(f, pane, &menu.installed_loading_status);
        return;
    }
    let detail_lines = match installed.get(menu.cursor_idx) {
        Some(plugin) => plugin_details(pane, plugin),
        None if installed.is_empty() => vec![Line::from(Span::styled(
            t("plugin_no_selected"),
            Style::default().fg(pane.theme.ui.muted),
        ))],
        None => Vec::new(),
    };
    render_details(f, pane, detail_lines);
}

/// `name vX [M][P][T|U][off][▲]` row: copied by hand, pinned,
/// trusted/untrusted, disabled, update available.
fn plugin_item(pane: &Pane, plugin: &InstalledPlugin, selected: bool) -> ListItem<'static> {
    let manual_badge = if plugin.manual { " [M]" } else { "" };
    let pin_badge = if plugin.pinned { " [P]" } else { "" };
    let off_badge = if plugin.enabled { "" } else { " [-]" };
    let trust_badge = if plugin.trusted { " [T]" } else { " [U]" };
    let update_badge = if plugin.update_available.is_some() {
        " [▲]"
    } else {
        ""
    };
    ListItem::new(Line::from(vec![Span::styled(
        format!(
            "  {} v{}{}{}{}{}{}",
            plugin.name,
            plugin.version,
            manual_badge,
            pin_badge,
            trust_badge,
            off_badge,
            update_badge
        ),
        row_style(pane, selected),
    )]))
}

/// Indeterminate gauge and status line while the plugin list loads.
fn render_loading(f: &mut Frame, pane: &Pane, loading_status: &str) {
    let status = if loading_status.is_empty() {
        t("plugin_dev_progress_loading_index")
    } else {
        loading_status.to_string()
    };
    let gauge = Gauge::default()
        .block(Block::default().borders(Borders::NONE))
        .gauge_style(
            Style::default()
                .fg(pane.theme.selection_bg)
                .bg(pane.theme.popup_bg),
        )
        .ratio(0.0)
        .label("");
    f.render_widget(gauge, pane.detail_area);
    let status_line = Line::from(Span::styled(
        format!("{} {}", spinner_frame(), status),
        Style::default().fg(pane.theme.ui.warning),
    ));
    render_details(f, pane, vec![status_line]);
}

/// `title (chord)` of each command `plugin` declares, with the key it has
/// in the live keymap (or none when the preset already used it).
fn key_summary(plugin: &str) -> String {
    use crate::keybindings::{plugin_commands, published};
    let items: Vec<String> = plugin_commands::active()
        .into_iter()
        .filter(|(_, c)| c.plugin == plugin)
        .map(|(_, c)| {
            let chord = published::chord_for(&c.keymap_id())
                .unwrap_or_else(|| t("plugin_detail_key_unbound"));
            format!("{} ({chord})", c.title)
        })
        .collect();
    if items.is_empty() {
        t("plugin_detail_commands_none")
    } else {
        items.join(", ")
    }
}

/// Name, version, trust, pin, commands, keys and update state of `plugin`.
fn plugin_details(pane: &Pane, plugin: &InstalledPlugin) -> Vec<Line<'static>> {
    let pick = |flag: bool, yes: &str, no: &str| t(if flag { yes } else { no });
    let commands = if plugin.commands.is_empty() {
        t("plugin_detail_commands_none")
    } else {
        plugin.commands.join(", ")
    };
    let mut lines = vec![
        field_line(pane, "plugin_detail_name", plugin.name.clone()),
        field_line(pane, "plugin_detail_version", plugin.version.clone()),
        field_line(
            pane,
            "plugin_detail_source",
            pick(
                plugin.manual,
                "plugin_detail_source_manual",
                "plugin_detail_source_lock",
            ),
        ),
        field_line(
            pane,
            "plugin_detail_trust",
            pick(
                plugin.trusted,
                "plugin_detail_trusted_desc",
                "plugin_detail_untrusted_desc",
            ),
        ),
        field_line(
            pane,
            "plugin_detail_enabled",
            pick(
                plugin.enabled,
                "plugin_detail_enabled_yes",
                "plugin_detail_enabled_no",
            ),
        ),
        field_line(
            pane,
            "plugin_detail_secure_mode",
            pick(
                plugin.secure_mode,
                "plugin_detail_secure_mode_on",
                "plugin_detail_secure_mode_off",
            ),
        ),
        field_line(
            pane,
            "plugin_detail_pinned",
            pick(
                plugin.pinned,
                "plugin_detail_pinned_yes",
                "plugin_detail_pinned_no",
            ),
        ),
        field_line(pane, "plugin_detail_commands", commands),
        field_line(pane, "plugin_detail_keys", key_summary(&plugin.name)),
        field_line(
            pane,
            "plugin_detail_settings",
            match plugin.settings {
                0 => t("plugin_detail_settings_none"),
                n => t("plugin_detail_settings_count").replacen("{}", &n.to_string(), 1),
            },
        ),
    ];
    lines.push(match &plugin.update_available {
        Some(new_ver) => {
            let text = text_style(pane);
            Line::from(vec![
                Span::styled(
                    t("plugin_detail_update_avail"),
                    text.add_modifier(StyleModifier::BOLD)
                        .fg(pane.theme.ui.warning),
                ),
                Span::styled(
                    format!("v{}{}", new_ver, t("plugin_detail_press_update")),
                    text.fg(pane.theme.ui.warning),
                ),
            ])
        }
        None if plugin.manual => field_line(
            pane,
            "plugin_detail_update_status",
            t("plugin_detail_update_manual"),
        ),
        None => field_line(
            pane,
            "plugin_detail_update_status",
            t("plugin_detail_up_to_date"),
        ),
    });
    lines
}
