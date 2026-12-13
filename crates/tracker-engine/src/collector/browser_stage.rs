//! What the browser extensions add to a draft (SPEC §7.4): the confirmed tab
//! in front, a playing video, and the tabs that play beside it.

use tracker_base::draft::{Draft, Names, PlayingTab};
use tracker_base::model::{Heartbeat, PassiveReason, WindowInfo};
use tracker_browser::tabs::{Attribution, BrowserTabs};

pub fn run<'a>(tabs: &mut BrowserTabs, hb: &'a Heartbeat, draft: &mut Draft<'a>) {
    if let Some(w) = &hb.window {
        tabs.note_app(&w.exe_name, &w.exe_path, w.description.as_ref());
    }
    for s in hb.audible_others.iter() {
        tabs.note_app(&s.exe_name, &s.exe_path, s.description.as_ref());
    }
    let front_tab = hb
        .window
        .as_ref()
        .and_then(|w| show_front(tabs, w, hb.ts_ms, draft));
    if tabs.video_playing(hb.ts_ms) {
        draft.signals |= PassiveReason::VIDEO;
    }
    // With an extension its tabs decide, not the browser's sound.
    draft.heard.retain(|s| !tabs.speaks_for(&s.exe_name));
    add_playing(tabs, hb, front_tab, draft);
}

/// Adds what the window in front shows; returns the id of its tab.
fn show_front(
    tabs: &BrowserTabs,
    w: &WindowInfo,
    now_ms: i64,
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
            // The tab's own sound, not a background tab's. Fullscreen says
            // nothing here: the extension reports a playing video, and a
            // paused one is AFK (SPEC §4.2.1).
            let window = PassiveReason::AUDIO | PassiveReason::FULLSCREEN;
            draft.signals = draft.signals.without(window);
            if tab.audible {
                draft.signals |= PassiveReason::AUDIO;
            }
            Some(tab.tab_id)
        }
    }
}

/// Adds the tabs that play, except the one in front: that is the main
/// layer's.
fn add_playing(tabs: &BrowserTabs, hb: &Heartbeat, front_tab: Option<i64>, draft: &mut Draft<'_>) {
    for playing in tabs.playing_tabs(hb.ts_ms) {
        let (app, tab) = (playing.app, playing.tab);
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
                incognito: false,
            },
            audible: tab.audible,
            video: playing.video,
        });
    }
}
