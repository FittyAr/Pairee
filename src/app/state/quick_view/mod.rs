//! Quick view (passive panel preview).
//!
//! Cursor movement only *schedules* a load: after [`QUICK_VIEW_DEBOUNCE`]
//! without further movement, the preview is read by a background job
//! (`app::jobs`) with a size cap, and results are cached by
//! `(path, mtime, size)` so revisiting a file is instant.

pub mod cache;
pub mod load;
mod pdf;
pub mod plugin_preview;

#[cfg(test)]
mod tests;

use super::AppState;
use super::popup::{PopupType, QuickViewDialog};
use crate::app::jobs::JobSlot;
use crate::config::localization::t;
use crate::fs::FileEntry;
use cache::{PreviewCache, PreviewKey};
use load::{QUICK_VIEW_MAX_BYTES, QuickViewPreview};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Quiet period after the last cursor move before a preview is loaded.
pub const QUICK_VIEW_DEBOUNCE: Duration = Duration::from_millis(120);

/// Background loading state of the quick-view panel.
#[derive(Debug, Default)]
pub struct QuickViewState {
    job: JobSlot<(PreviewKey, Arc<QuickViewPreview>)>,
    /// Requested preview and when it was requested (debounce).
    pending: Option<(PreviewKey, Instant)>,
    cache: PreviewCache,
    /// Whether images were allowed by the last update, for the updates
    /// made when a listing arrives.
    allow_image: bool,
}

impl AppState {
    /// Points the quick view at the hovered/selected entry. Cheap: cached
    /// previews are shown at once, others are loaded by
    /// [`AppState::poll_quick_view`] once the cursor settles.
    pub fn update_quick_view_images(&mut self, allow_image: bool) {
        self.quick_view.allow_image = allow_image;
        if !self.panels.quick_view_active {
            return;
        }
        // Another dialog is in use (an action just opened it): the preview
        // comes back when it closes.
        let quick_view_shown = matches!(self.dialogs.top(), Some(PopupType::QuickViewPanel(_)));
        if self.dialogs.is_open() && !quick_view_shown {
            return;
        }
        let Some(entry) = self.quick_view_target() else {
            self.quick_view.pending = None;
            if quick_view_shown {
                self.dialogs.pop();
            }
            return;
        };
        emit_hover(&entry);
        if let Some(PopupType::QuickViewPanel(qv)) = self.dialogs.top()
            && qv.path == entry.path
        {
            return;
        }
        let key = PreviewKey {
            path: entry.path.clone(),
            modified: entry.modified,
            size: entry.size,
            allow_image,
        };
        plugin_preview::run_plugin_previewers(&entry.path, self.preload_ahead());
        match self.quick_view.cache.get(&key) {
            Some(preview) => {
                self.quick_view.pending = None;
                self.quick_view.job.cancel();
                self.show_quick_view(entry.path, preview.content.clone(), preview.image.clone());
            }
            None => {
                self.show_quick_view(entry.path, vec![t("quickview_loading")], None);
                self.quick_view.pending = Some((key, Instant::now()));
            }
        }
    }

    /// A new listing of the active panel arrived: the entry under the
    /// cursor may be another one (entering or leaving a folder updates the
    /// quick view before the new listing is read). Points the quick view,
    /// and its plugin widget, at the new target when it changed.
    pub(crate) fn retarget_quick_view(&mut self) {
        if !self.panels.quick_view_active {
            return;
        }
        if let Some(PopupType::QuickViewPanel(qv)) = self.dialogs.top()
            && self.quick_view_target().is_some_and(|e| e.path == qv.path)
        {
            return;
        }
        self.update_quick_view_images(self.quick_view.allow_image);
    }

    /// Starts debounced loads and applies finished ones. Returns `true` when
    /// the preview changed.
    pub fn poll_quick_view(&mut self) -> bool {
        let mut changed = false;
        if let Some((key, preview)) = self.quick_view.job.poll() {
            self.quick_view
                .cache
                .insert(key.clone(), Arc::clone(&preview));
            changed = show_preview(self, &key, &preview);
        }
        let due = self
            .quick_view
            .pending
            .as_ref()
            .is_some_and(|(_, at)| at.elapsed() >= QUICK_VIEW_DEBOUNCE);
        if due && let Some((key, _)) = self.quick_view.pending.take() {
            let vfs = self.vfs_of_listed(&key.path);
            self.quick_view.job.start(move |_| {
                let preview = load::load_preview(
                    vfs.as_ref(),
                    &key.path,
                    key.allow_image,
                    QUICK_VIEW_MAX_BYTES,
                );
                (key, Arc::new(preview))
            });
            // Inline execution (no runtime) may already be done.
            changed |= self.poll_quick_view();
        }
        if changed {
            self.mark_ui_dirty();
        }
        changed
    }

    /// First selected entry, else the entry under the cursor.
    fn quick_view_target(&self) -> Option<FileEntry> {
        let active = self.get_active_panel();
        match active.selection_order.first() {
            Some(path) => active.entries.iter().find(|e| &e.path == path).cloned(),
            None => active.entries.get(active.cursor_index).cloned(),
        }
    }

    /// The files after the cursor that plugin previewers prepare ahead.
    fn preload_ahead(&self) -> Vec<std::path::PathBuf> {
        let active = self.get_active_panel();
        active
            .entries
            .iter()
            .skip(active.cursor_index + 1)
            .filter(|e| !e.is_dir)
            .take(plugin_preview::PRELOAD_AHEAD)
            .map(|e| e.path.clone())
            .collect()
    }

    fn show_quick_view(
        &mut self,
        path: std::path::PathBuf,
        content: Vec<String>,
        image_data: Option<Arc<image::DynamicImage>>,
    ) {
        self.dialogs
            .replace(PopupType::QuickViewPanel(Box::new(QuickViewDialog {
                path,
                content,
                scroll: 0,
                image_data,
                plugin: None,
            })));
    }
}

/// Shows `preview` if the quick view still targets `key.path`. Under a
/// dialog or notification (still drawn behind it) the quick view is
/// updated where it is, leaving the dialogs over it as they are.
fn show_preview(state: &mut AppState, key: &PreviewKey, preview: &QuickViewPreview) -> bool {
    let covered = state.dialogs.depth() > 1;
    if covered {
        let quick_view = state.dialogs.iter_mut().find_map(|popup| match popup {
            PopupType::QuickViewPanel(qv) if qv.path == key.path && qv.plugin.is_none() => Some(qv),
            _ => None,
        });
        let Some(qv) = quick_view else {
            return false;
        };
        qv.content = preview.content.clone();
        qv.image_data = preview.image.clone();
        qv.scroll = 0;
        return true;
    }
    let still_wanted = match state.dialogs.top() {
        Some(PopupType::QuickViewPanel(qv)) => qv.path == key.path && qv.plugin.is_none(),
        None => true,
        _ => false,
    };
    if still_wanted && state.panels.quick_view_active {
        state.show_quick_view(
            key.path.clone(),
            preview.content.clone(),
            preview.image.clone(),
        );
    }
    still_wanted
}

/// Fires the plugin `on_hover` hook (no-op outside a Tokio runtime).
fn emit_hover(entry: &FileEntry) {
    let Ok(handle) = tokio::runtime::Handle::try_current() else {
        return;
    };
    let payload = serde_json::json!({
        "path": entry.path.to_string_lossy(),
        "is_dir": entry.is_dir,
        "size": entry.size,
    });
    handle.spawn(async move {
        crate::plugin::hooks::emit_event("on_hover", payload).await;
    });
}
