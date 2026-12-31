//! Tray icon, menu and dashboard window lifecycle (SPEC §9.1, §9.8).
//!
//! Closing the dashboard destroys its WebView; the app keeps running in the
//! tray and the window is recreated from the config on "Open dashboard".
//! The tooltip ("Today: 5 h 12 min used · now: …") is refreshed when the
//! pointer enters the icon, from the privacy-filtered live snapshot. While
//! tracking is paused the icon is grey with a pause badge, the tooltip says
//! so and Resume is enabled (task 3.7).

use crate::webview::BROWSER_ARGS;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use jiff::tz::TimeZone;
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, WebviewWindowBuilder, Wry};
use tracker_base::flavour::Flavour;
use tracker_base::pause::Pause;

use crate::Tracker;

/// The dashboard window's label (the first window in `tauri.conf.json`).
pub const MAIN_WINDOW: &str = "main";
const TRAY_ID: &str = "tray";
/// Tooltip shown before the first refresh, or when stats are unavailable.
const APP_NAME: &str = "Activity Tracker";

mod icons;
mod tooltip;

use icons::{dev_icon, paused_icon};
use tooltip::{tooltip_in, with_label};

mod id {
    pub const OPEN: &str = "open";
    pub const WIDGET: &str = "widget";
    pub const PAUSE_15: &str = "pause_15";
    pub const PAUSE_30: &str = "pause_30";
    pub const PAUSE_60: &str = "pause_60";
    pub const PAUSE_UNTIL_RESUMED: &str = "pause_until_resumed";
    pub const RESUME: &str = "resume";
    pub const PRIVATE: &str = "private_mode";
    pub const HIDE_APP: &str = "hide_app";
    pub const QUIT: &str = "quit";
}

/// What the tray changes when the pause does.
struct TrayState {
    resume: MenuItem<Wry>,
    private: CheckMenuItem<Wry>,
    icon: Option<Image<'static>>,
    paused_icon: Option<Image<'static>>,
}

/// The tray menu. Resume is enabled while paused.
fn menu(app: &AppHandle) -> tauri::Result<(Menu<Wry>, MenuItem<Wry>, CheckMenuItem<Wry>)> {
    let item = |id: &str, text: &str, enabled: bool| {
        MenuItem::with_id(app, id, text, enabled, None::<&str>)
    };
    let pause = Submenu::with_id_and_items(
        app,
        "pause",
        "Pause",
        true,
        &[
            &item(id::PAUSE_15, "15 min", true)?,
            &item(id::PAUSE_30, "30 min", true)?,
            &item(id::PAUSE_60, "1 h", true)?,
            &item(id::PAUSE_UNTIL_RESUMED, "Until resumed", true)?,
        ],
    )?;
    let resume = item(id::RESUME, "Resume", false)?;
    let on = crate::quick::private_mode(app);
    let private = CheckMenuItem::with_id(app, id::PRIVATE, "Private mode", true, on, None::<&str>)?;
    let hide = item(id::HIDE_APP, "Hide current app…", true)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(
        app,
        &[
            &item(id::OPEN, "Open dashboard", true)?,
            &item(id::WIDGET, "Show widget", true)?,
            &separator,
            &pause,
            &resume,
            &separator,
            &private,
            &hide,
            &separator,
            &item(id::QUIT, "Quit", true)?,
        ],
    )?;
    Ok((menu, resume, private))
}

/// The tray icon of the running flavour, and the paused one made from it.
fn icons(app: &AppHandle) -> (Option<Image<'static>>, Option<Image<'static>>) {
    let dev = flavour(app) == Flavour::Dev;
    let icon = app.default_window_icon().map(|i| {
        if dev {
            Image::new_owned(dev_icon(i.rgba()), i.width(), i.height())
        } else {
            i.clone().to_owned()
        }
    });
    let paused = icon.as_ref().map(|i| {
        let rgba = paused_icon(i.rgba(), i.width(), i.height());
        Image::new_owned(rgba, i.width(), i.height())
    });
    (icon, paused)
}

/// Creates the tray icon with its menu.
pub fn create(app: &AppHandle) -> tauri::Result<TrayIcon> {
    let (menu, resume, private) = menu(app)?;
    let (icon, paused_icon) = icons(app);
    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip(with_label(flavour(app), APP_NAME))
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(on_menu_event)
        .on_tray_icon_event(on_tray_event);
    if let Some(icon) = &icon {
        builder = builder.icon(icon.clone());
    }
    let tray = builder.build(app)?;
    app.manage(TrayState {
        resume,
        private,
        icon,
        paused_icon,
    });
    Ok(tray)
}

/// Shows private mode in the tray.
pub fn show_private(app: &AppHandle, on: bool) {
    if let Some(state) = app.try_state::<TrayState>() {
        let _ = state.private.set_checked(on);
    }
}

/// The click has already switched the check mark.
fn private_clicked(app: &AppHandle) {
    let Some(state) = app.try_state::<TrayState>() else {
        return;
    };
    if let Ok(on) = state.private.is_checked() {
        crate::quick::private_from_tray(app, on);
    }
}

/// Shows `pause` in the tray: icon, Resume item and tooltip.
pub fn show_pause(app: &AppHandle, pause: Option<Pause>) {
    let Some(state) = app.try_state::<TrayState>() else {
        return;
    };
    let _ = state.resume.set_enabled(pause.is_some());
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let icon = if pause.is_some() {
            &state.paused_icon
        } else {
            &state.icon
        };
        if let Err(e) = tray.set_icon(icon.clone()) {
            tracing::warn!(error = %e, "tray icon not set");
        }
    }
    refresh_tooltip(app);
}

fn pause_for(app: &AppHandle, minutes: Option<u32>) {
    if let Err(e) = crate::tracking::pause(app, minutes) {
        tracing::error!(error = %e, "pause failed");
    }
}

fn on_menu_event(app: &AppHandle, event: MenuEvent) {
    match event.id().as_ref() {
        id::OPEN => open_dashboard(app),
        id::WIDGET => crate::widget::open(app),
        id::PAUSE_15 => pause_for(app, Some(15)),
        id::PAUSE_30 => pause_for(app, Some(30)),
        id::PAUSE_60 => pause_for(app, Some(60)),
        id::PAUSE_UNTIL_RESUMED => pause_for(app, None),
        id::RESUME => crate::tracking::resume(app),
        id::PRIVATE => private_clicked(app),
        id::HIDE_APP => crate::quick::hide_current_app(app),
        // `exit` lets `RunEvent::Exit` stop the tracker and flush.
        id::QUIT => app.exit(0),
        _ => {}
    }
}

fn on_tray_event(tray: &TrayIcon, event: TrayIconEvent) {
    match event {
        TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        }
        | TrayIconEvent::DoubleClick {
            button: MouseButton::Left,
            ..
        } => open_dashboard(tray.app_handle()),
        TrayIconEvent::Enter { .. } => refresh_tooltip(tray.app_handle()),
        _ => {}
    }
}

/// Shows and focuses the dashboard, creating it if it was closed. Also used
/// for a second launch (single instance).
pub fn open_dashboard(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        // Best effort: a failure here leaves the window as it was.
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }
    let Some(config) = app
        .config()
        .app
        .windows
        .iter()
        .find(|w| w.label == MAIN_WINDOW)
    else {
        tracing::error!("no dashboard window in the config");
        return;
    };
    let builder = WebviewWindowBuilder::from_config(app, config)
        .map(|b| b.additional_browser_args(BROWSER_ARGS))
        .map(|b| b.theme(crate::webview::theme(app)));
    match builder.and_then(WebviewWindowBuilder::build) {
        Ok(window) => {
            let _ = window.set_focus();
            tracing::info!("dashboard opened");
            crate::report_notice::check(app);
        }
        Err(e) => tracing::error!(error = %e, "dashboard window failed"),
    }
}

/// Set while a tooltip refresh runs, so hovering does not pile them up.
static REFRESHING: AtomicBool = AtomicBool::new(false);

/// Recomputes the tooltip off the event loop (the snapshot may wait).
fn refresh_tooltip(app: &AppHandle) {
    if REFRESHING.swap(true, Ordering::AcqRel) {
        return;
    }
    let app = app.clone();
    let spawned = thread::Builder::new()
        .name("tray-tooltip".into())
        .spawn(move || {
            let text = with_label(flavour(&app), &tooltip_now(&app));
            if let Some(tray) = app.tray_by_id(TRAY_ID)
                && let Err(e) = tray.set_tooltip(Some(text))
            {
                tracing::warn!(error = %e, "tray tooltip not set");
            }
            REFRESHING.store(false, Ordering::Release);
        });
    if spawned.is_err() {
        REFRESHING.store(false, Ordering::Release);
    }
}

/// The running flavour (managed at startup; prod if missing).
fn flavour(app: &AppHandle) -> Flavour {
    app.try_state::<Flavour>().map_or(Flavour::Prod, |f| *f)
}

fn tooltip_now(app: &AppHandle) -> String {
    let Some(tracker) = app.try_state::<Tracker>() else {
        return APP_NAME.to_owned();
    };
    let snap = tracker.snapshot();
    let now_ms = jiff::Timestamp::now().as_millisecond();
    let pause = crate::tracking::current(app);
    let result = match tracker.live_reader() {
        Ok(conn) => tooltip_in(&conn, &TimeZone::system(), snap.as_ref(), now_ms, pause),
        Err(_) => return APP_NAME.to_owned(),
    };
    match result {
        Ok(text) => text,
        Err(e) => {
            tracing::warn!(error = %e, "tray tooltip failed");
            APP_NAME.to_owned()
        }
    }
}
