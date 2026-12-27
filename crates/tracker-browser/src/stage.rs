//! What the browser extensions add to a sample (SPEC §7.4, §4.2.1): the
//! confirmed tab in front, the tabs that play beside it, a playing video.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tracker_base::draft::{Draft, Names, PlayingTab};
use tracker_base::model::{Heartbeat, PassiveReason, WindowInfo};
use tracker_base::modules::ModuleId;
use tracker_base::stage::Stage;

use crate::hub::BrowserEvent;
use crate::tabs::{Attribution, BrowserTabs, VIDEO_HOLD_MS};

/// What the extensions last reported: written by the pipe's threads, read by
/// the stages. Only the latest state is kept, so nothing piles up while
/// tracking is paused.
#[derive(Debug, Clone, Default)]
pub struct SharedTabs(Arc<Mutex<BrowserTabs>>);

impl SharedTabs {
    /// Records what an extension said; used from the next heartbeat.
    pub fn on_event(&self, ev: &BrowserEvent) {
        self.lock().on_event(ev);
    }

    /// A panic elsewhere leaves at worst an older report.
    fn lock(&self) -> MutexGuard<'_, BrowserTabs> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Adds the tab in front and the tabs that play beside it.
#[derive(Debug)]
pub struct BrowserStage {
    shared: SharedTabs,
    /// The tab in front whose video played last, and when.
    front_video: Option<(i64, i64)>,
}

impl BrowserStage {
    pub fn new(shared: SharedTabs) -> Self {
        Self {
            shared,
            front_video: None,
        }
    }

    /// Whether a video plays in the window in front (SPEC §4.2.1). The tab
    /// says so, and for [`VIDEO_HOLD_MS`] after it stops, so the gap between
    /// two videos does not split the time. Where no tab is told (incognito,
    /// a page without site data), any video of the browser may be the one.
    fn video_in_front(
        &mut self,
        tabs: &BrowserTabs,
        w: &WindowInfo,
        tab: Option<i64>,
        now_ms: i64,
    ) -> bool {
        let Some(id) = tab else {
            return w.chromium_frame && tabs.speaks_for(&w.exe_name) && tabs.video_playing(now_ms);
        };
        let mut playing = tabs.playing_tabs(now_ms);
        if playing.any(|p| p.video && p.tab.tab_id == id) {
            self.front_video = Some((id, now_ms));
            return true;
        }
        self.front_video
            .is_some_and(|(tab, at)| tab == id && now_ms - at <= VIDEO_HOLD_MS)
    }
}

impl Stage for BrowserStage {
    fn run<'a>(&mut self, hb: &'a Heartbeat, draft: &mut Draft<'a>) {
        // Browser off: the browser is an ordinary app, whatever was reported.
        if !hb.modules.contains(ModuleId::Browser) {
            return;
        }
        let shared = self.shared.clone();
        let mut tabs = shared.lock();
        if let Some(w) = &hb.window {
            tabs.note_app(&w.exe_name, &w.exe_path, w.description.as_ref());
        }
        for s in hb.audible_others.iter() {
            tabs.note_app(&s.exe_name, &s.exe_path, s.description.as_ref());
        }
        // With an extension its tabs decide, not the browser's sound.
        draft.heard.retain(|s| !tabs.speaks_for(&s.exe_name));
        let front = hb.window.as_ref();
        // The sound a tab reports is the Sound module's: with it off, a tab
        // counts only for its video.
        let sound = hb.modules.contains(ModuleId::Sound);
        let front_tab = front.and_then(|w| show_front(&tabs, w, (hb.ts_ms, sound), draft));
        let video = hb.modules.contains(ModuleId::Video)
            && front.is_some_and(|w| self.video_in_front(&tabs, w, front_tab, hb.ts_ms));
        if video {
            draft.signals |= PassiveReason::VIDEO;
        }
        add_playing(&tabs, hb, (front_tab, sound), draft);
    }
}

/// Adds what the window in front shows; returns the id of its tab.
fn show_front(
    tabs: &BrowserTabs,
    w: &WindowInfo,
    (now_ms, sound): (i64, bool),
    draft: &mut Draft<'_>,
) -> Option<i64> {
    // A browser's native dialog is never private time (task 4.9.1).
    if !w.chromium_frame {
        return None;
    }
    let front = draft.front.as_mut()?;
    match tabs.attribute(&w.exe_name, &w.title, now_ms) {
        // Not a browser, or "No site data": the title stays withheld.
        Attribution::Unconfirmed => None,
        Attribution::Private => {
            front.incognito = true;
            draft.signals = draft.signals.without(PassiveReason::FULLSCREEN); // as for a tab
            None
        }
        Attribution::Tab(tab) => {
            front.title = tab.title.clone().into();
            front.url = Some(tab.url.clone().into());
            front.genre = tab.genre.clone().map(Into::into);
            // The tab's own sound, not a background tab's. Fullscreen says
            // nothing here: the extension reports a playing video, and a
            // paused one is AFK (SPEC §4.2.1).
            let window = PassiveReason::AUDIO | PassiveReason::FULLSCREEN;
            draft.signals = draft.signals.without(window);
            if tab.audible && sound {
                draft.signals |= PassiveReason::AUDIO;
            }
            Some(tab.tab_id)
        }
    }
}

/// Adds the tabs that play, except the one in front: that is the main
/// layer's.
fn add_playing(
    tabs: &BrowserTabs,
    hb: &Heartbeat,
    (front_tab, sound): (Option<i64>, bool),
    draft: &mut Draft<'_>,
) {
    for playing in tabs.playing_tabs(hb.ts_ms) {
        let (app, tab) = (playing.app, playing.tab);
        let audible = tab.audible && sound;
        let video = playing.video && hb.modules.contains(ModuleId::Video);
        if !audible && !video {
            continue;
        }
        let in_front = hb.window.as_ref().is_some_and(|f| {
            f.exe_name == app.exe_name
                && (front_tab == Some(tab.tab_id)
                    || (!tab.title.is_empty() && f.title.starts_with(&tab.title)))
        });
        if in_front {
            continue;
        }
        draft.playing_tabs.push(PlayingTab {
            names: Names {
                exe_name: app.exe_name.clone().into(),
                exe_path: app.exe_path.clone().into(),
                description: app.description.clone(),
                title: tab.title.clone().into(),
                url: Some(tab.url.clone().into()),
                genre: tab.genre.clone().map(Into::into),
                incognito: false,
            },
            audible,
            video,
        });
    }
}
