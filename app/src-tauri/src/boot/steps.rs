//! The steps of the start, in the order they run. Each does one thing and
//! leaves what the next needs in the app's state.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use tauri::{App, Manager};
use tracker_base::flavour::Flavour;

use super::{Action, Failure, Step, StepResult, run_all};
use crate::{Tracker, autostart, browser, live, lock, overlay, quick, startup, tracking, tray};

/// Log folder inside `app_local_data_dir` (SPEC §10).
const LOG_DIR: &str = "logs";

/// What the steps share while the app starts.
pub struct Boot<'a> {
    app: &'a mut App,
    flavour: Flavour,
    dir: PathBuf,
    /// Whether the database existed before this start.
    had_database: bool,
    /// Whether this start took the data over from the old folder.
    took_over: bool,
    version: String,
}

impl Boot<'_> {
    fn db_path(&self) -> PathBuf {
        self.dir.join(tracker_store::DB_FILE)
    }
}

/// The steps of the start, in order.
pub(super) fn steps<'a>() -> [Step<Boot<'a>>; 12] {
    use Action::{Do, Try};
    [
        Step {
            name: "data folder",
            action: Try(data_folder),
        },
        // Before the log, which is taken over too.
        Step {
            name: "old folder",
            action: Try(old_folder),
        },
        Step {
            name: "logging",
            action: Do(logging),
        },
        Step {
            name: "backup",
            action: Try(backup),
        },
        Step {
            name: "database",
            action: Try(database),
        },
        Step {
            name: "autostart",
            action: Do(autostart_for_new_install),
        },
        Step {
            name: "browser",
            action: Do(browser_link),
        },
        Step {
            name: "overlay",
            action: Do(overlay_windows),
        },
        Step {
            name: "live",
            action: Do(live_view),
        },
        Step {
            name: "tray",
            action: Try(tray_icon),
        },
        Step {
            name: "window",
            action: Do(dashboard_window),
        },
        // Last: a start that fails must not start again (SPEC §10).
        Step {
            name: "restart",
            action: Do(|_| crate::restart::arm()),
        },
    ]
}

/// Runs the start. A database that can't be used ends the app with a
/// message box; any other failed step is returned to Tauri.
pub fn start(app: &mut App, flavour: Flavour) -> Result<(), Box<dyn std::error::Error>> {
    let mut boot = Boot {
        version: app.package_info().version.to_string(),
        app,
        flavour,
        dir: PathBuf::new(),
        had_database: false,
        took_over: false,
    };
    let Err(failed) = run_all(&steps(), &mut boot) else {
        return Ok(());
    };
    tracing::error!(step = failed.step, "the start failed");
    match failed.failure {
        Failure::Database(step, e) => startup::fail(step, &e, &boot.dir),
        Failure::Other(e) => Err(e),
    }
}

fn data_folder(b: &mut Boot) -> StepResult {
    b.dir = b.app.path().app_local_data_dir()?;
    std::fs::create_dir_all(&b.dir)?;
    Ok(())
}

/// The data of Activity Tracker, as the app was called (SPEC §10.1).
fn old_folder(b: &mut Boot) -> StepResult {
    let new = &b.app.config().identifier;
    let Some(old) = tracker_base::flavour::old_name(new) else {
        return Ok(());
    };
    let running = tracker_win::instance_running(&old);
    b.took_over = crate::old_folder::take_over(&b.dir.with_file_name(&old), &b.dir, running)
        .map_err(|e| {
            let e = tracker_base::Error::Invariant(e.to_string());
            Failure::Database(startup::Step::TakeOver, e.into())
        })?;
    Ok(())
}

fn logging(b: &mut Boot) {
    init_logging(&b.dir);
    if b.took_over {
        tracing::info!("data taken over from the old folder");
    }
    tracing::info!(flavour = ?b.flavour, "flavour");
    b.app.manage(b.flavour);
}

/// Backs the DB up if this build is new to it (SPEC §10.1). Before anything
/// creates the file.
fn backup(b: &mut Boot) -> StepResult {
    let db_path = b.db_path();
    b.had_database = db_path.exists();
    let made =
        tracker_store::backup::backup_before_upgrade(&db_path, &b.version, jiff::Timestamp::now())
            .map_err(|e| Failure::Database(startup::Step::Backup, e))?;
    if let Some(path) = made {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy())
            .unwrap_or_default();
        tracing::info!(file = %name, "backup made");
    }
    Ok(())
}

/// Starts the tracker and stores the version that opened the DB, for the
/// next start's backup check.
fn database(b: &mut Boot) -> StepResult {
    let tracker =
        Tracker::start(&b.db_path()).map_err(|e| Failure::Database(startup::Step::Open, e))?;
    record_version(&tracker, &b.version);
    b.app.manage(tracker);
    crate::categories::refresh_in_background(b.app.handle());
    Ok(())
}

fn autostart_for_new_install(b: &mut Boot) {
    let handle = b.app.handle().clone();
    autostart::enable_for_new_install(b.flavour, b.had_database, |on| {
        autostart::apply(&handle, on)
    });
}

fn browser_link(b: &mut Boot) {
    browser::init(b.app.handle(), b.flavour, &b.dir);
}

fn overlay_windows(b: &mut Boot) {
    b.app.manage(overlay::Overlay::default());
    let handle = b.app.handle();
    if let Some(tracker) = handle.try_state::<Tracker>()
        && let Ok(conn) = tracker.live_reader()
    {
        overlay::init(handle, &conn);
    }
}

fn live_view(b: &mut Boot) {
    b.app.manage(lock::Lock::default());
    b.app.manage(quick::Requests::default());
    b.app.manage(live::LiveDetail::default());
    live::spawn_emitter(b.app.handle().clone());
}

fn tray_icon(b: &mut Boot) -> StepResult {
    b.app.manage(tracking::Shown::default());
    tray::create(b.app.handle())?;
    // Shows a pause restored from the DB in the tray.
    tracking::sync(b.app.handle());
    // Also for a start that stays in the tray.
    crate::report_notice::check(b.app.handle());
    Ok(())
}

/// The window is not created from the config (`create: false`): an
/// autostart launch stays in the tray.
fn dashboard_window(b: &mut Boot) {
    if autostart::starts_minimized(std::env::args()) {
        tracing::info!("started minimized");
    } else {
        tray::open_dashboard(b.app.handle());
    }
}

fn record_version(tracker: &Tracker, version: &str) {
    let result = tracker
        .writer()
        .and_then(|c| Ok(tracker_store::backup::record_version(&c, version)?));
    if let Err(e) = result {
        tracing::warn!(error = %e, "app version not recorded");
    }
}

/// The time of a log line in the system's time zone.
struct LocalTime;

impl tracing_subscriber::fmt::time::FormatTime for LocalTime {
    fn format_time(&self, w: &mut tracing_subscriber::fmt::format::Writer<'_>) -> std::fmt::Result {
        let now = jiff::ZonedDateTime::now();
        write!(w, "{}", now.strftime("%Y-%m-%dT%H:%M:%S%.3f%:z"))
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
        .with_timer(LocalTime);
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
    if jiff::tz::TimeZone::system().is_unknown() {
        tracing::warn!("system time zone unknown, days are counted in UTC");
    }
    if result.is_ok() {
        tracker_base::logging::log_panics();
        tracing::info!(version = env!("CARGO_PKG_VERSION"), "app starting");
    }
}
