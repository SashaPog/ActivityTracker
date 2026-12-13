//! Tauri app: starts the tracker runtime and serves read-only queries to the UI.
#![forbid(unsafe_code)]

mod autostart;
mod browser;
mod commands;
mod live;
mod overlay;
mod settings;
#[cfg(windows)]
mod sources;
mod startup;
mod tracking;
mod tray;
#[cfg(test)]
mod ts_types;

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use rusqlite::Connection;
use tauri::{Manager, RunEvent};
use tracker_base::flavour::Flavour;
use tracker_browser::stage::SharedTabs;
use tracker_engine::collector::Config;
use tracker_engine::runtime::Runtime;

use commands::{CmdResult, CommandError};

/// Log folder inside `app_local_data_dir` (SPEC §10).
const LOG_DIR: &str = "logs";

/// Tracker state shared with commands.
pub(crate) struct Tracker {
    /// The running sampler/collector threads; taken on exit to flush.
    runtime: Mutex<Option<Runtime>>,
    /// Read-only connection for UI queries (the collector owns the writer).
    pub(crate) reader: Mutex<Connection>,
    /// The one connection of the commands that write. The collector has its
    /// own for the segments.
    writer: Mutex<Connection>,
    /// The database file, for the Data page.
    pub(crate) db_path: PathBuf,
    /// What the browser extensions say, on its way to the tracker.
    pub(crate) tabs: SharedTabs,
}

impl Tracker {
    pub(crate) fn writer(&self) -> CmdResult<MutexGuard<'_, Connection>> {
        self.writer
            .lock()
            .map_err(|_| CommandError::Internal("writer lock poisoned".into()))
    }

    /// Changes a setting or a rule the tracker goes by, and tells it at once.
    /// The writer stays locked until then, so that the last change wins.
    pub(crate) fn change<T>(
        &self,
        change: impl FnOnce(&mut Connection) -> CmdResult<T>,
    ) -> CmdResult<T> {
        let mut conn = self.writer()?;
        let done = change(&mut conn)?;
        let config = Config::read(&conn)?;
        let runtime = self.runtime.lock();
        let runtime =
            runtime.map_err(|_| CommandError::Internal("tracker lock poisoned".into()))?;
        if let Some(rt) = runtime.as_ref() {
            rt.configure(config);
        }
        Ok(done)
    }
}

/// Logs at info level to the size-rotated `logs/tracker.log` in `dir`, and
/// to stderr in debug builds (SPEC §10). Without a log file the app runs on.
fn init_logging(dir: &Path) {
    use tracing_subscriber::fmt::writer::MakeWriterExt;
    use tracker_base::logging::{LOG_KEEP_FILES, LOG_MAX_BYTES, RollingFile};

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
        tracker_base::logging::log_panics();
        tracing::info!(version = env!("CARGO_PKG_VERSION"), "app starting");
    }
}

/// Starts tracking into `db_path`. The writer opens (and migrates) the file
/// first, so the reader can open it afterwards.
fn start_tracker(db_path: &Path) -> tracker_store::Result<Tracker> {
    let tabs = SharedTabs::default();
    #[cfg(windows)]
    let runtime = Some(sources::start(db_path, &tabs)?);
    #[cfg(not(windows))]
    let runtime: Option<Runtime> = {
        tracing::warn!("tracking is only supported on Windows");
        None
    };
    let writer = tracker_store::open(db_path)?;
    let reader = tracker_store::open_read_only(db_path)?;
    Ok(Tracker {
        runtime: Mutex::new(runtime),
        reader: Mutex::new(reader),
        writer: Mutex::new(writer),
        db_path: db_path.to_path_buf(),
        tabs,
    })
}

/// Shown when a debug build has the prod identifier (SPEC §0).
const REFUSED_START: &str = "This debug build has the prod identifier, so it would write to the \
data you use daily. Start development builds with `pnpm tauri dev`, which uses \
tauri.dev.conf.json (the dev flavour).";

/// Backs the DB up if this build is new to it (SPEC §10.1). On failure the
/// app stops before anything opens the DB.
fn backup_or_exit(dir: &Path, db_path: &Path, version: &str) {
    match tracker_store::backup::backup_before_upgrade(db_path, version, chrono::Utc::now()) {
        Ok(Some(path)) => tracing::info!(
            file = %path.file_name().map(|n| n.to_string_lossy()).unwrap_or_default(),
            "backup made"
        ),
        Ok(None) => {}
        Err(e) => startup::fail(startup::Step::Backup, &e, dir),
    }
}

/// Stores the version that opened the DB, for the next start's backup check.
fn record_version(tracker: &Tracker, version: &str) {
    let result = tracker
        .writer()
        .and_then(|c| Ok(tracker_store::backup::record_version(&c, version)?));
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
        startup::error_box(REFUSED_START);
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
            let db_path = dir.join(tracker_store::DB_FILE);
            // Before anything creates it.
            let had_database = db_path.exists();
            let version = app.package_info().version.to_string();
            backup_or_exit(&dir, &db_path, &version);
            let tracker = start_tracker(&db_path)
                .unwrap_or_else(|e| startup::fail(startup::Step::Open, &e, &dir));
            record_version(&tracker, &version);
            app.manage(tracker);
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
            commands::stats_strips,
            commands::stats_current_day,
            settings::settings_get,
            settings::settings_set,
            commands::app_set_kind,
            commands::app_update,
            commands::apps_list,
            commands::data_info,
            tracking::tracking_status,
            tracking::tracking_pause,
            tracking::tracking_resume,
            autostart::autostart_get,
            autostart::autostart_set,
            browser::browser_reregister,
            browser::browser_status,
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
