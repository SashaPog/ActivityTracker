//! Background layers (SPEC §3.3): what plays next to the window in front.
//!
//! Pure. [`pick`] chooses at most one source per layer from a heartbeat's
//! audible families and the extensions' audible tabs; a [`BgLayer`] merges
//! the choice into segments. Neither touches the `main` layer.

use crate::collector::browser::BrowserTabs;
use crate::collector::merger::{Merge, Merger};
use crate::error::Result;
use crate::model::{Heartbeat, Layer, PassiveReason, SampleKey, Segment, SegmentId};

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

/// Chooses what each background layer records for `hb`.
///
/// `bg_watch`: the largest visible window that plays sound on another
/// monitor than the window in front. With an extension connected, a
/// browser's audible tabs decide instead of its process sound: the tab
/// shown by such a window, or by one on the same monitor while a video
/// plays in a visible tab (Chrome does not count covered windows). Every
/// other source is `bg_audio`: the one already recorded, else the first.
///
/// `front_tab` is the tab shown in front, if a browser is; it is the main
/// layer's and never counts here.
pub fn pick<'a>(
    hb: &'a Heartbeat,
    browsers: &'a BrowserTabs,
    front_tab: Option<i64>,
    audio_layer: &BgLayer,
) -> Picks<'a> {
    let front = hb.window.as_ref();
    let is_front = |hwnd: isize| front.is_some_and(|f| f.hwnd == hwnd);
    // Nothing in front (the desktop): every visible window is beside it.
    let elsewhere = |monitor: isize| front.is_none_or(|f| f.monitor != monitor);

    let mut watch: Option<(i64, BgRef<'a>)> = None;
    let mut audio: Option<BgRef<'a>> = None;
    let mut add = |area: Option<i64>, r: BgRef<'a>| match area {
        Some(area) => {
            if watch.is_none_or(|(a, _)| area > a) {
                watch = Some((area, r));
            }
        }
        None => {
            if audio.is_none() || audio_layer.known_key(&r).is_some() {
                audio = Some(r);
            }
        }
    };

    for src in hb.audible_others.iter() {
        let source = BgRef {
            exe_name: &src.exe_name,
            exe_path: &src.exe_path,
            description: src.description.as_deref(),
            url: None,
            title: "",
        };
        if let Some(tabs) = browsers.audible_tabs(&src.exe_name) {
            for (tab, video) in tabs {
                let shows = |title: &str| !tab.title.is_empty() && title.starts_with(&tab.title);
                let in_front = src.focused
                    && (front_tab == Some(tab.tab_id) || front.is_some_and(|f| shows(&f.title)));
                if in_front {
                    continue;
                }
                let area = src
                    .windows
                    .iter()
                    .filter(|w| !is_front(w.hwnd) && (video || elsewhere(w.monitor)))
                    .filter(|w| shows(&w.title))
                    .map(|w| w.area)
                    .max();
                let tab_ref = BgRef {
                    url: Some(&tab.url),
                    title: &tab.title,
                    ..source
                };
                add(area, tab_ref);
            }
        } else if !src.focused {
            let window = src
                .windows
                .iter()
                .filter(|w| !is_front(w.hwnd) && elsewhere(w.monitor))
                .max_by_key(|w| w.area);
            match window {
                Some(w) => add(
                    Some(w.area),
                    BgRef {
                        title: &w.title,
                        ..source
                    },
                ),
                None => add(None, source),
            }
        }
    }
    Picks {
        watch: watch.map(|(_, r)| r),
        audio,
    }
}

/// One background layer: its open segment and the source behind it.
#[derive(Debug)]
pub struct BgLayer {
    layer: Layer,
    merger: Merger,
    /// `end_ms` of the open segment as last written.
    written_end_ms: i64,
    known: Option<Known>,
}

impl BgLayer {
    pub fn new(layer: Layer) -> Self {
        Self {
            layer,
            merger: Merger::new(),
            written_end_ms: i64::MIN,
            known: None,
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
    pub fn push(&mut self, ts_ms: i64, key: SampleKey) -> Result<Option<Segment>> {
        let merged = self.merger.push(ts_ms, key)?;
        self.merger.add_reason(PassiveReason::AUDIO);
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
        self.is_unwritten(&seg).then_some(seg)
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
