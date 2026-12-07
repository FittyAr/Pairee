//! Opt-in diagnostics, sent to the project's Atalaya server (`atalaya.fitty.ar`).
//!
//! Two things can be sent, each only after the user turns it on (both are off
//! until then; the first start asks once, and the Configuration dialog has
//! both switches):
//!
//! - **Error reports** (`telemetry_crash_reports`): when Pairee panics, the
//!   scrubbed panic message (see [`scrub`]) and the source file and line; when
//!   Pairee's own code logs an error, only the source file, line and module —
//!   never the log text, which names files, folders and servers. Both with the
//!   version, system kind and how Pairee was installed. A report is saved in the
//!   data folder (`telemetry/pending`, readable JSON) and sent in the
//!   background, or on the next start if the process ended first.
//! - **A daily anonymous ping** (`telemetry_usage_stats`): version, system
//!   kind, install channel, interface language, keymap preset, Linux
//!   distribution and terminal program, at most once a day, with no
//!   identifier of any kind.
//!
//! Never sent: file or folder names, paths, file contents, server names,
//! connection details or credentials, user or host names, settings, history,
//! bookmarks, plugin data, the log file, or any per-install or per-user id.
//! Atalaya does not keep IP addresses.
//!
//! `DO_NOT_TRACK=1` or `PAIREE_NO_TELEMETRY=1` turns all of it off (the
//! question is then not asked). Development builds never send unless
//! `PAIREE_TELEMETRY_DSN` points them at a server.

mod report;
pub mod scrub;

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock, mpsc};
use std::time::{Duration, SystemTime};

use tracing::{Event, Level, Subscriber, field::Field};
use tracing_subscriber::layer::{Context, Layer};

use crate::config::settings::Settings;
use report::{Kind, Ping, Report};
use scrub::Identity;

/// Where release builds send, in Sentry DSN form (`https://<key>@host/<project id>`),
/// taken from the `PAIREE_TELEMETRY_DSN` environment variable at build time.
/// The release workflow sets it from the repository secret of the same name;
/// builds without it (from source, forks, `cargo install`) have no
/// destination, so they never send and never ask.
const BUILT_IN_DSN: Option<&str> = option_env!("PAIREE_TELEMETRY_DSN");

/// Target of the panic hook's log line, which this module reports itself: a
/// panic must not also be reported a second time as a logged error.
pub const PANIC_TARGET: &str = "pairee::panic";

/// Pending reports kept at most; newer ones are dropped while the server is unreachable.
const MAX_PENDING: usize = 20;
/// Logged errors reported per run at most (each call site once).
const MAX_ERRORS_PER_RUN: usize = 10;
/// Whole-request limit of every request.
const TIMEOUT: Duration = Duration::from_secs(20);

/// The Atalaya endpoints and key, from a DSN.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Endpoint {
    key: String,
    envelope_url: String,
    logs_url: String,
}

impl Endpoint {
    fn parse(dsn: &str) -> Option<Self> {
        let (scheme, rest) = dsn.trim().split_once("://")?;
        if scheme != "https" && scheme != "http" {
            return None;
        }
        let (key, rest) = rest.split_once('@')?;
        let (host, project) = rest.split_once('/')?;
        let project = project.trim_end_matches('/');
        if key.is_empty()
            || host.is_empty()
            || project.is_empty()
            || !project.chars().all(|c| c.is_ascii_digit())
        {
            return None;
        }
        Some(Self {
            key: key.to_owned(),
            envelope_url: format!("{scheme}://{host}/api/{project}/envelope/"),
            logs_url: format!("{scheme}://{host}/v1/logs"),
        })
    }

    /// `None` when the user opted out through the environment; then the
    /// runtime override (for testing against a local Atalaya), then the
    /// destination built into release builds.
    fn configured() -> Option<Self> {
        if opted_out_by_env(|k| std::env::var(k).ok()) {
            return None;
        }
        if let Some(dsn) = std::env::var("PAIREE_TELEMETRY_DSN")
            .ok()
            .filter(|d| !d.is_empty())
        {
            return Self::parse(&dsn);
        }
        // Development builds and tests never send unless told to above.
        if cfg!(any(debug_assertions, test)) {
            return None;
        }
        Self::parse(BUILT_IN_DSN?)
    }
}

/// `DO_NOT_TRACK` (the cross-tool convention) or `PAIREE_NO_TELEMETRY` set
/// to anything but empty, `0` or `false`.
fn opted_out_by_env(var: impl Fn(&str) -> Option<String>) -> bool {
    ["DO_NOT_TRACK", "PAIREE_NO_TELEMETRY"].iter().any(|k| {
        var(k).is_some_and(|v| {
            let v = v.trim();
            !v.is_empty() && v != "0" && !v.eq_ignore_ascii_case("false")
        })
    })
}

enum Command {
    /// Save a report (if still allowed), then send what is pending.
    Report(Box<Report>),
    /// Send pending reports, or delete them when no longer allowed.
    Flush,
    Ping {
        language: String,
        keymap: String,
    },
}

struct State {
    /// `<data>/telemetry`.
    dir: PathBuf,
    endpoint: Endpoint,
    who: Identity,
    crash_reports: AtomicBool,
    usage_stats: AtomicBool,
    /// How Pairee was installed; set by the worker (detecting it reads files).
    channel: OnceLock<String>,
    tx: mpsc::Sender<Command>,
    seen_errors: Mutex<HashSet<(String, u32)>>,
}

static STATE: OnceLock<Arc<State>> = OnceLock::new();

impl State {
    fn pending_dir(&self) -> PathBuf {
        self.dir.join("pending")
    }

    fn send(&self, command: Command) {
        // The worker only goes away when the process ends.
        let _ = self.tx.send(command);
    }

    fn channel(&self) -> &str {
        self.channel.get().map_or("unknown", String::as_str)
    }
}

/// Starts the telemetry worker with the user's choices in `settings`, and
/// sends any report left by a crash in the previous run (if still allowed).
/// Call once, from the interactive start; does nothing in builds without a
/// destination or when the environment opts out.
pub fn init(settings: &Settings) {
    let Some(endpoint) = Endpoint::configured() else {
        return;
    };
    let (tx, rx) = mpsc::channel();
    let state = Arc::new(State {
        dir: crate::config::paths::get_telemetry_dir(),
        endpoint,
        who: Identity::current(),
        crash_reports: AtomicBool::new(settings.telemetry_crash_reports),
        usage_stats: AtomicBool::new(settings.telemetry_usage_stats),
        channel: OnceLock::new(),
        tx,
        seen_errors: Mutex::default(),
    });
    if STATE.set(state.clone()).is_err() {
        return;
    }
    let worker = state.clone();
    let spawned = std::thread::Builder::new()
        .name("telemetry".into())
        .spawn(move || run_worker(&worker, &rx));
    if spawned.is_ok() {
        state.send(Command::Flush);
    }
}

/// Whether this run can send anything at all. When `false` the first-start
/// question is not asked.
pub fn available() -> bool {
    STATE.get().is_some()
}

/// Whether to ask the user (once) what may be sent.
pub fn needs_consent(settings: &Settings) -> bool {
    available()
        && !settings.telemetry_asked
        && !settings.telemetry_crash_reports
        && !settings.telemetry_usage_stats
}

/// Takes the user's current choices into account (called whenever the
/// settings are saved). Turning error reports off deletes reports not sent yet.
pub fn apply_settings(settings: &Settings) {
    let Some(state) = STATE.get() else {
        return;
    };
    let was = state
        .crash_reports
        .swap(settings.telemetry_crash_reports, Ordering::SeqCst);
    state
        .usage_stats
        .store(settings.telemetry_usage_stats, Ordering::SeqCst);
    if was != settings.telemetry_crash_reports {
        state.send(Command::Flush);
    }
}

/// Sends today's anonymous ping in the background, if the user allows it and
/// it was not sent today yet.
pub fn ping(language: &str, keymap: &str) {
    if let Some(state) = STATE.get()
        && state.usage_stats.load(Ordering::SeqCst)
    {
        state.send(Command::Ping {
            language: language.to_owned(),
            keymap: keymap.to_owned(),
        });
    }
}

/// Saves a report for a panic, if the user allows it. Called from the panic
/// hook: writes it to disk right away (the process may be about to end), and
/// the worker sends it now or on the next start. Must never panic (a panic
/// inside the hook aborts), so it takes no lock.
pub fn record_panic(info: &std::panic::PanicHookInfo<'_>) {
    let Some(state) = STATE.get() else {
        return;
    };
    if !state.crash_reports.load(Ordering::SeqCst) {
        return;
    }
    let message = info
        .payload_as_str()
        .unwrap_or("panic with a non-string payload");
    if is_lost_terminal_panic(message) {
        return;
    }
    let (file, line) = info
        .location()
        .map_or(("<unknown>", 0), |l| (l.file(), l.line()));
    let report = build_report(state, Kind::Panic, message, file, line, "");
    if write_pending(&state.pending_dir(), &report).is_ok() {
        state.send(Command::Flush);
    }
}

/// A `print!` / `eprintln!` that failed because the terminal is gone (its
/// window was closed while Pairee ran): not a bug of Pairee, so it is
/// never reported as a crash.
fn is_lost_terminal_panic(message: &str) -> bool {
    message.starts_with("failed printing to stdout")
        || message.starts_with("failed printing to stderr")
}

fn build_report(
    state: &State,
    kind: Kind,
    message: &str,
    file: &str,
    line: u32,
    module: &str,
) -> Report {
    let (file, in_app) = report::source_path(file);
    // The interactive loop runs on the main thread (`#[tokio::main]`).
    let thread = match std::thread::current().name() {
        Some("main") => "ui",
        _ => "worker",
    };
    Report {
        id: uuid::Uuid::new_v4().simple().to_string(),
        time: report::unix_seconds(SystemTime::now()),
        kind,
        message: match kind {
            Kind::Panic => scrub::scrub(message, &state.who),
            Kind::Error => String::new(),
        },
        file,
        line,
        module: report::module_name(module),
        thread: thread.to_owned(),
        in_app,
        app: report::AppInfo::current(state.channel()),
    }
}

/// Writes `report` into `dir` (at most [`MAX_PENDING`] files).
fn write_pending(dir: &Path, report: &Report) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    if pending_files(dir).len() >= MAX_PENDING {
        return Ok(());
    }
    let json = serde_json::to_vec_pretty(report)?;
    // Write under a temporary name so the worker never reads half a file.
    let tmp = dir.join(format!("{}.tmp", report.id));
    std::fs::write(&tmp, json)?;
    std::fs::rename(tmp, dir.join(format!("{}.json", report.id)))
}

/// Pending report files, oldest first.
fn pending_files(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<(SystemTime, PathBuf)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .map(|p| {
            let modified = std::fs::metadata(&p)
                .and_then(|m| m.modified())
                .unwrap_or(SystemTime::UNIX_EPOCH);
            (modified, p)
        })
        .collect();
    files.sort();
    files.into_iter().map(|(_, p)| p).collect()
}

/// How Pairee was installed, as a short token (`winget`, `aurpacman`…).
fn channel_name() -> String {
    let method = crate::update::detect::detect_install_method();
    report::token(&format!("{method:?}").to_ascii_lowercase())
}

/// What to do with a report after trying to send it.
#[derive(Debug, PartialEq, Eq)]
enum Delivery {
    /// Sent, or refused for good (a malformed report or a revoked key): delete it.
    Done,
    /// The server could not be reached or is busy: keep it for later.
    Retry,
}

fn delivery(result: Result<reqwest::StatusCode, reqwest::Error>) -> Delivery {
    match result {
        Ok(status) if status.is_success() => Delivery::Done,
        Ok(status) if status.as_u16() == 429 || status.is_server_error() => Delivery::Retry,
        Ok(status) => {
            tracing::warn!("telemetry refused by the server (HTTP {status})");
            Delivery::Done
        }
        Err(e) => {
            tracing::debug!("telemetry not sent: {e}");
            Delivery::Retry
        }
    }
}

/// The day of the last delivered ping, kept in `<telemetry>/state.json`.
#[derive(Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
struct PingState {
    /// Days since 1970-01-01 (UTC).
    last_ping_day: Option<u64>,
}

impl PingState {
    fn path(dir: &Path) -> PathBuf {
        dir.join("state.json")
    }

    fn load(dir: &Path) -> Self {
        std::fs::read(Self::path(dir))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    fn save(&self, dir: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(dir)?;
        crate::config::write_atomic(&Self::path(dir), &serde_json::to_vec(self)?)
            .map_err(std::io::Error::other)
    }
}

fn today() -> u64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs() / 86_400)
        .unwrap_or_default()
}

/// The telemetry thread: owns the HTTP client and a small runtime for it, so
/// sending never waits on (or slows) the interface's runtime.
fn run_worker(state: &State, rx: &mpsc::Receiver<Command>) {
    let _ = state.channel.set(channel_name());
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(e) => {
            tracing::warn!("telemetry disabled: {e}");
            return;
        }
    };
    let client = match crate::update::http::client(TIMEOUT) {
        Ok(client) => client,
        Err(e) => {
            tracing::warn!("telemetry disabled: {e:#}");
            return;
        }
    };
    while let Ok(command) = rx.recv() {
        match command {
            Command::Report(report) => {
                if state.crash_reports.load(Ordering::SeqCst)
                    && write_pending(&state.pending_dir(), &report).is_ok()
                {
                    runtime.block_on(flush(state, &client));
                }
            }
            Command::Flush => runtime.block_on(flush(state, &client)),
            Command::Ping { language, keymap } => {
                runtime.block_on(ping_now(state, &client, &language, &keymap));
            }
        }
    }
}

/// Sends pending reports, or deletes them if the user no longer allows sending.
async fn flush(state: &State, client: &reqwest::Client) {
    let allowed = state.crash_reports.load(Ordering::SeqCst);
    for path in pending_files(&state.pending_dir()) {
        if !allowed {
            let _ = std::fs::remove_file(&path);
            continue;
        }
        let report = std::fs::read(&path)
            .ok()
            .and_then(|b| serde_json::from_slice::<Report>(&b).ok());
        let Some(report) = report else {
            let _ = std::fs::remove_file(&path);
            continue;
        };
        let result = client
            .post(&state.endpoint.envelope_url)
            .header(
                "x-sentry-auth",
                format!(
                    "Sentry sentry_version=7, sentry_key={}, sentry_client=pairee/{}",
                    state.endpoint.key,
                    env!("CARGO_PKG_VERSION")
                ),
            )
            .header("content-type", "application/x-sentry-envelope")
            .body(report.envelope())
            .send()
            .await
            .map(|r| r.status());
        match delivery(result) {
            Delivery::Done => {
                let _ = std::fs::remove_file(&path);
            }
            // Offline: try again on the next start or the next report.
            Delivery::Retry => break,
        }
    }
}

async fn ping_now(state: &State, client: &reqwest::Client, language: &str, keymap: &str) {
    let day = today();
    let mut stored = PingState::load(&state.dir);
    if !state.usage_stats.load(Ordering::SeqCst) || stored.last_ping_day == Some(day) {
        return;
    }
    let ping = Ping::current(state.channel(), language, keymap);
    let body = ping.otlp_json(SystemTime::now()).to_string();
    let result = client
        .post(&state.endpoint.logs_url)
        .header("authorization", format!("Bearer {}", state.endpoint.key))
        .header("content-type", "application/json")
        .body(body)
        .send()
        .await
        .map(|r| r.status());
    if delivery(result) == Delivery::Done {
        stored.last_ping_day = Some(day);
        if let Err(e) = stored.save(&state.dir) {
            tracing::warn!("cannot save the telemetry state: {e}");
        }
    }
}

/// A `tracing` layer that turns `error!` events from Pairee's own code into
/// error reports (call site only), when the user allows error reports. Each
/// call site is reported once per run, and at most [`MAX_ERRORS_PER_RUN`].
#[derive(Debug, Default, Clone, Copy)]
pub struct ErrorLayer;

/// The layer to add to the `tracing` subscriber.
pub fn layer() -> ErrorLayer {
    ErrorLayer
}

impl<S: Subscriber> Layer<S> for ErrorLayer {
    fn on_event(&self, event: &Event<'_>, _: Context<'_, S>) {
        let meta = event.metadata();
        if *meta.level() != Level::ERROR {
            return;
        }
        let Some(state) = STATE.get() else {
            return;
        };
        if !state.crash_reports.load(Ordering::SeqCst) {
            return;
        }
        // `log::error!` records arrive through the `log` bridge, which
        // carries their real location in `log.*` fields.
        let mut site = SiteVisitor::default();
        event.record(&mut site);
        let target = site.target.as_deref().unwrap_or(meta.target());
        if !target.starts_with("pairee") || target == PANIC_TARGET {
            return;
        }
        let file = site
            .file
            .as_deref()
            .or(meta.file())
            .unwrap_or("<unknown>")
            .to_owned();
        let line = site.line.or(meta.line()).unwrap_or_default();
        {
            let Ok(mut seen) = state.seen_errors.try_lock() else {
                return;
            };
            if seen.len() >= MAX_ERRORS_PER_RUN || !seen.insert((file.clone(), line)) {
                return;
            }
        }
        let report = build_report(state, Kind::Error, "", &file, line, target);
        state.send(Command::Report(Box::new(report)));
    }
}

/// The `log.target`, `log.file` and `log.line` fields of a bridged `log`
/// record. The message itself is never read.
#[derive(Default)]
struct SiteVisitor {
    target: Option<String>,
    file: Option<String>,
    line: Option<u32>,
}

impl tracing::field::Visit for SiteVisitor {
    fn record_str(&mut self, field: &Field, value: &str) {
        match field.name() {
            "log.target" => self.target = Some(value.to_owned()),
            "log.file" => self.file = Some(value.to_owned()),
            _ => {}
        }
    }

    fn record_u64(&mut self, field: &Field, value: u64) {
        if field.name() == "log.line" {
            self.line = u32::try_from(value).ok();
        }
    }

    fn record_debug(&mut self, _: &Field, _: &dyn std::fmt::Debug) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn printing_to_a_closed_terminal_is_not_a_crash() {
        assert!(is_lost_terminal_panic(
            "failed printing to stderr: Input/output error (os error 5)"
        ));
        assert!(is_lost_terminal_panic(
            "failed printing to stdout: Broken pipe (os error 32)"
        ));
        assert!(!is_lost_terminal_panic("index out of bounds: the len is 0"));
    }

    #[test]
    fn parses_a_dsn() {
        let e = Endpoint::parse("https://atl_abc@atalaya.fitty.ar/7").unwrap();
        assert_eq!(e.key, "atl_abc");
        assert_eq!(e.envelope_url, "https://atalaya.fitty.ar/api/7/envelope/");
        assert_eq!(e.logs_url, "https://atalaya.fitty.ar/v1/logs");
        assert_eq!(
            Endpoint::parse("http://atl_x@127.0.0.1:4318/1/")
                .unwrap()
                .logs_url,
            "http://127.0.0.1:4318/v1/logs"
        );
        for bad in [
            "",
            "atalaya.fitty.ar/1",
            "https://atalaya.fitty.ar/1",
            "https://k@host/",
            "https://k@host/abc",
            "ftp://k@host/1",
        ] {
            assert!(Endpoint::parse(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn a_build_time_destination_must_be_valid() {
        // An empty or malformed `PAIREE_TELEMETRY_DSN` builds without telemetry.
        if let Some(dsn) = BUILT_IN_DSN.filter(|d| !d.is_empty()) {
            let e = Endpoint::parse(dsn).expect("valid PAIREE_TELEMETRY_DSN");
            assert!(e.envelope_url.ends_with("/envelope/"));
        }
    }

    #[test]
    fn environment_opt_outs() {
        let env = |pairs: &'static [(&'static str, &'static str)]| {
            move |k: &str| {
                pairs
                    .iter()
                    .find(|(name, _)| *name == k)
                    .map(|(_, v)| (*v).to_owned())
            }
        };
        assert!(!opted_out_by_env(env(&[])));
        assert!(opted_out_by_env(env(&[("DO_NOT_TRACK", "1")])));
        assert!(opted_out_by_env(env(&[("PAIREE_NO_TELEMETRY", "yes")])));
        assert!(!opted_out_by_env(env(&[("DO_NOT_TRACK", "0")])));
        assert!(!opted_out_by_env(env(&[("DO_NOT_TRACK", "false")])));
        assert!(!opted_out_by_env(env(&[("DO_NOT_TRACK", "")])));
    }

    #[test]
    fn tests_and_debug_builds_have_no_destination() {
        // Unless pointed at a server on purpose.
        if std::env::var_os("PAIREE_TELEMETRY_DSN").is_none() {
            assert!(Endpoint::configured().is_none());
        }
        assert!(!available());
        assert!(!needs_consent(&Settings::default()));
    }

    #[test]
    fn pending_files_are_capped_and_skip_temporaries() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("c.tmp"), b"{}").unwrap();
        let report = |id: &str| Report {
            id: id.into(),
            time: 0.0,
            kind: Kind::Panic,
            message: String::new(),
            file: "src/x.rs".into(),
            line: 1,
            module: String::new(),
            thread: "ui".into(),
            in_app: true,
            app: report::AppInfo::current("unknown"),
        };
        for i in 0..MAX_PENDING + 5 {
            write_pending(dir.path(), &report(&format!("r{i:02}"))).unwrap();
        }
        let files = pending_files(dir.path());
        assert_eq!(files.len(), MAX_PENDING);
        assert!(files.iter().all(|p| p.extension().unwrap() == "json"));
    }

    #[test]
    fn delivery_keeps_reports_only_for_transient_failures() {
        use reqwest::StatusCode;
        assert_eq!(delivery(Ok(StatusCode::OK)), Delivery::Done);
        assert_eq!(delivery(Ok(StatusCode::UNAUTHORIZED)), Delivery::Done);
        assert_eq!(delivery(Ok(StatusCode::TOO_MANY_REQUESTS)), Delivery::Retry);
        assert_eq!(delivery(Ok(StatusCode::BAD_GATEWAY)), Delivery::Retry);
    }

    #[test]
    fn ping_state_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        assert!(PingState::load(dir.path()).last_ping_day.is_none());
        PingState {
            last_ping_day: Some(20_000),
        }
        .save(dir.path())
        .unwrap();
        assert_eq!(PingState::load(dir.path()).last_ping_day, Some(20_000));
    }
}
