//! Tauri app: starts the tracker runtime and serves read-only queries to the UI.

mod autostart;
mod browser;
mod commands;
mod live;
mod overlay;
mod tracking;
mod tray;

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use rusqlite::Connection;
use tauri::{Manager, RunEvent};
use tracker_core::flavour::Flavour;
use tracker_core::platform::error_box;
use tracker_core::runtime::Runtime;

/// Log folder inside `app_local_data_dir` (SPEC §10).
const LOG_DIR: &str = "logs";

/// Tracker state shared with commands.
pub(crate) struct Tracker {
    /// The running sampler/collector threads; taken on exit to flush.
    runtime: Mutex<Option<Runtime>>,
    /// Read-only connection for UI queries (the collector owns the writer).
    pub(crate) reader: Mutex<Connection>,
    /// The database file, for the rare commands that write.
    pub(crate) db_path: PathBuf,
}

/// Logs at info level to the size-rotated `logs/tracker.log` in `dir`, and
/// to stderr in debug builds (SPEC §10). Without a log file the app runs on.
fn init_logging(dir: &Path) {
    use tracing_subscriber::fmt::writer::MakeWriterExt;
    use tracker_core::logging::{LOG_KEEP_FILES, LOG_MAX_BYTES, RollingFile};

    let builder = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .with_ansi(false)
        .with_target(false)
        // Local time with the UTC offset, e.g. 2026-12-09T01:03:39.435+02:00.
        .with_timer(tracing_subscriber::fmt::time::ChronoLocal::new(
            "%Y-%m-%dT%H:%M:%S%.3f%:z".to_owned(),
        ));
    let file = RollingFile::open(&dir.join(LOG_DIR), "tracker", LOG_MAX_BYTES, LOG_KEEP_FILES);
    // `try_init`: a subscriber set earlier (tests, embedding) wins.
    let result = match file {
        Ok(file) if cfg!(debug_assertions) => builder
            .with_writer(Mutex::new(file).and(std::io::stderr))
            .try_init(),
        Ok(file) => builder.with_writer(Mutex::new(file)).try_init(),
        Err(e) => {
            let result = builder.with_writer(std::io::stderr).try_init();
            tracing::warn!(error = %e, "log file unavailable");
            result
        }
    };
    if result.is_ok() {
        tracing::info!(version = env!("CARGO_PKG_VERSION"), "app starting");
    }
}

/// Starts tracking into `db_path`. The writer opens (and migrates) the file
/// first, so the reader can open it afterwards.
fn start_tracker(db_path: &Path) -> tracker_core::Result<Tracker> {
    #[cfg(windows)]
    let runtime = Some(Runtime::start_windows(db_path)?);
    #[cfg(not(windows))]
    let runtime: Option<Runtime> = {
        tracing::warn!("tracking is only supported on Windows");
        drop(tracker_core::db::open(db_path)?);
        None
    };
    let reader = tracker_core::db::open_read_only(db_path)?;
    Ok(Tracker {
        runtime: Mutex::new(runtime),
        reader: Mutex::new(reader),
        db_path: db_path.to_path_buf(),
    })
}

/// Shown when a debug build has the prod identifier (SPEC §0).
const REFUSED_START: &str = "This debug build has the prod identifier, so it would write to the \
data you use daily. Start development builds with `pnpm tauri dev`, which uses \
tauri.dev.conf.json (the dev flavour).";

/// Backs the DB up if this build is new to it (SPEC §10.1). On failure the
/// app stops before anything opens the DB.
fn backup_or_exit(db_path: &Path, version: &str) {
    match tracker_core::db::backup::backup_before_upgrade(db_path, version, chrono::Utc::now()) {
        Ok(Some(path)) => tracing::info!(
            file = %path.file_name().map(|n| n.to_string_lossy()).unwrap_or_default(),
            "backup made"
        ),
        Ok(None) => {}
        Err(e) => {
            tracing::error!(error = %e, "backup before upgrade failed; not starting");
            error_box(
                "Activity Tracker",
                &format!(
                    "Could not back up the database before upgrading, so the app did not start \
                     and nothing was changed.\n\n{e}"
                ),
            );
            std::process::exit(1);
        }
    }
}

/// Stores the version that opened the DB, for the next start's backup check.
fn record_version(db_path: &Path, version: &str) {
    let result = tracker_core::db::open(db_path)
        .and_then(|c| tracker_core::db::backup::record_version(&c, version));
    if let Err(e) = result {
        tracing::warn!(error = %e, "app version not recorded");
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let context = tauri::generate_context!();
    let flavour = Flavour::from_identifier(&context.config().identifier);
    if !flavour.may_start(cfg!(debug_assertions)) {
        eprintln!("{REFUSED_START}");
        error_box("Activity Tracker", REFUSED_START);
        std::process::exit(1);
    }
    let mut builder = tauri::Builder::default()
        // First, so a second launch only focuses this one (SPEC §1). An
        // autostart launch while running opens nothing.
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if !autostart::starts_minimized(&args) {
                tray::open_dashboard(app);
            }
        }));
    // Prod only (SPEC §10): dev never registers autostart.
    if flavour.allows_autostart() {
        builder = builder.plugin(
            tauri_plugin_autostart::Builder::new()
                .args([autostart::MINIMIZED_ARG])
                .build(),
        );
    }
    let app = builder
        .plugin(overlay::shortcut_plugin())
        // The tracker owns this process's keyboard/mouse Raw Input
        // registration (SPEC §2.2.1); tao must not register its own.
        .device_event_filter(tauri::DeviceEventFilter::Always)
        .setup(move |app| {
            let dir = app.path().app_local_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            init_logging(&dir);
            tracing::info!(flavour = ?flavour, "flavour");
            app.manage(flavour);
            let db_path = dir.join(tracker_core::db::DB_FILE);
            // Before anything creates it.
            let had_database = db_path.exists();
            let version = app.package_info().version.to_string();
            backup_or_exit(&db_path, &version);
            app.manage(start_tracker(&db_path)?);
            record_version(&db_path, &version);
            autostart::enable_for_new_install(flavour, had_database, |on| {
                autostart::apply(app.handle(), on)
            });
            browser::init(app.handle(), flavour, &dir);
            app.manage(overlay::Overlay::default());
            if let Some(tracker) = app.try_state::<Tracker>()
                && let Ok(conn) = tracker.reader.lock()
            {
                overlay::init(app.handle(), &conn);
            }
            app.manage(live::LiveDetail::default());
            live::spawn_emitter(app.handle().clone());
            app.manage(tracking::Shown::default());
            tray::create(app.handle())?;
            // Shows a pause restored from the DB in the tray.
            tracking::sync(app.handle());
            // The window is not created from the config (`create: false`):
            // an autostart launch stays in the tray.
            if autostart::starts_minimized(std::env::args()) {
                tracing::info!("started minimized");
            } else {
                tray::open_dashboard(app.handle());
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::stats_summary,
            commands::stats_background,
            commands::stats_blocks,
            commands::stats_top,
            commands::stats_block_detail,
            live::live_set_detail,
            live::live_now,
            commands::settings_set_show_seconds,
            commands::settings_set_passive_cap,
            commands::stats_strips,
            commands::stats_current_day,
            commands::settings_get,
            commands::app_set_kind,
            commands::app_update,
            commands::apps_list,
            commands::settings_set_afk,
            commands::data_info,
            tracking::tracking_status,
            tracking::tracking_pause,
            tracking::tracking_resume,
            autostart::autostart_get,
            autostart::autostart_set,
            browser::browser_reregister,
            browser::browser_status,
            browser::browser_set_popup_seconds,
            overlay::overlay_get,
            overlay::overlay_set,
            overlay::overlay_move_start,
            overlay::overlay_move_end,
        ])
        .build(context)
        .expect("error while building tauri application");

    app.run(|handle, event| match event {
        // Closing the last window destroys it but keeps the app in the
        // tray; only Quit (`exit` with a code) ends it (SPEC §9.1).
        RunEvent::ExitRequested {
            code: None, api, ..
        } => {
            api.prevent_exit();
            tracing::info!("dashboard closed; running in the tray");
        }
        RunEvent::Exit => {
            let Some(tracker) = handle.try_state::<Tracker>() else {
                return;
            };
            // Stop the threads so the open segment is flushed before exit.
            let runtime = match tracker.runtime.lock() {
                Ok(mut guard) => guard.take(),
                Err(poisoned) => poisoned.into_inner().take(),
            };
            if let Some(rt) = runtime {
                rt.stop();
            }
        }
        _ => {}
    });
}
