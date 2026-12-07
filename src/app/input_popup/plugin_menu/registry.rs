//! The Plugin Manager's registry index: fetched only when needed (the
//! Search tab opens, or a refresh), never just to show the installed list.

use crate::app::context::AppContext;
use crate::app::state::popup::{IndexLoad, PluginMenuState};
use crate::plugin::manager::PluginRequest;

/// Loads the registry index into `menu`. A fresh enough index fetched
/// before (see [`crate::plugin::updater::cached_index`]) is shown at once;
/// otherwise, or when `refresh` asks for the registry's current one, it is
/// fetched (signature and freshness checked) in the background and
/// arrives as [`PluginRequest::RegistryIndexLoaded`]. Does nothing while a
/// fetch runs.
pub fn load_index(menu: &mut PluginMenuState, context: &AppContext, refresh: bool) {
    if menu.index_load == IndexLoad::Loading {
        return;
    }
    let trust = super::installed::registry_trust(context);
    if !refresh && let Some(index) = crate::plugin::updater::cached_index(&trust) {
        menu.show_index(index);
        return;
    }
    let (Some(tx), Ok(runtime)) = (
        crate::plugin::PluginManager::try_sender(),
        tokio::runtime::Handle::try_current(),
    ) else {
        menu.show_index_error("the plugin manager is not running".to_string());
        return;
    };
    menu.index_load = IndexLoad::Loading;
    runtime.spawn(async move {
        let index = fetch(&trust).await;
        let _ = tx.send(PluginRequest::RegistryIndexLoaded { index }).await;
    });
}

/// Loads the index when the Search tab opens, unless it is already there
/// or on its way (a failed load is tried again).
pub fn load_for_search(menu: &mut PluginMenuState, context: &AppContext) {
    if matches!(menu.index_load, IndexLoad::NotLoaded | IndexLoad::Failed(_)) {
        load_index(menu, context, false);
    }
}

/// Fetches the registry index (never in unit tests, which must not reach
/// the network).
async fn fetch(
    trust: &crate::plugin::updater::RegistryTrust,
) -> Result<crate::plugin::updater::RegistryIndex, String> {
    if cfg!(test) {
        return Err("unit tests do not reach the network".to_string());
    }
    crate::plugin::updater::fetch_index(trust)
        .await
        .map_err(|e| format!("{e:#}"))
}
