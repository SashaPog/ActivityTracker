//! The overlay window (SPEC §9.10, task 3.11): a small transparent,
//! always-on-top, click-through window over whatever is in front. It never
//! takes focus (except in Move mode) and never touches other processes.
//!
//! The window exists only while shown. The live emitter thread drives it
//! once a second (and at once when woken): it creates or destroys the
//! window, places it and sends it the `overlay` event. Commands and the
//! hotkey only change state and wake that thread, so window creation never
//! runs on the event loop.

use std::sync::mpsc::Sender;
use std::sync::{Mutex, MutexGuard};

use chrono::Local;
use rusqlite::Connection;
use serde::Serialize;
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, State, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder, Window,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use tracker_core::collector::LiveSnapshot;
use tracker_core::model::Rect;
use tracker_core::overlay::{
    self as core, Corner, Monitor, OverlaySettings, OverlayView, Placement, Position,
};

use crate::Tracker;
use crate::commands::CommandError;
use crate::live::NowLabelDto;
use crate::tray::MAIN_WINDOW;

pub const OVERLAY_WINDOW: &str = "overlay";
/// The overlay content, sent to the overlay window only.
const OVERLAY_EVENT: &str = "overlay";
/// Sent to the dashboard when the settings or status change (hotkey).
const CHANGED_EVENT: &str = "overlay-changed";

#[derive(Default)]
struct Inner {
    settings: OverlaySettings,
    move_mode: bool,
    /// The shortcut string registered now, if any.
    registered: Option<String>,
    /// Set when registering the hotkey failed (held by another app).
    hotkey_error: Option<String>,
    /// What the window was last set to, so it is only moved on change.
    placed: Option<Placement>,
    /// Whether the window is in its Move-mode (interactive) state.
    interactive: bool,
}

/// Overlay state, managed by the app.
#[derive(Default)]
pub struct Overlay {
    inner: Mutex<Inner>,
    /// Wakes the emitter thread (set by `live::spawn_emitter`).
    wake: Mutex<Option<Sender<()>>>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl Overlay {
    pub fn set_waker(&self, tx: Sender<()>) {
        *lock(&self.wake) = Some(tx);
    }

    fn wake(&self) {
        if let Some(tx) = lock(&self.wake).as_ref() {
            let _ = tx.send(());
        }
    }

    /// Whether the emitter needs a snapshot for the overlay this tick.
    pub fn wants_ticks(&self) -> bool {
        let i = lock(&self.inner);
        (i.settings.enabled && (i.move_mode || i.settings.visible)) || i.placed.is_some()
    }
}

/// The settings and status for Settings.
#[derive(Debug, Clone, Serialize)]
pub struct OverlayStatusDto {
    pub settings: OverlaySettings,
    /// "Ctrl+Shift+O is in use by another app", or `None`.
    pub hotkey_error: Option<String>,
    pub move_mode: bool,
}

fn status(i: &Inner) -> OverlayStatusDto {
    OverlayStatusDto {
        settings: i.settings.clone(),
        hotkey_error: i.hotkey_error.clone(),
        move_mode: i.move_mode,
    }
}

#[derive(Debug, Clone, Serialize)]
struct FrontAppDto {
    label: NowLabelDto,
    on_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
struct TodayDto {
    used_ms: Option<i64>,
    active_ms: Option<i64>,
    afk_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
struct GameDto {
    name: String,
    played_ms: i64,
    afk_ms: i64,
}

/// The `overlay` event payload: durations only, formatted by the UI.
#[derive(Debug, Clone, Serialize)]
struct OverlayDto {
    opacity: u8,
    move_mode: bool,
    /// `bottom` for the bottom corners: content sticks to the bottom edge.
    anchor: &'static str,
    app: Option<FrontAppDto>,
    today: TodayDto,
    game: Option<GameDto>,
}

fn overlay_dto(s: &OverlaySettings, move_mode: bool, v: OverlayView) -> OverlayDto {
    let anchor = match s.position {
        Position::Corner {
            corner: Corner::BottomLeft | Corner::BottomRight,
        } => "bottom",
        _ => "top",
    };
    OverlayDto {
        opacity: s.opacity,
        move_mode,
        anchor,
        app: v.app.map(|a| FrontAppDto {
            label: a.label.into(),
            on_ms: a.on_ms,
        }),
        today: TodayDto {
            used_ms: v.today.used_ms,
            active_ms: v.today.active_ms,
            afk_ms: v.today.afk_ms,
        },
        game: v.game.map(|g| GameDto {
            name: g.name,
            played_ms: g.played_ms,
            afk_ms: g.afk_ms,
        }),
    }
}

/// Loads the settings and registers the hotkey if enabled (app setup).
pub fn init(app: &AppHandle, conn: &Connection) {
    let settings = core::settings::load(conn).unwrap_or_else(|e| {
        tracing::warn!(error = %e, "overlay settings unreadable; defaults");
        OverlaySettings::default()
    });
    tracing::info!(enabled = settings.enabled, "overlay settings loaded");
    let state = app.state::<Overlay>();
    let mut i = lock(&state.inner);
    i.settings = settings;
    apply_hotkey(app, &mut i);
}

/// Registers the hotkey the settings ask for, if it is not registered yet.
/// A failure is kept for Settings and not retried until the hotkey or the
/// switch changes.
fn apply_hotkey(app: &AppHandle, i: &mut Inner) {
    let want = if i.settings.enabled {
        core::parse_hotkey(&i.settings.hotkey)
            .ok()
            .map(|h| h.shortcut())
    } else {
        None
    };
    if want == i.registered {
        return;
    }
    let gs = app.global_shortcut();
    if let Some(old) = i.registered.take()
        && let Err(e) = gs.unregister(old.as_str())
    {
        tracing::warn!(error = %e, "overlay hotkey unregister failed");
    }
    i.hotkey_error = None;
    let Some(want) = want else {
        tracing::info!("overlay hotkey off");
        return;
    };
    match gs.register(want.as_str()) {
        Ok(()) => {
            tracing::info!(hotkey = %i.settings.hotkey, "overlay hotkey registered");
            i.registered = Some(want);
        }
        Err(e) => {
            tracing::warn!(hotkey = %i.settings.hotkey, error = %e, "overlay hotkey unavailable");
            i.hotkey_error = Some(format!(
                "{} is in use by another app. Pick another shortcut.",
                i.settings.hotkey
            ));
        }
    }
}

/// The global shortcut plugin with the overlay's handler: the only shortcut
/// registered is the overlay hotkey, so any press toggles it.
pub fn shortcut_plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, _shortcut, event| {
            if event.state == ShortcutState::Pressed {
                toggle(app);
            }
        })
        .build()
}

/// Stores `s` and returns what was stored.
fn store(tracker: &Tracker, s: OverlaySettings) -> Result<OverlaySettings, CommandError> {
    // The reader is read-only; a short-lived writer is fine for a rare edit.
    let mut conn = tracker_core::db::open(&tracker.db_path)?;
    Ok(core::settings::save(&mut conn, s)?)
}

/// The hotkey: shows or hides the overlay and remembers it.
fn toggle(app: &AppHandle) {
    let state = app.state::<Overlay>();
    let tracker = app.state::<Tracker>();
    let next = {
        let i = lock(&state.inner);
        if !i.settings.enabled || i.move_mode {
            return;
        }
        OverlaySettings {
            visible: !i.settings.visible,
            ..i.settings.clone()
        }
    };
    match store(&tracker, next) {
        Ok(stored) => {
            tracing::info!(visible = stored.visible, "overlay toggled");
            lock(&state.inner).settings = stored;
        }
        Err(e) => tracing::warn!(error = %e, "overlay toggle not stored"),
    }
    let _ = app.emit_to(MAIN_WINDOW, CHANGED_EVENT, ());
    state.wake();
}

#[tauri::command]
pub fn overlay_get(state: State<'_, Overlay>) -> OverlayStatusDto {
    status(&lock(&state.inner))
}

/// Validates, stores and applies the settings (hotkey at once).
#[tauri::command]
pub fn overlay_set(
    app: AppHandle,
    state: State<'_, Overlay>,
    tracker: State<'_, Tracker>,
    settings: OverlaySettings,
) -> Result<OverlayStatusDto, CommandError> {
    let stored = store(&tracker, settings)?;
    let mut i = lock(&state.inner);
    let hotkey_changed = stored.hotkey != i.settings.hotkey || stored.enabled != i.settings.enabled;
    i.settings = stored;
    if !i.settings.enabled {
        i.move_mode = false;
    }
    // A hotkey that failed is retried only when it or the switch changes.
    if hotkey_changed || i.hotkey_error.is_none() {
        apply_hotkey(&app, &mut i);
    }
    let out = status(&i);
    drop(i);
    state.wake();
    Ok(out)
}

/// Starts Move mode (Settings): the overlay shows and can be dragged.
#[tauri::command]
pub fn overlay_move_start(state: State<'_, Overlay>) -> OverlayStatusDto {
    let mut i = lock(&state.inner);
    if i.settings.enabled {
        i.move_mode = true;
    }
    let out = status(&i);
    drop(i);
    state.wake();
    out
}

/// Ends Move mode (the overlay's Done / Esc, or Cancel with `save: false`).
/// Saving stores the window's position as a custom position.
#[tauri::command]
pub fn overlay_move_end(
    app: AppHandle,
    window: Window,
    state: State<'_, Overlay>,
    tracker: State<'_, Tracker>,
    save: bool,
) -> Result<(), CommandError> {
    let next = {
        let i = lock(&state.inner);
        if !i.move_mode {
            return Ok(());
        }
        i.settings.clone()
    };
    if save {
        let pos = window
            .outer_position()
            .map_err(|e| CommandError::Internal(e.to_string()))?;
        let size = window
            .outer_size()
            .map_err(|e| CommandError::Internal(e.to_string()))?;
        let rect = Rect {
            left: pos.x,
            top: pos.y,
            right: pos.x + i32::try_from(size.width).unwrap_or(0),
            bottom: pos.y + i32::try_from(size.height).unwrap_or(0),
        };
        if let Some(position) = core::custom_position(&monitors(&app), &rect) {
            let stored = store(&tracker, OverlaySettings { position, ..next })?;
            tracing::info!("overlay position saved");
            lock(&state.inner).settings = stored;
        }
    }
    {
        let mut i = lock(&state.inner);
        i.move_mode = false;
        // Re-place it from the settings on the next tick.
        i.placed = None;
    }
    let _ = app.emit_to(MAIN_WINDOW, CHANGED_EVENT, ());
    state.wake();
    Ok(())
}

/// The monitors as plain rects (physical px).
fn monitors(app: &AppHandle) -> Vec<Monitor> {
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
fn front_rect() -> Option<Rect> {
    tracker_core::platform::windows::foreground_rect()
}

#[cfg(not(windows))]
fn front_rect() -> Option<Rect> {
    None
}

fn create(app: &AppHandle, p: Placement) -> tauri::Result<WebviewWindow> {
    let w = WebviewWindowBuilder::new(app, OVERLAY_WINDOW, WebviewUrl::App("overlay.html".into()))
        .title("Activity Tracker overlay")
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        // Shown without activation and never activated (WS_EX_NOACTIVATE).
        .focused(false)
        .focusable(false)
        .visible(false)
        .build()?;
    w.set_ignore_cursor_events(true)?;
    w.set_size(PhysicalSize::new(p.width, p.height))?;
    w.set_position(PhysicalPosition::new(p.x, p.y))?;
    w.show()?;
    tracing::info!("overlay shown");
    Ok(w)
}

/// What one tick decided, computed under the reader lock.
pub struct Prepared {
    settings: OverlaySettings,
    move_mode: bool,
    /// `None` when the collector did not answer in time.
    front_game: Option<bool>,
    view: Option<OverlayView>,
}

/// First half of a tick (emitter thread, reader locked): the decision and
/// the content. No window calls here, so no lock is held across them.
pub fn prepare(app: &AppHandle, snap: Option<&LiveSnapshot>, conn: &Connection) -> Prepared {
    let (settings, move_mode) = {
        let state = app.state::<Overlay>();
        let i = lock(&state.inner);
        (i.settings.clone(), i.move_mode)
    };
    let front_game = snap.map(|snap| core::front_is_game(conn, snap).unwrap_or(false));
    let view = snap
        .filter(|_| core::should_show(&settings, move_mode, front_game.unwrap_or(true)))
        .and_then(|snap| {
            core::overlay_view(conn, &Local, day_start(conn), snap, &settings.items)
                .map_err(|e| tracing::warn!(error = %e, "overlay update failed"))
                .ok()
        });
    Prepared {
        settings,
        move_mode,
        front_game,
        view,
    }
}

/// Second half of a tick (emitter thread, no locks held across window
/// calls, which wait for the event loop): show, hide, place and update.
pub fn apply(app: &AppHandle, p: Prepared) {
    let state = app.state::<Overlay>();
    let window = app.get_webview_window(OVERLAY_WINDOW);
    // Without a snapshot keep the current state rather than flicker.
    let front_game = p.front_game.unwrap_or(window.is_some());
    if !core::should_show(&p.settings, p.move_mode, front_game) {
        if let Some(w) = window {
            match w.destroy() {
                Ok(()) => tracing::info!("overlay hidden"),
                Err(e) => tracing::warn!(error = %e, "overlay close failed"),
            }
        }
        let mut i = lock(&state.inner);
        i.placed = None;
        i.interactive = false;
        return;
    }
    let size = core::size(&p.settings.items, p.move_mode);
    let placement = match (&window, p.move_mode) {
        // Move mode keeps it where it is; it only grows by the Done bar.
        (Some(w), true) => w.outer_position().ok().map(|pos| {
            let scale = w.scale_factor().unwrap_or(1.0);
            let px = |v: u32| (f64::from(v) * scale).round() as u32;
            Placement {
                x: pos.x,
                y: pos.y,
                width: px(size.0),
                height: px(size.1),
            }
        }),
        _ => core::place(
            &p.settings.position,
            &monitors(app),
            front_rect().as_ref(),
            size,
        ),
    };
    let Some(placement) = placement else {
        return;
    };
    let (placed, interactive) = {
        let i = lock(&state.inner);
        (i.placed, i.interactive)
    };
    let (window, interactive) = match window {
        Some(w) => {
            if placed != Some(placement) {
                let _ = w.set_size(PhysicalSize::new(placement.width, placement.height));
                if !p.move_mode {
                    let _ = w.set_position(PhysicalPosition::new(placement.x, placement.y));
                }
            }
            (w, interactive)
        }
        None => match create(app, placement) {
            Ok(w) => (w, false),
            Err(e) => {
                tracing::error!(error = %e, "overlay window failed");
                return;
            }
        },
    };
    if interactive != p.move_mode {
        // Move mode: interactive and focusable, so it can be dragged and
        // take Esc; otherwise click-through and never focused.
        let _ = window.set_ignore_cursor_events(!p.move_mode);
        let _ = window.set_focusable(p.move_mode);
        if p.move_mode {
            let _ = window.set_focus();
        }
    }
    {
        let mut i = lock(&state.inner);
        i.placed = Some(placement);
        i.interactive = p.move_mode;
    }
    if let Some(view) = p.view {
        let _ = app.emit_to(
            OVERLAY_WINDOW,
            OVERLAY_EVENT,
            overlay_dto(&p.settings, p.move_mode, view),
        );
    }
}

fn day_start(conn: &Connection) -> u32 {
    tracker_core::db::settings::day_start_hour(conn)
        .unwrap_or(tracker_core::db::settings::DEFAULT_DAY_START_HOUR)
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use tracker_core::overlay::{FrontApp, Game, Today};
    use tracker_core::stats::NowLabel;

    use super::*;

    #[test]
    fn payload_has_names_only_and_the_anchor() {
        let s = OverlaySettings {
            position: Position::Corner {
                corner: Corner::BottomLeft,
            },
            opacity: 60,
            ..OverlaySettings::default()
        };
        let v = OverlayView {
            app: Some(FrontApp {
                label: NowLabel::Private,
                on_ms: Some(5000),
            }),
            today: Today {
                used_ms: Some(10),
                active_ms: None,
                afk_ms: Some(2),
            },
            game: Some(Game {
                name: "Space Game".into(),
                played_ms: 7,
                afk_ms: 1,
            }),
        };
        let j = serde_json::to_value(overlay_dto(&s, false, v)).expect("json");
        assert_eq!(
            j,
            json!({
                "opacity": 60,
                "move_mode": false,
                "anchor": "bottom",
                "app": {"label": {"type": "private"}, "on_ms": 5000},
                "today": {"used_ms": 10, "active_ms": null, "afk_ms": 2},
                "game": {"name": "Space Game", "played_ms": 7, "afk_ms": 1}
            })
        );
    }
}
