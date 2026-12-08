//! Physical keyboard/mouse input (SPEC §2.2.1): the parts that need no OS.
//!
//! The Raw Input window (`platform::windows::events`) stores the time of the
//! last input that came from a physical device in a [`PhysicalInput`]; the
//! sampler reads it. `GetLastInputInfo` also counts synthetic input, so it is
//! only a fallback and a diagnostic: [`StableInputTime`] removes its per-tick
//! jitter and [`SyntheticInputDetector`] spots input that Windows saw but no
//! device produced.

use std::sync::atomic::{AtomicBool, AtomicI64, AtomicIsize, Ordering};

/// No physical input recorded yet.
const NONE: i64 = i64::MIN;

/// The last physical input, shared by the Raw Input window (writer) and the
/// sampler (reader).
///
/// The time is stored, not maxed: after a backward clock change the next
/// input must be able to move it back, or idle time would read negative
/// until the clock caught up.
#[derive(Debug)]
pub struct PhysicalInput {
    last_ms: AtomicI64,
    /// Raw Input is registered to [`Self::target`] and feeding `last_ms`.
    live: AtomicBool,
    /// The window the devices are registered to, as an integer handle.
    target: AtomicIsize,
}

impl Default for PhysicalInput {
    fn default() -> Self {
        Self::new()
    }
}

impl PhysicalInput {
    pub const fn new() -> Self {
        Self {
            last_ms: AtomicI64::new(NONE),
            live: AtomicBool::new(false),
            target: AtomicIsize::new(0),
        }
    }

    /// Physical input at wall-clock `ms` (UTC epoch).
    pub fn record(&self, ms: i64) {
        self.last_ms.store(ms, Ordering::Relaxed);
    }

    /// Registration succeeded for the window `target`.
    pub fn set_live(&self, target: isize) {
        self.target.store(target, Ordering::Relaxed);
        self.live.store(true, Ordering::Release);
    }

    /// Registration was lost (or never happened): readers fall back.
    pub fn set_lost(&self) {
        self.live.store(false, Ordering::Release);
    }

    pub fn is_live(&self) -> bool {
        self.live.load(Ordering::Acquire)
    }

    /// The window the devices should be registered to; 0 if none.
    pub fn target(&self) -> isize {
        self.target.load(Ordering::Relaxed)
    }

    /// The last recorded physical input, live or not; `None` if nothing was
    /// recorded yet.
    pub fn last_ms_raw(&self) -> Option<i64> {
        let v = self.last_ms.load(Ordering::Relaxed);
        (v != NONE).then_some(v)
    }

    /// The last physical input, or `None` while Raw Input is not live or
    /// nothing was recorded yet.
    pub fn last_ms(&self) -> Option<i64> {
        if !self.is_live() {
            return None;
        }
        let v = self.last_ms.load(Ordering::Relaxed);
        (v != NONE).then_some(v)
    }
}

/// Keeps the wall time of a `GetLastInputInfo` reading stable.
///
/// The wall time is rebuilt every tick as `now - (tick64 - dwTime)` from two
/// clocks of different resolution, so the same input reads a few ms
/// differently each time. While `dwTime` is unchanged, the first wall time
/// computed for it is reused.
#[derive(Debug, Default, Clone)]
pub struct StableInputTime {
    last: Option<(u32, i64)>,
}

impl StableInputTime {
    pub const fn new() -> Self {
        Self { last: None }
    }

    /// `computed_ms` is this tick's wall time for the input tick `dw_time`.
    pub fn wall_ms(&mut self, dw_time: u32, computed_ms: i64) -> i64 {
        match self.last {
            Some((dw, wall)) if dw == dw_time => wall,
            _ => {
                self.last = Some((dw_time, computed_ms));
                computed_ms
            }
        }
    }
}

/// How long after an OS-reported input the physical input is compared with
/// it, so the Raw Input window has handled the same event first.
pub const SYNTHETIC_SETTLE_MS: i64 = 1_000;

/// How much older than the OS-reported input the last physical input may be
/// and still count as the same input (clock resolution, message latency).
pub const SYNTHETIC_SLACK_MS: i64 = 1_000;

/// Detects input that `GetLastInputInfo` reports but no physical device
/// produced. Each distinct OS input time is judged once, after
/// [`SYNTHETIC_SETTLE_MS`].
#[derive(Debug, Default, Clone)]
pub struct SyntheticInputDetector {
    /// The OS input time being judged, and whether it was judged.
    seen: Option<(i64, bool)>,
}

impl SyntheticInputDetector {
    pub const fn new() -> Self {
        Self { seen: None }
    }

    /// True once per OS input time that turned out synthetic.
    ///
    /// `os_ms`: the stable `GetLastInputInfo` wall time; `physical_ms`: the
    /// last physical input (`None`: none yet). The first OS time seen is
    /// taken as already judged: it may predate the Raw Input registration.
    pub fn check(&mut self, now_ms: i64, os_ms: i64, physical_ms: Option<i64>) -> bool {
        match self.seen {
            None => {
                self.seen = Some((os_ms, true));
                return false;
            }
            Some((seen, _)) if seen != os_ms => self.seen = Some((os_ms, false)),
            Some(_) => {}
        }
        let Some((_, judged)) = self.seen.as_mut() else {
            return false;
        };
        if *judged || now_ms.saturating_sub(os_ms) < SYNTHETIC_SETTLE_MS {
            return false;
        }
        *judged = true;
        physical_ms.is_none_or(|p| p < os_ms.saturating_sub(SYNTHETIC_SLACK_MS))
    }
}

/// Limits how often something is logged per key (an exe name).
#[derive(Debug, Clone)]
pub struct LogLimiter {
    interval_ms: u64,
    capacity: usize,
    last: Vec<(String, u64)>,
}

impl LogLimiter {
    /// At most once per `interval_ms` per key; remembers `capacity` keys,
    /// forgetting the least recently logged one.
    pub fn new(interval_ms: u64, capacity: usize) -> Self {
        Self {
            interval_ms,
            capacity: capacity.max(1),
            last: Vec::new(),
        }
    }

    /// True if `key` may be logged at monotonic `mono_ms`; records it.
    pub fn allow(&mut self, key: &str, mono_ms: u64) -> bool {
        if let Some(entry) = self.last.iter_mut().find(|(k, _)| k == key) {
            if mono_ms.saturating_sub(entry.1) < self.interval_ms {
                return false;
            }
            entry.1 = mono_ms;
            return true;
        }
        if self.last.len() >= self.capacity
            && let Some(oldest) = self
                .last
                .iter()
                .enumerate()
                .min_by_key(|(_, (_, t))| *t)
                .map(|(i, _)| i)
        {
            self.last.swap_remove(oldest);
        }
        self.last.push((key.to_owned(), mono_ms));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn physical_input_is_none_until_live_and_recorded() {
        let p = PhysicalInput::new();
        assert_eq!(p.last_ms(), None);
        p.record(5_000);
        assert_eq!(p.last_ms(), None, "not live yet");
        p.set_live(42);
        assert_eq!((p.last_ms(), p.target()), (Some(5_000), 42));
        p.set_lost();
        assert_eq!(p.last_ms(), None);
    }

    #[test]
    fn physical_input_can_move_back_after_a_clock_change() {
        let p = PhysicalInput::new();
        p.set_live(1);
        p.record(10_000);
        p.record(4_000);
        assert_eq!(p.last_ms(), Some(4_000));
    }

    #[test]
    fn stable_time_reuses_the_first_wall_time_per_tick_value() {
        let mut s = StableInputTime::new();
        assert_eq!(s.wall_ms(100, 1_000_015), 1_000_015);
        assert_eq!(s.wall_ms(100, 1_000_000), 1_000_015, "jitter ignored");
        assert_eq!(s.wall_ms(100, 1_000_016), 1_000_015);
        assert_eq!(s.wall_ms(900, 1_000_801), 1_000_801, "new input");
        assert_eq!(s.wall_ms(900, 1_000_786), 1_000_801);
    }

    #[test]
    fn detector_ignores_the_first_reading() {
        let mut d = SyntheticInputDetector::new();
        assert!(!d.check(100_000, 10_000, None));
        assert!(!d.check(200_000, 10_000, None));
    }

    #[test]
    fn detector_flags_os_input_without_physical_input_once() {
        let mut d = SyntheticInputDetector::new();
        d.check(0, 0, Some(0));
        // Injected input at 50 s; the last physical input is at 0.
        assert!(!d.check(50_500, 50_000, Some(0)), "not settled yet");
        assert!(d.check(51_000, 50_000, Some(0)));
        assert!(!d.check(52_000, 50_000, Some(0)), "judged once");
        assert!(d.check(101_000, 100_000, Some(0)), "the next injection");
    }

    #[test]
    fn detector_accepts_physical_input_within_the_slack() {
        let mut d = SyntheticInputDetector::new();
        d.check(0, 0, Some(0));
        assert!(!d.check(51_000, 50_000, Some(50_000)));
        assert!(!d.check(62_000, 61_000, Some(60_000)), "exactly the slack");
        assert!(!d.check(72_000, 70_000, Some(70_200)), "physical newer");
    }

    #[test]
    fn detector_flags_when_there_was_never_physical_input() {
        let mut d = SyntheticInputDetector::new();
        d.check(0, 0, None);
        assert!(d.check(51_000, 50_000, None));
    }

    #[test]
    fn detector_accepts_continuous_typing() {
        let mut d = SyntheticInputDetector::new();
        d.check(0, 0, Some(0));
        // Real typing: the OS time moves every tick, physical keeps up.
        for t in (1..10).map(|s| s * 1_000) {
            assert!(!d.check(t + 1_000, t, Some(t - 3)));
        }
    }

    #[test]
    fn limiter_allows_once_per_interval_per_key() {
        let mut l = LogLimiter::new(1_000, 8);
        assert!(l.allow("a.exe", 0));
        assert!(!l.allow("a.exe", 999));
        assert!(l.allow("b.exe", 999));
        assert!(l.allow("a.exe", 1_000));
    }

    #[test]
    fn limiter_forgets_the_oldest_key_when_full() {
        let mut l = LogLimiter::new(1_000, 2);
        assert!(l.allow("a.exe", 0));
        assert!(l.allow("b.exe", 10));
        assert!(l.allow("c.exe", 20)); // evicts a.exe
        assert!(l.allow("a.exe", 30), "a.exe was forgotten");
        assert!(!l.allow("c.exe", 40));
    }
}
