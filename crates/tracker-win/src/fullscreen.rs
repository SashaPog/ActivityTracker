//! Whether the focused window covers its whole monitor (SPEC §2.2).

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, HMONITOR, MONITORINFO};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_STYLE, GetWindowLongW, IsZoomed, WS_CAPTION, WS_THICKFRAME,
};

use tracker_base::model::{Rect, WindowInfo};

/// Allowed difference per edge, px.
const TOLERANCE_PX: i32 = 2;

/// Whether `window` and `monitor` have the same edges, ± [`TOLERANCE_PX`].
fn same_rect(window: Rect, monitor: Rect) -> bool {
    [
        (window.left, monitor.left),
        (window.top, monitor.top),
        (window.right, monitor.right),
        (window.bottom, monitor.bottom),
    ]
    .iter()
    .all(|(a, b)| a.abs_diff(*b) <= TOLERANCE_PX.unsigned_abs())
}

/// An ordinary maximized window: on a monitor without a taskbar it covers
/// everything too, but it is not fullscreen. Fullscreen windows drop the
/// caption and the sizing border.
const fn is_framed(style: u32) -> bool {
    style & WS_CAPTION.0 == WS_CAPTION.0 || style & WS_THICKFRAME.0 != 0
}

/// Whether the focused window is fullscreen. Shell windows never get here:
/// the window source reports them as no window.
pub fn is_fullscreen(w: &WindowInfo) -> bool {
    let Some(monitor) = monitor_rect(w.monitor) else {
        return false;
    };
    if !same_rect(w.rect, monitor) {
        return false;
    }
    let hwnd = HWND(w.hwnd as *mut _);
    // SAFETY: both calls accept any HWND, including a stale one.
    let (zoomed, style) = unsafe { (IsZoomed(hwnd).as_bool(), GetWindowLongW(hwnd, GWL_STYLE)) };
    // Style bits, not a number: the sign is reinterpreted.
    !(zoomed && is_framed(style as u32))
}

/// The full rect of a monitor; `None` if it is gone.
pub(super) fn monitor_rect(monitor: isize) -> Option<Rect> {
    let mut info = MONITORINFO {
        cbSize: u32::try_from(size_of::<MONITORINFO>()).ok()?,
        ..Default::default()
    };
    // SAFETY: `info` is a valid MONITORINFO with `cbSize` set; any HMONITOR
    // value is accepted (a stale one fails).
    let ok = unsafe { GetMonitorInfoW(HMONITOR(monitor as *mut _), &mut info) };
    let r = info.rcMonitor;
    ok.as_bool().then_some(Rect {
        left: r.left,
        top: r.top,
        right: r.right,
        bottom: r.bottom,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ForegroundWindowSource;
    use crate::audio::AudioSessions;
    use std::time::Duration;

    const fn rect(left: i32, top: i32, right: i32, bottom: i32) -> Rect {
        Rect {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn the_rect_may_differ_by_two_pixels() {
        let m = rect(-1920, 0, 0, 1080);
        assert!(same_rect(m, m));
        assert!(same_rect(rect(-1922, 2, -2, 1082), m));
        assert!(!same_rect(rect(-1923, 0, 0, 1080), m));
        assert!(!same_rect(rect(-1920, 0, 0, 1040), m), "taskbar visible");
        assert!(!same_rect(rect(0, 0, 1920, 1080), m), "another monitor");
    }

    #[test]
    fn only_windows_without_a_frame_count_when_maximized() {
        assert!(is_framed(WS_CAPTION.0));
        assert!(is_framed(WS_THICKFRAME.0));
        assert!(!is_framed(0));
    }

    /// Prints fullscreen and microphone use of what is in front, for 20 s:
    /// `cargo test -p tracker-win -- --ignored --nocapture signals_smoke`
    /// (switch to an F11 Chrome window, then to a voice recorder).
    #[test]
    #[ignore = "needs an interactive desktop"]
    fn signals_smoke() {
        let mut windows = ForegroundWindowSource::new();
        let mut audio = AudioSessions::new().expect("audio");
        for mono in (0..20_000).step_by(1000) {
            audio.update(
                mono,
                crate::audio::Listen {
                    sound: true,
                    mic: true,
                },
            );
            if let Some(w) = windows.sample() {
                println!(
                    "{}: fullscreen {}, audible {}, mic {}",
                    w.exe_name,
                    is_fullscreen(&w),
                    audio.is_audible(&w, mono),
                    audio.mic_active()
                );
            }
            std::thread::sleep(Duration::from_millis(1000));
        }
    }
}
