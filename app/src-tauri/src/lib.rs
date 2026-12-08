//! Tauri app: starts the tracker runtime and serves read-only queries to the UI.

use std::path::Path;
use std::sync::Mutex;

use rusqlite::Connection;
use serde::Serialize;
use tauri::{Manager, RunEvent, State};
use tracker_core::runtime::Runtime;

/// Database file name inside `app_local_data_dir` (SPEC §5).
const DB_FILE: &str = "tracker.db";
/// Log folder inside `app_local_data_dir` (SPEC §10).
const LOG_DIR: &str = "logs";

/// Tracker state shared with commands.
struct Tracker {
    /// The running sampler/collector threads; taken on exit to flush.
    runtime: Mutex<Option<Runtime>>,
    /// Read-only connection for UI queries (the collector owns the writer).
    reader: Mutex<Connection>,
}

/// Error returned to the UI as `{ code, message }` (SPEC §9.9).
#[derive(Debug, Serialize)]
struct CommandError {
    code: &'static str,
    message: String,
}

impl From<tracker_core::Error> for CommandError {
    fn from(e: tracker_core::Error) -> Self {
        Self {
            code: "db",
            message: e.to_string(),
        }
    }
}

/// One row of the minimal "today" table.
#[derive(Debug, Serialize)]
struct TitleRow {
    exe_name: Option<String>,
    title: Option<String>,
    state: String,
    duration_ms: i64,
}

/// Today's total for one state.
#[derive(Debug, Serialize)]
struct StateRow {
    state: String,
    duration_ms: i64,
}

fn lock_reader(tracker: &Tracker) -> Result<std::sync::MutexGuard<'_, Connection>, CommandError> {
    tracker.reader.lock().map_err(|_| CommandError {
        code: "internal",
        message: "reader lock poisoned".into(),
    })
}

/// Main-layer time per (app, title, state) in `[from_ms, to_ms)`.
#[tauri::command]
fn time_by_title(
    tracker: State<'_, Tracker>,
    from_ms: i64,
    to_ms: i64,
) -> Result<Vec<TitleRow>, CommandError> {
    let conn = lock_reader(&tracker)?;
    let rows = tracker_core::db::time_by_title(&conn, from_ms, to_ms)?;
    Ok(rows
        .into_iter()
        .map(|r| TitleRow {
            exe_name: r.exe_name,
            title: r.title,
            state: r.state,
            duration_ms: r.duration_ms,
        })
        .collect())
}

/// Main-layer time per state in `[from_ms, to_ms)`.
#[tauri::command]
fn time_by_state(
    tracker: State<'_, Tracker>,
    from_ms: i64,
    to_ms: i64,
) -> Result<Vec<StateRow>, CommandError> {
    let conn = lock_reader(&tracker)?;
    let rows = tracker_core::db::time_by_state(&conn, from_ms, to_ms)?;
    Ok(rows
        .into_iter()
        .map(|r| StateRow {
            state: r.state,
            duration_ms: r.duration_ms,
        })
        .collect())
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
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        // The tracker owns this process's keyboard/mouse Raw Input
        // registration (SPEC §2.2.1); tao must not register its own.
        .device_event_filter(tauri::DeviceEventFilter::Always)
        .setup(|app| {
            let dir = app.path().app_local_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            init_logging(&dir);
            app.manage(start_tracker(&dir.join(DB_FILE))?);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![time_by_title, time_by_state])
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|handle, event| {
        if let RunEvent::Exit = event
            && let Some(tracker) = handle.try_state::<Tracker>()
        {
            // Stop the threads so the open segment is flushed before exit.
            let runtime = match tracker.runtime.lock() {
                Ok(mut guard) => guard.take(),
                Err(poisoned) => poisoned.into_inner().take(),
            };
            if let Some(rt) = runtime {
                rt.stop();
            }
        }
    });
}
