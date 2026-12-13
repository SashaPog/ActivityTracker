//! The app's end of the host ⇄ app pipe (SPEC §7.1, §7.2): accepts one
//! connection per native host process, decodes extension messages, lets
//! the [`BrowserHub`] answer them and hands them on as [`BrowserEvent`]s.
//!
//! Logs message types only, never contents (§10).

use std::io;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use tracker_base::model::Clock;

use super::hub::{BrowserEvent, BrowserEventKind, BrowserHub, Outbox};
use super::protocol::{AppMessage, ExtMessage, FrameError, read_message, write_message};
use crate::platform::windows::pipe::{PipeConn, PipeListener};

/// Wait before creating a pipe instance again after a failure.
const RETRY: Duration = Duration::from_secs(5);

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
        write_message(&mut &*self.conn, msg).is_ok()
    }
}

/// Starts the accept loop on its own thread. It runs for the life of the
/// process.
pub fn spawn(
    pipe_name: String,
    sid: &str,
    hub: Arc<BrowserHub>,
    clock: Arc<dyn Clock>,
    on_event: Arc<EventFn>,
) -> io::Result<JoinHandle<()>> {
    let mut listener = PipeListener::new(&pipe_name, sid);
    thread::Builder::new()
        .name("browser-pipe".into())
        .spawn(move || {
            let mut failures = 0u32;
            loop {
                match listener.accept() {
                    Ok(conn) => {
                        failures = 0;
                        serve(conn, &hub, &clock, &on_event);
                    }
                    Err(e) => {
                        failures += 1;
                        // Once, then every 12th try (a minute), not every 5 s.
                        if failures == 1 || failures.is_multiple_of(12) {
                            tracing::error!(error = %e, failures, "browser pipe unavailable");
                        }
                        thread::sleep(RETRY);
                    }
                }
            }
        })
}

/// Registers a new connection and reads it on its own thread.
fn serve(conn: PipeConn, hub: &Arc<BrowserHub>, clock: &Arc<dyn Clock>, on_event: &Arc<EventFn>) {
    let conn = Arc::new(conn);
    let out = Arc::new(PipeOutbox {
        conn: Arc::clone(&conn),
        write: Mutex::new(()),
    });
    let id = hub.connect(out, clock.now_ms());
    tracing::info!(conn = id, "browser host connected");
    on_event(BrowserEvent {
        conn: id,
        received_ms: clock.now_ms(),
        kind: BrowserEventKind::Connected,
    });

    let hub = Arc::clone(hub);
    let clock = Arc::clone(clock);
    let on_event = Arc::clone(on_event);
    let spawned = thread::Builder::new()
        .name("browser-conn".into())
        .spawn(move || {
            let mut invalid = 0u32;
            loop {
                match read_message::<ExtMessage>(&mut &*conn) {
                    Ok(Some(msg)) => {
                        let now = clock.now_ms();
                        if cfg!(debug_assertions) {
                            let t = msg.kind();
                            match &msg {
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
                        hub.on_message(id, &msg, now);
                        if let ExtMessage::Hello { .. } = &msg
                            && let Some(browser) = hub.browser_of(id)
                        {
                            tracing::info!(conn = id, browser, "browser hello");
                        }
                        on_event(BrowserEvent {
                            conn: id,
                            received_ms: now,
                            kind: BrowserEventKind::Message(msg),
                        });
                    }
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
            hub.disconnect(id);
            tracing::info!(conn = id, "browser host disconnected");
            on_event(BrowserEvent {
                conn: id,
                received_ms: clock.now_ms(),
                kind: BrowserEventKind::Disconnected,
            });
        });
    if let Err(e) = spawned {
        tracing::error!(error = %e, "cannot start a browser connection thread");
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use tracker_base::model::SystemClock;

    use super::*;
    use crate::browser::protocol::TrackingStatus;
    use crate::platform::windows::pipe::current_user_sid;

    #[test]
    fn a_test_client_gets_resync_then_hello_ack() {
        let name = format!(
            r"\\.\pipe\activity-tracker-test-server-{}",
            std::process::id()
        );
        let sid = current_user_sid().unwrap();
        let hub = Arc::new(BrowserHub::new(|_| TrackingStatus {
            tracking: true,
            app_version: Some("test".into()),
            ..TrackingStatus::default()
        }));
        let (tx, rx) = mpsc::channel();
        let tx = Mutex::new(tx);
        spawn(
            name.clone(),
            &sid,
            Arc::clone(&hub),
            Arc::new(SystemClock::new()),
            Arc::new(move |ev: BrowserEvent| {
                let _ = tx.lock().unwrap().send(ev.kind);
            }),
        )
        .unwrap();

        let client = loop {
            match PipeConn::connect(&name) {
                Ok(c) => break c,
                Err(_) => thread::sleep(Duration::from_millis(10)),
            }
        };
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
        crate::browser::protocol::write_frame(&mut &client, b"{\"t\":\"nope\",\"v\":1}").unwrap();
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
    }
}
