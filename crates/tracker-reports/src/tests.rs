use jiff::civil::date;

use super::*;

const HOUR: i64 = 3_600_000;

/// Weeks of Monday 2026-11-30 and 2026-12-07: two hours of `editor.exe` in
/// the first, three in the second, and one of a game.
fn two_weeks() -> (Connection, Request) {
    let conn = tracker_store::open_in_memory().expect("db");
    let tz = TimeZone::UTC;
    let at = |day| day_range(&tz, date(2026, 12, day), 4).expect("day").from_ms + 6 * HOUR;
    let before = at(1);
    let now = at(8);
    conn.execute_batch(&format!(
        "INSERT INTO apps (id, exe_name, kind, first_seen_ms) \
             VALUES (1, 'editor.exe', 'app', 0), (2, 'game.exe', 'game', 0); \
         INSERT INTO activities (id, app_id) VALUES (1, 1), (2, 2); \
         INSERT INTO segments (start_ms, end_ms, state, app_id, activity_id, layer) VALUES \
             ({before}, {}, 'active', 1, 1, 'main'), \
             ({now}, {}, 'active', 1, 1, 'main'), \
             ({}, {}, 'active', 2, 2, 'main');",
        before + 2 * HOUR,
        now + 3 * HOUR,
        now + 3 * HOUR,
        now + 4 * HOUR,
    ))
    .expect("fixture");
    let now_ms = at(17);
    let request = Request {
        tz,
        day_start_hour: 4,
        now_ms,
        week: None,
        categories: false,
        detailed: true,
    };
    (conn, request)
}

#[test]
fn a_week_is_compared_with_the_one_before() {
    let (conn, request) = two_weeks();
    let got = report(&conn, &request).expect("report");
    assert_eq!(got.week, "2026-12-07");
    assert_eq!((got.older, got.newer), (true, false));
    assert_eq!(
        (got.totals.used_ms, got.before.used_ms),
        (4 * HOUR, 2 * HOUR)
    );
    assert_eq!(
        (got.days[1].day.as_str(), got.days[1].used_ms),
        ("2026-12-08", 4 * HOUR)
    );
    assert_eq!(got.focus.expect("focus").name, "editor.exe");
    assert!(got.categories.is_none());
    let detail = got.detail.expect("detail");
    let apps = &detail.blocks[1].entries[0];
    assert_eq!((apps.ms, apps.before_ms), (3 * HOUR, 2 * HOUR));
    assert_eq!(detail.blocks[2].entries[0].before_ms, 0);
    assert_eq!(detail.sessions.len(), 1);
    assert_eq!(detail.switches, [0, 1, 0, 0, 0, 0, 0]);
}

#[test]
fn with_categories_it_has_their_deltas() {
    let (mut conn, mut request) = two_weeks();
    tracker_categories::update(&mut conn).expect("update");
    request.categories = true;
    request.detailed = false;
    let got = report(&conn, &request).expect("report");
    let part = got.categories.expect("categories");
    let sum = |rows: &[ReportRow]| {
        rows.iter()
            .fold((0, 0), |(a, b), r| (a + r.ms, b + r.before_ms))
    };
    assert_eq!(sum(&part.categories), (4 * HOUR, 2 * HOUR));
    assert_eq!(sum(&part.levels), (4 * HOUR, 2 * HOUR));
    assert_eq!(part.level_days.len(), 7);
    assert!(got.detail.is_none());
}

#[test]
fn an_older_week_has_a_newer_one_and_the_running_week_has_no_report() {
    let (conn, mut request) = two_weeks();
    request.week = Some(date(2026, 12, 3));
    let older = report(&conn, &request).expect("report");
    assert_eq!(
        (older.week.as_str(), older.older, older.newer),
        ("2026-11-30", false, true)
    );
    request.week = Some(date(2026, 12, 16));
    let last = report(&conn, &request).expect("report");
    assert_eq!(last.week, "2026-12-07");
}

#[test]
fn a_week_is_announced_once_and_only_with_time_in_it() {
    let (conn, request) = two_weeks();
    let ask = |announced: &str, now_ms| {
        week_to_announce(&conn, &request.tz, now_ms, 4, announced).expect("week")
    };
    assert_eq!(ask("", request.now_ms).as_deref(), Some("2026-12-07"));
    assert_eq!(ask("2026-12-07", request.now_ms), None);
    assert_eq!(ask("", request.now_ms + 14 * 24 * HOUR), None);
}
