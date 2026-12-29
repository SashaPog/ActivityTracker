//! The text of the tray tooltip: today's used time, what is in front, the
//! pause. Pure, so it is tested with plain values.

use jiff::tz::TimeZone;
use rusqlite::Connection;
use tracker_base::flavour::Flavour;
use tracker_base::live::{LiveSnapshot, Trouble};
use tracker_base::pause::Pause;
use tracker_stats::{NowLabel, TodayParts, stats_summary};

use crate::commands::CommandError;

/// Windows truncates tray tooltips to 127 UTF-16 units.
const TOOLTIP_MAX_CHARS: usize = 120;

/// `text` with the flavour's marker in front: "DEV · Today: …".
pub fn with_label(flavour: Flavour, text: &str) -> String {
    match flavour.label() {
        Some(label) => format!("{label} · {text}"),
        None => text.to_owned(),
    }
}

/// The tooltip for "today" (at `now_ms`) in `tz`: stored used time up to
/// the snapshot's settled point plus the live (incl. pending) used time
/// after it. Without a snapshot (tracker not running) only stored time
/// counts. While paused it names the pause instead of what is in front.
pub fn tooltip_in(
    conn: &Connection,
    tz: &TimeZone,
    snap: Option<&LiveSnapshot>,
    now_ms: i64,
    pause: Option<Pause>,
) -> Result<String, CommandError> {
    let today = TodayParts::at(conn, tz, now_ms, snap)?;
    let used = today.totals(&stats_summary(conn, today.stored)?).used_ms();
    if let Some(p) = pause {
        return Ok(paused_text(used, p, now_ms));
    }
    if let Some(trouble) = snap.and_then(|s| s.trouble) {
        return Ok(trouble_text(trouble).to_owned());
    }
    let now = today.live.and_then(|l| l.now).map(|n| n.label);
    Ok(tooltip_text(used, now.as_ref()))
}

/// What the tray says while nothing is recorded (task F.1.5).
pub fn trouble_text(trouble: Trouble) -> &'static str {
    match trouble {
        Trouble::WriteFailed => "Not saving: the database can't be written. Open for details.",
        Trouble::ClockBehind { .. } => {
            "Not recording: the clock is behind saved time. Open for details."
        }
    }
}

/// "Today: 5 h 12 min used · paused, 12 min left" (or "until resumed").
pub fn paused_text(used_ms: i64, pause: Pause, now_ms: i64) -> String {
    let rest = match pause {
        // Rounded up: "1 min left" until the very end.
        Pause::Until(t) => {
            let left_ms = t.saturating_sub(now_ms).max(0);
            let minutes = (left_ms + 59_999) / 60_000;
            format!("paused, {} left", format_duration(minutes * 60_000))
        }
        Pause::UntilResumed => "paused until resumed".to_owned(),
    };
    format!("Today: {} used · {rest}", format_duration(used_ms))
}

/// "Today: 5 h 12 min used · now: Chrome". Names only, never titles.
pub fn tooltip_text(used_ms: i64, now: Option<&NowLabel>) -> String {
    let mut text = format!("Today: {} used", format_duration(used_ms));
    if let Some(label) = now {
        let name = match label {
            NowLabel::App(name) | NowLabel::Alias(name) => name.as_str(),
            NowLabel::Private => "Private time",
            NowLabel::Desktop => "Desktop",
            NowLabel::Away(_) => "Away",
        };
        text.push_str(" · now: ");
        text.push_str(name);
    }
    if text.chars().count() > TOOLTIP_MAX_CHARS {
        text = text.chars().take(TOOLTIP_MAX_CHARS - 1).collect();
        text.push('…');
    }
    text
}

/// Same format as the UI's `formatDuration`: "42 s", "12 min", "5 h 12 min".
fn format_duration(ms: i64) -> String {
    let total_s = ms.max(0) / 1000;
    if total_s < 60 {
        return format!("{total_s} s");
    }
    let (h, min) = (total_s / 3600, (total_s % 3600) / 60);
    if h > 0 {
        format!("{h} h {min} min")
    } else {
        format!("{min} min")
    }
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;
    use jiff::tz::Offset;
    use jiff::tz::TimeZone;
    use tracker_base::live::{CurrentFocus, LivePiece};
    use tracker_base::model::{AppId, AwayReason, Layer, SampleKey, State};

    use super::*;

    #[test]
    fn duration_matches_ui_format() {
        assert_eq!(format_duration(-5), "0 s");
        assert_eq!(format_duration(42_999), "42 s");
        assert_eq!(format_duration(60_000), "1 min");
        assert_eq!(format_duration(12 * 60_000 + 59_000), "12 min");
        assert_eq!(format_duration((5 * 60 + 12) * 60_000), "5 h 12 min");
        assert_eq!(format_duration(3_600_000), "1 h 0 min");
    }

    #[test]
    fn text_names_the_current_label() {
        let used = (5 * 60 + 12) * 60_000;
        assert_eq!(tooltip_text(used, None), "Today: 5 h 12 min used");
        let cases = [
            (NowLabel::App("Chrome".into()), "Chrome"),
            (NowLabel::Alias("Work".into()), "Work"),
            (NowLabel::Private, "Private time"),
            (NowLabel::Desktop, "Desktop"),
            (NowLabel::Away(AwayReason::Lock), "Away"),
        ];
        for (label, name) in cases {
            assert_eq!(
                tooltip_text(used, Some(&label)),
                format!("Today: 5 h 12 min used · now: {name}")
            );
        }
    }

    #[test]
    fn long_names_are_cut_to_the_tooltip_limit() {
        let text = tooltip_text(0, Some(&NowLabel::Alias("x".repeat(300))));
        assert_eq!(text.chars().count(), TOOLTIP_MAX_CHARS);
        assert!(text.ends_with('…'));
    }

    fn key(state: State, app: Option<AppId>, private: bool) -> SampleKey {
        SampleKey {
            layer: Layer::Main,
            state,
            app_id: app,
            title_id: None,
            url_id: None,
            site_id: None,
            alias_id: None,
            addr_hash: None,
            kept_id: None,
            private,
            away_reason: None,
        }
    }

    #[test]
    fn today_is_stored_plus_live_time_without_double_counting() {
        let conn = tracker_store::open_in_memory().expect("db");
        let code = tracker_store::upsert_app(&conn, "code.exe", None, 0).expect("app");
        conn.execute(
            "UPDATE apps SET display_name = 'VS Code' WHERE id = ?1",
            [code.0],
        )
        .expect("name");
        let tz = TimeZone::fixed(Offset::constant(2));
        let day = date(2026, 12, 9);
        let d = tracker_stats::day_range(&tz, day, 4).expect("day");
        let t = d.from_ms + 3_600_000;
        let insert = |start: i64, end: i64, state: &str| {
            conn.execute(
                "INSERT INTO segments (start_ms, end_ms, state, app_id) VALUES (?1, ?2, ?3, ?4)",
                rusqlite::params![start, end, state, code.0],
            )
            .expect("segment");
        };
        // Yesterday (not today), 1 h active, 10 min away, then a stored
        // segment reaching past the settled point (clipped).
        insert(d.from_ms - 600_000, d.from_ms, "active");
        insert(t - 3_600_000, t - 600_000, "active");
        insert(t - 600_000, t, "away");
        insert(t, t + 120_000, "active");
        let settled = t + 60_000;
        let snap = LiveSnapshot {
            trouble: None,
            settled_ms: settled,
            now_ms: settled + 90_000,
            pieces: vec![
                LivePiece {
                    start_ms: settled,
                    end_ms: settled + 60_000,
                    key: key(State::Active, Some(code), false),
                    pending: false,
                },
                LivePiece {
                    start_ms: settled + 60_000,
                    end_ms: settled + 90_000,
                    key: key(State::Active, Some(code), false),
                    pending: true,
                },
            ],
            current: Some(CurrentFocus {
                key: key(State::Active, Some(code), false),
                since_ms: settled,
            }),
            pending_since_ms: Some(settled + 60_000),
            session: None,
            bg_watch: Vec::new(),
            bg_audio: Vec::new(),
            playing: Vec::new(),
        };
        // 50 min + 1 min stored, 1 min live, 30 s pending.
        assert_eq!(
            tooltip_in(&conn, &tz, Some(&snap), snap.now_ms, None).expect("tooltip"),
            "Today: 52 min used · now: VS Code"
        );
        // No tracker: stored time up to now, no "now".
        assert_eq!(
            tooltip_in(&conn, &tz, None, t + 120_000, None).expect("tooltip"),
            "Today: 52 min used"
        );
    }

    #[test]
    fn private_time_names_no_app() {
        let conn = tracker_store::open_in_memory().expect("db");
        let code = tracker_store::upsert_app(&conn, "code.exe", None, 0).expect("app");
        let tz = TimeZone::UTC;
        let d = tracker_stats::day_range(&tz, date(2026, 12, 9), 4).expect("day");
        let t = d.from_ms + 60_000;
        let k = key(State::Active, Some(code), true);
        let snap = LiveSnapshot {
            trouble: None,
            settled_ms: t,
            now_ms: t + 5000,
            pieces: vec![LivePiece {
                start_ms: t,
                end_ms: t + 5000,
                key: k,
                pending: false,
            }],
            current: Some(CurrentFocus {
                key: k,
                since_ms: t,
            }),
            pending_since_ms: None,
            session: None,
            bg_watch: Vec::new(),
            bg_audio: Vec::new(),
            playing: Vec::new(),
        };
        let text = tooltip_in(&conn, &tz, Some(&snap), t + 5000, None).expect("tooltip");
        assert_eq!(text, "Today: 5 s used · now: Private time");
    }

    #[test]
    fn paused_tooltip_names_the_pause() {
        let used = (5 * 60 + 12) * 60_000;
        assert_eq!(
            paused_text(used, Pause::Until(1_000_000), 1_000_000 - 12 * 60_000),
            "Today: 5 h 12 min used · paused, 12 min left"
        );
        assert_eq!(
            paused_text(used, Pause::Until(1_000_000), 1_000_000 - 1000),
            "Today: 5 h 12 min used · paused, 1 min left"
        );
        assert_eq!(
            paused_text(used, Pause::UntilResumed, 0),
            "Today: 5 h 12 min used · paused until resumed"
        );
    }

    #[test]
    fn paused_tooltip_uses_stored_time_without_now() {
        let conn = tracker_store::open_in_memory().expect("db");
        let tz = TimeZone::UTC;
        let d = tracker_stats::day_range(&tz, date(2026, 12, 9), 4).expect("day");
        let text = tooltip_in(
            &conn,
            &tz,
            None,
            d.from_ms + 1000,
            Some(Pause::UntilResumed),
        )
        .expect("tooltip");
        assert_eq!(text, "Today: 0 s used · paused until resumed");
    }

    #[test]
    fn dev_builds_are_marked() {
        assert_eq!(
            with_label(Flavour::Prod, "Today: 1 min used"),
            "Today: 1 min used"
        );
        assert_eq!(
            with_label(Flavour::Dev, "Today: 1 min used"),
            "DEV · Today: 1 min used"
        );
    }
}
