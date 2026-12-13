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
//! connection, which tests open in memory.

pub mod away;
pub mod background;
pub mod journal;
pub mod live;
pub mod main_track;
pub mod merger;
pub mod pending;
pub mod presence;
pub mod side_tracks;
pub mod state;
pub mod time_guard;

use background::BgRef;
use tracker_base::browsers::names_of;
use tracker_base::model::{
    AppId, AwayReason, Heartbeat, IdleRules, Layer, PassiveReason, SampleKey, Segment, SiteId,
    State, SystemEvent, TitleId, UrlId, WindowInfo,
};
use tracker_base::web::url::{Normalized, QueryAllowlist, normalize};
use tracker_browser::tabs::{Attribution, BrowserTabs};
use tracker_store::Result;
use tracker_store::SegmentStore;

use tracker_browser::hub::BrowserEvent;
use tracker_signals::input::recent_synthetic_age;

pub use away::AwayFlags;
pub use journal::FLUSH_INTERVAL_MS;
use journal::Journal;
pub use live::PENDING_SHOW_MS;
use main_track::MainTrack;
pub use merger::{MERGE_GAP_MS, Merge, Merger};
pub use pending::{Pending, PendingRun};
use presence::{AwayChange, Presence};
use side_tracks::SideTracks;
pub use state::{Eval, Phase, StateMachine};
pub use time_guard::{CLOCK_JUMP_MS, UNKNOWN_AWAY_GAP_MS};
use time_guard::{Moment, Since, TimeGuard};

/// Default passive cap (SPEC §4.2.1): idle time is `afk` once the last input
/// is longer ago than this.
pub const DEFAULT_PASSIVE_CAP_MS: i64 =
    tracker_store::settings::DEFAULT_PASSIVE_CAP_H as i64 * 3_600_000;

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
    journal: Journal<S>,
    main: MainTrack,
    side: SideTracks,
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
    time: TimeGuard,
    presence: Presence,
    /// The current focus (app, alias, private, desktop or away) and since
    /// when, for the live "Now" bar.
    focus: Option<live::Focus>,
    /// Session chains per app for the overlay's session rule (task 3.12.1).
    sessions: live::Sessions,
    /// What the browser extensions last reported (SPEC §7.4).
    browsers: BrowserTabs,
    /// Query keys kept per domain (SPEC §5.1).
    allowlist: QueryAllowlist,
    tab: Option<CachedTab>,
    /// The tab shown in front on this tick, if a browser with an extension is.
    front_tab: Option<i64>,
}

impl<S: SegmentStore> Collector<S> {
    pub fn new(store: S) -> Self {
        Self {
            journal: Journal::new(store),
            main: MainTrack::default(),
            side: SideTracks::default(),
            window: None,
            state: StateMachine::new(),
            rules: None,
            passive_cap_ms: DEFAULT_PASSIVE_CAP_MS,
            idle_logged: None,
            pending: Pending::new(),
            time: TimeGuard::default(),
            presence: Presence::default(),
            focus: None,
            sessions: live::Sessions::default(),
            browsers: BrowserTabs::default(),
            allowlist: QueryAllowlist::default(),
            tab: None,
            front_tab: None,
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
        &self.journal.store
    }

    /// The segment currently being extended.
    pub fn open_segment(&self) -> Option<&Segment> {
        self.main.open()
    }

    /// Processes one heartbeat: evaluates its state and key and merges it.
    /// On the threshold-crossing tick the pending time is rewritten first.
    /// Every [`FLUSH_INTERVAL_MS`] the batched writes are flushed, even if
    /// processing this heartbeat failed.
    pub fn on_heartbeat(&mut self, hb: &Heartbeat) -> Result<()> {
        let processed = self.process_heartbeat(hb);
        let flushed = if self.journal.is_due(hb.mono_ms) {
            self.rules = None;
            self.flush()
        } else {
            Ok(())
        };
        processed.and(flushed)
    }

    fn process_heartbeat(&mut self, hb: &Heartbeat) -> Result<()> {
        if self.time.is_late(hb) {
            tracing::debug!("heartbeat sampled before the last system event dropped");
            return Ok(());
        }
        if self.presence.is_paused() {
            return Ok(());
        }
        self.close_gap(hb)?;
        if hb.ts_ms < self.main.floor_ms() {
            tracing::debug!("heartbeat before the end of stored time dropped");
            return Ok(());
        }
        if let Some(reason) = self.presence.away_reason() {
            return self.merge(self.main.sample_start(hb.ts_ms), SampleKey::away(reason));
        }
        let (mut key, window_signals) = self.sample_key(hb)?;
        let rules = self.idle_rules(key.app_id)?;
        let input_ms = self.presence.input_ms(hb);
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
        let ts_ms = self.main.sample_start(hb.ts_ms);
        if key.state == State::Active {
            self.pending.push(ts_ms, key, signal);
        }
        self.merge(ts_ms, key)?;
        if key.state == State::Passive {
            self.main.add_reason(signal);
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
        let picks = background::pick(hb, &browsers, self.front_tab, &self.side);
        let watch = self.push_background(Layer::BgWatch, picks.watch, ts_ms);
        let audio = self.push_background(Layer::BgAudio, picks.audio, ts_ms);
        self.browsers = browsers;
        watch.and(audio)
    }

    fn push_background(
        &mut self,
        layer: Layer,
        picked: Option<BgRef<'_>>,
        ts_ms: i64,
    ) -> Result<()> {
        let Some(r) = picked else { return Ok(()) };
        let known = self.side.track(layer).and_then(|t| t.known_key(&r));
        let key = match known {
            Some(key) => key,
            None => self.background_key(layer, &r, ts_ms)?,
        };
        let Some(track) = self.side.track(layer) else {
            return Ok(());
        };
        if known.is_none() {
            track.remember(&r, key);
        }
        let closed = track.push(ts_ms, key, r.reason())?;
        self.journal.queue(closed);
        Ok(())
    }

    fn background_key(&mut self, layer: Layer, r: &BgRef<'_>, now_ms: i64) -> Result<SampleKey> {
        let app = self
            .journal
            .store
            .app_id(r.exe_name, r.exe_path, r.description, now_ms)?;
        let (site_id, url_id, title_id) = match r.url {
            Some(url) => self.tab_ids(url, r.title)?,
            None if r.title.is_empty() => (None, None, None),
            None => (None, None, Some(self.journal.store.title_id(r.title)?)),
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
                let rules = self.journal.store.idle_rules(app)?;
                self.rules = Some((app, rules));
                Ok(rules)
            }
        }
    }

    /// Processes a lock/sleep/disconnect/end-session event or its reverse.
    ///
    /// Going away: pending time stays `active` (it is already stored so), the
    /// open segment is cut at the event time and an `away` segment starts
    /// there. A change of away reason (lock, then sleep) switches segments at
    /// the event time. Coming back: the `away` segment ends at the event
    /// time, and the event counts as input. A change is flushed at once.
    pub fn on_system_event(&mut self, ev: &SystemEvent) -> Result<()> {
        self.time.note_system_event(ev);
        let Some(AwayChange { before, after }) = self.presence.on_event(ev.kind, ev.ts_ms) else {
            return Ok(());
        };
        tracing::info!(event = ?ev.kind, ?before, ?after, "away state changed");
        if before.is_none() {
            self.pending.clear();
            self.journal.queue(self.side.end_at(ev.ts_ms));
        }
        self.main.cut_at(ev.ts_ms);
        if let Some(reason) = after {
            self.start_away(ev.ts_ms, reason)?;
        }
        self.flush()
    }

    /// True while tracking is paused.
    pub fn is_paused(&self) -> bool {
        self.presence.is_paused()
    }

    /// Pauses tracking at `ts_ms` (SPEC §6.6). As when going away, pending
    /// time stays `active`; the open segment ends at the pause and is
    /// written at once. Until [`Self::on_resume`] nothing is stored: the
    /// paused time has no segments ("No data"). Pausing again is a no-op.
    pub fn on_pause(&mut self, ts_ms: i64, mono_ms: u64) -> Result<()> {
        if !self.presence.pause() {
            return Ok(());
        }
        self.time.note_event(Moment { ts_ms, mono_ms });
        tracing::info!("tracking paused");
        self.pending.clear();
        self.journal.queue(self.side.end_at(ts_ms));
        self.main.cut_at(ts_ms);
        self.journal.queue(self.main.close());
        self.focus = None;
        self.flush()
    }

    /// Resumes tracking at `ts_ms`. Resuming counts as input, like leaving
    /// away; if the user is away (locked while paused), an `away` segment
    /// starts here instead. Resuming while not paused is a no-op.
    pub fn on_resume(&mut self, ts_ms: i64, mono_ms: u64) -> Result<()> {
        if !self.presence.resume(ts_ms) {
            return Ok(());
        }
        self.time.note_event(Moment { ts_ms, mono_ms });
        tracing::info!("tracking resumed");
        if let Some(reason) = self.presence.away_reason() {
            self.start_away(ts_ms, reason)?;
        }
        self.flush()
    }

    /// Handles what happened since the previous heartbeat (SPEC §2.3): a clock
    /// change starts a fresh segment; a hole is covered by the `away` segment
    /// while away, becomes `away/unknown` if it is long, and otherwise closes
    /// the open segment.
    fn close_gap(&mut self, hb: &Heartbeat) -> Result<()> {
        let is_away = self.presence.away_reason().is_some();
        match self.time.check(hb) {
            Since::Steady => {}
            Since::ClockJump { skew_ms } => self.on_clock_jump(hb.ts_ms, skew_ms),
            Since::Gap | Since::LongGap { .. } if is_away => {
                self.main.cut_at(hb.ts_ms);
            }
            // Pending time stays `active` as stored.
            Since::LongGap { start_ms } => {
                self.pending.clear();
                self.journal.queue(self.main.fill_hole(start_ms, hb.ts_ms)?);
            }
            Since::Gap => {
                self.journal.queue(self.main.close());
            }
        }
        Ok(())
    }

    /// The wall clock moved by `skew_ms` relative to the monotonic clock:
    /// close the open segment and forget pending time (it stays `active`,
    /// its times are on the old clock). After a backward jump, time up to
    /// the closed segment's end is already stored, so nothing new starts
    /// before it ([`MainTrack::floor_ms`]).
    fn on_clock_jump(&mut self, now_ms: i64, skew_ms: i64) {
        tracing::info!(skew_ms, "wall clock jumped: starting a fresh segment");
        self.pending.clear();
        self.journal.queue(self.side.end_at(i64::MAX));
        self.journal.queue(self.main.close());
        self.presence.on_clock_jump(now_ms);
    }

    /// Opens an `away` segment at `t_ms`, which is also what is in front now.
    fn start_away(&mut self, t_ms: i64, reason: AwayReason) -> Result<()> {
        self.journal.queue(self.main.start_away(t_ms, reason)?);
        if let Some(open) = self.main.open() {
            let focus = live::Focus::start(&open.key, open.start_ms);
            self.sessions.observe(&focus);
            self.focus = Some(focus);
        }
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
        let runs = segs.len();
        if let Some(last) = self.journal.replace(segs)? {
            self.main.replaced_by(last);
        }
        tracing::debug!(runs, "pending time reclassified");
        Ok(())
    }

    fn merge(&mut self, ts_ms: i64, key: SampleKey) -> Result<()> {
        live::Focus::track(&mut self.focus, &key, ts_ms);
        if let Some(f) = &self.focus {
            self.sessions.observe(f);
        }
        self.journal.queue(self.main.push(ts_ms, key)?);
        Ok(())
    }

    /// Writes everything batched (closed segments, the open segments'
    /// current ends) in one transaction. On error the batch is kept and
    /// retried by the next flush.
    pub fn flush(&mut self) -> Result<()> {
        let open = self.side.to_write().chain(self.main.to_write());
        for w in self.journal.write(open.cloned().collect())? {
            match self.side.track(w.layer) {
                Some(track) => track.written(w.id, w.end_ms),
                None => self.main.written(w.id, w.end_ms),
            }
        }
        // The live snapshot's settled point cannot go further back.
        let pending = self.pending.runs().first().map(|r| r.start_ms);
        if let Some(settled) = self.journal.settled_ms(pending) {
            self.side.forget_before(settled);
        }
        Ok(())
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
        let attribution = if names_of(&w.exe_name).is_empty() {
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
        let app_id = self.journal.store.app_id(
            &w.exe_name,
            &w.exe_path,
            w.description.as_deref(),
            now_ms,
        )?;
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
            Some(self.journal.store.title_id(&w.title)?)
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
        let stored_title = tracker_base::web::title::strip_counter(title);
        let title_id = if stored_title.is_empty() {
            None
        } else {
            Some(self.journal.store.title_id(stored_title)?)
        };
        let Some(Normalized { site, url: norm }) = normalize(url, &self.allowlist) else {
            self.tab = None;
            return Ok((None, None, title_id));
        };
        let (site_id, url_id) = self.journal.store.url_ids(&site, norm.as_deref())?;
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

#[cfg(test)]
mod tests;
