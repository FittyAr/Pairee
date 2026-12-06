//! What is sent, built field by field: nothing is collected implicitly (no SDK
//! defaults such as host names, user names, IP-derived user ids or breadcrumbs).
//!
//! - Crash and error reports go as Sentry envelopes, which Atalaya groups into issues.
//! - The daily ping goes as one OTLP/JSON log record (`event.name = pairee.ping`).

use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// What went wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// A Rust panic.
    Panic,
    /// An `error!` logged by Pairee's own code. Only where it was logged is
    /// sent, never its text (which often names files and servers).
    Error,
}

/// Facts about the build and the system kind, shared by every report and ping.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppInfo {
    /// Pairee version.
    pub version: String,
    /// `windows`, `linux` or `macos`.
    pub os: String,
    /// CPU architecture (`x86_64`, `aarch64`).
    pub arch: String,
    /// How Pairee was installed (`winget`, `msstore`, `aurpacman`, …).
    pub channel: String,
    /// `release` or `debug`.
    pub build: String,
}

impl AppInfo {
    pub(super) fn current(channel: &str) -> Self {
        Self {
            version: env!("CARGO_PKG_VERSION").to_owned(),
            os: std::env::consts::OS.to_owned(),
            arch: std::env::consts::ARCH.to_owned(),
            channel: token(channel),
            build: if cfg!(debug_assertions) {
                "debug"
            } else {
                "release"
            }
            .to_owned(),
        }
    }
}

/// A crash or error report waiting to be sent. Saved as JSON in the data folder
/// (`telemetry/pending`) so a crash can be sent on the next start, and so the
/// user can read it before it leaves the computer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Report {
    /// Random event id (32 hex digits).
    pub id: String,
    /// Seconds since 1970-01-01 UTC.
    pub time: f64,
    /// Panic or logged error.
    pub kind: Kind,
    /// The panic message, scrubbed (see [`super::scrub`]); empty for logged errors.
    pub message: String,
    /// Source file, relative to the repository or to the dependency's crate folder.
    pub file: String,
    /// Line in [`Self::file`].
    pub line: u32,
    /// Rust module that logged the error (empty for panics).
    pub module: String,
    /// `ui` or `worker`.
    pub thread: String,
    /// Whether the file is Pairee's own code (not a dependency or the standard library).
    pub in_app: bool,
    /// Build and system kind.
    pub app: AppInfo,
}

impl Report {
    /// The Sentry envelope for this report.
    pub fn envelope(&self) -> Vec<u8> {
        let (level, kind) = match self.kind {
            Kind::Panic => ("fatal", "panic"),
            Kind::Error => ("error", "error"),
        };
        let module = (!self.module.is_empty()).then(|| self.module.clone());
        let value = match self.kind {
            Kind::Panic => self.message.clone(),
            Kind::Error => format!("error logged at {}:{}", self.file, self.line),
        };
        let fingerprint = match self.kind {
            Kind::Panic => json!([kind, self.file, digitless(&self.message)]),
            Kind::Error => json!([kind, self.file, self.line.to_string()]),
        };
        let event = json!({
            "event_id": self.id,
            "timestamp": self.time,
            "platform": "native",
            "level": level,
            "logger": module,
            "release": format!("pairee@{}", self.app.version),
            "environment": if self.app.build == "release" { "production" } else { "development" },
            "exception": { "values": [{
                "type": kind,
                "value": value,
                "module": module,
                "mechanism": { "type": kind, "handled": self.kind == Kind::Error },
                "stacktrace": { "frames": [{
                    "filename": self.file,
                    "module": module,
                    "lineno": self.line,
                    "in_app": self.in_app,
                }]},
            }]},
            "culprit": format!("{}:{}", self.file, self.line),
            "fingerprint": fingerprint,
            "tags": {
                "service.name": "pairee",
                "os": self.app.os,
                "arch": self.app.arch,
                "channel": self.app.channel,
                "thread": self.thread,
            },
            "contexts": {
                "os": { "name": self.app.os },
                "app": { "app_version": self.app.version, "build_type": self.app.build },
            },
        });
        let body = event.to_string();
        let mut out = Vec::with_capacity(body.len() + 100);
        out.extend_from_slice(json!({ "event_id": self.id }).to_string().as_bytes());
        out.push(b'\n');
        out.extend_from_slice(
            json!({ "type": "event", "length": body.len() })
                .to_string()
                .as_bytes(),
        );
        out.push(b'\n');
        out.extend_from_slice(body.as_bytes());
        out.push(b'\n');
        out
    }
}

/// Group messages that differ only in numbers (lengths, indexes) together.
fn digitless(message: &str) -> String {
    message
        .chars()
        .map(|c| if c.is_ascii_digit() { '#' } else { c })
        .collect()
}

/// The daily anonymous ping: no identifier of any kind, so pings from the same
/// computer on different days cannot be linked to each other.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ping {
    /// Build and system kind.
    pub app: AppInfo,
    /// Interface language code (`en`, `es`).
    pub language: String,
    /// Keymap preset (`norton`, `standard`, `neovim`, `yazi`).
    pub keymap: String,
    /// Linux distribution id from `/etc/os-release` (`ubuntu`, `arch`…).
    pub distro: String,
    /// Linux distribution version (`24.04`).
    pub distro_version: String,
    /// Terminal program (`WezTerm`, `vscode`, `windows-terminal`…), when it says.
    pub terminal: String,
}

impl Ping {
    pub(super) fn current(channel: &str, language: &str, keymap: &str) -> Self {
        let (distro, distro_version) = os_release();
        Self {
            app: AppInfo::current(channel),
            language: token(language),
            keymap: token(keymap),
            distro,
            distro_version,
            terminal: terminal_program(),
        }
    }

    /// The OTLP/JSON `ExportLogsServiceRequest` body.
    pub fn otlp_json(&self, now: SystemTime) -> Value {
        let nanos = now
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default()
            .to_string();
        let kv = |k: &str, v: &str| json!({ "key": k, "value": { "stringValue": v } });
        let mut attributes = vec![
            kv("event.name", "pairee.ping"),
            kv("os.type", &self.app.os),
            kv("host.arch", &self.app.arch),
            kv("app.channel", &self.app.channel),
            kv("app.build", &self.app.build),
            kv("app.language", &self.language),
        ];
        for (k, v) in [
            ("app.keymap", &self.keymap),
            ("os.distro", &self.distro),
            ("os.distro_version", &self.distro_version),
            ("terminal.program", &self.terminal),
        ] {
            if !v.is_empty() {
                attributes.push(kv(k, v));
            }
        }
        json!({ "resourceLogs": [{
            "resource": { "attributes": [
                kv("service.name", "pairee"),
                kv("service.version", &self.app.version),
            ]},
            "scopeLogs": [{
                "scope": { "name": "pairee-telemetry" },
                "logRecords": [{
                    "timeUnixNano": nanos,
                    "observedTimeUnixNano": nanos,
                    "severityNumber": 9,
                    "severityText": "INFO",
                    "eventName": "pairee.ping",
                    "body": { "stringValue": "daily ping" },
                    "attributes": attributes,
                }],
            }],
        }]})
    }
}

/// The terminal program, from the variables terminals set about themselves
/// (never the window title or anything the user typed).
fn terminal_program() -> String {
    if std::env::var_os("WT_SESSION").is_some() {
        return "windows-terminal".to_owned();
    }
    std::env::var("TERM_PROGRAM")
        .map(|v| token(&v))
        .unwrap_or_default()
}

/// Distribution id and version from `/etc/os-release` (empty elsewhere).
fn os_release() -> (String, String) {
    if !cfg!(target_os = "linux") {
        return (String::new(), String::new());
    }
    let text = std::fs::read_to_string("/etc/os-release")
        .or_else(|_| std::fs::read_to_string("/usr/lib/os-release"))
        .unwrap_or_default();
    parse_os_release(&text)
}

fn parse_os_release(text: &str) -> (String, String) {
    let field = |name: &str| {
        text.lines()
            .find_map(|l| l.strip_prefix(name)?.strip_prefix('='))
            .map(|v| token(v.trim_matches(['"', '\''])))
            .unwrap_or_default()
    };
    (field("ID"), field("VERSION_ID"))
}

/// A short, plain value: letters, digits and `._:-` only, at most 32 characters.
/// Anything else (an unexpected or crafted value) is dropped, never sent as is.
pub(super) fn token(s: &str) -> String {
    let s = s.trim();
    if s.is_empty()
        || s.len() > 32
        || !s
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._:-".contains(c))
    {
        return String::new();
    }
    s.to_owned()
}

/// A Rust module path of Pairee (`pairee::fs::remote`), or empty.
pub(super) fn module_name(s: &str) -> String {
    let ok = s.starts_with("pairee")
        && s.len() <= 100
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || "_:".contains(c));
    if ok { s.to_owned() } else { String::new() }
}

/// Seconds since 1970 as a float, for Sentry's `timestamp`.
pub(super) fn unix_seconds(now: SystemTime) -> f64 {
    now.duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or_default()
}

/// `file` as it is shown in reports: `src/…` for Pairee's own code (also when
/// built by `cargo install`), `crate-version/src/…` for dependencies,
/// `library/…` for the standard library. Never an absolute path (which would
/// name the build or home folder).
pub(super) fn source_path(file: &str) -> (String, bool) {
    let file = file.replace('\\', "/");
    if file.starts_with("src/") {
        return (file, true);
    }
    if let Some(i) = file.find("/registry/src/") {
        // …/registry/src/index.crates.io-xxxx/crate-1.2.3/src/lib.rs
        let rest = &file[i + "/registry/src/".len()..];
        return own_or_dependency(rest.split_once('/').map_or(rest, |(_, r)| r));
    }
    if let Some(i) = file.find("/git/checkouts/") {
        // …/git/checkouts/crate-xxxx/abcdef0/src/lib.rs (without the revision)
        let rest = &file[i + "/git/checkouts/".len()..];
        if let Some((name, after)) = rest.split_once('/') {
            let path = after.split_once('/').map_or(after, |(_, p)| p);
            return own_or_dependency(&format!("{name}/{path}"));
        }
        return own_or_dependency(rest);
    }
    if let Some(i) = file.find("/library/") {
        return (file[i + 1..].to_owned(), false);
    }
    if !file.starts_with('/') && !file.contains(':') {
        return (file, false);
    }
    // Some other absolute path: keep only the last two components.
    let parts: Vec<&str> = file.rsplit('/').take(2).collect();
    (parts.into_iter().rev().collect::<Vec<_>>().join("/"), false)
}

/// `crate-version/src/…` of a dependency, or `src/…` when the crate is Pairee.
fn own_or_dependency(path: &str) -> (String, bool) {
    match path
        .strip_prefix("pairee-")
        .and_then(|r| r.split_once('/'))
        .map(|(_, own)| own)
        .filter(|own| own.starts_with("src/"))
    {
        Some(own) => (own.to_owned(), true),
        None => (path.to_owned(), false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> AppInfo {
        AppInfo {
            version: "0.13.0".into(),
            os: "linux".into(),
            arch: "x86_64".into(),
            channel: "aurpacman".into(),
            build: "release".into(),
        }
    }

    fn report(kind: Kind) -> Report {
        Report {
            id: "0123456789abcdef0123456789abcdef".into(),
            time: 1.5,
            kind,
            message: match kind {
                Kind::Panic => "index out of bounds: the len is 3 but the index is 5".into(),
                Kind::Error => String::new(),
            },
            file: "src/app/panels.rs".into(),
            line: 42,
            module: match kind {
                Kind::Panic => String::new(),
                Kind::Error => "pairee::app::panels".into(),
            },
            thread: "ui".into(),
            in_app: true,
            app: app(),
        }
    }

    fn event(r: &Report) -> Value {
        let text = String::from_utf8(r.envelope()).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 3);
        let item: Value = serde_json::from_str(lines[1]).unwrap();
        assert_eq!(item["length"].as_u64().unwrap() as usize, lines[2].len());
        serde_json::from_str(lines[2]).unwrap()
    }

    #[test]
    fn envelope_has_only_the_listed_fields() {
        let ev = event(&report(Kind::Panic));
        let mut keys: Vec<&str> = ev.as_object().unwrap().keys().map(String::as_str).collect();
        keys.sort_unstable();
        assert_eq!(
            keys,
            [
                "contexts",
                "culprit",
                "environment",
                "event_id",
                "exception",
                "fingerprint",
                "level",
                "logger",
                "platform",
                "release",
                "tags",
                "timestamp"
            ]
        );
        assert_eq!(
            ev["fingerprint"][2],
            "index out of bounds: the len is # but the index is #"
        );
        assert_eq!(ev["release"], "pairee@0.13.0");
        assert_eq!(ev["tags"]["service.name"], "pairee");
        assert_eq!(
            ev["exception"]["values"][0]["stacktrace"]["frames"][0]["in_app"],
            true
        );
    }

    #[test]
    fn logged_errors_carry_only_their_location() {
        let ev = event(&report(Kind::Error));
        assert_eq!(
            ev["exception"]["values"][0]["value"],
            "error logged at src/app/panels.rs:42"
        );
        assert_eq!(
            ev["fingerprint"],
            json!(["error", "src/app/panels.rs", "42"])
        );
        assert_eq!(ev["logger"], "pairee::app::panels");
        assert_eq!(ev["level"], "error");
    }

    #[test]
    fn ping_has_no_identifier() {
        let p = Ping {
            app: app(),
            language: "es".into(),
            keymap: "norton".into(),
            distro: "arch".into(),
            distro_version: String::new(),
            terminal: String::new(),
        };
        let body = p.otlp_json(UNIX_EPOCH).to_string();
        for forbidden in ["id\"", "user", "host.name", "uuid"] {
            assert!(!body.contains(forbidden), "{forbidden} in {body}");
        }
        assert!(body.contains("\"pairee.ping\""));
        assert!(body.contains("\"norton\""));
        // Empty values are left out.
        assert!(!body.contains("terminal.program"));
        assert!(!body.contains("os.distro_version"));
    }

    #[test]
    fn tokens_and_modules_drop_unexpected_values() {
        assert_eq!(token("WezTerm"), "WezTerm");
        assert_eq!(token("has space"), "");
        assert_eq!(token(&"x".repeat(40)), "");
        assert_eq!(
            module_name("pairee::fs::remote::sftp"),
            "pairee::fs::remote::sftp"
        );
        assert_eq!(module_name("reqwest::connect"), "");
        assert_eq!(module_name("pairee::x y"), "");
    }

    #[test]
    fn os_release_fields() {
        let text = "NAME=\"Ubuntu\"\nID=ubuntu\nVERSION_ID=\"24.04\"\nPRETTY_NAME=\"x\"\n";
        assert_eq!(parse_os_release(text), ("ubuntu".into(), "24.04".into()));
    }

    #[test]
    fn source_paths_are_never_absolute() {
        assert_eq!(
            source_path("src/app/mod.rs"),
            ("src/app/mod.rs".into(), true)
        );
        assert_eq!(
            source_path(
                "/home/bob/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/pairee-0.13.0/src/app/mod.rs"
            ),
            ("src/app/mod.rs".into(), true)
        );
        assert_eq!(
            source_path(
                "/home/bob/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-0.30.2/src/buffer.rs"
            ),
            ("ratatui-0.30.2/src/buffer.rs".into(), false)
        );
        assert_eq!(
            source_path(
                "C:\\Users\\bob\\.cargo\\registry\\src\\index.crates.io-x\\zip-9.0.2\\src\\read.rs"
            ),
            ("zip-9.0.2/src/read.rs".into(), false)
        );
        assert_eq!(
            source_path("/home/bob/.cargo/git/checkouts/keybinds-ab12/3f4e5d6/src/lib.rs"),
            ("keybinds-ab12/src/lib.rs".into(), false)
        );
        assert_eq!(
            source_path("/home/bob/.cargo/git/checkouts/pairee-cd34/9a8b7c6/src/run/mod.rs"),
            ("src/run/mod.rs".into(), true)
        );
        assert_eq!(
            source_path("/rustc/abc123/library/core/src/str/mod.rs"),
            ("library/core/src/str/mod.rs".into(), false)
        );
        assert_eq!(
            source_path("/home/bob/secret/project/src/x.rs"),
            ("src/x.rs".into(), false)
        );
    }
}
