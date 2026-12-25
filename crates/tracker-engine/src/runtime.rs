//! Spawns the tracking threads and wires them together (SPEC §1).
//!
//! ```text
//! sampler thread (1 Hz) ───Heartbeat───┐
//! system-events thread ──SystemEvent───┼─▶ collector thread ──▶ SQLite
//!                       (+ Flush ack)  ┘
//! ```
//!
//! Shutdown: [`Runtime::stop`] (or drop) stops the system-events thread and
//! wakes the sampler, which exits and drops its channel; the collector drains
//! what is queued, flushes the open segment and exits. On log off / shut
//! down the system-events thread instead asks the running collector for a
//! synchronous flush ([`EventSink::flush`]) before Windows ends the process.
//!
//! Pause (SPEC §6.6): [`Runtime::pause`] sets the shared [`PauseSwitch`] and
//! tells the collector, which closes the open segment and stores the pause.
//! While paused the sampler takes no samples; it ends a timed pause itself
//! when its time has come. A pause stored in the DB is restored on start.

use std::sync::Arc;
use std::sync::mpsc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use rusqlite::Connection;
use tracker_base::error::Error;
use tracker_base::live::LiveSnapshot;
use tracker_base::model::{Clock, Heartbeat, RuleId, SystemEvent, SystemEventKind};
use tracker_base::pause::{Pause, PauseSwitch};
use tracker_base::source::{HeartbeatSource, SystemEventSink};
use tracker_base::stage::Stage;
use tracker_store::Result;

use crate::collector::{Collector, Config};

mod collector_loop;
mod sampler;

use collector_loop::CollectorLoop;
use sampler::Sampler;

/// Sampler period (SPEC §2.1).
pub const TICK_MS: u64 = 1000;

/// What the collector thread receives.
#[derive(Debug)]
pub enum CollectorMsg {
    Heartbeat(Heartbeat),
    Event(SystemEvent),
    /// Write the open segment now, then signal the sender.
    Flush(mpsc::SyncSender<()>),
    /// Reply with the live snapshot (task 3.5.1).
    Snapshot(mpsc::SyncSender<LiveSnapshot>),
    /// Pause tracking at `ts_ms` (or change how long); stored in the DB.
    Pause {
        ts_ms: i64,
        mono_ms: u64,
        pause: Pause,
    },
    /// Resume tracking at `ts_ms`, unless a new pause is set by then.
    Resume {
        ts_ms: i64,
        mono_ms: u64,
    },
    /// A setting or a rule of an app changed.
    Configure(Config),
    /// Remove the rows ahead of the clock and record again (task F.1.5);
    /// the reply says whether it worked.
    /// "Apply to past data" of these rules; replies how many segments
    /// changed, `None` if it failed.
    ConvertPast {
        rules: Vec<RuleId>,
        reply: mpsc::SyncSender<Option<usize>>,
    },
    RecordAgain {
        ts_ms: i64,
        reply: mpsc::SyncSender<bool>,
    },
}

/// Lets an event source talk to the collector: stamps events with the
/// runtime's clock and requests synchronous flushes.
#[derive(Clone)]
pub struct EventSink {
    tx: mpsc::Sender<CollectorMsg>,
    clock: Arc<dyn Clock>,
}

impl std::fmt::Debug for EventSink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EventSink").finish_non_exhaustive()
    }
}

impl EventSink {
    pub fn new(tx: mpsc::Sender<CollectorMsg>, clock: Arc<dyn Clock>) -> Self {
        Self { tx, clock }
    }

    /// The collector's live snapshot, waiting at most `timeout`. `None` if
    /// the collector has exited or is busy (a slow write).
    pub fn live_snapshot(&self, timeout: Duration) -> Option<LiveSnapshot> {
        let (tx, rx) = mpsc::sync_channel(1);
        self.tx.send(CollectorMsg::Snapshot(tx)).ok()?;
        rx.recv_timeout(timeout).ok()
    }
}

impl SystemEventSink for EventSink {
    fn now_ms(&self) -> i64 {
        self.clock.now_ms()
    }

    fn send(&self, kind: SystemEventKind) -> bool {
        let ev = SystemEvent {
            ts_ms: self.clock.now_ms(),
            mono_ms: self.clock.mono_ms(),
            kind,
        };
        self.tx.send(CollectorMsg::Event(ev)).is_ok()
    }

    fn flush(&self, timeout: Duration) -> bool {
        let (ack_tx, ack_rx) = mpsc::sync_channel(1);
        if self.tx.send(CollectorMsg::Flush(ack_tx)).is_err() {
            return false;
        }
        ack_rx.recv_timeout(timeout).is_ok()
    }
}

/// The running tracker threads. Stops them on drop.
pub struct Runtime {
    /// Kept to hand out [`EventSink`]s; dropped on shutdown so the
    /// collector's channel can close.
    sink: Option<EventSink>,
    pause: Arc<PauseSwitch>,
    clock: Arc<dyn Clock>,
    /// The system events, if any ([`Runtime::attach`]).
    attached: Option<Box<dyn Send>>,
    stop_tx: Option<mpsc::Sender<()>>,
    sampler: Option<JoinHandle<()>>,
    collector: Option<JoinHandle<()>>,
}

impl std::fmt::Debug for Runtime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Runtime")
            .field("pause", &self.pause.get())
            .finish_non_exhaustive()
    }
}

impl Runtime {
    /// Keeps a source that holds an [`EventSink`] for as long as tracking
    /// runs. Dropping it has to stop it: that happens before the rest stops.
    pub fn attach(&mut self, source: impl Send + 'static) {
        self.attached = Some(Box::new(source));
    }

    /// A sink for system events, while the runtime is running. The
    /// collector exits only once every sink is dropped: drop sinks before
    /// [`stop`](Self::stop), or it waits for them.
    pub fn event_sink(&self) -> Option<EventSink> {
        self.sink.clone()
    }

    /// The collector's live snapshot, waiting at most `timeout`.
    pub fn live_snapshot(&self, timeout: Duration) -> Option<LiveSnapshot> {
        self.sink.as_ref()?.live_snapshot(timeout)
    }

    /// The current pause, `None` while tracking.
    pub fn pause_state(&self) -> Option<Pause> {
        self.pause.get()
    }

    /// Pauses tracking now, or changes how long an ongoing pause lasts.
    pub fn pause(&self, pause: Pause) {
        self.pause.set(Some(pause));
        if let Some(sink) = &self.sink {
            let msg = CollectorMsg::Pause {
                ts_ms: self.clock.now_ms(),
                mono_ms: self.clock.mono_ms(),
                pause,
            };
            let _ = sink.tx.send(msg);
        }
    }

    /// Ends a "clock behind stored time" trouble by removing the rows that
    /// lie ahead. False if it failed or nobody answered in `timeout`.
    pub fn record_again(&self, timeout: Duration) -> bool {
        let Some(sink) = &self.sink else {
            return false;
        };
        let (reply, answer) = mpsc::sync_channel(1);
        let msg = CollectorMsg::RecordAgain {
            ts_ms: self.clock.now_ms(),
            reply,
        };
        sink.tx.send(msg).is_ok() && answer.recv_timeout(timeout) == Ok(true)
    }

    /// Tracks by `config` from now on. Storing it is the caller's job, and so
    /// is reading it again after any change ([`Config::read`]).
    /// Converts the past of these rules (SPEC §6.3). The rules must have
    /// been configured. `None` if it failed or took longer than `timeout`.
    pub fn convert_past(&self, rules: Vec<RuleId>, timeout: Duration) -> Option<usize> {
        let sink = self.sink.as_ref()?;
        let (reply, answer) = mpsc::sync_channel(1);
        sink.tx
            .send(CollectorMsg::ConvertPast { rules, reply })
            .ok()?;
        answer.recv_timeout(timeout).ok()?
    }

    pub fn configure(&self, config: Config) {
        if let Some(sink) = &self.sink {
            let _ = sink.tx.send(CollectorMsg::Configure(config));
        }
    }

    /// Resumes tracking now. False if it was not paused.
    pub fn resume(&self) -> bool {
        if self.pause.set(None).is_none() {
            return false;
        }
        if let Some(sink) = &self.sink {
            let msg = CollectorMsg::Resume {
                ts_ms: self.clock.now_ms(),
                mono_ms: self.clock.mono_ms(),
            };
            let _ = sink.tx.send(msg);
        }
        true
    }

    /// Starts the sampler and collector threads, paused if the DB holds a
    /// pause that has not run out.
    ///
    /// `conn` must be configured and migrated; the collector thread owns it,
    /// and the `stages`, which run in this order.
    /// `make_source` runs on the sampler thread, so the source itself need not
    /// be `Send`.
    pub fn start<F, S>(
        conn: Connection,
        clock: Arc<dyn Clock>,
        period_ms: u64,
        stages: Vec<Box<dyn Stage>>,
        make_source: F,
    ) -> Result<Self>
    where
        F: FnOnce() -> S + Send + 'static,
        S: HeartbeatSource,
    {
        let (mut rt, sink) = Self::start_collector(conn, clock, stages)?;
        let (stop_tx, stop_rx) = mpsc::channel::<()>();
        let pause = Arc::clone(&rt.pause);
        tracing::info!(
            period_ms,
            paused = pause.get().is_some(),
            "tracking started"
        );
        let sampler = thread::Builder::new()
            .name("tracker-sampler".into())
            .spawn(move || {
                let sampler = Sampler {
                    source: make_source(),
                    sink,
                    pause,
                };
                sampler.run(period_ms, &stop_rx);
            })
            .map_err(|e| spawn_error(&e))?;
        rt.stop_tx = Some(stop_tx);
        rt.sampler = Some(sampler);
        Ok(rt)
    }

    /// Starts the collector thread only; the sink is for the [`Sampler`].
    fn start_collector(
        conn: Connection,
        clock: Arc<dyn Clock>,
        stages: Vec<Box<dyn Stage>>,
    ) -> Result<(Self, EventSink)> {
        let (msg_tx, msg_rx) = mpsc::channel::<CollectorMsg>();
        let sink = EventSink::new(msg_tx, Arc::clone(&clock));

        let mut initial = tracker_store::settings::paused_until(&conn)?;
        if initial.is_some_and(|p| p.is_over(clock.now_ms())) {
            tracker_store::settings::set_paused_until(&conn, None)?;
            initial = None;
        }
        let config = Config::read(&conn)?;
        let pause = Arc::new(PauseSwitch::new(initial));
        let start = (clock.now_ms(), clock.mono_ms());

        let collector_pause = Arc::clone(&pause);
        let collector = thread::Builder::new()
            .name("tracker-collector".into())
            .spawn(move || {
                let mut collector = Collector::new(conn, stages, config);
                if initial.is_some()
                    && let Err(e) = collector.on_pause(start.0, start.1)
                {
                    tracing::error!(error = %e, "pause on start failed");
                }
                CollectorLoop::new(collector, &collector_pause).run(&msg_rx);
            })
            .map_err(|e| spawn_error(&e))?;

        let rt = Self {
            sink: Some(sink.clone()),
            pause,
            clock,
            attached: None,
            stop_tx: None,
            sampler: None,
            collector: Some(collector),
        };
        Ok((rt, sink))
    }

    /// Stops the threads and waits until the open segment is flushed.
    pub fn stop(mut self) {
        self.shutdown();
    }

    fn shutdown(&mut self) {
        // The events thread holds a collector sender: stop it first.
        drop(self.attached.take());
        drop(self.sink.take());
        // Dropping the sender wakes the sampler's wait with `Disconnected`.
        drop(self.stop_tx.take());
        for (name, handle) in [
            ("sampler", self.sampler.take()),
            ("collector", self.collector.take()),
        ] {
            if let Some(h) = handle
                && h.join().is_err()
            {
                tracing::error!(thread = name, "tracker thread panicked");
            }
        }
        tracing::info!("tracking stopped");
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn spawn_error(e: &std::io::Error) -> Error {
    Error::Invariant(format!("cannot spawn tracker thread: {e}"))
}

#[cfg(test)]
mod tests {
    use tracker_base::model::{AppId, FakeClock, Rect, State, WindowInfo};
    use tracker_base::test_support::HANG;

    use super::*;
    use tracker_base::model::PassiveReason;
    use tracker_base::modules::ModuleSet;

    const T0: i64 = 1_765_000_000_000;

    struct FakeSource;

    impl HeartbeatSource for FakeSource {
        fn sample(&mut self, ts_ms: i64, mono_ms: u64) -> Heartbeat {
            Heartbeat {
                ts_ms,
                mono_ms,
                window: Some(WindowInfo {
                    hwnd: 1,
                    pid: 1,
                    exe_name: "test.exe".into(),
                    exe_path: String::new(),
                    title: "Test".into(),
                    chromium_frame: false,
                    monitor: 1,
                    rect: Rect::default(),
                    description: None,
                }),
                last_input_ms: ts_ms,
                last_gamepad_ms: None,
                last_synthetic_ms: None,
                signals: PassiveReason::NONE,
                modules: ModuleSet::all(),
                audible_others: Arc::default(),
            }
        }
    }

    fn temp_db(tag: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("tracker-runtime-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("mkdir");
        dir
    }

    /// The running collector with a sampler the test ticks itself, so that
    /// nothing depends on how fast the threads get to run.
    struct Stepped {
        rt: Runtime,
        sampler: Sampler<FakeSource>,
        clock: Arc<FakeClock>,
    }

    impl Stepped {
        fn start(path: &std::path::Path) -> Self {
            let clock = Arc::new(FakeClock::new(T0));
            let conn = tracker_store::open(path).expect("open");
            let (rt, sink) =
                Runtime::start_collector(conn, clock.clone(), Vec::new()).expect("start");
            let sampler = Sampler {
                source: FakeSource,
                sink,
                pause: Arc::clone(&rt.pause),
            };
            Self { rt, sampler, clock }
        }

        fn tick(&mut self) {
            assert!(self.sampler.tick(), "the collector runs");
        }

        /// `n` samples, a second apart.
        fn ticks(&mut self, n: usize) {
            for _ in 0..n {
                self.tick();
                self.clock.advance(1000);
            }
        }

        /// Waits until the collector has handled everything sent so far.
        fn flush(&self) {
            assert!(self.sampler.sink.flush(HANG), "flush acknowledged");
        }

        fn stop(self) {
            drop(self.sampler); // the collector ends once all sinks are gone
            self.rt.stop();
        }
    }

    #[test]
    fn end_session_flushes_synchronously_while_running() {
        let dir = temp_db("endsession");
        let path = dir.join("tracker.db");
        let mut t = Stepped::start(&path);
        t.ticks(5);
        let sink = t.rt.event_sink().expect("sink");
        assert!(sink.send(SystemEventKind::EndSession));
        assert!(sink.flush(HANG), "flush acknowledged");

        // Before stopping: the DB already has the active and shutdown rows.
        let reader = tracker_store::open(&path).expect("reader");
        let states: Vec<(String, Option<String>)> = reader
            .prepare("SELECT state, away_reason FROM segments ORDER BY start_ms, id")
            .expect("prepare")
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .expect("query")
            .collect::<rusqlite::Result<_>>()
            .expect("rows");
        assert_eq!(
            states,
            [
                ("active".into(), None),
                ("away".into(), Some("shutdown".into()))
            ]
        );
        drop(reader);
        drop(sink);
        t.stop();
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }

    /// Both threads with their real schedule. The clock stands still, so each
    /// sample, however many there are, adds a second to the same segment.
    #[test]
    fn threads_sample_merge_and_flush_on_stop() {
        struct Counted(mpsc::Sender<()>);
        impl HeartbeatSource for Counted {
            fn sample(&mut self, ts_ms: i64, mono_ms: u64) -> Heartbeat {
                let _ = self.0.send(());
                FakeSource.sample(ts_ms, mono_ms)
            }
        }
        let dir = temp_db("threads");
        let path = dir.join("tracker.db");
        let conn = tracker_store::open(&path).expect("open");
        let (tx, sampled) = mpsc::channel();
        let clock = Arc::new(FakeClock::new(T0));
        let rt = Runtime::start(conn, clock, 10, Vec::new(), move || Counted(tx)).expect("start");
        for _ in 0..5 {
            sampled.recv_timeout(HANG).expect("a sample");
        }
        rt.stop();
        let rows = rows(&path);
        assert_eq!(rows.len(), 1, "one merged segment");
        assert_eq!((rows[0].0, rows[0].2.as_str()), (T0, "active"));
        assert!(rows[0].1 >= T0 + 5000, "flushed end: {rows:?}");
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }

    #[test]
    fn live_snapshot_is_served_by_the_running_collector() {
        let dir = temp_db("live");
        let mut t = Stepped::start(&dir.join("tracker.db"));
        t.ticks(5);
        let snap = t.rt.live_snapshot(HANG).expect("snapshot");
        assert!(snap.current.is_some(), "test.exe is in front");
        assert_eq!(snap.now_ms, T0 + 5000);
        assert!(snap.now_ms >= snap.settled_ms);
        t.stop();
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }

    fn rows(path: &std::path::Path) -> Vec<(i64, i64, String)> {
        let conn = tracker_store::open(path).expect("reader");
        conn.prepare("SELECT start_ms, end_ms, state FROM segments ORDER BY start_ms")
            .expect("prepare")
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .expect("query")
            .collect::<rusqlite::Result<_>>()
            .expect("rows")
    }

    fn stored_pause(path: &std::path::Path) -> Option<Pause> {
        let conn = tracker_store::open(path).expect("reader");
        tracker_store::settings::paused_until(&conn).expect("setting")
    }

    /// The way of every change: stored by another connection, then sent.
    #[test]
    fn a_new_config_reaches_the_running_collector() {
        let dir = temp_db("config");
        let path = dir.join("tracker.db");
        let t = Stepped::start(&path);
        // The state of a sample `s` seconds after the last input.
        let state_after = |s: i64| {
            let idle = Heartbeat {
                last_input_ms: T0,
                ..FakeSource.sample(T0 + s * 1000, s.unsigned_abs() * 1000)
            };
            let sent = t.sampler.sink.tx.send(CollectorMsg::Heartbeat(idle));
            assert!(sent.is_ok(), "the collector runs");
            let live = t.rt.live_snapshot(HANG).expect("snapshot");
            live.current.expect("in front").key.state
        };
        for s in 0..40 {
            assert_eq!(state_after(s), State::Active);
        }
        let writer = tracker_store::open(&path).expect("writer");
        tracker_store::set_app_idle(&writer, AppId(1), Some(30), None).expect("rule");
        t.rt.configure(Config::read(&writer).expect("config"));
        assert_eq!(state_after(40), State::Afk);
        drop(writer);
        t.stop();
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }

    #[test]
    fn a_15_min_pause_stops_samples_and_runs_out_by_itself() {
        let dir = temp_db("pause");
        let path = dir.join("tracker.db");
        let mut t = Stepped::start(&path);
        t.ticks(10);

        t.rt.pause(Pause::for_minutes(t.clock.now_ms(), Some(15)));
        let until = T0 + 10_000 + 15 * 60_000;
        assert_eq!(t.rt.pause_state(), Some(Pause::Until(until)));
        t.flush();
        assert_eq!(stored_pause(&path), Some(Pause::Until(until)));
        t.ticks(5 * 60);
        assert!(t.rt.pause_state().is_some(), "still paused after 5 min");

        t.ticks(10 * 60);
        t.tick();
        t.flush();
        assert_eq!(t.rt.pause_state(), None, "ran out after 15 min");
        assert_eq!(stored_pause(&path), None, "setting cleared");
        assert!(!t.rt.resume(), "nothing to resume");
        t.stop();

        // No away/unknown for the pause, and nothing recorded in it.
        assert_eq!(
            rows(&path),
            [
                (T0, T0 + 10_000, "active".into()),
                (until, until + 1000, "active".into())
            ]
        );
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }

    #[test]
    fn a_stored_pause_is_restored_on_start_unless_it_ran_out() {
        let dir = temp_db("pause-restore");
        let path = dir.join("tracker.db");
        let store = |pause| {
            let conn = tracker_store::open(&path).expect("open");
            tracker_store::settings::set_paused_until(&conn, Some(pause)).expect("set");
        };

        store(Pause::UntilResumed);
        let mut t = Stepped::start(&path);
        t.ticks(5);
        assert_eq!(t.rt.pause_state(), Some(Pause::UntilResumed));
        t.stop();
        assert!(rows(&path).is_empty(), "no samples while paused");

        store(Pause::Until(T0 - 1));
        let mut t = Stepped::start(&path);
        t.ticks(5);
        assert_eq!(t.rt.pause_state(), None);
        assert!(!t.rt.resume());
        t.stop();
        assert_eq!(stored_pause(&path), None);
        let rows = rows(&path);
        assert_eq!(
            rows.first().map(|r| r.0),
            Some(T0),
            "tracking from the start"
        );
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }
}
