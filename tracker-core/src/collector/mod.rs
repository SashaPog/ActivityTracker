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
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::model::{Clock, FakeClock, Rect};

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
        last_input_ms: i64,
        /// Passive signals of the following heartbeats.
        audio: bool,
        fullscreen: bool,
        mic: bool,
        others: std::sync::Arc<[crate::model::AudioSource]>,
    }

    impl Harness {
        fn new() -> Self {
            Harness::with_store(open_in_memory().expect("db"))
        }
    }

    impl<S: SegmentStore> Harness<S> {
        fn with_store(store: S) -> Self {
            Self {
                clock: FakeClock::new(T0),
                collector: Collector::new(store),
                last_input_ms: T0,
                audio: false,
                fullscreen: false,
                mic: false,
                others: std::sync::Arc::default(),
            }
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
                last_synthetic_ms: None,
                audio_focused: self.audio,
                fullscreen: self.fullscreen,
                mic_active: self.mic,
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
    fn case16_a_silent_video_is_passive_whatever_is_in_front() {
        for (w, threshold) in [
            (chrome("Song - YouTube"), 300),
            (window("code.exe", "x"), 180),
            (window("aion2.exe", "Game"), 60),
        ] {
            let mut h = Harness::new();
            h.hello();
            h.tab("https://www.youtube.com/watch?v=a", "Song - YouTube");
            h.video(true);
            h.tick(Some(&w), true);
            h.ticks(threshold - 1, Some(&w), false);
            assert_eq!(
                h.states().last().expect("row").2,
                "active",
                "{}",
                w.exe_name
            );
            h.ticks(10, Some(&w), false);
            assert_eq!(
                h.states(),
                [st(0, threshold as i64 + 10, "passive", 8)],
                "{}",
                w.exe_name
            );
        }
    }

    /// Task 5.4.1, the owner's failed check 1: the extension says `playing`
    /// once, then only keepalives.
    #[test]
    fn seven_minutes_of_muted_video_in_the_focused_tab_are_passive() {
        let mut h = Harness::new();
        let w = chrome("Song - YouTube");
        h.hello();
        h.tab("https://www.youtube.com/watch?v=a", "Song - YouTube");
        h.ticks(10, Some(&w), true); // last input at 9 s
        h.video(true);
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

    /// Task 5.4.1, the owner's failed check 3: the browser on the other
    /// monitor reports `focus_none`, its video goes on.
    #[test]
    fn a_video_in_a_window_without_focus_is_passive_for_the_app_in_front() {
        let mut h = Harness::new();
        h.hello();
        h.tab("https://www.youtube.com/watch?v=a", "Song - YouTube");
        h.video(true);
        h.ticks(10, Some(&chrome("Song - YouTube")), true);
        h.browser(BrowserEventKind::Message(ExtMessage::FocusNone { ts: 0 }));
        let w = window("rustrover64.exe", "x");
        h.ticks(5, Some(&w), true); // last input at 14 s
        h.ticks(210, Some(&w), false);
        assert_eq!(
            h.states(),
            [
                st(0, 10, "active", 0),
                st(10, 14, "active", 0),
                st(14, 225, "passive", 8),
            ]
        );
    }

    #[test]
    fn case17_a_paused_fullscreen_video_is_afk() {
        let mut h = Harness::new();
        let w = chrome("Song - YouTube");
        h.hello();
        h.tab("https://www.youtube.com/watch?v=a", "Song - YouTube");
        h.video(true);
        // A background tab's music (process audio) does not count either.
        (h.fullscreen, h.audio) = (true, true);
        h.ticks(400, Some(&w), false);
        h.video(false);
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
        h.collector.set_passive_cap_hours(1);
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
    fn policy_none_ignores_every_signal_and_is_picked_up_while_running() {
        let mut h = Harness::new();
        let w = window("vlc.exe", "x");
        h.hello();
        h.video(true);
        (h.audio, h.mic, h.fullscreen) = (true, true, true);
        h.ticks(200, Some(&w), false);
        h.collector
            .store()
            .execute("UPDATE apps SET passive_policy = 'none'", [])
            .expect("policy");
        h.ticks(20, Some(&w), false);
        let states = h.states();
        assert_eq!(states.len(), 2, "{states:?}");
        assert_eq!((states[0].2.as_str(), states[0].3), ("passive", 15));
        assert!(states[0].1 <= 211, "within one flush: {states:?}");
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
        h.ticks(5, Some(&w), true); // past the next flush: picked up
        h.ticks(29, Some(&w), false);
        assert_eq!(h.states(), [st(0, 44, "active", 0)], "under 30 s");
        h.ticks(5, Some(&w), false);
        assert_eq!(h.states(), [st(0, 14, "active", 0), st(14, 49, "afk", 0)]);
    }

    #[test]
    fn the_desktop_follows_the_global_threshold_setting() {
        let mut h = Harness::new();
        let t = crate::db::settings::AfkThresholds {
            default_s: 60,
            ..Default::default()
        };
        crate::db::settings::set_afk_thresholds(h.collector.store(), t).expect("settings");
        h.tick(None, true);
        h.ticks(70, None, false);
        assert_eq!(h.states(), [st(0, 71, "afk", 0)]);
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
        let conn = std::mem::replace(
            &mut h.collector,
            Collector::new(open_in_memory().expect("db")),
        )
        .store;
        h.collector = Collector::new(conn);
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
        fail: bool,
    }

    impl CountingStore {
        fn new() -> Self {
            Self {
                conn: open_in_memory().expect("db"),
                writes: 0,
                fail: false,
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

        fn idle_rules(&mut self, app: Option<AppId>) -> Result<IdleRules> {
            self.counted(|c| c.idle_rules(app))
        }

        fn title_id(&mut self, text: &str) -> Result<TitleId> {
            self.counted(|c| c.title_id(text))
        }

        fn url_ids(&mut self, site: &str, url: Option<&str>) -> Result<(SiteId, Option<UrlId>)> {
            self.counted(|c| c.url_ids(site, url))
        }

        fn write_segments(&mut self, segs: &[Segment]) -> Result<Vec<SegmentId>> {
            if self.fail {
                return Err(crate::error::Error::Invariant("disk full".into()));
            }
            self.counted(|c| c.write_segments(segs))
        }

        fn replace_segments(&mut self, segs: &[Segment]) -> Result<Vec<SegmentId>> {
            self.counted(|c| c.replace_segments(segs))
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
        h.collector.store.fail = true;
        h.ticks(6, Some(&b), true); // no flush due before 10 s
        assert!(h.try_tick(Some(&b), true).is_err(), "the 10 s flush fails");
        h.ticks(5, Some(&a), true);
        h.collector.store.fail = false;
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
            audio_focused: false,
            fullscreen: false,
            mic_active: false,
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

    use crate::browser::protocol::AudibleTab;
    use crate::model::{AudioSource, SideWindow};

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
        start: i64,
        end: i64,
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
        let mut h = Harness::new();
        let code = window("code.exe", "x");
        h.others = [source(
            "vlc.exe",
            &[(8, 2, 10, "Playlist"), (9, 2, 50, "Film")],
        )]
        .into();
        h.ticks(25, Some(&code), true); // two flushes in between
        assert_eq!(
            h.bg_rows(),
            [bg("bg_watch", 0, 25, "vlc.exe", None, Some("Film"))],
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
    fn sound_without_a_window_on_another_monitor_is_bg_audio() {
        let mut h = Harness::new();
        let code = window("code.exe", "x");
        // Behind the editor, then minimized: the same time goes on.
        h.others = [source("music.exe", &[(9, 1, 50, "Song A")])].into();
        h.ticks(5, Some(&code), true);
        h.others = [source("chat.exe", &[]), source("music.exe", &[])].into();
        h.ticks(5, Some(&code), true);
        assert_eq!(
            h.bg_rows(),
            [bg("bg_audio", 0, 10, "music.exe", None, None)],
            "one at a time: the one already playing"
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
                bg("bg_audio", 0, 15, "music.exe", None, None),
                bg("bg_audio", 20, 22, "music.exe", None, None),
            ]
        );
    }

    #[test]
    fn the_app_in_front_is_not_its_own_background() {
        let mut h = Harness::new();
        let mut vlc = source("vlc.exe", &[(1, 1, 50, "Film"), (2, 2, 10, "Playlist")]);
        vlc.focused = true;
        h.others = [vlc].into();
        h.ticks(5, Some(&window("vlc.exe", "Film")), true);
        assert_eq!(h.bg_rows(), []);
    }

    #[test]
    fn background_stops_while_away_and_paused() {
        let mut h = Harness::new();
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
                bg("bg_audio", 0, 5, "music.exe", None, None),
                bg("bg_audio", 10, 15, "music.exe", None, None),
                bg("bg_audio", 20, 25, "music.exe", None, None),
            ]
        );
    }

    #[test]
    fn background_goes_on_while_passive_and_afk() {
        let mut h = Harness::new();
        let code = window("code.exe", "x");
        h.others = [source("music.exe", &[])].into();
        h.tick(Some(&code), true);
        h.ticks(299, Some(&code), false);
        assert_eq!(
            h.bg_rows(),
            [bg("bg_audio", 0, 300, "music.exe", None, None)]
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
        let mut h = Harness::new();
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
                0,
                5,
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
        let mut h = Harness::new();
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
            rows.iter().all(|r| r.4.as_deref() == Some("youtube.com")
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
    #[test]
    fn music_players_are_never_watched() {
        let code = window("code.exe", "x");
        for exe in ["spotify.exe", "foobar2000.exe", "aimp.exe"] {
            let mut h = Harness::new();
            h.others = [source(exe, &[(9, 2, 50, "Song")])].into();
            h.ticks(5, Some(&code), true);
            assert_eq!(h.bg_rows(), [bg("bg_audio", 0, 5, exe, None, None)]);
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
                let stored = crate::stats::stats_background(
                    h.collector.store(),
                    crate::stats::TimeRange {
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
            let audio_s: i64 = h
                .bg_rows()
                .iter()
                .filter(|r| r.0 == "bg_audio")
                .map(|r| r.2 - r.1)
                .sum();
            assert_eq!(audio_s, 120);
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

    /// The owner's case (task 5.6.1): idle in another app, a video can be
    /// seen: passive from the threshold of the app in front on, and watched.
    #[test]
    fn a_visible_video_is_watched_and_makes_idle_time_passive() {
        let mut h = with_chrome();
        let code = window("code.exe", "x");
        h.video(true);
        h.playing(&[(FILM, true, true)]);
        h.tick(Some(&code), true); // the last input, at 1 s
        h.ticks(170, Some(&code), false);
        let state = |h: &Harness| h.collector.open_segment().map(|s| s.key.state);
        assert_eq!(state(&h), Some(State::Active), "pending until 180 s");
        h.ticks(30, Some(&code), false);
        assert_eq!(state(&h), Some(State::Passive));
        assert_eq!(layers(&h.bg_rows()), [("bg_watch", 1, 202)]);
    }

    #[test]
    fn with_an_extension_unreported_browser_sound_is_not_recorded() {
        // E.g. an incognito window: neither its sound nor its title.
        let code = window("code.exe", "x");
        let w = (9, 2, 50, "Secret - Google Chrome");
        let mut h = Harness::new();
        h.hello();
        h.others = [source("chrome.exe", &[w])].into();
        h.ticks(5, Some(&code), true);
        assert_eq!(h.bg_rows(), []);
        // No extension: nothing says whether a video plays, so it is sound.
        h.browser(BrowserEventKind::Disconnected);
        h.ticks(5, Some(&code), true);
        assert_eq!(
            h.bg_rows(),
            [bg("bg_audio", 5, 10, "chrome.exe", None, None)]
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

        /// Runs the script; with `background`, a player is heard on
        /// another monitor and one without a window.
        fn run(ops: &[Op], background: bool) -> Harness {
            let windows = [
                None,
                Some(window("code.exe", "a.rs - Code")),
                Some(window("code.exe", "b.rs - Code")),
                Some(window("aion2.exe", "Game")),
            ];
            let mut h = Harness::new();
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
    fn stored_secs(conn: &Connection, until: i64) -> crate::stats::Summary {
        crate::stats::stats_summary(
            conn,
            crate::stats::TimeRange {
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
        use crate::stats::{TimeRange, live_overlay, stats_blocks, stats_summary};
        let tz = chrono::FixedOffset::east_opt(0).expect("utc");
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
        let all = crate::stats::TimeRange {
            from_ms: T0,
            to_ms: T0 + 3_600_000,
        };
        let b = crate::stats::stats_blocks(h.collector.store(), all).expect("blocks");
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
        assert!(h.collector.is_paused());
        h.resume();
        h.resume();
        assert!(!h.collector.is_paused());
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
            audio_focused: false,
            fullscreen: false,
            mic_active: false,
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

    use crate::browser::hub::BrowserEventKind;
    use crate::browser::protocol::ExtMessage;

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
            self.collector.on_browser_event(&ev);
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
        let mut h = Harness::new();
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
    fn two_videos_in_one_tab_are_two_urls() {
        let mut h = Harness::new();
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
        let mut h = Harness::new();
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
        let mut h = Harness::new();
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
        let mut h = Harness::new();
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
        let mut h = Harness::new();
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
        let mut h = Harness::new();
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
        let mut h = Harness::new();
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
        let mut h = Harness::new();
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
}
