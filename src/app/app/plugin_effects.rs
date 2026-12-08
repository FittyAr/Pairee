//! What plugins change besides answering their own requests: the keymap
//! (a plugin loaded or unloaded its commands) and the actions they fire
//! with `pairee.emit`, and the trust an install reset.

use crate::app::actions::handle_action;
use crate::app::context::AppContext;
use crate::app::state::AppState;
use crate::keybindings::{KeybindingResolver, plugin_commands};
use crate::terminal::TerminalBackend;

pub async fn apply(
    state: &mut AppState,
    context: &mut AppContext,
    terminal_backend: &mut TerminalBackend,
) -> anyhow::Result<()> {
    if plugin_commands::take_changed() {
        context.resolver = KeybindingResolver::new(&context.config);
        state.mark_ui_dirty();
    }
    forget_reset_trust(state, context);
    for action in std::mem::take(&mut state.plugins.emitted_actions) {
        handle_action(state, action, context, terminal_backend).await?;
        state.mark_ui_dirty();
    }
    Ok(())
}

/// Drops from the running settings the trust an install reset on disk (so
/// a later save cannot bring it back) and, after that or a finished
/// install or update, refreshes the Plugin Manager (also under the
/// notification that reports the job).
pub fn forget_reset_trust(state: &mut AppState, context: &mut AppContext) {
    let names = std::mem::take(&mut state.plugins.trust_resets);
    let changed = std::mem::take(&mut state.plugins.installed_changed);
    if names.is_empty() && !changed {
        return;
    }
    for name in &names {
        crate::plugin::source::forget_trust(&mut context.config, name);
    }
    for popup in state.dialogs.iter_mut() {
        if let crate::app::state::PopupType::PluginMenu(menu) = popup {
            crate::app::input_popup::plugin_menu::refresh_installed(context, menu);
        }
    }
    state.mark_ui_dirty();
}
