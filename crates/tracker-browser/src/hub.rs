//! Connected extension instances (SPEC §7.3, §7.4): who is connected, what
//! each last said, and the replies the app owes them (`resync` on connect,
//! `hello_ack`, `status`). Transport-free so it can be tested without pipes;
//! the pipe server (`pipe_server.rs`) feeds it.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use serde::Serialize;
use tracker_base::browsers::{BROWSERS, Browser};

use super::protocol::{AppMessage, ExtMessage, TrackingStatus};

/// One connection (one native host process, so one browser profile).
pub type ConnId = u64;

/// Somewhere to send app messages: the pipe to one host.
pub trait Outbox: Send + Sync {
    /// Sends one message; false if the connection is gone.
    fn send(&self, msg: &AppMessage) -> bool;
}

/// What the collector hears from the browsers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrowserEventKind {
    Connected,
    Message(ExtMessage),
    Disconnected,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowserEvent {
    pub conn: ConnId,
    /// Wall time it arrived, UTC epoch ms (the app's clock, not the
    /// extension's `ts`).
    pub received_ms: i64,
    pub kind: BrowserEventKind,
}

/// What the Settings page shows per connection (task 4.7).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ConnInfo {
    pub id: ConnId,
    /// From `hello`: `chrome`, `edge`, … (cleaned: lowercase ASCII letters,
    /// at most 32).
    pub browser: Option<String>,
    pub ext_version: Option<String>,
    /// From `hello` (task 4.12): "Allow in Incognito" is on.
    pub incognito_allowed: Option<bool>,
    pub connected_ms: i64,
    pub last_message_ms: Option<i64>,
}

/// After this long without a message a connection counts as silent (the
/// extension sends a keepalive every 20 s).
pub const SILENT_AFTER_MS: i64 = 60_000;

/// A browser's link state in Settings → Tracking (task 4.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum LinkState {
    /// Connected, a message within [`SILENT_AFTER_MS`].
    Connected,
    /// Connected, but silent for longer.
    NoMessages,
    /// No connection (extension not installed, browser closed or the
    /// extension cannot reach the host).
    NotConnected,
}

/// One browser's row in Settings → Tracking.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct BrowserLink {
    /// `chrome`, `edge`, … (registration ids).
    pub id: &'static str,
    pub name: &'static str,
    pub state: LinkState,
    pub ext_version: Option<String>,
    pub last_message_ms: Option<i64>,
    /// Connected extensions of this browser: one per profile (task 4.12).
    pub profiles: usize,
    /// "Allow in Incognito" over those: `Some(true)` only if every one
    /// reports it on, `Some(false)` if any reports it off, `None` if none
    /// reports it (extensions before 0.4.1).
    pub incognito_allowed: Option<bool>,
    /// Whether this browser's registry key points at our host manifest.
    pub host_registered: bool,
}

/// One row per known browser: its newest connection, if any.
pub fn browser_links(
    conns: &[ConnInfo],
    now_ms: i64,
    host_registered: impl Fn(&Browser) -> bool,
) -> Vec<BrowserLink> {
    BROWSERS
        .iter()
        .map(|t| {
            let mine = || conns.iter().filter(|c| c.browser.as_deref() == Some(t.id));
            let conn = mine().max_by_key(|c| c.last_message_ms.unwrap_or(c.connected_ms));
            let reported: Vec<bool> = mine().filter_map(|c| c.incognito_allowed).collect();
            let incognito_allowed = if reported.is_empty() {
                None
            } else {
                Some(reported.iter().all(|on| *on))
            };
            let state = match conn {
                None => LinkState::NotConnected,
                Some(c)
                    if now_ms - c.last_message_ms.unwrap_or(c.connected_ms) <= SILENT_AFTER_MS =>
                {
                    LinkState::Connected
                }
                Some(_) => LinkState::NoMessages,
            };
            BrowserLink {
                id: t.id,
                name: t.name,
                state,
                ext_version: conn.and_then(|c| c.ext_version.clone()),
                last_message_ms: conn.and_then(|c| c.last_message_ms),
                profiles: mine().count(),
                incognito_allowed,
                host_registered: host_registered(t),
            }
        })
        .collect()
}

/// Produces the current tracking status for `hello_ack` / `status`. The
/// argument is the popup's tab URL (`get_status`), if it sent one: the
/// status then names that tab's site, not whatever is in front.
pub type StatusFn = dyn Fn(Option<&str>) -> TrackingStatus + Send + Sync;

/// Answers what else the extension asks for (quick add, SPEC §6.6).
pub type AnswerFn = dyn Fn(&ExtMessage) -> Option<AppMessage> + Send + Sync;

struct Conn {
    out: Arc<dyn Outbox>,
    info: ConnInfo,
}

#[derive(Default)]
struct Inner {
    next_id: ConnId,
    conns: BTreeMap<ConnId, Conn>,
}

pub struct BrowserHub {
    inner: Mutex<Inner>,
    status: Box<StatusFn>,
    answer: Box<AnswerFn>,
}

impl std::fmt::Debug for BrowserHub {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BrowserHub").finish_non_exhaustive()
    }
}

/// Lowercase ASCII letters only, at most 32: a browser name from the
/// extension is data from outside, and it reaches the log and the UI.
pub fn clean_browser_name(s: &str) -> String {
    s.chars()
        .filter(char::is_ascii_alphabetic)
        .map(|c| c.to_ascii_lowercase())
        .take(32)
        .collect()
}

/// Digits and dots, at most 16 (an extension version).
fn clean_version(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_digit() || *c == '.')
        .take(16)
        .collect()
}

impl BrowserHub {
    pub fn new(status: impl Fn(Option<&str>) -> TrackingStatus + Send + Sync + 'static) -> Self {
        Self {
            inner: Mutex::new(Inner::default()),
            status: Box::new(status),
            answer: Box::new(|_| None),
        }
    }

    /// The hub that answers requests with `answer`.
    #[must_use]
    pub fn answering(
        mut self,
        answer: impl Fn(&ExtMessage) -> Option<AppMessage> + Send + Sync + 'static,
    ) -> Self {
        self.answer = Box::new(answer);
        self
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A host connected: asks the extension for its state (`resync`).
    pub fn connect(&self, out: Arc<dyn Outbox>, now_ms: i64) -> ConnId {
        let id = {
            let mut inner = self.lock();
            inner.next_id += 1;
            let id = inner.next_id;
            inner.conns.insert(
                id,
                Conn {
                    out: Arc::clone(&out),
                    info: ConnInfo {
                        id,
                        browser: None,
                        ext_version: None,
                        incognito_allowed: None,
                        connected_ms: now_ms,
                        last_message_ms: None,
                    },
                },
            );
            id
        };
        out.send(&AppMessage::Resync);
        id
    }

    /// Records a message and sends the reply it needs, if any.
    pub fn on_message(&self, id: ConnId, msg: &ExtMessage, now_ms: i64) {
        let out = {
            let mut inner = self.lock();
            let Some(conn) = inner.conns.get_mut(&id) else {
                return;
            };
            conn.info.last_message_ms = Some(now_ms);
            if let ExtMessage::Hello {
                browser,
                ext_version,
                incognito_allowed,
            } = msg
            {
                conn.info.browser = Some(clean_browser_name(browser));
                conn.info.ext_version = Some(clean_version(ext_version));
                conn.info.incognito_allowed = *incognito_allowed;
            }
            Arc::clone(&conn.out)
        };
        // The status may read the DB: build it outside the lock.
        match msg {
            ExtMessage::Hello { .. } => {
                out.send(&AppMessage::HelloAck((self.status)(None)));
            }
            ExtMessage::GetStatus { url } => {
                out.send(&AppMessage::Status((self.status)(url.as_deref())));
            }
            _ => {
                if let Some(reply) = (self.answer)(msg) {
                    out.send(&reply);
                }
            }
        }
    }

    pub fn disconnect(&self, id: ConnId) {
        self.lock().conns.remove(&id);
    }

    /// Sends `status` to every connection (the pause changed).
    pub fn broadcast_status(&self) {
        let outs: Vec<_> = self
            .lock()
            .conns
            .values()
            .map(|c| Arc::clone(&c.out))
            .collect();
        if outs.is_empty() {
            return;
        }
        let msg = AppMessage::Status((self.status)(None));
        for out in outs {
            out.send(&msg);
        }
    }

    /// Tells every connection that the Browser module is off and the pipe is
    /// about to close (R.15.5).
    pub fn broadcast_bye(&self) {
        let outs: Vec<_> = self
            .lock()
            .conns
            .values()
            .map(|c| Arc::clone(&c.out))
            .collect();
        for out in outs {
            out.send(&AppMessage::Bye);
        }
    }

    /// The connected instances, oldest first.
    pub fn connections(&self) -> Vec<ConnInfo> {
        self.lock().conns.values().map(|c| c.info.clone()).collect()
    }

    /// The browser name a connection announced, if it did.
    pub fn browser_of(&self, id: ConnId) -> Option<String> {
        self.lock().conns.get(&id)?.info.browser.clone()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::protocol::SiteStatus;

    /// Records what the app sent.
    #[derive(Default)]
    pub(crate) struct Recorder(pub Mutex<Vec<AppMessage>>);

    impl Outbox for Recorder {
        fn send(&self, msg: &AppMessage) -> bool {
            self.0.lock().unwrap().push(msg.clone());
            true
        }
    }

    impl Recorder {
        pub(crate) fn take(&self) -> Vec<AppMessage> {
            std::mem::take(&mut *self.0.lock().unwrap())
        }
    }

    fn hub() -> BrowserHub {
        // The site echoes the popup's URL, so tests see it was passed on.
        BrowserHub::new(|url| TrackingStatus {
            tracking: true,
            site: url.map(|u| SiteStatus {
                domain: u.into(),
                today_ms: 0,
            }),
            ..TrackingStatus::default()
        })
    }

    fn hello(browser: &str) -> ExtMessage {
        ExtMessage::Hello {
            browser: browser.into(),
            ext_version: "0.4.0".into(),
            incognito_allowed: None,
        }
    }

    #[test]
    fn connect_asks_for_a_resync_and_hello_gets_an_ack() {
        let hub = hub();
        let rec = Arc::new(Recorder::default());
        let id = hub.connect(rec.clone(), 100);
        assert_eq!(rec.take(), vec![AppMessage::Resync]);

        hub.on_message(id, &hello("Chrome"), 150);
        let ack = rec.take();
        assert!(matches!(&ack[..], [AppMessage::HelloAck(s)] if s.tracking));
        assert_eq!(
            hub.connections(),
            vec![ConnInfo {
                id,
                browser: Some("chrome".into()),
                ext_version: Some("0.4.0".into()),
                incognito_allowed: None,
                connected_ms: 100,
                last_message_ms: Some(150),
            }]
        );
        assert_eq!(hub.browser_of(id).as_deref(), Some("chrome"));
    }

    #[test]
    fn get_status_is_answered_and_other_messages_are_not() {
        let hub = hub();
        let rec = Arc::new(Recorder::default());
        let id = hub.connect(rec.clone(), 0);
        rec.take();
        hub.on_message(id, &ExtMessage::Keepalive { ts: 1 }, 10);
        assert!(rec.take().is_empty());
        hub.on_message(id, &ExtMessage::GetStatus { url: None }, 20);
        assert!(matches!(&rec.take()[..], [AppMessage::Status(s)] if s.site.is_none()));
        // The popup's own tab URL reaches the status builder.
        let url = Some("https://www.youtube.com/".to_string());
        hub.on_message(id, &ExtMessage::GetStatus { url }, 30);
        assert!(matches!(
            &rec.take()[..],
            [AppMessage::Status(s)] if s.site.as_ref().is_some_and(|x| x.domain == "https://www.youtube.com/")
        ));
        assert_eq!(hub.connections()[0].last_message_ms, Some(30));
    }

    #[test]
    fn a_request_gets_the_answer_given_for_it() {
        let hub = hub().answering(|msg| {
            matches!(msg, ExtMessage::GetAliases).then(|| AppMessage::Aliases {
                names: vec!["Reading".into()],
            })
        });
        let rec = Arc::new(Recorder::default());
        let id = hub.connect(rec.clone(), 0);
        rec.take();
        hub.on_message(id, &ExtMessage::GetAliases, 1);
        hub.on_message(id, &ExtMessage::Keepalive { ts: 1 }, 2);
        assert!(matches!(&rec.take()[..], [AppMessage::Aliases { names }] if names.len() == 1));
    }

    #[test]
    fn broadcast_reaches_every_connection_until_it_disconnects() {
        let hub = hub();
        let a = Arc::new(Recorder::default());
        let b = Arc::new(Recorder::default());
        let ia = hub.connect(a.clone(), 0);
        let _ib = hub.connect(b.clone(), 0);
        a.take();
        b.take();
        hub.broadcast_status();
        assert_eq!(a.take().len(), 1);
        assert_eq!(b.take().len(), 1);
        hub.disconnect(ia);
        hub.broadcast_status();
        assert!(a.take().is_empty());
        assert_eq!(b.take().len(), 1);
        assert_eq!(hub.connections().len(), 1);
        // Messages for a gone connection are ignored.
        hub.on_message(ia, &hello("edge"), 5);
        assert!(a.take().is_empty());
    }

    #[test]
    fn names_from_outside_are_cleaned() {
        assert_eq!(clean_browser_name("Edge"), "edge");
        assert_eq!(clean_browser_name("<script>x</script>"), "scriptxscript");
        assert_eq!(clean_browser_name(&"a".repeat(100)).len(), 32);
        assert_eq!(clean_version("1.2.3-beta<b>"), "1.2.3");
    }

    #[test]
    fn links_list_every_browser_with_its_newest_connection() {
        let conn = |id: ConnId, browser: &str, last: Option<i64>| ConnInfo {
            id,
            browser: Some(browser.into()),
            ext_version: Some("0.4.0".into()),
            incognito_allowed: Some(id != 1),
            connected_ms: 1_000,
            last_message_ms: last,
        };
        let now = 200_000;
        let conns = [
            conn(1, "chrome", Some(now - 70_000)),
            conn(2, "chrome", Some(now - 2_000)),
            conn(3, "opera", Some(now - 180_000)),
        ];
        let links = browser_links(&conns, now, |t| t.id != "brave");
        let row = |id: &str| links.iter().find(|l| l.id == id).expect("row");
        assert_eq!(links.len(), BROWSERS.len());
        assert_eq!(row("chrome").state, LinkState::Connected);
        assert_eq!(row("chrome").last_message_ms, Some(now - 2_000));
        // Task 4.12: two Chrome profiles; one has Allow in Incognito off.
        assert_eq!(row("chrome").profiles, 2);
        assert_eq!(row("chrome").incognito_allowed, Some(false));
        assert_eq!(row("opera").incognito_allowed, Some(true));
        assert_eq!(
            (row("edge").profiles, row("edge").incognito_allowed),
            (0, None)
        );
        assert_eq!(row("opera").state, LinkState::NoMessages);
        assert_eq!(row("edge").state, LinkState::NotConnected);
        assert_eq!(row("edge").ext_version, None);
        assert!(row("edge").host_registered);
        assert!(!row("brave").host_registered);
    }
}
