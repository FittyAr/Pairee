/// The Plugin Manager: Installed, Search and (developer mode) Dev tabs.
#[derive(Debug, Clone, Default)]
pub struct PluginMenuState {
    pub active_tab: usize,
    pub cursor_idx: usize,
    pub installed: Vec<crate::plugin::installed::InstalledPlugin>,
    pub all_registry: Vec<(String, String, String, String)>,
    pub registry: Vec<(String, String, String, String)>,
    pub search_query: String,
    pub is_searching: bool,
    pub editing_query: bool,
    pub dev_results: String,
    pub dev_wizard_step: usize,
    pub dev_wizard_data: Vec<String>,
    /// The registry index the Search list and the update badges come
    /// from, once loaded.
    pub index: Option<crate::plugin::updater::RegistryIndex>,
    /// Where loading that index stands. The manager opens without it (the
    /// Installed tab is local); it is fetched when the Search tab opens or
    /// on a refresh.
    pub index_load: IndexLoad,
    pub dev_loading: bool,
    pub dev_loading_status: String,
    pub dev_loading_progress: Option<(usize, usize)>,
}

/// Loading the registry index of the Plugin Manager.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum IndexLoad {
    /// Not asked for yet: no update badges, nothing in Search.
    #[default]
    NotLoaded,
    /// Being fetched in the background.
    Loading,
    Loaded,
    /// The fetch failed with this error.
    Failed(String),
}

impl PluginMenuState {
    /// Shows `index`: the Search list (filtered by the current query) and
    /// the update badges of the installed plugins (never for one copied by
    /// hand, which has no registry source).
    pub fn show_index(&mut self, index: crate::plugin::updater::RegistryIndex) {
        let mut all: Vec<(String, String, String, String)> = index
            .plugins
            .iter()
            .map(|(name, p)| {
                (
                    name.clone(),
                    p.version.clone(),
                    p.description.clone().unwrap_or_default(),
                    p.author.clone().unwrap_or_default(),
                )
            })
            .collect();
        all.sort_by(|a, b| a.0.cmp(&b.0));
        self.all_registry = all;
        crate::app::input_popup::plugin_menu::search::apply_filter(
            &mut self.registry,
            &self.all_registry,
            &self.search_query,
        );
        if self.active_tab == 1 {
            self.cursor_idx = self.cursor_idx.min(self.registry.len().saturating_sub(1));
        }
        for plugin in self.installed.iter_mut().filter(|p| !p.manual) {
            plugin.update_available = index
                .update_for(&plugin.name, &plugin.version)
                .map(str::to_string);
        }
        self.index = Some(index);
        self.index_load = IndexLoad::Loaded;
    }

    /// Records that the registry index could not be fetched (what was
    /// shown before stays).
    pub fn show_index_error(&mut self, error: String) {
        self.index_load = IndexLoad::Failed(error);
    }
}

/// Picker of the active development plugin, pushed over the Plugin Manager.
#[derive(Debug, Clone)]
pub struct SelectDevPlugin {
    /// Label and value of each row.
    pub options: Vec<(String, String)>,
    pub cursor_idx: usize,
}
