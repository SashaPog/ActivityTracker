//! How every window's `WebView2` is started.

/// The browser switches of all windows. They share one data folder, so their
/// switches must be the same, or a window is not created.
///
/// GPU rasterization is off: with it, lines under scrolled content stayed
/// broken and left pieces of themselves behind (task 7.12.2). The other three
/// are what Tauri passes when nothing is set.
pub const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,\
     msSmartScreenProtection --disable-gpu-rasterization";
