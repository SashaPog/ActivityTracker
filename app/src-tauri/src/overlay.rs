//! The overlay windows (SPEC §9.10, tasks 3.11 and 3.12): small transparent,
//! always-on-top, click-through panels over whatever is in front, made of
//! widgets. One window per panel: `overlay` in Combined layout, one per
//! widget in Separate. They never take focus (except in Move mode) and never
//! touch other processes.
//!
//! Windows exist only while shown. The live emitter thread drives them once
//! a second (and at once when woken): it creates or destroys them, places
//! them and sends each its own `overlay` event. Commands and the hotkey only
//! change state and wake that thread, so window creation never runs on the
//! event loop.

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::Sender;
use std::sync::{Mutex, MutexGuard};

use chrono::Local;
use rusqlite::Connection;
use serde::Serialize;
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, State, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use tracker_base::live::LiveSnapshot;
use tracker_base::model::Rect;
use tracker_overlay::{
    self as core, Layout, Monitor, OverlayData, OverlaySettings, Panel, PanelPlan, Placement,
};

use crate::Tracker;
use crate::commands::CommandError;
use crate::tray::MAIN_WINDOW;

mod dto;

#[cfg(test)]
pub(crate) use dto::OverlayDto;
use dto::overlay_dto;

/// The overlay content, sent to each overlay window with its own widgets.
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
    /// What each window was last set to, so it is only moved on change.
    placed: HashMap<&'static str, Placement>,
    /// Windows in their Move-mode (interactive) state.
    interactive: HashSet<&'static str>,
}

/// Overlay state, managed by the app.
#[derive(Default)]
pub struct Overlay {
    inner: Mutex<Inner>,
    /// Stored totals of the last tick; only the emitter thread uses it.
    stored: Mutex<core::StoredCache>,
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

    /// Whether the emitter needs to tick the overlay (also to close windows).
    pub fn wants_ticks(&self) -> bool {
        let i = lock(&self.inner);
        (i.settings.enabled && (i.move_mode || i.settings.visible)) || !i.placed.is_empty()
    }
}

/// The settings and status for Settings.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "OverlayStatus"))]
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
    Ok(core::settings::save(&mut *tracker.writer()?, s)?)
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

/// Starts Move mode (Settings): every panel shows and can be dragged.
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

/// Ends Move mode (Done / Esc on any panel, or Cancel with `save: false`).
/// Saving stores every shown panel's position as a custom position: the
/// Combined panel's, or each widget's in Separate.
#[tauri::command]
pub fn overlay_move_end(
    app: AppHandle,
    state: State<'_, Overlay>,
    tracker: State<'_, Tracker>,
    save: bool,
) -> Result<(), CommandError> {
    let mut next = {
        let i = lock(&state.inner);
        if !i.move_mode {
            return Ok(());
        }
        i.settings.clone()
    };
    if save {
        let mons = monitors(&app);
        let panels: Vec<Panel> = match next.layout {
            Layout::Combined => vec![Panel::Combined],
            Layout::Separate => next
                .widgets
                .on_in_order()
                .into_iter()
                .map(Panel::Widget)
                .collect(),
        };
        for panel in panels {
            let Some(rect) = app
                .get_webview_window(panel.label())
                .and_then(|w| window_rect(&w))
            else {
                continue;
            };
            let Some(position) = core::custom_position(&mons, &rect) else {
                continue;
            };
            match panel {
                Panel::Combined => next.position = position,
                Panel::Widget(id) => next.widgets.set_position(id, position),
            }
        }
        let stored = store(&tracker, next)?;
        tracing::info!("overlay positions saved");
        lock(&state.inner).settings = stored;
    }
    {
        let mut i = lock(&state.inner);
        i.move_mode = false;
        // Re-place them from the settings on the next tick.
        i.placed.clear();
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
    tracker_win::foreground_rect()
}

#[cfg(not(windows))]
fn front_rect() -> Option<Rect> {
    None
}

fn create(app: &AppHandle, label: &'static str, p: Placement) -> tauri::Result<WebviewWindow> {
    let w = WebviewWindowBuilder::new(app, label, WebviewUrl::App("overlay.html".into()))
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
    tracing::info!(window = label, "overlay shown");
    Ok(w)
}

/// What one tick decided, computed under the reader lock.
pub struct Prepared {
    settings: OverlaySettings,
    move_mode: bool,
    /// `None` when the collector did not answer in time.
    front_game: Option<bool>,
    data: Option<OverlayData>,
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
    let data = snap
        .filter(|_| core::should_show(&settings, move_mode, front_game.unwrap_or(true)))
        .and_then(|snap| {
            core::overlay_data(
                conn,
                &Local,
                day_start(conn),
                snap,
                settings.session_keep_ms(),
                &mut lock(&app.state::<Overlay>().stored),
            )
            .map_err(|e| tracing::warn!(error = %e, "overlay update failed"))
            .ok()
        });
    Prepared {
        settings,
        move_mode,
        front_game,
        data,
    }
}

fn close(app: &AppHandle, label: &str) {
    if let Some(w) = app.get_webview_window(label) {
        match w.destroy() {
            Ok(()) => tracing::info!(window = label, "overlay hidden"),
            Err(e) => tracing::warn!(error = %e, "overlay close failed"),
        }
    }
}

/// Second half of a tick (emitter thread, no locks held across window
/// calls, which wait for the event loop): show, hide, place and update.
pub fn apply(app: &AppHandle, p: Prepared) {
    let state = app.state::<Overlay>();
    // Without a snapshot keep the current state rather than flicker.
    let any_open = Panel::LABELS
        .iter()
        .any(|l| app.get_webview_window(l).is_some());
    let front_game = p.front_game.unwrap_or(any_open);
    let plans = if core::should_show(&p.settings, p.move_mode, front_game) {
        core::plan(
            &p.settings,
            &monitors(app),
            front_rect().as_ref(),
            p.move_mode,
        )
    } else {
        Vec::new()
    };
    let wanted: Vec<&'static str> = plans.iter().map(|pl| pl.panel.label()).collect();
    for label in Panel::LABELS {
        if !wanted.contains(&label) {
            close(app, label);
            let mut i = lock(&state.inner);
            i.placed.remove(label);
            i.interactive.remove(label);
        }
    }
    for plan in &plans {
        show_panel(app, &state, &p, plan);
    }
}

fn show_panel(app: &AppHandle, state: &Overlay, p: &Prepared, plan: &PanelPlan) {
    let label = plan.panel.label();
    let window = app.get_webview_window(label);
    // Move mode keeps a shown panel where it is; it only grows by the bar.
    let placement = match (&window, p.move_mode) {
        (Some(w), true) => w
            .outer_position()
            .ok()
            .map(|pos| Placement {
                x: pos.x,
                y: pos.y,
                ..plan.placement
            })
            .unwrap_or(plan.placement),
        _ => plan.placement,
    };
    let (placed, interactive) = {
        let i = lock(&state.inner);
        (i.placed.get(label).copied(), i.interactive.contains(label))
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
        None => match create(app, label, placement) {
            Ok(w) => (w, false),
            Err(e) => {
                tracing::error!(error = %e, window = label, "overlay window failed");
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
        i.placed.insert(label, placement);
        if p.move_mode {
            i.interactive.insert(label);
        } else {
            i.interactive.remove(label);
        }
    }
    if let Some(data) = &p.data {
        let _ = app.emit_to(
            label,
            OVERLAY_EVENT,
            overlay_dto(&p.settings, p.move_mode, plan, data),
        );
    }
}

fn day_start(conn: &Connection) -> u32 {
    let hour = tracker_store::settings::DAY_START_HOUR.read(conn);
    hour.unwrap_or(tracker_store::settings::DEFAULT_DAY_START_HOUR)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dragging the opacity slider stores every step (AUDIT P4).
    #[test]
    fn storing_settings_opens_no_database() {
        let db = || Mutex::new(tracker_store::open_in_memory().expect("db"));
        let tracker = Tracker {
            runtime: Mutex::default(),
            reader: db(),
            writer: db(),
            db_path: "no-such-folder/tracker.db".into(),
            tabs: tracker_browser::stage::SharedTabs::default(),
        };
        for opacity in 30..=100 {
            let s = OverlaySettings {
                opacity,
                ..OverlaySettings::default()
            };
            assert_eq!(store(&tracker, s).expect("stored").opacity, opacity);
        }
        let stored = core::settings::load(&tracker.writer().expect("writer"));
        assert_eq!(stored.expect("load").opacity, 100);
        assert!(!tracker.db_path.exists());
    }
}
