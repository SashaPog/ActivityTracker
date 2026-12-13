//! The Win32 [`HeartbeatSource`]: foreground window, input (keyboard, mouse,
//! gamepad) and the passive signals (audio, fullscreen, microphone).
//!
//! Keyboard/mouse input is the last *physical* input from Raw Input
//! (SPEC §2.2.1), with `GetLastInputInfo` as the fallback and as a
//! diagnostic for synthetic input. While an elevated window is in front of a
//! non-elevated tracker, `GetLastInputInfo` is the source.

use std::sync::Arc;

use tracker_base::model::Heartbeat;
use tracker_base::source::HeartbeatSource;

use super::audio::AudioSource;
use super::background::BackgroundSource;
use super::fullscreen::is_fullscreen;
use super::gamepad::XInput;
use super::raw_input;
use super::{ForegroundWindowSource, current_process_elevated, last_input};
use crate::platform::gamepad::Gamepads;
use crate::platform::input::{
    IdleSource, IdleSourceSelector, PhysicalInput, SYNTHETIC_MAX_EXES, SYNTHETIC_PERIOD_MS,
    StableInputTime, SyntheticInputDetector, SyntheticStats,
};

/// How often the Raw Input registration is checked (SPEC §2.2.1).
const REGISTRATION_CHECK_MS: u64 = 10_000;

/// Samples the Win32 sources once per tick.
pub struct Win32HeartbeatSource {
    window: ForegroundWindowSource,
    audio: AudioSource,
    background: BackgroundSource,
    gamepads: Gamepads,
    /// Shared with the Raw Input window; `None`: `GetLastInputInfo` only.
    physical: Option<Arc<PhysicalInput>>,
    /// `GetLastInputInfo` with its per-tick jitter removed.
    os_input: StableInputTime,
    /// Last good `GetLastInputInfo` reading, reused if the call fails.
    last_os_ms: Option<i64>,
    synthetic: SyntheticInputDetector,
    /// Per-minute sums of synthetic input, per foreground exe.
    synthetic_stats: SyntheticStats,
    /// Raw Input, or `GetLastInputInfo` while an elevated window is in front.
    idle_source: IdleSourceSelector,
    /// The latest synthetic input (injected or unmatched), for the heartbeat.
    last_synthetic_ms: Option<i64>,
    /// Monotonic time of the next registration check.
    next_check_mono: u64,
    /// The fallback warning was logged (once per fallback period).
    fallback_warned: bool,
}

impl Default for Win32HeartbeatSource {
    fn default() -> Self {
        Self::new()
    }
}

impl Win32HeartbeatSource {
    /// Without Raw Input: idle comes from `GetLastInputInfo` alone.
    pub fn new() -> Self {
        Self {
            window: ForegroundWindowSource::new(),
            audio: AudioSource::default(),
            background: BackgroundSource::default(),
            gamepads: Gamepads::default(),
            physical: None,
            os_input: StableInputTime::new(),
            last_os_ms: None,
            synthetic: SyntheticInputDetector::new(),
            synthetic_stats: SyntheticStats::new(SYNTHETIC_PERIOD_MS, SYNTHETIC_MAX_EXES),
            idle_source: IdleSourceSelector::new(current_process_elevated()),
            last_synthetic_ms: None,
            next_check_mono: REGISTRATION_CHECK_MS,
            fallback_warned: false,
        }
    }

    /// Idle comes from the physical input the Raw Input window records.
    pub fn with_physical_input(physical: Arc<PhysicalInput>) -> Self {
        Self {
            physical: Some(physical),
            ..Self::new()
        }
    }

    /// The `GetLastInputInfo` wall time, stable while there is no new input.
    fn os_input_ms(&mut self, ts_ms: i64) -> i64 {
        match last_input(ts_ms) {
            Ok(r) => {
                let v = self.os_input.wall_ms(r.dw_time, r.wall_ms);
                self.last_os_ms = Some(v);
                v
            }
            Err(e) => {
                tracing::debug!(error = %e, "idle source failed");
                // Unknown: keep the last reading; with none yet, assume input now.
                self.last_os_ms.unwrap_or(ts_ms)
            }
        }
    }

    /// Every [`REGISTRATION_CHECK_MS`]: if our Raw Input registration was
    /// replaced, fall back and ask the window to register again; warn once
    /// while Raw Input is not live.
    fn check_registration(&mut self, physical: &PhysicalInput, mono_ms: u64) {
        if mono_ms < self.next_check_mono {
            return;
        }
        self.next_check_mono = mono_ms.saturating_add(REGISTRATION_CHECK_MS);
        let target = physical.target();
        if target != 0 && !raw_input::is_registered_to(target) {
            if physical.is_live() {
                physical.set_lost();
                tracing::warn!("raw input registration was replaced; registering again");
            }
            raw_input::request_reregister(target);
        }
        if physical.is_live() {
            self.fallback_warned = false;
        } else if !self.fallback_warned {
            self.fallback_warned = true;
            tracing::warn!("raw input not live; idle falls back to GetLastInputInfo");
        }
    }
}

impl HeartbeatSource for Win32HeartbeatSource {
    fn sample(&mut self, ts_ms: i64, mono_ms: u64) -> Heartbeat {
        let os_ms = self.os_input_ms(ts_ms);
        let window = self.window.sample();
        let mut last_input = os_ms;
        if let Some(physical) = self.physical.clone() {
            self.check_registration(&physical, mono_ms);
            let injected = physical.take_injected();
            if injected > 0 {
                self.last_synthetic_ms = Some(ts_ms);
            }
            let exe = window.as_ref().map_or("<none>", |w| w.exe_name.as_str());
            match self.idle_source.update(self.window.foreground_elevated()) {
                Some(IdleSource::ElevatedForeground) => {
                    tracing::info!(exe = %exe, "elevated foreground: using GetLastInputInfo");
                }
                Some(IdleSource::RawInput) => {
                    tracing::info!(exe = %exe, "elevated foreground left: using raw input");
                }
                None => {}
            }
            let mut unmatched = 0;
            if let Some(p) = physical.last_ms() {
                last_input = self.idle_source.last_input_ms(p, os_ms);
                // Always judged, so input seen while elevated is not flagged
                // later; but not counted then: Raw Input may miss it all.
                let flagged = self.synthetic.check(ts_ms, os_ms, Some(p));
                if flagged && self.idle_source.current() == IdleSource::RawInput {
                    unmatched = 1;
                    self.last_synthetic_ms =
                        Some(self.last_synthetic_ms.map_or(os_ms, |l| l.max(os_ms)));
                }
            }
            self.synthetic_stats.add(exe, injected, unmatched);
            if let Some(rows) = self.synthetic_stats.take_due(mono_ms) {
                for row in rows {
                    tracing::info!(
                        exe = %row.exe,
                        injected = row.injected,
                        unmatched = row.unmatched,
                        "synthetic input in the last minute"
                    );
                }
            }
        }
        let mut audio_focused = false;
        let mut mic_active = false;
        let mut audible_others = Arc::default();
        if let Some(audio) = self.audio.update(mono_ms) {
            audio_focused = window
                .as_ref()
                .is_some_and(|w| audio.is_audible(w, mono_ms));
            mic_active = audio.mic_active();
            audible_others = self.background.sample(audio, window.as_ref(), mono_ms);
        }
        let fullscreen = window.as_ref().is_some_and(is_fullscreen);
        Heartbeat {
            ts_ms,
            mono_ms,
            window,
            last_input_ms: last_input,
            last_gamepad_ms: self.gamepads.poll(&mut XInput, ts_ms, mono_ms),
            last_synthetic_ms: self.last_synthetic_ms,
            audio_focused,
            fullscreen,
            mic_active,
            audible_others,
        }
    }
}

#[cfg(test)]
mod tests {
    use tracker_base::model::{Clock, SystemClock};

    use super::*;

    #[test]
    fn sample_is_stamped_and_input_not_in_the_future() {
        let clock = SystemClock::new();
        let mut src = Win32HeartbeatSource::new();
        let now = clock.now_ms();
        let hb = src.sample(now, clock.mono_ms());
        assert_eq!(hb.ts_ms, now);
        assert!(hb.last_input_ms <= now);
    }

    #[test]
    fn physical_input_is_used_when_live() {
        let clock = SystemClock::new();
        let physical = Arc::new(PhysicalInput::new());
        let mut src = Win32HeartbeatSource::with_physical_input(Arc::clone(&physical));
        let now = clock.now_ms();
        // Not live yet: GetLastInputInfo.
        assert!(src.sample(now, 0).last_input_ms <= now);
        // Live, with an old physical input: that one, not Windows' value.
        physical.record(now - 600_000);
        physical.set_live(0); // target 0: no registration check
        assert_eq!(src.sample(now, 1_000).last_input_ms, now - 600_000);
    }
}
