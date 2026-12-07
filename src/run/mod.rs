mod cli;
mod dev_cli;
mod help;

use anyhow::{Context, Result};
use std::env;
use std::path::PathBuf;

use crate::app;
use crate::config;
use crate::plugin;
use crate::terminal;
use crate::update;

/// CLI + TUI bootstrap. The binary only installs the tokio runtime around this function.
///
/// Logging starts first, so a failing subcommand, configuration load or
/// argument parse is recorded in `app.log` as well as printed.
pub async fn run() -> Result<()> {
    let _ = crate::logging::init_logging(&config::paths::get_log_file_path());
    let result = run_app().await;
    // On X11 the text Pairee copied lives in this process: hand it to the
    // clipboard manager, if one runs, before exiting.
    crate::app::sys_helpers::clipboard::release();
    if let Err(e) = &result {
        log::error!("Pairee stopped with an error: {e:#}");
    }
    // The session is saved and the terminal restored (both happen before
    // `app::run` returns): an OS shutdown request may end the process now.
    terminal::cleanup_finished();
    result
}

async fn run_app() -> Result<()> {
    // Non-interactive subcommands (elevated helper, plugin and developer CLIs)
    // `args_os`: `env::args` panics on an argument that is not UTF-8 (a
    // folder name in a legacy encoding on Unix).
    let args: Vec<std::ffi::OsString> = env::args_os().collect();
    let text_args: Vec<String> = args
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    if cli::run_subcommand(&text_args).await? {
        return Ok(());
    }

    // 0. Interactive arguments, validated before anything starts (in the
    // configured language, so errors are localized)
    config::load_configured_language();
    let launch = crate::launch_args::LaunchArgs::parse(args.iter().skip(1).cloned())
        .map_err(|e| anyhow::anyhow!(e.message()))?;

    // 0b. Spawn a standalone terminal window when asked to
    if launch.standalone
        && terminal::standalone::check_and_launch_standalone(&args).unwrap_or(false)
    {
        return Ok(());
    }

    // 1. Load configuration TOML profiles
    let config =
        config::AppConfig::load_or_create().context("Failed to initialize config files")?;
    if launch.no_mouse {
        terminal::mouse::disable_from_cli();
    }

    // Opt-in diagnostics: sends reports left by a crash in the previous run
    // and today's ping, only if the user allowed them (off by default).
    crate::telemetry::init(&config.settings);
    crate::telemetry::ping(
        &config::localization::get_active_language_code(),
        &config.keybindings.preset,
    );

    // Restore the terminal (raw mode, alternate screen, mouse capture) on panic
    // so the message is readable and the user's shell stays usable.
    terminal::panic_hook::install();

    log::info!("Starting Pairee application...");

    // 3-4. Context and state, with the panels of the restored session
    let mut context = app::AppContext::new(config);
    let mut state = initial_state(&context.config.settings, &launch.paths);

    // 5. Launch background update check (if enabled)
    if context.config.settings.auto_update_check {
        let (tx, rx) = tokio::sync::oneshot::channel();
        update::checker::UpdateChecker::check_in_background(tx);
        state.update.check_rx = Some(rx);
        state.update.status = update::UpdateStatus::Checking;
    }

    // 5.5. Initialize and load plugins
    // `Layout:split(rect)` in plugins splits like the quick view draws.
    crate::ui::quickview::install_layout_solver();
    plugin::PluginManager::init();
    if context.config.settings.plugins_enabled {
        // A registry plugin whose folder was replaced by hand loses its
        // trust before anything loads (see `plugin::source`).
        let resets = plugin::source::reconcile(&mut context.config);
        if !resets.is_empty() {
            state
                .dialogs
                .push(app::state::PopupType::warning(resets.join("\n")));
        }
        plugin::PluginManager::load_all_plugins(&context.config).await;
    } else {
        log::info!("Plugins disabled by feature flag; skipping load");
    }

    // 6. Hand execution over to main loop
    let exit_dir = app::run(context, state).await?;
    report_exit_dir(&launch, exit_dir.as_deref());

    log::info!("Pairee exited cleanly.");
    Ok(())
}

/// Hands the focused panel's folder to a shell wrapper (`--cwd-file`,
/// `--print-cwd`) once the terminal is restored.
pub(crate) fn report_exit_dir(
    launch: &crate::launch_args::LaunchArgs,
    dir: Option<&std::path::Path>,
) {
    if let Some(file) = &launch.cwd_file
        && let Err(e) = app::session::cwd::write_cwd_file(file, dir)
    {
        log::warn!("Failed to write the cwd file {}: {e}", file.display());
    }
    if launch.print_cwd
        && let Some(dir) = dir
    {
        let _ = app::session::cwd::print_dir(dir);
    }
}

/// The state at startup: sorting and panel options from the settings, then
/// the panels of `app::session::start` (setup defaults, last session,
/// command-line folders) with any notices queued for display.
pub(crate) fn initial_state(
    settings: &config::settings::Settings,
    cli_paths: &[PathBuf],
) -> app::AppState {
    let current_dir = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let right_dir = current_dir
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| current_dir.clone());
    let mut state = app::AppState::new(current_dir, right_dir);
    state.apply_settings(settings);
    for notice in app::session::start(&mut state, settings, cli_paths) {
        state.dialogs.push(app::state::PopupType::info(notice));
    }
    state
}
