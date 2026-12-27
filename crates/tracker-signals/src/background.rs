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

use crate::audio::SHELL_EXE;

/// How long the switcher may cover the app that was just left.
const SWITCHING_MS: i64 = 3000;

/// Every source that plays beside the window in front.
#[derive(Debug, Default)]
pub struct Background {
    /// The last app in front that was not the shell, and when.
    last_app: Option<(String, i64)>,
}

impl Background {
    /// The app that is being switched away from. The shell's task switcher
    /// covers it for a moment, which says nothing about where it plays.
    fn switching_from(&mut self, front: Option<&str>, ts_ms: i64) -> Option<&str> {
        let front = front?;
        if front != SHELL_EXE {
            self.last_app = Some((front.to_owned(), ts_ms));
            return None;
        }
        let (exe, at_ms) = self.last_app.as_ref()?;
        (ts_ms - at_ms <= SWITCHING_MS).then_some(exe.as_str())
    }
}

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
        let front = hb.window.as_ref().map(|w| w.exe_name.as_str());
        let left = self.switching_from(front, hb.ts_ms);
        let apps = std::mem::take(&mut draft.heard)
            .into_iter()
            .filter(|s| left != Some(s.exe_name.as_str()));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_switcher_does_not_count_the_app_just_left() {
        let mut stage = Background::default();
        assert_eq!(stage.switching_from(Some("game.exe"), 1000), None);
        let left = stage.switching_from(Some(SHELL_EXE), 2000);
        assert_eq!(left, Some("game.exe"));
        // A File Explorer window that stays is a window like any other.
        let later = 1000 + SWITCHING_MS + 1;
        assert_eq!(stage.switching_from(Some(SHELL_EXE), later), None);
    }
}
