//! Delivers a finished folder comparison on the UI thread.

use super::ScanPurpose;
use crate::app::state::popup::CompareFoldersResult;
use crate::app::state::popup::FolderScanProgress;
use crate::app::state::{ActivePanel, AppState, PopupType};
use crate::config::localization::t;
use crate::fs::CompareStatus;
use crate::fs::sync::{SyncError, SyncItem, compare_entries};

/// Drains the folder-scan job; returns `true` when it finished this call.
pub fn poll_folder_scan(state: &mut AppState) -> bool {
    let Some(outcome) = state.folder_scan.job.poll() else {
        if state.folder_scan.is_running() {
            // Progress ticks: keep the counters moving.
            state.mark_ui_dirty();
        }
        return false;
    };
    let purpose = state.folder_scan.purpose.take();
    let both_panels = state.prefs.compare_mark_both_panels;
    if matches!(
        state.dialogs.top(),
        Some(PopupType::FolderScanProgress(FolderScanProgress))
    ) {
        state.dialogs.pop();
    }
    // Listed in the panels' name order ("treat digits as numbers").
    let natural = state.natural_sort();
    let outcome = outcome.map(|mut items| {
        items.sort_by(|a, b| {
            crate::fs::list::compare_names(
                &a.rel_path.to_string_lossy(),
                &b.rel_path.to_string_lossy(),
                natural,
                false,
            )
        });
        items
    });
    match (outcome, purpose) {
        (Ok(items), Some(ScanPurpose::Compare)) => show_compare(state, &items, both_panels),
        (Ok(items), Some(ScanPurpose::Sync)) => {
            if let Some(PopupType::SyncDirs(dialog)) = state.dialogs.top_mut() {
                dialog.show_review(items);
            }
        }
        (Ok(_), None) | (Err(SyncError::Cancelled), _) => {}
        (Err(err), _) => state.dialogs.push(PopupType::error(
            t("error_compare_failed").replace("{}", &err.to_string()),
        )),
    }
    state.mark_ui_dirty();
    true
}

/// Tags the differing top-level entries and lists them: in the left
/// panel what exists only there or differs, and with `both_panels` the
/// same in the right panel.
fn show_compare(state: &mut AppState, items: &[SyncItem], both_panels: bool) {
    let diff = compare_entries(items);
    let tag = |state: &mut AppState, side: ActivePanel, only_here: CompareStatus| {
        let panel = state.panels.side_mut(side);
        for entry in diff
            .iter()
            .filter(|e| e.status == only_here || e.status == CompareStatus::Different)
        {
            if let Some(e) = panel.entries.iter().find(|e| e.name == entry.name)
                && panel.selected_paths.insert(e.path.clone())
            {
                panel.selection_order.push(e.path.clone());
            }
        }
    };
    tag(state, ActivePanel::Left, CompareStatus::OnlyLeft);
    if both_panels {
        tag(state, ActivePanel::Right, CompareStatus::OnlyRight);
    }
    state
        .dialogs
        .replace(PopupType::CompareFoldersResult(CompareFoldersResult {
            diff,
            cursor_idx: 0,
        }));
}
