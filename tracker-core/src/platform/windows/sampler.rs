//! The Win32 [`HeartbeatSource`]: foreground window + keyboard/mouse idle.
//!
//! Gamepad, audio, fullscreen and mic arrive in phase 5; until then they
//! report "no signal".

use crate::model::Heartbeat;
use crate::runtime::HeartbeatSource;

use super::{ForegroundWindowSource, last_input_ms};

/// Samples the Win32 sources once per tick.
pub struct Win32HeartbeatSource {
    window: ForegroundWindowSource,
    /// Last good idle reading, reused if `GetLastInputInfo` fails.
    last_input_ms: Option<i64>,
}

impl Default for Win32HeartbeatSource {
    fn default() -> Self {
        Self::new()
    }
}

impl Win32HeartbeatSource {
    pub fn new() -> Self {
        Self {
            window: ForegroundWindowSource::new(),
            last_input_ms: None,
        }
    }
}

impl HeartbeatSource for Win32HeartbeatSource {
    fn sample(&mut self, ts_ms: i64, mono_ms: u64) -> Heartbeat {
        let last_input = match last_input_ms(ts_ms) {
            Ok(v) => {
                self.last_input_ms = Some(v);
                v
            }
            Err(e) => {
                tracing::debug!(error = %e, "idle source failed");
                // Unknown: keep the last reading; with none yet, assume input now.
                self.last_input_ms.unwrap_or(ts_ms)
            }
        };
        Heartbeat {
            ts_ms,
            mono_ms,
            window: self.window.sample(),
            last_input_ms: last_input,
            last_gamepad_ms: None,
            audio_focused: false,
            fullscreen: false,
            mic_active: false,
            audible_others: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Clock, SystemClock};

    #[test]
    fn sample_is_stamped_and_input_not_in_the_future() {
        let clock = SystemClock::new();
        let mut src = Win32HeartbeatSource::new();
        let now = clock.now_ms();
        let hb = src.sample(now, clock.mono_ms());
        assert_eq!(hb.ts_ms, now);
        assert!(hb.last_input_ms <= now);
    }
}
