//! Physical keyboard/mouse input (SPEC §2.2.1): the parts that need no OS.
//!
//! The Raw Input window (`platform::windows::events`) stores the time of the
//! last input that came from a physical device in a [`PhysicalInput`]; the
//! sampler reads it. `GetLastInputInfo` also counts synthetic input, so it is
//! only a fallback and a diagnostic: [`StableInputTime`] removes its per-tick
//! jitter and [`SyntheticInputDetector`] spots input that Windows saw but no
//! device produced. [`SyntheticStats`] sums the diagnostics per minute.

use std::sync::atomic::{AtomicBool, AtomicI64, AtomicIsize, AtomicU32, Ordering};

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
    /// Raw Input events without a device since the sampler last took them.
    injected: AtomicU32,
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
            injected: AtomicU32::new(0),
        }
    }

    /// A Raw Input event without a device (synthetic input).
    pub fn record_injected(&self) {
        // Taken (reset) every tick: it cannot get near wrapping.
        self.injected.fetch_add(1, Ordering::Relaxed);
    }

    /// Synthetic Raw Input events since the last call; resets the count.
    pub fn take_injected(&self) -> u32 {
        self.injected.swap(0, Ordering::Relaxed)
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

/// How long [`SyntheticStats`] sums before reporting.
pub const SYNTHETIC_PERIOD_MS: u64 = 60_000;
/// Exes reported per period; the rest are summed as [`OTHER_EXE`].
pub const SYNTHETIC_MAX_EXES: usize = 32;
/// The row that collects exes beyond [`SYNTHETIC_MAX_EXES`].
pub const OTHER_EXE: &str = "<other>";

/// Synthetic input in one period for one foreground exe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntheticCount {
    pub exe: String,
    /// Raw Input events without a device.
    pub injected: u32,
    /// `GetLastInputInfo` input with no matching physical Raw Input.
    pub unmatched: u32,
}

/// Sums synthetic input per foreground exe and hands the sums out once per
/// period. Allocates only when there is synthetic input.
#[derive(Debug, Clone)]
pub struct SyntheticStats {
    period_ms: u64,
    max_exes: usize,
    start_mono: Option<u64>,
    rows: Vec<SyntheticCount>,
}

impl SyntheticStats {
    pub fn new(period_ms: u64, max_exes: usize) -> Self {
        Self {
            period_ms: period_ms.max(1),
            max_exes: max_exes.max(1),
            start_mono: None,
            rows: Vec::new(),
        }
    }

    /// Adds counts for the foreground `exe`; zero counts are ignored.
    pub fn add(&mut self, exe: &str, injected: u32, unmatched: u32) {
        if injected == 0 && unmatched == 0 {
            return;
        }
        let key = if self.rows.iter().any(|r| r.exe == exe) || self.rows.len() < self.max_exes {
            exe
        } else {
            OTHER_EXE
        };
        if let Some(row) = self.rows.iter_mut().find(|r| r.exe == key) {
            row.injected = row.injected.saturating_add(injected);
            row.unmatched = row.unmatched.saturating_add(unmatched);
        } else {
            self.rows.push(SyntheticCount {
                exe: key.to_owned(),
                injected,
                unmatched,
            });
        }
    }

    /// At the end of each period: the period's rows (empty if there was no
    /// synthetic input), and a new period starts. `None` mid-period. The
    /// first call starts the first period.
    pub fn take_due(&mut self, mono_ms: u64) -> Option<Vec<SyntheticCount>> {
        let start = *self.start_mono.get_or_insert(mono_ms);
        if mono_ms.saturating_sub(start) < self.period_ms {
            return None;
        }
        self.start_mono = Some(mono_ms);
        Some(std::mem::take(&mut self.rows))
    }
}

/// Where the sampler takes keyboard/mouse input from while Raw Input is live.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdleSource {
    /// Physical input from Raw Input (the normal case).
    RawInput,
    /// `GetLastInputInfo`: an elevated window is in front of a non-elevated
    /// tracker, and Raw Input may not deliver its input (SPEC §2.2.1).
    ElevatedForeground,
}

/// Picks the [`IdleSource`] each tick from the foreground process's
/// elevation. Only a non-elevated tracker switches: an elevated one runs at
/// the same level as any elevated window, so Raw Input reaches it.
#[derive(Debug, Clone)]
pub struct IdleSourceSelector {
    self_elevated: bool,
    current: IdleSource,
}

impl IdleSourceSelector {
    pub const fn new(self_elevated: bool) -> Self {
        Self {
            self_elevated,
            current: IdleSource::RawInput,
        }
    }

    pub const fn current(&self) -> IdleSource {
        self.current
    }

    /// Updates the source for this tick. Returns the new source when it
    /// changed (to log once per switch), `None` otherwise.
    pub fn update(&mut self, foreground_elevated: bool) -> Option<IdleSource> {
        let next = if foreground_elevated && !self.self_elevated {
            IdleSource::ElevatedForeground
        } else {
            IdleSource::RawInput
        };
        (next != self.current).then(|| {
            self.current = next;
            next
        })
    }

    /// The last keyboard/mouse input for this tick: `physical_ms` under
    /// [`IdleSource::RawInput`], else the `GetLastInputInfo` time `os_ms`.
    pub const fn last_input_ms(&self, physical_ms: i64, os_ms: i64) -> i64 {
        match self.current {
            IdleSource::RawInput => physical_ms,
            IdleSource::ElevatedForeground => os_ms,
        }
    }
}

/// How recent synthetic input must be for an AFK crossing to be logged with
/// it (SPEC §2.2.1).
pub const SYNTHETIC_RECENT_MS: i64 = 60_000;

/// The age of the synthetic input at `now_ms` if it is recent enough to
/// mention when time turns AFK; `None` otherwise.
pub fn recent_synthetic_age(now_ms: i64, last_synthetic_ms: Option<i64>) -> Option<i64> {
    let age = now_ms.saturating_sub(last_synthetic_ms?);
    (0..=SYNTHETIC_RECENT_MS).contains(&age).then_some(age)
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
    fn injected_count_is_taken_and_reset() {
        let p = PhysicalInput::new();
        p.record_injected();
        p.record_injected();
        assert_eq!(p.take_injected(), 2);
        assert_eq!(p.take_injected(), 0);
    }

    fn count(exe: &str, injected: u32, unmatched: u32) -> SyntheticCount {
        SyntheticCount {
            exe: exe.into(),
            injected,
            unmatched,
        }
    }

    #[test]
    fn stats_sum_per_exe_and_report_once_per_period() {
        let mut s = SyntheticStats::new(60_000, 8);
        assert_eq!(s.take_due(0), None, "first call starts the period");
        s.add("aion2.exe", 1, 1);
        s.add("code.exe", 0, 0); // ignored
        s.add("aion2.exe", 1, 0);
        s.add("rustrover64.exe", 0, 1);
        assert_eq!(s.take_due(59_999), None);
        assert_eq!(
            s.take_due(60_000),
            Some(vec![
                count("aion2.exe", 2, 1),
                count("rustrover64.exe", 0, 1)
            ])
        );
        assert_eq!(s.take_due(90_000), None, "new period started at 60 s");
        assert_eq!(s.take_due(120_000), Some(vec![]), "quiet period");
    }

    #[test]
    fn stats_sum_extra_exes_as_other() {
        let mut s = SyntheticStats::new(1_000, 2);
        s.take_due(0);
        s.add("a.exe", 1, 0);
        s.add("b.exe", 1, 0);
        s.add("c.exe", 0, 2);
        s.add("d.exe", 1, 0);
        s.add("a.exe", 1, 0); // known exe still counted under its name
        assert_eq!(
            s.take_due(1_000),
            Some(vec![
                count("a.exe", 2, 0),
                count("b.exe", 1, 0),
                count(OTHER_EXE, 1, 2),
            ])
        );
    }

    #[test]
    fn elevated_foreground_falls_back_to_get_last_input_info() {
        let mut s = IdleSourceSelector::new(false);
        assert_eq!(s.update(false), None, "starts on Raw Input");
        assert_eq!(s.last_input_ms(1_000, 5_000), 1_000);
        assert_eq!(s.update(true), Some(IdleSource::ElevatedForeground));
        assert_eq!(s.last_input_ms(1_000, 5_000), 5_000);
    }

    #[test]
    fn raw_input_returns_after_the_elevated_window_loses_focus() {
        let mut s = IdleSourceSelector::new(false);
        s.update(true);
        assert_eq!(s.update(false), Some(IdleSource::RawInput));
        assert_eq!(s.current(), IdleSource::RawInput);
        assert_eq!(s.last_input_ms(1_000, 5_000), 1_000);
    }

    #[test]
    fn a_switch_is_reported_once() {
        let mut s = IdleSourceSelector::new(false);
        assert_eq!(s.update(true), Some(IdleSource::ElevatedForeground));
        assert_eq!(s.update(true), None);
        assert_eq!(s.update(true), None);
        assert_eq!(s.update(false), Some(IdleSource::RawInput));
        assert_eq!(s.update(false), None);
    }

    #[test]
    fn an_elevated_tracker_keeps_raw_input() {
        let mut s = IdleSourceSelector::new(true);
        assert_eq!(s.update(true), None);
        assert_eq!(s.current(), IdleSource::RawInput);
        assert_eq!(s.last_input_ms(1_000, 5_000), 1_000);
    }

    #[test]
    fn recent_synthetic_is_within_the_last_minute() {
        assert_eq!(recent_synthetic_age(100_000, None), None);
        assert_eq!(recent_synthetic_age(100_000, Some(100_000)), Some(0));
        assert_eq!(recent_synthetic_age(100_000, Some(40_000)), Some(60_000));
        assert_eq!(recent_synthetic_age(100_000, Some(39_999)), None);
        assert_eq!(recent_synthetic_age(100_000, Some(100_500)), None, "future");
    }
}
