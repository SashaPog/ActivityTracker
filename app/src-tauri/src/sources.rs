//! Connects the engine with its sources. Only the shell knows both sides.

use std::path::Path;
use std::sync::Arc;

use tracker_base::model::{Clock, SystemClock};
use tracker_core::platform::input::PhysicalInput;
use tracker_core::platform::windows::{SystemEventsThread, Win32HeartbeatSource};
use tracker_core::runtime::{Runtime, TICK_MS};
use tracker_store as db;

/// Opens (and migrates) the database at `db_path` and starts tracking with
/// the Win32 sources and the system clock. Without system events (their
/// window could not be created) tracking still runs, but lock and sleep are
/// not recognized.
pub fn start(db_path: &Path) -> db::Result<Runtime> {
    let conn = db::open(db_path)?;
    let clock: Arc<dyn Clock> = Arc::new(SystemClock::new());
    // Physical input (SPEC §2.2.1): written by the events window's Raw
    // Input, read by the sampler; it falls back while not live.
    let physical = Arc::new(PhysicalInput::new());
    let sampler_physical = Arc::clone(&physical);
    let mut runtime = Runtime::start(conn, clock, TICK_MS, move || {
        Win32HeartbeatSource::with_physical_input(sampler_physical)
    })?;
    if let Some(sink) = runtime.event_sink() {
        match SystemEventsThread::spawn(sink, physical) {
            Ok(events) => runtime.attach(events),
            Err(e) => tracing::error!(error = %e, "system events unavailable"),
        }
    }
    Ok(runtime)
}
