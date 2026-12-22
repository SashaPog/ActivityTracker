//! The Win32 [`HeartbeatSource`]: foreground window, input (keyboard, mouse,
//! gamepad) and the passive signals (audio, fullscreen, microphone). The
//! modules in effect, read at each tick, say which sources are asked at all.

use std::sync::Arc;

use tracker_base::model::Heartbeat;
use tracker_base::modules::ModuleSwitch;
use tracker_base::source::HeartbeatSource;
use tracker_signals::input::PhysicalInput;

use super::ForegroundWindowSource;
use super::input_source::InputSource;
use super::passive::PassiveSources;

/// Samples the Win32 sources once per tick.
pub struct Win32HeartbeatSource {
    modules: Arc<ModuleSwitch>,
    window: ForegroundWindowSource,
    input: InputSource,
    passive: PassiveSources,
}

impl Default for Win32HeartbeatSource {
    fn default() -> Self {
        Self::new()
    }
}

impl Win32HeartbeatSource {
    /// Without Raw Input: idle comes from `GetLastInputInfo` alone. All
    /// modules are on.
    pub fn new() -> Self {
        Self {
            modules: Arc::default(),
            window: ForegroundWindowSource::new(),
            input: InputSource::new(None),
            passive: PassiveSources::default(),
        }
    }

    /// Idle comes from the physical input the Raw Input window records.
    pub fn with_physical_input(physical: Arc<PhysicalInput>) -> Self {
        Self {
            input: InputSource::new(Some(physical)),
            ..Self::new()
        }
    }

    /// The modules in effect, which the host changes while this runs.
    #[must_use]
    pub fn with_modules(self, modules: Arc<ModuleSwitch>) -> Self {
        Self { modules, ..self }
    }
}

impl HeartbeatSource for Win32HeartbeatSource {
    fn sample(&mut self, ts_ms: i64, mono_ms: u64) -> Heartbeat {
        // Read once: this set decides about the whole sample.
        let modules = self.modules.get();
        let window = self.window.sample();
        let elevated = self.window.foreground_elevated();
        let input = self.input.sample(window.as_ref(), elevated, ts_ms, mono_ms);
        let seen = self
            .passive
            .sample(modules, window.as_ref(), ts_ms, mono_ms);
        Heartbeat {
            ts_ms,
            mono_ms,
            window,
            last_input_ms: input.last_input_ms,
            last_gamepad_ms: seen.last_gamepad_ms,
            last_synthetic_ms: input.last_synthetic_ms,
            signals: seen.signals,
            modules,
            audible_others: seen.audible_others,
        }
    }
}

#[cfg(test)]
mod tests {
    use tracker_base::model::{Clock, PassiveReason, SystemClock};
    use tracker_base::modules::ModuleSet;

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

    #[test]
    fn the_sample_carries_the_modules_it_was_taken_with() {
        let modules = Arc::new(ModuleSwitch::new(ModuleSet::EMPTY));
        let mut src = Win32HeartbeatSource::new().with_modules(Arc::clone(&modules));
        let hb = src.sample(1_000, 1_000);
        assert_eq!(hb.modules, ModuleSet::EMPTY);
        assert_eq!(hb.signals, PassiveReason::NONE);
        modules.set(ModuleSet::all());
        assert_eq!(src.sample(2_000, 2_000).modules, ModuleSet::all());
    }
}
