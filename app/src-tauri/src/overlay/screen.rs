//! What the screens look like: the monitors and the window in front, as the
//! plain rects the layout works with.

use tauri::AppHandle;
use tracker_base::model::Rect;
use tracker_overlay::Monitor;

/// The monitors as plain rects (physical px).
pub(super) fn monitors(app: &AppHandle) -> Vec<Monitor> {
    let primary = app
        .primary_monitor()
        .ok()
        .flatten()
        .and_then(|m| m.name().cloned());
    app.available_monitors()
        .unwrap_or_default()
        .into_iter()
        .map(|m| {
            let w = m.work_area();
            let name = m.name().cloned().unwrap_or_default();
            Monitor {
                primary: primary.as_deref() == Some(name.as_str()),
                work: Rect {
                    left: w.position.x,
                    top: w.position.y,
                    right: w.position.x + i32::try_from(w.size.width).unwrap_or(0),
                    bottom: w.position.y + i32::try_from(w.size.height).unwrap_or(0),
                },
                scale: m.scale_factor(),
                name,
            }
        })
        .collect()
}

#[cfg(windows)]
pub(super) fn front_rect() -> Option<Rect> {
    tracker_win::foreground_rect()
}

#[cfg(not(windows))]
pub(super) fn front_rect() -> Option<Rect> {
    None
}
