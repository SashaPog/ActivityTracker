//! An Alias rule that keeps the real names (task 7.12.11).

use tracker_base::model::{CountList, CountPart};

use super::*;
use crate::repo::counts::{Listed, add_listed};

/// Every name a screen can read: all of them are read from these tables.
fn readable(conn: &Connection) -> String {
    let sql = "SELECT coalesce(group_concat(n, '|'), '') FROM ( \
         SELECT exe_name AS n FROM apps UNION ALL SELECT text FROM titles \
         UNION ALL SELECT url FROM urls UNION ALL SELECT domain FROM sites)";
    conn.query_row(sql, [], |r| r.get(0)).expect("names")
}

fn alias_rule(conn: &mut Connection, match_type: MatchType, pattern: &str, keep: bool) -> RuleId {
    let mut rule = new_rule(match_type, pattern, Level::Alias);
    rule.alias = Some(alias_id(conn, "Reading").expect("alias"));
    rule.keep_name = Some(keep);
    add_rule(conn, &rule, 0).expect("add")
}

fn convert(conn: &mut Connection, id: RuleId) {
    change_past(conn, &PastChange::Convert(vec![id]), &Salt::default()).expect("convert");
}

/// Deletes the rule as the app does; returns the segments given back.
fn delete(conn: &mut Connection, id: RuleId) -> usize {
    let rules = privacy_rules(conn).expect("rules");
    let rule = rules.iter().find(|r| r.id == id).expect("rule").clone();
    delete_rule(conn, id).expect("delete");
    let restore = PastChange::Restore(Box::new(rule));
    change_past(conn, &restore, &Salt::default()).expect("restore")
}

fn titles(conn: &Connection) -> Vec<Option<String>> {
    shown(conn).into_iter().map(|r| r.1).collect()
}

#[test]
fn kept_names_are_read_by_no_screen_and_come_back_with_the_deletion() {
    let mut conn = history();
    let before = (titles(&conn), readable(&conn));
    let id = alias_rule(&mut conn, MatchType::Domain, "reddit.com", true);
    convert(&mut conn, id);
    let hidden = readable(&conn);
    assert!(
        !hidden.contains("reddit") && !hidden.contains("Cats"),
        "{hidden}"
    );
    assert_eq!(count(&conn, "kept_names"), 1);

    assert_eq!(delete(&mut conn, id), 1);
    assert_eq!(titles(&conn), before.0);
    for name in before.1.split('|') {
        assert!(readable(&conn).contains(name), "{name}");
    }
    assert_eq!(count(&conn, "kept_names"), 0);
}

#[test]
fn an_app_alias_gets_its_app_and_titles_back() {
    let mut conn = history();
    let before = shown(&conn);
    let id = alias_rule(&mut conn, MatchType::App, "game.exe", true);
    convert(&mut conn, id);
    assert!(!readable(&conn).contains("game.exe"));
    assert_eq!(delete(&mut conn, id), 1);
    assert_eq!(shown(&conn), before);
}

#[test]
fn without_keeping_nothing_comes_back() {
    let mut conn = history();
    let id = alias_rule(&mut conn, MatchType::Domain, "reddit.com", false);
    convert(&mut conn, id);
    assert_eq!(count(&conn, "kept_names"), 0);
    assert_eq!(delete(&mut conn, id), 0);
    assert!(!readable(&conn).contains("Cats"));
}

#[test]
fn reset_pin_forgets_the_kept_names() {
    let mut conn = history();
    let id = alias_rule(&mut conn, MatchType::Domain, "reddit.com", true);
    convert(&mut conn, id);
    change_past(&mut conn, &PastChange::Reset, &Salt::default()).expect("reset");
    assert_eq!(count(&conn, "kept_names"), 0);
}

#[test]
fn an_ignore_applied_to_the_past_drops_kept_names_too() {
    let mut conn = history();
    let alias = alias_rule(&mut conn, MatchType::Domain, "reddit.com", true);
    convert(&mut conn, alias);
    let ignore = new_rule(MatchType::Title, "Cats", Level::Ignore);
    let ignore = add_rule(&mut conn, &ignore, 0).expect("add");
    // A domain rule outranks a title rule: the alias still names it.
    convert(&mut conn, ignore);
    assert_eq!(count(&conn, "kept_names"), 1);
    delete_rule(&mut conn, alias).expect("delete");
    convert(&mut conn, ignore);
    assert_eq!(count(&conn, "kept_names"), 0);
}

#[test]
fn another_keeping_rule_takes_the_names_over() {
    let mut conn = history();
    let site = alias_rule(&mut conn, MatchType::Domain, "reddit.com", true);
    convert(&mut conn, site);
    let title = alias_rule(&mut conn, MatchType::Title, "Cats", true);
    assert_eq!(delete(&mut conn, site), 0, "still aliased");
    assert!(!readable(&conn).contains("Cats"));
    assert_eq!(delete(&mut conn, title), 1);
    assert!(readable(&conn).contains("Cats"));
}

#[test]
fn an_app_on_a_list_keeps_its_row_so_that_no_other_app_takes_its_place() {
    let mut conn = history();
    let game = Listed::App(upsert_app(&conn, "game.exe", None, 0).expect("app"));
    add_listed(&conn, CountPart::Background, CountList::Block, game).expect("list");
    let id = alias_rule(&mut conn, MatchType::App, "game.exe", true);
    convert(&mut conn, id);
    let other = Listed::App(upsert_app(&conn, "other.exe", None, 0).expect("app"));
    assert_ne!(
        other, game,
        "the id is not used again while a list names it"
    );
}
