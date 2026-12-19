use super::terminal_screen::terminal_output_text;
use crate::app::context::AppContext;
use crate::app::state::popup::CommandPalette;
use crate::app::state::popup::RenamePrompt;
use crate::app::state::types::TerminalState;
use crate::app::state::{AppState, PopupType, Screen};
use crate::config::AppConfig;
use crate::fs::FileEntry;
use crate::ui::draw_ui;
use ratatui::style::Color;
use ratatui::text::Text;
use ratatui::{Terminal, backend::TestBackend, layout::Rect};
use std::path::PathBuf;

fn test_app() -> (AppContext, AppState) {
    let config = AppConfig::default();
    let context = AppContext::new(config);
    let mut state = AppState::new(PathBuf::from("."), PathBuf::from("."));
    state
        .panels
        .side_mut(crate::app::state::ActivePanel::Left)
        .entries
        .push(FileEntry {
            name: "日本語ファイル.txt".into(),
            path: PathBuf::from("./日本語ファイル.txt"),
            size: 12,
            is_dir: false,
            is_symlink: false,
            modified: None,
            ..Default::default()
        });
    (context, state)
}

fn buffer_nonblank_count(terminal: &Terminal<TestBackend>) -> usize {
    terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .filter(|cell| cell.symbol() != " ")
        .count()
}

fn buffer_joined(terminal: &Terminal<TestBackend>) -> String {
    terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect()
}

#[test]
fn draw_ui_fills_standard_size() {
    let (context, state) = test_app();
    let backend = TestBackend::new(80, 24);
    let mut terminal = Terminal::new(backend).expect("test terminal");
    terminal
        .draw(|f| draw_ui(f, &context, &state))
        .expect("draw 80x24");
    assert!(
        buffer_nonblank_count(&terminal) > 10,
        "dual-panel frame should paint more than a blank screen"
    );
}

#[test]
fn draw_ui_survives_resize_and_tiny_frame() {
    let (context, state) = test_app();
    let backend = TestBackend::new(80, 24);
    let mut terminal = Terminal::new(backend).expect("test terminal");
    terminal
        .draw(|f| draw_ui(f, &context, &state))
        .expect("draw 80x24");

    terminal
        .resize(Rect::new(0, 0, 40, 12))
        .expect("resize 40x12");
    terminal
        .draw(|f| draw_ui(f, &context, &state))
        .expect("draw 40x12");

    terminal
        .resize(Rect::new(0, 0, 10, 5))
        .expect("resize tiny");
    terminal
        .draw(|f| draw_ui(f, &context, &state))
        .expect("draw 10x5");

    terminal
        .resize(Rect::new(0, 0, 120, 40))
        .expect("resize wide");
    terminal
        .draw(|f| draw_ui(f, &context, &state))
        .expect("draw 120x40");
    assert!(buffer_nonblank_count(&terminal) > 10);
}

#[test]
fn draw_ui_rename_prompt_does_not_panic() {
    let (context, mut state) = test_app();
    state.dialogs.replace(RenamePrompt {
        input: "nuevo.txt".into(),
        original: "old.txt".into(),
        src_path: PathBuf::from("./old.txt"),
        parent_dir: PathBuf::from("."),
        cursor_idx: 0,
    });
    let backend = TestBackend::new(80, 24);
    let mut terminal = Terminal::new(backend).expect("test terminal");
    terminal
        .draw(|f| draw_ui(f, &context, &state))
        .expect("draw rename overlay");
    assert!(buffer_nonblank_count(&terminal) > 10);
}

#[test]
fn draw_ui_shortcuts_modal_lists_live_chords() {
    let (context, mut state) = test_app();
    crate::app::shortcuts::open(&mut state, &context);
    let backend = TestBackend::new(120, 40);
    let mut terminal = Terminal::new(backend).expect("test terminal");
    terminal
        .draw(|f| draw_ui(f, &context, &state))
        .expect("draw shortcuts modal");
    let painted = buffer_joined(&terminal);
    assert!(
        painted.contains(&crate::config::localization::t("shortcuts_title")),
        "modal title missing, got {painted:?}"
    );
    assert!(
        painted.contains("Alt+F1") && painted.contains("Change drive"),
        "live keymap rows missing, got {painted:?}"
    );
}

#[test]
fn draw_ui_prefix_hud_while_sequence_ongoing() {
    let mut config = AppConfig::default();
    config.keybindings.set_override("all", "about", "Alt+q x");
    config.keybindings.set_override("all", "help", "Alt+q h");
    let mut context = AppContext::new(config);
    let state = AppState::new(PathBuf::from("."), PathBuf::from("."));
    let alt_q = crossterm::event::KeyEvent::new(
        crossterm::event::KeyCode::Char('q'),
        crossterm::event::KeyModifiers::ALT,
    );
    assert_eq!(context.resolver.resolve(alt_q), None);
    assert!(context.resolver.is_ongoing());

    let backend = TestBackend::new(80, 24);
    let mut terminal = Terminal::new(backend).expect("test terminal");
    terminal
        .draw(|f| draw_ui(f, &context, &state))
        .expect("draw prefix HUD");
    let painted = buffer_joined(&terminal);
    assert!(
        painted.contains("Prefix") || painted.contains("about") || painted.contains("help"),
        "prefix HUD should show remaining chords, got {painted:?}"
    );
}

fn span_has_fg(text: &Text, needle: &str, color: Color) -> bool {
    text.lines.iter().any(|line| {
        line.spans
            .iter()
            .any(|span| span.content.contains(needle) && span.style.fg == Some(color))
    })
}

fn text_plain(text: &Text) -> String {
    text.lines
        .iter()
        .map(|line| {
            line.spans
                .iter()
                .map(|span| span.content.as_ref())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn terminal_output_parses_sgr_red() {
    let lines = vec!["\x1b[31mred\x1b[0m".to_string()];
    let text = terminal_output_text(&lines, 10);
    assert!(
        span_has_fg(&text, "red", Color::Red),
        "expected SGR 31 to paint 'red' as Color::Red, got {:?}",
        text.lines
    );
    assert!(!text_plain(&text).contains('\u{1b}'));
}

#[test]
fn terminal_output_keeps_sgr_across_visible_newlines() {
    let lines = vec!["\x1b[32mhello".to_string(), "world\x1b[0m".to_string()];
    let text = terminal_output_text(&lines, 10);
    assert!(
        span_has_fg(&text, "hello", Color::Green),
        "first line should stay green, got {:?}",
        text.lines
    );
    assert!(
        span_has_fg(&text, "world", Color::Green),
        "joined SGR should color the second line, got {:?}",
        text.lines
    );
}

#[test]
fn terminal_output_limits_to_last_max_lines() {
    let lines = vec!["hidden".to_string(), "visible".to_string()];
    let text = terminal_output_text(&lines, 1);
    let plain = text_plain(&text);
    assert!(plain.contains("visible"), "got {plain:?}");
    assert!(
        !plain.contains("hidden"),
        "viewport should drop older lines, got {plain:?}"
    );
}

/// A line longer than the screen wraps instead of being cut, and the
/// newest line stays at the bottom.
#[test]
fn terminal_output_lines_wrap() {
    let (context, mut state) = test_app();
    let mut ts = TerminalState::for_job("echo".into(), uuid::Uuid::new_v4(), 100);
    ts.output.push(format!("{}TAIL", "x".repeat(200)));
    ts.output.push("last line".into());
    ts.job_finished();
    state.push_screen(Screen::Terminal(ts));
    let backend = TestBackend::new(80, 24);
    let mut terminal = Terminal::new(backend).expect("test terminal");
    terminal
        .draw(|f| draw_ui(f, &context, &state))
        .expect("draw terminal screen");
    let painted: String = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect();
    assert!(painted.contains("TAIL"), "the end of the long line shows");
    assert!(painted.contains("last line"));
}

#[test]
fn draw_ui_terminal_screen_renders_ansi_without_escape_codes() {
    let (context, mut state) = test_app();
    let mut ts = TerminalState::for_job("echo".into(), uuid::Uuid::new_v4(), 100);
    ts.output.push("\x1b[31mred\x1b[0m".into());
    ts.output.push("plain".into());
    ts.job_finished();
    state.push_screen(Screen::Terminal(ts));
    let backend = TestBackend::new(80, 24);
    let mut terminal = Terminal::new(backend).expect("test terminal");
    terminal
        .draw(|f| draw_ui(f, &context, &state))
        .expect("draw terminal screen");

    let buf = terminal.backend().buffer();
    let painted: String = buf.content().iter().map(|cell| cell.symbol()).collect();
    assert!(
        painted.contains("red"),
        "terminal screen should show decoded text"
    );
    assert!(painted.contains("plain"));
    assert!(
        !painted.contains('\u{1b}') && !painted.contains("[31m"),
        "SGR escapes must not leak into the buffer, got a slice around red"
    );
    let has_red_cell = buf.content().iter().any(|cell| {
        cell.symbol() == "r" && cell.fg == Color::Red
            || cell.symbol() == "e" && cell.fg == Color::Red
    });
    assert!(
        has_red_cell,
        "decoded 'red' should be painted with Color::Red"
    );
}

#[test]
fn draw_ui_viewer_decodes_legacy_text_and_lists_encodings() {
    let (context, mut state) = test_app();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("latin1.txt");
    let (bytes, _, _) = encoding_rs::WINDOWS_1252
        .encode("Canción de la niña con su pingüino en la montaña.\nsegunda línea\n");
    std::fs::write(&path, &bytes).unwrap();
    state.open_viewer(path, &context.config.settings, false);
    let mut terminal = Terminal::new(TestBackend::new(100, 24)).expect("test terminal");
    terminal
        .draw(|f| draw_ui(f, &context, &state))
        .expect("draw viewer");
    let painted = buffer_joined(&terminal);
    assert!(painted.contains("pingüino"), "decoded as Windows-1252");
    assert!(
        painted.contains("windows-1252"),
        "encoding in the status line"
    );

    crate::app::input_popup::viewer::open_encoding_selector(&mut state);
    terminal
        .draw(|f| draw_ui(f, &context, &state))
        .expect("draw encoding list");
    let painted = buffer_joined(&terminal);
    assert!(painted.contains("UTF-16LE"), "selector lists encodings");
    assert!(painted.contains("ISO-8859-2"));
}

#[test]
fn draw_ui_palette_keeps_a_far_cursor_in_view_and_shows_keys() {
    let (context, mut state) = test_app();
    crate::app::actions::command_palette::open_palette(&mut state);
    let last = match state.dialogs.top_mut() {
        Some(PopupType::CommandPalette(CommandPalette {
            cursor_idx, items, ..
        })) => {
            *cursor_idx = items.len() - 1;
            items[items.len() - 1].0.clone()
        }
        other => panic!("expected palette, got {other:?}"),
    };
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).expect("test terminal");
    terminal
        .draw(|f| draw_ui(f, &context, &state))
        .expect("draw palette");
    let painted = buffer_joined(&terminal);
    assert!(painted.contains(&last), "{last} not in view: {painted:?}");
    assert!(
        painted.contains("(Ctrl+"),
        "title shows the palette key: {painted:?}"
    );
}

#[test]
fn help_keeps_a_far_document_in_view() {
    use crate::app::state::popup::Help;
    let (context, mut state) = test_app();
    let docs: Vec<(String, PathBuf)> = (0..60)
        .map(|i| (format!("doc{i:02}"), PathBuf::from(format!("{i}.md"))))
        .collect();
    state.dialogs.replace(Help {
        mode: 0,
        docs,
        plugin_docs: Vec::new(),
        active_tab: 0,
        cursor_idx: 59,
        scroll_y: 0,
        active_content: None,
        anchor: None,
        anchor_line: Default::default(),
    });
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).expect("test terminal");
    terminal
        .draw(|f| draw_ui(f, &context, &state))
        .expect("draw help");
    assert!(buffer_joined(&terminal).contains("doc59"));
    // The key hint has a row of its own, under the panes' bottom borders.
    let buf = terminal.backend().buffer();
    let hint = crate::config::localization::t("help_hint");
    let hint = hint.trim();
    let row = (0..30u16)
        .find(|&y| {
            let line: String = (0..100u16).map(|x| buf[(x, y)].symbol()).collect();
            line.contains(hint)
        })
        .expect("hint shown");
    let above: String = (0..100u16).map(|x| buf[(x, row - 1)].symbol()).collect();
    assert!(
        above.contains('└'),
        "pane borders above the hint: {above:?}"
    );
}

#[test]
fn menu_titles_under_the_clock_are_not_clickable() {
    use crate::ui::hit::HitTarget;
    let (mut context, mut state) = test_app();
    context.config.settings.interface_always_show_menu_bar = true;
    state.is_root = true;
    let mut terminal = Terminal::new(TestBackend::new(30, 10)).expect("test terminal");
    terminal
        .draw(|f| draw_ui(f, &context, &state))
        .expect("draw");
    // 20 columns of titles; the ROOT badge and the clock take the rest.
    let titles = state.hits.collect(|t| match t {
        HitTarget::MenuTitle(_) => Some(()),
        _ => None,
    });
    assert!(!titles.is_empty());
    for x in 20..30 {
        let hit = state.hits.at(x, 0).map(|h| h.target);
        assert!(!matches!(hit, Some(HitTarget::MenuTitle(_))), "column {x}");
    }
}

/// Entry rows the left panel registered in the last frame.
fn left_rows_shown(context: &AppContext, state: &AppState) -> usize {
    use crate::ui::hit::HitTarget;
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("test terminal");
    terminal.draw(|f| draw_ui(f, context, state)).expect("draw");
    state
        .hits
        .collect(|t| match t {
            HitTarget::PanelRow {
                side: crate::app::state::ActivePanel::Left,
                index,
            } => Some(*index),
            _ => None,
        })
        .len()
}

#[test]
fn brief_view_fills_every_row_of_both_columns() {
    use crate::app::state::{ActivePanel, PanelViewMode};
    let (context, mut state) = test_app();
    let panel = state.panels.side_mut(ActivePanel::Left);
    panel.entries = (0..200)
        .map(|i| FileEntry {
            name: format!("f{i}"),
            path: PathBuf::from(format!("./f{i}")),
            size: 0,
            is_dir: false,
            is_symlink: false,
            modified: None,
            ..Default::default()
        })
        .collect();
    panel.view_mode = PanelViewMode::Wide;
    let one_column = left_rows_shown(&context, &state);
    state.panels.side_mut(ActivePanel::Left).view_mode = PanelViewMode::Brief;
    assert_eq!(left_rows_shown(&context, &state), one_column * 2);
}
