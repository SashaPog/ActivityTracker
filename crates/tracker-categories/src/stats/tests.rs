use tracker_base::web::url::QueryAllowlist;

use super::*;
use crate::{Change, classify_new, save};

const WORK: CategoryId = CategoryId(1);
const PROG: CategoryId = CategoryId(2);
const LEARNING: CategoryId = CategoryId(5);

/// Recorded time: code (Programming) 100, an unknown app 40, alias time of
/// Learning 30 and of no category 5, private time 20, away 1000, desktop
/// 1000, music behind the code 500.
fn db() -> Connection {
    let mut conn = tracker_store::open_in_memory().expect("db");
    conn.execute_batch(
        "INSERT INTO apps (id, exe_name, first_seen_ms) VALUES (1, 'code.exe', 0), (2, 'x.exe', 0); \
         INSERT INTO activities (id, app_id) VALUES (1, 1), (2, 2); \
         INSERT INTO aliases (id, name, category_id) VALUES (1, 'Reading', 5), (2, 'Other', NULL); \
         INSERT INTO segments (start_ms, end_ms, layer, state, app_id, activity_id, alias_id, \
                               private, away_reason) VALUES \
           (0, 100, 'main', 'active', 1, 1, NULL, 0, NULL), \
           (100, 140, 'main', 'afk', 2, 2, NULL, 0, NULL), \
           (140, 170, 'main', 'passive', NULL, NULL, 1, 0, NULL), \
           (170, 175, 'main', 'active', NULL, NULL, 2, 0, NULL), \
           (175, 195, 'main', 'active', NULL, NULL, NULL, 1, NULL), \
           (200, 1200, 'main', 'away', NULL, NULL, NULL, 0, 'lock'), \
           (1200, 2200, 'main', 'active', NULL, NULL, NULL, 0, NULL), \
           (0, 500, 'bg_audio', 'passive', 2, 2, NULL, 0, NULL);",
    )
    .expect("fixture");
    classify_new(&mut conn).expect("classify");
    conn
}

const ALL: TimeRange = TimeRange {
    from_ms: 0,
    to_ms: 10_000,
};

fn time(shares: &Shares, id: CategoryId) -> (i64, i64) {
    let found = shares.categories.iter().find(|c| c.id == id);
    found.map_or((0, 0), |c| (c.own_ms, c.total_ms))
}

#[test]
fn used_time_of_the_main_layer_adds_up_over_categories_and_levels() {
    let got = shares(&db(), ALL).expect("shares");
    assert_eq!(got.total_ms, 195);
    assert_eq!(time(&got, WORK), (0, 100), "with its child");
    assert_eq!(time(&got, PROG), (100, 100));
    assert_eq!(time(&got, LEARNING), (30, 30), "alias time");
    assert_eq!(got.uncategorized_ms, 45, "an app and an alias without one");
    assert_eq!(got.private_ms, 20);
    // Focus work: code. Other work: Learning. Neutral: what has no category.
    assert_eq!(got.levels, [100, 30, 45, 0, 0]);
    assert_eq!(
        got.levels.iter().sum::<i64>() + got.private_ms,
        got.total_ms
    );
}

#[test]
fn a_range_cuts_the_time_to_itself() {
    let cut = TimeRange {
        from_ms: 50,
        to_ms: 120,
    };
    let got = shares(&db(), cut).expect("shares");
    assert_eq!((got.total_ms, time(&got, PROG).1), (70, 50));
}

#[test]
fn the_time_of_a_deleted_category_goes_where_it_was_sent() {
    let mut conn = db();
    let change = Change::DeleteCategory {
        id: PROG,
        to: Some(LEARNING),
    };
    save(&mut conn, &change, &QueryAllowlist::default(), 1).expect("deleted");
    let got = shares(&conn, ALL).expect("shares");
    assert_eq!(time(&got, LEARNING), (130, 130));
    assert_eq!(time(&got, WORK), (0, 0));
}

/// A Hidden activity keeps its category, with and without the PIN.
#[test]
fn hidden_time_keeps_its_category() {
    let conn = db();
    conn.execute_batch(
        "INSERT INTO privacy_rules (id, match_type, pattern, level, created_ms) \
             VALUES (1, 'app', 'code.exe', 'hidden', 0); \
         INSERT INTO hidden_activities (activity_id, rule_id) VALUES (1, 1);",
    )
    .expect("hidden");
    let got = shares(&conn, ALL).expect("shares");
    assert_eq!((time(&got, PROG).1, got.private_ms), (100, 20));
}

#[test]
fn the_top_rows_keep_the_largest_and_name_no_app() {
    let conn = db();
    let all = shares(&conn, ALL).expect("shares");
    let tree = Tree::load(&conn).expect("tree").categories;
    let rows = top(&all, &tree, 3);
    // Work (with code), Uncategorized (the unknown app and the alias without
    // a category), Learning (the alias time).
    assert_eq!(
        rows.iter()
            .map(|r| (r.name.as_str(), r.ms))
            .collect::<Vec<_>>(),
        [("Work", 100), ("Uncategorized", 45), ("Learning", 30)]
    );
    assert_eq!(rows.first().map(|r| r.share), Some(51));
    let every = top(&all, &tree, 10);
    assert!(every.iter().any(|r| r.name == "Private time" && r.ms == 20));
    for r in &every {
        assert!(!["Reading", "Other", "code.exe", "x.exe"].contains(&r.name.as_str()));
    }
}

#[test]
fn an_empty_day_has_no_top_rows() {
    let conn = db();
    let none = TimeRange {
        from_ms: 100_000,
        to_ms: 200_000,
    };
    let empty = shares(&conn, none).expect("shares");
    assert_eq!(
        top(&empty, &Tree::load(&conn).expect("tree").categories, 3),
        []
    );
}

#[test]
fn one_read_gives_each_day_what_it_would_alone() {
    let conn = db();
    let day = |from_ms, to_ms| TimeRange { from_ms, to_ms };
    // Borders inside a piece, at its edge and a day with nothing.
    let days = [
        day(0, 50),
        day(50, 140),
        day(140, 3_000),
        day(3_000, 10_000),
    ];
    let (whole, each) = shares_by_day(&conn, ALL, &days).expect("shares");
    assert_eq!(whole, shares(&conn, ALL).expect("whole"));
    let alone: Vec<_> = days
        .iter()
        .map(|d| shares(&conn, *d).expect("day"))
        .collect();
    assert_eq!(each, alone);
}
