//! Browser messages (SPEC §7.3) and their framing (§7.2).
//!
//! Every frame is a 4-byte little-endian length followed by that many bytes
//! of UTF-8 JSON, on the browser's stdio and on the host ⇄ app pipe alike.
//! Every message is a JSON object with `"t"` (its type) and `"v": 1`.
//!
//! Nothing here is browser-specific (§0, task 4.0): the same messages serve
//! every Chromium browser and, later, Firefox (task 8.11).

use std::io::{self, Read, Write};

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// The protocol version every message carries as `"v"`.
pub const PROTOCOL_VERSION: u8 = 1;

/// The largest frame either side accepts (§7.2: host → browser ≤ 1 MB; the
/// same cap protects the app from a broken or hostile peer).
pub const MAX_FRAME: usize = 1024 * 1024;

/// Titles and URLs from the extension are cut to these lengths (in
/// characters), and a list of tabs to this many: it is data from outside, and
/// the strings reach the database.
pub const MAX_TITLE_CHARS: usize = 512;
pub const MAX_URL_CHARS: usize = 2048;
pub const MAX_AUDIBLE_TABS: usize = 256;

/// A framing or message error. Never carries message contents (titles and
/// URLs must not reach the log, §10).
#[derive(Debug, Error)]
pub enum FrameError {
    #[error("i/o error: {0}")]
    Io(#[from] io::Error),
    /// A frame announced (or a writer tried to send) more than `MAX_FRAME`.
    #[error("frame of {0} bytes exceeds the limit")]
    TooLarge(usize),
    /// The stream ended inside a frame.
    #[error("stream ended inside a frame")]
    Truncated,
    /// The frame is not a valid message (bad JSON, unknown type, wrong
    /// version). Holds the frame length only.
    #[error("invalid message ({len} bytes)")]
    Invalid { len: usize },
}

/// Reads one frame. `Ok(None)` is a clean end of stream between frames.
/// Short reads are retried until the frame is complete.
pub fn read_frame(r: &mut impl Read) -> Result<Option<Vec<u8>>, FrameError> {
    let mut len_buf = [0u8; 4];
    let mut got = 0;
    while got < len_buf.len() {
        let Some(rest) = len_buf.get_mut(got..) else {
            break;
        };
        match r.read(rest) {
            Ok(0) if got == 0 => return Ok(None),
            Ok(0) => return Err(FrameError::Truncated),
            Ok(n) => got += n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e.into()),
        }
    }
    let len = u32::from_le_bytes(len_buf) as usize;
    if len > MAX_FRAME {
        return Err(FrameError::TooLarge(len));
    }
    let mut body = vec![0u8; len];
    match r.read_exact(&mut body) {
        Ok(()) => Ok(Some(body)),
        Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => Err(FrameError::Truncated),
        Err(e) => Err(e.into()),
    }
}

/// Writes one frame (length and body) and flushes.
pub fn write_frame(w: &mut impl Write, body: &[u8]) -> Result<(), FrameError> {
    if body.len() > MAX_FRAME {
        return Err(FrameError::TooLarge(body.len()));
    }
    // The cast cannot truncate: MAX_FRAME fits in u32.
    let len = (body.len() as u32).to_le_bytes();
    w.write_all(&len)?;
    w.write_all(body)?;
    w.flush()?;
    Ok(())
}

const fn yes() -> bool {
    true
}

/// A tab that plays sound or a visible video (§7.3 `audible`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudibleTab {
    pub window_id: i64,
    pub tab_id: i64,
    pub url: String,
    pub title: String,
    /// It can be heard; `false`: listed for its silent video only.
    #[serde(default = "yes")]
    pub audible: bool,
    /// A video plays in it where it can be seen (SPEC §3.3). Extensions up
    /// to 0.4.1 do not say.
    #[serde(default)]
    pub video: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub genre: Option<String>,
}

/// Privacy level of a quick-add rule (§6.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuickAddLevel {
    Ignore,
    Alias,
}

/// Extension → app (§7.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum ExtMessage {
    /// On connect. `browser` comes from `navigator.userAgentData`
    /// (`chrome`, `edge`, `brave`, `opera`, `vivaldi`, `chromium`, …).
    Hello {
        browser: String,
        ext_version: String,
        /// Whether "Allow in Incognito" is on for the extension (task
        /// 4.12): only then can it report incognito windows. `None` from
        /// extensions before 0.4.1.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        incognito_allowed: Option<bool>,
    },
    /// The active tab of the focused window changed.
    Tab {
        ts: i64,
        window_id: i64,
        tab_id: i64,
        url: String,
        title: String,
        audible: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        genre: Option<String>,
    },
    /// No window of this profile is focused (another app, another profile,
    /// or an incognito window the extension may not see).
    FocusNone { ts: i64 },
    /// An incognito window of this profile is focused (task 4.12; needs
    /// "Allow in Incognito"). Never carries a URL or title.
    Incognito { ts: i64 },
    /// The set of audible tabs changed (background layers, phase 5).
    Audible { tabs: Vec<AudibleTab> },
    /// Whether a video plays in any visible tab of this profile (SPEC
    /// §4.2.1). Never says which.
    Video { playing: bool },
    /// Every 20 s while connected.
    Keepalive { ts: i64 },
    /// Popup "Hide this site" (phase 6).
    QuickAdd {
        req_id: u32,
        host: String,
        level: QuickAddLevel,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        alias_name: Option<String>,
        /// Also convert what is recorded already (SPEC §6.3).
        #[serde(default)]
        apply_past: bool,
    },
    /// Popup: alias names for quick add (phase 6).
    GetAliases,
    /// The open popup asks for a fresh `status` once a second (task 4.7).
    /// `url`: the active tab of the popup's own window (task 4.7.1), so the
    /// status names that tab's site even though the popup has the focus.
    GetStatus {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        url: Option<String>,
    },
}

/// Cuts `s` to at most `max` characters.
fn cut(s: &mut String, max: usize) {
    if let Some((end, _)) = s.char_indices().nth(max) {
        s.truncate(end);
    }
}

impl AudibleTab {
    fn limited(mut self) -> Self {
        cut(&mut self.url, MAX_URL_CHARS);
        cut(&mut self.title, MAX_TITLE_CHARS);
        self
    }
}

impl ExtMessage {
    /// The message with its titles and URLs cut to the limits, and no more
    /// tabs than [`MAX_AUDIBLE_TABS`].
    #[must_use]
    pub fn limited(self) -> Self {
        match self {
            ExtMessage::Tab {
                ts,
                window_id,
                tab_id,
                mut url,
                mut title,
                audible,
                genre,
            } => {
                cut(&mut url, MAX_URL_CHARS);
                cut(&mut title, MAX_TITLE_CHARS);
                ExtMessage::Tab {
                    ts,
                    window_id,
                    tab_id,
                    url,
                    title,
                    audible,
                    genre,
                }
            }
            ExtMessage::Audible { tabs } => ExtMessage::Audible {
                tabs: tabs
                    .into_iter()
                    .take(MAX_AUDIBLE_TABS)
                    .map(AudibleTab::limited)
                    .collect(),
            },
            ExtMessage::GetStatus { url } => ExtMessage::GetStatus {
                url: url.map(|mut u| {
                    cut(&mut u, MAX_URL_CHARS);
                    u
                }),
            },
            ExtMessage::QuickAdd {
                req_id,
                mut host,
                level,
                mut alias_name,
                apply_past,
            } => {
                cut(&mut host, MAX_URL_CHARS);
                if let Some(name) = alias_name.as_mut() {
                    cut(name, MAX_TITLE_CHARS);
                }
                ExtMessage::QuickAdd {
                    req_id,
                    host,
                    level,
                    alias_name,
                    apply_past,
                }
            }
            other => other,
        }
    }

    /// The `"t"` value, for logs (never the contents).
    pub fn kind(&self) -> &'static str {
        match self {
            ExtMessage::Hello { .. } => "hello",
            ExtMessage::Tab { .. } => "tab",
            ExtMessage::FocusNone { .. } => "focus_none",
            ExtMessage::Incognito { .. } => "incognito",
            ExtMessage::Audible { .. } => "audible",
            ExtMessage::Video { .. } => "video",
            ExtMessage::Keepalive { .. } => "keepalive",
            ExtMessage::QuickAdd { .. } => "quick_add",
            ExtMessage::GetAliases => "get_aliases",
            ExtMessage::GetStatus { .. } => "get_status",
        }
    }
}

/// The current site as the popup shows it (task 4.7): privacy-filtered,
/// registrable domain only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiteStatus {
    pub domain: String,
    /// Used time on this site today.
    pub today_ms: i64,
}

/// Tracking status (§7.3 `hello_ack` and `status`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TrackingStatus {
    /// Not paused.
    pub tracking: bool,
    /// End of a timed pause (UTC epoch ms); absent when not paused or
    /// paused until resumed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paused_until: Option<i64>,
    pub private_mode: bool,
    /// Today's used time (§8), for the popup.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub today_used_ms: Option<i64>,
    /// The site in front, if a browser with extension data is in front and
    /// the time is stored under its own name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site: Option<SiteStatus>,
    /// The app's version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app_version: Option<String>,
    /// The popup shows durations with seconds (task 4.7.2).
    #[serde(default)]
    pub show_seconds: bool,
    /// The Video module is off: the extension stops watching for videos
    /// (R.15.5). Absent from an app that has no such module.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub video_off: bool,
}

/// App → extension (§7.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum AppMessage {
    /// After `hello`.
    HelloAck(TrackingStatus),
    /// The app (re)connected: the extension sends a fresh `tab` and `audible`.
    Resync,
    /// Tracking status changed, or the popup asked (`get_status`).
    Status(TrackingStatus),
    QuickAddResult {
        req_id: u32,
        ok: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        error: Option<String>,
    },
    /// Alias names only, never patterns.
    Aliases { names: Vec<String> },
    /// The Browser module is switched off and the pipe is about to close
    /// (R.15.5). An extension that doesn't know it just sees the pipe close.
    Bye,
}

/// A message with the `"v"` field around it.
#[derive(Serialize, Deserialize)]
struct Envelope<M> {
    v: u8,
    #[serde(flatten)]
    msg: M,
}

/// Serializes a message with `"v": 1`.
pub fn encode<M: Serialize>(msg: &M) -> Vec<u8> {
    let env = Envelope {
        v: PROTOCOL_VERSION,
        msg,
    };
    // Serializing these plain structs to a Vec cannot fail (no maps with
    // non-string keys, no failing Serialize impls); fall back to an empty
    // object rather than panic.
    serde_json::to_vec(&env).unwrap_or_else(|_| b"{}".to_vec())
}

/// Parses a message; any other version, an unknown type or bad JSON is
/// `FrameError::Invalid`.
pub fn decode<M: for<'de> Deserialize<'de>>(body: &[u8]) -> Result<M, FrameError> {
    let invalid = FrameError::Invalid { len: body.len() };
    let env: Envelope<M> = serde_json::from_slice(body).map_err(|_| invalid)?;
    if env.v != PROTOCOL_VERSION {
        return Err(FrameError::Invalid { len: body.len() });
    }
    Ok(env.msg)
}

/// Reads and decodes one message. `Ok(None)` is a clean end of stream.
pub fn read_message<M: for<'de> Deserialize<'de>>(
    r: &mut impl Read,
) -> Result<Option<M>, FrameError> {
    match read_frame(r)? {
        None => Ok(None),
        Some(body) => decode(&body).map(Some),
    }
}

/// Encodes and writes one message.
pub fn write_message<M: Serialize>(w: &mut impl Write, msg: &M) -> Result<(), FrameError> {
    write_frame(w, &encode(msg))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn long(n: usize) -> String {
        "é".repeat(n)
    }

    #[test]
    fn long_titles_and_urls_are_cut_on_a_character() {
        let tab = ExtMessage::Tab {
            ts: 1,
            window_id: 1,
            tab_id: 1,
            url: long(MAX_URL_CHARS + 50),
            title: long(MAX_TITLE_CHARS + 50),
            audible: false,
            genre: None,
        };
        let ExtMessage::Tab { url, title, .. } = tab.limited() else {
            panic!("a tab");
        };
        assert_eq!(url.chars().count(), MAX_URL_CHARS);
        assert_eq!(title.chars().count(), MAX_TITLE_CHARS);
        let status = ExtMessage::GetStatus {
            url: Some(long(MAX_URL_CHARS + 1)),
        };
        let ExtMessage::GetStatus { url: Some(url) } = status.limited() else {
            panic!("a status");
        };
        assert_eq!(url.chars().count(), MAX_URL_CHARS);
    }

    #[test]
    fn a_message_within_the_limits_is_not_changed() {
        for m in ext_samples() {
            assert_eq!(m.clone().limited(), m);
        }
    }

    #[test]
    fn a_list_of_tabs_is_cut_in_length_and_in_each_tab() {
        let tab = |i: i64| AudibleTab {
            window_id: 1,
            tab_id: i,
            url: long(MAX_URL_CHARS + 1),
            title: long(MAX_TITLE_CHARS + 1),
            audible: true,
            video: false,
            genre: None,
        };
        let tabs = (0..(MAX_AUDIBLE_TABS as i64 + 40)).map(tab).collect();
        let ExtMessage::Audible { tabs } = (ExtMessage::Audible { tabs }).limited() else {
            panic!("tabs");
        };
        assert_eq!(tabs.len(), MAX_AUDIBLE_TABS);
        assert!(tabs.iter().all(|t| t.url.chars().count() == MAX_URL_CHARS
            && t.title.chars().count() == MAX_TITLE_CHARS));
    }

    fn ext_samples() -> Vec<ExtMessage> {
        vec![
            ExtMessage::Hello {
                browser: "chrome".into(),
                ext_version: "0.4.0".into(),
                incognito_allowed: None,
            },
            ExtMessage::Tab {
                ts: 1_765_400_000_000,
                window_id: 7,
                tab_id: 42,
                url: "https://www.youtube.com/watch?v=abc&t=10".into(),
                title: "Video – ünïcødé".into(),
                audible: true,
                genre: Some("Music".into()),
            },
            ExtMessage::Tab {
                ts: 1,
                window_id: 1,
                tab_id: 2,
                url: "chrome://newtab/".into(),
                title: String::new(),
                audible: false,
                genre: None,
            },
            ExtMessage::FocusNone { ts: 5 },
            ExtMessage::Audible {
                tabs: vec![AudibleTab {
                    window_id: 1,
                    tab_id: 3,
                    url: "https://music.example/".into(),
                    title: "Song".into(),
                    audible: false,
                    video: true,
                    genre: None,
                }],
            },
            ExtMessage::Audible { tabs: vec![] },
            ExtMessage::Video { playing: true },
            ExtMessage::Keepalive { ts: 9 },
            ExtMessage::QuickAdd {
                req_id: 3,
                host: "reddit.com".into(),
                level: QuickAddLevel::Alias,
                alias_name: Some("Reading".into()),
                apply_past: true,
            },
            ExtMessage::QuickAdd {
                req_id: 4,
                host: "reddit.com".into(),
                level: QuickAddLevel::Ignore,
                alias_name: None,
                apply_past: false,
            },
            ExtMessage::GetAliases,
            ExtMessage::GetStatus { url: None },
            ExtMessage::GetStatus {
                url: Some("https://www.youtube.com/watch?v=x".into()),
            },
        ]
    }

    fn app_samples() -> Vec<AppMessage> {
        let status = TrackingStatus {
            tracking: false,
            paused_until: Some(1_765_400_900_000),
            private_mode: false,
            today_used_ms: Some(3_600_000),
            site: Some(SiteStatus {
                domain: "youtube.com".into(),
                today_ms: 60_000,
            }),
            app_version: Some("0.4.0".into()),
            show_seconds: true,
            video_off: true,
        };
        vec![
            AppMessage::HelloAck(TrackingStatus {
                tracking: true,
                ..TrackingStatus::default()
            }),
            AppMessage::HelloAck(status.clone()),
            AppMessage::Resync,
            AppMessage::Bye,
            AppMessage::Status(status),
            AppMessage::QuickAddResult {
                req_id: 3,
                ok: false,
                error: Some("pin".into()),
            },
            AppMessage::QuickAddResult {
                req_id: 4,
                ok: true,
                error: None,
            },
            AppMessage::Aliases {
                names: vec!["Reading".into(), "Project B".into()],
            },
        ]
    }

    #[test]
    fn every_message_round_trips_through_a_frame() {
        let mut buf = Vec::new();
        for m in ext_samples() {
            write_message(&mut buf, &m).unwrap();
        }
        for m in app_samples() {
            write_message(&mut buf, &m).unwrap();
        }
        let mut r = buf.as_slice();
        for m in ext_samples() {
            assert_eq!(read_message::<ExtMessage>(&mut r).unwrap(), Some(m));
        }
        for m in app_samples() {
            assert_eq!(read_message::<AppMessage>(&mut r).unwrap(), Some(m));
        }
        assert!(read_message::<ExtMessage>(&mut r).unwrap().is_none());
    }

    #[test]
    fn wire_format_matches_the_spec() {
        let v: Value = serde_json::from_slice(&encode(&ExtMessage::FocusNone { ts: 5 })).unwrap();
        assert_eq!(v, json!({"t": "focus_none", "v": 1, "ts": 5}));
        let v: Value = serde_json::from_slice(&encode(&AppMessage::Resync)).unwrap();
        assert_eq!(v, json!({"t": "resync", "v": 1}));
        let v: Value = serde_json::from_slice(&encode(&AppMessage::HelloAck(TrackingStatus {
            tracking: true,
            ..TrackingStatus::default()
        })))
        .unwrap();
        assert_eq!(
            v,
            json!({"t": "hello_ack", "v": 1, "tracking": true, "private_mode": false, "show_seconds": false})
        );
        // What the extension sends: optional fields absent, extra fields ignored.
        let tab: ExtMessage = decode(
            br#"{"t":"tab","v":1,"ts":1,"window_id":2,"tab_id":3,"url":"u","title":"x","audible":false,"extra":1}"#,
        )
        .unwrap();
        assert!(matches!(tab, ExtMessage::Tab { genre: None, .. }));
    }

    #[test]
    fn bad_messages_are_invalid() {
        for body in [
            &br#"{"t":"tab","v":2,"ts":1}"#[..],
            br#"{"t":"nope","v":1}"#,
            br#"{"v":1}"#,
            br#"{"t":"keepalive","ts":1}"#,
            br#"not json"#,
        ] {
            assert!(
                matches!(decode::<ExtMessage>(body), Err(FrameError::Invalid { len }) if len == body.len())
            );
        }
    }

    /// A reader that hands out at most `step` bytes per call.
    struct Trickle<'a> {
        data: &'a [u8],
        step: usize,
    }

    impl Read for Trickle<'_> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            let n = self.step.min(buf.len()).min(self.data.len());
            buf[..n].copy_from_slice(&self.data[..n]);
            self.data = &self.data[n..];
            Ok(n)
        }
    }

    #[test]
    fn partial_reads_assemble_whole_frames() {
        let mut buf = Vec::new();
        write_frame(&mut buf, b"hello").unwrap();
        write_frame(&mut buf, b"").unwrap();
        write_frame(&mut buf, &[7u8; 1000]).unwrap();
        for step in [1, 3, 4, 5, 64] {
            let mut r = Trickle { data: &buf, step };
            assert_eq!(read_frame(&mut r).unwrap().unwrap(), b"hello");
            assert_eq!(read_frame(&mut r).unwrap().unwrap(), b"");
            assert_eq!(read_frame(&mut r).unwrap().unwrap(), vec![7u8; 1000]);
            assert!(read_frame(&mut r).unwrap().is_none());
        }
    }

    #[test]
    fn truncated_streams_are_errors() {
        let mut buf = Vec::new();
        write_frame(&mut buf, b"hello").unwrap();
        // Inside the length.
        assert!(matches!(
            read_frame(&mut &buf[..2]),
            Err(FrameError::Truncated)
        ));
        // Inside the body.
        assert!(matches!(
            read_frame(&mut &buf[..7]),
            Err(FrameError::Truncated)
        ));
    }

    #[test]
    fn oversize_frames_are_rejected() {
        let max = vec![b'x'; MAX_FRAME];
        let mut buf = Vec::new();
        write_frame(&mut buf, &max).unwrap();
        assert_eq!(
            read_frame(&mut buf.as_slice()).unwrap().unwrap().len(),
            MAX_FRAME
        );

        let too_big = vec![b'x'; MAX_FRAME + 1];
        let mut out = Vec::new();
        assert!(matches!(
            write_frame(&mut out, &too_big),
            Err(FrameError::TooLarge(n)) if n == MAX_FRAME + 1
        ));
        assert!(out.is_empty(), "nothing is written for an oversize frame");

        // A peer announcing more than the cap is refused before reading the body.
        let mut announced = ((MAX_FRAME + 1) as u32).to_le_bytes().to_vec();
        announced.extend_from_slice(b"short");
        assert!(matches!(
            read_frame(&mut announced.as_slice()),
            Err(FrameError::TooLarge(n)) if n == MAX_FRAME + 1
        ));
        let huge = u32::MAX.to_le_bytes();
        assert!(matches!(
            read_frame(&mut huge.as_slice()),
            Err(FrameError::TooLarge(_))
        ));
    }
}
