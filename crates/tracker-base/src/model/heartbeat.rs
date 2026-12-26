//! What the sources report: heartbeats and system events (SPEC §2).

use std::sync::Arc;

use super::PassiveReason;
use crate::modules::ModuleSet;

/// One heartbeat covers `[ts_ms, ts_ms + HEARTBEAT_MS)` (SPEC §3.1).
pub const HEARTBEAT_MS: i64 = 1000;

/// How recent synthetic input must be for an AFK crossing to be logged with
/// it (SPEC §2.2.1).
pub const SYNTHETIC_RECENT_MS: i64 = 60_000;

/// Screen rectangle in physical pixels.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// The focused top-level window, as seen by the sampler.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowInfo {
    pub hwnd: isize,
    pub pid: u32,
    /// Lowercase file name, e.g. `chrome.exe`.
    pub exe_name: String,
    pub exe_path: String,
    pub title: String,
    /// The window's class is a Chromium frame (`Chrome_WidgetWin_1`): a
    /// browser window, its popup or bubble. A browser's native dialogs
    /// (folder picker, Save as, print: `#32770`) are not, so they are never
    /// private time (task 4.9.1, SPEC §7.4).
    pub chromium_frame: bool,
    pub monitor: isize,
    pub rect: Rect,
    /// The exe's FileDescription, shown as the app's name; shared from the
    /// per-process cache.
    pub description: Option<Arc<str>>,
}

/// An audible process family (input to the background layers, SPEC §3.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioSource {
    /// Lowercase file name.
    pub exe_name: String,
    pub exe_path: String,
    pub description: Option<Arc<str>>,
    /// It is the family in front: its sound is the main layer's. Listed
    /// because another tab of a browser in front may be what plays.
    pub focused: bool,
    /// Its windows that can be seen (not minimized, not covered), the one in
    /// front included.
    pub windows: Vec<SideWindow>,
}

/// A visible top-level window of an [`AudioSource`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SideWindow {
    pub hwnd: isize,
    pub monitor: isize,
    /// Its size in px².
    pub area: i64,
    pub title: String,
}

/// One 1 Hz sample of everything the sources report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heartbeat {
    /// Wall clock, UTC epoch ms.
    pub ts_ms: i64,
    /// Monotonic ms, for gap detection.
    pub mono_ms: u64,
    /// `None`: no foreground window, the desktop, or a minimized window.
    pub window: Option<WindowInfo>,
    /// Wall-clock time of the last keyboard/mouse input.
    pub last_input_ms: i64,
    pub last_gamepad_ms: Option<i64>,
    /// Diagnostic only, never used for state: the latest synthetic
    /// keyboard/mouse input (SPEC §2.2.1).
    pub last_synthetic_ms: Option<i64>,
    /// What the sources saw, as bits: the focused family plays audible audio
    /// (SPEC §2.4), the window is fullscreen, an app records. A source whose
    /// module is off never sets its bit.
    pub signals: PassiveReason,
    /// The modules that were in effect when the sample was taken. It, not
    /// the state at the time the sample is processed, decides about the sample.
    pub modules: ModuleSet,
    /// Every audible family; shared, as it changes rarely.
    pub audible_others: Arc<[AudioSource]>,
}

impl Heartbeat {
    /// Latest input of any kind: `max(last_input_ms, last_gamepad_ms)` (SPEC §4.3).
    pub fn input_ms(&self) -> i64 {
        self.last_gamepad_ms
            .map_or(self.last_input_ms, |g| g.max(self.last_input_ms))
    }

    /// This heartbeat with synthetic input counted as keyboard or mouse
    /// input (the "trust synthetic input" setting).
    #[must_use]
    pub fn with_synthetic_as_input(&self) -> Self {
        let mut trusted = self.clone();
        let synthetic = self.last_synthetic_ms.unwrap_or(self.last_input_ms);
        trusted.last_input_ms = self.last_input_ms.max(synthetic);
        trusted
    }

    /// The age of the synthetic input if it is recent enough to mention when
    /// time turns AFK; `None` otherwise.
    pub fn recent_synthetic_age(&self) -> Option<i64> {
        let age = self.ts_ms.saturating_sub(self.last_synthetic_ms?);
        (0..=SYNTHETIC_RECENT_MS).contains(&age).then_some(age)
    }
}

/// A session or power change reported by the system-events thread.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SystemEventKind {
    /// The workstation was locked (`WTS_SESSION_LOCK`).
    Lock,
    /// `WTS_SESSION_UNLOCK`.
    Unlock,
    /// The machine is going to sleep (`PBT_APMSUSPEND`).
    Suspend,
    /// The machine woke up (`PBT_APMRESUMEAUTOMATIC` / `PBT_APMRESUMESUSPEND`).
    Resume,
    /// The session lost its console or remote connection (user switch, RDP).
    Disconnect,
    /// The session got a console or remote connection back.
    Connect,
    /// Log off or shut down is happening (`WM_ENDSESSION`). Final.
    EndSession,
}

/// A [`SystemEventKind`] stamped with the time it was received.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SystemEvent {
    /// Wall clock, UTC epoch ms.
    pub ts_ms: i64,
    /// Monotonic ms, on the same clock as [`Heartbeat::mono_ms`]: heartbeats
    /// sampled before the event are recognized by it.
    pub mono_ms: u64,
    pub kind: SystemEventKind,
}
