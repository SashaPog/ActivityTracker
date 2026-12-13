//! URL normalization (SPEC §5.1): what is stored for a tab's URL.
//!
//! - Scheme and host lowercase; `www.` stripped; user info, default ports
//!   and the fragment dropped.
//! - The query keeps only the keys allowlisted for the host (by domain
//!   suffix: `m.youtube.com` uses `youtube.com`'s keys); everything else,
//!   tracking parameters included, is dropped.
//! - Browser-internal pages (`chrome://…`, `about:…`) belong to the site
//!   `(browser)` and keep their URL without query; other schemes (`file:`,
//!   `data:`, extension pages, …) belong to `(browser)` with no URL.
//!
//! Hand-written instead of a URL crate: the browser already hands over
//! canonical, punycode-encoded URLs, and only this much is needed.

use std::collections::BTreeMap;

use crate::browsers::BROWSERS;

/// The site of browser-internal and non-web pages.
pub const BROWSER_SITE: &str = "(browser)";

/// Longest stored URL; longer ones are cut (paths only, never mid-host).
pub const MAX_URL_LEN: usize = 2048;

/// Whether `scheme` is one of the browsers' own pages: their URL is kept.
fn is_internal(scheme: &str) -> bool {
    scheme == "about" || BROWSERS.iter().any(|b| b.scheme == scheme)
}

/// Default query keys kept per domain (SPEC §5.1, task 4.5.1): the keys
/// that name one item (a video, a search, a story), so each item is its own
/// URL. Everything else (`t`, `si`, `feature`, `utm_*`, …) is dropped.
pub const DEFAULT_QUERY_ALLOWLIST: &[(&str, &[&str])] = &[
    ("youtube.com", &["v", "list"]),
    ("twitch.tv", &[]),
    ("google.com", &["q"]),
    ("bing.com", &["q"]),
    ("duckduckgo.com", &["q"]),
    ("search.brave.com", &["q"]),
    ("yandex.ru", &["text"]),
    ("yandex.com", &["text"]),
    ("news.ycombinator.com", &["id"]),
    ("steamcommunity.com", &["id"]),
    ("facebook.com", &["v", "story_fbid"]),
    ("wikipedia.org", &["title"]),
];

/// Query keys kept per domain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryAllowlist {
    by_domain: BTreeMap<String, Vec<String>>,
}

impl Default for QueryAllowlist {
    fn default() -> Self {
        let by_domain = DEFAULT_QUERY_ALLOWLIST
            .iter()
            .map(|(d, keys)| {
                (
                    (*d).to_owned(),
                    keys.iter().map(|k| (*k).to_owned()).collect(),
                )
            })
            .collect();
        Self { by_domain }
    }
}

impl QueryAllowlist {
    /// The defaults with the `url.query_allowlist` setting (a JSON map
    /// domain → keys) on top: a listed domain gets exactly its listed keys.
    /// An invalid setting is ignored (the defaults stay).
    pub fn with_setting(json: Option<&str>) -> Self {
        let mut list = Self::default();
        if let Some(json) = json
            && let Ok(map) = serde_json::from_str::<BTreeMap<String, Vec<String>>>(json)
        {
            for (domain, keys) in map {
                let domain = domain.trim().to_ascii_lowercase();
                let domain = domain.strip_prefix("www.").unwrap_or(&domain).to_owned();
                if !domain.is_empty() {
                    list.by_domain.insert(domain, keys);
                }
            }
        }
        list
    }

    /// The keys for `host`: those of the longest listed domain that is the
    /// host or a parent of it.
    fn keys_for(&self, host: &str) -> &[String] {
        let mut h = host;
        loop {
            if let Some(keys) = self.by_domain.get(h) {
                return keys;
            }
            match h.find('.') {
                Some(i) => h = &h[i + 1..],
                None => return &[],
            }
        }
    }
}

/// A normalized tab URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Normalized {
    /// The full host without `www.` (eTLD+1 grouping happens at query
    /// time), or [`BROWSER_SITE`].
    pub site: String,
    /// The normalized URL, if one is stored for this kind of page.
    pub url: Option<String>,
}

/// Normalizes a tab URL; `None` for an empty or unparsable one.
pub fn normalize(raw: &str, allow: &QueryAllowlist) -> Option<Normalized> {
    let raw = raw.trim();
    let colon = raw.find(':')?;
    let scheme = &raw[..colon];
    if scheme.is_empty()
        || !scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
    {
        return None;
    }
    let scheme = scheme.to_ascii_lowercase();
    let rest = &raw[colon + 1..];
    match scheme.as_str() {
        "http" | "https" => normalize_web(&scheme, rest, allow),
        s if is_internal(s) => {
            let body = rest.split(['?', '#']).next().unwrap_or("");
            let url = cut(format!("{scheme}:{}", body.to_ascii_lowercase()));
            Some(Normalized {
                site: BROWSER_SITE.to_owned(),
                url: Some(url),
            })
        }
        _ => Some(Normalized {
            site: BROWSER_SITE.to_owned(),
            url: None,
        }),
    }
}

fn normalize_web(scheme: &str, rest: &str, allow: &QueryAllowlist) -> Option<Normalized> {
    let rest = rest.strip_prefix("//")?;
    let rest = rest.split('#').next().unwrap_or("");
    let auth_end = rest.find(['/', '?']).unwrap_or(rest.len());
    let authority = &rest[..auth_end];
    let after = &rest[auth_end..];
    // User info never reaches storage.
    let hostport = authority.rsplit('@').next().unwrap_or(authority);
    let (host, port) = split_port(hostport);
    let host = host.to_ascii_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host).to_owned();
    if host.is_empty() {
        return None;
    }
    let port = match (scheme, port) {
        (_, None) | ("http", Some("80")) | ("https", Some("443")) => String::new(),
        (_, Some(p)) => format!(":{p}"),
    };
    let (path, query) = match after.find('?') {
        Some(i) => (&after[..i], Some(&after[i + 1..])),
        None => (after, None),
    };
    let path = if path.is_empty() { "/" } else { path };
    if let Some(n) = youtube_short_link(scheme, &host, path) {
        return Some(n);
    }
    // One video, one URL: the mobile site is the same site.
    let host = if host == "m.youtube.com" {
        "youtube.com".to_owned()
    } else {
        host
    };
    let keys = allow.keys_for(&host);
    let mut kept: Vec<&str> = query
        .into_iter()
        .flat_map(|q| q.split('&'))
        .filter(|pair| {
            let key = pair.split('=').next().unwrap_or("");
            !key.is_empty() && keys.iter().any(|k| k == key)
        })
        .collect();
    // A video watched from a playlist is still that video.
    if host == "youtube.com" && kept.iter().any(|p| p.starts_with("v=")) {
        kept.retain(|p| !p.starts_with("list="));
    }
    let mut url = format!("{scheme}://{host}{port}{path}");
    if !kept.is_empty() {
        url.push('?');
        url.push_str(&kept.join("&"));
    }
    Some(Normalized {
        site: host,
        url: Some(cut(url)),
    })
}

/// `youtu.be/<id>` is `youtube.com/watch?v=<id>` (task 4.5.1).
fn youtube_short_link(scheme: &str, host: &str, path: &str) -> Option<Normalized> {
    if host != "youtu.be" {
        return None;
    }
    let id = path.trim_start_matches('/').split('/').next().unwrap_or("");
    if id.is_empty() {
        return None;
    }
    Some(Normalized {
        site: "youtube.com".to_owned(),
        url: Some(cut(format!("{scheme}://youtube.com/watch?v={id}"))),
    })
}

/// Splits `host:port` (IPv6 literals in brackets keep their colons).
fn split_port(hostport: &str) -> (&str, Option<&str>) {
    if hostport.starts_with('[') {
        return match hostport.find("]:") {
            Some(i) => (&hostport[..=i], Some(&hostport[i + 2..])),
            None => (hostport, None),
        };
    }
    match hostport.rsplit_once(':') {
        Some((h, p)) if !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()) => (h, Some(p)),
        Some((h, "")) => (h, None),
        _ => (hostport, None),
    }
}

/// Cuts a URL to [`MAX_URL_LEN`] bytes on a char boundary.
fn cut(mut url: String) -> String {
    if url.len() > MAX_URL_LEN {
        let mut end = MAX_URL_LEN;
        while !url.is_char_boundary(end) {
            end -= 1;
        }
        url.truncate(end);
    }
    url
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(raw: &str) -> Option<(String, Option<String>)> {
        normalize(raw, &QueryAllowlist::default()).map(|x| (x.site, x.url))
    }

    fn url(raw: &str) -> String {
        n(raw).unwrap().1.unwrap()
    }

    #[test]
    fn scheme_and_host_are_lowercased_and_www_stripped() {
        assert_eq!(
            n("HTTPS://WWW.GitHub.com/Rust-Lang/Rust"),
            Some((
                "github.com".into(),
                Some("https://github.com/Rust-Lang/Rust".into())
            ))
        );
        assert_eq!(url("https://docs.rs"), "https://docs.rs/");
        // Only a leading www. goes.
        assert_eq!(
            n("https://wwwx.example.com/").unwrap().0,
            "wwwx.example.com"
        );
        assert_eq!(
            n("https://a.www.example.com/").unwrap().0,
            "a.www.example.com"
        );
    }

    #[test]
    fn fragments_user_info_and_default_ports_are_dropped() {
        assert_eq!(
            url("https://example.com/a#section"),
            "https://example.com/a"
        );
        assert_eq!(
            url("https://user:pw@example.com/a"),
            "https://example.com/a"
        );
        assert_eq!(url("https://example.com:443/a"), "https://example.com/a");
        assert_eq!(url("http://example.com:80/a"), "http://example.com/a");
        assert_eq!(url("http://localhost:1420/x"), "http://localhost:1420/x");
        assert_eq!(n("http://localhost:1420/").unwrap().0, "localhost");
        assert_eq!(url("http://[::1]:8080/a"), "http://[::1]:8080/a");
    }

    #[test]
    fn query_keeps_only_allowlisted_keys() {
        assert_eq!(
            url("https://www.youtube.com/watch?v=abc&t=10s&list=PL1&si=x#t=3"),
            "https://youtube.com/watch?v=abc"
        );
        // Subdomains use the parent's keys.
        assert_eq!(
            url("https://music.youtube.com/watch?feature=share&v=abc"),
            "https://music.youtube.com/watch?v=abc"
        );
        assert_eq!(
            url("https://www.google.com/search?q=rust&oq=rust&sourceid=chrome"),
            "https://google.com/search?q=rust"
        );
        // Unlisted domains keep no query at all.
        assert_eq!(
            url("https://example.com/p?id=5&utm_source=x"),
            "https://example.com/p"
        );
        assert_eq!(
            url("https://twitch.tv/x?referrer=raid"),
            "https://twitch.tv/x"
        );
        // Empty and odd pairs.
        assert_eq!(
            url("https://youtube.com/watch?&v=a&&=b"),
            "https://youtube.com/watch?v=a"
        );
    }

    #[test]
    fn the_setting_overrides_and_adds_domains() {
        let allow =
            QueryAllowlist::with_setting(Some(r#"{"example.com": ["id"], "WWW.Google.com": []}"#));
        let u = |raw: &str| normalize(raw, &allow).unwrap().url.unwrap();
        assert_eq!(
            u("https://example.com/p?id=5&x=1"),
            "https://example.com/p?id=5"
        );
        assert_eq!(
            u("https://google.com/search?q=rust"),
            "https://google.com/search"
        );
        assert_eq!(
            u("https://youtube.com/watch?v=a"),
            "https://youtube.com/watch?v=a"
        );
        assert_eq!(
            QueryAllowlist::with_setting(Some("not json")),
            QueryAllowlist::default()
        );
    }

    #[test]
    fn browser_pages_and_other_schemes() {
        assert_eq!(
            n("chrome://settings/privacy?search=x"),
            Some((
                BROWSER_SITE.into(),
                Some("chrome://settings/privacy".into())
            ))
        );
        assert_eq!(
            n("about:blank"),
            Some((BROWSER_SITE.into(), Some("about:blank".into())))
        );
        assert_eq!(
            n("EDGE://Newtab/"),
            Some((BROWSER_SITE.into(), Some("edge://newtab/".into())))
        );
        for raw in [
            "file:///C:/Users/x/secret.pdf",
            "chrome-extension://abc/viewer.html?file=x",
            "data:text/html,hi",
            "blob:https://example.com/uuid",
            "view-source:https://example.com/",
        ] {
            assert_eq!(n(raw), Some((BROWSER_SITE.into(), None)), "{raw}");
        }
    }

    #[test]
    fn garbage_is_rejected() {
        for raw in [
            "",
            "   ",
            "no scheme here",
            "https:",
            "https://",
            "http:///path",
            "://x",
        ] {
            assert_eq!(n(raw), None, "{raw:?}");
        }
    }

    #[test]
    fn long_urls_are_cut() {
        let long = format!("https://example.com/{}", "é".repeat(3000));
        let u = url(&long);
        assert!(u.len() <= MAX_URL_LEN);
        assert!(u.starts_with("https://example.com/"));
    }

    // --- Task 4.5.1: one URL per item ---

    #[test]
    fn two_youtube_videos_are_two_urls_however_they_are_linked() {
        let a = "https://youtube.com/watch?v=aaaaaaaaaaa";
        for raw in [
            "https://www.youtube.com/watch?v=aaaaaaaaaaa",
            "https://m.youtube.com/watch?v=aaaaaaaaaaa&feature=share",
            "https://youtu.be/aaaaaaaaaaa?si=xyz&t=42",
            "https://www.youtube.com/watch?v=aaaaaaaaaaa&list=PLx&index=3&t=1m2s",
            "https://youtube.com/watch?si=s&v=aaaaaaaaaaa&utm_source=x&pp=y",
        ] {
            assert_eq!(url(raw), a, "{raw}");
            assert_eq!(n(raw).unwrap().0, "youtube.com", "{raw}");
        }
        assert_ne!(url("https://www.youtube.com/watch?v=bbbbbbbbbbb"), a);
        assert_ne!(url("https://youtu.be/bbbbbbbbbbb"), a);
    }

    #[test]
    fn shorts_and_playlists_are_their_own_items() {
        assert_eq!(
            url("https://www.youtube.com/shorts/ccccccccccc?feature=share"),
            "https://youtube.com/shorts/ccccccccccc"
        );
        assert_ne!(
            url("https://youtube.com/shorts/ccccccccccc"),
            url("https://youtube.com/shorts/ddddddddddd")
        );
        // A playlist page (no video) keeps its list.
        assert_eq!(
            url("https://www.youtube.com/playlist?list=PL1&si=x"),
            "https://youtube.com/playlist?list=PL1"
        );
    }

    #[test]
    fn tracking_parameters_are_dropped_everywhere() {
        for raw in [
            "https://example.com/a?utm_source=x&utm_medium=y&utm_campaign=z",
            "https://example.com/a?fbclid=1&gclid=2&si=3&feature=4&t=5",
        ] {
            assert_eq!(url(raw), "https://example.com/a", "{raw}");
        }
    }

    #[test]
    fn listed_item_keys_are_kept() {
        assert_eq!(
            url("https://news.ycombinator.com/item?id=42&p=2"),
            "https://news.ycombinator.com/item?id=42"
        );
        assert_eq!(
            url("https://www.bing.com/search?q=x&form=QBLH"),
            "https://bing.com/search?q=x"
        );
        assert_eq!(
            url("https://steamcommunity.com/sharedfiles/filedetails/?id=7&searchtext="),
            "https://steamcommunity.com/sharedfiles/filedetails/?id=7"
        );
        assert_eq!(
            url("https://en.wikipedia.org/w/index.php?title=Rust&action=history"),
            "https://en.wikipedia.org/w/index.php?title=Rust"
        );
    }
}
