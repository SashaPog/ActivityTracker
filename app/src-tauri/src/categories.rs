//! The categories module in the shell: keeping the resolved categories
//! current (SPEC §5.3.3).

use tauri::{AppHandle, Manager};

use crate::Tracker;

/// Resolves all activities again, on a thread of its own: the start and the
/// switch don't wait for it. The rules or an app's kind may have changed
/// while nobody looked. Does nothing with the module off.
pub fn refresh_in_background(app: &AppHandle) {
    let app = app.clone();
    let spawned = std::thread::Builder::new()
        .name("categories".into())
        .spawn(move || {
            let tracker = app.state::<Tracker>();
            let done = tracker
                .writer()
                .and_then(|mut conn| Ok(tracker_categories::refresh(&mut conn)?));
            if let Err(e) = done {
                tracing::warn!(error = %e, "categories not resolved");
            }
        });
    if let Err(e) = spawned {
        tracing::warn!(error = %e, "categories thread not started");
    }
}
