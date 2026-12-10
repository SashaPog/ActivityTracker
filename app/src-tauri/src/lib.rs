//! Tauri app: starts the tracker runtime and serves read-only queries to the UI.

mod commands;
mod live;
mod tracking;
mod tray;

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use rusqlite::Connection;
use tauri::{Manager, RunEvent};
use tracker_core::runtime::Runtime;

/// Database file name inside `app_local_data_dir` (SPEC §5).
const DB_FILE: &str = "tracker.db";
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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        // First, so a second launch only focuses this one (SPEC §1).
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            tray::open_dashboard(app);
        }))
        // The tracker owns this process's keyboard/mouse Raw Input
        // registration (SPEC §2.2.1); tao must not register its own.
        .device_event_filter(tauri::DeviceEventFilter::Always)
        .setup(|app| {
            let dir = app.path().app_local_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            init_logging(&dir);
            app.manage(start_tracker(&dir.join(DB_FILE))?);
            live::spawn_emitter(app.handle().clone());
            app.manage(tracking::Shown::default());
            tray::create(app.handle())?;
            // Shows a pause restored from the DB in the tray.
            tracking::sync(app.handle());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::stats_summary,
            commands::stats_blocks,
            commands::stats_top,
            commands::stats_strips,
            commands::stats_current_day,
            commands::settings_get,
            commands::app_set_kind,
            tracking::tracking_status,
            tracking::tracking_pause,
            tracking::tracking_resume,
        ])
        .build(tauri::generate_context!())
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
