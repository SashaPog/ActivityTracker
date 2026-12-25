//! The running tracker as the commands, the tray and the live view see it:
//! its threads and the database connections.
//!
//! Nothing here may wait on the main thread for the database: commands do
//! their work through [`blocking`](crate::commands::blocking), the tray and
//! the emitter have threads of their own.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use rusqlite::Connection;
use tracker_base::live::LiveSnapshot;
use tracker_base::modules::ModuleSwitch;
use tracker_base::pause::Pause;
use tracker_browser::stage::SharedTabs;
use tracker_engine::collector::{Config, PastChange};
use tracker_engine::runtime::Runtime;

use crate::commands::{CmdResult, CommandError};

/// How long to wait for the collector (busy only during a slow write).
const SNAPSHOT_TIMEOUT: Duration = Duration::from_millis(500);

/// How long the removal of the rows ahead may take.
/// A change of past data rewrites many rows of a long history.
const CHANGE_PAST_TIMEOUT: Duration = Duration::from_secs(60);
const RECORD_AGAIN_TIMEOUT: Duration = Duration::from_secs(10);

pub struct Tracker {
    /// The running sampler/collector threads; taken on exit to flush. Never
    /// locked while waiting for something.
    runtime: Mutex<Option<Runtime>>,
    /// Read-only, for the statistics of the dashboard, which may take long.
    stats_reader: Mutex<Connection>,
    /// Read-only, for what has to answer at once: the live view, tray,
    /// popup, settings.
    live_reader: Mutex<Connection>,
    /// The one connection of the commands that write. The collector has its
    /// own for the segments.
    writer: Mutex<Connection>,
    /// The database file, for the Data page.
    pub db_path: PathBuf,
    /// What the browser extensions say, on its way to the tracker.
    pub tabs: SharedTabs,
    /// The modules in effect, which the sampler reads at every tick.
    pub modules: Arc<ModuleSwitch>,
}

impl Tracker {
    /// Starts tracking into `db_path`. The writer opens (and migrates) the
    /// file first, so the readers can open it afterwards.
    pub fn start(db_path: &Path) -> tracker_store::Result<Self> {
        let tabs = SharedTabs::default();
        let modules = Arc::<ModuleSwitch>::default();
        #[cfg(windows)]
        let runtime = Some(crate::sources::start(db_path, &tabs, &modules)?);
        #[cfg(not(windows))]
        let runtime: Option<Runtime> = {
            tracing::warn!("tracking is only supported on Windows");
            None
        };
        Self::with(runtime, db_path, tabs, modules)
    }

    fn with(
        runtime: Option<Runtime>,
        db_path: &Path,
        tabs: SharedTabs,
        modules: Arc<ModuleSwitch>,
    ) -> tracker_store::Result<Self> {
        let writer = tracker_store::open(db_path)?;
        Ok(Self {
            runtime: Mutex::new(runtime),
            stats_reader: Mutex::new(tracker_store::open_read_only(db_path)?),
            live_reader: Mutex::new(tracker_store::open_read_only(db_path)?),
            writer: Mutex::new(writer),
            db_path: db_path.to_path_buf(),
            tabs,
            modules,
        })
    }

    pub fn stats_reader(&self) -> CmdResult<MutexGuard<'_, Connection>> {
        lock(&self.stats_reader)
    }

    pub fn live_reader(&self) -> CmdResult<MutexGuard<'_, Connection>> {
        lock(&self.live_reader)
    }

    /// Whoever holds it is the only one that changes settings. Never taken on
    /// the main thread once the app runs: a holder may wait for that thread.
    pub fn writer(&self) -> CmdResult<MutexGuard<'_, Connection>> {
        lock(&self.writer)
    }

    /// Changes a setting or a rule the tracker goes by, and tells it at once.
    /// The writer stays locked until then, so that the last change wins.
    pub fn change<T>(&self, change: impl FnOnce(&mut Connection) -> CmdResult<T>) -> CmdResult<T> {
        let mut conn = self.writer()?;
        let done = change(&mut conn)?;
        let config = Config::read(&conn)?;
        if let Some(rt) = lock(&self.runtime)?.as_ref() {
            rt.configure(config);
        }
        Ok(done)
    }

    /// Has the collector change stored time (SPEC §6.3, §6.5). Returns the
    /// number of segments changed.
    pub fn change_past(&self, change: PastChange) -> CmdResult<usize> {
        let sink = lock(&self.runtime)?.as_ref().and_then(Runtime::event_sink);
        sink.and_then(|s| s.change_past(change, CHANGE_PAST_TIMEOUT))
            .ok_or_else(|| CommandError::Internal("stored time was not changed".into()))
    }

    /// Backs the database up, then removes the rows that lie ahead of the
    /// clock so that recording starts again (task F.1.5).
    pub fn record_again(&self) -> CmdResult<()> {
        let dir = self
            .db_path
            .with_file_name(tracker_store::backup::BACKUP_DIR);
        let name = tracker_store::backup::backup_name(Some("clock"), jiff::Timestamp::now());
        tracker_store::backup::backup_to(&self.db_path, &dir, &name)?;
        let done = lock(&self.runtime)?
            .as_ref()
            .is_some_and(|rt| rt.record_again(RECORD_AGAIN_TIMEOUT));
        if done {
            Ok(())
        } else {
            Err(CommandError::Internal("recording was not restarted".into()))
        }
    }

    /// The collector's snapshot, or `None` if it did not answer in time.
    pub fn snapshot(&self) -> Option<LiveSnapshot> {
        self.snapshot_within(SNAPSHOT_TIMEOUT)
    }

    fn snapshot_within(&self, timeout: Duration) -> Option<LiveSnapshot> {
        let sink = lock(&self.runtime).ok()?.as_ref()?.event_sink()?;
        sink.live_snapshot(timeout)
    }

    /// The current pause; `None` also when tracking is not running.
    pub fn pause_state(&self) -> Option<Pause> {
        lock(&self.runtime).ok()?.as_ref()?.pause_state()
    }

    pub fn pause(&self, pause: Pause) -> CmdResult<()> {
        lock(&self.runtime)?
            .as_ref()
            .ok_or_else(|| CommandError::Internal("tracking is not running".into()))?
            .pause(pause);
        Ok(())
    }

    /// False if it was not paused.
    pub fn resume(&self) -> bool {
        lock(&self.runtime).is_ok_and(|rt| rt.as_ref().is_some_and(Runtime::resume))
    }

    /// Stops the threads, so that the open segment is written.
    pub fn stop(&self) {
        let runtime = match self.runtime.lock() {
            Ok(mut guard) => guard.take(),
            Err(poisoned) => poisoned.into_inner().take(),
        };
        if let Some(rt) = runtime {
            rt.stop();
        }
    }
}

fn lock<T>(m: &Mutex<T>) -> CmdResult<MutexGuard<'_, T>> {
    m.lock()
        .map_err(|_| CommandError::Internal("tracker lock poisoned".into()))
}

#[cfg(test)]
pub mod tests {
    use std::sync::{Arc, mpsc};
    use std::thread;

    use tracker_base::draft::Draft;
    use tracker_base::model::{FakeClock, Heartbeat, PassiveReason};
    use tracker_base::modules::ModuleSet;
    use tracker_base::source::HeartbeatSource;
    use tracker_base::stage::Stage;
    use tracker_base::test_support::HANG;

    use super::*;

    const T0: i64 = 1_765_000_000_000;

    /// A tracker without threads or files.
    pub fn in_memory() -> Tracker {
        let db = || Mutex::new(tracker_store::open_in_memory().expect("db"));
        Tracker {
            runtime: Mutex::default(),
            stats_reader: db(),
            live_reader: db(),
            writer: db(),
            db_path: "no-such-folder/tracker.db".into(),
            tabs: SharedTabs::default(),
            modules: Arc::default(),
        }
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let name = format!("activity-tracker-shell-{tag}-{}", std::process::id());
        let dir = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("mkdir");
        dir
    }

    /// Says when a sample reached the collector, and holds it there until
    /// the test lets go: a collector that is busy.
    #[derive(Debug)]
    struct Busy {
        reached: mpsc::Sender<()>,
        go_on: mpsc::Receiver<()>,
    }

    impl Stage for Busy {
        fn run<'a>(&mut self, _: &'a Heartbeat, _: &mut Draft<'a>) {
            let _ = self.reached.send(());
            let _ = self.go_on.recv();
        }
    }

    struct Desktop;

    impl HeartbeatSource for Desktop {
        fn sample(&mut self, ts_ms: i64, mono_ms: u64) -> Heartbeat {
            Heartbeat {
                ts_ms,
                mono_ms,
                window: None,
                last_input_ms: ts_ms,
                last_gamepad_ms: None,
                last_synthetic_ms: None,
                signals: PassiveReason::NONE,
                modules: ModuleSet::all(),
                audible_others: Arc::default(),
            }
        }
    }

    fn start(dir: &Path, stages: Vec<Box<dyn Stage>>) -> Tracker {
        let path = dir.join("tracker.db");
        let conn = tracker_store::open(&path).expect("open");
        let clock = Arc::new(FakeClock::new(T0));
        // One sample at the start, the next one never.
        let rt = Runtime::start(conn, clock, u64::from(u32::MAX), stages, || Desktop);
        Tracker::with(
            Some(rt.expect("start")),
            &path,
            SharedTabs::default(),
            Arc::default(),
        )
        .expect("tracker")
    }

    fn work_beside_a_query(tracker: &Tracker) {
        assert!(tracker.snapshot_within(HANG).is_some());
        let hour = &tracker_store::settings::DAY_START_HOUR;
        let changed = tracker.change(|conn| Ok(hour.write(conn, 6)?));
        changed.expect("a setting is stored");
        let conn = tracker.live_reader().expect("live reader");
        assert_eq!(hour.read(&conn).expect("setting"), 6);
        tracker.pause(Pause::UntilResumed).expect("pause");
        assert_eq!(tracker.pause_state(), Some(Pause::UntilResumed));
        assert!(tracker.resume());
    }

    /// The dashboard loads a month (P3): the live view, the settings and the
    /// pause go on meanwhile.
    #[test]
    fn a_slow_query_keeps_nothing_else_waiting() {
        let dir = temp_dir("slow-query");
        let tracker = start(&dir, Vec::new());
        let (done, others) = mpsc::channel();
        thread::scope(|s| {
            let conn = tracker.stats_reader().expect("reader");
            let mut query = conn.prepare("SELECT name FROM sqlite_master").expect("sql");
            let mut rows = query.query([]).expect("query");
            assert!(rows.next().expect("row").is_some(), "more rows to come");

            s.spawn(|| {
                work_beside_a_query(&tracker);
                done.send(()).expect("the test waits");
            });
            let in_time = others.recv_timeout(HANG);
            assert!(rows.next().expect("row").is_some(), "still running");
            drop(rows);
            drop(query);
            drop(conn);
            in_time.expect("nothing waited for the query");
        });
        tracker.stop();
        drop(tracker);
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }

    /// R4: who waits for a snapshot holds no lock the pause needs.
    #[test]
    fn a_pause_does_not_wait_for_a_snapshot() {
        let dir = temp_dir("slow-snapshot");
        let (reached, is_busy) = mpsc::channel();
        let (go_on, waiting) = mpsc::channel();
        let busy = Busy {
            reached,
            go_on: waiting,
        };
        let tracker = start(&dir, vec![Box::new(busy)]);
        is_busy.recv_timeout(HANG).expect("the collector is busy");
        thread::scope(|s| {
            let (asking, asks) = mpsc::channel();
            let tracker = &tracker;
            let snapshot = s.spawn(move || {
                let _ = asking.send(());
                tracker.snapshot_within(HANG)
            });
            asks.recv_timeout(HANG).expect("a snapshot is asked for");
            tracker.pause(Pause::UntilResumed).expect("pause");
            assert_eq!(tracker.pause_state(), Some(Pause::UntilResumed));
            assert!(!snapshot.is_finished(), "nothing could answer yet");
            drop(go_on);
            assert!(snapshot.join().expect("thread").is_some());
        });
        tracker.stop();
        drop(tracker);
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }
}
