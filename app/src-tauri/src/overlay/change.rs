//! Changes of the overlay's settings: from Settings, the hotkey and Move
//! mode. Each is stored, put in use, and shown at the emitter's next tick.

use rusqlite::Connection;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
use tauri_plugin_global_shortcut::GlobalShortcutExt;
use tracker_base::model::Rect;
use tracker_overlay::{self as core, Layout, OverlaySettings, Panel};

use super::{Overlay, OverlayStatusDto, lock, monitors, status};
use crate::Tracker;
use crate::commands::{CmdResult, blocking};
use crate::tray::MAIN_WINDOW;

/// Sent to the dashboard when the settings or status change (hotkey).
pub(crate) const CHANGED_EVENT: &str = "overlay-changed";

/// Registers the hotkey the settings ask for, if it is not registered yet.
/// A failure is kept for Settings and not retried until the hotkey or the
/// switch changes.
///
/// The plugin waits for the main thread, so `inner` is not locked meanwhile;
/// holding the writer keeps two changes apart.
pub(super) fn apply_hotkey(app: &AppHandle, state: &Overlay) {
    let (settings, registered) = {
        let i = lock(&state.inner);
        (i.settings.clone(), i.registered.clone())
    };
    let want = if settings.enabled {
        core::parse_hotkey(&settings.hotkey)
            .ok()
            .map(|h| h.shortcut())
    } else {
        None
    };
    if want == registered {
        return;
    }
    let gs = app.global_shortcut();
    if let Some(old) = registered
        && let Err(e) = gs.unregister(old.as_str())
    {
        tracing::warn!(error = %e, "overlay hotkey unregister failed");
    }
    let result = want.map(|want| gs.register(want.as_str()).map(|()| want));
    let mut i = lock(&state.inner);
    (i.registered, i.hotkey_error) = match result {
        None => {
            tracing::info!("overlay hotkey off");
            (None, None)
        }
        Some(Ok(hotkey)) => {
            tracing::info!(hotkey = %settings.hotkey, "overlay hotkey registered");
            (Some(hotkey), None)
        }
        Some(Err(e)) => {
            tracing::warn!(hotkey = %settings.hotkey, error = %e, "overlay hotkey unavailable");
            let text = format!(
                "{} is in use by another app. Pick another shortcut.",
                settings.hotkey
            );
            (None, Some(text))
        }
    };
}

/// Stores `s` and returns what was stored. Every change of the settings
/// holds the writer from reading them to putting them in use, so that none
/// is lost.
fn store(conn: &mut Connection, s: OverlaySettings) -> CmdResult<OverlaySettings> {
    Ok(core::settings::save(conn, s)?)
}

/// For changes made outside the Settings page.
fn tell_settings(app: &AppHandle) {
    let _ = app.emit_to(MAIN_WINDOW, CHANGED_EVENT, ());
    app.state::<Overlay>().wake();
}

/// Stores the settings that `next` makes of the current ones and of whether
/// Move mode is on; `None` leaves them.
fn edit(
    app: &AppHandle,
    next: impl FnOnce(OverlaySettings, bool) -> Option<OverlaySettings>,
) -> CmdResult<()> {
    let state = app.state::<Overlay>();
    let tracker = app.state::<Tracker>();
    let mut conn = tracker.writer()?;
    let (settings, move_mode) = {
        let i = lock(&state.inner);
        (i.settings.clone(), i.move_mode)
    };
    if let Some(next) = next(settings, move_mode) {
        let stored = store(&mut conn, next)?;
        tracing::info!(visible = stored.visible, "overlay settings stored");
        lock(&state.inner).settings = stored;
    }
    Ok(())
}

/// The hotkey: shows or hides the overlay and remembers it.
pub(super) fn toggle(app: &AppHandle) {
    let toggled = edit(app, |s, move_mode| {
        (s.enabled && !move_mode).then_some(OverlaySettings {
            visible: !s.visible,
            ..s
        })
    });
    if let Err(e) = toggled {
        tracing::warn!(error = %e, "overlay toggle not stored");
    }
    tell_settings(app);
}

#[tauri::command(async)]
pub fn overlay_get(app: AppHandle) -> OverlayStatusDto {
    let modules = app.state::<Tracker>().modules.get();
    status(&lock(&app.state::<Overlay>().inner), modules)
}

/// Validates, stores and applies the settings (hotkey at once).
#[tauri::command]
pub async fn overlay_set(app: AppHandle, settings: OverlaySettings) -> CmdResult<OverlayStatusDto> {
    blocking(app, |app| set(app, settings)).await
}

fn set(app: &AppHandle, settings: OverlaySettings) -> CmdResult<OverlayStatusDto> {
    let state = app.state::<Overlay>();
    let tracker = app.state::<Tracker>();
    let mut conn = tracker.writer()?;
    let stored = store(&mut conn, settings)?;
    let retry_hotkey = {
        let mut i = lock(&state.inner);
        let changed = stored.hotkey != i.settings.hotkey || stored.enabled != i.settings.enabled;
        i.settings = stored;
        if !i.settings.enabled {
            i.move_mode = false;
        }
        // A hotkey that failed is retried only when it or the switch changes.
        changed || i.hotkey_error.is_none()
    };
    if retry_hotkey {
        apply_hotkey(app, &state);
    }
    state.wake();
    let modules = tracker.modules.get();
    Ok(status(&lock(&state.inner), modules))
}

/// Starts Move mode (Settings): every panel shows and can be dragged.
#[tauri::command(async)]
pub fn overlay_move_start(app: AppHandle) -> OverlayStatusDto {
    let state = app.state::<Overlay>();
    let modules = app.state::<Tracker>().modules.get();
    let out = {
        let mut i = lock(&state.inner);
        if i.settings.enabled {
            i.move_mode = true;
        }
        status(&i, modules)
    };
    state.wake();
    out
}

fn window_rect(w: &WebviewWindow) -> Option<Rect> {
    let pos = w.outer_position().ok()?;
    let size = w.outer_size().ok()?;
    Some(Rect {
        left: pos.x,
        top: pos.y,
        right: pos.x + i32::try_from(size.width).unwrap_or(0),
        bottom: pos.y + i32::try_from(size.height).unwrap_or(0),
    })
}

/// An overlay window listens now: its content is sent at once, not at the
/// next tick. What was sent while its page loaded is lost (task F.1.15).
#[tauri::command(async)]
pub fn overlay_ready(app: AppHandle) {
    app.state::<Overlay>().wake();
}

/// Ends Move mode (Done / Esc on any panel, or Cancel with `save: false`).
/// Saving stores every shown panel's position as a custom position: the
/// Combined panel's, or each widget's in Separate.
#[tauri::command]
pub async fn overlay_move_end(app: AppHandle, save: bool) -> CmdResult<()> {
    blocking(app, move |app| move_end(app, save)).await
}

fn move_end(app: &AppHandle, save: bool) -> CmdResult<()> {
    edit(app, |s, move_mode| {
        (save && move_mode).then(|| with_positions(app, s))
    })?;
    {
        let state = app.state::<Overlay>();
        let mut i = lock(&state.inner);
        if !std::mem::take(&mut i.move_mode) {
            return Ok(());
        }
        // Re-place them from the settings on the next tick.
        i.placed.clear();
    }
    tell_settings(app);
    Ok(())
}

/// `settings` with each shown panel where it is now.
fn with_positions(app: &AppHandle, mut settings: OverlaySettings) -> OverlaySettings {
    let mons = monitors(app);
    let panels: Vec<Panel> = match settings.layout {
        Layout::Combined => vec![Panel::Combined],
        Layout::Separate => settings
            .widgets
            .on_in_order()
            .into_iter()
            .map(Panel::Widget)
            .collect(),
    };
    for panel in panels {
        let position = app
            .get_webview_window(panel.label())
            .and_then(|w| window_rect(&w))
            .and_then(|rect| core::custom_position(&mons, &rect));
        let Some(position) = position else {
            continue;
        };
        match panel {
            Panel::Combined => settings.position = position,
            Panel::Widget(id) => settings.widgets.set_position(id, position),
        }
    }
    settings
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dragging the opacity slider stores every step (AUDIT P4).
    #[test]
    fn storing_settings_opens_no_database() {
        let tracker = crate::tracker::tests::in_memory();
        for opacity in 30..=100 {
            let s = OverlaySettings {
                opacity,
                ..OverlaySettings::default()
            };
            let mut conn = tracker.writer().expect("writer");
            assert_eq!(store(&mut conn, s).expect("stored").opacity, opacity);
        }
        let stored = core::settings::load(&tracker.writer().expect("writer"));
        assert_eq!(stored.expect("load").opacity, 100);
        assert!(!tracker.db_path.exists());
    }
}
