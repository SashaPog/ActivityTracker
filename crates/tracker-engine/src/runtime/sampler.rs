//! The sampler: one heartbeat per tick.
//!
//! It ticks on a drift-corrected schedule: deadlines sit on a fixed grid
//! `origin + k · period` of the monotonic clock, so the time spent sampling
//! does not accumulate. Ticks missed while the process was not running
//! (sleep, a hung source) are skipped, not replayed.

use std::sync::Arc;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

use tracker_base::pause::PauseSwitch;

use super::{CollectorMsg, EventSink, HeartbeatSource};

/// Takes the samples, unless paused, and ends a pause that ran out.
pub(super) struct Sampler<S> {
    pub source: S,
    pub sink: EventSink,
    pub pause: Arc<PauseSwitch>,
}

impl<S: HeartbeatSource> Sampler<S> {
    /// One tick. False once the collector has exited.
    pub fn tick(&mut self) -> bool {
        let clock = self.sink.clock.as_ref();
        if self.pause.get().is_some() {
            // Paused: no samples at all (SPEC §6.6).
            if !self.pause.expire(clock.now_ms()) {
                return true;
            }
            tracing::info!("pause ran out");
            let msg = CollectorMsg::Resume {
                ts_ms: clock.now_ms(),
                mono_ms: clock.mono_ms(),
            };
            if self.sink.tx.send(msg).is_err() {
                return false;
            }
        }
        let hb = self.source.sample(clock.now_ms(), clock.mono_ms());
        self.sink.tx.send(CollectorMsg::Heartbeat(hb)).is_ok()
    }

    /// Ticks on the schedule's grid until `stop` is closed.
    pub fn run(mut self, period_ms: u64, stop: &mpsc::Receiver<()>) {
        let origin = self.sink.clock.mono_ms();
        while self.tick() {
            let now = self.sink.clock.mono_ms();
            let wait = next_deadline(origin, period_ms, now) - now;
            match stop.recv_timeout(Duration::from_millis(wait)) {
                Err(RecvTimeoutError::Timeout) => {}
                Ok(()) | Err(RecvTimeoutError::Disconnected) => return,
            }
        }
        tracing::warn!("collector gone; sampler exiting");
    }
}

/// The next tick deadline strictly after `now` on the grid
/// `origin + k · period` (`k ≥ 1`). Pure, for testing the schedule.
fn next_deadline(origin: u64, period: u64, now: u64) -> u64 {
    let period = period.max(1);
    let elapsed_ticks = now.saturating_sub(origin) / period;
    origin.saturating_add(elapsed_ticks.saturating_add(1).saturating_mul(period))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deadlines_stay_on_the_grid() {
        // Sampling took 30 ms: wait for the rest of the second, not a full one.
        assert_eq!(next_deadline(5_000, 1000, 5_030), 6_000);
        assert_eq!(next_deadline(5_000, 1000, 6_002), 7_000);
        // Exactly on a deadline: the next one.
        assert_eq!(next_deadline(5_000, 1000, 7_000), 8_000);
    }

    #[test]
    fn missed_ticks_are_skipped() {
        // Woke 3.5 periods late (sleep): next deadline is the next grid point.
        assert_eq!(next_deadline(0, 1000, 4_500), 5_000);
    }

    #[test]
    fn deadline_is_always_in_the_future() {
        for now in [0, 1, 999, 1000, 1001, 123_456_789] {
            assert!(next_deadline(0, 1000, now) > now);
        }
        assert_eq!(next_deadline(10, 0, 10), 11, "zero period is clamped");
        assert!(next_deadline(100, 1000, 50) > 50, "now before origin");
    }
}
