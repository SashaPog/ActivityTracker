//! The collector thread: takes the messages in order, one at a time, which
//! keeps the collector free of locks.

use std::fmt::Display;
use std::sync::mpsc;

use rusqlite::Connection;
use tracker_base::pause::{Pause, PauseSwitch};

use super::CollectorMsg;
use crate::collector::{Collector, convert_past, record_again};

pub(super) struct CollectorLoop<'a> {
    collector: Collector<Connection>,
    pause: &'a PauseSwitch,
    /// Heartbeats and events that could not be stored so far.
    failures: u64,
}

impl<'a> CollectorLoop<'a> {
    pub(super) fn new(collector: Collector<Connection>, pause: &'a PauseSwitch) -> Self {
        Self {
            collector,
            pause,
            failures: 0,
        }
    }

    /// Runs until every sender is gone, then writes what is left.
    pub(super) fn run(mut self, messages: &mpsc::Receiver<CollectorMsg>) {
        for msg in messages {
            self.handle(msg);
        }
        log_error("final flush failed", self.collector.flush());
    }

    /// The requester of an answer may have timed out and gone.
    fn handle(&mut self, msg: CollectorMsg) {
        match msg {
            CollectorMsg::Heartbeat(hb) => {
                let stored = self.collector.on_heartbeat(&hb);
                self.count_failure("heartbeat", stored);
            }
            CollectorMsg::Event(ev) => {
                let stored = self.collector.on_system_event(&ev);
                self.count_failure(&format!("system event {:?}", ev.kind), stored);
            }
            CollectorMsg::Flush(ack) => {
                log_error("requested flush failed", self.collector.flush());
                let _ = ack.try_send(());
            }
            CollectorMsg::Configure(config) => self.collector.configure(config),
            CollectorMsg::Snapshot(reply) => {
                let _ = reply.try_send(self.collector.live_snapshot());
            }
            CollectorMsg::Pause {
                ts_ms,
                mono_ms,
                pause,
            } => {
                log_error("pause not stored", self.collector.on_pause(ts_ms, mono_ms));
                self.store_pause(Some(pause));
            }
            CollectorMsg::Resume { ts_ms, mono_ms } => self.resume(ts_ms, mono_ms),
            CollectorMsg::ConvertPast { rules, reply } => {
                let done = convert_past(&mut self.collector, &rules);
                let _ = reply.try_send(done.as_ref().ok().copied());
                log_error("past data not converted", done.map(drop));
            }
            CollectorMsg::RecordAgain { ts_ms, reply } => {
                let done = record_again(&mut self.collector, ts_ms);
                let _ = reply.try_send(done.is_ok());
                log_error("rows ahead not removed", done);
            }
        }
    }

    /// A pause set after this resume was sent wins (it raced the sampler
    /// ending the previous one).
    fn resume(&mut self, ts_ms: i64, mono_ms: u64) {
        if self.pause.get().is_some() {
            return;
        }
        log_error(
            "resume not stored",
            self.collector.on_resume(ts_ms, mono_ms),
        );
        self.store_pause(None);
    }

    /// Keeps the pause across restarts; a failure only loses that.
    fn store_pause(&self, pause: Option<Pause>) {
        let stored = tracker_store::settings::set_paused_until(self.collector.store(), pause);
        log_error("pause setting not stored", stored);
    }

    fn count_failure<E: Display>(&mut self, what: &str, stored: Result<(), E>) {
        if let Err(e) = stored {
            self.failures += 1;
            tracing::warn!(error = %e, failures = self.failures, "{what} not stored");
        }
    }
}

/// Error texts carry no titles: SQLite reports constraint names, not values.
fn log_error<E: Display>(what: &str, result: Result<(), E>) {
    if let Err(e) = result {
        tracing::error!(error = %e, "{what}");
    }
}
