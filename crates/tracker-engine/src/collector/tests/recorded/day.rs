//! One recorded day: the collector with a fake clock and a database in
//! memory, and everything that can happen to it. Only this file calls the
//! collector, so a change of its functions is made here once.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::sync::Arc;

use rusqlite::Connection;
use tracker_base::live::LiveSnapshot;
use tracker_base::model::KeptId;
use tracker_base::model::{
    AppId, AudioSource, Clock, FakeClock, Heartbeat, IdleRules, Segment, SegmentId, SiteId, State,
    SystemEvent, SystemEventKind, TitleId, UrlId, WindowInfo,
};
use tracker_base::model::{CountPart, RuleId};
use tracker_base::modules::ModuleSet;
use tracker_base::privacy::KeptName;
use tracker_base::test_support::rng::Rng;
use tracker_base::test_support::signals;
use tracker_browser::hub::{BrowserEvent, BrowserEventKind, ConnId};
use tracker_browser::protocol::ExtMessage;
use tracker_browser::stage::SharedTabs;
use tracker_store::Result;
use tracker_store::repo::ActivityKey;
use tracker_store::repo::PastChange;
use tracker_store::salt::Salt;
use tracker_store::{open_in_memory, repo, settings};

use super::super::{T0, modules};
use super::Recorded;
use super::cases::{self, CASES};
use super::output::{self, Fingerprint, Names};
use crate::collector::{AwayFlags, Collector, Config, SegmentStore};

/// The database, noting which cases the rewrites show.
struct Store {
    db: Connection,
    rewrites: Vec<&'static str>,
}

impl SegmentStore for Store {
    fn app_id(&mut self, exe: &str, path: &str, text: Option<&str>, now_ms: i64) -> Result<AppId> {
        self.db.app_id(exe, path, text, now_ms)
    }

    fn may_count(
        &mut self,
        part: CountPart,
        app: Option<AppId>,
        site: Option<SiteId>,
    ) -> Result<bool> {
        self.db.may_count(part, app, site)
    }

    fn is_game(&mut self, app: AppId) -> Result<bool> {
        self.db.is_game(app)
    }

    fn idle_rules(&mut self, app: Option<AppId>) -> Result<IdleRules> {
        SegmentStore::idle_rules(&mut self.db, app)
    }

    fn idle_rules_of(&mut self, exe: &str, path: &str) -> Result<IdleRules> {
        self.db.idle_rules_of(exe, path)
    }

    fn mark_hidden(&mut self, key: ActivityKey, rule: RuleId) -> Result<()> {
        SegmentStore::mark_hidden(&mut self.db, key, rule)
    }

    fn kept_id(&mut self, rule: RuleId, name: &KeptName) -> Result<Option<KeptId>> {
        self.db.kept_id(rule, name)
    }

    fn change_past(&mut self, change: &PastChange, salt: &Salt) -> Result<usize> {
        SegmentStore::change_past(&mut self.db, change, salt)
    }

    fn title_id(&mut self, text: &str) -> Result<TitleId> {
        self.db.title_id(text)
    }

    fn url_ids(&mut self, site: &str, url: Option<&str>) -> Result<(SiteId, Option<UrlId>)> {
        self.db.url_ids(site, url)
    }

    fn url_genre(&mut self, url: UrlId, genre: &str) -> Result<()> {
        self.db.url_genre(url, genre)
    }

    fn write_segments(&mut self, segs: &[Segment]) -> Result<Vec<SegmentId>> {
        self.db.write_segments(segs)
    }

    fn replace_segments(&mut self, segs: &[Segment]) -> Result<Vec<SegmentId>> {
        self.rewrites.extend(cases::of_rewrite(segs));
        self.db.replace_segments(segs)
    }

    fn move_segments_back(&mut self, from_ms: i64, by_ms: i64) -> Result<()> {
        self.db.move_segments_back(from_ms, by_ms)
    }

    fn stored_end_ms(&mut self) -> Result<Option<i64>> {
        self.db.stored_end_ms()
    }

    fn cut_after(&mut self, t_ms: i64) -> Result<()> {
        self.db.cut_after(t_ms)
    }
}

/// What the next heartbeats say besides the time.
#[derive(Default)]
pub struct Senses {
    pub window: Option<WindowInfo>,
    pub audio: bool,
    pub fullscreen: bool,
    pub mic: bool,
    pub others: Arc<[AudioSource]>,
    pub last_input_ms: i64,
    pub last_gamepad_ms: Option<i64>,
    pub last_synthetic_ms: Option<i64>,
}

pub struct Day {
    number: u64,
    pub rng: Rng,
    pub clock: FakeClock,
    pub senses: Senses,
    /// The away flags as the events set them.
    pub away: AwayFlags,
    /// Connected extensions.
    pub conns: BTreeSet<ConnId>,
    /// The passive cap is 1 h today, not 3 h.
    pub short_cap: bool,
    collector: Collector<Store>,
    tabs: SharedTabs,
    ticks: u64,
    cases: BTreeSet<&'static str>,
    names: Names,
    live: Fingerprint,
    full: String,
    /// Every snapshot, also those that are only in the fingerprint.
    trace: String,
}

impl Day {
    pub fn new(number: u64) -> Self {
        let mut rng = Rng::new(number);
        let db = open_in_memory().expect("db");
        let short_cap = rng.chance(25);
        if rng.chance(20) {
            settings::AFK_DEFAULT_S.write(&db, 120).expect("threshold");
            settings::AFK_BROWSER_S.write(&db, 200).expect("threshold");
            settings::AFK_GAME_S.write(&db, 90).expect("threshold");
        }
        if rng.chance(20) {
            let slack = repo::upsert_app(&db, "slack.exe", None, T0).expect("app");
            let none = Some(tracker_base::model::PassiveReason::NONE);
            repo::set_app_idle(&db, slack, Some(45), none).expect("rules");
        }
        let store = Store {
            db,
            rewrites: Vec::new(),
        };
        let tabs = SharedTabs::default();
        let mut config = Config::default();
        if short_cap {
            config.passive_cap_h = 1;
        }
        let collector = Collector::new(store, modules(&tabs), config);
        Self {
            number,
            rng,
            clock: FakeClock::new(T0),
            senses: Senses {
                last_input_ms: T0,
                ..Senses::default()
            },
            away: AwayFlags::new(),
            conns: BTreeSet::new(),
            short_cap,
            collector,
            tabs,
            ticks: 0,
            cases: BTreeSet::new(),
            names: Names::default(),
            live: Fingerprint::new(),
            full: format!("\n# Day {number}\n"),
            trace: String::new(),
        }
    }

    /// Notes that the day contains `case`.
    pub fn saw(&mut self, case: &'static str) {
        assert!(CASES.contains(&case), "not in CASES: {case}");
        self.cases.insert(case);
    }

    pub fn saw_if(&mut self, seen: bool, case: &'static str) {
        if seen {
            self.saw(case);
        }
    }

    // ---- What can happen ---------------------------------------------------

    pub fn heartbeat(&self) -> Heartbeat {
        let s = &self.senses;
        Heartbeat {
            ts_ms: self.clock.now_ms(),
            mono_ms: self.clock.mono_ms(),
            window: s.window.clone(),
            last_input_ms: s.last_input_ms,
            last_gamepad_ms: s.last_gamepad_ms,
            last_synthetic_ms: s.last_synthetic_ms,
            signals: signals(s.audio, s.fullscreen, s.mic),
            modules: ModuleSet::all(),
            audible_others: Arc::clone(&s.others),
        }
    }

    pub fn deliver(&mut self, hb: &Heartbeat) {
        self.collector.on_heartbeat(hb).expect("heartbeat");
    }

    /// A heartbeat now, then about a second passes.
    pub fn tick(&mut self, input: bool) {
        if input {
            self.senses.last_input_ms = self.clock.now_ms();
        }
        self.deliver(&self.heartbeat());
        self.ticks += 1;
        if self.ticks.is_multiple_of(5) {
            let text = self.snapshot_text();
            self.add_live(&text);
        }
        let jitter = self.rng.chance(5);
        let ms = if jitter {
            self.rng.range(960, 1040)
        } else {
            1000
        };
        self.clock.advance(ms);
    }

    pub fn event(&mut self, kind: SystemEventKind) {
        self.away.apply(kind);
        let ev = SystemEvent {
            ts_ms: self.clock.now_ms(),
            mono_ms: self.clock.mono_ms(),
            kind,
        };
        self.collector.on_system_event(&ev).expect("event");
    }

    pub fn browser(&mut self, conn: ConnId, kind: BrowserEventKind) {
        self.tabs.on_event(&BrowserEvent {
            conn,
            received_ms: self.clock.now_ms(),
            kind,
        });
    }

    pub fn message(&mut self, conn: ConnId, msg: ExtMessage) {
        self.browser(conn, BrowserEventKind::Message(msg));
    }

    pub fn pause(&mut self) {
        let (ts, mono) = (self.clock.now_ms(), self.clock.mono_ms());
        self.collector.on_pause(ts, mono).expect("pause");
    }

    pub fn resume(&mut self) {
        let (ts, mono) = (self.clock.now_ms(), self.clock.mono_ms());
        self.collector.on_resume(ts, mono).expect("resume");
    }

    pub fn flush(&mut self) {
        self.collector.flush().expect("flush");
    }

    // ---- What is shown -----------------------------------------------------

    pub fn snapshot(&self) -> LiveSnapshot {
        self.collector.live_snapshot()
    }

    /// Whether time is shown as pending.
    pub fn is_pending(&self) -> bool {
        self.snapshot().pending_since_ms.is_some()
    }

    /// The state of what is in front.
    pub fn state(&self) -> Option<State> {
        self.snapshot().current.map(|c| c.key.state)
    }

    fn snapshot_text(&mut self) -> String {
        let snapshot = self.snapshot();
        self.names.snapshot(&self.collector.store().db, &snapshot)
    }

    fn add_live(&mut self, text: &str) {
        self.live.add(text);
        self.trace.push_str(text);
        self.trace.push('\n');
    }

    /// Notes a step and what is shown after it.
    pub fn note(&mut self, step: &str) {
        let text = self.snapshot_text();
        self.add_live(&text);
        let _ = writeln!(self.full, "{step} ({})\n{text}", self.clock.now_ms() - T0);
    }

    /// Writes everything and sums the day up.
    pub fn finish(mut self) -> Recorded {
        self.flush();
        self.note("end");
        let store = self.collector.store();
        let rows = output::rows(&store.db);
        let names = output::dictionary(&store.db);
        self.cases.extend(&store.rewrites);
        self.cases.extend(rows.iter().flat_map(cases::of_row));
        assert!(
            !names.iter().any(|n| n.contains("Secret")),
            "day {}: a title was stored that nobody confirmed",
            self.number
        );

        let (mut stored, mut dictionary) = (Fingerprint::new(), Fingerprint::new());
        self.full.push_str("rows\n");
        for text in rows.iter().map(output::StoredRow::text) {
            stored.add(&text);
            let _ = writeln!(self.full, "{text}");
        }
        self.full.push_str("names\n");
        for name in &names {
            dictionary.add(name);
            let _ = writeln!(self.full, "  {name}");
        }
        let line = format!(
            "{:>3} rows {:>3}{} {:016x} {:016x} {:016x}",
            self.number,
            rows.len(),
            output::totals(&rows),
            stored.0,
            dictionary.0,
            self.live.0
        );
        Recorded {
            line,
            full: self.full,
            trace: self.trace,
            cases: self.cases,
        }
    }
}
