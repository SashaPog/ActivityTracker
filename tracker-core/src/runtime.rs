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
//!
//! Pause (SPEC §6.6): [`Runtime::pause`] sets the shared [`PauseSwitch`] and
//! tells the collector, which closes the open segment and stores the pause.
//! While paused the sampler takes no samples; it ends a timed pause itself
//! when its time has come. A pause stored in the DB is restored on start.

use std::sync::Arc;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use rusqlite::Connection;

use crate::collector::{Collector, LiveSnapshot};
use crate::error::{Error, Result};
use crate::model::{Clock, Heartbeat, SystemEvent, SystemEventKind};
use crate::pause::{Pause, PauseSwitch};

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
    /// The passive cap changed (SPEC §4.2.1), in hours.
    PassiveCap(u32),
    /// What a browser extension said (SPEC §7.4).
    Browser(crate::browser::hub::BrowserEvent),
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

    /// Hands a browser event to the collector. False if it has exited.
    pub fn send_browser(&self, ev: crate::browser::hub::BrowserEvent) -> bool {
        self.tx.send(CollectorMsg::Browser(ev)).is_ok()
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
pub struct Runtime {
    /// Kept to hand out [`EventSink`]s; dropped on shutdown so the
    /// collector's channel can close.
    sink: Option<EventSink>,
    pause: Arc<PauseSwitch>,
    clock: Arc<dyn Clock>,
    #[cfg(windows)]
    events: Option<crate::platform::windows::SystemEventsThread>,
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

    /// Applies a changed passive cap (the setting itself is the caller's).
    pub fn set_passive_cap_hours(&self, hours: u32) {
        if let Some(sink) = &self.sink {
            let _ = sink.tx.send(CollectorMsg::PassiveCap(hours));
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

        let mut initial = crate::db::settings::paused_until(&conn)?;
        if initial.is_some_and(|p| p.is_over(clock.now_ms())) {
            crate::db::settings::set_paused_until(&conn, None)?;
            initial = None;
        }
        let pause = Arc::new(PauseSwitch::new(initial));
        let start = (clock.now_ms(), clock.mono_ms());

        let collector_pause = Arc::clone(&pause);
        let collector = thread::Builder::new()
            .name("tracker-collector".into())
            .spawn(move || {
                let allowlist = crate::db::settings::get_setting(&conn, "url.query_allowlist")
                    .unwrap_or_default();
                let cap_h = crate::db::settings::passive_cap_h(&conn)
                    .unwrap_or(crate::db::settings::DEFAULT_PASSIVE_CAP_H);
                let mut collector = Collector::new(conn);
                collector.set_passive_cap_hours(cap_h);
                collector.set_query_allowlist(crate::browser::url::QueryAllowlist::with_setting(
                    allowlist.as_deref(),
                ));
                if initial.is_some()
                    && let Err(e) = collector.on_pause(start.0, start.1)
                {
                    tracing::error!(error = %e, "pause on start failed");
                }
                run_collector(collector, &msg_rx, &collector_pause);
            })
            .map_err(|e| spawn_error(&e))?;

        let sampler_clock = Arc::clone(&clock);
        let sampler_pause = Arc::clone(&pause);
        let sampler = thread::Builder::new()
            .name("tracker-sampler".into())
            .spawn(move || {
                run_sampler(
                    make_source(),
                    sampler_clock.as_ref(),
                    period_ms,
                    &msg_tx,
                    &stop_rx,
                    &sampler_pause,
                );
            })
            .map_err(|e| spawn_error(&e))?;

        tracing::info!(period_ms, paused = initial.is_some(), "tracking started");
        Ok(Self {
            sink: Some(sink),
            pause,
            clock,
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
    pause: &PauseSwitch,
) {
    let origin = clock.mono_ms();
    loop {
        let mut paused = pause.get().is_some();
        if paused && pause.expire(clock.now_ms()) {
            tracing::info!("pause ran out");
            let msg = CollectorMsg::Resume {
                ts_ms: clock.now_ms(),
                mono_ms: clock.mono_ms(),
            };
            if msg_tx.send(msg).is_err() {
                return;
            }
            paused = false;
        }
        // Paused: no samples at all (SPEC §6.6).
        if !paused {
            let hb = source.sample(clock.now_ms(), clock.mono_ms());
            if msg_tx.send(CollectorMsg::Heartbeat(hb)).is_err() {
                tracing::warn!("collector gone; sampler exiting");
                return;
            }
        }
        let now = clock.mono_ms();
        let wait = next_deadline(origin, period_ms, now) - now;
        match stop_rx.recv_timeout(Duration::from_millis(wait)) {
            Err(RecvTimeoutError::Timeout) => {}
            Ok(()) | Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

fn run_collector(
    mut collector: Collector<Connection>,
    msg_rx: &mpsc::Receiver<CollectorMsg>,
    pause: &PauseSwitch,
) {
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
            CollectorMsg::PassiveCap(hours) => collector.set_passive_cap_hours(hours),
            CollectorMsg::Browser(ev) => collector.on_browser_event(&ev),
            CollectorMsg::Snapshot(reply) => {
                let _ = reply.try_send(collector.live_snapshot());
            }
            CollectorMsg::Pause {
                ts_ms,
                mono_ms,
                pause,
            } => {
                if let Err(e) = collector.on_pause(ts_ms, mono_ms) {
                    tracing::error!(error = %e, "pause not stored");
                }
                store_pause(collector.store(), Some(pause));
            }
            CollectorMsg::Resume { ts_ms, mono_ms } => {
                // A pause set after this resume was sent wins (it raced the
                // sampler ending the previous one).
                if pause.get().is_some() {
                    continue;
                }
                if let Err(e) = collector.on_resume(ts_ms, mono_ms) {
                    tracing::error!(error = %e, "resume not stored");
                }
                store_pause(collector.store(), None);
            }
        }
    }
    if let Err(e) = collector.flush() {
        tracing::error!(error = %e, "final flush failed");
    }
}

/// Keeps the pause across restarts; a failure only loses that.
fn store_pause(conn: &Connection, pause: Option<Pause>) {
    if let Err(e) = crate::db::settings::set_paused_until(conn, pause) {
        tracing::error!(error = %e, "pause setting not stored");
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
                    chromium_frame: false,
                    monitor: 1,
                    rect: Rect::default(),
                    description: None,
                }),
                last_input_ms: ts_ms,
                last_gamepad_ms: None,
                last_synthetic_ms: None,
                audio_focused: false,
                fullscreen: false,
                mic_active: false,
                audible_others: Arc::default(),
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

    fn rows(path: &std::path::Path) -> Vec<(i64, i64, String)> {
        let conn = crate::db::open(path).expect("reader");
        conn.prepare("SELECT start_ms, end_ms, state FROM segments ORDER BY start_ms")
            .expect("prepare")
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .expect("query")
            .collect::<rusqlite::Result<_>>()
            .expect("rows")
    }

    fn stored_pause(path: &std::path::Path) -> Option<Pause> {
        let conn = crate::db::open(path).expect("reader");
        crate::db::settings::paused_until(&conn).expect("setting")
    }

    /// Real time for the threads to catch up with the fake clock.
    fn settle() {
        std::thread::sleep(Duration::from_millis(80));
    }

    #[test]
    fn a_15_min_pause_stops_samples_and_runs_out_by_itself() {
        use crate::model::FakeClock;
        const T0: i64 = 1_765_000_000_000;
        let dir = temp_db("pause");
        let path = dir.join("tracker.db");
        let clock = Arc::new(FakeClock::new(T0));
        let conn = crate::db::open(&path).expect("open");
        let rt = Runtime::start(conn, clock.clone(), 10, || FakeSource).expect("start");
        settle();
        clock.advance(10_000);
        settle();

        rt.pause(Pause::for_minutes(clock.now_ms(), Some(15)));
        let until = T0 + 10_000 + 15 * 60_000;
        assert_eq!(rt.pause_state(), Some(Pause::Until(until)));
        settle();
        assert_eq!(stored_pause(&path), Some(Pause::Until(until)));
        clock.advance(5 * 60_000);
        settle();
        assert!(rt.pause_state().is_some(), "still paused after 5 min");

        clock.advance(10 * 60_000);
        settle();
        assert_eq!(rt.pause_state(), None, "ran out after 15 min");
        assert_eq!(stored_pause(&path), None, "setting cleared");
        assert!(!rt.resume(), "nothing to resume");
        rt.stop();

        // The frozen fake clock lets same-time samples queue up after each
        // other (and the pause falls on a sample's start), so check what
        // matters rather than exact ends; empty rows hold no time.
        let mut rows = rows(&path);
        rows.retain(|r| r.1 > r.0);
        let pause_at = T0 + 10_000;
        assert!(
            rows.iter().all(|r| r.2 == "active"),
            "no away/unknown: {rows:?}"
        );
        assert!(
            rows.iter().all(|r| r.1 <= pause_at || r.0 >= until),
            "{rows:?}"
        );
        assert_eq!(rows.first().map(|r| r.0), Some(T0));
        assert_eq!(
            rows.last().map(|r| r.0),
            Some(until),
            "resumed at the end of the pause"
        );
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }

    #[test]
    fn a_stored_pause_is_restored_on_start_unless_it_ran_out() {
        use crate::model::FakeClock;
        const T0: i64 = 1_765_000_000_000;
        let dir = temp_db("pause-restore");
        let path = dir.join("tracker.db");
        let clock = Arc::new(FakeClock::new(T0));

        let conn = crate::db::open(&path).expect("open");
        crate::db::settings::set_paused_until(&conn, Some(Pause::UntilResumed)).expect("set");
        let rt = Runtime::start(conn, clock.clone(), 10, || FakeSource).expect("start");
        settle();
        assert_eq!(rt.pause_state(), Some(Pause::UntilResumed));
        rt.stop();
        assert!(rows(&path).is_empty(), "no samples while paused");

        let conn = crate::db::open(&path).expect("open");
        crate::db::settings::set_paused_until(&conn, Some(Pause::Until(T0 - 1))).expect("set");
        let rt = Runtime::start(conn, clock.clone(), 10, || FakeSource).expect("start");
        settle();
        assert_eq!(rt.pause_state(), None);
        assert!(!rt.resume());
        rt.stop();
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
