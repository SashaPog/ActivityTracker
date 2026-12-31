use jiff::civil::date;
use jiff::tz::Offset;
use jiff::tz::TimeZone;
use serde_json::json;

use super::*;

const MIN: i64 = 60_000;
const HOUR: i64 = 60 * MIN;

fn utc2() -> TimeZone {
    TimeZone::fixed(Offset::constant(2))
}

fn top_query(d: &str, until_ms: Option<i64>, limit: u32) -> TopQuery {
    TopQuery {
        range: day(d),
        until_ms,
        block: Block::Apps,
        limit,
    }
}

fn day(d: &str) -> RangeArg {
    RangeArg::Day { day: d.into() }
}

/// 2026-12-09 04:00 at UTC+2 (the default day start), in UTC ms.
fn dec9_start() -> i64 {
    stats::day_range(&utc2(), date(2026, 12, 9), 4)
        .expect("range")
        .from_ms
}

#[test]
fn range_args_deserialize_from_tagged_json() {
    let ms: RangeArg =
        serde_json::from_value(json!({"kind": "ms", "from_ms": 1, "to_ms": 2})).expect("ms");
    assert_eq!(
        ms,
        RangeArg::Ms {
            from_ms: 1,
            to_ms: 2
        }
    );
    let d: RangeArg =
        serde_json::from_value(json!({"kind": "week", "day": "2026-12-09"})).expect("week");
    assert_eq!(
        d,
        RangeArg::Week {
            day: "2026-12-09".into()
        }
    );
    assert!(serde_json::from_value::<RangeArg>(json!({"kind": "year", "day": "x"})).is_err());
    let b: Block = serde_json::from_value(json!("apps")).expect("block");
    assert_eq!(b, Block::Apps);
}

#[test]
fn day_ranges_use_the_zone_and_day_start_hour() {
    let r = resolve_range(&day("2026-12-09"), &utc2(), 4).expect("day");
    assert_eq!(r.from_ms, dec9_start());
    assert_eq!(r.len_ms(), 24 * HOUR);
    let w = resolve_range(
        &RangeArg::Week {
            day: "2026-12-09".into(),
        },
        &utc2(),
        4,
    )
    .expect("week");
    assert_eq!(w.len_ms(), 7 * 24 * HOUR);
    let m = resolve_range(
        &RangeArg::Month {
            day: "2026-12-09".into(),
        },
        &utc2(),
        4,
    )
    .expect("month");
    assert_eq!(m.len_ms(), 31 * 24 * HOUR);
}

fn own(first: &str, last: &str) -> RangeArg {
    RangeArg::Days {
        first: first.into(),
        last: last.into(),
    }
}

#[test]
fn an_own_period_holds_both_its_days() {
    let r = resolve_range(&own("2026-12-09", "2026-12-24"), &utc2(), 4).expect("days");
    assert_eq!(r.from_ms, dec9_start());
    assert_eq!(r.len_ms(), 16 * 24 * HOUR);
    let one = resolve_range(&own("2026-12-09", "2026-12-09"), &utc2(), 4).expect("one");
    assert_eq!(one.len_ms(), 24 * HOUR);
    let e = resolve_range(&own("2026-12-09", "2026-12-07"), &utc2(), 4).expect_err("inverted");
    assert_eq!(e.code(), "invalid_argument");
}

#[test]
fn a_period_longer_than_a_month_has_its_days_but_no_strips() {
    let conn = tracker_store::open_in_memory().expect("db");
    let range = own("2026-10-03", "2026-12-31");
    let days = days_totals_in(&conn, &utc2(), &range, None).expect("days");
    assert_eq!(days.days.len(), 90);
    let e = strips_in(&conn, &utc2(), &range, None).expect_err("too long");
    assert_eq!(e.code(), "invalid_argument");
}

#[test]
fn bad_arguments_are_invalid_argument_errors() {
    for bad in ["2026-13-01", "yesterday", ""] {
        let e = resolve_range(&day(bad), &utc2(), 4).expect_err("bad day");
        assert_eq!(e.code(), "invalid_argument");
    }
    let e = resolve_range(
        &RangeArg::Ms {
            from_ms: 10,
            to_ms: 5,
        },
        &utc2(),
        4,
    )
    .expect_err("inverted");
    assert_eq!(e.code(), "invalid_argument");
    assert_eq!(
        check_limit(MAX_TOP_LIMIT + 1).expect_err("limit").code(),
        "invalid_argument"
    );
    assert_eq!(check_limit(MAX_TOP_LIMIT).expect("max"), MAX_TOP_LIMIT);
}

#[test]
fn summary_and_top_return_typed_rows_for_the_day() {
    let conn = tracker_store::open_in_memory().expect("db");
    let start = dec9_start();
    let code = tracker_store::upsert_app(&conn, "code.exe", None, 0).expect("app");
    let chrome = tracker_store::upsert_app(&conn, "chrome.exe", None, 0).expect("app");
    conn.execute_batch(&format!(
        "INSERT INTO segments (start_ms, end_ms, state, app_id) VALUES \
         ({a}, {b}, 'active', {code}), \
         ({b}, {c}, 'afk', {code}), \
         ({c}, {d}, 'active', {chrome}), \
         ({d}, {e}, 'active', NULL);",
        a = start - HOUR, // 1 h before the day: clipped away
        b = start + HOUR,
        c = start + HOUR + 10 * MIN,
        d = start + 2 * HOUR,
        e = start + 2 * HOUR + MIN,
        code = code.0,
        chrome = chrome.0,
    ))
    .expect("segments");

    let summary = summary_in(&conn, &utc2(), &day("2026-12-09"), None).expect("summary");
    assert_eq!(
        summary,
        SummaryDto {
            range: TimeRange {
                from_ms: start,
                to_ms: start + 24 * HOUR
            },
            active_ms: HOUR + 50 * MIN,
            passive_ms: 0,
            afk_ms: 10 * MIN,
            away_ms: 0,
            desktop_ms: MIN,
            used_ms: 2 * HOUR,
        }
    );
    assert_eq!(
        summary.used_ms,
        summary.active_ms + summary.passive_ms + summary.afk_ms
    );

    let blocks = blocks_in(&conn, &utc2(), &day("2026-12-09"), None).expect("blocks");
    assert_eq!(
        serde_json::to_value(blocks).expect("json"),
        json!({
            "range": {"from_ms": start, "to_ms": start + 24 * HOUR},
            "browser": {"active_ms": 50 * MIN, "passive_ms": 0, "afk_ms": 0, "used_ms": 50 * MIN},
            "games": {"active_ms": 0, "passive_ms": 0, "afk_ms": 0, "used_ms": 0},
            "apps": {"active_ms": HOUR, "passive_ms": 0, "afk_ms": 10 * MIN, "used_ms": HOUR + 10 * MIN}
        })
    );

    // chrome.exe is a browser, so the Apps block leaves it out; desktop
    // time is in no block.
    let top = top_in(&conn, &utc2(), &top_query("2026-12-09", None, 10)).expect("top");
    assert_eq!(
        serde_json::to_value(&top.entries).expect("json"),
        json!([
            {
                "id": format!("app:{}", code.0),
                "key": {"type": "app", "id": code.0},
                "name": "code.exe",
                "exe_name": "code.exe",
                "active_ms": HOUR,
                "passive_ms": 0,
                "afk_ms": 10 * MIN,
                "used_ms": HOUR + 10 * MIN
            }
        ])
    );
}

#[test]
fn background_totals_are_reported_for_a_range() {
    let conn = tracker_store::open_in_memory().expect("db");
    conn.execute(
        "INSERT INTO segments (start_ms, end_ms, layer, state) VALUES \
         (0, 5000, 'bg_watch', 'passive'), (1000, 3000, 'bg_audio', 'passive')",
        [],
    )
    .expect("insert");
    let range: RangeArg =
        serde_json::from_value(json!({"kind": "ms", "from_ms": 0, "to_ms": 4000})).expect("range");
    assert_eq!(
        serde_json::to_value(
            background_in(&conn, &TimeZone::system(), &range, None).expect("stats")
        )
        .expect("json"),
        json!({
            "range": {"from_ms": 0, "to_ms": 4000},
            "watch_ms": 4000,
            "audio_ms": 2000
        })
    );
}

#[test]
fn current_day_honours_day_start_hour() {
    let conn = tracker_store::open_in_memory().expect("db");
    let start = dec9_start();
    assert_eq!(
        current_day_in(&conn, &utc2(), start).expect("day"),
        "2026-12-09"
    );
    assert_eq!(
        current_day_in(&conn, &utc2(), start - 1).expect("day"),
        "2026-12-08"
    );
}

#[test]
fn strips_give_one_day_or_seven_with_typed_bars() {
    let conn = tracker_store::open_in_memory().expect("db");
    let start = dec9_start();
    let code = tracker_store::upsert_app(&conn, "code.exe", None, 0).expect("app");
    conn.execute_batch(&format!(
        "INSERT INTO segments (start_ms, end_ms, state, app_id, away_reason) VALUES \
         ({a}, {b}, 'active', {code}, NULL), \
         ({b}, {c}, 'afk', {code}, NULL), \
         ({c}, {d}, 'away', NULL, 'lock'), \
         ({d}, {e}, 'active', NULL, NULL);",
        a = start + HOUR,
        b = start + 2 * HOUR,
        c = start + 2 * HOUR + 10 * MIN,
        d = start + 3 * HOUR,
        e = start + 3 * HOUR + MIN,
        code = code.0,
    ))
    .expect("segments");

    let strips = strips_in(&conn, &utc2(), &day("2026-12-09"), None).expect("strips");
    assert_eq!(
        serde_json::to_value(&strips).expect("json"),
        json!({
            "range": {"from_ms": start, "to_ms": start + 24 * HOUR},
            "days": [{
                "day": "2026-12-09",
                "range": {"from_ms": start, "to_ms": start + 24 * HOUR},
                "bars": [
                    {"start_ms": start + HOUR, "end_ms": start + 2 * HOUR, "state": "active"},
                    {"start_ms": start + 2 * HOUR, "end_ms": start + 2 * HOUR + 10 * MIN, "state": "afk"},
                    {"start_ms": start + 2 * HOUR + 10 * MIN, "end_ms": start + 3 * HOUR, "state": "away"},
                    {"start_ms": start + 3 * HOUR, "end_ms": start + 3 * HOUR + MIN, "state": "desktop"}
                ]
            }]
        })
    );

    let week = strips_in(
        &conn,
        &utc2(),
        &RangeArg::Week {
            day: "2026-12-09".into(),
        },
        None,
    )
    .expect("week");
    let days: Vec<&str> = week.days.iter().map(|d| d.day.as_str()).collect();
    assert_eq!(
        days,
        [
            "2026-12-07",
            "2026-12-08",
            "2026-12-09",
            "2026-12-10",
            "2026-12-11",
            "2026-12-12",
            "2026-12-13"
        ]
    );
    assert_eq!(week.days[2].bars.len(), 4);
    assert!(
        week.days
            .iter()
            .filter(|d| d.day != "2026-12-09")
            .all(|d| d.bars.is_empty())
    );

    // An ms range clips the bars but keeps the full day range.
    let part = strips_in(
        &conn,
        &utc2(),
        &RangeArg::Ms {
            from_ms: start + 90 * MIN,
            to_ms: start + 2 * HOUR + 5 * MIN,
        },
        None,
    )
    .expect("ms");
    assert_eq!(part.days.len(), 1);
    assert_eq!(part.days[0].range.from_ms, start);
    assert_eq!(
        part.days[0]
            .bars
            .iter()
            .map(|b| (b.start_ms, b.end_ms))
            .collect::<Vec<_>>(),
        [
            (start + 90 * MIN, start + 2 * HOUR),
            (start + 2 * HOUR, start + 2 * HOUR + 5 * MIN)
        ]
    );

    let too_long = strips_in(
        &conn,
        &utc2(),
        &RangeArg::Ms {
            from_ms: start,
            to_ms: start + 40 * 24 * HOUR,
        },
        None,
    )
    .expect_err("too long");
    assert_eq!(too_long.code(), "invalid_argument");
}

#[test]
fn until_ms_cuts_the_queried_time_but_not_the_range() {
    let conn = tracker_store::open_in_memory().expect("db");
    let start = dec9_start();
    let code = tracker_store::upsert_app(&conn, "code.exe", None, 0).expect("app");
    conn.execute(
        "INSERT INTO segments (start_ms, end_ms, state, app_id) VALUES (?1, ?2, 'active', ?3)",
        rusqlite::params![start, start + HOUR, code.0],
    )
    .expect("segment");
    let until = Some(start + 20 * MIN);
    let s = summary_in(&conn, &utc2(), &day("2026-12-09"), until).expect("summary");
    assert_eq!(s.active_ms, 20 * MIN);
    assert_eq!(s.range.to_ms, start + 24 * HOUR, "the range stays whole");
    let b = blocks_in(&conn, &utc2(), &day("2026-12-09"), until).expect("blocks");
    assert_eq!(b.apps.used_ms, 20 * MIN);
    let top = top_in(&conn, &utc2(), &top_query("2026-12-09", until, 5)).expect("top");
    assert_eq!(top.entries[0].used_ms, 20 * MIN);
    let detail_query = DetailQuery {
        range: day("2026-12-09"),
        until_ms: until,
        block: Block::Apps,
        key: serde_json::from_value(json!({"type": "app", "id": code.0})).expect("key"),
        limit: 20,
    };
    let detail = detail_in(&conn, &utc2(), &detail_query).expect("detail");
    assert_eq!((detail.total, detail.entries[0].used_ms), (1, 20 * MIN));
    assert_eq!(detail.entries[0].title, None);
    let strips = strips_in(&conn, &utc2(), &day("2026-12-09"), until).expect("strips");
    assert_eq!(strips.days[0].bars[0].end_ms, start + 20 * MIN);
    assert_eq!(strips.days[0].range.to_ms, start + 24 * HOUR);
    // Before the range or after it: nothing, or everything.
    let none = summary_in(&conn, &utc2(), &day("2026-12-09"), Some(start - HOUR)).expect("s");
    assert_eq!(none.active_ms, 0);
    let all = summary_in(&conn, &utc2(), &day("2026-12-09"), Some(start + 48 * HOUR)).expect("s");
    assert_eq!(all.active_ms, HOUR);
}
