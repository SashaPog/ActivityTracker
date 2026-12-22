//! What plays beside the window in front (SPEC §3.3): the audible apps and
//! their visible windows. Listing windows is not free, so it only happens
//! while something is audible, every [`REFRESH_MS`] and on a focus change.

use std::ffi::c_void;
use std::sync::Arc;

use tracker_base::model::{AudioSource, Rect, SideWindow, WindowInfo};
use tracker_signals::audio::{TopWindow, audible_sources};
use tracker_signals::cover::{clip, is_seen};
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromWindow};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GWL_EXSTYLE, GetClassNameW, GetWindowLongW, GetWindowTextW, IsIconic,
    IsWindowVisible, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT,
};
use windows::core::BOOL;

use super::audio::{AudioSessions, focused};
use super::fullscreen::monitor_rect;
use super::process::ProcessResolver;
use super::window::{UWP_HOST_EXE, hosted_child_pid, is_shell_class, window_pid, window_rect};

/// How long a listing is used.
const REFRESH_MS: u64 = 2000;

/// Longer titles are cut.
const TITLE_LEN: usize = 512;

/// Lists the audible apps. Use it on the sampler thread.
pub struct BackgroundSource {
    processes: ProcessResolver,
    current: Arc<[AudioSource]>,
    /// Pid in front when `current` was listed.
    front_pid: Option<u32>,
    next_ms: u64,
}

impl Default for BackgroundSource {
    fn default() -> Self {
        Self {
            processes: ProcessResolver::win32(),
            current: Arc::default(),
            front_pid: None,
            next_ms: 0,
        }
    }
}

impl BackgroundSource {
    /// The audible apps at `mono_ms`, after `audio` was updated for it.
    pub fn sample(
        &mut self,
        audio: &mut AudioSessions,
        front: Option<&WindowInfo>,
        mono_ms: u64,
    ) -> Arc<[AudioSource]> {
        if !audio.any_audible(mono_ms) {
            if !self.current.is_empty() {
                self.current = Arc::default();
            }
            self.next_ms = 0;
            return Arc::clone(&self.current);
        }
        let front_pid = front.map(|w| w.pid);
        if mono_ms >= self.next_ms || front_pid != self.front_pid {
            self.next_ms = mono_ms.saturating_add(REFRESH_MS);
            self.front_pid = front_pid;
            let sounds = audio.sounds(mono_ms);
            let windows = self.top_windows();
            let parents = audio.parents(mono_ms);
            let listed = audible_sources(&sounds, &windows, front.map(focused), parents);
            if *listed != *self.current {
                self.current = listed.into();
            }
        }
        Arc::clone(&self.current)
    }

    /// Every app window, topmost first (as Windows lists them): shown, not
    /// cloaked (another virtual desktop, a suspended app), no shell or tool
    /// window.
    fn top_windows(&mut self) -> Vec<TopWindow> {
        let mut handles: Vec<HWND> = Vec::new();
        // SAFETY: the callback only dereferences `lparam` as the `Vec`
        // borrowed here, which outlives the synchronous enumeration.
        let _ = unsafe { EnumWindows(Some(collect), LPARAM((&raw mut handles) as isize)) };
        let mut above: Vec<Rect> = Vec::new();
        handles
            .into_iter()
            .filter(|&h| is_app_window(h))
            .filter_map(|h| self.describe(h, &mut above))
            .collect()
    }

    /// `above`: the windows on top of this one, to which it is added.
    fn describe(&mut self, hwnd: HWND, above: &mut Vec<Rect>) -> Option<TopWindow> {
        // SAFETY: plain FFI call; any HWND is accepted.
        let minimized = unsafe { IsIconic(hwnd) }.as_bool();
        let mut side = None;
        if !minimized {
            // SAFETY: plain FFI call; any HWND is accepted.
            let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) }.0 as isize;
            let full = window_rect(hwnd);
            // A maximized window reaches a few pixels over its monitor.
            let r = monitor_rect(monitor).map_or(full, |m| clip(full, m));
            if is_seen(r, above) {
                side = Some(SideWindow {
                    hwnd: hwnd.0 as isize,
                    monitor,
                    area: i64::from(r.right - r.left) * i64::from(r.bottom - r.top),
                    title: title(hwnd),
                });
            }
            if is_opaque(hwnd) {
                above.push(full);
            }
        }
        let mut pid = window_pid(hwnd)?;
        let mut process = self.processes.get(pid)?.clone();
        if process.exe_name == UWP_HOST_EXE {
            pid = hosted_child_pid(hwnd, pid)?;
            process = self.processes.get(pid)?.clone();
        }
        Some(TopWindow {
            pid,
            exe_name: process.exe_name,
            exe_path: process.exe_path,
            description: process.description,
            side,
        })
    }
}

unsafe extern "system" fn collect(hwnd: HWND, lparam: LPARAM) -> BOOL {
    // SAFETY: `lparam` is the `&mut Vec` passed by `top_windows`, valid and
    // exclusively ours for the duration of `EnumWindows`.
    let handles = unsafe { &mut *(lparam.0 as *mut Vec<HWND>) };
    handles.push(hwnd);
    BOOL(1)
}

/// Whether the window hides what is under it. Layered ones (overlays that
/// span the screen) may be see-through.
fn is_opaque(hwnd: HWND) -> bool {
    // SAFETY: plain FFI call; any HWND is accepted.
    let ex_style = unsafe { GetWindowLongW(hwnd, GWL_EXSTYLE) };
    // Style bits, not a number: the sign is reinterpreted.
    ex_style as u32 & (WS_EX_LAYERED.0 | WS_EX_TRANSPARENT.0) == 0
}

fn is_app_window(hwnd: HWND) -> bool {
    // SAFETY: both calls accept any HWND, including a stale one.
    let (visible, ex_style) = unsafe {
        (
            IsWindowVisible(hwnd).as_bool(),
            GetWindowLongW(hwnd, GWL_EXSTYLE),
        )
    };
    // Style bits, not a number: the sign is reinterpreted.
    if !visible || ex_style as u32 & WS_EX_TOOLWINDOW.0 != 0 {
        return false;
    }
    let mut cloaked = 0u32;
    // SAFETY: `cloaked` is a valid u32 of the size passed, as DWMWA_CLOAKED
    // requires. On an error it stays 0: not cloaked.
    let _ = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            (&raw mut cloaked).cast::<c_void>(),
            size_of::<u32>() as u32,
        )
    };
    if cloaked != 0 {
        return false;
    }
    let mut class = [0u16; 64];
    // SAFETY: `class` is a valid writable buffer passed with its length.
    let n = unsafe { GetClassNameW(hwnd, &mut class) };
    let n = usize::try_from(n).unwrap_or(0);
    !class.get(..n).is_some_and(is_shell_class)
}

fn title(hwnd: HWND) -> String {
    let mut buf = [0u16; TITLE_LEN];
    // SAFETY: `buf` is a valid writable buffer passed with its length.
    let n = unsafe { GetWindowTextW(hwnd, &mut buf) };
    let n = usize::try_from(n).unwrap_or(0);
    buf.get(..n)
        .map(String::from_utf16_lossy)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ForegroundWindowSource;
    use std::time::{Duration, Instant};

    /// Prints the audible apps and the cost of a tick for 20 s:
    /// `cargo test -p tracker-win -- --ignored --nocapture background_smoke`
    #[test]
    #[ignore = "needs an interactive desktop"]
    fn background_smoke() {
        let mut windows = ForegroundWindowSource::new();
        let mut audio = AudioSessions::new().expect("audio");
        let mut background = BackgroundSource::default();
        for mono in (0..20_000).step_by(1000) {
            audio.update(
                mono,
                crate::audio::Listen {
                    sound: true,
                    mic: true,
                },
            );
            let front = windows.sample();
            let t = Instant::now();
            let sources = background.sample(&mut audio, front.as_ref(), mono);
            println!("tick {mono}: {:?}", t.elapsed());
            for s in sources.iter() {
                let places: Vec<(isize, i64)> =
                    s.windows.iter().map(|w| (w.monitor, w.area)).collect();
                println!("  {} front {} {places:?}", s.exe_name, s.focused);
            }
            std::thread::sleep(Duration::from_millis(1000));
        }
    }

    /// Prints the cost of one listing.
    #[test]
    fn listing_windows_works() {
        let mut source = BackgroundSource::default();
        source.top_windows();
        let t = Instant::now();
        // No assumption about what is open, only that it does not fail.
        for w in source.top_windows() {
            assert!(!w.exe_name.is_empty());
        }
        println!("listing windows: {:?}", t.elapsed());
    }
}
