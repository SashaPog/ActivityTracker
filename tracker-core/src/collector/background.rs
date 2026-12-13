//! Background layers (SPEC §3.3): what plays next to the window in front.
//!
//! Pure. [`pick`] chooses at most one source per layer from a heartbeat's
//! audible apps and the extensions' playing tabs; a [`BgLayer`] merges
//! the choice into segments. Neither touches the `main` layer.

use tracker_base::browsers::names_of;
use tracker_base::model::{
    Heartbeat, Layer, MUSIC_EXES, PassiveReason, SampleKey, Segment, SegmentId, is_music_url,
};
use tracker_store::Result;

use crate::collector::browser::{BrowserTabs, PlayingTab};
use crate::collector::merger::{Merge, Merger};

/// What plays in the background, borrowed from this tick's inputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BgRef<'a> {
    pub exe_name: &'a str,
    pub exe_path: &'a str,
    pub description: Option<&'a str>,
    /// The tab's URL, when an extension reports it.
    pub url: Option<&'a str>,
    /// The tab's or window's title; empty when there is none to store.
    pub title: &'a str,
    /// It can be heard.
    pub sound: bool,
    /// The extension reports its video as visible.
    pub video: bool,
}

impl BgRef<'_> {
    fn reason(&self) -> PassiveReason {
        let mut reason = PassiveReason::NONE;
        if self.sound {
            reason |= PassiveReason::AUDIO;
        }
        if self.video {
            reason |= PassiveReason::VIDEO;
        }
        reason
    }
}

fn is_browser(exe_lower: &str) -> bool {
    !names_of(exe_lower).is_empty()
}

/// An owned [`BgRef`] with the key it was stored under.
#[derive(Debug)]
struct Known {
    exe_name: String,
    exe_path: String,
    url: Option<String>,
    title: String,
    key: SampleKey,
}

impl Known {
    fn matches(&self, r: &BgRef<'_>) -> bool {
        self.title == r.title
            && self.url.as_deref() == r.url
            && self.exe_name == r.exe_name
            && self.exe_path == r.exe_path
    }
}

/// The choice for each layer.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Picks<'a> {
    pub watch: Option<BgRef<'a>>,
    pub audio: Option<BgRef<'a>>,
}

/// Chooses what each background layer records for `hb` (SPEC §3.3).
///
/// `bg_watch` is a video that can be seen: a tab in which the extension
/// reports a visible playing video, on any monitor, or a visible window of
/// another audible app on another monitor than the window in front. Music
/// apps and music sites never are. Every other sound is `bg_audio`.
///
/// One source per layer: what can be heard before a silent video, then the
/// one already recorded, then the first.
///
/// `front_tab` is the tab shown in front, if a browser is; it is the main
/// layer's and never counts here.
pub fn pick<'a>(
    hb: &'a Heartbeat,
    browsers: &'a BrowserTabs,
    front_tab: Option<i64>,
    watch_layer: &BgLayer,
    audio_layer: &BgLayer,
) -> Picks<'a> {
    let front = hb.window.as_ref();
    let mut watch: Option<BgRef<'a>> = None;
    let mut audio: Option<BgRef<'a>> = None;
    let mut add = |r: BgRef<'a>, seen: bool| {
        let (best, layer) = if seen {
            (&mut watch, watch_layer)
        } else {
            (&mut audio, audio_layer)
        };
        let rank = |r: &BgRef<'_>| (r.sound, layer.known_key(r).is_some());
        if best.as_ref().is_none_or(|b| rank(&r) > rank(b)) {
            *best = Some(r);
        }
    };

    for PlayingTab { app, tab, video } in browsers.playing_tabs(hb.ts_ms) {
        let in_front = front.is_some_and(|f| {
            f.exe_name == app.exe_name
                && (front_tab == Some(tab.tab_id)
                    || (!tab.title.is_empty() && f.title.starts_with(&tab.title)))
        });
        let seen = video && !is_music_url(&tab.url);
        if in_front || !(seen || tab.audible) {
            continue;
        }
        let r = BgRef {
            exe_name: &app.exe_name,
            exe_path: &app.exe_path,
            description: app.description.as_deref(),
            url: Some(&tab.url),
            title: &tab.title,
            sound: tab.audible,
            video: seen,
        };
        add(r, seen);
    }
    for src in hb.audible_others.iter().filter(|s| !s.focused) {
        // With an extension its tabs decide, not the browser's sound.
        if browsers.speaks_for(&src.exe_name) {
            continue;
        }
        let may_be_seen =
            !(MUSIC_EXES.contains(&src.exe_name.as_str()) || is_browser(&src.exe_name));
        let window = src
            .windows
            .iter()
            // Nothing in front (the desktop): every window is beside it.
            .filter(|w| may_be_seen && front.is_none_or(|f| f.monitor != w.monitor))
            .max_by_key(|w| w.area);
        let r = BgRef {
            exe_name: &src.exe_name,
            exe_path: &src.exe_path,
            description: src.description.as_deref(),
            url: None,
            title: window.map_or("", |w| &w.title),
            sound: true,
            video: false,
        };
        add(r, window.is_some());
    }
    Picks { watch, audio }
}

/// One background layer: its open segment and the source behind it.
#[derive(Debug)]
pub struct BgLayer {
    layer: Layer,
    merger: Merger,
    /// `end_ms` of the open segment as last written.
    written_end_ms: i64,
    known: Option<Known>,
    /// `[start, end)` of the recorded time from the live snapshot's settled
    /// point on (older spans are dropped by [`BgLayer::forget_before`]).
    recent: Vec<(i64, i64)>,
}

impl BgLayer {
    pub fn new(layer: Layer) -> Self {
        Self {
            layer,
            merger: Merger::new(),
            written_end_ms: i64::MIN,
            known: None,
            recent: Vec::new(),
        }
    }

    pub const fn layer(&self) -> Layer {
        self.layer
    }

    /// The key `r` was stored under, if it is what was recorded last: a
    /// steady source costs a few compares per tick.
    pub fn known_key(&self, r: &BgRef<'_>) -> Option<SampleKey> {
        self.known.as_ref().filter(|k| k.matches(r)).map(|k| k.key)
    }

    pub fn remember(&mut self, r: &BgRef<'_>, key: SampleKey) {
        self.known = Some(Known {
            exe_name: r.exe_name.to_owned(),
            exe_path: r.exe_path.to_owned(),
            url: r.url.map(str::to_owned),
            title: r.title.to_owned(),
            key,
        });
    }

    /// Adds a sample; returns a segment it closed that has to be written.
    /// A source that went quiet leaves its segment open: it grows again if
    /// the sound is back within the merge gap.
    pub fn push(&mut self, ts_ms: i64, key: SampleKey, r: &BgRef<'_>) -> Result<Option<Segment>> {
        let merged = self.merger.push(ts_ms, key)?;
        self.merger.add_reason(r.reason());
        if let Some(open) = self.merger.open() {
            match self.recent.last_mut() {
                Some(last) if last.0 == open.start_ms => last.1 = open.end_ms,
                _ => self.recent.push((open.start_ms, open.end_ms)),
            }
        }
        Ok(match merged {
            Merge::Started { closed } => closed.filter(|s| self.is_unwritten(s)),
            Merge::Extended => None,
        })
    }

    /// Ends the open segment, at `t_ms` at the latest; returns it if it has
    /// to be written.
    pub fn end_at(&mut self, t_ms: i64) -> Option<Segment> {
        let mut seg = self.merger.close()?;
        seg.end_ms = seg.end_ms.min(t_ms).max(seg.start_ms);
        if let Some(last) = self.recent.last_mut() {
            last.1 = seg.end_ms;
        }
        self.is_unwritten(&seg).then_some(seg)
    }

    /// The recorded time from the last [`BgLayer::forget_before`] on.
    pub fn recent(&self) -> &[(i64, i64)] {
        &self.recent
    }

    /// The time before `t_ms` is stored and settled.
    pub fn forget_before(&mut self, t_ms: i64) {
        self.recent.retain(|&(_, end)| end > t_ms);
    }

    fn is_unwritten(&self, seg: &Segment) -> bool {
        match seg.id {
            Some(_) => seg.end_ms != self.written_end_ms,
            None => seg.end_ms > seg.start_ms,
        }
    }

    /// The open segment, if it has to be written.
    pub fn to_write(&self) -> Option<&Segment> {
        self.merger.open().filter(|s| self.is_unwritten(s))
    }

    /// The open segment was stored as `id` up to `end_ms`.
    pub fn written(&mut self, id: SegmentId, end_ms: i64) {
        self.merger.set_open_id(id);
        self.written_end_ms = end_ms;
    }
}
