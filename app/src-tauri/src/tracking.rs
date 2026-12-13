//! Pause and resume (SPEC §6.6, task 3.7): the commands, the tray actions
//! and the `tracking` event. The runtime owns the pause; this module only
//! asks it and tells the UI and the tray when it changed, including when a
//! timed pause ran out by itself (checked once a second by [`sync`]).

use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tracker_base::pause::Pause;

use crate::Tracker;
use crate::commands::CommandError;

/// The event the UI listens to; sent when the pause state changes.
pub const TRACKING_EVENT: &str = "tracking";
/// Longest timed pause the commands accept: a day.
const MAX_PAUSE_MINUTES: u32 = 24 * 60;

/// `paused_until_ms` is `null` for a pause until resumed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "TrackingStatus"))]
pub struct TrackingStatusDto {
    pub paused: bool,
    pub paused_until_ms: Option<i64>,
}

impl From<Option<Pause>> for TrackingStatusDto {
    fn from(p: Option<Pause>) -> Self {
        Self {
            paused: p.is_some(),
            paused_until_ms: match p {
                Some(Pause::Until(t)) => Some(t),
                _ => None,
            },
        }
    }
}

/// The pause last told to the UI and tray, to send changes only.
#[derive(Debug, Default)]
pub struct Shown(Mutex<Option<Option<Pause>>>);

/// The runtime's current pause; `None` also when tracking is not running.
pub fn current(app: &AppHandle) -> Option<Pause> {
    let tracker = app.try_state::<Tracker>()?;
    let rt = tracker.runtime.lock().ok()?;
    rt.as_ref()?.pause_state()
}

/// Checks `minutes` (`None` = until resumed).
pub fn check_minutes(minutes: Option<u32>) -> Result<Option<u32>, CommandError> {
    match minutes {
        Some(m) if m == 0 || m > MAX_PAUSE_MINUTES => Err(CommandError::InvalidArgument(format!(
            "minutes must be 1..={MAX_PAUSE_MINUTES}"
        ))),
        m => Ok(m),
    }
}

/// Pauses for `minutes` (or until resumed) from now, or changes how long.
pub fn pause(app: &AppHandle, minutes: Option<u32>) -> Result<(), CommandError> {
    let minutes = check_minutes(minutes)?;
    {
        let tracker = app
            .try_state::<Tracker>()
            .ok_or_else(|| CommandError::Internal("tracker not started".into()))?;
        let rt = tracker
            .runtime
            .lock()
            .map_err(|_| CommandError::Internal("tracker lock poisoned".into()))?;
        let rt = rt
            .as_ref()
            .ok_or_else(|| CommandError::Internal("tracking is not running".into()))?;
        let now_ms = chrono::Utc::now().timestamp_millis();
        rt.pause(Pause::for_minutes(now_ms, minutes));
    }
    tracing::info!(minutes = ?minutes, "pause requested");
    sync(app);
    Ok(())
}

/// Resumes now; no-op when not paused.
pub fn resume(app: &AppHandle) {
    let resumed = app.try_state::<Tracker>().is_some_and(|tracker| {
        tracker
            .runtime
            .lock()
            .ok()
            .and_then(|rt| rt.as_ref().map(tracker_engine::runtime::Runtime::resume))
            .unwrap_or(false)
    });
    if resumed {
        tracing::info!("resume requested");
    }
    sync(app);
}

/// Tells the tray and the UI if the pause changed since the last call.
pub fn sync(app: &AppHandle) {
    let now = current(app);
    let Some(shown) = app.try_state::<Shown>() else {
        return;
    };
    {
        let Ok(mut last) = shown.0.lock() else {
            return;
        };
        if *last == Some(now) {
            return;
        }
        *last = Some(now);
    }
    crate::tray::show_pause(app, now);
    let _ = app.emit(TRACKING_EVENT, TrackingStatusDto::from(now));
    crate::browser::broadcast_status(app);
}

#[tauri::command]
pub fn tracking_status(app: AppHandle) -> TrackingStatusDto {
    current(&app).into()
}

/// Pauses for `minutes` (1 to 1440), or until resumed when `null`.
#[tauri::command]
pub fn tracking_pause(app: AppHandle, minutes: Option<u32>) -> Result<(), CommandError> {
    pause(&app, minutes)
}

#[tauri::command]
pub fn tracking_resume(app: AppHandle) {
    resume(&app);
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn status_serializes_for_the_ui() {
        let v = |p| serde_json::to_value(TrackingStatusDto::from(p)).expect("json");
        assert_eq!(v(None), json!({"paused": false, "paused_until_ms": null}));
        assert_eq!(
            v(Some(Pause::Until(42))),
            json!({"paused": true, "paused_until_ms": 42})
        );
        assert_eq!(
            v(Some(Pause::UntilResumed)),
            json!({"paused": true, "paused_until_ms": null})
        );
    }

    #[test]
    fn minutes_are_checked() {
        assert!(check_minutes(Some(0)).is_err());
        assert!(check_minutes(Some(MAX_PAUSE_MINUTES + 1)).is_err());
        assert_eq!(check_minutes(Some(15)).expect("ok"), Some(15));
        assert_eq!(check_minutes(None).expect("ok"), None);
    }
}
