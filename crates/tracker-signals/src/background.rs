//! Background layers (SPEC §3.3): chooses what is recorded beside the window
//! in front. Never touches the `main` layer.
//!
//! Runs after the browser stage: where an extension is connected, that one
//! says which tabs play and takes the browser out of the apps that are heard.

use tracker_base::browsers::withholds_title;
use tracker_base::draft::{Beside, Draft, Names, PlayingTab};
use tracker_base::model::is_music_url;
use tracker_base::model::{AudioSource, Heartbeat, MUSIC_EXES, PassiveReason, WindowInfo};
use tracker_base::modules::ModuleId;
use tracker_base::stage::Stage;

/// Every source that plays beside the window in front.
#[derive(Debug, Default)]
pub struct Background;

impl Stage for Background {
    /// Chooses what each background layer records for `hb`, from the apps
    /// that are heard and the tabs that play.
    ///
    /// `bg_watch` is a video that can be seen: a tab in which the extension
    /// reports a visible playing video, on any monitor, or a visible window of
    /// another audible app on another monitor than the window in front. Music
    /// apps and music sites never are. Every other sound is `bg_audio`.
    fn run<'a>(&mut self, hb: &'a Heartbeat, draft: &mut Draft<'a>) {
        let tabs = std::mem::take(&mut draft.playing_tabs).into_iter();
        let apps = std::mem::take(&mut draft.heard).into_iter();
        // Off: nothing is recorded beside the window in front. What plays
        // still counts for the time of `main` (the Sound module's bit).
        if !hb.modules.contains(ModuleId::Background) {
            return;
        }
        let candidates = tabs
            .filter_map(of_tab)
            .chain(apps.map(|s| of_app(s, hb.window.as_ref())));
        for (beside, seen) in candidates {
            let layer = if seen {
                &mut draft.watch
            } else {
                &mut draft.audio
            };
            add(layer, beside);
        }
    }
}

/// Adds a source once: two that say the same are one, with both reasons.
fn add<'a>(layer: &mut Vec<Beside<'a>>, beside: Beside<'a>) {
    match layer.iter_mut().find(|b| b.names == beside.names) {
        Some(known) => known.reason |= beside.reason,
        None => layer.push(beside),
    }
}

/// A tab, and whether it is watched. `None` if it plays nothing that counts.
fn of_tab(tab: PlayingTab<'_>) -> Option<(Beside<'_>, bool)> {
    let is_music = tab.names.url.as_deref().is_some_and(is_music_url);
    let seen = tab.video && !is_music;
    let mut reason = PassiveReason::NONE;
    if tab.audible {
        reason |= PassiveReason::AUDIO;
    }
    if seen {
        reason |= PassiveReason::VIDEO;
    }
    let names = tab.names;
    (!reason.is_empty()).then_some((Beside { names, reason }, seen))
}

/// An app that is heard, and whether it is watched.
fn of_app<'a>(src: &'a AudioSource, front: Option<&WindowInfo>) -> (Beside<'a>, bool) {
    let is_browser = withholds_title(&src.exe_name);
    let may_be_seen = !(is_browser || MUSIC_EXES.contains(&src.exe_name.as_str()));
    let window = src
        .windows
        .iter()
        // Nothing in front (the desktop): every window is beside it.
        .filter(|w| may_be_seen && front.is_none_or(|f| f.monitor != w.monitor))
        .max_by_key(|w| w.area);
    let names = Names {
        exe_name: src.exe_name.as_str().into(),
        exe_path: src.exe_path.as_str().into(),
        description: src.description.clone(),
        title: window.map_or("", |w| w.title.as_str()).into(),
        url: None,
        genre: None,
        incognito: false,
    };
    let reason = PassiveReason::AUDIO;
    (Beside { names, reason }, window.is_some())
}
