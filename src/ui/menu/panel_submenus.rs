//! "View mode" and "Sort by" submenus of the Left / Right menus.

use super::types::{MenuBuilder, MenuItemData};
use crate::app::state::{ActivePanel, AppState, PanelViewMode, SortField};
use crate::keybindings::{Action, KeybindingResolver};

const VIEW_MODES: [(&str, Action, PanelViewMode); 9] = [
    ("menu_brief", Action::PanelViewBrief, PanelViewMode::Brief),
    (
        "menu_medium",
        Action::PanelViewMedium,
        PanelViewMode::Medium,
    ),
    ("menu_full", Action::PanelViewFull, PanelViewMode::Full),
    ("menu_wide", Action::PanelViewWide, PanelViewMode::Wide),
    (
        "menu_detailed",
        Action::PanelViewDetailed,
        PanelViewMode::Detailed,
    ),
    (
        "menu_descriptions",
        Action::PanelViewDescriptions,
        PanelViewMode::Descriptions,
    ),
    (
        "menu_file_owners",
        Action::PanelViewFileOwners,
        PanelViewMode::FileOwners,
    ),
    (
        "menu_file_links",
        Action::PanelViewFileLinks,
        PanelViewMode::FileLinks,
    ),
    (
        "menu_alt_full",
        Action::PanelViewAltFull,
        PanelViewMode::AltFull,
    ),
];

/// Sort entries; `None` marks orders that are never shown as current.
const SORT_FIELDS: [(&str, Action, Option<SortField>); 9] = [
    ("menu_sort_name", Action::SortByName, Some(SortField::Name)),
    (
        "menu_sort_ext",
        Action::SortByExtension,
        Some(SortField::Extension),
    ),
    (
        "menu_sort_write",
        Action::SortByWriteTime,
        Some(SortField::Date),
    ),
    ("menu_sort_size", Action::SortBySize, Some(SortField::Size)),
    (
        "menu_sort_unsorted",
        Action::SortUnsorted,
        Some(SortField::Unsorted),
    ),
    ("menu_sort_create", Action::SortByCreationTime, None),
    ("menu_sort_access", Action::SortByAccessTime, None),
    ("menu_sort_desc", Action::SortByDescription, None),
    ("menu_sort_owner", Action::SortByOwner, None),
];

pub fn view_items(
    state: &AppState,
    resolver: &KeybindingResolver,
    panel: ActivePanel,
) -> Vec<MenuItemData> {
    let current = state.panels.side(panel).view_mode;
    VIEW_MODES
        .iter()
        .fold(
            MenuBuilder::new(resolver),
            |menu, &(label, action, mode)| menu.toggle((label, action), current == mode),
        )
        .build()
}

pub fn sort_items(
    state: &AppState,
    resolver: &KeybindingResolver,
    panel: ActivePanel,
) -> Vec<MenuItemData> {
    let current = state.panels.side(panel).sort_field;
    SORT_FIELDS
        .iter()
        .fold(
            MenuBuilder::new(resolver),
            |menu, &(label, action, field)| menu.toggle((label, action), field == Some(current)),
        )
        .build()
}
