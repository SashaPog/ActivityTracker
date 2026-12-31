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

use crate::webview::BROWSER_ARGS;
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::Sender;
use std::sync::{Mutex, MutexGuard};

use crate::Tracker;
use jiff::tz::TimeZone;
use rusqlite::Connection;
use serde::Serialize;
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};
use tauri_plugin_global_shortcut::ShortcutState;
use tracker_base::live::LiveSnapshot;
use tracker_base::modules::ModuleSet;
use tracker_overlay::{self as core, Monitor, OverlayData, OverlaySettings, PanelPlan, Placement};

pub mod categories;
pub mod change;
mod dto;
mod screen;

#[cfg(test)]
pub(crate) use dto::OverlayDto;
use dto::{WidgetInfoDto, overlay_dto, widget_infos};
use screen::{front_rect, monitors};

/// The overlay content, sent to each overlay window with its own widgets.
pub(crate) const OVERLAY_EVENT: &str = "overlay";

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
    /// The monitors the windows were last placed on.
    screens: Vec<Monitor>,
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
    /// What "Reset" goes back to.
    pub defaults: OverlaySettings,
    /// The widgets of the table, for the Widgets card.
    pub widgets: Vec<WidgetInfoDto>,
    /// "Ctrl+Shift+O is in use by another app", or `None`.
    pub hotkey_error: Option<String>,
    pub move_mode: bool,
}

fn status(i: &Inner, modules: ModuleSet) -> OverlayStatusDto {
    OverlayStatusDto {
        settings: i.settings.clone(),
        defaults: OverlaySettings::default(),
        widgets: widget_infos(modules),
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
    lock(&state.inner).settings = settings;
    change::apply_hotkey(app, &state);
}

/// The global shortcut plugin with the overlay's handler: the only shortcut
/// registered is the overlay hotkey, so any press toggles it.
pub fn shortcut_plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, _shortcut, event| {
            if event.state == ShortcutState::Pressed {
                // Off the main thread: it stores the change.
                let app = app.clone();
                tauri::async_runtime::spawn_blocking(move || change::toggle(&app));
            }
        })
        .build()
}

fn create(app: &AppHandle, label: &'static str, p: Placement) -> tauri::Result<WebviewWindow> {
    let w = WebviewWindowBuilder::new(app, label, WebviewUrl::App("overlay.html".into()))
        .additional_browser_args(BROWSER_ARGS)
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
    keep_frameless(&w);
    w.show()?;
    tracing::info!(window = label, "overlay shown");
    Ok(w)
}

/// No title bar painted over the panel (task F.1.8).
#[cfg(windows)]
fn keep_frameless(w: &WebviewWindow) {
    let window = w.clone();
    // The window's own thread has to do it.
    let queued = w.run_on_main_thread(move || match window.hwnd() {
        Ok(hwnd) if tracker_win::never_paint_frame(hwnd.0 as isize) => {}
        _ => tracing::warn!("overlay frame painting not stopped"),
    });
    if let Err(e) = queued {
        tracing::warn!(error = %e, "overlay frame painting not stopped");
    }
}

#[cfg(not(windows))]
fn keep_frameless(_: &WebviewWindow) {}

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
            let state = app.state::<Overlay>();
            // Locked once for the whole tick: a second lock would wait for itself.
            let cache = &mut lock(&state.stored);
            core::overlay_data(
                conn,
                &TimeZone::system(),
                snap,
                settings.session_keep_ms(),
                cache,
            )
            .map_err(|e| tracing::warn!(error = %e, "overlay update failed"))
            .ok()
            .map(|mut data| {
                categories::fill(app, snap, conn, &mut data, cache);
                data
            })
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

/// Whether monitors came or went since the last tick. Their windows are then
/// made anew: a window that lived through it can stay unseen on the monitor
/// that is gone (task F.1.9).
fn screens_changed(state: &Overlay, screens: &[Monitor]) -> bool {
    let mut i = lock(&state.inner);
    if i.screens == screens {
        return false;
    }
    i.screens = screens.to_vec();
    !i.placed.is_empty()
}

/// Closes a panel and forgets where it was.
fn drop_panel(app: &AppHandle, state: &Overlay, label: &'static str) {
    close(app, label);
    let mut i = lock(&state.inner);
    i.placed.remove(label);
    i.interactive.remove(label);
}

/// Second half of a tick (emitter thread, no locks held across window
/// calls, which wait for the event loop): show, hide, place and update.
pub fn apply(app: &AppHandle, p: Prepared) {
    let state = app.state::<Overlay>();
    // Without a snapshot keep the current state rather than flicker.
    let labels = core::table::window_labels();
    let any_open = labels.iter().any(|l| app.get_webview_window(l).is_some());
    let front_game = p.front_game.unwrap_or(any_open);
    let screens = monitors(app);
    if screens_changed(&state, &screens) {
        tracing::info!(monitors = screens.len(), "monitors changed");
        // The next tick shows them again, once these are gone.
        for label in labels {
            drop_panel(app, &state, label);
        }
        return;
    }
    let plans = if core::should_show(&p.settings, p.move_mode, front_game) {
        core::plan(
            &p.settings,
            app.state::<Tracker>().modules.get(),
            &screens,
            front_rect().as_ref(),
            p.move_mode,
        )
    } else {
        Vec::new()
    };
    let wanted: Vec<&'static str> = plans.iter().map(|pl| pl.panel.label()).collect();
    for label in labels {
        if !wanted.contains(&label) {
            drop_panel(app, &state, label);
        }
    }
    for plan in &plans {
        show_panel(app, &state, &p, plan);
    }
}

/// Where a panel goes. Move mode keeps a shown panel where it is (it was
/// dragged); it only grows by the bar.
fn target_placement(
    window: Option<&WebviewWindow>,
    move_mode: bool,
    plan: &PanelPlan,
) -> Placement {
    let dragged = window
        .filter(|_| move_mode)
        .and_then(|w| w.outer_position().ok());
    match dragged {
        Some(pos) => Placement {
            x: pos.x,
            y: pos.y,
            ..plan.placement
        },
        None => plan.placement,
    }
}

fn is_at(w: &WebviewWindow, p: Placement) -> bool {
    w.outer_position()
        .is_ok_and(|at| (at.x, at.y) == (p.x, p.y))
}

/// The panel's window, created or moved to `placement`; `None` when it could
/// not be created. The flag says whether it was in its Move-mode state.
fn open_window(
    app: &AppHandle,
    state: &Overlay,
    label: &'static str,
    placement: Placement,
    move_mode: bool,
) -> Option<(WebviewWindow, bool)> {
    let (placed, interactive) = {
        let i = lock(&state.inner);
        (i.placed.get(label).copied(), i.interactive.contains(label))
    };
    let Some(w) = app.get_webview_window(label) else {
        return match create(app, label, placement) {
            Ok(w) => Some((w, false)),
            Err(e) => {
                tracing::error!(error = %e, window = label, "overlay window failed");
                None
            }
        };
    };
    // Windows moves windows by itself, e.g. when a monitor goes away, and
    // then the last placement set says nothing about where the panel is.
    let moved_away = !move_mode && !is_at(&w, placement);
    if moved_away || placed != Some(placement) {
        let _ = w.set_size(PhysicalSize::new(placement.width, placement.height));
        if !move_mode {
            let _ = w.set_position(PhysicalPosition::new(placement.x, placement.y));
        }
    }
    Some((w, interactive))
}

/// Move mode: interactive and focusable, so it can be dragged and take Esc;
/// otherwise click-through and never focused.
fn set_interactive(window: &WebviewWindow, was: bool, move_mode: bool) {
    if was == move_mode {
        return;
    }
    let _ = window.set_ignore_cursor_events(!move_mode);
    let _ = window.set_focusable(move_mode);
    if move_mode {
        let _ = window.set_focus();
    }
}

fn show_panel(app: &AppHandle, state: &Overlay, p: &Prepared, plan: &PanelPlan) {
    let label = plan.panel.label();
    let existing = app.get_webview_window(label);
    let placement = target_placement(existing.as_ref(), p.move_mode, plan);
    let Some((window, was_interactive)) = open_window(app, state, label, placement, p.move_mode)
    else {
        return;
    };
    set_interactive(&window, was_interactive, p.move_mode);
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
        let payload = overlay_dto(&p.settings, p.move_mode, plan, data);
        let _ = app.emit_to(label, OVERLAY_EVENT, payload);
    }
}
