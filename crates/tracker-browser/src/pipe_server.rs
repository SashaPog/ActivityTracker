//! The app's end of the host ⇄ app pipe (SPEC §7.1, §7.2): accepts one
//! connection per native host process, decodes extension messages, lets
//! the [`BrowserHub`] answer them and hands them on as [`BrowserEvent`]s.
//!
//! Logs message types only, never contents (§10).

use std::io;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use tracker_base::model::Clock;
use tracker_win::pipe::{PipeConn, PipeListener, Stop};

use super::hub::{BrowserEvent, BrowserEventKind, BrowserHub, ConnId, Outbox};
use super::protocol::{AppMessage, ExtMessage, FrameError, read_message, write_message};

/// Wait before creating a pipe instance again after a failure.
const RETRY: Duration = Duration::from_secs(5);

/// At most this many hosts are served at once: a browser starts one host per
/// extension connection, so a handful is plenty. A connection beyond it is
/// closed at once.
pub const MAX_CONNECTIONS: usize = 16;

/// Receives what the browsers say, on the connection's reader thread.
pub type EventFn = dyn Fn(BrowserEvent) + Send + Sync;

/// A pipe as an [`Outbox`]; writes are serialized so frames from two
/// threads (a reply and a broadcast) never interleave.
struct PipeOutbox {
    conn: Arc<PipeConn>,
    write: Mutex<()>,
}

impl Outbox for PipeOutbox {
    fn send(&self, msg: &AppMessage) -> bool {
        let _guard = self.write.lock().unwrap_or_else(PoisonError::into_inner);
        if write_message(&mut &*self.conn, msg).is_ok() {
            return true;
        }
        // A host that doesn't read, or is gone: the frame may be half
        // written, so end the connection and let its reader tidy up.
        self.conn.cancel();
        false
    }
}

/// What every thread of the server shares.
struct Shared {
    hub: Arc<BrowserHub>,
    clock: Arc<dyn Clock>,
    on_event: Arc<EventFn>,
    /// The reader threads of the connections that are open or not yet joined.
    readers: Mutex<Vec<JoinHandle<()>>>,
}

/// The app's end of the pipe: an accept thread and a reader thread for each
/// connection. [`stop`](Self::stop) ends them all and waits for them.
pub struct PipeServer {
    stop: Arc<Stop>,
    shared: Arc<Shared>,
    accept: Option<JoinHandle<()>>,
}

impl PipeServer {
    /// Starts the accept loop on its own thread.
    pub fn start(
        pipe_name: &str,
        sid: &str,
        hub: Arc<BrowserHub>,
        clock: Arc<dyn Clock>,
        on_event: Arc<EventFn>,
    ) -> io::Result<Self> {
        let stop = Stop::new()?;
        let listener = PipeListener::new(pipe_name, sid).with_stop(Arc::clone(&stop));
        let shared = Arc::new(Shared {
            hub,
            clock,
            on_event,
            readers: Mutex::new(Vec::new()),
        });
        let worker = Arc::clone(&shared);
        let ending = Arc::clone(&stop);
        let accept = thread::Builder::new()
            .name("browser-pipe".into())
            .spawn(move || accept_loop(listener, &worker, &ending))?;
        Ok(Self {
            stop,
            shared,
            accept: Some(accept),
        })
    }

    /// Ends the accept loop and every connection, and waits for their
    /// threads. A wait in the middle of a read or a write ends at once.
    pub fn stop(&mut self) {
        self.stop.trigger();
        if let Some(accept) = self.accept.take()
            && accept.join().is_err()
        {
            tracing::error!("browser pipe thread panicked");
        }
        let readers = std::mem::take(&mut *lock(&self.shared.readers));
        for reader in readers {
            if reader.join().is_err() {
                tracing::error!("browser connection thread panicked");
            }
        }
    }
}

impl Drop for PipeServer {
    fn drop(&mut self) {
        self.stop();
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Accepts connections until stopped; after a failure, tries again later.
fn accept_loop(mut listener: PipeListener, shared: &Arc<Shared>, stop: &Stop) {
    let mut failures = 0u32;
    while !stop.is_set() {
        match listener.accept() {
            Ok(conn) => {
                failures = 0;
                admit(conn, shared);
            }
            Err(e) if e.kind() == io::ErrorKind::ConnectionAborted => break,
            Err(e) => {
                failures += 1;
                // Once, then every 12th try (a minute), not every 5 s.
                if failures == 1 || failures.is_multiple_of(12) {
                    tracing::error!(error = %e, failures, "browser pipe unavailable");
                }
                if stop.wait(RETRY) {
                    break;
                }
            }
        }
    }
}

/// Starts the reader of a new connection, unless there are too many.
fn admit(conn: PipeConn, shared: &Arc<Shared>) {
    let mut readers = lock(&shared.readers);
    // Threads of closed connections are done: join them.
    let (done, open): (Vec<_>, Vec<_>) = readers.drain(..).partition(JoinHandle::is_finished);
    done.into_iter().for_each(|r| {
        let _ = r.join();
    });
    *readers = open;
    if readers.len() >= MAX_CONNECTIONS {
        tracing::warn!(open = readers.len(), "too many browser hosts; one refused");
        return;
    }
    let worker = Arc::clone(shared);
    let spawned = thread::Builder::new()
        .name("browser-conn".into())
        .spawn(move || serve(conn, &worker));
    match spawned {
        Ok(reader) => readers.push(reader),
        Err(e) => tracing::error!(error = %e, "cannot start a browser connection thread"),
    }
}

/// One connection, from its start to its end.
fn serve(conn: PipeConn, shared: &Shared) {
    let conn = Arc::new(conn);
    let out = Arc::new(PipeOutbox {
        conn: Arc::clone(&conn),
        write: Mutex::new(()),
    });
    let id = shared.hub.connect(out, shared.clock.now_ms());
    tracing::info!(conn = id, "browser host connected");
    emit(shared, id, BrowserEventKind::Connected);
    read_messages(&conn, id, shared);
    shared.hub.disconnect(id);
    tracing::info!(conn = id, "browser host disconnected");
    emit(shared, id, BrowserEventKind::Disconnected);
}

fn emit(shared: &Shared, conn: ConnId, kind: BrowserEventKind) {
    (shared.on_event)(BrowserEvent {
        conn,
        received_ms: shared.clock.now_ms(),
        kind,
    });
}

/// Reads until the host goes away, the pipe breaks or the server stops.
fn read_messages(conn: &PipeConn, id: ConnId, shared: &Shared) {
    let mut invalid = 0u32;
    loop {
        match read_message::<ExtMessage>(&mut &*conn) {
            Ok(Some(msg)) => handle(msg.limited(), id, shared),
            // The frame was read whole; skip it and go on.
            Err(FrameError::Invalid { len }) => {
                invalid += 1;
                if invalid <= 3 {
                    tracing::warn!(conn = id, len, "invalid browser message dropped");
                }
            }
            Ok(None) => break,
            Err(e) => {
                tracing::warn!(conn = id, error = %e, "browser connection failed");
                break;
            }
        }
    }
}

fn handle(msg: ExtMessage, id: ConnId, shared: &Shared) {
    let now = shared.clock.now_ms();
    if cfg!(debug_assertions) {
        log_message(&msg, id);
    }
    shared.hub.on_message(id, &msg, now);
    if let ExtMessage::Hello { .. } = &msg
        && let Some(browser) = shared.hub.browser_of(id)
    {
        tracing::info!(conn = id, browser, "browser hello");
    }
    emit(shared, id, BrowserEventKind::Message(msg));
}

/// The kind of a message and counts, never its contents.
fn log_message(msg: &ExtMessage, id: ConnId) {
    let t = msg.kind();
    match msg {
        ExtMessage::Video { playing } => {
            tracing::info!(conn = id, t, playing, "browser message");
        }
        ExtMessage::Audible { tabs } => {
            let sound = tabs.iter().filter(|t| t.audible).count();
            let video = tabs.iter().filter(|t| t.video).count();
            tracing::info!(conn = id, t, sound, video, "browser message");
        }
        _ => tracing::info!(conn = id, t, "browser message"),
    }
}

#[cfg(test)]
mod tests {
    use std::io::Read;
    use std::sync::mpsc;
    use std::time::Instant;

    use tracker_base::model::SystemClock;
    use tracker_win::pipe::current_user_sid;

    use super::*;
    use crate::protocol::TrackingStatus;

    fn pipe_name(tag: &str) -> String {
        format!(
            r"\\.\pipe\activity-tracker-test-{tag}-{}",
            std::process::id()
        )
    }

    fn hub() -> Arc<BrowserHub> {
        Arc::new(BrowserHub::new(|_| TrackingStatus {
            tracking: true,
            app_version: Some("test".into()),
            ..TrackingStatus::default()
        }))
    }

    fn start(name: &str, hub: &Arc<BrowserHub>, on_event: Arc<EventFn>) -> PipeServer {
        let sid = current_user_sid().unwrap();
        let clock = Arc::new(SystemClock::new());
        PipeServer::start(name, &sid, Arc::clone(hub), clock, on_event).unwrap()
    }

    fn ignore() -> Arc<EventFn> {
        Arc::new(|_| {})
    }

    fn connect(name: &str) -> PipeConn {
        let until = Instant::now() + tracker_base::test_support::HANG;
        loop {
            match PipeConn::connect(name) {
                Ok(c) => return c,
                Err(_) if Instant::now() < until => thread::sleep(Duration::from_millis(5)),
                Err(e) => panic!("no pipe: {e}"),
            }
        }
    }

    fn wait_until(what: &str, mut done: impl FnMut() -> bool) {
        let until = Instant::now() + tracker_base::test_support::HANG;
        while !done() {
            assert!(Instant::now() < until, "{what}");
            thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn a_test_client_gets_resync_then_hello_ack() {
        let name = pipe_name("server");
        let hub = hub();
        let (tx, rx) = mpsc::channel();
        let tx = Mutex::new(tx);
        let mut server = start(
            &name,
            &hub,
            Arc::new(move |ev: BrowserEvent| {
                let _ = tx.lock().unwrap().send(ev.kind);
            }),
        );

        let client = connect(&name);
        let first: AppMessage = read_message(&mut &client).unwrap().unwrap();
        assert_eq!(first, AppMessage::Resync);
        let hello = ExtMessage::Hello {
            browser: "chrome".into(),
            ext_version: "0.4.0".into(),
            incognito_allowed: None,
        };
        write_message(&mut &client, &hello).unwrap();
        let ack: AppMessage = read_message(&mut &client).unwrap().unwrap();
        assert!(matches!(
            ack,
            AppMessage::HelloAck(TrackingStatus { tracking: true, .. })
        ));

        // An invalid frame is skipped; the connection stays usable.
        crate::protocol::write_frame(&mut &client, b"{\"t\":\"nope\",\"v\":1}").unwrap();
        write_message(&mut &client, &ExtMessage::GetStatus { url: None }).unwrap();
        let status: AppMessage = read_message(&mut &client).unwrap().unwrap();
        assert!(matches!(status, AppMessage::Status(_)));

        let recv = || rx.recv_timeout(tracker_base::test_support::HANG).unwrap();
        assert_eq!(recv(), BrowserEventKind::Connected);
        assert_eq!(recv(), BrowserEventKind::Message(hello));
        assert_eq!(
            recv(),
            BrowserEventKind::Message(ExtMessage::GetStatus { url: None })
        );
        assert_eq!(hub.connections().len(), 1);

        drop(client);
        assert_eq!(recv(), BrowserEventKind::Disconnected);
        assert!(hub.connections().is_empty());
        server.stop();
    }

    /// The threads of a server hold clones of what it was started with: when
    /// they are gone, only the test's own is left.
    #[test]
    fn a_hundred_starts_and_stops_leave_no_thread_behind() {
        let name = pipe_name("restart");
        let hub = hub();
        let on_event = ignore();
        for round in 0..100 {
            let mut server = start(&name, &hub, Arc::clone(&on_event));
            // Every other round with a host that is connected, and every
            // fourth also one that never reads.
            let clients: Vec<PipeConn> = (0..round % 3).map(|_| connect(&name)).collect();
            wait_until("hosts seen", || hub.connections().len() == clients.len());
            // Every fourth round a sender is stuck on a host that does not read.
            let flood = (round % 4 == 0).then(|| {
                let hub = Arc::clone(&hub);
                thread::spawn(move || (0..2000).for_each(|_| hub.broadcast_status()))
            });
            server.stop();
            drop(server);
            flood.into_iter().for_each(|f| f.join().unwrap());
            assert!(hub.connections().is_empty(), "round {round}");
            assert_eq!(Arc::strong_count(&hub), 1, "round {round}");
            assert_eq!(Arc::strong_count(&on_event), 1, "round {round}");
        }
    }

    #[test]
    fn a_host_that_does_not_read_cannot_hold_the_server() {
        let name = pipe_name("deaf");
        let hub = hub();
        let mut server = start(&name, &hub, ignore());
        let _deaf = connect(&name);
        wait_until("the host is seen", || hub.connections().len() == 1);
        // More than the pipe holds: the sender waits for the host to read.
        let sender = {
            let hub = Arc::clone(&hub);
            thread::spawn(move || (0..100_000).for_each(|_| hub.broadcast_status()))
        };
        thread::sleep(Duration::from_millis(300));
        assert!(!sender.is_finished(), "the pipe should be full by now");
        let started = Instant::now();
        server.stop();
        assert!(
            started.elapsed() < Duration::from_secs(4),
            "stopping took too long"
        );
        sender.join().unwrap();
    }

    #[test]
    fn hosts_beyond_the_limit_are_closed_at_once() {
        let name = pipe_name("many");
        let hub = hub();
        let mut server = start(&name, &hub, ignore());
        let clients: Vec<PipeConn> = (0..MAX_CONNECTIONS).map(|_| connect(&name)).collect();
        wait_until("all hosts seen", || {
            hub.connections().len() == MAX_CONNECTIONS
        });
        let extra = connect(&name);
        // Closed by the server: the client reads the end of the stream.
        let mut one = [0u8; 1];
        assert_eq!((&extra).read(&mut one).unwrap_or(0), 0);
        assert_eq!(hub.connections().len(), MAX_CONNECTIONS);
        // A place frees up when a host goes.
        drop(clients);
        wait_until("hosts gone", || hub.connections().is_empty());
        let again = connect(&name);
        let hello: AppMessage = read_message(&mut &again).unwrap().unwrap();
        assert_eq!(hello, AppMessage::Resync);
        server.stop();
    }
}
