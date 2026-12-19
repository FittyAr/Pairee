//! Background plugin jobs (install / update) reported as toasts.

use crate::plugin::manager::PluginRequest;
use std::fmt::Display;
use std::future::Future;

/// Title and message of a toast.
pub struct Toast {
    pub title: String,
    pub msg: String,
}

/// Sends a toast to the UI (ignored when the plugin manager is gone).
pub async fn notify(toast: Toast, level: &str) {
    let _ = crate::plugin::PluginManager::get_sender()
        .send(PluginRequest::Notify {
            title: toast.title,
            msg: toast.msg,
            level: level.to_string(),
        })
        .await;
}

/// Extra text a successful job adds to its toast (e.g. an unsigned
/// registry warning, or plugins whose trust was reset).
pub trait ToastDetail {
    fn detail(&self) -> Option<String>;
    /// Plugins whose saved trust the job reset.
    fn trust_reset(&self) -> Vec<String> {
        Vec::new()
    }
}

impl ToastDetail for crate::plugin::updater::Report {
    fn detail(&self) -> Option<String> {
        let mut parts: Vec<String> = self
            .unsigned
            .then(|| crate::config::localization::t("plugin_registry_unsigned_warning"))
            .into_iter()
            .collect();
        parts.extend(
            self.trust_reset
                .iter()
                .map(|name| crate::plugin::source::trust_reset_message(name)),
        );
        (!parts.is_empty()).then(|| parts.join("\n"))
    }

    fn trust_reset(&self) -> Vec<String> {
        self.trust_reset.clone()
    }
}

/// Runs `job` in the background and shows `ok` (plus the job's detail), or
/// `err` with the `{:?}` in its message replaced by the error and its
/// causes on one line (`a: b`), without debug formatting.
pub fn spawn_with_toast<T, E, F>(job: F, ok: Toast, err: Toast)
where
    F: Future<Output = Result<T, E>> + Send + 'static,
    T: ToastDetail + Send + 'static,
    E: Display + Send + 'static,
{
    tokio::spawn(async move {
        let result = job.await;
        // Even a failed job may have changed what is installed: the open
        // Plugin Manager reads its Installed rows again.
        let _ = crate::plugin::PluginManager::get_sender()
            .send(PluginRequest::InstalledChanged)
            .await;
        match result {
            Ok(done) => {
                let names = done.trust_reset();
                if !names.is_empty() {
                    let _ = crate::plugin::PluginManager::get_sender()
                        .send(PluginRequest::TrustReset { names })
                        .await;
                }
                match done.detail() {
                    Some(extra) => {
                        let msg = format!("{}\n{extra}", ok.msg);
                        notify(Toast { msg, ..ok }, "warn").await
                    }
                    None => notify(ok, "success").await,
                }
            }
            Err(e) => {
                let msg = err.msg.replace("{:?}", &format!("{e:#}"));
                notify(Toast { msg, ..err }, "error").await;
            }
        }
    });
}
