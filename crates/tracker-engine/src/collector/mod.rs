//! The collector: turns heartbeats into samples and samples into stored
//! segments (SPEC §1, §3).
//!
//! [`Collector`] only calls its parts in the right order; each part has one
//! job and describes its rules:
//!
//! 1. [`time_guard`]: is this heartbeat usable, what happened since the last?
//! 2. [`presence`]: is the user there, is tracking on?
//! 3. The stages of the modules add what they know to the [`Draft`].
//! 4. [`gate`]: what of it may be stored? [`dictionary`]: its ids.
//! 5. [`idle_judge`]: active, passive or AFK, and how to rewrite the time
//!    since the last input.
//! 6. [`main_track`], [`side_tracks`]: the open segments.
//! 7. [`journal`]: batches, transactions, what is settled.
//! 8. [`live`]: what the UI sees before it is stored.
//!
//! Storage is behind [`SegmentStore`]; the real implementation is a SQLite
//! connection, which tests open in memory.

pub mod away;
pub mod config;
pub mod dictionary;
pub mod gate;
pub mod health;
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

use tracker_base::draft::{Beside, Draft};
use tracker_base::live::LiveSnapshot;
use tracker_base::model::{AwayReason, Heartbeat, Layer, SampleKey, Segment, State, SystemEvent};
use tracker_base::stage::Stage;
use tracker_store::Result;
use tracker_store::SegmentStore;

pub use away::AwayFlags;
pub use config::Config;
use dictionary::Dictionary;
use health::Health;
pub use health::record_again;
pub use idle_judge::DEFAULT_PASSIVE_CAP_MS;
use idle_judge::{Evidence, IdleJudge};
pub use journal::FLUSH_INTERVAL_MS;
use journal::Journal;
pub use live::PENDING_SHOW_MS;
use live::{Held, LiveView};
use main_track::MainTrack;
pub use merger::{MERGE_GAP_MS, Merge, Merger};
pub use pending::{Pending, PendingRun};
use presence::{AwayChange, Presence};
use side_tracks::SideTracks;
pub use state::{Eval, Phase, StateMachine};
pub use time_guard::{CLOCK_JUMP_MS, UNDO_WINDOW_MS, UNKNOWN_AWAY_GAP_MS};
use time_guard::{Moment, Since, TimeGuard, Undo};

/// Merges heartbeats into segments and writes them to a store.
#[derive(Debug)]
pub struct Collector<S> {
    journal: Journal<S>,
    main: MainTrack,
    side: SideTracks,
    dictionary: Dictionary,
    policy: gate::Policy,
    judge: IdleJudge,
    time: TimeGuard,
    presence: Presence,
    live: LiveView,
    health: Health,
    /// Wall time of the first heartbeat or pause: until this run writes
    /// something, all stored time lies before it.
    started_ms: Option<i64>,
    /// What the modules add to each sample, in this order.
    stages: Vec<Box<dyn Stage>>,
}

impl<S: SegmentStore> Collector<S> {
    /// `stages` is what the modules that are on add to each sample, in this
    /// order. Without any it records what the sampler saw. Nothing new starts
    /// before the time already stored, also after a restart (SPEC §2.3).
    pub fn new(mut store: S, stages: Vec<Box<dyn Stage>>, config: Config) -> Self {
        let stored_end = store.stored_end_ms().unwrap_or_else(|e| {
            tracing::warn!(error = %e, "end of stored time not read");
            None
        });
        Self {
            journal: Journal::new(store),
            main: main_track::track_after(stored_end.unwrap_or(i64::MIN)),
            side: SideTracks::default(),
            dictionary: Dictionary::new(config.policy.allowlist.clone()),
            policy: config.policy,
            judge: IdleJudge::new(config.passive_cap_h),
            time: TimeGuard::default(),
            presence: Presence::default(),
            live: LiveView::default(),
            health: Health::default(),
            started_ms: None,
            stages,
        }
    }

    /// Goes by `config` from the next heartbeat on. What is recorded stays.
    pub fn configure(&mut self, config: Config) {
        self.judge.configure(config.passive_cap_h);
        // Without the last names: their addresses may be cut differently now.
        self.dictionary = Dictionary::new(config.policy.allowlist.clone());
        self.policy = config.policy;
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
        self.health.note_heartbeat(&processed);
        let flushed = if self.journal.is_due(hb.mono_ms) {
            self.flush()
        } else {
            Ok(())
        };
        processed.and(flushed)
    }

    fn process_heartbeat(&mut self, hb: &Heartbeat) -> Result<()> {
        self.started_ms.get_or_insert(hb.ts_ms);
        if self.time.is_late(hb) {
            tracing::debug!("heartbeat sampled before the last system event dropped");
            return Ok(());
        }
        if self.presence.is_paused() {
            return Ok(());
        }
        self.close_gap(hb)?;
        if self.health.drops(hb.ts_ms, self.main.floor_ms()) {
            tracing::debug!("heartbeat before the end of stored time dropped");
            return Ok(());
        }
        if let Some(reason) = self.presence.away_reason() {
            return self.merge(self.main.sample_start(hb.ts_ms), SampleKey::away(reason));
        }
        let mut draft = Draft::new(hb);
        for stage in &mut self.stages {
            stage.run(hb, &mut draft);
        }
        let front = draft.front.take().map(|n| gate::clear(n, &self.policy));
        let store = &mut self.journal.store;
        let ids = self
            .dictionary
            .ids(store, Layer::Main, front.as_ref(), hb.ts_ms)?;
        let evidence = Evidence {
            hb,
            app: ids.app,
            input_ms: self.presence.input_ms(hb),
            signals: draft.signals,
        };
        let verdict = self.judge.judge(store, &evidence)?;
        // If it fails, every flush tries it again.
        let rewritten = if verdict.planned {
            self.write().map(|last| self.main.replaced_by(last))
        } else {
            Ok(())
        };
        let key = ids.key(Layer::Main, verdict.state);
        // After the rewrite, which may have replaced the open segment.
        let ts_ms = self.main.sample_start(hb.ts_ms);
        if key.state == State::Active {
            self.judge.add_pending(ts_ms, key, verdict.signal);
        }
        self.merge(ts_ms, key)?;
        if key.state == State::Passive {
            self.main.add_reason(verdict.signal);
        }
        let watch = self.push_beside(Layer::BgWatch, draft.watch, ts_ms);
        let audio = self.push_beside(Layer::BgAudio, draft.audio, ts_ms);
        rewritten.and(watch).and(audio)
    }

    /// Adds what plays beside the window in front to a layer (SPEC §3.3).
    fn push_beside(&mut self, layer: Layer, beside: Option<Beside<'_>>, ts_ms: i64) -> Result<()> {
        let Some(Beside { names, reason }) = beside else {
            return Ok(());
        };
        let cleared = gate::clear(names, &self.policy);
        let store = &mut self.journal.store;
        let ids = self.dictionary.ids(store, layer, Some(&cleared), ts_ms)?;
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

    /// Pauses tracking at `ts_ms` (SPEC §6.6). As when going away, pending
    /// time stays `active`; the open segment ends at the pause and is
    /// written at once. Until [`Self::on_resume`] nothing is stored: the
    /// paused time has no segments ("No data"). Pausing again is a no-op.
    pub fn on_pause(&mut self, ts_ms: i64, mono_ms: u64) -> Result<()> {
        if !self.presence.pause() {
            return Ok(());
        }
        self.started_ms.get_or_insert(ts_ms);
        self.time.note_event(Moment { ts_ms, mono_ms });
        tracing::info!("tracking paused");
        self.judge.forget_pending();
        self.journal.queue(self.side.end_at(ts_ms));
        self.main.cut_at(ts_ms);
        self.journal.queue(self.main.close());
        self.live.on_pause();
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
    /// the open segment. Nothing new starts before the end of a closed one
    /// ([`MainTrack::floor_ms`]), also after the clock went back.
    fn close_gap(&mut self, hb: &Heartbeat) -> Result<()> {
        let is_away = self.presence.away_reason().is_some();
        match self.time.check(hb) {
            Since::Steady => {}
            // Pending time stays `active`, its times are on the old clock.
            Since::ClockJump { skew_ms } => {
                tracing::info!(skew_ms, "wall clock jumped: starting a fresh segment");
                self.judge.forget_pending();
                self.journal.queue(self.side.end_at(i64::MAX));
                self.journal.queue(self.main.close());
                self.presence.on_clock_jump(hb.ts_ms);
                let end = self.main.floor_ms();
                if let Some(undo) = self.time.note_jump(hb, skew_ms, end) {
                    self.flush()?;
                    take_back(&mut self.journal, &mut self.main, undo)?;
                    self.side.forget_before(i64::MAX);
                    self.live.on_pause(); // what is in front starts anew
                }
            }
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

    /// Opens an `away` segment at `t_ms`, which is also what is in front now.
    fn start_away(&mut self, t_ms: i64, reason: AwayReason) -> Result<()> {
        self.journal.queue(self.main.start_away(t_ms, reason)?);
        if let Some(open) = self.main.open() {
            self.live.on_away(open);
        }
        Ok(())
    }

    fn merge(&mut self, ts_ms: i64, key: SampleKey) -> Result<()> {
        self.live.on_sample(&key, ts_ms);
        self.journal.queue(self.main.push(ts_ms, key)?);
        Ok(())
    }

    /// Writes everything that waits. On error it is kept and retried by the
    /// next flush.
    pub fn flush(&mut self) -> Result<()> {
        self.write().map(drop)
    }

    /// Writes the closed segments and the open segments' current ends in one
    /// transaction, then the retroactive rewrite if one is planned (SPEC §4.3)
    /// in another. Returns the last segment of the rewrite.
    fn write(&mut self) -> Result<Option<Segment>> {
        let open = self.side.to_write().chain(self.main.to_write());
        let written = self.journal.write(open.cloned().collect());
        self.health.note_write(&written);
        for w in written? {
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
        let last = self.journal.replace(self.judge.rewrite())?;
        self.judge.rewritten();
        Ok(last)
    }

    /// The live time not yet settled in the database.
    pub fn live_snapshot(&self) -> LiveSnapshot {
        self.live.snapshot(&Held {
            queued: self.journal.queued(),
            open: self.main.open(),
            pending: self.judge.pending(),
            side: &self.side,
            stored_until_ms: self.journal.stored_until_ms(),
            floor_ms: self.main.floor_ms(),
            started_ms: self.started_ms.unwrap_or(0),
            trouble: self.health.trouble(),
        })
    }
}

/// The wall clock was ahead for a while and is right again: what was recorded
/// meanwhile moves to when it happened, so recording goes on. Everything has
/// to be written before.
fn take_back<S: SegmentStore>(
    journal: &mut Journal<S>,
    main: &mut MainTrack,
    undo: Undo,
) -> Result<()> {
    journal.move_back(undo.from_ms, undo.by_ms)?;
    main.move_back(undo.from_ms, undo.by_ms);
    tracing::info!(by_ms = undo.by_ms, "time on the wrong clock moved back");
    Ok(())
}

#[cfg(test)]
mod tests;
