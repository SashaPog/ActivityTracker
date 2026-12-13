//! What a sample says before the privacy gate (SPEC §6): names in clear, and
//! the passive signals.
//!
//! [`Draft::new`] holds what the sampler saw. The modules then add what they
//! know. The engine's gate decides what of the names may be stored.

use std::borrow::Cow;
use std::sync::Arc;

use crate::browsers::names_of;
use crate::model::{AudioSource, Heartbeat, PassiveReason, WindowInfo};

/// Who is in front or plays beside it, in clear.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Names<'a> {
    /// Lowercase file name.
    pub exe_name: Cow<'a, str>,
    /// Empty when unknown.
    pub exe_path: Cow<'a, str>,
    /// The exe's FileDescription.
    pub description: Option<Arc<str>>,
    /// Of the tab or window; empty when there is none to store.
    pub title: Cow<'a, str>,
    pub url: Option<Cow<'a, str>>,
    /// An incognito window: the gate lets only the app through.
    pub incognito: bool,
}

impl<'a> Names<'a> {
    /// The app behind a window; a browser's title is withheld, because it may
    /// be an incognito page's. Only a confirmed tab adds it back.
    pub fn of_window(w: &'a WindowInfo) -> Self {
        let is_browser = !names_of(&w.exe_name).is_empty();
        Self {
            exe_name: Cow::Borrowed(&w.exe_name),
            exe_path: Cow::Borrowed(&w.exe_path),
            description: w.description.clone(),
            title: Cow::Borrowed(if is_browser { "" } else { &w.title }),
            url: None,
            incognito: false,
        }
    }

    /// The same names, independent of where they came from.
    pub fn to_owned(&self) -> Names<'static> {
        Names {
            exe_name: Cow::Owned(self.exe_name.to_string()),
            exe_path: Cow::Owned(self.exe_path.to_string()),
            description: self.description.clone(),
            title: Cow::Owned(self.title.to_string()),
            url: self.url.as_ref().map(|u| Cow::Owned(u.to_string())),
            incognito: self.incognito,
        }
    }
}

/// A browser tab that plays, but isn't the one in front.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayingTab<'a> {
    pub names: Names<'a>,
    pub audible: bool,
    /// A video plays in it where it can be seen.
    pub video: bool,
}

/// What one background layer records.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Beside<'a> {
    pub names: Names<'a>,
    pub reason: PassiveReason,
}

/// One sample on its way to the gate.
#[derive(Debug, Default)]
pub struct Draft<'a> {
    /// `None`: desktop, a minimized window or none.
    pub front: Option<Names<'a>>,
    /// Every passive signal there is; the app's rules say which count.
    pub signals: PassiveReason,
    /// Apps that are heard beside the one in front. Who knows more about one
    /// takes it out.
    pub heard: Vec<&'a AudioSource>,
    pub playing_tabs: Vec<PlayingTab<'a>>,
    /// What the background layers record (SPEC §3.3).
    pub watch: Option<Beside<'a>>,
    pub audio: Option<Beside<'a>>,
}

impl<'a> Draft<'a> {
    /// What the sampler saw.
    pub fn new(hb: &'a Heartbeat) -> Self {
        let mut signals = PassiveReason::NONE;
        for (seen, reason) in [
            (hb.audio_focused, PassiveReason::AUDIO),
            (hb.fullscreen, PassiveReason::FULLSCREEN),
        ] {
            if seen && hb.window.is_some() {
                signals |= reason;
            }
        }
        if hb.mic_active {
            signals |= PassiveReason::MIC;
        }
        Self {
            front: hb.window.as_ref().map(Names::of_window),
            signals,
            heard: hb.audible_others.iter().filter(|s| !s.focused).collect(),
            ..Self::default()
        }
    }
}
