//! Background layers (SPEC §3.3): what plays next to the window in front.
//!
//! Pure. [`pick`] chooses at most one source per layer from a heartbeat's
//! audible apps and the extensions' playing tabs; a [`SideTrack`] merges
//! the choice into segments. Neither touches the `main` layer.

use tracker_base::browsers::names_of;
use tracker_base::model::{Heartbeat, MUSIC_EXES, PassiveReason, is_music_url};
use tracker_browser::tabs::{BrowserTabs, PlayingTab};

use super::side_tracks::SideTracks;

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
    pub fn reason(&self) -> PassiveReason {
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
    recorded: &SideTracks,
) -> Picks<'a> {
    let front = hb.window.as_ref();
    let mut watch: Option<BgRef<'a>> = None;
    let mut audio: Option<BgRef<'a>> = None;
    let mut add = |r: BgRef<'a>, seen: bool| {
        let (best, layer) = if seen {
            (&mut watch, recorded.watch())
        } else {
            (&mut audio, recorded.audio())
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
