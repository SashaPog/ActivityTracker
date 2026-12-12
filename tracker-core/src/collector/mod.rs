//! The collector: turns heartbeats into samples and samples into stored
//! segments (SPEC §1, §3).
//!
//! State (SPEC §4.3): a sample is `active` and *pending* while the idle time
//! is under the threshold. On the tick that crosses it, the pending time since
//! the last input is rewritten retroactively as `passive` (an allowed passive
//! signal was there: audio, fullscreen, mic, video) or `afk`. Threshold and
//! allowed signals follow the kind of the app in front (§4.2). No privacy
//! filter yet.
//!
//! Away (SPEC §4.3): system events (lock, sleep, disconnect, end session)
//! cut the open segment at the event time and open an `away` segment there;
//! while away, heartbeats only extend it. Leaving away ends it at the event
//! time (so a sleep with no heartbeats is covered up to the resume) and
//! counts as input.
//!
//! Gaps and clock changes (SPEC §2.3): a hole of more than 3 s between
//! heartbeats closes the open segment; more than 60 s with no system event
//! inserts `away/unknown` for it. When the wall clock and the monotonic clock
//! disagree by more than 5 s, the open segment is closed and a fresh one
//! starts; after a backward jump nothing is recorded until the wall clock
//! passes the end of what is already stored, so segments never overlap.
//!
//! Background layers (SPEC §3.3): what plays beside the window in front is
//! merged into `bg_watch` / `bg_audio` segments of its own, after the main
//! sample and only while not away; it never changes `main`.
//!
//! Persistence (SPEC §3.2): segment writes are batched in memory. Closed
//! segments and the open one are written together, in one transaction, at
//! most every [`FLUSH_INTERVAL_MS`] of heartbeat time, and at once on a system
//! event, before a retroactive rewrite, and on [`Collector::flush`]
//! (shutdown). A crash loses at most the last interval. Dictionary rows
//! (apps, titles) are written when first seen, since segments need their ids.
//!
//! Storage is behind [`SegmentStore`]; the real implementation is a SQLite
//! [`Connection`], which tests open in memory.

pub mod away;
pub mod background;
pub mod browser;
pub mod live;
pub mod merger;
pub mod pending;
pub mod state;

use rusqlite::Connection;

use crate::browser::hub::BrowserEvent;
use crate::browser::url::{Normalized, QueryAllowlist, normalize};
use crate::db::repo;
use crate::error::Result;
use crate::model::{
    AppId, AwayReason, HEARTBEAT_MS, Heartbeat, IdleRules, Layer, PassiveReason, SampleKey,
    Segment, SegmentId, SiteId, State, SystemEvent, SystemEventKind, TitleId, UrlId, WindowInfo,
};
use crate::platform::input::recent_synthetic_age;

use background::{BgLayer, BgRef};

pub use away::AwayFlags;
pub use browser::{Attribution, BrowserTabs};
pub use live::{
    CurrentFocus, LivePiece, LiveSnapshot, MAX_SESSION_KEEP_MS, PENDING_SHOW_MS, SessionBreak,
    SessionChain,
};
pub use merger::{MERGE_GAP_MS, Merge, Merger};
pub use pending::{Pending, PendingRun};
pub use state::{Eval, Phase, StateMachine};

/// Default passive cap (SPEC §4.2.1): idle time is `afk` once the last input
/// is longer ago than this.
pub const DEFAULT_PASSIVE_CAP_MS: i64 =
    crate::db::settings::DEFAULT_PASSIVE_CAP_H as i64 * 3_600_000;

/// Batched segment writes are flushed at most this often, in monotonic
/// heartbeat time (SPEC §3.2).
pub const FLUSH_INTERVAL_MS: u64 = 10_000;

/// A hole between heartbeats longer than this with no system event becomes
/// `away/unknown` (SPEC §2.3): missed sleep, hung process.
pub const UNKNOWN_AWAY_GAP_MS: i64 = 60_000;

/// Wall and monotonic deltas differing by more than this are a clock change
/// (SPEC §2.3).
pub const CLOCK_JUMP_MS: u64 = 5000;

/// What the collector needs from storage.
pub trait SegmentStore {
    /// Id of the app `exe_name`; `exe_path` is empty when unknown. A
    /// `description` (FileDescription) becomes the app's display name while
    /// it has none.
    fn app_id(
        &mut self,
        exe_name: &str,
        exe_path: &str,
        description: Option<&str>,
        now_ms: i64,
    ) -> Result<AppId>;
    /// How idle time in `app` is judged; `None`: the desktop (SPEC §4.2).
    fn idle_rules(&mut self, app: Option<AppId>) -> Result<IdleRules>;
    /// Id of a non-empty window title.
    fn title_id(&mut self, text: &str) -> Result<TitleId>;
    /// Ids of a site and, if given, a normalized URL on it (SPEC §5.1).
    fn url_ids(&mut self, site: &str, url: Option<&str>) -> Result<(SiteId, Option<UrlId>)>;
    /// Writes `segs` in one transaction: a segment with an id has its end
    /// updated, one without is inserted. Returns their ids in order; on error
    /// nothing is written.
    fn write_segments(&mut self, segs: &[Segment]) -> Result<Vec<SegmentId>>;
    /// Atomically replaces the stored time covered by `segs` with `segs`
    /// (retroactive rewrite); returns their new ids in order.
    fn replace_segments(&mut self, segs: &[Segment]) -> Result<Vec<SegmentId>>;
}

impl SegmentStore for Connection {
    fn app_id(
        &mut self,
        exe_name: &str,
        exe_path: &str,
        description: Option<&str>,
        now_ms: i64,
    ) -> Result<AppId> {
        let path = (!exe_path.is_empty()).then_some(exe_path);
        let id = repo::upsert_app(self, exe_name, path, now_ms)?;
        if let Some(name) = description {
            repo::set_display_name_if_missing(self, id, name)?;
        }
        Ok(id)
    }

    fn idle_rules(&mut self, app: Option<AppId>) -> Result<IdleRules> {
        repo::idle_rules(self, app)
    }

    fn title_id(&mut self, text: &str) -> Result<TitleId> {
        repo::upsert_title(self, text)
    }

    fn url_ids(&mut self, site: &str, url: Option<&str>) -> Result<(SiteId, Option<UrlId>)> {
        let site_id = repo::upsert_site(self, site)?;
        let url_id = url
            .map(|u| repo::upsert_url(self, site_id, u))
            .transpose()?;
        Ok((site_id, url_id))
    }

    fn write_segments(&mut self, segs: &[Segment]) -> Result<Vec<SegmentId>> {
        repo::write_segments(self, segs)
    }

    fn replace_segments(&mut self, segs: &[Segment]) -> Result<Vec<SegmentId>> {
        repo::replace_segments(self, segs)
    }
}

/// Dictionary ids of the last focused window, so a steady window costs three
/// string compares per tick instead of DB lookups.
#[derive(Debug)]
struct CachedWindow {
    exe_name: String,
    exe_path: String,
    title: String,
    app_id: AppId,
    /// `None` until needed: a browser window with tab data never stores
    /// its window title (an incognito title must not reach the DB).
    title_id: Option<Option<TitleId>>,
}

/// Dictionary ids of the last attributed tab (SPEC §7.4).
#[derive(Debug)]
struct CachedTab {
    url: String,
    title: String,
    site_id: SiteId,
    url_id: Option<UrlId>,
    title_id: Option<TitleId>,
}

impl CachedWindow {
    fn matches(&self, w: &WindowInfo) -> bool {
        self.title == w.title && self.exe_name == w.exe_name && self.exe_path == w.exe_path
    }
}

/// Merges heartbeats into segments and writes them to a store.
#[derive(Debug)]
pub struct Collector<S> {
    store: S,
    merger: Merger,
    window: Option<CachedWindow>,
    state: StateMachine,
    /// Idle rules of the app last in front; read again at every flush, so
    /// changed settings take effect.
    rules: Option<(Option<AppId>, IdleRules)>,
    /// Idle time is `afk` once the last input is longer ago than this.
    passive_cap_ms: i64,
    /// State of the current idle time, for the log; `None` while active.
    idle_logged: Option<State>,
    pending: Pending,
    away: AwayFlags,
    /// Leaving away counts as input at that moment (SPEC §4.3).
    input_floor_ms: i64,
    /// `(ts_ms, mono_ms)` of the latest system event. Heartbeats sampled
    /// before it arrive late and are dropped; the clock check also measures
    /// against it (SPEC §2.3).
    last_event: Option<(i64, u64)>,
    /// `(ts_ms, mono_ms)` of the last suspend, for the resume log line that
    /// shows whether the monotonic clock counted the sleep (SPEC §2.3).
    suspended_at: Option<(i64, u64)>,
    /// Closed segments not yet written (new, or with a changed end).
    unwritten: Vec<Segment>,
    /// `end_ms` of the open segment as last written; meaningful while the
    /// open segment has an id.
    written_end_ms: i64,
    /// Monotonic time of the last periodic flush.
    last_flush_mono: Option<u64>,
    /// `(ts_ms, mono_ms)` of the previous heartbeat, for gap and clock
    /// checks (SPEC §2.3).
    prev_hb: Option<(i64, u64)>,
    /// No segment starts before this wall time: the end of the last segment
    /// closed outside the merger (gap, clock jump). With the merger's own
    /// clamp to the open segment's end, `main` segments never overlap, even
    /// after the wall clock moved back.
    floor_ms: i64,
    /// Everything before this wall time is written (the end of the furthest
    /// segment written); `i64::MIN` before the first write. The live
    /// snapshot's settled point (task 3.5.1).
    stored_until_ms: i64,
    /// The current focus (app, alias, private, desktop or away) and since
    /// when, for the live "Now" bar.
    focus: Option<live::Focus>,
    /// Session chains per app for the overlay's session rule (task 3.12.1).
    sessions: live::Sessions,
    /// Tracking is paused (SPEC §6.6): heartbeats are dropped and system
    /// events only update the away flags.
    paused: bool,
    /// What the browser extensions last reported (SPEC §7.4).
    browsers: BrowserTabs,
    /// Query keys kept per domain (SPEC §5.1).
    allowlist: QueryAllowlist,
    tab: Option<CachedTab>,
    /// The tab shown in front on this tick, if a browser with an extension is.
    front_tab: Option<i64>,
    bg_watch: BgLayer,
    bg_audio: BgLayer,
}

impl<S: SegmentStore> Collector<S> {
    pub fn new(store: S) -> Self {
        Self {
            store,
            merger: Merger::new(),
            window: None,
            state: StateMachine::new(),
            rules: None,
            passive_cap_ms: DEFAULT_PASSIVE_CAP_MS,
            idle_logged: None,
            pending: Pending::new(),
            away: AwayFlags::new(),
            input_floor_ms: i64::MIN,
            last_event: None,
            suspended_at: None,
            unwritten: Vec::new(),
            written_end_ms: i64::MIN,
            last_flush_mono: None,
            prev_hb: None,
            floor_ms: i64::MIN,
            stored_until_ms: i64::MIN,
            focus: None,
            sessions: live::Sessions::default(),
            paused: false,
            browsers: BrowserTabs::default(),
            allowlist: QueryAllowlist::default(),
            tab: None,
            front_tab: None,
            bg_watch: BgLayer::new(Layer::BgWatch),
            bg_audio: BgLayer::new(Layer::BgAudio),
        }
    }

    /// Sets the query keys kept per domain (the `url.query_allowlist`
    /// setting over the defaults).
    pub fn set_query_allowlist(&mut self, allowlist: QueryAllowlist) {
        self.allowlist = allowlist;
        self.tab = None;
    }

    /// Sets the passive cap (the `afk.passive_cap_h` setting).
    pub fn set_passive_cap_hours(&mut self, hours: u32) {
        self.passive_cap_ms = i64::from(hours) * 3_600_000;
    }

    /// Records what a browser extension said; used from the next heartbeat.
    pub fn on_browser_event(&mut self, ev: &BrowserEvent) {
        self.browsers.on_event(ev);
    }

    pub fn store(&self) -> &S {
        &self.store
    }

    /// The segment currently being extended.
    pub fn open_segment(&self) -> Option<&Segment> {
        self.merger.open()
    }

    /// Processes one heartbeat: evaluates its state and key and merges it.
    /// On the threshold-crossing tick the pending time is rewritten first.
    /// Every [`FLUSH_INTERVAL_MS`] the batched writes are flushed, even if
    /// processing this heartbeat failed.
    pub fn on_heartbeat(&mut self, hb: &Heartbeat) -> Result<()> {
        let processed = self.process_heartbeat(hb);
        let flushed = if self.flush_due(hb.mono_ms) {
            self.rules = None;
            self.flush()
        } else {
            Ok(())
        };
        processed.and(flushed)
    }

    /// True once every [`FLUSH_INTERVAL_MS`] of monotonic time; the first
    /// heartbeat starts the interval.
    fn flush_due(&mut self, mono_ms: u64) -> bool {
        match self.last_flush_mono {
            Some(last) if mono_ms.saturating_sub(last) < FLUSH_INTERVAL_MS => false,
            Some(_) => {
                self.last_flush_mono = Some(mono_ms);
                true
            }
            None => {
                self.last_flush_mono = Some(mono_ms);
                false
            }
        }
    }

    fn process_heartbeat(&mut self, hb: &Heartbeat) -> Result<()> {
        if self.last_event.is_some_and(|(_, m)| hb.mono_ms < m) {
            tracing::debug!("heartbeat sampled before the last system event dropped");
            return Ok(());
        }
        if self.paused {
            return Ok(());
        }
        self.check_gap(hb)?;
        if hb.ts_ms < self.floor_ms {
            tracing::debug!("heartbeat before the end of stored time dropped");
            return Ok(());
        }
        if let Some(reason) = self.away.reason() {
            return self.merge(self.sample_start(hb.ts_ms), SampleKey::away(reason));
        }
        let (mut key, window_signals) = self.sample_key(hb)?;
        let rules = self.idle_rules(key.app_id)?;
        let input_ms = hb.input_ms().max(self.input_floor_ms);
        let idle_ms = hb.ts_ms.saturating_sub(input_ms);
        let eval = self.state.tick(hb.ts_ms, input_ms, rules.threshold_ms);
        if eval.input_advanced {
            self.pending.confirm(input_ms);
        }
        let signal = if idle_ms > self.passive_cap_ms {
            PassiveReason::NONE
        } else {
            let mut signals = window_signals;
            if hb.mic_active {
                signals |= PassiveReason::MIC;
            }
            if self.browsers.video_playing(hb.ts_ms) {
                signals |= PassiveReason::VIDEO;
            }
            rules.policy.filter(signals)
        };
        key.state = match eval.phase {
            Phase::Active => State::Active,
            Phase::Crossing => {
                self.resolve_pending()?;
                let state = state::idle_state(signal);
                if state == State::Afk
                    && let Some(synthetic_age_ms) =
                        recent_synthetic_age(hb.ts_ms, hb.last_synthetic_ms)
                {
                    let exe = hb.window.as_ref().map_or("<none>", |w| w.exe_name.as_str());
                    tracing::info!(
                        exe,
                        idle_ms,
                        synthetic_age_ms,
                        "turned AFK with recent synthetic input"
                    );
                }
                state
            }
            Phase::Idle => state::idle_state(signal),
        };
        self.log_idle(hb, key.state, signal, idle_ms);
        // After the rewrite, which may have replaced the open segment.
        let ts_ms = self.sample_start(hb.ts_ms);
        if key.state == State::Active {
            self.pending.push(ts_ms, key, signal);
        }
        self.merge(ts_ms, key)?;
        if key.state == State::Passive {
            self.merger.add_reason(signal);
        }
        self.record_background(hb, ts_ms)
    }

    /// Adds what plays in the background to its layers (SPEC §3.3).
    fn record_background(&mut self, hb: &Heartbeat, ts_ms: i64) -> Result<()> {
        let in_front = hb.window.as_ref();
        if let Some(w) = in_front {
            self.browsers
                .note_app(&w.exe_name, &w.exe_path, w.description.as_ref());
        }
        for s in hb.audible_others.iter() {
            self.browsers
                .note_app(&s.exe_name, &s.exe_path, s.description.as_ref());
        }
        if hb.audible_others.is_empty() && !self.browsers.any_playing() {
            return Ok(());
        }
        // Taken out while its tabs are borrowed and ids are looked up.
        let browsers = std::mem::take(&mut self.browsers);
        let picks = background::pick(
            hb,
            &browsers,
            self.front_tab,
            &self.bg_watch,
            &self.bg_audio,
        );
        let watch = self.push_background(Layer::BgWatch, picks.watch, ts_ms);
        let audio = self.push_background(Layer::BgAudio, picks.audio, ts_ms);
        self.browsers = browsers;
        watch.and(audio)
    }

    fn background_layer(&mut self, layer: Layer) -> &mut BgLayer {
        if layer == Layer::BgWatch {
            &mut self.bg_watch
        } else {
            &mut self.bg_audio
        }
    }

    fn push_background(
        &mut self,
        layer: Layer,
        picked: Option<BgRef<'_>>,
        ts_ms: i64,
    ) -> Result<()> {
        let Some(r) = picked else { return Ok(()) };
        let key = match self.background_layer(layer).known_key(&r) {
            Some(key) => key,
            None => {
                let key = self.background_key(layer, &r, ts_ms)?;
                self.background_layer(layer).remember(&r, key);
                key
            }
        };
        if let Some(closed) = self.background_layer(layer).push(ts_ms, key, &r)? {
            self.unwritten.push(closed);
        }
        Ok(())
    }

    fn background_key(&mut self, layer: Layer, r: &BgRef<'_>, now_ms: i64) -> Result<SampleKey> {
        let app = self
            .store
            .app_id(r.exe_name, r.exe_path, r.description, now_ms)?;
        let (site_id, url_id, title_id) = match r.url {
            Some(url) => self.tab_ids(url, r.title)?,
            None if r.title.is_empty() => (None, None, None),
            None => (None, None, Some(self.store.title_id(r.title)?)),
        };
        Ok(SampleKey {
            layer,
            state: State::Passive,
            app_id: Some(app),
            title_id,
            url_id,
            site_id,
            alias_id: None,
            private: false,
            away_reason: None,
        })
    }

    /// Ends the background segments, at `t_ms` at the latest: the user went
    /// away, tracking paused or the clock jumped.
    fn end_background(&mut self, t_ms: i64) {
        self.unwritten.extend(self.bg_watch.end_at(t_ms));
        self.unwritten.extend(self.bg_audio.end_at(t_ms));
    }

    /// Logs when idle time starts and when it changes between `passive` and
    /// `afk`, with the passive reason bits.
    fn log_idle(&mut self, hb: &Heartbeat, state: State, signal: PassiveReason, idle_ms: i64) {
        let idle = (state != State::Active).then_some(state);
        if idle == self.idle_logged {
            return;
        }
        self.idle_logged = idle;
        if idle.is_some() {
            let exe = hb.window.as_ref().map_or("<none>", |w| w.exe_name.as_str());
            tracing::info!(
                exe,
                state = state.as_str(),
                reasons = signal.0,
                idle_ms,
                "idle"
            );
        }
    }

    /// The idle rules of the app in front; the global ones without one.
    fn idle_rules(&mut self, app: Option<AppId>) -> Result<IdleRules> {
        match self.rules {
            Some((known, rules)) if known == app => Ok(rules),
            _ => {
                let rules = self.store.idle_rules(app)?;
                self.rules = Some((app, rules));
                Ok(rules)
            }
        }
    }

    /// Where a sample taken at `ts_ms` starts: never before the open
    /// segment's end. That only differs from `ts_ms` for sampler jitter or
    /// a backward clock correction under [`CLOCK_JUMP_MS`]; the merger and
    /// the pending buffer then both see the same shifted sample, so pending
    /// runs keep matching the stored segments and the rewrite never leaves
    /// an overlap.
    fn sample_start(&self, ts_ms: i64) -> i64 {
        self.merger.open().map_or(ts_ms, |o| ts_ms.max(o.end_ms))
    }

    /// Processes a lock/sleep/disconnect/end-session event or its reverse.
    ///
    /// Going away: pending time stays `active` (it is already stored so), the
    /// open segment is cut at the event time and an `away` segment starts
    /// there. A change of away reason (lock, then sleep) switches segments at
    /// the event time. Coming back: the `away` segment ends at the event
    /// time, and the event counts as input. A change is flushed at once.
    pub fn on_system_event(&mut self, ev: &SystemEvent) -> Result<()> {
        self.note_event(ev.ts_ms, ev.mono_ms);
        self.log_sleep(ev);
        let before = self.away.reason();
        self.away.apply(ev.kind);
        let after = self.away.reason();
        // While paused nothing is stored; the flags still follow, so resume
        // knows whether the user is away.
        if before == after || self.paused {
            return Ok(());
        }
        tracing::info!(event = ?ev.kind, ?before, ?after, "away state changed");
        if before.is_none() {
            self.pending.clear();
            self.end_background(ev.ts_ms);
        }
        let cut_end = self.cut_open_at(ev.ts_ms);
        match after {
            Some(reason) => self.start_away(ev.ts_ms, cut_end, reason)?,
            None => self.input_floor_ms = self.input_floor_ms.max(ev.ts_ms),
        }
        self.flush()
    }

    /// Remembers the latest event time: heartbeats sampled before it are
    /// dropped, and a heartbeat gap containing it is not `away/unknown`.
    fn note_event(&mut self, ts_ms: i64, mono_ms: u64) {
        if self.last_event.is_none_or(|(_, m)| mono_ms >= m) {
            self.last_event = Some((ts_ms, mono_ms));
        }
    }

    /// True while tracking is paused.
    pub fn is_paused(&self) -> bool {
        self.paused
    }

    /// Pauses tracking at `ts_ms` (SPEC §6.6). As when going away, pending
    /// time stays `active`; the open segment ends at the pause and is
    /// written at once. Until [`Self::on_resume`] nothing is stored: the
    /// paused time has no segments ("No data"). Pausing again is a no-op.
    pub fn on_pause(&mut self, ts_ms: i64, mono_ms: u64) -> Result<()> {
        if self.paused {
            return Ok(());
        }
        self.note_event(ts_ms, mono_ms);
        self.paused = true;
        tracing::info!("tracking paused");
        self.pending.clear();
        self.end_background(ts_ms);
        self.cut_open_at(ts_ms);
        self.close_open();
        self.focus = None;
        self.flush()
    }

    /// Resumes tracking at `ts_ms`. Resuming counts as input, like leaving
    /// away; if the user is away (locked while paused), an `away` segment
    /// starts here instead. Resuming while not paused is a no-op.
    pub fn on_resume(&mut self, ts_ms: i64, mono_ms: u64) -> Result<()> {
        if !self.paused {
            return Ok(());
        }
        self.note_event(ts_ms, mono_ms);
        self.paused = false;
        tracing::info!("tracking resumed");
        match self.away.reason() {
            Some(reason) => self.start_away(ts_ms, None, reason)?,
            None => self.input_floor_ms = self.input_floor_ms.max(ts_ms),
        }
        self.flush()
    }

    /// On resume, logs how long the sleep was on each clock: equal values
    /// confirm that the monotonic clock counts sleep (SPEC §2.3).
    fn log_sleep(&mut self, ev: &SystemEvent) {
        match ev.kind {
            SystemEventKind::Suspend => self.suspended_at = Some((ev.ts_ms, ev.mono_ms)),
            SystemEventKind::Resume => {
                if let Some((ts_ms, mono_ms)) = self.suspended_at.take() {
                    tracing::info!(
                        wall_ms = ev.ts_ms.saturating_sub(ts_ms),
                        mono_ms = ev.mono_ms.saturating_sub(mono_ms),
                        "resumed from sleep"
                    );
                }
            }
            _ => {}
        }
    }

    /// Gap and clock handling (SPEC §2.3), against the previous heartbeat.
    ///
    /// - Wall and monotonic deltas differ by > [`CLOCK_JUMP_MS`]: close the
    ///   open segment and start fresh (see [`Self::on_clock_jump`]).
    /// - Otherwise the hole is `mono delta - HEARTBEAT_MS`, the same measure
    ///   as the merge rule. A system event inside it already set the
    ///   boundaries. Without one, while away the `away` segment covers it;
    ///   else a hole > [`UNKNOWN_AWAY_GAP_MS`] becomes `away/unknown` and one
    ///   > [`MERGE_GAP_MS`] closes the open segment.
    fn check_gap(&mut self, hb: &Heartbeat) -> Result<()> {
        let Some((prev_ts, prev_mono)) = self.prev_hb.replace((hb.ts_ms, hb.mono_ms)) else {
            return Ok(());
        };
        let mono_delta = i64::try_from(hb.mono_ms.saturating_sub(prev_mono)).unwrap_or(i64::MAX);
        let event_in_gap = self.last_event.is_some_and(|(_, m)| m > prev_mono);
        // Against the previous heartbeat, and against an event since then:
        // a jump right after the event is caught even if the monotonic clock
        // did not count a sleep before it.
        let mut skew = clock_skew(prev_ts, prev_mono, hb);
        if let Some((ev_ts, ev_mono)) = self.last_event.filter(|_| event_in_gap) {
            let since_event = clock_skew(ev_ts, ev_mono, hb);
            if since_event.unsigned_abs() > skew.unsigned_abs() {
                skew = since_event;
            }
        }
        if skew.unsigned_abs() > CLOCK_JUMP_MS {
            return self.on_clock_jump(hb.ts_ms, skew);
        }
        let hole = mono_delta.saturating_sub(HEARTBEAT_MS);
        if hole <= MERGE_GAP_MS || event_in_gap {
            return Ok(());
        }
        if self.away.reason().is_some() {
            self.cut_open_at(hb.ts_ms);
        } else if hole > UNKNOWN_AWAY_GAP_MS {
            let start = prev_ts.saturating_add(HEARTBEAT_MS);
            self.insert_unknown_away(start, hb.ts_ms)?;
        } else {
            self.close_open();
        }
        Ok(())
    }

    /// The wall clock moved by `skew_ms` relative to the monotonic clock:
    /// close the open segment and forget pending time (it stays `active`,
    /// its times are on the old clock). After a backward jump, time up to
    /// the closed segment's end is already stored, so nothing new starts
    /// before it ([`Self::floor_ms`]).
    fn on_clock_jump(&mut self, now_ms: i64, skew_ms: i64) -> Result<()> {
        tracing::info!(skew_ms, "wall clock jumped: starting a fresh segment");
        self.pending.clear();
        self.end_background(i64::MAX);
        self.close_open();
        // An unlock time on the old clock may lie in the future now.
        self.input_floor_ms = self.input_floor_ms.min(now_ms);
        Ok(())
    }

    /// A hole with no heartbeats and no event: the open segment ends where
    /// it is, and `[start, end)` is stored as `away/unknown`. Pending time
    /// stays `active` as stored. The away segment becomes the open one, so
    /// the next sample starts right after it. A hole that lies wholly before
    /// [`Self::floor_ms`] (the clock went back) is already stored: nothing
    /// is inserted.
    fn insert_unknown_away(&mut self, start_ms: i64, end_ms: i64) -> Result<()> {
        self.pending.clear();
        let open_end = self.close_open();
        let start = open_end.unwrap_or(start_ms).max(self.floor_ms);
        if start >= end_ms {
            return Ok(());
        }
        let seg = Segment::new(start, end_ms, SampleKey::away(AwayReason::Unknown))?;
        tracing::info!(
            gap_ms = end_ms - start,
            "gap without heartbeats stored as away"
        );
        self.reopen(seg);
        Ok(())
    }

    /// Closes the open segment at its current end, queues it for writing
    /// and returns that end. Nothing later starts before it
    /// ([`Self::floor_ms`]).
    fn close_open(&mut self) -> Option<i64> {
        let seg = self.merger.close()?;
        let end = seg.end_ms;
        self.floor_ms = self.floor_ms.max(end);
        self.queue_closed(seg);
        Some(end)
    }

    /// Makes `seg` the open segment; the one it replaces is queued.
    fn reopen(&mut self, seg: Segment) {
        if let Some(prev) = self.merger.reopen(seg) {
            self.queue_closed(prev);
        }
    }

    /// Queues a segment that left the merger, unless it is stored as is.
    fn queue_closed(&mut self, seg: Segment) {
        if seg.id.is_none() || seg.end_ms != self.written_end_ms {
            self.unwritten.push(seg);
        }
    }

    /// Moves the open segment's end to `t_ms`. An `away` segment may grow
    /// to `t_ms` (no heartbeats while asleep); any other segment is only cut
    /// short. It stays the merger's open segment, so the next sample, having
    /// another key, starts no earlier than its end. Returns that end.
    fn cut_open_at(&mut self, t_ms: i64) -> Option<i64> {
        let mut seg = self.merger.close()?;
        let end = if seg.key.state == State::Away {
            t_ms
        } else {
            t_ms.min(seg.end_ms)
        };
        seg.end_ms = end.max(seg.start_ms);
        let end = seg.end_ms;
        self.merger.reopen(seg);
        Some(end)
    }

    /// Opens an empty `away` segment at `t_ms` (not before the end of the
    /// segment just cut); heartbeats and the leave event extend it.
    fn start_away(&mut self, t_ms: i64, after_ms: Option<i64>, reason: AwayReason) -> Result<()> {
        let start = after_ms.map_or(t_ms, |e| t_ms.max(e)).max(self.floor_ms);
        let key = SampleKey::away(reason);
        let focus = live::Focus::start(&key, start);
        self.sessions.observe(&focus);
        self.focus = Some(focus);
        self.reopen(Segment::new(start, start, key)?);
        Ok(())
    }

    /// The retroactive rewrite (SPEC §4.3): the pending time since the last
    /// input becomes `afk`/`passive` in one transaction. The last rewritten
    /// segment becomes the open one, so the crossing sample extends it.
    fn resolve_pending(&mut self) -> Result<()> {
        let segs = self.pending.resolve()?;
        if segs.is_empty() {
            return Ok(());
        }
        // The rewrite cuts stored rows: store everything batched first.
        self.flush()?;
        self.merger.close();
        let ids = self.store.replace_segments(&segs)?;
        tracing::debug!(runs = segs.len(), "pending time reclassified");
        if let Some(end) = segs.iter().map(|s| s.end_ms).max() {
            self.stored_until_ms = self.stored_until_ms.max(end);
        }
        if let (Some(mut last), Some(&id)) = (segs.into_iter().last(), ids.last()) {
            last.id = Some(id);
            self.written_end_ms = last.end_ms;
            self.reopen(last);
        }
        Ok(())
    }

    fn merge(&mut self, ts_ms: i64, key: SampleKey) -> Result<()> {
        live::Focus::track(&mut self.focus, &key, ts_ms);
        if let Some(f) = &self.focus {
            self.sessions.observe(f);
        }
        if let Merge::Started { closed: Some(seg) } = self.merger.push(ts_ms, key)? {
            self.queue_closed(seg);
        }
        Ok(())
    }

    /// Writes everything batched (closed segments, the open segments'
    /// current ends) in one transaction. Nothing to write: no transaction.
    /// On error the batch is kept and retried by the next flush.
    pub fn flush(&mut self) -> Result<()> {
        let open = self
            .merger
            .open()
            .filter(|o| o.id.is_none() || o.end_ms != self.written_end_ms)
            .cloned();
        let mut batch = std::mem::take(&mut self.unwritten);
        let closed = batch.len();
        batch.extend(self.bg_watch.to_write().cloned());
        batch.extend(self.bg_audio.to_write().cloned());
        let open_end = open.as_ref().map(|o| o.end_ms);
        batch.extend(open);
        if batch.is_empty() {
            return Ok(());
        }
        match self.store.write_segments(&batch) {
            Ok(ids) => {
                for (seg, &id) in batch.iter().zip(&ids).skip(closed) {
                    if seg.key.layer != Layer::Main {
                        self.background_layer(seg.key.layer).written(id, seg.end_ms);
                    }
                }
                let main = batch.iter().filter(|s| s.key.layer == Layer::Main);
                if let Some(end) = main.map(|s| s.end_ms).max() {
                    self.stored_until_ms = self.stored_until_ms.max(end);
                }
                if let (Some(end), Some(&id)) = (open_end, ids.last()) {
                    self.merger.set_open_id(id);
                    self.written_end_ms = end;
                }
                // The live snapshot's settled point cannot go further back.
                let pending = self.pending.runs().first().map(|r| r.start_ms);
                let settled = pending.map_or(self.stored_until_ms, |p| p.min(self.stored_until_ms));
                self.bg_watch.forget_before(settled);
                self.bg_audio.forget_before(settled);
                Ok(())
            }
            Err(e) => {
                batch.truncate(closed);
                self.unwritten = batch;
                Err(e)
            }
        }
    }

    /// The key of a heartbeat (as `active`) and the passive signals of the
    /// window in front itself: its sound and fullscreen.
    fn sample_key(&mut self, hb: &Heartbeat) -> Result<(SampleKey, PassiveReason)> {
        let mut key = SampleKey {
            layer: Layer::Main,
            state: State::Active,
            app_id: None,
            title_id: None,
            url_id: None,
            site_id: None,
            alias_id: None,
            private: false,
            away_reason: None,
        };
        self.front_tab = None;
        // Desktop, minimized or no window: used time without an app (SPEC §3.1).
        let Some(w) = &hb.window else {
            return Ok((key, PassiveReason::NONE));
        };
        let mut audible = hb.audio_focused;
        let mut fullscreen = hb.fullscreen;
        key.app_id = Some(self.app_id(w, hb.ts_ms)?);
        let attribution = if browser::browser_names(&w.exe_name).is_empty() {
            None
        } else if w.chromium_frame {
            Some(self.browsers.attribute(&w.exe_name, &w.title, hb.ts_ms))
        } else {
            // A browser's native dialog is never private time (task 4.9.1).
            Some(Attribution::Unconfirmed)
        };
        match attribution {
            // Not a browser.
            None => key.title_id = self.window_title_id(w)?,
            // "No site data", without the title: it may be an incognito
            // page's whose report is still on its way (task R.0.2).
            Some(Attribution::Unconfirmed) => {}
            // Incognito / InPrivate: the browser, nothing else (SPEC §6.6).
            Some(Attribution::Private) => {
                key.private = true;
                fullscreen = false; // as for a tab
            }
            Some(Attribution::Tab(tab)) => {
                // The tab's own sound, not a background tab's. Fullscreen
                // says nothing here: the extension reports a playing video,
                // and a paused one is AFK (SPEC §4.2.1).
                audible = tab.audible;
                fullscreen = false;
                self.front_tab = Some(tab.tab_id);
                // A steady tab costs two compares, no allocation.
                let cached = self
                    .tab
                    .as_ref()
                    .filter(|c| c.url == tab.url && c.title == tab.title);
                let (site_id, url_id, title_id) = match cached {
                    Some(c) => (Some(c.site_id), c.url_id, c.title_id),
                    None => {
                        let (url, title) = (tab.url.clone(), tab.title.clone());
                        self.tab_ids(&url, &title)?
                    }
                };
                key.site_id = site_id;
                key.url_id = url_id;
                key.title_id = title_id;
            }
        }
        let mut signals = PassiveReason::NONE;
        if audible {
            signals |= PassiveReason::AUDIO;
        }
        if fullscreen {
            signals |= PassiveReason::FULLSCREEN;
        }
        Ok((key, signals))
    }

    /// The app id of `w`, cached while the same window stays in front.
    fn app_id(&mut self, w: &WindowInfo, now_ms: i64) -> Result<AppId> {
        if let Some(c) = &self.window
            && c.matches(w)
        {
            return Ok(c.app_id);
        }
        let app_id =
            self.store
                .app_id(&w.exe_name, &w.exe_path, w.description.as_deref(), now_ms)?;
        self.window = Some(CachedWindow {
            exe_name: w.exe_name.clone(),
            exe_path: w.exe_path.clone(),
            title: w.title.clone(),
            app_id,
            title_id: None,
        });
        Ok(app_id)
    }

    /// The title id of the cached window `w` (call [`Self::app_id`] first).
    fn window_title_id(&mut self, w: &WindowInfo) -> Result<Option<TitleId>> {
        let cached = self.window.as_ref().and_then(|c| c.title_id);
        if let Some(id) = cached {
            return Ok(id);
        }
        let id = if w.title.is_empty() {
            None
        } else {
            Some(self.store.title_id(&w.title)?)
        };
        if let Some(c) = &mut self.window {
            c.title_id = Some(id);
        }
        Ok(id)
    }

    /// Site, URL and title ids of a new tab (SPEC §5.1), then cached. A URL
    /// that does not parse keeps only the title.
    fn tab_ids(
        &mut self,
        url: &str,
        title: &str,
    ) -> Result<(Option<SiteId>, Option<UrlId>, Option<TitleId>)> {
        // "(170) Song - YouTube" is stored as "Song - YouTube" (task 4.10.3);
        // the cache below keeps the raw title for its cheap compare.
        let stored_title = crate::browser::title::strip_counter(title);
        let title_id = if stored_title.is_empty() {
            None
        } else {
            Some(self.store.title_id(stored_title)?)
        };
        let Some(Normalized { site, url: norm }) = normalize(url, &self.allowlist) else {
            self.tab = None;
            return Ok((None, None, title_id));
        };
        let (site_id, url_id) = self.store.url_ids(&site, norm.as_deref())?;
        self.tab = Some(CachedTab {
            url: url.to_owned(),
            title: title.to_owned(),
            site_id,
            url_id,
            title_id,
        });
        Ok((Some(site_id), url_id, title_id))
    }
}

/// How far the wall clock moved beyond the monotonic clock between a
/// reference point `(ts_ms, mono_ms)` and `hb`. Positive: the wall clock
/// moved forward.
fn clock_skew(ts_ms: i64, mono_ms: u64, hb: &Heartbeat) -> i64 {
    let mono_delta = i64::try_from(hb.mono_ms.saturating_sub(mono_ms)).unwrap_or(i64::MAX);
    hb.ts_ms.saturating_sub(ts_ms).saturating_sub(mono_delta)
}

#[cfg(test)]
mod tests;
