//! A pattern as typed → as stored and matched.

use super::MatchType;
use crate::web::url::{BROWSER_SITE, QueryAllowlist, normalize};

/// Longest stored pattern, in characters.
const MAX_CHARS: usize = 2048;

/// The stored form of `typed`, or why it can't be a pattern. The reason never
/// quotes the input.
pub fn normalize_pattern(
    match_type: MatchType,
    typed: &str,
    allow: &QueryAllowlist,
) -> Result<String, &'static str> {
    let typed = typed.trim();
    if typed.is_empty() {
        return Err("the pattern is empty");
    }
    if typed.chars().count() > MAX_CHARS {
        return Err("the pattern is too long");
    }
    match match_type {
        MatchType::App => exe_name(typed),
        MatchType::Title => Ok(typed.to_owned()),
        MatchType::Url => page(typed, allow)?.url.ok_or("not a web address"),
        MatchType::Domain => domain(typed, allow),
    }
}

/// A file name, lowercase; `.exe` is added if it has no extension.
fn exe_name(typed: &str) -> Result<String, &'static str> {
    let name = typed
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or(typed)
        .to_lowercase();
    match name.as_str() {
        "" => Err("not an app name"),
        _ if name.contains('.') => Ok(name),
        _ => Ok(format!("{name}.exe")),
    }
}

/// `typed`, with `https://` if it names no scheme.
fn page(typed: &str, allow: &QueryAllowlist) -> Result<crate::web::url::Normalized, &'static str> {
    let full = if typed.contains("://") {
        typed.to_owned()
    } else {
        format!("https://{typed}")
    };
    normalize(&full, allow)
        .filter(|n| n.site != BROWSER_SITE)
        .ok_or("not a web address")
}

fn domain(typed: &str, allow: &QueryAllowlist) -> Result<String, &'static str> {
    let (wildcard, rest) = match typed.strip_prefix("*.") {
        Some(rest) => ("*.", rest),
        None => ("", typed),
    };
    let host = page(rest, allow)?.site;
    if host.contains('*') || host.contains(char::is_whitespace) || !host.contains('.') {
        return Err("not a site name");
    }
    Ok(format!("{wildcard}{host}"))
}
