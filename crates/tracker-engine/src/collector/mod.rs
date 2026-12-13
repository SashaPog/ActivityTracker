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
mod browser_stage;
pub mod dictionary;
pub mod gate;
pub mod idle_judge;
pub mod journal;
pub mod live;
pub mod main_track;
pub mod merger;
pub mod pending;
pub mod presence;
pub mod side_tracks;
pub mod state;
pub mod time_guard;

use tracker_base::draft::{Beside, Draft, Names};
use tracker_base::model::{
    AppId, AwayReason, Heartbeat, Layer, PassiveReason, SampleKey, Segment, State, SystemEvent,
};
use tracker_base::web::url::QueryAllowlist;
use tracker_browser::hub::BrowserEvent;
use tracker_browser::tabs::BrowserTabs;
use tracker_store::Result;
use tracker_store::SegmentStore;

pub use away::AwayFlags;
use background::Background;
use dictionary::{Dictionary, Ids};
pub use idle_judge::DEFAULT_PASSIVE_CAP_MS;
use idle_judge::{Evidence, IdleJudge, Verdict};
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

/// Merges heartbeats into segments and writes them to a store.
#[derive(Debug)]
pub struct Collector<S> {
    journal: Journal<S>,
    main: MainTrack,
    side: SideTracks,
    dictionary: Dictionary,
    judge: IdleJudge,
    time: TimeGuard,
    presence: Presence,
    /// The current focus (app, alias, private, desktop or away) and since
    /// when, for the live "Now" bar.
    focus: Option<live::Focus>,
    /// Session chains per app for the overlay's session rule (task 3.12.1).
    sessions: live::Sessions,
    /// What the browser extensions last reported (SPEC §7.4).
    browsers: BrowserTabs,
    background: Background,
}

impl<S: SegmentStore> Collector<S> {
    pub fn new(store: S) -> Self {
        Self {
            journal: Journal::new(store),
            main: MainTrack::default(),
            side: SideTracks::default(),
            dictionary: Dictionary::default(),
            judge: IdleJudge::default(),
            time: TimeGuard::default(),
            presence: Presence::default(),
            focus: None,
            sessions: live::Sessions::default(),
            browsers: BrowserTabs::default(),
            background: Background::default(),
        }
    }

    /// Sets the query keys kept per domain (the `url.query_allowlist`
    /// setting over the defaults).
    pub fn set_query_allowlist(&mut self, allowlist: QueryAllowlist) {
        self.dictionary.set_query_allowlist(allowlist);
    }

    /// Sets the passive cap (the `afk.passive_cap_h` setting).
    pub fn set_passive_cap_hours(&mut self, hours: u32) {
        self.judge.set_passive_cap_hours(hours);
    }

    /// Records what a browser extension said; used from the next heartbeat.
    pub fn on_browser_event(&mut self, ev: &BrowserEvent) {
        self.browsers.on_event(ev);
    }

    pub fn store(&self) -> &S {
        &self.journal.store
    }

    /// Processes one heartbeat: evaluates its state and key and merges it.
    /// On the threshold-crossing tick the pending time is rewritten first.
    /// Every [`FLUSH_INTERVAL_MS`] the batched writes are flushed, even if
    /// processing this heartbeat failed.
    pub fn on_heartbeat(&mut self, hb: &Heartbeat) -> Result<()> {
        let processed = self.process_heartbeat(hb);
        let flushed = if self.journal.is_due(hb.mono_ms) {
            self.judge.forget_rules();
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
        let mut draft = Draft::new(hb);
        browser_stage::run(&mut self.browsers, hb, &mut draft);
        self.background.run(hb, &mut draft);
        let front = self.ids(Layer::Main, draft.front.take(), hb.ts_ms)?;
        let verdict = self.judge(hb, front.app, draft.signals)?;
        let key = front.key(Layer::Main, verdict.state);
        let rewritten = if verdict.crossing {
            self.rewrite_pending()
        } else {
            Ok(())
        };
        // After the rewrite, which may have replaced the open segment.
        let ts_ms = self.main.sample_start(hb.ts_ms);
        if key.state == State::Active {
            self.judge.add_pending(ts_ms, key, verdict.signal);
        }
        self.merge(ts_ms, key)?;
        if key.state == State::Passive {
            self.main.add_reason(verdict.signal);
        }
        rewritten.and(self.record_beside(draft, ts_ms))
    }

    /// The ids of what the gate lets through; the desktop has none.
    fn ids(&mut self, layer: Layer, names: Option<Names<'_>>, now_ms: i64) -> Result<Ids> {
        let Some(names) = names else {
            return Ok(Ids::default());
        };
        let store = &mut self.journal.store;
        self.dictionary
            .ids(store, layer, &gate::clear(names), now_ms)
    }

    /// Active, passive or AFK, with `app` in front.
    fn judge(
        &mut self,
        hb: &Heartbeat,
        app: Option<AppId>,
        signals: PassiveReason,
    ) -> Result<Verdict> {
        let rules = self.judge.rules(&mut self.journal.store, app)?;
        let verdict = self.judge.judge(&Evidence {
            now_ms: hb.ts_ms,
            input_ms: self.presence.input_ms(hb),
            rules,
            signals,
        });
        self.judge.log(hb, &verdict);
        Ok(verdict)
    }

    /// Adds what plays beside the window in front to its layers (SPEC §3.3).
    fn record_beside(&mut self, draft: Draft<'_>, ts_ms: i64) -> Result<()> {
        let watch = self.push_beside(Layer::BgWatch, draft.watch, ts_ms);
        let audio = self.push_beside(Layer::BgAudio, draft.audio, ts_ms);
        watch.and(audio)
    }

    fn push_beside(&mut self, layer: Layer, beside: Option<Beside<'_>>, ts_ms: i64) -> Result<()> {
        let Some(Beside { names, reason }) = beside else {
            return Ok(());
        };
        let ids = self.ids(layer, Some(names), ts_ms)?;
        if let Some(track) = self.side.track(layer) {
            let closed = track.push(ts_ms, ids.key(layer, State::Passive), reason)?;
            self.journal.queue(closed);
        }
        Ok(())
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
            self.judge.forget_pending();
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
        self.judge.forget_pending();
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
                self.judge.forget_pending();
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
        self.judge.forget_pending();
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

    /// The retroactive rewrite on the crossing tick (SPEC §4.3): the pending
    /// time since the last input becomes `afk`/`passive` in one transaction.
    /// Its last segment becomes the open one, so the crossing sample extends
    /// it. If that fails, the rewrite is tried again by each [`Self::flush`].
    fn rewrite_pending(&mut self) -> Result<()> {
        if !self.judge.plan_rewrite()? {
            return Ok(());
        }
        self.write_batch()?;
        if let Some(last) = self.store_rewrite()? {
            self.main.replaced_by(last);
        }
        Ok(())
    }

    /// Stores the planned rewrite, after [`Self::write_batch`]. Returns its
    /// last segment.
    fn store_rewrite(&mut self) -> Result<Option<Segment>> {
        let segs = self.judge.rewrite();
        if segs.is_empty() {
            return Ok(None);
        }
        let last = self.journal.replace(segs)?;
        tracing::debug!(runs = segs.len(), "pending time reclassified");
        self.judge.rewritten();
        Ok(last)
    }

    fn merge(&mut self, ts_ms: i64, key: SampleKey) -> Result<()> {
        live::Focus::track(&mut self.focus, &key, ts_ms);
        if let Some(f) = &self.focus {
            self.sessions.observe(f);
        }
        self.journal.queue(self.main.push(ts_ms, key)?);
        Ok(())
    }

    /// Writes everything batched, then a rewrite that failed before. On error
    /// both are kept and retried by the next flush.
    pub fn flush(&mut self) -> Result<()> {
        self.write_batch()?;
        self.store_rewrite()?;
        Ok(())
    }

    /// Writes the closed segments and the open segments' current ends in one
    /// transaction.
    fn write_batch(&mut self) -> Result<()> {
        let open = self.side.to_write().chain(self.main.to_write());
        for w in self.journal.write(open.cloned().collect())? {
            match self.side.track(w.layer) {
                Some(track) => track.written(w.id, w.end_ms),
                None => self.main.written(w.id, w.end_ms),
            }
        }
        // The live snapshot's settled point cannot go further back.
        let pending = self.judge.pending_since_ms();
        if let Some(settled) = self.journal.settled_ms(pending) {
            self.side.forget_before(settled);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
