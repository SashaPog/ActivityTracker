//! Foreground window source (SPEC §2.2).
//!
//! Minimized windows and shell surfaces (desktop, taskbar) report `None`.
//! UWP apps are hosted by `ApplicationFrameHost.exe`; their real process is
//! found among the frame's child windows.

use std::ffi::c_void;

use tracker_base::model::{Rect, WindowInfo};
use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::Graphics::Dwm::{DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
use windows::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromWindow};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, GetClassNameW, GetForegroundWindow, GetWindowRect, GetWindowTextLengthW,
    GetWindowTextW, GetWindowThreadProcessId, IsIconic,
};
use windows::core::BOOL;

use super::process::ProcessResolver;

/// Exe that hosts UWP app windows.
pub(super) const UWP_HOST_EXE: &str = "applicationframehost.exe";

/// Window classes of the shell: the desktop, the taskbars and the flyout of
/// hidden tray icons.
const SHELL_CLASSES: &[&str] = &[
    "Progman",
    "WorkerW",
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
    "TopLevelWindowForOverflowXamlIsland",
    "NotifyIconOverflowWindow",
];

/// The window class of Chromium browser frames, popups and bubbles.
const CHROMIUM_FRAME_CLASS: &str = "Chrome_WidgetWin_1";

/// Longest class name is 256 chars (`WNDCLASS` limit).
const CLASS_BUF_LEN: usize = 257;

/// Initial title buffer; grows to the longest title seen.
const TITLE_BUF_LEN: usize = 256;

/// True if `class` (UTF-16, no terminator) equals `name`; no allocation.
fn class_is(class: &[u16], name: &str) -> bool {
    name.encode_utf16().eq(class.iter().copied())
}

/// True if `class` (UTF-16, no terminator) is a shell window class.
pub(super) fn is_shell_class(class: &[u16]) -> bool {
    SHELL_CLASSES.iter().any(|s| class_is(class, s))
}

/// Samples the focused top-level window. Owns the process cache and reusable
/// buffers, so a tick does not allocate beyond the returned strings.
pub struct ForegroundWindowSource {
    processes: ProcessResolver,
    /// The last sampled foreground process runs elevated.
    elevated: bool,
    title_buf: Vec<u16>,
    class_buf: [u16; CLASS_BUF_LEN],
    /// Length of the class name of the last sampled window in `class_buf`.
    class_len: usize,
}

impl Default for ForegroundWindowSource {
    fn default() -> Self {
        Self::new()
    }
}

impl ForegroundWindowSource {
    pub fn new() -> Self {
        Self {
            processes: ProcessResolver::win32(),
            elevated: false,
            title_buf: vec![0; TITLE_BUF_LEN],
            class_buf: [0; CLASS_BUF_LEN],
            class_len: 0,
        }
    }

    /// Whether the process of the last [`Self::sample`] runs elevated;
    /// `false` when it returned `None`.
    pub fn foreground_elevated(&self) -> bool {
        self.elevated
    }

    /// The current foreground window, or `None` for no window, a minimized
    /// window, the shell, or a process that just exited.
    pub fn sample(&mut self) -> Option<WindowInfo> {
        self.elevated = false;
        // SAFETY: no arguments; returns a possibly-null HWND.
        let hwnd = unsafe { GetForegroundWindow() };
        if hwnd.is_invalid() {
            return None;
        }
        self.window(hwnd)
    }

    /// What `hwnd` shows, or `None` for a minimized window, the shell or a
    /// process that just exited.
    pub(super) fn window(&mut self, hwnd: HWND) -> Option<WindowInfo> {
        // SAFETY: `IsIconic` accepts any HWND, including stale ones.
        if unsafe { IsIconic(hwnd) }.as_bool() || self.is_shell(hwnd) {
            return None;
        }

        let host_pid = window_pid(hwnd)?;
        let host = self.processes.get(host_pid)?;
        let mut resolved = (
            host_pid,
            host.exe_name.clone(),
            host.exe_path.clone(),
            host.description.clone(),
        );
        let mut elevated = host.elevated;
        if resolved.1 == UWP_HOST_EXE
            && let Some(child) = hosted_child_pid(hwnd, host_pid)
            && let Some(app) = self.processes.get(child)
        {
            // Otherwise (app suspended or starting) the frame host is reported.
            resolved = (
                child,
                app.exe_name.clone(),
                app.exe_path.clone(),
                app.description.clone(),
            );
            elevated = app.elevated;
        }
        self.elevated = elevated;
        let (pid, exe_name, exe_path, description) = resolved;
        // The class was read by `is_shell` this tick (one call, no allocation).
        let chromium_frame = self
            .class_buf
            .get(..self.class_len)
            .is_some_and(|c| class_is(c, CHROMIUM_FRAME_CLASS));

        Some(WindowInfo {
            hwnd: hwnd.0 as isize,
            pid,
            exe_name,
            exe_path,
            title: self.title(hwnd),
            chromium_frame,
            // SAFETY: plain FFI call; any HWND is accepted.
            monitor: unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) }.0 as isize,
            rect: window_rect(hwnd),
            description,
        })
    }

    fn is_shell(&mut self, hwnd: HWND) -> bool {
        // SAFETY: `class_buf` is a valid writable buffer; the slice length is
        // passed as its capacity.
        let n = unsafe { GetClassNameW(hwnd, &mut self.class_buf) };
        self.class_len = usize::try_from(n).unwrap_or(0);
        self.class_buf
            .get(..self.class_len)
            .is_some_and(is_shell_class)
    }

    fn title(&mut self, hwnd: HWND) -> String {
        // SAFETY: plain FFI call; any HWND is accepted.
        let len = unsafe { GetWindowTextLengthW(hwnd) };
        let want = usize::try_from(len).unwrap_or(0) + 1;
        if want > self.title_buf.len() {
            self.title_buf.resize(want, 0);
        }
        // SAFETY: `title_buf` is a valid writable buffer; the slice length is
        // passed as its capacity and the call writes at most that many units.
        let n = unsafe { GetWindowTextW(hwnd, &mut self.title_buf) };
        let n = usize::try_from(n).unwrap_or(0);
        self.title_buf
            .get(..n)
            .map(String::from_utf16_lossy)
            .unwrap_or_default()
    }
}

/// Owning pid of a window, or `None` if the window is gone.
pub(super) fn window_pid(hwnd: HWND) -> Option<u32> {
    let mut pid = 0u32;
    // SAFETY: `pid` is a valid out-pointer for the duration of the call.
    let thread = unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    (thread != 0 && pid != 0).then_some(pid)
}

/// Window bounds without the invisible resize border (DWM), falling back to
/// `GetWindowRect`.
/// The rect of the foreground window (physical px), for placing the overlay
/// on its monitor (SPEC §9.10). `None` for no window or a minimized one.
pub fn foreground_rect() -> Option<Rect> {
    // SAFETY: no arguments; returns a possibly-null HWND.
    let hwnd = unsafe { GetForegroundWindow() };
    // SAFETY: `IsIconic` accepts any HWND, including stale ones.
    if hwnd.is_invalid() || unsafe { IsIconic(hwnd) }.as_bool() {
        return None;
    }
    Some(window_rect(hwnd))
}

pub(super) fn window_rect(hwnd: HWND) -> Rect {
    let mut r = RECT::default();
    let size = u32::try_from(size_of::<RECT>()).unwrap_or(0);
    // SAFETY: `r` is a valid RECT and `size` is its exact size, as
    // DWMWA_EXTENDED_FRAME_BOUNDS requires.
    let dwm = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&raw mut r).cast::<c_void>(),
            size,
        )
    };
    if dwm.is_err() {
        r = RECT::default();
        // SAFETY: `r` is a valid out-pointer for the duration of the call.
        let _ = unsafe { GetWindowRect(hwnd, &mut r) };
    }
    Rect {
        left: r.left,
        top: r.top,
        right: r.right,
        bottom: r.bottom,
    }
}

struct ChildSearch {
    host_pid: u32,
    found: Option<u32>,
}

/// The pid of the UWP app hosted in an `ApplicationFrameHost` frame: the first
/// child window owned by a different process. `None` while the app is
/// suspended or still starting.
pub(super) fn hosted_child_pid(frame: HWND, host_pid: u32) -> Option<u32> {
    let mut search = ChildSearch {
        host_pid,
        found: None,
    };
    // SAFETY: the callback only dereferences `lparam` as the `ChildSearch`
    // borrowed here, which outlives the synchronous enumeration.
    unsafe {
        let _ = EnumChildWindows(
            Some(frame),
            Some(find_hosted_child),
            LPARAM((&raw mut search) as isize),
        );
    }
    search.found
}

unsafe extern "system" fn find_hosted_child(hwnd: HWND, lparam: LPARAM) -> BOOL {
    // SAFETY: `lparam` is the `&mut ChildSearch` passed by `hosted_child_pid`,
    // valid and exclusively ours for the duration of `EnumChildWindows`.
    let search = unsafe { &mut *(lparam.0 as *mut ChildSearch) };
    match window_pid(hwnd) {
        Some(pid) if pid != search.host_pid => {
            search.found = Some(pid);
            BOOL(0) // stop
        }
        _ => BOOL(1), // continue
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utf16(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    #[test]
    fn shell_classes_are_recognized_exactly() {
        for c in SHELL_CLASSES {
            assert!(is_shell_class(&utf16(c)), "{c}");
        }
        assert!(!is_shell_class(&utf16("Chrome_WidgetWin_1")));
        assert!(!is_shell_class(&utf16("Progman2")));
        assert!(!is_shell_class(&utf16("progman")));
        assert!(!is_shell_class(&[]));
    }

    /// Prints the current foreground window. Needs a desktop session:
    /// `cargo test -p tracker-win -- --ignored --nocapture foreground_smoke`
    #[test]
    #[ignore = "needs an interactive desktop"]
    fn foreground_smoke() {
        let mut src = ForegroundWindowSource::new();
        let w = src.sample();
        println!("{w:#?}");
        if let Some(w) = w {
            assert!(w.pid != 0);
            assert!(!w.exe_name.is_empty());
        }
    }
}
