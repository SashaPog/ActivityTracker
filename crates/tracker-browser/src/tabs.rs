//! Which tab a browser window in front shows (SPEC §7.4).
//!
//! The app keeps the last event of each connected extension instance
//! (one per browser profile). For a browser window in front, over the
//! instances of that browser (task 4.12):
//! 1. the window title starts with an instance's last tab title → that tab
//!    (several match: the newest);
//! 2. else the newest instance that claims the focus decides: `incognito`
//!    → private browsing (§6.6); a tab under 2 s old, or with the
//!    extension's popup open (task 4.7.1) → that tab;
//! 3. else nothing confirms what the window shows: an older tab (a
//!    navigation, or an incognito window whose report is still on its way),
//!    only `focus_none` (a profile without the extension, or incognito
//!    without "Allow in Incognito"), or no extension at all. It is "No site
//!    data" and its title is never stored: it may be an incognito page's
//!    (task R.0.2).

use std::collections::BTreeMap;
use std::sync::Arc;

use tracker_base::browsers::names_of;

use crate::hub::{BrowserEvent, BrowserEventKind, ConnId, clean_browser_name};
use crate::protocol::{AudibleTab, ExtMessage};

/// A tab whose title does not match the window is trusted this long.
pub const TAB_FRESH_MS: i64 = 2000;

/// The popup counts as open this long after its last `get_status` (it asks
/// every second).
pub const POPUP_OPEN_MS: i64 = 2500;

/// A video counts as playing this long after it stopped, so the gap between
/// two videos does not split the time (SPEC §4.2.1).
pub const VIDEO_HOLD_MS: i64 = 5000;

/// The last tab an instance reported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tab {
    pub tab_id: i64,
    pub url: String,
    pub title: String,
    pub audible: bool,
    /// YouTube's category of the video shown, if the extension says one.
    pub genre: Option<String>,
    /// App time it arrived.
    pub received_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Last {
    Tab(Tab),
    FocusNone(i64),
    /// An incognito window of this profile is focused (task 4.12).
    Incognito(i64),
}

impl Last {
    fn at(&self) -> i64 {
        match self {
            Last::Tab(t) => t.received_ms,
            Last::FocusNone(t) | Last::Incognito(t) => *t,
        }
    }
}

/// A tab that plays sound or a visible video (never an incognito one).
#[derive(Debug)]
struct Playing {
    tab: AudibleTab,
    /// When its video stopped or was hidden while its sound went on.
    video_end_ms: Option<i64>,
}

/// The process behind a browser, as last seen.
#[derive(Debug)]
pub struct BrowserApp {
    pub exe_name: String,
    pub exe_path: String,
    pub description: Option<Arc<str>>,
}

/// A [`Playing`] tab as the background layers see it.
#[derive(Debug, Clone, Copy)]
pub struct PlayingTab<'a> {
    pub app: &'a BrowserApp,
    pub tab: &'a AudibleTab,
    /// A video plays in it where it can be seen.
    pub video: bool,
}

#[derive(Debug, Default)]
struct Instance {
    browser: Option<String>,
    last: Option<Last>,
    playing: Vec<Playing>,
    /// When the popup last asked for the status.
    popup_ms: Option<i64>,
    /// A video plays in a visible tab.
    video: bool,
    /// When the last one stopped.
    video_end_ms: Option<i64>,
}

impl Instance {
    fn on_message(&mut self, msg: &ExtMessage, at_ms: i64) {
        match msg {
            ExtMessage::Hello { browser, .. } => {
                self.browser = Some(clean_browser_name(browser));
            }
            ExtMessage::Tab {
                tab_id,
                url,
                title,
                audible,
                genre,
                ..
            } => {
                self.last = Some(Last::Tab(Tab {
                    tab_id: *tab_id,
                    url: url.clone(),
                    title: title.clone(),
                    audible: *audible,
                    genre: genre.clone(),
                    received_ms: at_ms,
                }));
            }
            ExtMessage::FocusNone { .. } => self.last = Some(Last::FocusNone(at_ms)),
            ExtMessage::Incognito { .. } => self.last = Some(Last::Incognito(at_ms)),
            ExtMessage::Audible { tabs } => self.set_playing(tabs, at_ms),
            ExtMessage::Video { playing } => {
                if self.video && !playing {
                    self.video_end_ms = Some(at_ms);
                }
                self.video = *playing;
            }
            ExtMessage::GetStatus { .. } => self.popup_ms = Some(at_ms),
            _ => {}
        }
    }

    /// The tabs that play from now on; one whose video just stopped notes
    /// when.
    fn set_playing(&mut self, tabs: &[AudibleTab], at_ms: i64) {
        let before = std::mem::take(&mut self.playing);
        self.playing = tabs
            .iter()
            .map(|tab| {
                let old = before.iter().find(|p| p.tab.tab_id == tab.tab_id);
                let video_end_ms = match old {
                    _ if tab.video => None,
                    Some(p) if p.tab.video => Some(at_ms),
                    Some(p) => p.video_end_ms,
                    None => None,
                };
                Playing {
                    tab: tab.clone(),
                    video_end_ms,
                }
            })
            .collect();
    }
}

/// What a browser window in front shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attribution<'a> {
    /// No fresh report says what the window shows. "No site data", and the
    /// title is not stored (it may be incognito).
    Unconfirmed,
    /// An extension reported an incognito/InPrivate window: no title, no URL.
    Private,
    Tab(&'a Tab),
}

/// The connected instances and their last events.
#[derive(Debug, Default)]
pub struct BrowserTabs {
    instances: BTreeMap<ConnId, Instance>,
    /// The browsers seen in front or heard.
    apps: Vec<BrowserApp>,
}

impl BrowserTabs {
    pub fn on_event(&mut self, ev: &BrowserEvent) {
        match &ev.kind {
            BrowserEventKind::Connected => {
                self.instances.insert(ev.conn, Instance::default());
            }
            BrowserEventKind::Disconnected => {
                self.instances.remove(&ev.conn);
            }
            BrowserEventKind::Message(msg) => {
                let inst = self.instances.entry(ev.conn).or_default();
                inst.on_message(msg, ev.received_ms);
            }
        }
    }

    /// Whether any instance has said hello (for diagnostics).
    pub fn is_empty(&self) -> bool {
        self.instances.is_empty()
    }

    /// Whether a video plays in a visible tab of any browser, whichever
    /// window is in front (SPEC §4.2.1).
    pub fn video_playing(&self, now_ms: i64) -> bool {
        self.instances.values().any(|i| {
            i.video
                || i.video_end_ms
                    .is_some_and(|end| now_ms - end < VIDEO_HOLD_MS)
        })
    }

    /// Notes a process that is in front or heard, if it is a browser: the
    /// extension names only the browser, a segment needs its exe.
    pub fn note_app(&mut self, exe_lower: &str, path: &str, description: Option<&Arc<str>>) {
        if names_of(exe_lower).is_empty()
            || self
                .apps
                .iter()
                .any(|a| a.exe_name == exe_lower && a.exe_path == path)
        {
            return;
        }
        self.apps.retain(|a| a.exe_name != exe_lower);
        self.apps.push(BrowserApp {
            exe_name: exe_lower.to_owned(),
            exe_path: path.to_owned(),
            description: description.cloned(),
        });
    }

    /// Whether an extension speaks for the browser `exe_lower`.
    pub fn speaks_for(&self, exe_lower: &str) -> bool {
        let names = names_of(exe_lower);
        self.instances
            .values()
            .any(|i| i.browser.as_deref().is_some_and(|b| names.contains(&b)))
    }

    pub fn any_playing(&self) -> bool {
        self.instances.values().any(|i| !i.playing.is_empty())
    }

    /// The tabs that play sound or a visible video. A video counts for
    /// [`VIDEO_HOLD_MS`] more while the tab goes on (the next video loads).
    pub fn playing_tabs(&self, now_ms: i64) -> impl Iterator<Item = PlayingTab<'_>> {
        self.instances.values().flat_map(move |i| {
            let app = i.browser.as_deref().and_then(|b| {
                let names = |a: &&BrowserApp| names_of(&a.exe_name).first() == Some(&b);
                let may_be = |a: &&BrowserApp| names_of(&a.exe_name).contains(&b);
                let apps = self.apps.iter();
                apps.clone()
                    .find(names)
                    .or_else(|| apps.clone().find(may_be))
            });
            i.playing.iter().filter_map(move |p| {
                Some(PlayingTab {
                    app: app?,
                    tab: &p.tab,
                    video: p.tab.video
                        || p.video_end_ms
                            .is_some_and(|end| now_ms - end < VIDEO_HOLD_MS),
                })
            })
        })
    }

    /// What the window of `exe_lower` titled `window_title` shows at `now_ms`.
    pub fn attribute(&self, exe_lower: &str, window_title: &str, now_ms: i64) -> Attribution<'_> {
        let names = names_of(exe_lower);
        let mut claim: Option<(&Last, &Instance)> = None;
        let mut matched: Option<&Tab> = None;
        for inst in self
            .instances
            .values()
            .filter(|i| i.browser.as_deref().is_some_and(|b| names.contains(&b)))
        {
            let Some(last) = &inst.last else { continue };
            if let Last::Tab(tab) = last
                && !tab.title.is_empty()
                && window_title.starts_with(tab.title.as_str())
                && matched.is_none_or(|m| tab.received_ms > m.received_ms)
            {
                matched = Some(tab);
            }
            // `focus_none` says "not mine": it never decides for another
            // profile's window.
            if !matches!(last, Last::FocusNone(_)) && claim.is_none_or(|(l, _)| last.at() > l.at())
            {
                claim = Some((last, inst));
            }
        }
        if let Some(tab) = matched {
            return Attribution::Tab(tab);
        }
        match claim {
            // Incognito wins even with the popup open: its time never gets
            // a tab's URL.
            Some((Last::Incognito(_), _)) => Attribution::Private,
            Some((Last::Tab(tab), inst))
                if now_ms - tab.received_ms < TAB_FRESH_MS
                    || inst.popup_ms.is_some_and(|p| now_ms - p < POPUP_OPEN_MS) =>
            {
                Attribution::Tab(tab)
            }
            _ => Attribution::Unconfirmed,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev(conn: ConnId, at: i64, kind: BrowserEventKind) -> BrowserEvent {
        BrowserEvent {
            conn,
            received_ms: at,
            kind,
        }
    }

    fn hello(tabs: &mut BrowserTabs, conn: ConnId, browser: &str) {
        tabs.on_event(&ev(conn, 0, BrowserEventKind::Connected));
        tabs.on_event(&ev(
            conn,
            0,
            BrowserEventKind::Message(ExtMessage::Hello {
                browser: browser.into(),
                ext_version: "1".into(),
                incognito_allowed: None,
            }),
        ));
    }

    fn tab(tabs: &mut BrowserTabs, conn: ConnId, at: i64, url: &str, title: &str) {
        tabs.on_event(&ev(
            conn,
            at,
            BrowserEventKind::Message(ExtMessage::Tab {
                ts: at,
                window_id: 1,
                tab_id: 1,
                url: url.into(),
                title: title.into(),
                audible: false,
                genre: None,
            }),
        ));
    }

    fn url_of(a: Attribution<'_>) -> Option<&str> {
        match a {
            Attribution::Tab(t) => Some(t.url.as_str()),
            _ => None,
        }
    }

    #[test]
    fn matching_title_uses_the_tab_however_old() {
        let mut tabs = BrowserTabs::default();
        hello(&mut tabs, 1, "chrome");
        tab(
            &mut tabs,
            1,
            1000,
            "https://youtube.com/watch?v=a",
            "Song - YouTube",
        );
        let a = tabs.attribute("chrome.exe", "Song - YouTube - Google Chrome", 3_600_000);
        assert_eq!(url_of(a), Some("https://youtube.com/watch?v=a"));
    }

    #[test]
    fn title_mismatch_uses_fresh_data_then_falls_back() {
        let mut tabs = BrowserTabs::default();
        hello(&mut tabs, 1, "chrome");
        tab(&mut tabs, 1, 1000, "https://github.com/", "GitHub");
        let window = "Loading… - Google Chrome";
        assert_eq!(
            url_of(tabs.attribute("chrome.exe", window, 2999)),
            Some("https://github.com/")
        );
        assert_eq!(
            tabs.attribute("chrome.exe", window, 3000),
            Attribution::Unconfirmed
        );
    }

    #[test]
    fn a_video_counts_in_any_browser_until_5_s_after_it_stopped() {
        let mut tabs = BrowserTabs::default();
        hello(&mut tabs, 1, "chrome");
        hello(&mut tabs, 2, "edge");
        assert!(!tabs.video_playing(0));
        msg(&mut tabs, 1, 500, ExtMessage::Video { playing: false });
        assert!(!tabs.video_playing(500), "it never played");
        msg(&mut tabs, 2, 1000, ExtMessage::Video { playing: true });
        assert!(tabs.video_playing(3_600_000));
        msg(
            &mut tabs,
            2,
            4_000_000,
            ExtMessage::Video { playing: false },
        );
        msg(
            &mut tabs,
            2,
            4_003_000,
            ExtMessage::Video { playing: false },
        );
        assert!(tabs.video_playing(4_004_999));
        assert!(
            !tabs.video_playing(4_005_000),
            "a repeat does not extend it"
        );
        // A closed browser plays nothing.
        msg(&mut tabs, 1, 5_000_000, ExtMessage::Video { playing: true });
        tabs.on_event(&ev(1, 5_000_100, BrowserEventKind::Disconnected));
        assert!(!tabs.video_playing(5_000_100));
    }

    fn msg(tabs: &mut BrowserTabs, conn: ConnId, at: i64, m: ExtMessage) {
        tabs.on_event(&ev(conn, at, BrowserEventKind::Message(m)));
    }

    /// Task 4.12: private only when an extension reports incognito; a bare
    /// `focus_none` leaves the window unreported.
    #[test]
    fn only_a_reported_incognito_window_is_private() {
        let mut tabs = BrowserTabs::default();
        hello(&mut tabs, 1, "edge");
        tab(&mut tabs, 1, 1000, "https://a.example/", "A");
        msg(&mut tabs, 1, 2000, ExtMessage::Incognito { ts: 2000 });
        assert_eq!(
            tabs.attribute("msedge.exe", "InPrivate - Microsoft Edge", 2500),
            Attribution::Private
        );
        msg(&mut tabs, 1, 3000, ExtMessage::FocusNone { ts: 3000 });
        assert_eq!(
            tabs.attribute("msedge.exe", "InPrivate - Microsoft Edge", 3500),
            Attribution::Unconfirmed
        );
    }

    /// Task 4.12: a profile without the extension is "No site data" (its
    /// title not stored), not private time, nor another profile's tab.
    #[test]
    fn a_profile_without_the_extension_is_unreported() {
        let mut tabs = BrowserTabs::default();
        hello(&mut tabs, 1, "chrome");
        tab(&mut tabs, 1, 1000, "https://work.example/", "Work");
        // Profile 2 (no extension) comes to the front: profile 1 lost it.
        msg(&mut tabs, 1, 1100, ExtMessage::FocusNone { ts: 1100 });
        assert_eq!(
            tabs.attribute("chrome.exe", "Other - Google Chrome", 1200),
            Attribution::Unconfirmed
        );
        assert_eq!(
            tabs.attribute("chrome.exe", "Other - Google Chrome", 90_000),
            Attribution::Unconfirmed
        );
    }

    /// Task 4.12: with several profiles, another profile's `focus_none`
    /// never makes a title mismatch (navigation) private time.
    #[test]
    fn several_profiles_and_a_mismatching_title() {
        let mut tabs = BrowserTabs::default();
        for c in 1..=3 {
            hello(&mut tabs, c, "chrome");
        }
        // Profile 2 is in front, navigating: its title is not the window's
        // yet. Profiles 1 and 3 report focus_none after it.
        tab(&mut tabs, 2, 1000, "https://home.example/", "Home");
        msg(&mut tabs, 1, 1050, ExtMessage::FocusNone { ts: 1050 });
        msg(&mut tabs, 3, 1060, ExtMessage::FocusNone { ts: 1060 });
        assert_eq!(
            url_of(tabs.attribute("chrome.exe", "Loading… - Google Chrome", 1500)),
            Some("https://home.example/")
        );
        // Still mismatching after 2 s: not confirmed any more.
        assert_eq!(
            tabs.attribute("chrome.exe", "Loading… - Google Chrome", 4000),
            Attribution::Unconfirmed
        );
        // Profile 3 opens an incognito window: private, whatever the others.
        msg(&mut tabs, 2, 5000, ExtMessage::FocusNone { ts: 5000 });
        msg(&mut tabs, 3, 5010, ExtMessage::Incognito { ts: 5010 });
        assert_eq!(
            tabs.attribute("chrome.exe", "Secret - Google Chrome", 5500),
            Attribution::Private
        );
        // Back to profile 1: its tab wins over 3's older incognito.
        msg(&mut tabs, 3, 6000, ExtMessage::FocusNone { ts: 6000 });
        tab(&mut tabs, 1, 6010, "https://work.example/", "Work");
        assert_eq!(
            url_of(tabs.attribute("chrome.exe", "Work - Google Chrome", 6500)),
            Some("https://work.example/")
        );
    }

    #[test]
    fn other_browsers_and_missing_extensions_have_no_data() {
        let mut tabs = BrowserTabs::default();
        assert_eq!(
            tabs.attribute("chrome.exe", "x", 0),
            Attribution::Unconfirmed
        );
        hello(&mut tabs, 1, "edge");
        tab(&mut tabs, 1, 1000, "https://a.example/", "A");
        assert_eq!(
            tabs.attribute("chrome.exe", "A - Google Chrome", 1001),
            Attribution::Unconfirmed
        );
        assert_eq!(
            tabs.attribute("notepad.exe", "A", 1001),
            Attribution::Unconfirmed
        );
        // Connected but no tab yet.
        hello(&mut tabs, 2, "chrome");
        assert_eq!(
            tabs.attribute("chrome.exe", "A - Google Chrome", 1001),
            Attribution::Unconfirmed
        );
    }

    #[test]
    fn two_profiles_pick_the_one_whose_title_matches() {
        let mut tabs = BrowserTabs::default();
        hello(&mut tabs, 1, "chrome");
        hello(&mut tabs, 2, "chrome");
        tab(&mut tabs, 1, 1000, "https://work.example/", "Work");
        tab(&mut tabs, 2, 2000, "https://home.example/", "Home");
        // Profile 1's window is in front: profile 2 lost focus to it.
        tabs.on_event(&ev(
            2,
            3000,
            BrowserEventKind::Message(ExtMessage::FocusNone { ts: 3000 }),
        ));
        assert_eq!(
            url_of(tabs.attribute("chrome.exe", "Work - Google Chrome - Profile 1", 3500)),
            Some("https://work.example/")
        );
    }

    #[test]
    fn a_disconnect_forgets_the_instance() {
        let mut tabs = BrowserTabs::default();
        hello(&mut tabs, 1, "chrome");
        tab(&mut tabs, 1, 1000, "https://a.example/", "A");
        tabs.on_event(&ev(1, 1500, BrowserEventKind::Disconnected));
        assert_eq!(
            tabs.attribute("chrome.exe", "A - Google Chrome", 1600),
            Attribution::Unconfirmed
        );
        assert!(tabs.is_empty());
    }

    #[test]
    fn vivaldi_reporting_as_chrome_is_matched() {
        let mut tabs = BrowserTabs::default();
        hello(&mut tabs, 1, "chrome");
        tab(&mut tabs, 1, 1000, "https://a.example/", "A");
        assert!(matches!(
            tabs.attribute("vivaldi.exe", "A - Vivaldi", 1100),
            Attribution::Tab(_)
        ));
        assert!(names_of("firefox.exe").is_empty());
    }

    fn get_status(tabs: &mut BrowserTabs, conn: ConnId, at: i64) {
        tabs.on_event(&ev(
            conn,
            at,
            BrowserEventKind::Message(ExtMessage::GetStatus { url: None }),
        ));
    }

    #[test]
    fn the_open_popup_keeps_the_tab_in_front() {
        let mut tabs = BrowserTabs::default();
        hello(&mut tabs, 1, "chrome");
        tab(&mut tabs, 1, 0, "https://www.youtube.com/", "YouTube");
        // The popup window in front has another title. While it asks for
        // the status every second, the tab stays (task 4.7.1).
        for s in 1..=10 {
            get_status(&mut tabs, 1, s * 1000);
            let a = tabs.attribute("chrome.exe", "Activity Tracker", s * 1000 + 500);
            assert_eq!(url_of(a), Some("https://www.youtube.com/"), "at {s} s");
        }
        // Closed: after the grace the mismatch is not confirmed again.
        assert_eq!(
            tabs.attribute("chrome.exe", "Activity Tracker", 10_000 + POPUP_OPEN_MS),
            Attribution::Unconfirmed
        );
        // A matching title is unaffected.
        assert!(matches!(
            tabs.attribute("chrome.exe", "YouTube - Google Chrome", 60_000),
            Attribution::Tab(_)
        ));
    }

    #[test]
    fn the_popup_never_turns_private_time_into_a_tab() {
        let mut tabs = BrowserTabs::default();
        hello(&mut tabs, 1, "chrome");
        tab(&mut tabs, 1, 0, "https://www.youtube.com/", "YouTube");
        get_status(&mut tabs, 1, 1000);
        msg(&mut tabs, 1, 1200, ExtMessage::Incognito { ts: 1200 });
        assert_eq!(
            tabs.attribute("chrome.exe", "Incognito", 1500),
            Attribution::Private
        );
    }

    /// Task 4.6.2: only an incognito window is private time. Reloading the
    /// extension (disconnect), DevTools and browser pages are not.
    #[test]
    fn a_disconnect_forgets_incognito() {
        let mut tabs = BrowserTabs::default();
        hello(&mut tabs, 1, "chrome");
        msg(&mut tabs, 1, 100, ExtMessage::Incognito { ts: 100 });
        assert_eq!(tabs.attribute("chrome.exe", "x", 200), Attribution::Private);
        // The extension is reloaded: its port closes. Not confirmed, and
        // not private time.
        tabs.on_event(&ev(1, 300, BrowserEventKind::Disconnected));
        assert_eq!(
            tabs.attribute("chrome.exe", "x", 400),
            Attribution::Unconfirmed
        );
        // The new instance has said hello but sent no tab yet: no data.
        hello(&mut tabs, 2, "chrome");
        assert_eq!(
            tabs.attribute("chrome.exe", "x", 500),
            Attribution::Unconfirmed
        );
    }

    #[test]
    fn devtools_and_browser_pages_are_tabs_not_private() {
        let mut tabs = BrowserTabs::default();
        hello(&mut tabs, 1, "chrome");
        tab(&mut tabs, 1, 0, "chrome://extensions/", "Extensions");
        assert_eq!(
            url_of(tabs.attribute("chrome.exe", "Extensions - Google Chrome", 60_000)),
            Some("chrome://extensions/")
        );
        // The extension reports a focused DevTools window as this tab.
        tab(&mut tabs, 1, 70_000, "devtools://devtools", "DevTools");
        assert_eq!(
            url_of(tabs.attribute("chrome.exe", "DevTools - chrome://extensions/", 90_000)),
            Some("devtools://devtools")
        );
        // Both are browser pages, not a site.
        let allow = tracker_base::web::url::QueryAllowlist::default();
        for u in ["chrome://extensions/", "devtools://devtools"] {
            let n = tracker_base::web::url::normalize(u, &allow).expect("url");
            assert_eq!(n.site, tracker_base::web::url::BROWSER_SITE, "{u}");
        }
    }

    /// Edge cases of task T.1.3: hundreds of tabs and many profiles.
    #[test]
    fn hundreds_of_tabs_leave_one_front_tab_and_the_latest_list() {
        let mut tabs = BrowserTabs::default();
        hello(&mut tabs, 1, "chrome");
        tabs.note_app("chrome.exe", "c:/chrome.exe", None);
        for n in 0..1000 {
            tab(
                &mut tabs,
                1,
                n,
                &format!("https://a.example/{n}"),
                &format!("Page {n}"),
            );
        }
        let playing = |from: i64, n: i64| {
            let tabs: Vec<AudibleTab> = (from..from + n)
                .map(|tab_id| AudibleTab {
                    window_id: 1,
                    tab_id,
                    url: format!("https://a.example/{tab_id}"),
                    title: format!("Page {tab_id}"),
                    audible: true,
                    video: false,
                    genre: None,
                })
                .collect();
            BrowserEventKind::Message(ExtMessage::Audible { tabs })
        };
        tabs.on_event(&ev(1, 1000, playing(0, 200)));
        tabs.on_event(&ev(1, 1001, playing(500, 3)));
        assert_eq!(
            tabs.playing_tabs(1001).count(),
            3,
            "a list replaces the last"
        );
        let front = tabs.attribute("chrome.exe", "Page 999 - Google Chrome", 2000);
        assert_eq!(url_of(front), Some("https://a.example/999"));
        // An older tab's title matches nothing any more: only the last is kept.
        let old = tabs.attribute("chrome.exe", "Page 5 - Google Chrome", 60_000);
        assert_eq!(url_of(old), None);
    }

    #[test]
    fn each_of_many_profiles_speaks_for_its_own_window() {
        let mut tabs = BrowserTabs::default();
        for conn in 1..=20 {
            hello(&mut tabs, conn, "chrome");
            let at = i64::from(u32::try_from(conn).expect("small"));
            tab(
                &mut tabs,
                conn,
                at,
                &format!("https://p{conn}.example/"),
                &format!("Profile {conn};"),
            );
        }
        for conn in 1..=20 {
            let window = format!("Profile {conn}; - Google Chrome");
            let front = tabs.attribute("chrome.exe", &window, 3_600_000);
            assert_eq!(
                url_of(front),
                Some(format!("https://p{conn}.example/").as_str())
            );
        }
        for conn in 1..=20 {
            tabs.on_event(&ev(conn, 100, BrowserEventKind::Disconnected));
        }
        assert!(tabs.is_empty(), "a closed profile leaves nothing behind");
    }
}
