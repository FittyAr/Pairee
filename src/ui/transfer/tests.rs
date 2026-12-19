//! The transfer bar, panel and conflict dialog, painted from the queue.
//! Jobs are put in the queue directly (no worker runs them): tests that
//! press keys or click while such a job "runs" tell the harness not to
//! wait for transfers.

use crate::app::state::{TransferTab, TransferViewMode};
use crate::config::localization::t;
use crate::fs::transfer::conflict::ConflictInfo;
use crate::fs::transfer::job::{
    TransferJob, TransferJobStatus, TransferOperation, TransferProgress,
};
use crate::fs::transfer::options::TransferOptions;
use crate::keybindings::Action;
use crate::test_harness::Harness;
use crate::ui::hit::HitTarget;

fn job(h: &Harness, operation: TransferOperation, name: &str) -> TransferJob {
    let source = h.left().join(name);
    TransferJob::new(
        operation,
        vec![source],
        h.right(),
        TransferOptions::default(),
    )
}

fn with_status(mut job: TransferJob, status: TransferJobStatus) -> TransferJob {
    job.status = status;
    job
}

/// A copy halfway through: `done` of `total` files, 45 % of the bytes.
fn running(h: &Harness, done: usize, total: usize) -> TransferJob {
    let mut job = with_status(
        job(h, TransferOperation::Copy, "a.txt"),
        TransferJobStatus::Transferring,
    );
    job.progress = Some(TransferProgress {
        current_file: h.left().join("a.txt").to_string_lossy().into_owned(),
        files_total: total,
        files_completed: done,
        bytes_total: 100,
        bytes_transferred: 45,
        ..Default::default()
    });
    job
}

/// Queues `jobs` (nothing runs them) and shows the transfers as `mode`.
fn queue(h: &mut Harness, jobs: Vec<TransferJob>, mode: TransferViewMode) {
    crate::app::transfer_submit::ensure_transfer_ui(&mut h.state);
    let ts = h.state.transfer.as_mut().expect("transfer state");
    for job in jobs {
        ts.engine.queue.enqueue(job);
    }
    ts.view_mode = mode;
    if mode == TransferViewMode::Expanded {
        h.state
            .dialogs
            .replace(crate::app::state::popup::TransferPanel);
    }
}

/// A key passphrase prompt as a background job would open it.
fn passphrase_prompt(key: &str) -> crate::app::state::popup::CredentialPrompt {
    crate::app::state::popup::CredentialPrompt {
        id: 1,
        kind: crate::credential_prompt::SecretKind::Passphrase,
        subject: key.into(),
        retry: false,
        input: Default::default(),
        button: Default::default(),
    }
}

/// A dialog opened over the expanded panel (a password prompt of a
/// remote copy) is painted over it: it has the keys.
#[test]
fn a_prompt_opened_over_the_expanded_panel_is_painted_on_top() {
    let mut h = Harness::new();
    let job = running(&h, 3, 10);
    queue(&mut h, vec![job], TransferViewMode::Expanded);
    h.state.dialogs.push(passphrase_prompt("/k/id_ed25519"));
    let screen = h.screen_text();
    assert!(screen.contains("/k/id_ed25519"), "{screen}");
    assert!(screen.contains(&t("credential_prompt_hint")), "{screen}");
}

/// The expanded panel replaced by another dialog goes back to the bar
/// instead of being painted over the dialog that has the keys.
#[test]
fn an_expanded_panel_replaced_by_a_message_goes_back_to_the_bar() {
    let mut h = Harness::new();
    h.without_waiting_for_transfers();
    let job = running(&h, 3, 10);
    queue(&mut h, vec![job], TransferViewMode::Expanded);
    h.state
        .dialogs
        .replace(crate::app::state::PopupType::info("Pushed"));
    h.pump();
    assert_eq!(
        h.state.transfer.as_ref().unwrap().view_mode,
        TransferViewMode::Minimized
    );
    h.assert_screen("Pushed");
    assert!(bar_hit(&mut h), "the bar is back");
}

fn bar_hit(h: &mut Harness) -> bool {
    h.render();
    let expand = HitTarget::Action(Action::ToggleTransferPanel);
    h.state
        .hits
        .first(|t| (*t == expand).then_some(()))
        .is_some()
}

#[test]
fn the_minimized_bar_shows_the_running_job_while_it_runs() {
    let mut h = Harness::new();
    let job = running(&h, 3, 10);
    let id = job.id;
    queue(&mut h, vec![job], TransferViewMode::Minimized);
    let screen = h.screen_text();
    assert!(screen.contains(&t("transfer_title")), "{screen}");
    assert!(screen.contains("3/10"), "{screen}");
    assert!(screen.contains("45%"), "{screen}");
    assert!(bar_hit(&mut h), "a click on the bar expands the panel");

    // Done: the bar (and its click target) goes away.
    let ts = h.state.transfer.as_ref().unwrap();
    ts.engine
        .queue
        .update_job(id, |j| j.status = TransferJobStatus::Completed);
    assert!(!bar_hit(&mut h));
    assert!(!h.screen_text().contains("3/10"));
}

#[test]
fn the_minimized_bar_stays_while_its_job_is_paused() {
    let mut h = Harness::new();
    let job = with_status(running(&h, 3, 10), TransferJobStatus::Paused);
    queue(&mut h, vec![job], TransferViewMode::Minimized);
    assert!(h.screen_text().contains("3/10"));
    assert!(bar_hit(&mut h), "a paused job can still be expanded");
}

#[test]
fn the_minimized_bar_expands_on_click_and_minimizes_again_while_a_job_runs() {
    let mut h = Harness::new();
    h.without_waiting_for_transfers();
    let job = running(&h, 3, 10);
    queue(&mut h, vec![job], TransferViewMode::Minimized);
    let (x, y) = h.hit_cell(|t| *t == HitTarget::Action(Action::ToggleTransferPanel));

    h.click(x, y);

    let ts = h.state.transfer.as_ref().unwrap();
    assert_eq!(ts.view_mode, TransferViewMode::Expanded);
    assert!(matches!(
        h.state.dialogs.top(),
        Some(crate::app::state::PopupType::TransferPanel(_))
    ));
    // Esc puts the panel back into the bar; the job keeps running.
    h.keys("Esc");
    assert_eq!(
        h.state.transfer.as_ref().unwrap().view_mode,
        TransferViewMode::Minimized
    );
    assert!(h.state.dialogs.top().is_none());
    assert!(bar_hit(&mut h), "the bar is back");
    // The toggle key opens and closes it as well.
    h.trigger("toggle_transfer_panel");
    assert_eq!(
        h.state.transfer.as_ref().unwrap().view_mode,
        TransferViewMode::Expanded
    );
    h.trigger("toggle_transfer_panel");
    assert_eq!(
        h.state.transfer.as_ref().unwrap().view_mode,
        TransferViewMode::Minimized
    );
}

#[test]
fn the_panels_keep_working_under_the_minimized_bar() {
    let mut h = Harness::new();
    h.write("work/left/a.txt", "a");
    h.write("work/left/b.txt", "b");
    h.reread();
    h.without_waiting_for_transfers();
    let job = running(&h, 1, 4);
    queue(&mut h, vec![job], TransferViewMode::Minimized);
    let before = h.state.get_active_panel().cursor_index;

    h.keys("Down");

    assert_eq!(h.state.get_active_panel().cursor_index, before + 1);
    assert!(h.screen_text().contains("1/4"), "the bar stays shown");
}

#[test]
fn waiting_for_transfers_ends_once_the_jobs_are_done() {
    let mut h = Harness::new();
    h.without_waiting_for_transfers();
    let job = running(&h, 1, 1);
    let id = job.id;
    queue(&mut h, vec![job], TransferViewMode::Minimized);
    let ts = h.state.transfer.as_ref().unwrap();
    ts.engine
        .queue
        .update_job(id, |j| j.status = TransferJobStatus::Completed);
    h.wait_for_transfers();
    assert!(!bar_hit(&mut h));
}

#[test]
fn the_expanded_panel_lists_jobs_and_inspects_the_selected_one() {
    let mut h = Harness::new();
    let copy = with_status(
        job(&h, TransferOperation::Copy, "a.txt"),
        TransferJobStatus::Completed,
    );
    let mut moved = with_status(
        job(&h, TransferOperation::Move, "b.txt"),
        TransferJobStatus::Failed,
    );
    moved.log_lines.push("cannot open b.txt".into());
    queue(&mut h, vec![copy, moved], TransferViewMode::Expanded);
    let screen = h.screen_text();
    assert!(screen.contains("#1 Copy - Completed"), "{screen}");
    assert!(screen.contains("#2 Move - Failed"), "{screen}");
    assert!(screen.contains("Dest: right"), "{screen}");
    assert!(screen.contains("Job status: Completed"), "{screen}");

    // The inspector follows the queue cursor and the selected tab.
    let ts = h.state.transfer.as_mut().unwrap();
    ts.queue_cursor = 1;
    ts.active_tab = TransferTab::Log;
    let screen = h.screen_text();
    assert!(screen.contains("Job status: Failed"), "{screen}");
    assert!(screen.contains("cannot open b.txt"), "{screen}");
}

#[test]
fn the_selected_transfer_option_stays_in_view_on_a_short_screen() {
    let mut h = Harness::builder().size(100, 30).build();
    let job = running(&h, 0, 1);
    queue(&mut h, vec![job], TransferViewMode::Expanded);
    let ts = h.state.transfer.as_mut().unwrap();
    ts.active_tab = TransferTab::Options;
    ts.options_cursor = 11;
    let last = t("transfer_opt_bandwidth").replace("{}", "");
    h.assert_screen(last.trim_end());
}

#[test]
fn the_jobs_scrollbar_counts_jobs_and_follows_the_list() {
    use crate::ui::scrollbar::ScrollTargetId;
    let mut h = Harness::builder().size(100, 30).build();
    let jobs = (0..12).map(|_| running(&h, 0, 1)).collect();
    queue(&mut h, jobs, TransferViewMode::Expanded);
    h.state.transfer.as_mut().unwrap().queue_cursor = 11;
    h.render();
    let bar = h
        .state
        .hits
        .scrollbars()
        .into_iter()
        .find(|b| b.id == ScrollTargetId::TransferJobs)
        .expect("twelve jobs overflow the list");
    let rows = bar.area.height as usize;
    assert_eq!(bar.viewport_len, rows / 3, "three rows per job");
    assert_eq!(bar.offset + bar.viewport_len, 12, "the last job is shown");
}

#[test]
fn an_empty_queue_says_how_to_start_a_transfer() {
    let mut h = Harness::new();
    queue(&mut h, Vec::new(), TransferViewMode::Expanded);
    h.assert_screen("No jobs in queue.");
    // Hidden: nothing of it is painted.
    h.state.transfer.as_mut().unwrap().view_mode = TransferViewMode::Hidden;
    h.assert_no_screen("No jobs in queue.");
}

#[test]
fn a_conflict_names_the_file_and_offers_the_answers() {
    let mut h = Harness::new();
    let job = running(&h, 0, 1);
    let id = job.id;
    queue(&mut h, vec![job], TransferViewMode::Expanded);
    let (src, dst) = (h.left().join("a.txt"), h.right().join("a.txt"));
    let conflict = ConflictInfo {
        src_path: src,
        dst_path: dst.clone(),
        src_size: 2,
        dst_size: 1,
        src_modified: None,
        dst_modified: None,
        identical: false,
    };
    h.state.transfer.as_mut().unwrap().active_conflict_info = Some((id, dst, conflict));
    let screen = h.screen_text();
    assert!(screen.contains("Conflict Detected"), "{screen}");
    assert!(screen.contains("a.txt"), "{screen}");
    assert!(screen.contains("[o] Overwrite"), "{screen}");
    assert!(screen.contains("[x] Cancel job"), "{screen}");
    // `r` renames only the incoming copy, and says so.
    assert!(screen.contains("[r] Rename copy"), "{screen}");
    // Clicks on the dialog stay in it, not on the job list underneath.
    let (x, y) = h.locate("[x] Cancel job");
    h.render();
    let hit = h.state.hits.at(x, y).expect("the dialog is recorded");
    assert_eq!(hit.target, HitTarget::PopupBody);
    // As wide as a line of answers, so none is split.
    let widest = t("transfer_conflict_keys")
        .lines()
        .map(crate::text_width::display_width)
        .max()
        .unwrap();
    assert_eq!(
        usize::from(hit.area.width),
        widest + 2,
        "the conflict dialog's own body"
    );
}

#[test]
fn a_conflict_wraps_long_paths_and_shows_both_whole() {
    let mut h = Harness::new();
    let job = running(&h, 0, 1);
    let id = job.id;
    queue(&mut h, vec![job], TransferViewMode::Expanded);
    let deep = |root: std::path::PathBuf| {
        root.join("a-rather-long-folder-name")
            .join("another-long-folder-name")
            .join("last.txt")
    };
    let (src, dst) = (deep(h.left()), deep(h.right()));
    let (src_text, dst_text) = (src.display().to_string(), dst.display().to_string());
    let conflict = ConflictInfo {
        src_path: src,
        dst_path: dst.clone(),
        src_size: 2,
        dst_size: 1,
        src_modified: None,
        dst_modified: None,
        identical: false,
    };
    h.state.transfer.as_mut().unwrap().active_conflict_info = Some((id, dst, conflict));
    let screen = h.screen_text();
    // Both paths are shown whole: the dialog's rows, read in order, hold
    // each one (wherever it wraps, which depends on the temporary folder).
    let rows: Vec<Vec<char>> = screen.lines().map(|line| line.chars().collect()).collect();
    let (row, col) = rows
        .iter()
        .enumerate()
        .find_map(|(i, line)| {
            let text: String = line.iter().collect();
            text.find("Source:")
                .map(|byte| (i, text[..byte].chars().count()))
        })
        .expect("the conflict dialog");
    let width = rows[row][col..]
        .iter()
        .position(|&c| c == '│')
        .expect("the dialog's right border");
    let body: String = rows
        .iter()
        .filter(|line| line.len() >= col + width)
        .map(|line| {
            line[col..col + width]
                .iter()
                .collect::<String>()
                .trim_end()
                .to_string()
        })
        .collect();
    assert!(body.contains(&src_text), "{src_text}\n{screen}");
    assert!(body.contains(&dst_text), "{dst_text}\n{screen}");
    assert!(screen.contains("Size: 2 B"), "{screen}");
    assert!(screen.contains("Size: 1 B"), "{screen}");
    assert!(screen.contains("[x] Cancel job"), "{screen}");
}

#[test]
fn summarized_paths_keep_the_folder_and_the_name() {
    use crate::ui::transfer::panel::summarize_path;
    let sep = std::path::MAIN_SEPARATOR;
    let path = std::path::Path::new("deep").join("folder").join("file.txt");
    assert_eq!(summarize_path(&path), format!("..{sep}folder{sep}file.txt"));
    assert_eq!(summarize_path(std::path::Path::new("file.txt")), "file.txt");
}

#[test]
fn the_inspector_footer_shows_every_key() {
    let mut h = Harness::builder().size(150, 44).build();
    let job = running(&h, 0, 1);
    queue(&mut h, vec![job], TransferViewMode::Expanded);
    let screen = h.screen_text();
    for entry in t("transfer_footer_keys").split("  ") {
        assert!(
            screen.contains(entry.trim()),
            "{entry:?} missing:\n{screen}"
        );
    }
}
