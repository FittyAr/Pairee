//! Plugin updater operations (installation, updates, queries, verification).

mod files;
pub mod install;
mod install_guard;
pub mod manage;
pub mod query;

pub(crate) use files::{list_files, replace_dir, staging_dir};
pub use install::install;
pub use install_guard::is_identifier;
#[cfg(test)]
pub(crate) use install_guard::validate_identifier;
pub(crate) use install_guard::{check_unique_keys, safe_join};
pub use manage::{pin, remove, update, verify};
pub use query::{check_updates, list_installed, search, show_info};
