//! Keyboard and mouse for the sampler: the last *physical* input from Raw
//! Input (SPEC §2.2.1), with `GetLastInputInfo` as the fallback and as a
//! diagnostic for synthetic input. While an elevated window is in front of a
//! non-elevated tracker, `GetLastInputInfo` is the source.

use std::sync::Arc;

use tracker_base::model::WindowInfo;
use tracker_signals::input::{
    IdleSource, IdleSourceSelector, PhysicalInput, SYNTHETIC_MAX_EXES, SYNTHETIC_PERIOD_MS,
    StableInputTime, SyntheticInputDetector, SyntheticStats,
};

use super::{current_process_elevated, last_input, raw_input};

/// How often the Raw Input registration is checked (SPEC §2.2.1).
const REGISTRATION_CHECK_MS: u64 = 10_000;

/// What the input says at one tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Input {
    pub last_input_ms: i64,
    /// The latest synthetic input (injected or unmatched), for the heartbeat.
    pub last_synthetic_ms: Option<i64>,
}

pub struct InputSource {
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
    last_synthetic_ms: Option<i64>,
    /// Monotonic time of the next registration check.
    next_check_mono: u64,
    /// The fallback warning was logged (once per fallback period).
    fallback_warned: bool,
}

impl InputSource {
    pub fn new(physical: Option<Arc<PhysicalInput>>) -> Self {
        Self {
            physical,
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

    /// The input at this tick. `elevated`: the window in front is.
    pub fn sample(
        &mut self,
        window: Option<&WindowInfo>,
        elevated: bool,
        ts_ms: i64,
        mono_ms: u64,
    ) -> Input {
        let os_ms = self.os_input_ms(ts_ms);
        if let Some(physical) = self.physical.clone() {
            let exe = window.map_or("<none>", |w| w.exe_name.as_str());
            self.sample_physical(&physical, (exe, elevated), os_ms, (ts_ms, mono_ms))
        } else {
            Input {
                last_input_ms: os_ms,
                last_synthetic_ms: self.last_synthetic_ms,
            }
        }
    }

    fn sample_physical(
        &mut self,
        physical: &PhysicalInput,
        (exe, elevated): (&str, bool),
        os_ms: i64,
        (ts_ms, mono_ms): (i64, u64),
    ) -> Input {
        self.check_registration(physical, mono_ms);
        let injected = physical.take_injected();
        if injected > 0 {
            self.last_synthetic_ms = Some(ts_ms);
        }
        self.log_source_change(exe, elevated);
        let (last_input_ms, unmatched) = self.judge(physical, os_ms, ts_ms);
        self.synthetic_stats.add(exe, injected, unmatched);
        self.log_synthetic_stats(mono_ms);
        Input {
            last_input_ms,
            last_synthetic_ms: self.last_synthetic_ms,
        }
    }

    /// The last input, and 1 if an input that Raw Input did not see was
    /// found (0 otherwise).
    fn judge(&mut self, physical: &PhysicalInput, os_ms: i64, ts_ms: i64) -> (i64, u32) {
        let Some(p) = physical.last_ms() else {
            return (os_ms, 0);
        };
        let last = self.idle_source.last_input_ms(p, os_ms);
        // Always judged, so input seen while elevated is not flagged later;
        // but not counted then: Raw Input may miss it all.
        let flagged = self.synthetic.check(ts_ms, os_ms, Some(p));
        if !(flagged && self.idle_source.current() == IdleSource::RawInput) {
            return (last, 0);
        }
        let latest = self.last_synthetic_ms.map_or(os_ms, |l| l.max(os_ms));
        self.last_synthetic_ms = Some(latest);
        (last, 1)
    }

    fn log_source_change(&mut self, exe: &str, foreground_elevated: bool) {
        match self.idle_source.update(foreground_elevated) {
            Some(IdleSource::ElevatedForeground) => {
                tracing::info!(exe = %exe, "elevated foreground: using GetLastInputInfo");
            }
            Some(IdleSource::RawInput) => {
                tracing::info!(exe = %exe, "elevated foreground left: using raw input");
            }
            None => {}
        }
    }

    fn log_synthetic_stats(&mut self, mono_ms: u64) {
        let Some(rows) = self.synthetic_stats.take_due(mono_ms) else {
            return;
        };
        for row in rows {
            tracing::info!(
                exe = %row.exe,
                injected = row.injected,
                unmatched = row.unmatched,
                "synthetic input in the last minute"
            );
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
