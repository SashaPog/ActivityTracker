//! The app the user was in last, asked of Windows itself: for the tray's
//! "Hide current app" (SPEC §6.6), where the taskbar and our menu are in
//! front at the time of the click. What is recorded plays no part, so private
//! mode and rules change nothing here.

use std::ffi::c_void;

use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GWL_EXSTYLE, GetWindowLongW, GetWindowTextLengthW, IsWindowVisible,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
};
use windows::core::BOOL;

use super::window::{ForegroundWindowSource, window_pid};

/// Windows that float over others or are no app's main window.
const NOT_AN_APP: u32 = WS_EX_TOOLWINDOW.0 | WS_EX_TOPMOST.0 | WS_EX_NOACTIVATE.0;

/// Cloaked: on another virtual desktop, or a suspended UWP app.
fn cloaked(hwnd: HWND) -> bool {
    let mut value = 0u32;
    let size = u32::try_from(size_of::<u32>()).unwrap_or(0);
    // SAFETY: `value` is a valid DWORD and `size` is its exact size, as
    // DWMWA_CLOAKED requires.
    let read = unsafe {
        DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED, (&raw mut value).cast::<c_void>(), size)
    };
    read.is_ok() && value != 0
}

/// A window a user can have been working in.
fn worked_in(hwnd: HWND) -> bool {
    // SAFETY: plain FFI calls; any HWND is accepted.
    let (visible, style, title) = unsafe {
        (
            IsWindowVisible(hwnd).as_bool(),
            GetWindowLongW(hwnd, GWL_EXSTYLE),
            GetWindowTextLengthW(hwnd),
        )
    };
    visible && title > 0 && style.cast_unsigned() & NOT_AN_APP == 0 && !cloaked(hwnd)
}

unsafe extern "system" fn collect(hwnd: HWND, lparam: LPARAM) -> BOOL {
    // SAFETY: `lparam` is the `&mut Vec<HWND>` of `top_windows`, valid and
    // exclusively ours for the duration of `EnumWindows`.
    let windows = unsafe { &mut *(lparam.0 as *mut Vec<HWND>) };
    windows.push(hwnd);
    BOOL(1)
}

/// The top-level windows, the topmost first.
fn top_windows() -> Vec<HWND> {
    let mut windows: Vec<HWND> = Vec::new();
    // SAFETY: the callback only dereferences `lparam` as the vector borrowed
    // here, which outlives the synchronous enumeration.
    unsafe {
        let _ = EnumWindows(Some(collect), LPARAM((&raw mut windows) as isize));
    }
    windows
}

/// The exe name of the app whose window is nearest the front, this process
/// and the exe named `but` aside.
pub fn last_used_app(but: &str) -> Option<String> {
    let own = std::process::id();
    let mut source = ForegroundWindowSource::new();
    top_windows()
        .into_iter()
        .filter(|&hwnd| worked_in(hwnd) && window_pid(hwnd) != Some(own))
        .filter_map(|hwnd| source.window(hwnd))
        .map(|w| w.exe_name)
        .find(|exe| exe != but)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "needs a desktop with an open window"]
    fn some_app_was_used_last() {
        let exe = last_used_app("").expect("a window");
        println!("{exe}");
        assert!(exe.ends_with(".exe"));
    }
}
