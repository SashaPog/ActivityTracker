//! Classification, preview, save and undo on a database with recorded time.

use tracker_base::model::AppKind;
use tracker_store::repo::{ActivityKey, activity_id};

use super::*;
use crate::classify::{classify_new, stored_outcomes};
use crate::model::{MatchType, Productivity};
use crate::preview::preview;
use crate::{RuleDraft, recompute};

const WORK: CategoryId = CategoryId(1);
const PROG: CategoryId = CategoryId(2);
const LEARNING: CategoryId = CategoryId(5);
const GAMES: CategoryId = CategoryId(10);

/// An app with `ms` of used time under one title; returns its activity.
fn recorded(conn: &Connection, exe: &str, title: &str, ms: i64) -> i64 {
    let app = tracker_store::upsert_app(conn, exe, None, 0).expect("app");
    let title = tracker_store::upsert_title(conn, title).expect("title");
    let key = ActivityKey {
        app,
        site: None,
        url: None,
        title: Some(title),
    };
    let activity = activity_id(conn, key).expect("activity");
    let start: i64 = conn
        .query_row("SELECT ifnull(max(end_ms), 0) FROM segments", [], |r| {
            r.get(0)
        })
        .expect("end");
    conn.execute(
        "INSERT INTO segments (start_ms, end_ms, state, app_id, title_id, activity_id) \
         VALUES (?1, ?2, 'active', ?3, ?4, ?5)",
        params![start, start + ms, app.0, title.0, activity],
    )
    .expect("segment");
    activity
}

fn db() -> Connection {
    tracker_store::open_in_memory().expect("db")
}

fn category_of(conn: &Connection, activity: i64) -> Option<CategoryId> {
    stored_outcomes(conn).expect("read")[&activity].category
}

fn title_rule(pattern: &str, category: CategoryId) -> Change {
    Change::SaveRule(RuleDraft {
        id: None,
        match_type: MatchType::Title,
        pattern: pattern.into(),
        title_contains: None,
        category: Some(category),
        productivity: None,
        enabled: true,
    })
}

fn save_it(conn: &mut Connection, change: &Change) {
    save(conn, change, &QueryAllowlist::default(), 1).expect("saved");
}

#[test]
fn only_what_is_new_is_resolved_by_the_next_call() {
    let mut conn = db();
    let code = recorded(&conn, "code.exe", "main.rs", 10);
    assert_eq!(classify_new(&mut conn).expect("first"), 1);
    assert_eq!(category_of(&conn, code), Some(PROG));
    assert_eq!(classify_new(&mut conn).expect("nothing new"), 0);
    let other = recorded(&conn, "other.exe", "x", 10);
    assert_eq!(classify_new(&mut conn).expect("one more"), 1);
    assert_eq!(category_of(&conn, other), None);
}

#[test]
fn with_the_module_off_nothing_is_resolved_until_it_is_on_again() {
    let mut conn = db();
    let off = |conn: &Connection, on| {
        tracker_store::settings::MODULE_CATEGORIES
            .write(conn, on)
            .expect("switch");
    };
    off(&conn, false);
    let code = recorded(&conn, "code.exe", "main.rs", 10);
    crate::update(&mut conn).expect("off");
    crate::refresh(&mut conn).expect("off");
    assert!(stored_outcomes(&conn).expect("read").is_empty());
    off(&conn, true);
    crate::update(&mut conn).expect("on again");
    assert_eq!(category_of(&conn, code), Some(PROG));
}

#[test]
fn a_kind_the_user_changed_counts_after_recompute() {
    let mut conn = db();
    let doom = recorded(&conn, "doom.exe", "Doom", 10);
    classify_new(&mut conn).expect("classify");
    assert_eq!(category_of(&conn, doom), None);
    let app = tracker_store::upsert_app(&conn, "doom.exe", None, 0).expect("app");
    tracker_store::set_app_kind(&conn, app, Some(AppKind::Game)).expect("kind");
    assert_eq!(recompute(&mut conn).expect("again"), 1);
    assert_eq!(category_of(&conn, doom), Some(GAMES));
}

#[test]
fn the_preview_says_what_saving_then_does_and_undo_takes_it_back() {
    let mut conn = db();
    let jira = recorded(&conn, "app.exe", "Jira board", 60);
    recorded(&conn, "app.exe", "Mail", 30);
    classify_new(&mut conn).expect("classify");
    let change = title_rule("jira", WORK);
    let allow = QueryAllowlist::default();

    let found = preview(&conn, &change, &allow).expect("preview");
    assert_eq!((found.activities, found.covers_ms), (1, 60));
    let moves: Vec<_> = found
        .moves
        .iter()
        .map(|m| (m.from.0, m.to.0, m.ms))
        .collect();
    assert_eq!(moves, [(None, Some(WORK), 60)]);
    assert_eq!(category_of(&conn, jira), None, "nothing written");
    assert_eq!(undo_steps(&conn).expect("steps"), 0);

    save_it(&mut conn, &change);
    assert_eq!(category_of(&conn, jira), Some(WORK));
    assert!(undo(&mut conn).expect("undo"));
    assert_eq!(category_of(&conn, jira), None);
    assert!(!undo(&mut conn).expect("no more"));
}

#[test]
fn the_next_undo_says_which_rules_go_come_back_or_change() {
    let mut conn = db();
    assert_eq!(next_undo(&conn).expect("none"), None);
    save_it(&mut conn, &title_rule("jira", WORK));
    let added = next_undo(&conn).expect("read").expect("a step");
    assert_eq!(added.removes.len(), 1);
    assert_eq!(added.removes[0].pattern, "jira");
    assert!(added.restores.is_empty() && added.reverts.is_empty());

    let id = added.removes[0].id;
    save_it(&mut conn, &Change::DeleteRule(id));
    let deleted = next_undo(&conn).expect("read").expect("a step");
    assert_eq!(
        deleted.restores.iter().map(|r| r.id).collect::<Vec<_>>(),
        [id]
    );
    assert!(deleted.removes.is_empty());
}

#[test]
fn a_rule_that_loses_to_another_category_is_a_conflict() {
    let mut conn = db();
    recorded(&conn, "code.exe", "Jira board", 60);
    save_it(&mut conn, &title_rule("jira", WORK));
    let found = crate::conflicts(&conn).expect("conflicts");
    let code = Tree::load(&conn).expect("tree").rules[0].id;
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].0, code, "the app rule loses to the title rule");
}

#[test]
fn a_rule_that_loses_to_several_rules_names_them_all() {
    let mut conn = db();
    recorded(&conn, "code.exe", "Jira board", 60);
    recorded(&conn, "code.exe", "Course notes", 60);
    save_it(&mut conn, &title_rule("jira", WORK));
    save_it(&mut conn, &title_rule("course", LEARNING));
    let tree = Tree::load(&conn).expect("tree");
    let app = tree.rules[0].id;
    let found = crate::conflicts(&conn).expect("conflicts");
    let beaten_by: Vec<_> = found.iter().filter(|(l, _)| *l == app).collect();
    assert_eq!(beaten_by.len(), 2, "{found:?}");
}

#[test]
fn undo_keeps_the_last_twenty_rule_sets() {
    let mut conn = db();
    for i in 0..25 {
        save_it(&mut conn, &title_rule(&format!("word{i}"), WORK));
    }
    assert_eq!(undo_steps(&conn).expect("steps"), UNDO_KEPT);
}

#[test]
fn deleting_a_category_moves_its_time_and_aliases_and_ends_undo() {
    let mut conn = db();
    let jira = recorded(&conn, "app.exe", "Jira", 60);
    save_it(&mut conn, &title_rule("jira", LEARNING));
    conn.execute_batch(
        "INSERT INTO aliases (id, name, category_id) VALUES (1, 'Reading', 5); \
         INSERT INTO segments (start_ms, end_ms, state, alias_id) VALUES (1000, 1040, 'active', 1);",
    )
    .expect("alias time");
    let change = Change::DeleteCategory {
        id: LEARNING,
        to: Some(WORK),
    };
    let found = preview(&conn, &change, &QueryAllowlist::default()).expect("preview");
    let total: i64 = found.moves.iter().map(|m| m.ms).sum();
    assert_eq!(total, 100, "the activity and the alias");

    save_it(&mut conn, &change);
    assert_eq!(category_of(&conn, jira), Some(WORK));
    let alias: Option<i64> = conn
        .query_row("SELECT category_id FROM aliases", [], |r| r.get(0))
        .expect("alias");
    assert_eq!(alias, Some(1));
    assert_eq!(undo_steps(&conn).expect("steps"), 0);
}

#[test]
fn a_changed_default_moves_the_productivity_of_its_time() {
    let mut conn = db();
    let code = recorded(&conn, "code.exe", "main.rs", 10);
    classify_new(&mut conn).expect("classify");
    let change = Change::EditCategory {
        id: PROG,
        name: "Programming".into(),
        color: "#000000".into(),
        productivity: Productivity::Neutral,
    };
    save_it(&mut conn, &change);
    let stored = stored_outcomes(&conn).expect("read")[&code];
    assert_eq!(stored.productivity, Productivity::Neutral);
}

/// SPEC §5.3.3: 50,000 activities against 200 rules under 1 s, each write
/// transaction under 50 ms. Run in release, on the owner's PC:
/// `cargo test --release -p tracker-categories -- --ignored --nocapture`.
#[test]
#[ignore = "a measurement, not a check"]
fn recompute_time_of_a_large_history() {
    use std::time::Instant;
    let dir = std::env::temp_dir().join(format!("tracker-categories-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("mkdir");
    let mut conn = tracker_store::open(&dir.join("tracker.db")).expect("db");
    let tx = conn.transaction().expect("tx");
    for i in 0..50_000 {
        recorded(
            &tx,
            &format!("app{}.exe", i % 300),
            &format!("Document {i}"),
            10,
        );
    }
    tx.commit().expect("commit");
    for i in 0..188 {
        let tree = Tree::load(&conn).expect("tree");
        let mut after = tree;
        after
            .apply(
                &title_rule(&format!("word{i}"), WORK),
                &QueryAllowlist::default(),
            )
            .expect("rule");
        write_rules(&conn, &after.rules).expect("rules");
    }
    let start = Instant::now();
    classify_new(&mut conn).expect("classify");
    println!("first classification of 50,000: {:?}", start.elapsed());
    let start = Instant::now();
    save_it(&mut conn, &title_rule("document", WORK));
    println!("save that moves all of them: {:?}", start.elapsed());
    let start = Instant::now();
    preview(
        &conn,
        &title_rule("document 1", PROG),
        &QueryAllowlist::default(),
    )
    .expect("preview");
    println!("preview: {:?}", start.elapsed());
    let start = Instant::now();
    classify_new(&mut conn).expect("nothing new");
    println!("check with nothing new: {:?}", start.elapsed());
    drop(conn);
    std::fs::remove_dir_all(&dir).expect("cleanup");
}
