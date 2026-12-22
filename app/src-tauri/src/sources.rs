//! Connects the engine with its sources and stages. Only the shell knows both sides.

use std::path::Path;
use std::sync::Arc;

use tracker_base::model::{Clock, SystemClock};
use tracker_base::modules::ModuleSwitch;
use tracker_base::stage::Stage;
use tracker_browser::stage::{BrowserStage, SharedTabs, VideoStage};
use tracker_engine::runtime::{Runtime, TICK_MS};
use tracker_signals::background::Background;
use tracker_signals::input::PhysicalInput;
use tracker_store as db;
use tracker_win::{SystemEventsThread, Win32HeartbeatSource};

/// What the modules add to each sample, in this order: background layers
/// choose from what the browser stage left and added.
fn stages(tabs: &SharedTabs) -> Vec<Box<dyn Stage>> {
    vec![
        Box::new(BrowserStage::new(tabs.clone())),
        Box::new(VideoStage::new(tabs.clone())),
        Box::<Background>::default(),
    ]
}

/// Opens (and migrates) the database at `db_path` and starts tracking with
/// the Win32 sources and the system clock. Without system events (their
/// window could not be created) tracking still runs, but lock and sleep are
/// not recognized.
pub fn start(
    db_path: &Path,
    tabs: &SharedTabs,
    modules: &Arc<ModuleSwitch>,
) -> db::Result<Runtime> {
    let conn = db::open(db_path)?;
    // Before the first sample: what was switched off stays off.
    modules.set(crate::modules::initial(&conn));
    let clock: Arc<dyn Clock> = Arc::new(SystemClock::new());
    // Physical input (SPEC §2.2.1): written by the events window's Raw
    // Input, read by the sampler; it falls back while not live.
    let physical = Arc::new(PhysicalInput::new());
    let sampler_physical = Arc::clone(&physical);
    let sampler_modules = Arc::clone(modules);
    let mut runtime = Runtime::start(conn, clock, TICK_MS, stages(tabs), move || {
        Win32HeartbeatSource::with_physical_input(sampler_physical).with_modules(sampler_modules)
    })?;
    if let Some(sink) = runtime.event_sink() {
        match SystemEventsThread::spawn(sink, physical) {
            Ok(events) => runtime.attach(events),
            Err(e) => tracing::error!(error = %e, "system events unavailable"),
        }
    }
    Ok(runtime)
}
