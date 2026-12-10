//! Query-key statistics for task 4.5.1 (SPEC §5.1): which URL parameters
//! name one item on the sites you use. Counts only: no values, no paths.

use std::collections::{BTreeMap, BTreeSet};

use tracker_core::browser::url::QueryAllowlist;

/// One (domain, key) pair seen in the history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyStat {
    pub domain: String,
    pub key: String,
    /// URLs that carry the key.
    pub urls: usize,
    /// Distinct values (many = it probably names an item).
    pub distinct: usize,
    /// Kept by the current default allowlist.
    pub kept: bool,
}

/// Keys that never name an item; not reported.
fn is_tracking(key: &str) -> bool {
    key.starts_with("utm_")
        || matches!(
            key,
            "fbclid"
                | "gclid"
                | "yclid"
                | "msclkid"
                | "si"
                | "feature"
                | "t"
                | "ref"
                | "ref_src"
                | "pp"
                | "ved"
                | "ei"
                | "sa"
                | "oq"
                | "gs_lcrp"
                | "sourceid"
                | "ie"
                | "aqs"
                | "sca_esv"
                | "source"
                | "spm"
                | "_ga"
        )
}

/// Statistics over `urls`, most distinct values first.
pub fn key_stats<'a>(urls: impl IntoIterator<Item = &'a str>) -> Vec<KeyStat> {
    let mut by: BTreeMap<(String, String), (usize, BTreeSet<String>)> = BTreeMap::new();
    for url in urls {
        let Some(rest) = url
            .strip_prefix("https://")
            .or_else(|| url.strip_prefix("http://"))
        else {
            continue;
        };
        let rest = rest.split('#').next().unwrap_or("");
        let host_end = rest.find(['/', '?', ':']).unwrap_or(rest.len());
        let host = rest[..host_end].to_ascii_lowercase();
        let host = host.strip_prefix("www.").unwrap_or(&host).to_owned();
        let Some((_, query)) = rest.split_once('?') else {
            continue;
        };
        for pair in query.split('&') {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            if key.is_empty() || is_tracking(key) {
                continue;
            }
            let e = by.entry((host.clone(), key.to_owned())).or_default();
            e.0 += 1;
            e.1.insert(value.to_owned());
        }
    }
    let allow = QueryAllowlist::default();
    let mut out: Vec<KeyStat> = by
        .into_iter()
        .map(|((domain, key), (urls, values))| {
            let probe = format!("https://{domain}/?{key}=x");
            let kept = tracker_core::browser::url::normalize(&probe, &allow)
                .and_then(|n| n.url)
                .is_some_and(|u| u.contains('?'));
            KeyStat {
                domain,
                key,
                urls,
                distinct: values.len(),
                kept,
            }
        })
        .collect();
    out.sort_by(|a, b| b.distinct.cmp(&a.distinct).then(a.domain.cmp(&b.domain)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_keys_per_domain_without_values() {
        let stats = key_stats([
            "https://www.youtube.com/watch?v=a&t=1",
            "https://youtube.com/watch?v=b&utm_source=x",
            "https://forum.example/viewtopic.php?t=9&p=1",
            "https://forum.example/viewtopic.php?p=2",
            "chrome://settings/?q=x",
            "https://example.com/plain",
        ]);
        assert_eq!(
            stats,
            vec![
                KeyStat {
                    domain: "forum.example".into(),
                    key: "p".into(),
                    urls: 2,
                    distinct: 2,
                    kept: false,
                },
                KeyStat {
                    domain: "youtube.com".into(),
                    key: "v".into(),
                    urls: 2,
                    distinct: 2,
                    kept: true,
                },
            ]
        );
    }
}
