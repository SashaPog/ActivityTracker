//! Tests of the collector over an in-memory database and a fake clock.

mod ahead;
mod disk_full;
mod module_switches;
mod privacy;
mod recorded;

use jiff::tz::TimeZone;
use rusqlite::Connection;
use std::sync::Arc;
use tracker_base::live::LiveSnapshot;
use tracker_base::model::KeptId;
use tracker_base::model::RuleId;
use tracker_base::model::{
    AppId, AppKind, Clock, FakeClock, IdleRules, Rect, SiteId, SystemEventKind, TitleId, UrlId,
    WindowInfo,
};
use tracker_base::model::{CountList, CountPart, PassiveReason, SegmentId, State};
use tracker_base::modules::{ModuleId, ModuleSet};
use tracker_base::privacy::KeptName;
use tracker_base::test_support::signals;
use tracker_browser::hub::BrowserEvent;
use tracker_browser::stage::{BrowserStage, SharedTabs};
use tracker_signals::background::Background;
use tracker_store::Listed;
use tracker_store::open_in_memory;
use tracker_store::repo::ActivityKey;
use tracker_store::salt::Salt;
use tracker_store::{repo, settings};

use super::*;

const T0: i64 = 1_765_000_000_000;

/// A stored segment, read back for assertions: (start, end, state, exe, title).
type Row = (i64, i64, String, Option<String>, Option<String>);

fn window(exe: &str, title: &str) -> WindowInfo {
    WindowInfo {
        hwnd: 1,
        pid: 100,
        exe_name: exe.into(),
        exe_path: format!(r"C:\Apps\{exe}"),
        title: title.into(),
        chromium_frame: exe == "chrome.exe",
        monitor: 1,
        rect: Rect::default(),
        description: None,
    }
}

/// Drives a collector (by default over an in-memory DB) with a fake clock.
struct Harness<S = Connection> {
    clock: FakeClock,
    collector: Collector<S>,
    /// What the extensions say; only used with [`modules`].
    tabs: SharedTabs,
    last_input_ms: i64,
    /// Every following heartbeat has synthetic input.
    synthetic: bool,
    /// Passive signals of the following heartbeats.
    audio: bool,
    fullscreen: bool,
    mic: bool,
    /// The modules in effect. Like the sampler, the harness sets the bit of
    /// a signal only while its module is on.
    modules: ModuleSet,
    others: std::sync::Arc<[tracker_base::model::AudioSource]>,
}

/// The stages of all modules, as the app plugs them in.
fn modules(tabs: &SharedTabs) -> Vec<Box<dyn Stage>> {
    vec![
        Box::new(BrowserStage::new(tabs.clone())),
        Box::<Background>::default(),
    ]
}

impl Harness {
    /// The engine alone, without any stage.
    fn new() -> Self {
        Harness::with_store(open_in_memory().expect("db"))
    }

    /// With the stages of all modules.
    fn with_modules() -> Self {
        let mut h = Self::new();
        h.collector.stages = modules(&h.tabs);
        h
    }
}

impl<S: SegmentStore> Harness<S> {
    fn with_store(store: S) -> Self {
        Self {
            clock: FakeClock::new(T0),
            collector: Collector::new(store, Vec::new(), Config::default()),
            tabs: SharedTabs::default(),
            last_input_ms: T0,
            synthetic: false,
            audio: false,
            fullscreen: false,
            mic: false,
            modules: ModuleSet::all(),
            others: std::sync::Arc::default(),
        }
    }

    /// The bits the sampler would set: a module that is off sets none.
    fn signals(&self) -> PassiveReason {
        let on = |id| self.modules.contains(id);
        signals(
            self.audio && on(ModuleId::Sound),
            self.fullscreen && on(ModuleId::Fullscreen),
            self.mic && on(ModuleId::Microphone),
        )
    }

    /// One heartbeat at the current time, then advance 1 s.
    fn tick(&mut self, window: Option<&WindowInfo>, input: bool) {
        self.try_tick(window, input).expect("heartbeat");
    }

    fn try_tick(&mut self, window: Option<&WindowInfo>, input: bool) -> Result<()> {
        let ts_ms = self.clock.now_ms();
        if input {
            self.last_input_ms = ts_ms;
        }
        let hb = Heartbeat {
            ts_ms,
            mono_ms: self.clock.mono_ms(),
            window: window.cloned(),
            last_input_ms: self.last_input_ms,
            last_gamepad_ms: None,
            last_synthetic_ms: self.synthetic.then_some(ts_ms),
            signals: self.signals(),
            modules: self.modules,
            audible_others: self.others.clone(),
        };
        let res = self.collector.on_heartbeat(&hb);
        self.clock.advance(1000);
        res
    }

    fn ticks(&mut self, n: usize, window: Option<&WindowInfo>, input: bool) {
        for _ in 0..n {
            self.tick(window, input);
        }
    }

    /// A system event at the current time (between two ticks).
    fn event(&mut self, kind: SystemEventKind) {
        let ev = SystemEvent {
            ts_ms: self.clock.now_ms(),
            mono_ms: self.clock.mono_ms(),
            kind,
        };
        self.collector.on_system_event(&ev).expect("event");
    }

    /// Skip `ms` without heartbeats (sleep, hung sampler).
    fn skip(&mut self, ms: u64) {
        self.clock.advance(ms);
    }
}

impl Harness {
    /// Stored rows, relative to T0, after a flush.
    fn rows(&mut self) -> Vec<Row> {
        self.collector.flush().expect("flush");
        stored_rows(self.collector.store())
    }
}

fn stored_rows(conn: &Connection) -> Vec<Row> {
    let mut stmt = conn
        .prepare(
            "SELECT s.start_ms, s.end_ms, s.state, a.exe_name, t.text FROM segments s \
             LEFT JOIN apps a ON a.id = s.app_id LEFT JOIN titles t ON t.id = s.title_id \
             ORDER BY s.start_ms",
        )
        .expect("prepare");
    stmt.query_map([], |r| {
        Ok((
            r.get::<_, i64>(0)? - T0,
            r.get::<_, i64>(1)? - T0,
            r.get(2)?,
            r.get(3)?,
            r.get(4)?,
        ))
    })
    .expect("query")
    .collect::<rusqlite::Result<_>>()
    .expect("rows")
}

/// `away_reason` of every stored segment, in start order.
fn away_reasons(conn: &Connection) -> Vec<Option<String>> {
    let mut stmt = conn
        .prepare("SELECT away_reason FROM segments ORDER BY start_ms, id")
        .expect("prepare");
    stmt.query_map([], |r| r.get(0))
        .expect("query")
        .collect::<rusqlite::Result<_>>()
        .expect("rows")
}

fn away(start_s: i64, end_s: i64) -> Row {
    (start_s * 1000, end_s * 1000, "away".into(), None, None)
}

fn row(start_s: i64, end_s: i64, state: &str, exe: &str, title: &str) -> Row {
    (
        start_s * 1000,
        end_s * 1000,
        state.into(),
        Some(exe.into()),
        Some(title.into()),
    )
}

// ---- SPEC §4.4 case 1 -------------------------------------------------

#[test]
fn case1_steady_input_ten_minutes_is_one_active_segment() {
    let mut h = Harness::new();
    let w = window("code.exe", "main.rs - Code");
    h.ticks(600, Some(&w), true);
    assert_eq!(
        h.rows(),
        [row(0, 600, "active", "code.exe", "main.rs - Code")]
    );
}

// ---- SPEC §4.4 case 2 -------------------------------------------------

#[test]
fn case2_title_change_midway_gives_two_contiguous_segments() {
    let mut h = Harness::new();
    let a = window("code.exe", "a.rs - Code");
    let b = window("code.exe", "b.rs - Code");
    h.ticks(300, Some(&a), true);
    h.ticks(300, Some(&b), true);
    let rows = h.rows();
    assert_eq!(
        rows,
        [
            row(0, 300, "active", "code.exe", "a.rs - Code"),
            row(300, 600, "active", "code.exe", "b.rs - Code"),
        ]
    );
    assert_eq!(rows[0].1, rows[1].0, "contiguous");
}

#[test]
fn app_switch_and_back_reuses_dictionary_ids() {
    let mut h = Harness::new();
    let a = window("code.exe", "a.rs - Code");
    let b = window("slack.exe", "Docs");
    h.ticks(5, Some(&a), true);
    h.ticks(5, Some(&b), true);
    h.ticks(5, Some(&a), true);
    assert_eq!(h.rows().len(), 3);
    let conn = h.collector.store();
    let n = |t: &str| -> i64 {
        conn.query_row(&format!("SELECT count(*) FROM {t}"), [], |r| r.get(0))
            .expect("count")
    };
    assert_eq!((n("apps"), n("titles")), (2, 2));
}

// ---- SPEC §4.4 case 3 -------------------------------------------------

#[test]
fn case3_gap_of_2s_merges() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(10, Some(&w), true); // [0, 10)
    h.skip(2000); // next heartbeat at 12 s: gap 2 s
    h.ticks(10, Some(&w), true); // [12, 22)
    assert_eq!(h.rows(), [row(0, 22, "active", "code.exe", "x")]);
}

#[test]
fn case3_gap_of_4s_splits() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(10, Some(&w), true);
    h.skip(4000); // next heartbeat at 14 s: gap 4 s
    h.ticks(10, Some(&w), true);
    assert_eq!(
        h.rows(),
        [
            row(0, 10, "active", "code.exe", "x"),
            row(14, 24, "active", "code.exe", "x"),
        ]
    );
}

#[test]
fn case3_gap_of_90s_without_event_inserts_away_unknown() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(10, Some(&w), true); // [0, 10)
    h.skip(90_000); // hung sampler: next heartbeat at 100 s
    h.ticks(5, Some(&w), true);
    assert_eq!(
        h.rows(),
        [
            row(0, 10, "active", "code.exe", "x"),
            away(10, 100),
            row(100, 105, "active", "code.exe", "x"),
        ]
    );
    assert_eq!(
        away_reasons(h.collector.store()),
        [None, Some("unknown".into()), None]
    );
}

#[test]
fn gap_under_60s_splits_without_away() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(10, Some(&w), true);
    h.skip(59_000); // a 59 s hole
    h.ticks(5, Some(&w), true);
    assert_eq!(
        h.rows(),
        [
            row(0, 10, "active", "code.exe", "x"),
            row(69, 74, "active", "code.exe", "x"),
        ]
    );
}

#[test]
fn gap_after_an_event_is_not_unknown() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(10, Some(&w), true);
    h.event(SystemEventKind::Lock); // 10 s
    h.skip(120_000);
    h.event(SystemEventKind::Unlock); // 130 s
    h.ticks(5, Some(&w), true);
    assert_eq!(
        h.rows(),
        [
            row(0, 10, "active", "code.exe", "x"),
            away(10, 130),
            row(130, 135, "active", "code.exe", "x"),
        ]
    );
    assert_eq!(away_reasons(h.collector.store())[1], Some("lock".into()));
}

#[test]
fn gap_while_locked_is_covered_by_the_lock_segment() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(10, Some(&w), true);
    h.event(SystemEventKind::Lock); // 10 s
    h.ticks(10, Some(&w), false); // 10..=19 s while locked
    h.skip(90_000); // no heartbeats, no event
    h.ticks(5, Some(&w), false); // 110..=114 s, still locked
    assert_eq!(
        h.rows(),
        [row(0, 10, "active", "code.exe", "x"), away(10, 115)]
    );
    assert_eq!(away_reasons(h.collector.store())[1], Some("lock".into()));
}

#[test]
fn unknown_gap_keeps_pending_time_active() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(10, Some(&w), true); // last input at 9 s
    h.ticks(100, Some(&w), false); // 10..=109 s pending
    h.skip(90_000); // hole 110..200 s
    h.ticks(5, Some(&w), false); // idle 191 s at 200 s: crossing
    assert_eq!(
        h.rows(),
        [
            row(0, 110, "active", "code.exe", "x"),
            away(110, 200),
            row(200, 205, "afk", "code.exe", "x"),
        ]
    );
}

// ---- SPEC §4.4 case 4 -------------------------------------------------

#[test]
fn case4_no_input_for_200s_is_afk_back_to_the_last_input() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(20, Some(&w), true); // last input at 19 s
    h.ticks(179, Some(&w), false); // ticks 20..=198: idle < 180 s
    assert_eq!(
        h.rows(),
        [row(0, 199, "active", "code.exe", "x")],
        "pending time is written as active until the crossing"
    );
    h.ticks(21, Some(&w), false); // crossing at 199 s, idle 200 s at 219 s
    assert_eq!(
        h.rows(),
        [
            row(0, 19, "active", "code.exe", "x"),
            row(19, 220, "afk", "code.exe", "x"),
        ]
    );
}

/// The real idle source converts a fixed input tick to wall time on
/// every sample, so the same input reads a few ms differently per tick.
#[test]
fn idle_with_jittery_input_time_still_turns_afk() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(20, Some(&w), true); // last input at 19 s
    let input = h.last_input_ms;
    for i in 0..201 {
        h.last_input_ms = input + [0, -15, 1, -14, 2][i % 5];
        h.tick(Some(&w), false);
    }
    h.collector.flush().expect("flush");
    let states: Vec<String> = stored_rows(h.collector.store())
        .into_iter()
        .map(|r| r.2)
        .collect();
    assert_eq!(states, ["active", "afk"]);
}

#[test]
fn input_between_ticks_splits_at_the_input_time() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(10, Some(&w), true); // input at 9 s
    h.last_input_ms = T0 + 9_500; // more input at 9.5 s, seen by the 10 s tick
    h.ticks(185, Some(&w), false); // crossing at 189.5 s → tick 190
    h.collector.flush().expect("flush");
    let rows = stored_rows(h.collector.store());
    assert_eq!(rows.len(), 2);
    assert_eq!(
        (rows[0].0, rows[0].1, rows[0].2.as_str()),
        (0, 9_500, "active")
    );
    assert_eq!(
        (rows[1].0, rows[1].1, rows[1].2.as_str()),
        (9_500, 195_000, "afk")
    );
}

#[test]
fn input_after_afk_starts_active_and_a_later_crossing_rewrites_only_new_time() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.tick(Some(&w), true); // input at 0
    h.ticks(189, Some(&w), false); // crossing at 180 s; afk to 190 s
    h.ticks(10, Some(&w), true); // input 190..=199 s
    h.ticks(190, Some(&w), false); // crossing at 379 s; afk to 390 s
    assert_eq!(
        h.rows(),
        [
            // Input at exactly 0 s: no active time is left before it.
            row(0, 190, "afk", "code.exe", "x"),
            row(190, 199, "active", "code.exe", "x"),
            row(199, 390, "afk", "code.exe", "x"),
        ]
    );
}

// ---- SPEC §4.4 cases 5-7, 16-18: passive ------------------------------

impl Harness {
    /// `(start s, end s, state, passive reasons)` of the stored rows.
    fn states(&mut self) -> Vec<(i64, i64, String, u8)> {
        self.collector.flush().expect("flush");
        let mut stmt = self
            .collector
            .store()
            .prepare(
                "SELECT start_ms, end_ms, state, passive_reason FROM segments \
                 ORDER BY start_ms",
            )
            .expect("prepare");
        stmt.query_map([], |r| {
            Ok((
                (r.get::<_, i64>(0)? - T0) / 1000,
                (r.get::<_, i64>(1)? - T0) / 1000,
                r.get(2)?,
                r.get(3)?,
            ))
        })
        .expect("query")
        .collect::<rusqlite::Result<_>>()
        .expect("rows")
    }

    fn video(&mut self, playing: bool) {
        self.browser(BrowserEventKind::Message(ExtMessage::Video { playing }));
    }
}

fn st(start: i64, end: i64, state: &str, reasons: u8) -> (i64, i64, String, u8) {
    (start, end, state.into(), reasons)
}

#[test]
fn case5_audio_without_input_is_passive_back_to_the_last_input() {
    let mut h = Harness::new();
    let w = window("vlc.exe", "x");
    h.audio = true;
    h.ticks(20, Some(&w), true); // last input at 19 s
    h.ticks(200, Some(&w), false);
    assert_eq!(
        h.states(),
        [st(0, 19, "active", 0), st(19, 220, "passive", 1)]
    );
}

#[test]
fn audio_that_stops_splits_idle_time_into_passive_and_afk() {
    let mut h = Harness::new();
    let w = window("vlc.exe", "x");
    h.tick(Some(&w), true);
    h.audio = true;
    h.ticks(99, Some(&w), false); // [1, 100)
    h.audio = false;
    h.ticks(100, Some(&w), false); // [100, 200), crossing at 180
    h.audio = true;
    h.ticks(10, Some(&w), false);
    assert_eq!(
        h.states(),
        [
            st(0, 1, "afk", 0), // before the sound started
            st(1, 100, "passive", 1),
            st(100, 200, "afk", 0),
            st(200, 210, "passive", 1),
        ]
    );
}

#[test]
fn case6_game_with_audio_and_fullscreen_is_afk_after_60_s() {
    let mut h = Harness::new();
    let w = window("aion2.exe", "Game");
    (h.audio, h.fullscreen) = (true, true);
    h.ticks(10, Some(&w), true); // last input at 9 s
    h.ticks(59, Some(&w), false); // idle 59 s at 68 s
    assert_eq!(h.states(), [st(0, 69, "active", 0)]);
    h.ticks(2, Some(&w), false);
    assert_eq!(h.states(), [st(0, 9, "active", 0), st(9, 71, "afk", 0)]);
}

#[test]
fn case7_game_with_an_open_mic_is_passive() {
    let mut h = Harness::new();
    let w = window("aion2.exe", "Game");
    (h.audio, h.fullscreen, h.mic) = (true, true, true);
    h.ticks(10, Some(&w), true);
    h.ticks(60, Some(&w), false);
    assert_eq!(
        h.states(),
        [st(0, 9, "active", 0), st(9, 70, "passive", 4)],
        "only the mic is a reason"
    );
}

#[test]
fn case16_a_silent_video_is_passive_only_for_the_window_it_plays_in() {
    let url = "https://www.youtube.com/watch?v=a";
    for (w, threshold, state, reason) in [
        (chrome("Song - YouTube"), 300, "passive", 8),
        (window("code.exe", "x"), 180, "afk", 0),
        (window("aion2.exe", "Game"), 60, "afk", 0),
    ] {
        let mut h = Harness::with_modules();
        h.hello();
        h.tab(url, "Song - YouTube");
        h.front_video(url, "Song - YouTube", true);
        h.tick(Some(&w), true);
        h.ticks(threshold - 1, Some(&w), false);
        assert_eq!(
            h.states().last().expect("row").2,
            "active",
            "{}",
            w.exe_name
        );
        h.ticks(10, Some(&w), false);
        let last = h.states().last().cloned().expect("row");
        assert_eq!((last.2.as_str(), last.3), (state, reason), "{}", w.exe_name);
    }
}

/// Task 5.4.1, the owner's failed check 1: the extension says `playing`
/// once, then only keepalives.
#[test]
fn seven_minutes_of_muted_video_in_the_focused_tab_are_passive() {
    let mut h = Harness::with_modules();
    let w = chrome("Song - YouTube");
    h.hello();
    h.tab("https://www.youtube.com/watch?v=a", "Song - YouTube");
    h.ticks(10, Some(&w), true); // last input at 9 s
    h.front_video("https://www.youtube.com/watch?v=a", "Song - YouTube", true);
    for _ in 0..21 {
        h.browser(BrowserEventKind::Message(ExtMessage::Keepalive { ts: 0 }));
        h.ticks(20, Some(&w), false);
    }
    let states = h.states();
    assert_eq!(
        states.last(),
        Some(&st(10, 430, "passive", 8)),
        "{states:?}"
    );
}

/// Owner, Dec 27: a video makes only the window it plays in passive. The
/// browser on the other monitor reports `focus_none`, its video goes on.
#[test]
fn a_video_elsewhere_does_not_keep_the_app_in_front_passive() {
    let mut h = Harness::with_modules();
    h.hello();
    h.tab("https://www.youtube.com/watch?v=a", "Song - YouTube");
    h.front_video("https://www.youtube.com/watch?v=a", "Song - YouTube", true);
    h.ticks(10, Some(&chrome("Song - YouTube")), true);
    h.browser(BrowserEventKind::Message(ExtMessage::FocusNone { ts: 0 }));
    let w = window("rustrover64.exe", "x");
    h.ticks(5, Some(&w), true); // last input at 14 s
    h.ticks(210, Some(&w), false);
    assert_eq!(
        h.states(),
        [
            st(0, 10, "active", 0),
            // The video left beside: recorded in the background.
            st(10, 225, "passive", 8),
            st(10, 14, "active", 0),
            st(14, 225, "afk", 0),
        ]
    );
}

#[test]
fn case17_a_paused_fullscreen_video_is_afk() {
    let mut h = Harness::with_modules();
    let w = chrome("Song - YouTube");
    h.hello();
    h.tab("https://www.youtube.com/watch?v=a", "Song - YouTube");
    let url = "https://www.youtube.com/watch?v=a";
    h.front_video(url, "Song - YouTube", true);
    // A background tab's music (process audio) does not count either.
    (h.fullscreen, h.audio) = (true, true);
    h.ticks(400, Some(&w), false);
    h.front_video(url, "Song - YouTube", false);
    h.ticks(100, Some(&w), false);
    assert_eq!(
        h.states(),
        [st(0, 405, "passive", 8), st(405, 500, "afk", 0)],
        "5 s hold, then AFK"
    );
}

#[test]
fn fullscreen_counts_for_a_browser_without_the_extension() {
    let mut h = Harness::new();
    h.fullscreen = true;
    h.ticks(310, Some(&chrome("Song - YouTube")), false);
    assert_eq!(h.states(), [st(0, 310, "passive", 2)]);
}

#[test]
fn case18_the_passive_cap_ends_passive_and_input_starts_over() {
    let mut h = Harness::new();
    let w = window("vlc.exe", "x");
    h.collector.configure(Config {
        passive_cap_h: 1,
        ..Config::default()
    });
    (h.audio, h.mic) = (true, true);
    h.tick(Some(&w), true);
    h.ticks(3700, Some(&w), false);
    h.ticks(5, Some(&w), true);
    assert_eq!(
        h.states(),
        [
            st(0, 3601, "passive", 5),
            st(3601, 3701, "afk", 0),
            st(3701, 3706, "active", 0),
        ]
    );
}

#[test]
fn synthetic_input_keeps_the_time_active_only_when_trusted() {
    for (trust_synthetic, last) in [(false, "afk"), (true, "active")] {
        let mut h = Harness::new();
        h.collector.configure(Config {
            trust_synthetic,
            ..Config::default()
        });
        let w = window("remote.exe", "x");
        h.tick(Some(&w), true);
        h.synthetic = true;
        h.ticks(600, Some(&w), false);
        let states = h.states();
        assert_eq!(states.last().map(|s| s.2.as_str()), Some(last));
    }
}

#[test]
fn the_default_cap_is_three_hours() {
    let mut h = Harness::new();
    h.audio = true;
    let w = window("vlc.exe", "x");
    h.ticks(3 * 3600 + 11, Some(&w), false);
    assert_eq!(
        h.states(),
        [st(0, 10_801, "passive", 1), st(10_801, 10_811, "afk", 0)]
    );
}

#[test]
fn a_blocked_app_is_never_passive() {
    let mut h = Harness::new();
    let w = window("vlc.exe", "x");
    h.audio = true;
    h.tick(Some(&w), true);
    let conn = h.collector.store();
    repo::add_listed(
        conn,
        CountPart::Passive,
        CountList::Block,
        Listed::App(AppId(1)),
    )
    .expect("add");
    repo::set_working_list(conn, CountPart::Passive, Some(CountList::Block)).expect("on");
    h.ticks(300, Some(&w), false);
    assert_eq!(h.states().last().expect("row").2, "afk");
}

#[test]
fn the_background_lists_choose_what_is_recorded_beside() {
    let code = window("code.exe", "x");
    let others: Arc<[AudioSource]> = [source("vlc.exe", &[])].into();
    for (list, rows) in [(CountList::Block, 0), (CountList::Allow, 1)] {
        let mut h = Harness::with_modules();
        let conn = h.collector.store();
        let vlc = repo::upsert_app(conn, "vlc.exe", None, 0).expect("app");
        let part = CountPart::Background;
        repo::add_listed(conn, part, list, Listed::App(vlc)).expect("add");
        repo::set_working_list(conn, part, Some(list)).expect("on");
        h.others = others.clone();
        h.ticks(20, Some(&code), true);
        assert_eq!(h.bg_rows().len(), rows, "{list:?}");
    }
}

#[test]
fn policy_none_ignores_every_signal_and_is_picked_up_while_running() {
    let mut h = Harness::with_modules();
    let w = window("vlc.exe", "x");
    (h.audio, h.mic, h.fullscreen) = (true, true, true);
    h.ticks(200, Some(&w), false);
    h.collector
        .store()
        .execute("UPDATE apps SET passive_signals = 0", [])
        .expect("policy");
    h.reconfigure();
    h.ticks(20, Some(&w), false);
    let states = h.states();
    assert_eq!(states.len(), 2, "{states:?}");
    assert_eq!((states[0].2.as_str(), states[0].3), ("passive", 7));
    assert_eq!(states[0].1, states[1].0);
    assert_eq!(states[1].0, 200, "at once: {states:?}");
    assert_eq!(states[1].2, "afk");
}

#[test]
fn reasons_add_up_without_splitting_the_segment() {
    let mut h = Harness::new();
    let w = window("vlc.exe", "x");
    h.audio = true;
    h.ticks(200, Some(&w), false);
    assert_eq!(h.states(), [st(0, 200, "passive", 1)]);
    (h.audio, h.mic) = (false, true);
    h.ticks(10, Some(&w), false);
    assert_eq!(h.states(), [st(0, 210, "passive", 5)]);
}

// ---- SPEC §4.4 case 13 ------------------------------------------------

#[test]
fn case13_an_apps_own_threshold_beats_its_kinds() {
    let mut h = Harness::new();
    let w = window("aion2.exe", "Game");
    h.ticks(10, Some(&w), true);
    h.collector
        .store()
        .execute("UPDATE apps SET afk_threshold_s = 30", [])
        .expect("threshold");
    h.reconfigure();
    h.ticks(5, Some(&w), true);
    h.ticks(29, Some(&w), false);
    assert_eq!(h.states(), [st(0, 44, "active", 0)], "under 30 s");
    h.ticks(5, Some(&w), false);
    assert_eq!(h.states(), [st(0, 14, "active", 0), st(14, 49, "afk", 0)]);
}

#[test]
fn the_desktop_follows_the_global_threshold_setting() {
    let mut h = Harness::new();
    settings::AFK_DEFAULT_S
        .write(h.collector.store(), 60)
        .expect("settings");
    h.tick(None, true);
    h.ticks(70, None, false);
    assert_eq!(h.states(), [st(0, 71, "afk", 0)]);
}

// ---- Changed settings (R.13.2) ----------------------------------------

impl Harness {
    /// What the app does after a change in the database.
    fn reconfigure(&mut self) {
        let config = Config::read(self.collector.store()).expect("config");
        self.collector.configure(config);
    }

    fn state_now(&self) -> Option<State> {
        let live = self.collector.live_snapshot();
        live.current.map(|c| c.key.state)
    }
}

/// `idle_s` without input, then `change`: the next sample is AFK, which it
/// was not before.
fn is_afk_at_once(idle_s: usize, sound: bool, change: impl FnOnce(&Connection)) {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.audio = sound;
    h.tick(Some(&w), true);
    h.ticks(idle_s, Some(&w), false);
    assert_ne!(h.state_now(), Some(State::Afk), "before the change");
    change(h.collector.store());
    h.reconfigure();
    h.tick(Some(&w), false);
    assert_eq!(h.state_now(), Some(State::Afk), "the next sample");
}

#[test]
fn each_changed_rule_counts_from_the_next_sample_on() {
    is_afk_at_once(40, false, |db| {
        settings::AFK_DEFAULT_S
            .write(db, 30)
            .expect("the threshold of the kind");
    });
    is_afk_at_once(40, false, |db| {
        repo::set_app_idle(db, AppId(1), Some(30), None).expect("the app's threshold");
    });
    is_afk_at_once(70, false, |db| {
        repo::set_app_kind(db, AppId(1), Some(AppKind::Game)).expect("its kind");
    });
    is_afk_at_once(200, true, |db| {
        repo::set_app_idle(db, AppId(1), None, Some(PassiveReason::NONE)).expect("its policy");
    });
    is_afk_at_once(3700, true, |db| {
        settings::PASSIVE_CAP_H.write(db, 1).expect("the cap");
    });
}

#[test]
fn a_changed_allowlist_counts_from_the_next_sample_on() {
    let mut h = Harness::with_modules();
    h.hello();
    h.tab("https://shop.example/item?id=5&utm=x", "Shop");
    let w = window("chrome.exe", "Shop - Google Chrome");
    h.ticks(2, Some(&w), true);
    let allowlist = [("shop.example".to_owned(), vec!["id".to_owned()])].into();
    settings::QUERY_ALLOWLIST
        .write(h.collector.store(), allowlist)
        .expect("setting");
    h.reconfigure();
    h.ticks(2, Some(&w), true);
    h.collector.flush().expect("flush");
    let sql = "SELECT u.url FROM segments s JOIN urls u ON u.id = s.url_id ORDER BY s.start_ms";
    let mut stmt = h.collector.store().prepare(sql).expect("prepare");
    let urls: Vec<String> = stmt
        .query_map([], |r| r.get(0))
        .expect("query")
        .collect::<rusqlite::Result<_>>()
        .expect("urls");
    assert_eq!(
        urls,
        [
            "https://shop.example/item",
            "https://shop.example/item?id=5"
        ]
    );
}

// ---- SPEC §4.4 case 8 -------------------------------------------------

#[test]
fn case8_input_resuming_at_170s_keeps_the_whole_stretch_active() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(20, Some(&w), true); // last input at 19 s
    h.ticks(170, Some(&w), false); // ticks 20..=189: idle up to 170 s
    h.ticks(30, Some(&w), true); // input resumes at 190 s
    assert_eq!(h.rows(), [row(0, 220, "active", "code.exe", "x")]);
}

// ---- SPEC §4.4 case 9 -------------------------------------------------

#[test]
fn case9_focus_stolen_by_a_popup_reclassifies_both_apps() {
    let mut h = Harness::new();
    let code = window("code.exe", "x");
    let popup = window("updater.exe", "Update available");
    h.ticks(10, Some(&code), true); // last input at 9 s
    h.ticks(50, Some(&code), false); // 10..=59 s
    h.ticks(140, Some(&popup), false); // 60..=199 s, crossing at 189 s
    assert_eq!(
        h.rows(),
        [
            row(0, 9, "active", "code.exe", "x"),
            row(9, 60, "afk", "code.exe", "x"),
            row(60, 200, "afk", "updater.exe", "Update available"),
        ]
    );
}

#[test]
fn starting_while_idle_does_not_touch_earlier_rows() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(5, Some(&w), true);
    h.collector.flush().expect("flush");
    // A new collector (app restart) on the same DB, user idle for 10 min.
    let conn = std::mem::replace(&mut h.collector, Harness::new().collector)
        .journal
        .store;
    h.collector = Harness::with_store(conn).collector;
    h.skip(600_000);
    h.ticks(3, Some(&w), false);
    assert_eq!(
        h.rows(),
        [
            row(0, 5, "active", "code.exe", "x"),
            row(605, 608, "afk", "code.exe", "x"),
        ]
    );
}

#[test]
fn no_window_is_stored_without_app_or_title() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(3, Some(&w), true);
    h.ticks(2, None, true);
    assert_eq!(
        h.rows(),
        [
            row(0, 3, "active", "code.exe", "x"),
            (3000, 5000, "active".into(), None, None),
        ]
    );
}

#[test]
fn empty_title_is_stored_as_null() {
    let mut h = Harness::new();
    h.ticks(2, Some(&window("game.exe", "")), true);
    assert_eq!(
        h.rows(),
        [(0, 2000, "active".into(), Some("game.exe".into()), None)]
    );
}

// ---- Batched persistence (SPEC §3.2) ----------------------------------

/// A SQLite store that counts write transactions (calls that changed
/// rows) and can be made to fail.
struct CountingStore {
    conn: Connection,
    writes: usize,
    /// Every write fails.
    fail: bool,
    /// Only the rewrite fails.
    fail_rewrite: bool,
}

impl CountingStore {
    fn new() -> Self {
        Self {
            conn: open_in_memory().expect("db"),
            writes: 0,
            fail: false,
            fail_rewrite: false,
        }
    }

    fn counted<T>(&mut self, f: impl FnOnce(&mut Connection) -> Result<T>) -> Result<T> {
        let before = self.conn.total_changes();
        let out = f(&mut self.conn);
        if self.conn.total_changes() != before {
            self.writes += 1;
        }
        out
    }
}

impl SegmentStore for CountingStore {
    fn app_id(
        &mut self,
        exe_name: &str,
        exe_path: &str,
        description: Option<&str>,
        now_ms: i64,
    ) -> Result<AppId> {
        self.counted(|c| c.app_id(exe_name, exe_path, description, now_ms))
    }

    fn may_count(
        &mut self,
        part: CountPart,
        app: Option<AppId>,
        site: Option<SiteId>,
    ) -> Result<bool> {
        self.counted(|c| c.may_count(part, app, site))
    }

    fn is_game(&mut self, app: AppId) -> Result<bool> {
        self.counted(|c| c.is_game(app))
    }

    fn idle_rules(&mut self, app: Option<AppId>) -> Result<IdleRules> {
        self.counted(|c| c.idle_rules(app))
    }

    fn idle_rules_of(&mut self, exe: &str, path: &str) -> Result<IdleRules> {
        self.counted(|c| c.idle_rules_of(exe, path))
    }

    fn mark_hidden(&mut self, key: ActivityKey, rule: RuleId) -> Result<()> {
        self.counted(|c| SegmentStore::mark_hidden(c, key, rule))
    }

    fn kept_id(&mut self, rule: RuleId, name: &KeptName) -> Result<Option<KeptId>> {
        self.counted(|c| c.kept_id(rule, name))
    }

    fn change_past(&mut self, change: &PastChange, salt: &Salt) -> Result<usize> {
        self.counted(|c| SegmentStore::change_past(c, change, salt))
    }

    fn title_id(&mut self, text: &str) -> Result<TitleId> {
        self.counted(|c| c.title_id(text))
    }

    fn url_ids(&mut self, site: &str, url: Option<&str>) -> Result<(SiteId, Option<UrlId>)> {
        self.counted(|c| c.url_ids(site, url))
    }

    fn url_genre(&mut self, url: UrlId, genre: &str) -> Result<()> {
        self.counted(|c| c.url_genre(url, genre))
    }

    fn write_segments(&mut self, segs: &[Segment]) -> Result<Vec<SegmentId>> {
        if self.fail {
            return Err(tracker_base::error::Error::Invariant("disk full".into()).into());
        }
        self.counted(|c| c.write_segments(segs))
    }

    fn replace_segments(&mut self, segs: &[Segment]) -> Result<Vec<SegmentId>> {
        if self.fail || self.fail_rewrite {
            return Err(tracker_base::error::Error::Invariant("disk full".into()).into());
        }
        self.counted(|c| c.replace_segments(segs))
    }

    fn move_segments_back(&mut self, from_ms: i64, by_ms: i64) -> Result<()> {
        self.counted(|c| c.move_segments_back(from_ms, by_ms))
    }

    fn stored_end_ms(&mut self) -> Result<Option<i64>> {
        self.conn.stored_end_ms()
    }

    fn cut_after(&mut self, t_ms: i64) -> Result<()> {
        self.counted(|c| c.cut_after(t_ms))
    }
}

/// Runs `n` ticks and returns the clock offsets (s) of the ticks that
/// wrote to the store.
fn write_times(
    h: &mut Harness<CountingStore>,
    n: usize,
    mut window_at: impl FnMut(usize) -> WindowInfo,
) -> Vec<i64> {
    let mut times = Vec::new();
    for i in 0..n {
        let before = h.collector.store().writes;
        let t = (h.clock.now_ms() - T0) / 1000;
        h.tick(Some(&window_at(i)), true);
        if h.collector.store().writes != before {
            times.push(t);
        }
    }
    times
}

fn assert_spaced(times: &[i64]) {
    assert!(
        times.windows(2).all(|p| p[1] - p[0] >= 10),
        "writes closer than 10 s: {times:?}"
    );
}

#[test]
fn steady_state_writes_at_most_one_transaction_per_10s() {
    let mut h = Harness::with_store(CountingStore::new());
    let w = window("code.exe", "main.rs - Code");
    let times = write_times(&mut h, 600, |_| w.clone());
    // The first tick writes the dictionary rows; then one flush every 10 s.
    assert_eq!(times.first(), Some(&0));
    assert_spaced(&times[1..]);
    assert_eq!(times.len(), 1 + 59, "{times:?}");
    h.collector.flush().expect("flush");
    assert_eq!(
        stored_rows(&h.collector.store().conn),
        [row(0, 600, "active", "code.exe", "main.rs - Code")]
    );
}

#[test]
fn switching_between_known_windows_is_still_batched() {
    let mut h = Harness::with_store(CountingStore::new());
    let (a, b) = (window("code.exe", "a"), window("chrome.exe", "b"));
    // Learn both windows' dictionary ids first.
    h.tick(Some(&a), true);
    h.tick(Some(&b), true);
    // Then switch every 2 s for 2 minutes: 60 segments, 12 transactions.
    let times = write_times(&mut h, 120, |i| {
        if i / 2 % 2 == 0 { a.clone() } else { b.clone() }
    });
    assert_spaced(&times);
    assert_eq!(times.len(), 12, "{times:?}");
    h.collector.flush().expect("flush");
    let rows = stored_rows(&h.collector.store().conn);
    assert_eq!(rows.len(), 2 + 60);
    assert_sane(&rows);
    assert_eq!(rows.last().map(|r| r.1), Some(122_000));
}

#[test]
fn nothing_is_stored_before_the_first_flush() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(5, Some(&w), true);
    h.tick(Some(&window("code.exe", "y")), true);
    assert!(stored_rows(h.collector.store()).is_empty());
    // The 10 s flush writes the closed segment and the open one together.
    h.ticks(5, Some(&w), true);
    assert_eq!(
        stored_rows(h.collector.store()),
        [
            row(0, 5, "active", "code.exe", "x"),
            row(5, 6, "active", "code.exe", "y"),
            row(6, 11, "active", "code.exe", "x"),
        ]
    );
    // Afterwards the open segment's end is updated, not re-inserted.
    h.ticks(10, Some(&w), true);
    assert_eq!(
        stored_rows(h.collector.store()).last(),
        Some(&row(6, 21, "active", "code.exe", "x"))
    );
}

#[test]
fn a_system_event_flushes_at_once() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(3, Some(&w), true);
    h.event(SystemEventKind::Lock);
    assert_eq!(
        stored_rows(h.collector.store()),
        [row(0, 3, "active", "code.exe", "x"), away(3, 3)]
    );
}

#[test]
fn a_failed_flush_keeps_the_batch_and_retries() {
    let mut h = Harness::with_store(CountingStore::new());
    let (a, b) = (window("code.exe", "a"), window("code.exe", "b"));
    h.ticks(4, Some(&a), true);
    h.collector.journal.store.fail = true;
    h.ticks(6, Some(&b), true); // no flush due before 10 s
    assert!(h.try_tick(Some(&b), true).is_err(), "the 10 s flush fails");
    h.ticks(5, Some(&a), true);
    h.collector.journal.store.fail = false;
    h.collector.flush().expect("retry");
    assert_eq!(
        stored_rows(&h.collector.store().conn),
        [
            row(0, 4, "active", "code.exe", "a"),
            row(4, 11, "active", "code.exe", "b"),
            row(11, 16, "active", "code.exe", "a"),
        ]
    );
}

/// Every other 25 s the database can't be written, while windows change and
/// the PC is locked: in the end it holds the same as without that.
#[test]
fn an_outage_loses_nothing_and_writes_nothing_twice() {
    let day = |outages: bool| {
        let mut h = Harness::with_store(CountingStore::new());
        for i in 0..200 {
            h.collector.journal.store.fail = outages && i / 25 % 2 == 1;
            let kind = match i {
                90 => Some(SystemEventKind::Lock),
                110 => Some(SystemEventKind::Unlock),
                _ => None,
            };
            if let Some(kind) = kind {
                let (ts_ms, mono_ms) = (h.clock.now_ms(), h.clock.mono_ms());
                let ev = SystemEvent {
                    ts_ms,
                    mono_ms,
                    kind,
                };
                assert_eq!(
                    h.collector.on_system_event(&ev).is_err(),
                    outages && i == 90
                );
            }
            let title = format!("title {}", i / 7 % 5);
            let _ = h.try_tick(Some(&window("code.exe", &title)), true);
        }
        h.collector.journal.store.fail = false;
        h.collector.flush().expect("flush");
        stored_rows(&h.collector.store().conn)
    };
    let rows = day(false);
    assert!(rows.len() > 25, "{}", rows.len());
    assert_eq!(day(true), rows);
}

/// Input until 10 s, then none; the store fails from just before the
/// crossing at 189 s until after the input at 200 s (R5).
fn idle_during_an_outage(fail: fn(&mut CountingStore, bool)) -> Harness<CountingStore> {
    let mut h = Harness::with_store(CountingStore::new());
    let w = window("code.exe", "x");
    h.ticks(10, Some(&w), true);
    h.ticks(175, Some(&w), false);
    fail(&mut h.collector.journal.store, true);
    h.ticks(4, Some(&w), false);
    assert!(h.try_tick(Some(&w), false).is_err(), "crossing at 189 s");
    for i in 190..206 {
        let _ = h.try_tick(Some(&w), i == 200);
    }
    h
}

#[test]
fn a_rewrite_that_fails_is_tried_again() {
    let outages: [fn(&mut CountingStore, bool); 2] =
        [|s, on| s.fail = on, |s, on| s.fail_rewrite = on];
    for fail in outages {
        let mut h = idle_during_an_outage(fail);
        fail(&mut h.collector.journal.store, false);
        h.ticks(5, Some(&window("code.exe", "x")), true); // a flush is due by 211 s
        assert_eq!(
            stored_rows(&h.collector.store().conn)[..3],
            [
                row(0, 9, "active", "code.exe", "x"),
                row(9, 189, "afk", "code.exe", "x"),
                row(189, 200, "afk", "code.exe", "x"),
            ]
        );
        h.collector.flush().expect("flush");
        let rows = stored_rows(&h.collector.store().conn);
        assert_eq!(rows[3..], [row(200, 211, "active", "code.exe", "x")]);
    }
}

/// Leaving or pausing keeps pending time `active`, but not time that was idle
/// already and only could not be rewritten.
#[test]
fn a_failed_rewrite_survives_away_and_pause() {
    let mut h = idle_during_an_outage(|s, on| s.fail_rewrite = on);
    let (ts_ms, mono_ms) = (h.clock.now_ms(), h.clock.mono_ms());
    let lock = SystemEvent {
        ts_ms,
        mono_ms,
        kind: SystemEventKind::Lock,
    };
    assert!(h.collector.on_system_event(&lock).is_err());
    assert!(h.collector.on_pause(ts_ms, mono_ms).is_err());
    h.collector.journal.store.fail_rewrite = false;
    h.collector.flush().expect("flush");
    assert_eq!(
        stored_rows(&h.collector.store().conn)[..4],
        [
            row(0, 9, "active", "code.exe", "x"),
            row(9, 189, "afk", "code.exe", "x"),
            row(189, 200, "afk", "code.exe", "x"),
            row(200, 206, "active", "code.exe", "x"),
        ]
    );
}

// ---- SPEC §4.4 case 12 ------------------------------------------------

/// Every stored segment has `end ≥ start` and none overlap.
fn assert_sane(rows: &[Row]) {
    assert!(
        rows.iter().all(|r| r.1 >= r.0),
        "negative duration: {rows:?}"
    );
    assert!(
        rows.windows(2).all(|p| p[0].1 <= p[1].0),
        "overlap: {rows:?}"
    );
}

#[test]
fn case12_wall_clock_jump_back_closes_the_segment_without_overlap() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(60, Some(&w), true); // [0, 60)
    h.clock.jump_wall(-30_000); // next heartbeat at wall 30 s
    h.ticks(40, Some(&w), true); // wall 30..=69 s
    let rows = h.rows();
    assert_sane(&rows);
    assert_eq!(
        rows,
        [
            row(0, 60, "active", "code.exe", "x"),
            // Wall 30..60 s is already stored: recording resumes at 60 s.
            row(60, 70, "active", "code.exe", "x"),
        ]
    );
}

#[test]
fn case12_wall_clock_jump_forward_starts_fresh_without_away() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(60, Some(&w), true);
    h.clock.jump_wall(3_600_000);
    h.ticks(10, Some(&w), true);
    let rows = h.rows();
    assert_sane(&rows);
    assert_eq!(
        rows,
        [
            row(0, 60, "active", "code.exe", "x"),
            row(3660, 3670, "active", "code.exe", "x"),
        ]
    );
}

// Task 2.11: the wall clock jumps after a system event, before the next
// heartbeat (e.g. an NTP sync right after resume).

#[test]
fn clock_jump_back_after_resume_is_detected() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(30, Some(&w), true); // [0, 30)
    h.event(SystemEventKind::Suspend); // 30 s
    h.skip(600_000);
    h.event(SystemEventKind::Resume); // 630 s
    h.clock.jump_wall(-20_000); // wall 610 s
    h.ticks(40, Some(&w), true); // wall 610..=649 s
    let rows = h.rows();
    assert_sane(&rows);
    assert_eq!(
        rows,
        [
            row(0, 30, "active", "code.exe", "x"),
            away(30, 630),
            // Wall 610..630 s is already stored as sleep.
            row(630, 650, "active", "code.exe", "x"),
        ]
    );
}

#[test]
fn clock_jump_back_after_unlock_is_detected() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(10, Some(&w), true); // [0, 10)
    h.event(SystemEventKind::Lock); // 10 s
    h.skip(50_000);
    h.event(SystemEventKind::Unlock); // 60 s
    h.clock.jump_wall(-30_000); // wall 30 s
    h.ticks(60, Some(&w), true); // wall 30..=89 s
    let rows = h.rows();
    assert_sane(&rows);
    assert_eq!(
        rows,
        [
            row(0, 10, "active", "code.exe", "x"),
            away(10, 60),
            row(60, 90, "active", "code.exe", "x"),
        ]
    );
}

#[test]
fn clock_jump_back_while_locked_keeps_the_lock_segment() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(10, Some(&w), true); // [0, 10)
    h.event(SystemEventKind::Lock); // 10 s
    h.ticks(20, Some(&w), false); // away 10..30 s
    h.clock.jump_wall(-15_000); // wall 15 s
    h.ticks(25, Some(&w), false); // wall 15..=39 s, still locked
    h.event(SystemEventKind::Unlock); // wall 40 s
    h.ticks(5, Some(&w), true); // wall 40..=44 s
    let rows = h.rows();
    assert_sane(&rows);
    assert_eq!(
        rows,
        [
            row(0, 10, "active", "code.exe", "x"),
            away(10, 30),
            away(30, 40),
            row(40, 45, "active", "code.exe", "x"),
        ]
    );
}

#[test]
fn clock_jump_after_resume_is_detected_without_sleep_in_the_monotonic_clock() {
    // If the monotonic clock stopped during sleep (it does not on
    // Windows, SPEC §2.3), only the event itself can anchor the check.
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(30, Some(&w), true); // [0, 30)
    h.event(SystemEventKind::Suspend); // 30 s
    h.clock.jump_wall(600_000); // asleep: wall moves, monotonic does not
    h.event(SystemEventKind::Resume); // wall 630 s
    h.clock.jump_wall(-600_000); // NTP undoes it: wall 30 s
    h.ticks(10, Some(&w), true); // wall 30..=39 s
    let rows = h.rows();
    assert_sane(&rows);
    // Wall 30..630 s is stored as sleep; nothing is shifted after it.
    assert_eq!(rows, [row(0, 30, "active", "code.exe", "x"), away(30, 630)]);
}

#[test]
fn small_clock_corrections_keep_merging() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(10, Some(&w), true);
    h.clock.jump_wall(2000); // NTP nudge under 5 s
    h.ticks(10, Some(&w), true);
    assert_eq!(h.rows(), [row(0, 22, "active", "code.exe", "x")]);
}

#[test]
fn clock_jump_back_inside_the_open_segment_never_shrinks_it() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    let b = window("slack.exe", "y");
    h.ticks(20, Some(&w), true); // [0, 20)
    h.clock.jump_wall(-10_000); // wall 10 s
    h.ticks(5, Some(&b), true); // 10..=14 s: before the floor, dropped
    h.event(SystemEventKind::Lock); // wall 15 s
    h.skip(10_000);
    h.event(SystemEventKind::Unlock); // wall 25 s
    h.ticks(5, Some(&b), true); // 25..=29 s
    let rows = h.rows();
    assert_sane(&rows);
    assert_eq!(
        rows,
        [
            row(0, 20, "active", "code.exe", "x"),
            away(20, 25),
            row(25, 30, "active", "slack.exe", "y"),
        ]
    );
}

// Found by the case 15 property test: backward corrections under the
// 5 s jump threshold, and jumps the gap rules then act on.

#[test]
fn small_correction_back_after_a_gap_does_not_overlap() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.tick(Some(&w), true); // [0, 1)
    h.skip(531);
    h.clock.jump_wall(-3002); // under the jump threshold...
    h.skip(2470); // ...and a 3 s hole closes the segment
    h.ticks(2, Some(&w), true); // wall 999 ms (before the closed end: dropped), 1999 ms
    let rows = h.rows();
    assert_sane(&rows);
    let spans: Vec<_> = rows.iter().map(|r| (r.0, r.1)).collect();
    assert_eq!(spans, [(0, 1000), (1999, 2999)]);
}

#[test]
fn small_correction_back_during_pending_rewrites_without_overlap() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.tick(Some(&w), true); // input at 0
    h.ticks(180, Some(&w), false); // crossing at 180 s: AFK from 0
    h.clock.jump_wall(-2001);
    h.tick(Some(&w), false); // wall 179 s, behind the AFK segment's end
    h.last_input_ms = h.clock.now_ms() - 179_000; // input at 1 s seen late
    h.ticks(2, Some(&w), false); // active, then crossing again
    assert_sane(&h.rows());
}

#[test]
fn unknown_gap_wholly_before_stored_time_is_not_inserted() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.tick(Some(&w), true); // [0, 1)
    h.clock.jump_wall(-327_618); // jump back: nothing before 1 s again
    h.tick(Some(&w), true); // dropped
    h.skip(60_001); // > 60 s hole, entirely before 1 s of wall time
    h.ticks(103, Some(&w), true); // dropped
    h.skip(162_618);
    h.event(SystemEventKind::Suspend); // wall 1 ms: away starts at the 1 s floor
    let rows = h.rows();
    assert_sane(&rows);
    assert_eq!(rows, [row(0, 1, "active", "code.exe", "x"), away(1, 1)]);
}

#[test]
fn clock_jump_back_during_pending_does_not_rewrite_old_time() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.tick(Some(&w), true); // input at 0
    h.ticks(99, Some(&w), false); // 1..=99 s pending
    h.clock.jump_wall(-50_000); // wall 50 s; the test's input stays at 0
    h.ticks(150, Some(&w), false); // wall 50..=199 s: crossing at 180 s
    let rows = h.rows();
    assert_sane(&rows);
    assert_eq!(
        rows,
        [
            row(0, 100, "active", "code.exe", "x"),
            row(100, 200, "afk", "code.exe", "x"),
        ]
    );
}

// ---- SPEC §4.4 case 10 ------------------------------------------------

#[test]
fn case10_lock_at_idle_100s_is_active_until_lock_then_away_then_active() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(20, Some(&w), true); // last input at 19 s
    h.ticks(100, Some(&w), false); // 20..=119 s: idle 100 s, pending
    h.event(SystemEventKind::Lock); // at 120 s
    h.ticks(60, Some(&w), false); // the sampler keeps running while locked
    h.event(SystemEventKind::Unlock); // at 180 s
    // No input after the unlock: the unlock itself counts as input, so
    // 20 s later (raw idle 181 s) it is still active.
    h.ticks(20, Some(&w), false);
    assert_eq!(
        h.rows(),
        [
            row(0, 120, "active", "code.exe", "x"),
            away(120, 180),
            row(180, 200, "active", "code.exe", "x"),
        ]
    );
    assert_eq!(
        away_reasons(h.collector.store()),
        [None, Some("lock".into()), None]
    );
}

#[test]
fn unlock_counts_as_input_for_the_threshold() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.tick(Some(&w), true); // last input at 0
    h.event(SystemEventKind::Lock); // at 1 s
    h.skip(9_000);
    h.event(SystemEventKind::Unlock); // at 10 s
    h.ticks(181, Some(&w), false); // 10..=190 s: crossing at 190 s
    assert_eq!(
        h.rows(),
        [
            row(0, 1, "active", "code.exe", "x"),
            away(1, 10),
            row(10, 191, "afk", "code.exe", "x"),
        ],
        "AFK back to the unlock, not to the last real input"
    );
}

#[test]
fn lock_while_afk_cuts_the_afk_segment() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.tick(Some(&w), true);
    h.ticks(199, Some(&w), false); // crossing at 180 s, afk to 200 s
    h.event(SystemEventKind::Lock); // at 200 s
    h.ticks(5, Some(&w), false);
    assert_eq!(
        h.rows(),
        [row(0, 200, "afk", "code.exe", "x"), away(200, 205)]
    );
}

#[test]
fn lock_mid_tick_cuts_the_open_segment_at_the_event() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(10, Some(&w), true); // open segment [0, 10 s)
    h.clock.advance(400);
    // A lock 400 ms into the next tick, then that tick's heartbeat.
    h.event(SystemEventKind::Lock);
    h.tick(Some(&w), false);
    let rows = h.rows();
    assert_eq!(
        rows.iter().map(|r| (r.0, r.1)).collect::<Vec<_>>(),
        [(0, 10_000), (10_400, 11_400)]
    );
}

// ---- SPEC §4.4 case 11 ------------------------------------------------

#[test]
fn case11_suspend_resume_is_one_away_segment_over_the_sleep() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(30, Some(&w), true);
    h.event(SystemEventKind::Suspend); // at 30 s
    h.skip(3_600_000); // asleep: no heartbeats
    h.event(SystemEventKind::Resume); // at 3630 s
    h.ticks(10, Some(&w), true);
    assert_eq!(
        h.rows(),
        [
            row(0, 30, "active", "code.exe", "x"),
            away(30, 3630),
            row(3630, 3640, "active", "code.exe", "x"),
        ]
    );
    assert_eq!(
        away_reasons(h.collector.store()),
        [None, Some("sleep".into()), None]
    );
}

#[test]
fn lock_sleep_resume_unlock_switches_reasons_at_each_event() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(10, Some(&w), true);
    h.event(SystemEventKind::Lock); // 10 s
    h.ticks(20, Some(&w), false);
    h.event(SystemEventKind::Suspend); // 30 s
    h.skip(600_000);
    h.event(SystemEventKind::Resume); // 630 s: still on the lock screen
    h.ticks(15, Some(&w), false);
    h.event(SystemEventKind::Unlock); // 645 s
    h.ticks(5, Some(&w), true);
    assert_eq!(
        h.rows(),
        [
            row(0, 10, "active", "code.exe", "x"),
            away(10, 30),
            away(30, 630),
            away(630, 645),
            row(645, 650, "active", "code.exe", "x"),
        ]
    );
    assert_eq!(
        away_reasons(h.collector.store()),
        [
            None,
            Some("lock".into()),
            Some("sleep".into()),
            Some("lock".into()),
            None
        ]
    );
}

#[test]
fn disconnect_and_reconnect_is_away_disconnect() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(5, Some(&w), true);
    h.event(SystemEventKind::Disconnect);
    h.skip(10_000);
    h.event(SystemEventKind::Connect);
    h.ticks(5, Some(&w), true);
    assert_eq!(
        h.rows(),
        [
            row(0, 5, "active", "code.exe", "x"),
            away(5, 15),
            row(15, 20, "active", "code.exe", "x"),
        ]
    );
    assert_eq!(
        away_reasons(h.collector.store())[1],
        Some("disconnect".into())
    );
}

#[test]
fn heartbeat_sampled_before_an_event_is_dropped() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(5, Some(&w), true);
    // Sampled at 5 s, but delivered after a suspend received at 5.5 s.
    let stale = Heartbeat {
        ts_ms: h.clock.now_ms(),
        mono_ms: h.clock.mono_ms(),
        window: Some(w.clone()),
        last_input_ms: h.clock.now_ms(),
        last_gamepad_ms: None,
        last_synthetic_ms: None,
        signals: PassiveReason::NONE,
        modules: ModuleSet::all(),
        audible_others: std::sync::Arc::default(),
    };
    h.clock.advance(500);
    h.event(SystemEventKind::Suspend);
    h.collector.on_heartbeat(&stale).expect("stale");
    h.skip(60_000);
    h.event(SystemEventKind::Resume); // 65.5 s
    let rows = h.rows();
    assert_eq!(
        rows.iter()
            .map(|r| (r.0, r.1, r.2.as_str()))
            .collect::<Vec<_>>(),
        [(0, 5_000, "active"), (5_500, 65_500, "away")]
    );
}

#[test]
fn end_session_starts_a_final_shutdown_segment() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(5, Some(&w), true);
    h.event(SystemEventKind::EndSession);
    h.event(SystemEventKind::Unlock); // ignored: shutdown is final
    h.ticks(2, Some(&w), true);
    assert_eq!(h.rows(), [row(0, 5, "active", "code.exe", "x"), away(5, 7)]);
    assert_eq!(
        away_reasons(h.collector.store())[1],
        Some("shutdown".into())
    );
}

#[test]
fn repeated_events_change_nothing() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(5, Some(&w), true);
    h.event(SystemEventKind::Unlock); // not locked: no-op
    h.ticks(5, Some(&w), true);
    h.event(SystemEventKind::Lock);
    h.skip(1000);
    h.event(SystemEventKind::Lock);
    h.skip(1000);
    h.event(SystemEventKind::Unlock);
    h.ticks(1, Some(&w), true);
    assert_eq!(
        h.rows(),
        [
            row(0, 10, "active", "code.exe", "x"),
            away(10, 12),
            row(12, 13, "active", "code.exe", "x"),
        ]
    );
}

// ---- SPEC §4.4 case 14: background layers ------------------------------

use tracker_base::model::{AudioSource, SideWindow};

use tracker_browser::protocol::AudibleTab;

/// An audible app; its windows as `(hwnd, monitor, area, title)`. The
/// window in front ([`window`]) is hwnd 1 on monitor 1.
fn source(exe: &str, windows: &[(isize, isize, i64, &str)]) -> AudioSource {
    AudioSource {
        exe_name: exe.into(),
        exe_path: format!(r"C:\Apps\{exe}"),
        description: None,
        focused: false,
        windows: windows
            .iter()
            .map(|&(hwnd, monitor, area, title)| SideWindow {
                hwnd,
                monitor,
                area,
                title: title.into(),
            })
            .collect(),
    }
}

/// Layer, start s, end s, exe, site, title.
type BgRow = (String, i64, i64, String, Option<String>, Option<String>);

fn bg(
    layer: &str,
    (start, end): (i64, i64),
    exe: &str,
    site: Option<&str>,
    title: Option<&str>,
) -> BgRow {
    let own = |s: Option<&str>| s.map(str::to_owned);
    (layer.into(), start, end, exe.into(), own(site), own(title))
}

impl Harness {
    /// Tabs that can be heard, without a visible video.
    fn audible(&mut self, tabs: &[(i64, &str, &str)]) {
        let tabs: Vec<_> = tabs.iter().map(|&t| (t, true, false)).collect();
        self.playing(&tabs);
    }

    /// The tabs that play, each with whether it is audible and whether
    /// its video can be seen.
    fn playing(&mut self, tabs: &[((i64, &str, &str), bool, bool)]) {
        let tabs = tabs
            .iter()
            .map(|&((tab_id, url, title), audible, video)| AudibleTab {
                window_id: 1,
                tab_id,
                url: url.into(),
                title: title.into(),
                audible,
                video,
                genre: None,
            })
            .collect();
        self.browser(BrowserEventKind::Message(ExtMessage::Audible { tabs }));
    }

    fn bg_rows(&mut self) -> Vec<BgRow> {
        self.collector.flush().expect("flush");
        let conn = self.collector.store();
        let bad: i64 = conn
            .query_row(
                "SELECT count(*) FROM segments WHERE layer != 'main' \
                 AND (state != 'passive' OR passive_reason NOT IN (1, 8, 9))",
                [],
                |r| r.get(0),
            )
            .expect("count");
        assert_eq!(
            bad, 0,
            "background is passive, because of its sound or video"
        );
        let mut stmt = conn
            .prepare(
                "SELECT s.layer, s.start_ms, s.end_ms, a.exe_name, si.domain, t.text \
                 FROM segments s JOIN apps a ON a.id = s.app_id \
                 LEFT JOIN sites si ON si.id = s.site_id \
                 LEFT JOIN titles t ON t.id = s.title_id \
                 WHERE s.layer != 'main' ORDER BY s.start_ms, s.layer",
            )
            .expect("prepare");
        stmt.query_map([], |r| {
            Ok((
                r.get(0)?,
                (r.get::<_, i64>(1)? - T0) / 1000,
                (r.get::<_, i64>(2)? - T0) / 1000,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
            ))
        })
        .expect("query")
        .collect::<rusqlite::Result<_>>()
        .expect("rows")
    }
}

#[test]
fn case14_a_video_on_monitor_2_is_bg_watch_and_the_editor_stays_active() {
    let mut h = Harness::with_modules();
    let code = window("code.exe", "x");
    h.others = [source(
        "vlc.exe",
        &[(8, 2, 10, "Playlist"), (9, 2, 50, "Film")],
    )]
    .into();
    h.ticks(25, Some(&code), true); // two flushes in between
    assert_eq!(
        h.bg_rows(),
        [bg("bg_watch", (0, 25), "vlc.exe", None, Some("Film"))],
        "one row, the largest window"
    );
    let main: i64 = h
        .collector
        .store()
        .query_row(
            "SELECT count(*) FROM segments WHERE layer = 'main' AND state = 'active' \
             AND end_ms - start_ms = 25000",
            [],
            |r| r.get(0),
        )
        .expect("main");
    assert_eq!(main, 1);
}

#[test]
fn a_game_beside_the_window_in_front_is_not_recorded() {
    let mut h = Harness::with_modules();
    let conn = h.collector.store();
    let game = repo::upsert_app(conn, "game.exe", None, T0).expect("app");
    repo::set_app_kind(conn, game, Some(AppKind::Game)).expect("kind");
    h.others = [source("game.exe", &[(9, 2, 50, "Game")])].into();
    h.ticks(5, Some(&window("code.exe", "x")), true);
    assert_eq!(h.bg_rows(), []);
}

#[test]
fn sound_without_a_window_on_another_monitor_is_bg_audio() {
    let mut h = Harness::with_modules();
    let code = window("code.exe", "x");
    // Behind the editor, then minimized: the same time goes on.
    h.others = [source("music.exe", &[(9, 1, 50, "Song A")])].into();
    h.ticks(5, Some(&code), true);
    h.others = [source("chat.exe", &[]), source("music.exe", &[])].into();
    h.ticks(5, Some(&code), true);
    let chat = bg("bg_audio", (5, 10), "chat.exe", None, None);
    assert_eq!(
        h.bg_rows(),
        [
            bg("bg_audio", (0, 10), "music.exe", None, None),
            chat.clone()
        ],
        "every source that is heard"
    );
    // Quiet for 3 s: merged. For longer: a new segment.
    h.others = [].into();
    h.ticks(3, Some(&code), true);
    h.others = [source("music.exe", &[])].into();
    h.ticks(2, Some(&code), true);
    h.others = [].into();
    h.ticks(5, Some(&code), true);
    h.others = [source("music.exe", &[])].into();
    h.ticks(2, Some(&code), true);
    assert_eq!(
        h.bg_rows(),
        [
            bg("bg_audio", (0, 15), "music.exe", None, None),
            chat,
            bg("bg_audio", (20, 22), "music.exe", None, None),
        ]
    );
}

#[test]
fn the_app_in_front_is_not_its_own_background() {
    let mut h = Harness::with_modules();
    let mut vlc = source("vlc.exe", &[(1, 1, 50, "Film"), (2, 2, 10, "Playlist")]);
    vlc.focused = true;
    h.others = [vlc].into();
    h.ticks(5, Some(&window("vlc.exe", "Film")), true);
    assert_eq!(h.bg_rows(), []);
}

#[test]
fn background_stops_while_away_and_paused() {
    let mut h = Harness::with_modules();
    let code = window("code.exe", "x");
    h.others = [source("music.exe", &[])].into();
    h.ticks(5, Some(&code), true);
    h.event(SystemEventKind::Lock);
    h.ticks(5, None, false);
    h.event(SystemEventKind::Unlock); // 10 s
    h.ticks(5, Some(&code), true);
    h.pause();
    h.ticks(5, Some(&code), true);
    h.resume(); // 20 s
    h.ticks(5, Some(&code), true);
    assert_eq!(
        h.bg_rows(),
        [
            bg("bg_audio", (0, 5), "music.exe", None, None),
            bg("bg_audio", (10, 15), "music.exe", None, None),
            bg("bg_audio", (20, 25), "music.exe", None, None),
        ]
    );
}

#[test]
fn background_goes_on_while_passive_and_afk() {
    let mut h = Harness::with_modules();
    let code = window("code.exe", "x");
    h.others = [source("music.exe", &[])].into();
    h.tick(Some(&code), true);
    h.ticks(299, Some(&code), false);
    assert_eq!(
        h.bg_rows(),
        [bg("bg_audio", (0, 300), "music.exe", None, None)]
    );
    let afk: i64 = h
        .collector
        .store()
        .query_row(
            "SELECT sum(end_ms - start_ms) FROM segments WHERE state = 'afk'",
            [],
            |r| r.get(0),
        )
        .expect("afk");
    assert_eq!(afk, 300_000, "background sound does not make time passive");
}

const SONG: (i64, &str, &str) = (7, "https://www.youtube.com/watch?v=a", "Song - YouTube");

#[test]
fn a_background_tab_is_bg_audio_with_its_site() {
    let mut h = Harness::with_modules();
    h.hello();
    h.tab("https://github.com/", "GitHub"); // tab 1, in front
    h.audible(&[(1, "https://github.com/", "GitHub"), SONG]);
    let mut src = source("chrome.exe", &[(1, 1, 50, "GitHub - Google Chrome")]);
    src.focused = true;
    h.others = [src].into();
    h.ticks(5, Some(&chrome("GitHub")), true);
    assert_eq!(
        h.bg_rows(),
        [bg(
            "bg_audio",
            (0, 5),
            "chrome.exe",
            Some("youtube.com"),
            Some("Song - YouTube")
        )],
        "not the tab in front"
    );
}

const FILM: (i64, &str, &str) = (8, "https://www.youtube.com/watch?v=b", "Film - YouTube");
const YT_MUSIC: (i64, &str, &str) = (9, "https://music.youtube.com/", "Song | YouTube Music");

/// `(layer, start s, end s)` per stored background row.
fn layers(rows: &[BgRow]) -> Vec<(&str, i64, i64)> {
    rows.iter().map(|r| (r.0.as_str(), r.1, r.2)).collect()
}

/// A harness with Chrome known (it was in front once, at 0 s) and its
/// extension connected.
fn with_chrome() -> Harness {
    let mut h = Harness::with_modules();
    h.hello();
    h.tab("https://github.com/", "GitHub");
    h.tick(Some(&chrome("GitHub")), true);
    h
}

/// Task 5.6.1: a tab is watched while the extension sees its video, on
/// whatever monitor; its sound alone is listening.
#[test]
fn a_tab_is_watched_only_while_its_video_can_be_seen() {
    let mut h = with_chrome();
    let code = window("code.exe", "x");
    // A window on another monitor says nothing for a browser.
    let w = (9, 2, 50, "Film - YouTube - Google Chrome");
    h.others = [source("chrome.exe", &[w])].into();
    h.playing(&[(FILM, true, true)]);
    h.ticks(10, Some(&code), true); // to 11 s
    h.playing(&[(FILM, true, false)]); // covered: 5 s of hold
    h.ticks(10, Some(&code), true);
    let rows = h.bg_rows();
    assert_eq!(layers(&rows), [("bg_watch", 1, 16), ("bg_audio", 16, 21)]);
    assert!(
        rows.iter()
            .all(|r| r.4.as_deref() == Some("youtube.com")
                && r.5.as_deref() == Some("Film - YouTube"))
    );
}

#[test]
fn a_silent_video_that_can_be_seen_is_watched() {
    // No app is audible at all.
    let mut h = with_chrome();
    h.playing(&[(FILM, false, true)]);
    h.ticks(5, Some(&window("code.exe", "x")), true);
    assert_eq!(layers(&h.bg_rows()), [("bg_watch", 1, 6)]);
    // What is heard goes before it.
    h.playing(&[(FILM, false, true), (SONG, true, true)]);
    h.ticks(5, Some(&window("code.exe", "x")), true);
    let rows = h.bg_rows();
    assert_eq!(rows[1].5.as_deref(), Some("Song - YouTube"));
}

#[test]
fn watching_and_listening_at_once_are_one_source_each() {
    let mut h = with_chrome();
    h.playing(&[(FILM, true, true), (SONG, true, false)]);
    h.ticks(5, Some(&window("code.exe", "x")), true);
    assert_eq!(
        layers(&h.bg_rows()),
        [("bg_audio", 1, 6), ("bg_watch", 1, 6)]
    );
}

/// Task 5.6.1: music apps and sites are listening, also in full view.
/// The finished part of the background waits for the next write with the
/// `main` segments, but is no used time (AUDIT R11).
#[test]
fn a_change_in_the_background_adds_no_live_time() {
    let mut h = with_chrome();
    let code = window("code.exe", "a.rs");
    let one = [(5, "https://a.example/1", "One")];
    let two = [(5, "https://a.example/2", "Two")];
    h.audible(&one);
    for n in 0..60 {
        h.audible(if n % 14 < 7 { &one } else { &two });
        h.tick(Some(&code), true);
        let live = h.collector.live_snapshot();
        let shown: i64 = live.pieces.iter().map(|p| p.end_ms - p.start_ms).sum();
        assert_eq!(shown, live.now_ms - live.settled_ms, "tick {n}");
        let main = live.pieces.iter().all(|p| p.key.layer == Layer::Main);
        assert!(main, "tick {n}: {:?}", live.pieces);
    }
    h.collector.flush().expect("flush");
    assert!(h.bg_rows().len() > 5, "the background did change");
}

#[test]
fn music_players_are_never_watched() {
    let code = window("code.exe", "x");
    for exe in ["spotify.exe", "foobar2000.exe", "aimp.exe"] {
        let mut h = Harness::with_modules();
        h.others = [source(exe, &[(9, 2, 50, "Song")])].into();
        h.ticks(5, Some(&code), true);
        assert_eq!(h.bg_rows(), [bg("bg_audio", (0, 5), exe, None, None)]);
    }
    let mut h = with_chrome();
    h.playing(&[(YT_MUSIC, true, true)]);
    h.ticks(5, Some(&code), true);
    h.playing(&[(YT_MUSIC, false, true)]); // muted: nothing to hear
    h.ticks(5, Some(&code), true);
    assert_eq!(layers(&h.bg_rows()), [("bg_audio", 1, 6)]);
}

/// Task 5.6.1: neither the pending time of the app in front nor AFK or
/// passive interrupt the background, also at the 30 s threshold.
#[test]
fn background_goes_on_while_pending_and_after_the_threshold() {
    for audio in [false, true] {
        let mut h = with_chrome();
        repo::set_app_idle(h.collector.store(), AppId(1), Some(30), None).expect("threshold");
        h.reconfigure();
        h.audio = audio;
        h.others = [source("spotify.exe", &[(9, 2, 50, "Song")])].into();
        h.playing(&[(FILM, true, !audio)]);
        let front = window("chrome.exe", "Other");
        h.tick(Some(&front), true);
        for s in 2..=120 {
            h.tick(Some(&front), false);
            // Every second counts, also before it is stored.
            let live = h.collector.live_snapshot();
            let (from, to) = (T0 + 1000, T0 + (s + 1) * 1000);
            let stored = tracker_stats::stats_background(
                h.collector.store(),
                tracker_stats::TimeRange {
                    from_ms: from,
                    to_ms: live.settled_ms.max(from),
                },
            )
            .expect("stats");
            let sum = |v: &[(i64, i64)]| v.iter().map(|(a, b)| b - a).sum::<i64>();
            assert_eq!(stored.audio_ms + sum(&live.bg_audio), to - from, "{s} s");
            let watch = stored.watch_ms + sum(&live.bg_watch);
            assert_eq!(watch, if audio { 0 } else { to - from }, "{s} s");
        }
        // Heard without a video, the tab is a second source of the layer.
        let audio_s: i64 = h
            .bg_rows()
            .iter()
            .filter(|r| r.0 == "bg_audio")
            .map(|r| r.2 - r.1)
            .sum();
        assert_eq!(audio_s, if audio { 240 } else { 120 });
        let state: String = h
            .collector
            .store()
            .query_row(
                "SELECT state FROM segments WHERE layer = 'main' ORDER BY end_ms DESC",
                [],
                |r| r.get(0),
            )
            .expect("state");
        assert_eq!(state, if audio { "passive" } else { "afk" });
    }
}

/// Idle in another app while a video can be seen: it is watched, and the
/// app in front is AFK (owner, Dec 27).
#[test]
fn a_video_beside_is_watched_and_leaves_idle_time_afk() {
    let mut h = with_chrome();
    let code = window("code.exe", "x");
    h.video(true);
    h.playing(&[(FILM, true, true)]);
    h.tick(Some(&code), true); // the last input, at 1 s
    h.ticks(170, Some(&code), false);
    let state = |h: &Harness| h.collector.main.open().map(|s| s.key.state);
    assert_eq!(state(&h), Some(State::Active), "pending until 180 s");
    h.ticks(30, Some(&code), false);
    assert_eq!(state(&h), Some(State::Afk));
    assert_eq!(layers(&h.bg_rows()), [("bg_watch", 1, 202)]);
}

#[test]
fn with_an_extension_unreported_browser_sound_is_not_recorded() {
    // E.g. an incognito window: neither its sound nor its title.
    let code = window("code.exe", "x");
    let w = (9, 2, 50, "Secret - Google Chrome");
    let mut h = Harness::with_modules();
    h.hello();
    h.others = [source("chrome.exe", &[w])].into();
    h.ticks(5, Some(&code), true);
    assert_eq!(h.bg_rows(), []);
    // No extension: nothing says whether a video plays, so it is sound.
    h.browser(BrowserEventKind::Disconnected);
    h.ticks(5, Some(&code), true);
    assert_eq!(
        h.bg_rows(),
        [bg("bg_audio", (5, 10), "chrome.exe", None, None)]
    );
}

/// Without any module the engine records apps and other windows' titles, but
/// nothing a module would have to confirm or choose.
#[test]
fn without_stages_there_are_no_sites_and_no_background() {
    let mut h = Harness::new();
    h.others = [source("vlc.exe", &[(9, 2, 50, "Film")])].into();
    h.hello();
    h.tab("https://github.com/", "GitHub");
    h.video(true);
    h.ticks(10, Some(&chrome("GitHub")), true);
    h.ticks(190, Some(&window("code.exe", "a.rs")), false);
    assert!(h.bg_rows().is_empty());
    assert_eq!(
        h.rows(),
        [
            (0, 9000, "active".into(), Some("chrome.exe".into()), None),
            (9000, 10_000, "afk".into(), Some("chrome.exe".into()), None),
            row(10, 200, "afk", "code.exe", "a.rs"),
        ]
    );
}

// ---- SPEC §4.4 case 15 ------------------------------------------------

mod invariant {
    use proptest::prelude::*;

    use super::*;

    /// One scripted step of a random run.
    #[derive(Debug, Clone)]
    enum Op {
        /// `n` heartbeats on window `w` (0: no window), with or without input.
        Ticks {
            n: usize,
            w: usize,
            input: bool,
        },
        /// Input between ticks, `ms` before now (may predate earlier ticks).
        InputAt {
            ms: u64,
        },
        /// No heartbeats for `ms` (sleep, hung sampler).
        Skip {
            ms: u64,
        },
        /// Sub-second advance, so events land between ticks.
        Nudge {
            ms: u64,
        },
        /// The wall clock moves by `ms` (an NTP nudge or a real jump).
        Jump {
            ms: i64,
        },
        Event(SystemEventKind),
        /// The passive signals from here on.
        Signals {
            audio: bool,
            mic: bool,
        },
        Flush,
    }

    fn event_kind() -> impl Strategy<Value = SystemEventKind> {
        prop_oneof![
            4 => Just(SystemEventKind::Lock),
            4 => Just(SystemEventKind::Unlock),
            3 => Just(SystemEventKind::Suspend),
            3 => Just(SystemEventKind::Resume),
            2 => Just(SystemEventKind::Disconnect),
            2 => Just(SystemEventKind::Connect),
            1 => Just(SystemEventKind::EndSession),
        ]
    }

    fn op() -> impl Strategy<Value = Op> {
        prop_oneof![
            // Short runs switch windows often; long idle runs cross the
            // AFK threshold and trigger the retroactive rewrite.
            10 => (1..15usize, 0..4usize, any::<bool>())
                .prop_map(|(n, w, input)| Op::Ticks { n, w, input }),
            3 => (100..260usize, 0..4usize)
                .prop_map(|(n, w)| Op::Ticks { n, w, input: false }),
            2 => (0..300_000u64).prop_map(|ms| Op::InputAt { ms }),
            3 => prop_oneof![0..5_000u64, 5_000..200_000u64].prop_map(|ms| Op::Skip { ms }),
            3 => (1..1000u64).prop_map(|ms| Op::Nudge { ms }),
            2 => prop_oneof![-4_000..4_000i64, -600_000..600_000i64]
                .prop_map(|ms| Op::Jump { ms }),
            5 => event_kind().prop_map(Op::Event),
            2 => any::<(bool, bool)>().prop_map(|(audio, mic)| Op::Signals { audio, mic }),
            1 => Just(Op::Flush),
        ]
    }

    /// `(start, end)` of every stored segment of `layer`, by start.
    fn spans(conn: &Connection, layer: Layer) -> Vec<(i64, i64)> {
        let mut stmt = conn
            .prepare(
                "SELECT start_ms, end_ms FROM segments WHERE layer = ?1 \
                 ORDER BY start_ms, end_ms",
            )
            .expect("prepare");
        stmt.query_map([layer.as_str()], |r| Ok((r.get(0)?, r.get(1)?)))
            .expect("query")
            .collect::<rusqlite::Result<_>>()
            .expect("rows")
    }

    /// Runs the script; with `background`, all modules are on, a player is
    /// heard on another monitor and one without a window. Without it the
    /// engine runs alone.
    fn run(ops: &[Op], background: bool) -> Harness {
        let windows = [
            None,
            Some(window("code.exe", "a.rs - Code")),
            Some(window("code.exe", "b.rs - Code")),
            Some(window("aion2.exe", "Game")),
        ];
        let mut h = if background {
            Harness::with_modules()
        } else {
            Harness::new()
        };
        if background {
            h.others = [
                source("vlc.exe", &[(9, 2, 50, "Film")]),
                source("music.exe", &[]),
            ]
            .into();
        }
        for op in ops {
            match *op {
                Op::Ticks { n, w, input } => h.ticks(n, windows[w].as_ref(), input),
                Op::InputAt { ms } => {
                    h.last_input_ms = h.clock.now_ms() - i64::try_from(ms).expect("ms");
                }
                Op::Skip { ms } | Op::Nudge { ms } => h.skip(ms),
                Op::Jump { ms } => h.clock.jump_wall(ms),
                Op::Event(kind) => h.event(kind),
                Op::Signals { audio, mic } => (h.audio, h.mic) = (audio, mic),
                Op::Flush => h.collector.flush().expect("flush"),
            }
        }
        h.collector.flush().expect("flush");
        h
    }

    fn check_no_overlap(spans: &[(i64, i64)]) -> Result<(), TestCaseError> {
        for &(start, end) in spans {
            prop_assert!(end >= start, "negative duration {start}..{end}: {spans:?}");
        }
        let timed: Vec<_> = spans.iter().filter(|s| s.1 > s.0).collect();
        for p in timed.windows(2) {
            prop_assert!(
                p[0].1 <= p[1].0,
                "overlap {:?} / {:?}: {spans:?}",
                p[0],
                p[1]
            );
        }
        Ok(())
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(1000))]

        /// SPEC §4.4 case 15: after any sequence of heartbeats, events,
        /// gaps and clock jumps, every stored `main` segment has
        /// `end ≥ start` and no two share any time. An empty segment
        /// (`start == end`, e.g. a lock and unlock in the same ms) holds
        /// no time, so it cannot overlap.
        #[test]
        fn case15_main_segments_never_overlap(ops in prop::collection::vec(op(), 1..40)) {
            let h = run(&ops, false);
            check_no_overlap(&spans(h.collector.store(), Layer::Main))?;
        }

        /// Case 14 for any sequence: the background changes nothing in
        /// `main`, and neither background layer overlaps itself.
        #[test]
        fn case14_background_never_alters_main(ops in prop::collection::vec(op(), 1..40)) {
            let quiet = run(&ops, false);
            let loud = run(&ops, true);
            prop_assert_eq!(
                spans(quiet.collector.store(), Layer::Main),
                spans(loud.collector.store(), Layer::Main)
            );
            for layer in [Layer::BgWatch, Layer::BgAudio] {
                check_no_overlap(&spans(loud.collector.store(), layer))?;
            }
        }
    }
}

// ---- Live snapshot (task 3.5.1) ----

/// Live time per (state, pending) in seconds.
fn live_secs(snap: &LiveSnapshot) -> Vec<(State, bool, i64)> {
    snap.pieces
        .iter()
        .map(|p| (p.key.state, p.pending, (p.end_ms - p.start_ms) / 1000))
        .collect()
}

/// Stored `main` time per state before `until`, in seconds.
fn stored_secs(conn: &Connection, until: i64) -> tracker_stats::Summary {
    tracker_stats::stats_summary(
        conn,
        tracker_stats::TimeRange {
            from_ms: T0 - 3_600_000,
            to_ms: until,
        },
    )
    .expect("summary")
}

#[test]
fn live_snapshot_covers_unwritten_time_from_the_settled_point() {
    let mut h = Harness::new();
    let code = window("code.exe", "a.rs");
    h.ticks(5, Some(&code), true);
    let snap = h.collector.live_snapshot();
    // Nothing written yet: everything is live.
    assert_eq!(snap.settled_ms, T0);
    assert_eq!(snap.now_ms, T0 + 5000);
    assert_eq!(live_secs(&snap), [(State::Active, false, 5)]);
    assert_eq!(snap.pending_since_ms, None);
    let cur = snap.current.expect("current");
    assert_eq!(cur.since_ms, T0);

    // The periodic flush (10 s) settles the written time.
    h.ticks(7, Some(&code), true);
    let snap = h.collector.live_snapshot();
    assert_eq!(snap.settled_ms, T0 + 11_000);
    assert_eq!(live_secs(&snap), [(State::Active, false, 1)]);
    // A title change is the same focus: `since` stays.
    h.ticks(2, Some(&window("code.exe", "b.rs")), true);
    let snap = h.collector.live_snapshot();
    assert_eq!(snap.current.expect("current").since_ms, T0);
    assert_eq!(
        live_secs(&snap),
        [(State::Active, false, 1), (State::Active, false, 2)]
    );
}

#[test]
fn short_pending_time_counts_as_active_long_pending_is_shown() {
    let mut h = Harness::new();
    let code = window("code.exe", "a.rs");
    h.ticks(20, Some(&code), true);
    h.ticks(5, Some(&code), false);
    let snap = h.collector.live_snapshot();
    assert_eq!(
        snap.pending_since_ms, None,
        "5 s without input is not shown"
    );
    assert!(snap.pieces.iter().all(|p| !p.pending));

    h.ticks(10, Some(&code), false);
    let snap = h.collector.live_snapshot();
    // Last input at 19 s: pending from 19 s (the run containing the input
    // keeps its part after it), shown once it is 10 s long.
    let since = snap.pending_since_ms.expect("pending shown");
    assert_eq!(since, T0 + 19_000);
    assert_eq!(
        snap.settled_ms, since,
        "settled moves back to the pending start"
    );
    let pending: i64 = snap
        .pieces
        .iter()
        .filter(|p| p.pending)
        .map(|p| p.end_ms - p.start_ms)
        .sum();
    assert_eq!(pending, snap.now_ms - since);
    assert!(
        snap.pieces
            .iter()
            .all(|p| p.pending && p.key.state == State::Active)
    );

    // Input confirms it: no pending, settled back at the written end.
    h.tick(Some(&code), true);
    let snap = h.collector.live_snapshot();
    assert_eq!(snap.pending_since_ms, None);
    assert!(snap.pieces.iter().all(|p| !p.pending));
    assert!(snap.settled_ms > since);
}

/// The UI adds live time to the stats queried up to `settled_ms`. At
/// every tick that sum must equal all recorded time, with no time counted
/// twice or lost across flushes, the AFK rewrite and a lock.
#[test]
fn stored_before_settled_plus_live_is_all_recorded_time() {
    let mut h = Harness::new();
    let code = window("code.exe", "a.rs");
    let vlc = window("vlc.exe", "film");
    let check = |h: &mut Harness, label: &str| {
        let snap = h.collector.live_snapshot();
        let db = stored_secs(h.collector.store(), snap.settled_ms);
        let live: i64 = snap.pieces.iter().map(|p| p.end_ms - p.start_ms).sum();
        let stored = db.active_ms + db.passive_ms + db.afk_ms + db.away_ms + db.desktop_ms;
        assert_eq!(stored + live, snap.now_ms - T0, "{label}");
        for w in snap.pieces.windows(2) {
            assert!(w[0].end_ms <= w[1].start_ms, "{label}: pieces overlap");
        }
        assert!(
            snap.pieces.iter().all(|p| p.start_ms >= snap.settled_ms),
            "{label}"
        );
        snap
    };
    for i in 0..30 {
        h.tick(Some(&code), true);
        check(&mut h, &format!("active {i}"));
    }
    h.tick(Some(&vlc), true);
    let mut afk_seen = false;
    for i in 0..200 {
        h.tick(Some(&vlc), false);
        let snap = check(&mut h, &format!("idle {i}"));
        afk_seen |= snap.pieces.iter().any(|p| p.key.state == State::Afk);
    }
    assert!(afk_seen, "the crossing turned the idle time into AFK");
    h.event(SystemEventKind::Lock);
    for i in 0..20 {
        h.tick(Some(&vlc), false);
        check(&mut h, &format!("locked {i}"));
    }
    h.event(SystemEventKind::Unlock);
    for i in 0..15 {
        h.tick(Some(&code), true);
        check(&mut h, &format!("back {i}"));
    }
    // After a flush the database alone holds it all.
    h.collector.flush().expect("flush");
    let snap = h.collector.live_snapshot();
    assert!(snap.pieces.is_empty());
    let db = stored_secs(h.collector.store(), snap.settled_ms);
    let total = db.active_ms + db.passive_ms + db.afk_ms + db.away_ms + db.desktop_ms;
    assert_eq!(total, snap.now_ms - T0);
    assert!(db.afk_ms > 0 && db.away_ms > 0);
}

/// What the dashboard shows live (task 3.5.4): stored time up to the
/// settled point plus the live overlay. Returns (used, sum of the state
/// parts, sum of the three blocks, all recorded time incl. away/desktop).
fn shown_totals(h: &Harness) -> (i64, i64, i64, i64) {
    use tracker_stats::{TimeRange, live_overlay, stats_blocks, stats_summary};
    let tz = TimeZone::UTC;
    let snap = h.collector.live_snapshot();
    let conn = h.collector.store();
    let cut = TimeRange {
        from_ms: T0 - 3_600_000,
        to_ms: snap.settled_ms,
    };
    let s = stats_summary(conn, cut).expect("summary");
    let b = stats_blocks(conn, cut).expect("blocks");
    let o = live_overlay(conn, &tz, 4, &snap).expect("overlay");
    let mut parts = s.active_ms + s.passive_ms + s.afk_ms;
    let mut blocks = b.browser.used_ms() + b.games.used_ms() + b.apps.used_ms();
    let mut all = parts + s.away_ms + s.desktop_ms;
    for d in &o.days {
        let l = &d.summary;
        parts += l.active_ms + l.passive_ms + l.afk_ms + l.pending_ms;
        all += l.active_ms + l.passive_ms + l.afk_ms + l.pending_ms + l.away_ms + l.desktop_ms;
        for bl in [&d.blocks.browser, &d.blocks.games, &d.blocks.apps] {
            blocks += bl.active_ms + bl.passive_ms + bl.afk_ms + bl.pending_ms;
        }
    }
    // Used is defined once (SPEC §8): the UI shows the parts' sum.
    let used = parts;
    (used, parts, blocks, all - (snap.now_ms - T0))
}

#[test]
fn live_used_time_adds_up_every_second_across_blocks() {
    let mut h = Harness::new();
    let rust = window("rustrover64.exe", "main.rs");
    let chrome = window("chrome.exe", "Docs");
    let aion = window("aion2.exe", "AION2");
    let mut prev_used = 0;
    let mut steps = 0;
    let mut run = |h: &mut Harness, w: &WindowInfo, input: bool, n: usize, label: &str| {
        for i in 0..n {
            h.tick(Some(w), input);
            let (used, parts, blocks, lost) = shown_totals(h);
            assert_eq!(used, parts, "{label} {i}: used = active + passive + AFK");
            assert_eq!(used, blocks, "{label} {i}: used = sum of the blocks");
            assert_eq!(lost, 0, "{label} {i}: nothing counted twice or dropped");
            let delta = used - prev_used;
            assert!(
                (0..=1000).contains(&delta),
                "{label} {i}: used jumped by {delta} ms"
            );
            prev_used = used;
            steps += 1;
        }
    };
    run(&mut h, &rust, true, 15, "rustrover");
    run(&mut h, &chrome, true, 15, "chrome");
    run(&mut h, &aion, true, 15, "aion");
    run(&mut h, &aion, false, 200, "aion idle"); // crosses into AFK
    h.event(SystemEventKind::Lock);
    run(&mut h, &aion, false, 20, "locked");
    h.event(SystemEventKind::Unlock);
    run(&mut h, &chrome, true, 15, "chrome again");
    run(&mut h, &rust, true, 15, "rustrover again");
    assert_eq!(steps, 295);

    h.collector.flush().expect("flush");
    let all = tracker_stats::TimeRange {
        from_ms: T0,
        to_ms: T0 + 3_600_000,
    };
    let b = tracker_stats::stats_blocks(h.collector.store(), all).expect("blocks");
    assert_eq!(b.apps.used_ms(), 30_000);
    assert_eq!(b.browser.used_ms(), 30_000);
    assert!(b.games.afk_ms > 0 && b.games.active_ms > 0);
}

// ---- Pause (SPEC §6.6, task 3.7) -------------------------------------

impl<S: SegmentStore> Harness<S> {
    fn pause(&mut self) {
        let (ts, mono) = (self.clock.now_ms(), self.clock.mono_ms());
        self.collector.on_pause(ts, mono).expect("pause");
    }

    fn resume(&mut self) {
        let (ts, mono) = (self.clock.now_ms(), self.clock.mono_ms());
        self.collector.on_resume(ts, mono).expect("resume");
    }
}

#[test]
fn a_15_min_pause_stores_nothing_and_tracking_resumes() {
    let mut h = Harness::new();
    let code = window("code.exe", "main.rs");
    h.ticks(10, Some(&code), true);
    h.pause(); // 10 s
    // The pause is written at once, not at the next periodic flush.
    assert_eq!(
        stored_rows(h.collector.store()),
        [row(0, 10, "active", "code.exe", "main.rs")]
    );
    h.ticks(900, Some(&code), true); // dropped
    h.resume(); // 910 s
    h.ticks(5, Some(&code), true);
    assert_eq!(
        h.rows(),
        [
            row(0, 10, "active", "code.exe", "main.rs"),
            row(910, 915, "active", "code.exe", "main.rs"),
        ],
        "no segments and no away/unknown while paused"
    );
}

#[test]
fn pausing_or_resuming_twice_changes_nothing() {
    let mut h = Harness::new();
    let code = window("code.exe", "main.rs");
    h.ticks(5, Some(&code), true);
    h.pause();
    h.skip(5000);
    h.pause();
    assert!(h.collector.presence.is_paused());
    h.resume();
    h.resume();
    assert!(!h.collector.presence.is_paused());
    h.ticks(2, Some(&code), true);
    assert_eq!(
        h.rows(),
        [
            row(0, 5, "active", "code.exe", "main.rs"),
            row(10, 12, "active", "code.exe", "main.rs"),
        ]
    );
}

#[test]
fn idle_time_before_a_pause_stays_active_and_resume_counts_as_input() {
    let mut h = Harness::new();
    let code = window("code.exe", "main.rs");
    h.tick(Some(&code), true);
    h.ticks(99, Some(&code), false); // pending, under the AFK threshold
    h.pause(); // 100 s
    h.skip(600_000);
    h.resume(); // 700 s, last real input at 0 s
    h.ticks(10, Some(&code), false);
    assert_eq!(
        h.rows(),
        [
            row(0, 100, "active", "code.exe", "main.rs"),
            row(700, 710, "active", "code.exe", "main.rs"),
        ]
    );
}

#[test]
fn locking_while_paused_is_away_only_after_resume() {
    let mut h = Harness::new();
    let code = window("code.exe", "main.rs");
    h.ticks(10, Some(&code), true);
    h.pause(); // 10 s
    h.skip(5000);
    h.event(SystemEventKind::Lock); // 15 s: not stored
    h.skip(5000);
    h.resume(); // 20 s: still locked
    h.ticks(5, None, false);
    h.event(SystemEventKind::Unlock); // 25 s
    h.ticks(2, Some(&code), true);
    assert_eq!(
        h.rows(),
        [
            row(0, 10, "active", "code.exe", "main.rs"),
            away(20, 25),
            row(25, 27, "active", "code.exe", "main.rs"),
        ]
    );
}

#[test]
fn heartbeats_sampled_before_the_pause_are_dropped() {
    let mut h = Harness::new();
    let code = window("code.exe", "main.rs");
    h.ticks(3, Some(&code), true);
    // The sampler took this one just before the pause; it arrives after.
    let late = Heartbeat {
        ts_ms: h.clock.now_ms(),
        mono_ms: h.clock.mono_ms(),
        window: Some(code.clone()),
        last_input_ms: h.clock.now_ms(),
        last_gamepad_ms: None,
        last_synthetic_ms: None,
        signals: PassiveReason::NONE,
        modules: ModuleSet::all(),
        audible_others: std::sync::Arc::default(),
    };
    h.clock.advance(1);
    h.pause();
    h.collector.on_heartbeat(&late).expect("late heartbeat");
    assert_eq!(h.rows(), [row(0, 3, "active", "code.exe", "main.rs")]);
    assert!(
        h.collector.live_snapshot().current.is_none(),
        "nothing in front"
    );
}

// ---- Display names (task 3.7.1) --------------------------------------

fn display_name(conn: &Connection, exe: &str) -> Option<String> {
    conn.query_row(
        "SELECT display_name FROM apps WHERE exe_name = ?1",
        [exe],
        |r| r.get(0),
    )
    .expect("app")
}

#[test]
fn file_description_becomes_the_display_name_once() {
    let mut h = Harness::new();
    let mut code = window("code.exe", "main.rs");
    code.description = Some("Visual Studio Code".into());
    h.ticks(2, Some(&code), true);
    assert_eq!(
        display_name(h.collector.store(), "code.exe").as_deref(),
        Some("Visual Studio Code")
    );
    // A name set by hand (or an earlier one) is kept.
    h.collector
        .store()
        .execute(
            "UPDATE apps SET display_name = 'Code' WHERE exe_name = 'code.exe'",
            [],
        )
        .expect("override");
    let mut other = window("code.exe", "lib.rs");
    other.description = Some("Something Else".into());
    h.ticks(2, Some(&other), true);
    assert_eq!(
        display_name(h.collector.store(), "code.exe").as_deref(),
        Some("Code")
    );
    // No description: stays unset (the exe name is shown).
    h.ticks(1, Some(&window("tool.exe", "x")), true);
    assert_eq!(display_name(h.collector.store(), "tool.exe"), None);
}

// --- Browser tabs (SPEC §7.4, tasks 4.5 / 4.5.1) ---

use tracker_browser::hub::BrowserEventKind;
use tracker_browser::protocol::ExtMessage;

/// (start s, end s, site, url, title, private) of each stored segment.
type WebRow = (
    i64,
    i64,
    Option<String>,
    Option<String>,
    Option<String>,
    bool,
);

impl Harness {
    fn browser(&mut self, kind: BrowserEventKind) {
        let ev = BrowserEvent {
            conn: 1,
            received_ms: self.clock.now_ms(),
            kind,
        };
        self.tabs.on_event(&ev);
    }

    fn hello(&mut self) {
        self.browser(BrowserEventKind::Connected);
        self.browser(BrowserEventKind::Message(ExtMessage::Hello {
            browser: "chrome".into(),
            ext_version: "0.4.0".into(),
            incognito_allowed: None,
        }));
    }

    fn tab(&mut self, url: &str, title: &str) {
        self.browser(BrowserEventKind::Message(ExtMessage::Tab {
            ts: 0,
            window_id: 1,
            tab_id: 1,
            url: url.into(),
            title: title.into(),
            audible: false,
            genre: None,
        }));
    }

    /// The video of the tab in front starts or stops, as the extension says
    /// it: the profile's flag, and the tab in its list.
    fn front_video(&mut self, url: &str, title: &str, playing: bool) {
        self.video(playing);
        let tabs: &[_] = if playing {
            &[((1, url, title), false, true)]
        } else {
            &[]
        };
        self.playing(tabs);
    }

    fn web_rows(&mut self) -> Vec<WebRow> {
        self.collector.flush().expect("flush");
        let conn = self.collector.store();
        let mut stmt = conn
            .prepare(
                "SELECT s.start_ms, s.end_ms, si.domain, u.url, t.text, s.private \
                 FROM segments s LEFT JOIN sites si ON si.id = s.site_id \
                 LEFT JOIN urls u ON u.id = s.url_id LEFT JOIN titles t ON t.id = s.title_id \
                 ORDER BY s.start_ms",
            )
            .expect("prepare");
        stmt.query_map([], |r| {
            Ok((
                (r.get::<_, i64>(0)? - T0) / 1000,
                (r.get::<_, i64>(1)? - T0) / 1000,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
            ))
        })
        .expect("query")
        .collect::<std::result::Result<_, _>>()
        .expect("rows")
    }
}

fn chrome(title: &str) -> WindowInfo {
    window("chrome.exe", &format!("{title} - Google Chrome"))
}

fn web(start: i64, end: i64, site: &str, url: &str, title: &str) -> WebRow {
    (
        start,
        end,
        Some(site.into()),
        Some(url.into()),
        Some(title.into()),
        false,
    )
}

#[test]
fn switching_tabs_stores_separate_segments_with_sites() {
    let mut h = Harness::with_modules();
    h.hello();
    h.tab("https://www.youtube.com/watch?v=a&t=5", "Song - YouTube");
    h.ticks(3, Some(&chrome("Song - YouTube")), true);
    h.tab("https://github.com/rust-lang/rust", "rust-lang/rust");
    h.ticks(2, Some(&chrome("rust-lang/rust")), true);
    assert_eq!(
        h.web_rows(),
        vec![
            web(
                0,
                3,
                "youtube.com",
                "https://youtube.com/watch?v=a",
                "Song - YouTube"
            ),
            web(
                3,
                5,
                "github.com",
                "https://github.com/rust-lang/rust",
                "rust-lang/rust"
            ),
        ]
    );
}

#[test]
fn a_late_genre_keeps_the_segment_and_is_resolved_again() {
    let mut h = Harness::with_modules();
    h.hello();
    let url = "https://www.youtube.com/watch?v=a";
    h.tab(url, "Song - YouTube");
    h.ticks(3, Some(&chrome("Song - YouTube")), true);
    h.collector.flush().expect("flush");
    // As the categories module leaves it: resolved without a genre.
    h.collector
        .store()
        .execute_batch(
            "INSERT INTO activity_categories (activity_id, productivity) \
                 SELECT id, 2 FROM activities;",
        )
        .expect("resolved");
    h.browser(BrowserEventKind::Message(ExtMessage::Tab {
        ts: 0,
        window_id: 1,
        tab_id: 1,
        url: url.into(),
        title: "Song - YouTube".into(),
        audible: false,
        genre: Some("Music".into()),
    }));
    h.ticks(2, Some(&chrome("Song - YouTube")), true);
    assert_eq!(h.web_rows().len(), 1, "the segment is not split");
    let (genre, resolved): (String, i64) = h
        .collector
        .store()
        .query_row(
            "SELECT (SELECT g.name FROM urls u JOIN genres g ON g.id = u.genre_id), \
                    (SELECT count(*) FROM activity_categories)",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .expect("genre");
    assert_eq!((genre.as_str(), resolved), ("Music", 0));
}

#[test]
fn two_videos_in_one_tab_are_two_urls() {
    let mut h = Harness::with_modules();
    h.hello();
    h.tab("https://www.youtube.com/watch?v=one&si=x", "One - YouTube");
    h.ticks(2, Some(&chrome("One - YouTube")), true);
    h.tab("https://www.youtube.com/watch?v=two&t=30s", "Two - YouTube");
    h.ticks(2, Some(&chrome("Two - YouTube")), true);
    let rows = h.web_rows();
    assert_eq!(rows.len(), 2);
    assert_eq!(
        rows[0].3.as_deref(),
        Some("https://youtube.com/watch?v=one")
    );
    assert_eq!(
        rows[1].3.as_deref(),
        Some("https://youtube.com/watch?v=two")
    );
    let urls: i64 = h
        .collector
        .store()
        .query_row("SELECT COUNT(*) FROM urls", [], |r| r.get(0))
        .expect("count");
    assert_eq!(urls, 2);
}

/// Every text in `titles`: what no privacy rule can take back.
fn titles(h: &Harness) -> Vec<String> {
    h.collector
        .store()
        .prepare("SELECT text FROM titles ORDER BY id")
        .expect("prepare")
        .query_map([], |r| r.get(0))
        .expect("query")
        .collect::<std::result::Result<_, _>>()
        .expect("rows")
}

/// Task R.0.2: without an extension nothing says whether the window is
/// incognito, so no browser title is stored; other apps keep theirs.
#[test]
fn without_an_extension_no_browser_title_is_stored() {
    let mut h = Harness::new();
    h.ticks(2, Some(&chrome("Some page")), true);
    h.ticks(1, Some(&window("code.exe", "main.rs")), true);
    let rows = h.web_rows();
    assert_eq!(rows[0], (0, 2, None, None, None, false));
    assert_eq!(titles(&h), ["main.rs"]);
}

/// Task R.0.2: an incognito window in front before its report arrives.
#[test]
fn a_late_incognito_report_leaks_no_title() {
    let mut h = Harness::with_modules();
    h.hello();
    // Connected, no tab reported yet.
    h.ticks(1, Some(&chrome("Secret")), true);
    h.tab("https://a.example/", "A");
    h.ticks(5, Some(&chrome("A")), true);
    // The last report is 5 s old and of another window.
    h.ticks(2, Some(&chrome("Secret")), true);
    h.browser(BrowserEventKind::Message(ExtMessage::Incognito { ts: 0 }));
    h.ticks(2, Some(&chrome("Secret")), true);
    // The extension is reloaded while the window stays in front.
    h.browser(BrowserEventKind::Disconnected);
    h.ticks(2, Some(&chrome("Secret")), true);
    assert_eq!(
        h.web_rows(),
        vec![
            (0, 1, None, None, None, false),
            web(1, 6, "a.example", "https://a.example/", "A"),
            (6, 8, None, None, None, false),
            (8, 10, None, None, None, true),
            (10, 12, None, None, None, false),
        ]
    );
    assert_eq!(
        titles(&h),
        ["A"],
        "the incognito title never reaches the DB"
    );
}

#[test]
fn stale_tab_data_stores_no_window_title() {
    let mut h = Harness::with_modules();
    h.hello();
    h.tab("https://a.example/", "A");
    // A different window title, and the tab data is 2 s old by the 3rd tick.
    h.ticks(3, Some(&chrome("Other")), true);
    let rows = h.web_rows();
    assert_eq!(rows[0].2.as_deref(), Some("a.example"));
    assert_eq!(rows.last().and_then(|r| r.2.clone()), None);
    assert_eq!(rows.last().and_then(|r| r.4.clone()), None);
    assert_eq!(titles(&h), ["A"]);
}

#[test]
fn private_browsing_stores_no_title_or_url() {
    let mut h = Harness::with_modules();
    h.hello();
    h.tab("https://a.example/", "A");
    h.browser(BrowserEventKind::Message(ExtMessage::Incognito { ts: 0 }));
    h.ticks(2, Some(&chrome("Secret page")), true);
    assert_eq!(h.web_rows(), vec![(0, 2, None, None, None, true)]);
    let titles: i64 = h
        .collector
        .store()
        .query_row("SELECT COUNT(*) FROM titles", [], |r| r.get(0))
        .expect("count");
    assert_eq!(titles, 0, "the incognito window title never reaches the DB");
}

/// Task 4.9.1: Chrome's own dialogs (folder picker, Save as, print)
/// take the focus, so the extension sends `focus_none`; they are "No
/// site data" without a title, not private time.
#[test]
fn browser_dialogs_are_not_private_time() {
    let mut h = Harness::with_modules();
    h.hello();
    h.tab("https://a.example/", "A");
    h.browser(BrowserEventKind::Message(ExtMessage::Incognito { ts: 0 }));
    let dialog = WindowInfo {
        chromium_frame: false,
        ..window("chrome.exe", "Select the extension directory.")
    };
    h.ticks(2, Some(&dialog), true);
    // Back in an incognito window: private again.
    h.ticks(1, Some(&chrome("Secret")), true);
    assert_eq!(
        h.web_rows(),
        vec![
            (0, 2, None, None, None, false),
            (2, 3, None, None, None, true),
        ]
    );
}

/// Task 4.12: a Chrome window no extension reports (a profile without
/// it) is "No site data", not private, and its title is not stored.
#[test]
fn an_unreported_browser_window_stores_no_title() {
    let mut h = Harness::with_modules();
    h.hello();
    h.tab("https://a.example/", "A");
    h.browser(BrowserEventKind::Message(ExtMessage::FocusNone { ts: 0 }));
    h.ticks(2, Some(&chrome("Other profile page")), true);
    assert_eq!(h.web_rows(), vec![(0, 2, None, None, None, false)]);
    let titles: i64 = h
        .collector
        .store()
        .query_row("SELECT COUNT(*) FROM titles", [], |r| r.get(0))
        .expect("count");
    assert_eq!(titles, 0);
}

/// Task 4.10.3: a tab title's notification counter is not stored.
#[test]
fn tab_titles_are_stored_without_notification_counters() {
    let mut h = Harness::with_modules();
    h.hello();
    h.tab("https://www.youtube.com/watch?v=a", "(170) Song - YouTube");
    h.ticks(2, Some(&chrome("(170) Song - YouTube")), true);
    h.tab("https://www.youtube.com/watch?v=a", "(171) Song - YouTube");
    h.ticks(2, Some(&chrome("(171) Song - YouTube")), true);
    let titles: Vec<String> = h
        .collector
        .store()
        .prepare("SELECT text FROM titles")
        .expect("prepare")
        .query_map([], |r| r.get(0))
        .expect("query")
        .collect::<std::result::Result<_, _>>()
        .expect("rows");
    assert_eq!(titles, ["Song - YouTube"]);
    // One page, one title: the two samples merge into one segment.
    assert_eq!(h.web_rows().len(), 1);
}

#[test]
fn browser_pages_belong_to_the_browser_site() {
    let mut h = Harness::with_modules();
    h.hello();
    h.tab("chrome://settings/", "Settings");
    h.ticks(1, Some(&chrome("Settings")), true);
    h.tab("file:///C:/private.pdf", "private.pdf");
    h.ticks(1, Some(&chrome("private.pdf")), true);
    assert_eq!(
        h.web_rows(),
        vec![
            web(0, 1, "(browser)", "chrome://settings/", "Settings"),
            (
                1,
                2,
                Some("(browser)".into()),
                None,
                Some("private.pdf".into()),
                false
            ),
        ]
    );
}

/// Task F.1.6: an app started while paused "until resumed" writes nothing.
#[test]
fn paused_since_the_start_the_live_times_are_those_of_the_start() {
    let mut h = Harness::new();
    let code = window("code.exe", "main.rs");
    h.pause(); // at T0
    h.ticks(5, Some(&code), true);
    let live = h.collector.live_snapshot();
    assert_eq!((live.settled_ms, live.now_ms), (T0, T0));
    assert!(live.pieces.is_empty());
}

/// Task F.1.7: the clock set an hour ahead by hand, then back to the right
/// time.
#[test]
fn a_clock_set_ahead_and_back_loses_no_time() {
    let mut h = Harness::new();
    let w = window("code.exe", "x");
    h.ticks(60, Some(&w), true); // [0, 60)
    h.clock.jump_wall(3_600_000);
    h.ticks(120, Some(&w), true); // stored as 3660..3780
    h.clock.jump_wall(-3_600_000);
    h.ticks(30, Some(&w), true); // [180, 210)
    let rows = h.rows();
    assert_sane(&rows);
    assert_eq!(
        rows,
        [
            row(0, 60, "active", "code.exe", "x"),
            row(60, 180, "active", "code.exe", "x"),
            row(180, 210, "active", "code.exe", "x"),
        ]
    );
}
