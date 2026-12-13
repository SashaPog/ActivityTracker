//! The cases the recorded days have to contain. Whether a day has one is
//! read from what was stored, rewritten or shown, not from what the
//! generator tried.

use tracker_base::model::{Segment, State};

use super::output::StoredRow;

pub const CASES: &[&str] = &[
    // Pending time and the rewrite.
    "pending: rewritten as AFK",
    "pending: rewritten as passive",
    "pending: one rewrite with passive and AFK",
    "pending: one rewrite over several apps",
    "pending: input before the threshold keeps it active",
    "pending: ended by going away",
    "pending: ended by a pause",
    "pending: ended by a gap",
    "pending: ended by a clock jump",
    // Passive signals.
    "passive: sound only",
    "passive: fullscreen only",
    "passive: microphone only",
    "passive: video only",
    "passive: several signals",
    "passive: a game with the microphone or a video",
    "passive: a game with sound is AFK",
    "passive: a video that just stopped still counts",
    "passive: the cap ends it while the signal goes on",
    "passive: a policy that allows nothing",
    // Away.
    "away: lock",
    "away: sleep",
    "away: disconnect",
    "away: shutdown",
    "away: sleep while locked",
    "away: sleep the monotonic clock did not count",
    "away: heartbeats while away",
    "away: coming back counts as input",
    // Gaps, clock changes, late samples.
    "gap: up to 3 s, merged",
    "gap: 3 to 60 s, split",
    "gap: over 60 s, away/unknown",
    "clock: corrected by up to 5 s",
    "clock: jump forward",
    "clock: jump back, samples dropped until it catches up",
    "late: sample from before an event dropped",
    // Pause.
    "pause: nothing recorded",
    "pause: system event while paused",
    "pause: resumed while locked",
    "pause: clock jump while paused",
    // Browser.
    "browser: tab with site and URL",
    "browser: tab whose address is no web page",
    "browser: tab trusted while fresh, then not",
    "browser: tab trusted while the popup is open",
    "browser: incognito window",
    "browser: incognito reported late",
    "browser: window no extension owns",
    "browser: dialog",
    "browser: no extension connected",
    "browser: two profiles at once",
    "browser: connection lost",
    // Background layers.
    "background: watched tab",
    "background: watched app on another monitor",
    "background: heard tab",
    "background: heard app",
    "background: both layers at once",
    "background: silent video",
    // The rest.
    "window: desktop",
    "window: empty title",
    "input: gamepad",
];

/// The cases one rewrite of pending time shows.
pub fn of_rewrite(segs: &[Segment]) -> Vec<&'static str> {
    let has = |state: State| segs.iter().any(|s| s.key.state == state);
    let mut apps: Vec<_> = segs.iter().map(|s| s.key.app_id).collect();
    apps.dedup();
    let found = [
        (has(State::Afk), "pending: rewritten as AFK"),
        (has(State::Passive), "pending: rewritten as passive"),
        (
            has(State::Afk) && has(State::Passive),
            "pending: one rewrite with passive and AFK",
        ),
        (apps.len() > 1, "pending: one rewrite over several apps"),
    ];
    found.iter().filter(|f| f.0).map(|f| f.1).collect()
}

/// The cases one stored row shows.
pub fn of_row(r: &StoredRow) -> Vec<&'static str> {
    if r.end_ms == r.start_ms {
        return Vec::new();
    }
    match (r.layer.as_str(), r.state.as_str()) {
        ("main", "away") => away(r).into_iter().collect(),
        ("main", state) => window(r).into_iter().chain(passive(r, state)).collect(),
        (layer, _) => background(r, layer),
    }
}

fn away(r: &StoredRow) -> Option<&'static str> {
    match r.away_reason.as_deref() {
        Some("lock") => Some("away: lock"),
        Some("sleep") => Some("away: sleep"),
        Some("disconnect") => Some("away: disconnect"),
        Some("shutdown") => Some("away: shutdown"),
        Some("unknown") => Some("gap: over 60 s, away/unknown"),
        _ => None,
    }
}

fn window(r: &StoredRow) -> Option<&'static str> {
    if r.private {
        return Some("browser: incognito window");
    }
    let Some(app) = &r.app else {
        return Some("window: desktop");
    };
    let browser = app == "chrome.exe" || app == "msedge.exe";
    match (&r.url, &r.title) {
        (Some(_), _) => Some("browser: tab with site and URL"),
        (None, Some(_)) if browser && r.site.is_none() => {
            Some("browser: tab whose address is no web page")
        }
        (None, None) if !browser => Some("window: empty title"),
        _ => None,
    }
}

fn passive(r: &StoredRow, state: &str) -> Option<&'static str> {
    let game = r.app.as_deref() == Some("aion2.exe");
    match (state, r.passive_reason) {
        ("passive", _) if game => Some("passive: a game with the microphone or a video"),
        ("passive", 1) => Some("passive: sound only"),
        ("passive", 2) => Some("passive: fullscreen only"),
        ("passive", 4) => Some("passive: microphone only"),
        ("passive", 8) => Some("passive: video only"),
        ("passive", _) => Some("passive: several signals"),
        _ => None,
    }
}

fn background(r: &StoredRow, layer: &str) -> Vec<&'static str> {
    let mut found = vec![match (layer, r.url.is_some()) {
        ("bg_watch", true) => "background: watched tab",
        ("bg_watch", false) => "background: watched app on another monitor",
        (_, true) => "background: heard tab",
        (_, false) => "background: heard app",
    }];
    if r.passive_reason == 8 {
        found.push("background: silent video");
    }
    found
}
