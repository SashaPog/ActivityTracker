//! The Chromium browsers (SPEC §0, §4.2), the only list of them: app kind,
//! tab attribution, registration of the native host, internal pages and
//! Settings all read it. Migration 002 has its own copy on purpose: it marks
//! apps recorded before this list existed and never changes.

/// A browser the app knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Browser {
    /// The `hello.browser` value its extension sends.
    pub id: &'static str,
    /// Shown in Settings.
    pub name: &'static str,
    /// Lowercase file name.
    pub exe: &'static str,
    /// Every `hello.browser` value this exe may send, its own first. Vivaldi
    /// brands itself as Chrome; Chromium builds may report either.
    pub reports: &'static [&'static str],
    /// Scheme of its own pages (`chrome://…`).
    pub scheme: &'static str,
    /// `HKCU\<key>\<host name>` holds the path of the native host's manifest.
    pub host_key: &'static str,
}

/// All of them, in the order Settings shows. Opera reads Chrome's key.
pub const BROWSERS: &[Browser] = &[
    Browser {
        id: "chrome",
        name: "Google Chrome",
        exe: "chrome.exe",
        reports: &["chrome", "chromium"],
        scheme: "chrome",
        host_key: r"Software\Google\Chrome\NativeMessagingHosts",
    },
    Browser {
        id: "edge",
        name: "Microsoft Edge",
        exe: "msedge.exe",
        reports: &["edge"],
        scheme: "edge",
        host_key: r"Software\Microsoft\Edge\NativeMessagingHosts",
    },
    Browser {
        id: "brave",
        name: "Brave",
        exe: "brave.exe",
        reports: &["brave"],
        scheme: "brave",
        host_key: r"Software\BraveSoftware\Brave-Browser\NativeMessagingHosts",
    },
    Browser {
        id: "vivaldi",
        name: "Vivaldi",
        exe: "vivaldi.exe",
        reports: &["vivaldi", "chrome", "chromium"],
        scheme: "vivaldi",
        host_key: r"Software\Vivaldi\NativeMessagingHosts",
    },
    Browser {
        id: "opera",
        name: "Opera",
        exe: "opera.exe",
        reports: &["opera"],
        scheme: "opera",
        host_key: r"Software\Google\Chrome\NativeMessagingHosts",
    },
    Browser {
        id: "chromium",
        name: "Chromium",
        exe: "chromium.exe",
        reports: &["chromium", "chrome"],
        scheme: "chrome",
        host_key: r"Software\Chromium\NativeMessagingHosts",
    },
];

/// The browser with this lowercase exe name.
pub fn by_exe(exe_lower: &str) -> Option<&'static Browser> {
    BROWSERS.iter().find(|b| b.exe == exe_lower)
}

/// The names (`hello.browser`) an exe can report; empty if it is no browser.
pub fn names_of(exe_lower: &str) -> &'static [&'static str] {
    by_exe(exe_lower).map_or(&[], |b| b.reports)
}

/// Firefox and its forks: no extension, so no tab is ever confirmed.
pub const FIREFOX_EXES: &[&str] = &["firefox.exe", "librewolf.exe", "waterfox.exe", "zen.exe"];

/// Whether a window's title may be an incognito page's and so is not used
/// (SPEC §6.6).
pub fn withholds_title(exe_lower: &str) -> bool {
    by_exe(exe_lower).is_some() || FIREFOX_EXES.contains(&exe_lower)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exes_and_names_are_lowercase_and_each_reports_itself_first() {
        for b in BROWSERS {
            for s in [b.id, b.exe, b.scheme] {
                assert_eq!(s, s.to_lowercase());
            }
            assert_eq!(b.reports.first(), Some(&b.id));
            assert_eq!(by_exe(b.exe), Some(b));
        }
        assert!(names_of("firefox.exe").is_empty());
        assert!(withholds_title("firefox.exe") && withholds_title("chrome.exe"));
        assert!(!withholds_title("code.exe"));
    }
}
