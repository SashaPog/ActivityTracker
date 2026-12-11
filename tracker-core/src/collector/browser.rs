//! Which tab a browser window in front shows (SPEC §7.4).
//!
//! The collector keeps the last event of each connected extension instance
//! (one per browser profile). For a browser window in front it picks the
//! instance of that browser and decides:
//! 1. its last event is `focus_none` → private browsing (§6.6);
//! 2. the window title starts with the last tab's title → that tab;
//! 3. a mismatch (navigation in progress) → the tab while it is under 2 s
//!    old, or while the extension's popup is open (it asks for the status
//!    every second, and its window in front has another title; task 4.7.1),
//!    otherwise no extension data (the window title is used).

use std::collections::BTreeMap;

use crate::browser::hub::{BrowserEvent, BrowserEventKind, ConnId, clean_browser_name};
use crate::browser::protocol::ExtMessage;

/// A tab whose title does not match the window is trusted this long.
pub const TAB_FRESH_MS: i64 = 2000;

/// The popup counts as open this long after its last `get_status` (it asks
/// every second).
pub const POPUP_OPEN_MS: i64 = 2500;

/// The browser names (`hello.browser`) an exe can report. Vivaldi brands
/// itself as Chrome; Chromium builds may report either.
pub fn browser_names(exe_lower: &str) -> &'static [&'static str] {
    match exe_lower {
        "chrome.exe" => &["chrome", "chromium"],
        "msedge.exe" => &["edge"],
        "brave.exe" => &["brave"],
        "opera.exe" => &["opera"],
        "vivaldi.exe" => &["vivaldi", "chrome", "chromium"],
        "chromium.exe" => &["chromium", "chrome"],
        _ => &[],
    }
}

/// The last tab an instance reported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tab {
    pub url: String,
    pub title: String,
    /// App time it arrived.
    pub received_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Last {
    Tab(Tab),
    FocusNone(i64),
}

impl Last {
    fn at(&self) -> i64 {
        match self {
            Last::Tab(t) => t.received_ms,
            Last::FocusNone(t) => *t,
        }
    }
}

#[derive(Debug, Default)]
struct Instance {
    browser: Option<String>,
    last: Option<Last>,
    /// When the popup last asked for the status.
    popup_ms: Option<i64>,
}

/// What a browser window in front shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attribution<'a> {
    /// No extension of this browser has reported a tab (not connected, or
    /// stale data): fall back to the window title.
    NoData,
    /// An incognito/InPrivate (or devtools) window: no title, no URL.
    Private,
    Tab(&'a Tab),
}

/// The connected instances and their last events.
#[derive(Debug, Default)]
pub struct BrowserTabs {
    instances: BTreeMap<ConnId, Instance>,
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
                match msg {
                    ExtMessage::Hello { browser, .. } => {
                        inst.browser = Some(clean_browser_name(browser));
                    }
                    ExtMessage::Tab { url, title, .. } => {
                        inst.last = Some(Last::Tab(Tab {
                            url: url.clone(),
                            title: title.clone(),
                            received_ms: ev.received_ms,
                        }));
                    }
                    ExtMessage::FocusNone { .. } => {
                        inst.last = Some(Last::FocusNone(ev.received_ms));
                    }
                    ExtMessage::GetStatus { .. } => {
                        inst.popup_ms = Some(ev.received_ms);
                    }
                    _ => {}
                }
            }
        }
    }

    /// Whether any instance has said hello (for diagnostics).
    pub fn is_empty(&self) -> bool {
        self.instances.is_empty()
    }

    /// What the window of `exe_lower` titled `window_title` shows at `now_ms`.
    pub fn attribute(&self, exe_lower: &str, window_title: &str, now_ms: i64) -> Attribution<'_> {
        let names = browser_names(exe_lower);
        let candidates = self.instances.values().filter(|i| {
            i.browser.as_deref().is_some_and(|b| names.contains(&b)) && i.last.is_some()
        });
        let mut latest: Option<(&Last, &Instance)> = None;
        let mut matched: Option<&Tab> = None;
        for inst in candidates {
            let Some(last) = &inst.last else { continue };
            if let Last::Tab(tab) = last
                && !tab.title.is_empty()
                && window_title.starts_with(tab.title.as_str())
                && matched.is_none_or(|m| tab.received_ms > m.received_ms)
            {
                matched = Some(tab);
            }
            if latest.is_none_or(|(l, _)| last.at() > l.at()) {
                latest = Some((last, inst));
            }
        }
        if let Some(tab) = matched {
            return Attribution::Tab(tab);
        }
        match latest {
            None => Attribution::NoData,
            // Private wins even with the popup open: incognito time never
            // gets a tab's URL.
            Some((Last::FocusNone(_), _)) => Attribution::Private,
            Some((Last::Tab(tab), inst))
                if now_ms - tab.received_ms < TAB_FRESH_MS
                    || inst.popup_ms.is_some_and(|p| now_ms - p < POPUP_OPEN_MS) =>
            {
                Attribution::Tab(tab)
            }
            Some((Last::Tab(_), _)) => Attribution::NoData,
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
            Attribution::NoData
        );
    }

    #[test]
    fn focus_none_means_private_browsing() {
        let mut tabs = BrowserTabs::default();
        hello(&mut tabs, 1, "edge");
        tab(&mut tabs, 1, 1000, "https://a.example/", "A");
        tabs.on_event(&ev(
            1,
            2000,
            BrowserEventKind::Message(ExtMessage::FocusNone { ts: 2000 }),
        ));
        assert_eq!(
            tabs.attribute("msedge.exe", "InPrivate - Microsoft Edge", 2500),
            Attribution::Private
        );
    }

    #[test]
    fn other_browsers_and_missing_extensions_have_no_data() {
        let mut tabs = BrowserTabs::default();
        assert_eq!(tabs.attribute("chrome.exe", "x", 0), Attribution::NoData);
        hello(&mut tabs, 1, "edge");
        tab(&mut tabs, 1, 1000, "https://a.example/", "A");
        assert_eq!(
            tabs.attribute("chrome.exe", "A - Google Chrome", 1001),
            Attribution::NoData
        );
        assert_eq!(
            tabs.attribute("notepad.exe", "A", 1001),
            Attribution::NoData
        );
        // Connected but no tab yet.
        hello(&mut tabs, 2, "chrome");
        assert_eq!(
            tabs.attribute("chrome.exe", "A - Google Chrome", 1001),
            Attribution::NoData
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
            Attribution::NoData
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
        assert!(browser_names("firefox.exe").is_empty());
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
        // Closed: after the grace the mismatch is no extension data again.
        assert_eq!(
            tabs.attribute("chrome.exe", "Activity Tracker", 10_000 + POPUP_OPEN_MS),
            Attribution::NoData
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
        tabs.on_event(&ev(
            1,
            1200,
            BrowserEventKind::Message(ExtMessage::FocusNone { ts: 1200 }),
        ));
        assert_eq!(
            tabs.attribute("chrome.exe", "Incognito", 1500),
            Attribution::Private
        );
    }

    /// Task 4.6.2: only an incognito window is private time. Reloading the
    /// extension (disconnect), DevTools and browser pages are not.
    #[test]
    fn only_focus_none_is_private_and_a_disconnect_forgets_it() {
        let mut tabs = BrowserTabs::default();
        hello(&mut tabs, 1, "chrome");
        tabs.on_event(&ev(
            1,
            100,
            BrowserEventKind::Message(ExtMessage::FocusNone { ts: 100 }),
        ));
        assert_eq!(tabs.attribute("chrome.exe", "x", 200), Attribution::Private);
        // The extension is reloaded: its port closes. No extension data,
        // not private time.
        tabs.on_event(&ev(1, 300, BrowserEventKind::Disconnected));
        assert_eq!(tabs.attribute("chrome.exe", "x", 400), Attribution::NoData);
        // The new instance has said hello but sent no tab yet: no data.
        hello(&mut tabs, 2, "chrome");
        assert_eq!(tabs.attribute("chrome.exe", "x", 500), Attribution::NoData);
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
        let allow = crate::browser::url::QueryAllowlist::with_setting(None);
        for u in ["chrome://extensions/", "devtools://devtools"] {
            let n = crate::browser::url::normalize(u, &allow).expect("url");
            assert_eq!(n.site, crate::browser::url::BROWSER_SITE, "{u}");
        }
    }
}
