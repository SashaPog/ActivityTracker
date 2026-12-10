//! Spawns the tracking threads and wires them together (SPEC §1).
//!
//! ```text
//! sampler thread (1 Hz) ───Heartbeat───┐
//! system-events thread ──SystemEvent───┼─▶ collector thread ──▶ SQLite
//!                       (+ Flush ack)  ┘
//! ```
//!
//! The sampler ticks on a drift-corrected schedule: deadlines sit on a fixed
//! grid `origin + k · period` of the monotonic clock, so the time spent
//! sampling does not accumulate. Ticks missed while the process was not
//! running (sleep, a hung source) are skipped, not replayed.
//!
//! Shutdown: [`Runtime::stop`] (or drop) stops the system-events thread and
//! wakes the sampler, which exits and drops its channel; the collector drains
//! what is queued, flushes the open segment and exits. On log off / shut
//! down the system-events thread instead asks the running collector for a
//! synchronous flush ([`EventSink::flush`]) before Windows ends the process.

use std::sync::Arc;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use rusqlite::Connection;

use crate::collector::{Collector, LiveSnapshot};
use crate::error::{Error, Result};
use crate::model::{Clock, Heartbeat, SystemEvent, SystemEventKind};

/// Sampler period (SPEC §2.1).
pub const TICK_MS: u64 = 1000;

/// Produces one heartbeat per tick. Implemented by the Win32 sources; tests
/// use a fake.
pub trait HeartbeatSource {
    /// Samples all signals at wall time `ts_ms` / monotonic time `mono_ms`.
    fn sample(&mut self, ts_ms: i64, mono_ms: u64) -> Heartbeat;
}

/// What the collector thread receives.
#[derive(Debug)]
pub enum CollectorMsg {
    Heartbeat(Heartbeat),
    Event(SystemEvent),
    /// Write the open segment now, then signal the sender.
    Flush(mpsc::SyncSender<()>),
    /// Reply with the live snapshot (task 3.5.1).
    Snapshot(mpsc::SyncSender<LiveSnapshot>),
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

    /// The runtime's wall clock, UTC epoch ms.
    pub fn now_ms(&self) -> i64 {
        self.clock.now_ms()
    }

    /// Sends `kind` stamped with the current time. False if the collector
    /// has exited.
    pub fn send(&self, kind: SystemEventKind) -> bool {
        let ev = SystemEvent {
            ts_ms: self.clock.now_ms(),
            mono_ms: self.clock.mono_ms(),
            kind,
        };
        self.tx.send(CollectorMsg::Event(ev)).is_ok()
    }

    /// Waits until the collector has processed everything sent before and
    /// written the open segment, at most `timeout`. True on success.
    pub fn flush(&self, timeout: Duration) -> bool {
        let (ack_tx, ack_rx) = mpsc::sync_channel(1);
        if self.tx.send(CollectorMsg::Flush(ack_tx)).is_err() {
            return false;
        }
        ack_rx.recv_timeout(timeout).is_ok()
    }

    /// The collector's live snapshot, waiting at most `timeout`. `None` if
    /// the collector has exited or is busy (a slow write).
    pub fn live_snapshot(&self, timeout: Duration) -> Option<LiveSnapshot> {
        let (tx, rx) = mpsc::sync_channel(1);
        self.tx.send(CollectorMsg::Snapshot(tx)).ok()?;
        rx.recv_timeout(timeout).ok()
    }
}

/// The next tick deadline strictly after `now` on the grid
/// `origin + k · period` (`k ≥ 1`). Pure, for testing the schedule.
pub fn next_deadline(origin: u64, period: u64, now: u64) -> u64 {
    let period = period.max(1);
    let elapsed_ticks = now.saturating_sub(origin) / period;
    origin.saturating_add(elapsed_ticks.saturating_add(1).saturating_mul(period))
}

/// The running tracker threads. Stops them on drop.
#[derive(Debug)]
pub struct Runtime {
    /// Kept to hand out [`EventSink`]s; dropped on shutdown so the
    /// collector's channel can close.
    sink: Option<EventSink>,
    #[cfg(windows)]
    events: Option<crate::platform::windows::SystemEventsThread>,
    stop_tx: Option<mpsc::Sender<()>>,
    sampler: Option<JoinHandle<()>>,
    collector: Option<JoinHandle<()>>,
}

impl Runtime {
    /// Opens (and migrates) the database at `db_path` and starts tracking
    /// with the Win32 sources, the system-events window and the system clock.
    /// Without system events (the window could not be created) tracking
    /// still runs, but lock and sleep are not recognized.
    #[cfg(windows)]
    pub fn start_windows(db_path: &std::path::Path) -> Result<Self> {
        let conn = crate::db::open(db_path)?;
        let clock: Arc<dyn Clock> = Arc::new(crate::model::SystemClock::new());
        // Physical input (SPEC §2.2.1): written by the events window's Raw
        // Input, read by the sampler; it falls back while not live.
        let physical = Arc::new(crate::platform::input::PhysicalInput::new());
        let sampler_physical = Arc::clone(&physical);
        let mut rt = Self::start(conn, clock, TICK_MS, move || {
            crate::platform::windows::Win32HeartbeatSource::with_physical_input(sampler_physical)
        })?;
        if let Some(sink) = rt.event_sink() {
            match crate::platform::windows::SystemEventsThread::spawn(sink, physical) {
                Ok(events) => rt.events = Some(events),
                Err(e) => tracing::error!(error = %e, "system events unavailable"),
            }
        }
        Ok(rt)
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

    /// Starts the sampler and collector threads.
    ///
    /// `conn` must be configured and migrated; the collector thread owns it.
    /// `make_source` runs on the sampler thread, so the source itself need not
    /// be `Send`.
    pub fn start<F, S>(
        conn: Connection,
        clock: Arc<dyn Clock>,
        period_ms: u64,
        make_source: F,
    ) -> Result<Self>
    where
        F: FnOnce() -> S + Send + 'static,
        S: HeartbeatSource,
    {
        let (msg_tx, msg_rx) = mpsc::channel::<CollectorMsg>();
        let (stop_tx, stop_rx) = mpsc::channel::<()>();
        let sink = EventSink::new(msg_tx.clone(), Arc::clone(&clock));

        let collector = thread::Builder::new()
            .name("tracker-collector".into())
            .spawn(move || run_collector(conn, &msg_rx))
            .map_err(|e| spawn_error(&e))?;

        let sampler = thread::Builder::new()
            .name("tracker-sampler".into())
            .spawn(move || run_sampler(make_source(), clock.as_ref(), period_ms, &msg_tx, &stop_rx))
            .map_err(|e| spawn_error(&e))?;

        tracing::info!(period_ms, "tracking started");
        Ok(Self {
            sink: Some(sink),
            #[cfg(windows)]
            events: None,
            stop_tx: Some(stop_tx),
            sampler: Some(sampler),
            collector: Some(collector),
        })
    }

    /// Stops the threads and waits until the open segment is flushed.
    pub fn stop(mut self) {
        self.shutdown();
    }

    fn shutdown(&mut self) {
        // The events thread holds a collector sender: stop it first.
        #[cfg(windows)]
        if let Some(events) = self.events.take() {
            events.stop();
        }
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

fn run_sampler<S: HeartbeatSource>(
    mut source: S,
    clock: &dyn Clock,
    period_ms: u64,
    msg_tx: &mpsc::Sender<CollectorMsg>,
    stop_rx: &mpsc::Receiver<()>,
) {
    let origin = clock.mono_ms();
    loop {
        let hb = source.sample(clock.now_ms(), clock.mono_ms());
        if msg_tx.send(CollectorMsg::Heartbeat(hb)).is_err() {
            tracing::warn!("collector gone; sampler exiting");
            return;
        }
        let now = clock.mono_ms();
        let wait = next_deadline(origin, period_ms, now) - now;
        match stop_rx.recv_timeout(Duration::from_millis(wait)) {
            Err(RecvTimeoutError::Timeout) => {}
            Ok(()) | Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

fn run_collector(conn: Connection, msg_rx: &mpsc::Receiver<CollectorMsg>) {
    let mut collector = Collector::new(conn);
    let mut failures: u64 = 0;
    // Error texts carry no titles: SQLite reports constraint names, not values.
    for msg in msg_rx {
        match msg {
            CollectorMsg::Heartbeat(hb) => {
                if let Err(e) = collector.on_heartbeat(&hb) {
                    failures += 1;
                    tracing::warn!(error = %e, failures, "heartbeat not stored");
                }
            }
            CollectorMsg::Event(ev) => {
                if let Err(e) = collector.on_system_event(&ev) {
                    failures += 1;
                    tracing::warn!(error = %e, failures, event = ?ev.kind, "system event not stored");
                }
            }
            CollectorMsg::Flush(ack) => {
                if let Err(e) = collector.flush() {
                    tracing::error!(error = %e, "requested flush failed");
                }
                // The requester may have timed out and gone.
                let _ = ack.try_send(());
            }
            CollectorMsg::Snapshot(reply) => {
                let _ = reply.try_send(collector.live_snapshot());
            }
        }
    }
    if let Err(e) = collector.flush() {
        tracing::error!(error = %e, "final flush failed");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Rect, SystemClock, WindowInfo};

    #[test]
    fn deadlines_stay_on_the_grid() {
        // Sampling took 30 ms: wait for the rest of the second, not a full one.
        assert_eq!(next_deadline(5_000, 1000, 5_030), 6_000);
        assert_eq!(next_deadline(5_000, 1000, 6_002), 7_000);
        // Exactly on a deadline: the next one.
        assert_eq!(next_deadline(5_000, 1000, 7_000), 8_000);
    }

    #[test]
    fn missed_ticks_are_skipped() {
        // Woke 3.5 periods late (sleep): next deadline is the next grid point.
        assert_eq!(next_deadline(0, 1000, 4_500), 5_000);
    }

    #[test]
    fn deadline_is_always_in_the_future() {
        for now in [0, 1, 999, 1000, 1001, 123_456_789] {
            assert!(next_deadline(0, 1000, now) > now);
        }
        assert_eq!(next_deadline(10, 0, 10), 11, "zero period is clamped");
        assert!(next_deadline(100, 1000, 50) > 50, "now before origin");
    }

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
                    monitor: 1,
                    rect: Rect::default(),
                }),
                last_input_ms: ts_ms,
                last_gamepad_ms: None,
                last_synthetic_ms: None,
                audio_focused: false,
                fullscreen: false,
                mic_active: false,
                audible_others: Vec::new(),
            }
        }
    }

    fn temp_db(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "tracker-core-runtime-{tag}-{}-{}",
            std::process::id(),
            SystemClock::new().mono_ms()
        ));
        std::fs::create_dir_all(&dir).expect("mkdir");
        dir
    }

    #[test]
    fn end_session_flushes_synchronously_while_running() {
        let dir = temp_db("endsession");
        let path = dir.join("tracker.db");
        let conn = crate::db::open(&path).expect("open");
        let rt =
            Runtime::start(conn, Arc::new(SystemClock::new()), 10, || FakeSource).expect("start");
        std::thread::sleep(Duration::from_millis(50));
        let sink = rt.event_sink().expect("sink");
        assert!(sink.send(SystemEventKind::EndSession));
        assert!(sink.flush(Duration::from_secs(5)), "flush acknowledged");

        // Before stopping: the DB already has the active and shutdown rows.
        let reader = crate::db::open(&path).expect("reader");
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
        rt.stop();
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }

    #[test]
    fn threads_sample_merge_and_flush_on_stop() {
        let dir = std::env::temp_dir().join(format!(
            "tracker-core-runtime-test-{}-{}",
            std::process::id(),
            SystemClock::new().mono_ms()
        ));
        std::fs::create_dir_all(&dir).expect("mkdir");
        let path = dir.join("tracker.db");

        let conn = crate::db::open(&path).expect("open");
        // A fast period: each heartbeat still covers 1 s, so they all merge.
        let rt =
            Runtime::start(conn, Arc::new(SystemClock::new()), 10, || FakeSource).expect("start");
        std::thread::sleep(Duration::from_millis(150));
        rt.stop();

        let conn = crate::db::open(&path).expect("reopen");
        let (n, dur): (i64, i64) = conn
            .query_row(
                "SELECT count(*), coalesce(sum(end_ms - start_ms), 0) FROM segments",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .expect("query");
        assert_eq!(n, 1, "one merged segment");
        // ~15 heartbeats 10 ms apart, the last one covering a full second.
        assert!(dur >= 1000, "flushed end, got {dur} ms");
        drop(conn);
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }

    #[test]
    fn live_snapshot_is_served_by_the_running_collector() {
        let dir = temp_db("live");
        let conn = crate::db::open(&dir.join("tracker.db")).expect("open");
        let rt =
            Runtime::start(conn, Arc::new(SystemClock::new()), 10, || FakeSource).expect("start");
        std::thread::sleep(Duration::from_millis(50));
        let snap = rt.live_snapshot(Duration::from_secs(5)).expect("snapshot");
        assert!(snap.current.is_some(), "test.exe is in front");
        assert!(snap.now_ms >= snap.settled_ms);
        rt.stop();
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }
}
