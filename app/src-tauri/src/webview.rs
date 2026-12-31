//! How every window's `WebView2` is started, and in which theme.

use tauri::{AppHandle, Manager, Theme};

/// The browser switches of all windows. They share one data folder, so their
/// switches must be the same, or a window is not created.
///
/// GPU rasterization is off: with it, lines under scrolled content stayed
/// broken and left pieces of themselves behind (task 7.12.2). The other three
/// are what Tauri passes when nothing is set.
pub const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,\
     msSmartScreenProtection --disable-gpu-rasterization";

/// The setting `ui.theme`: `dark`, `light` or `system`; `None` before the
/// tracker exists.
pub fn theme_setting(app: &AppHandle) -> Option<String> {
    let tracker = app.try_state::<crate::Tracker>()?;
    let conn = tracker.live_reader().ok()?;
    tracker_store::settings::UI_THEME.read(&conn).ok()
}

/// For a window's frame and what its page is told; `None`: as in Windows.
pub fn theme(app: &AppHandle) -> Option<Theme> {
    match theme_setting(app).as_deref() {
        Some("light") => Some(Theme::Light),
        Some("system") => None,
        _ => Some(Theme::Dark),
    }
}

/// Gives the open dashboard the theme that was just chosen.
pub fn apply_theme(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(crate::tray::MAIN_WINDOW)
        && let Err(e) = window.set_theme(theme(app))
    {
        tracing::warn!(error = %e, "theme of the window not set");
    }
}
