use tracker_base::model::{Layer, SampleKey, Segment, State};

use super::super::{count, insert_segment, upsert_app, upsert_site, upsert_title, upsert_url};
use super::*;
use crate::open_in_memory;
use crate::salt::{self, Salt};

/// A second of `exe` with a title and, if given, a page.
fn record(conn: &Connection, at: i64, exe: &str, title: &str, page: Option<(&str, &str)>) {
    let app = upsert_app(conn, exe, None, 0).expect("app");
    let title = upsert_title(conn, title).expect("title");
    let page = page.map(|(site, url)| {
        let site = upsert_site(conn, site).expect("site");
        (site, upsert_url(conn, site, url).expect("url"))
    });
    let key = SampleKey {
        layer: Layer::Main,
        state: State::Active,
        app_id: Some(app),
        title_id: Some(title),
        url_id: page.map(|p| p.1),
        site_id: page.map(|p| p.0),
        alias_id: None,
        addr_hash: None,
        private: false,
        away_reason: None,
    };
    let seg = Segment::new(at * 1000, at * 1000 + 1000, key).expect("segment");
    insert_segment(conn, &seg).expect("insert");
}

/// Reddit in Chrome, and two other things.
fn history() -> Connection {
    let conn = open_in_memory().expect("open");
    record(
        &conn,
        0,
        "chrome.exe",
        "Cats",
        Some(("reddit.com", "https://reddit.com/r/cats")),
    );
    record(
        &conn,
        1,
        "chrome.exe",
        "Docs",
        Some(("docs.rs", "https://docs.rs/")),
    );
    record(&conn, 2, "game.exe", "Secret Game", None);
    conn
}

fn new_rule(match_type: MatchType, pattern: &str, level: Level) -> NewRule {
    NewRule {
        match_type,
        pattern: pattern.into(),
        level,
        alias: None,
        record_duration: false,
    }
}

/// The exe and title of each segment in time order, and whether it is hidden.
fn shown(conn: &Connection) -> Vec<(Option<String>, Option<String>, bool)> {
    conn.prepare(
        "SELECT a.exe_name, t.text, h.activity_id IS NOT NULL FROM segments s \
         LEFT JOIN apps a ON a.id = s.app_id LEFT JOIN titles t ON t.id = s.title_id \
         LEFT JOIN hidden_activities h ON h.activity_id = s.activity_id ORDER BY s.start_ms",
    )
    .and_then(|mut q| {
        q.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
            .collect()
    })
    .expect("rows")
}

#[test]
fn a_hidden_rule_covers_the_past_until_it_is_removed() {
    let mut conn = history();
    let rule = new_rule(MatchType::Domain, "reddit.com", Level::Hidden);
    let id = add_rule(&mut conn, &rule, 0).expect("add");
    let hidden = |conn: &Connection| -> Vec<bool> { shown(conn).iter().map(|r| r.2).collect() };
    assert_eq!(hidden(&conn), [true, false, false]);
    assert_eq!(privacy_rules(&conn).expect("rules").iter().count(), 1);

    delete_rule(&mut conn, id).expect("delete");
    assert_eq!(hidden(&conn), [false, false, false]);
}

#[test]
fn an_outranking_rule_does_not_uncover_what_a_hidden_rule_hides() {
    let mut conn = history();
    add_rule(
        &mut conn,
        &new_rule(MatchType::Domain, "reddit.com", Level::Hidden),
        0,
    )
    .expect("add");
    let url = new_rule(MatchType::Url, "https://reddit.com/r/cats", Level::Ignore);
    add_rule(&mut conn, &url, 0).expect("add");
    assert!(shown(&conn)[0].2);
}

#[test]
fn converting_keeps_the_time_and_removes_the_names() {
    let mut conn = history();
    let reading = alias_id(&conn, "Reading").expect("alias");
    let mut alias = new_rule(MatchType::Domain, "reddit.com", Level::Alias);
    alias.alias = Some(reading);
    let alias = add_rule(&mut conn, &alias, 0).expect("add");
    let ignore = new_rule(MatchType::App, "game.exe", Level::Ignore);
    let ignore = add_rule(&mut conn, &ignore, 0).expect("add");
    let total = |conn: &Connection| -> i64 {
        conn.query_row("SELECT sum(end_ms - start_ms) FROM segments", [], |r| {
            r.get(0)
        })
        .expect("total")
    };
    let before = total(&conn);

    let salt = Salt::default();
    assert_eq!(
        change_past(
            &mut conn,
            &PastChange::Convert([alias, ignore].to_vec()),
            &salt
        )
        .expect("convert"),
        2
    );

    assert_eq!(total(&conn), before);
    let some = |s: &str| Some(s.to_owned());
    assert_eq!(
        shown(&conn),
        [
            (some("chrome.exe"), None, false),
            (some("chrome.exe"), some("Docs"), false),
            (None, None, false),
        ]
    );
    let converted: Vec<(Option<i64>, Option<String>, bool)> = conn
        .prepare("SELECT alias_id, addr_hash, private FROM segments ORDER BY start_ms")
        .and_then(|mut q| {
            q.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
                .collect()
        })
        .expect("rows");
    let hash = salt::hex(&salt.digest("reddit.com"));
    assert_eq!(converted[0], (Some(reading.0), Some(hash), false));
    assert_eq!(converted[2], (None, None, true));
    // Nothing left to search: titles, pages, sites and the ignored app.
    for (table, rows) in [("titles", 1), ("urls", 1), ("sites", 1), ("apps", 1)] {
        assert_eq!(count(&conn, table), rows, "{table}");
    }
    assert_eq!(
        change_past(
            &mut conn,
            &PastChange::Convert([alias, ignore].to_vec()),
            &salt
        )
        .expect("again"),
        0
    );
}

#[test]
fn a_mark_of_a_removed_rule_is_not_made() {
    let conn = history();
    let app = upsert_app(&conn, "game.exe", None, 0).expect("app");
    let key = ActivityKey {
        app,
        site: None,
        url: None,
        title: None,
    };
    mark_hidden(&conn, key, RuleId(99)).expect("mark");
    assert_eq!(count(&conn, "hidden_activities"), 0);
}

#[test]
fn a_reset_removes_every_rule_and_keeps_hidden_time_under_its_cover() {
    let mut conn = history();
    let journal = alias_id(&conn, "Journal").expect("alias");
    let mut covered = new_rule(MatchType::Domain, "reddit.com", Level::Hidden);
    covered.alias = Some(journal);
    add_rule(&mut conn, &covered, 0).expect("add");
    add_rule(
        &mut conn,
        &new_rule(MatchType::App, "game.exe", Level::Hidden),
        0,
    )
    .expect("add");
    crate::pin::set_pin(&conn, "1234").expect("pin");

    assert_eq!(
        change_past(&mut conn, &PastChange::Reset, &Salt::default()).expect("reset"),
        2
    );

    assert!(!crate::pin::has_pin(&conn).expect("has"));
    assert!(privacy_rules(&conn).expect("rules").is_empty());
    assert_eq!(aliases(&conn).expect("aliases").len(), 1, "the list stays");
    let some = |s: &str| Some(s.to_owned());
    assert_eq!(
        shown(&conn),
        [
            (some("chrome.exe"), None, false),
            (some("chrome.exe"), some("Docs"), false),
            (None, None, false),
        ]
    );
    let kept: Vec<(Option<i64>, bool)> = conn
        .prepare("SELECT alias_id, private FROM segments ORDER BY start_ms")
        .and_then(|mut q| q.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect())
        .expect("rows");
    assert_eq!(
        kept,
        [(Some(journal.0), false), (None, false), (None, true)]
    );
    assert_eq!(count(&conn, "titles"), 1);
}

#[test]
fn a_typed_rule_is_checked_and_stored_in_the_form_it_is_matched_in() {
    let mut conn = history();
    let input = |match_type, pattern: &str, level, alias: Option<&str>| RuleInput {
        match_type,
        pattern: pattern.into(),
        level,
        alias: alias.map(str::to_owned),
        record_duration: true,
    };
    let ok = input(
        MatchType::Domain,
        "https://www.Reddit.com/r",
        Level::Alias,
        Some(" Reading "),
    );
    let rule = checked_rule(&conn, &ok, None).expect("checked");
    assert_eq!(rule.pattern, "reddit.com");
    assert!(!rule.record_duration, "only of an ignore rule");
    assert_eq!(aliases(&conn).expect("aliases")[0].1, "Reading");
    let id = add_rule(&mut conn, &rule, 0).expect("add");
    // The same thing twice, unless it is the rule being edited.
    assert!(checked_rule(&conn, &ok, None).is_err());
    assert!(checked_rule(&conn, &ok, Some(id)).is_ok());
    for bad in [
        input(MatchType::Domain, "reddit", Level::Ignore, None),
        input(MatchType::App, "a.exe", Level::Alias, None),
        input(MatchType::App, "a.exe", Level::Alias, Some("  ")),
    ] {
        assert!(checked_rule(&conn, &bad, None).is_err(), "{bad:?}");
    }
    let hidden = input(MatchType::App, "a.exe", Level::Hidden, Some(""));
    assert_eq!(checked_rule(&conn, &hidden, None).expect("ok").alias, None);

    let winners = test_rules(&conn, "reddit.com/r/cats").expect("test");
    assert_eq!(winners.iter().map(|r| r.id).collect::<Vec<_>>(), [id]);
    assert!(test_rules(&conn, "docs.rs").expect("test").is_empty());
}

#[test]
fn the_search_and_the_cover_count_show_no_hidden_name_unless_revealed() {
    let mut conn = history();
    let found = |conn: &Connection, text: &str| -> Vec<String> {
        let found = search_history(conn, text).expect("search");
        found.into_iter().map(|f| f.pattern).collect()
    };
    assert_eq!(
        found(&conn, "reddit"),
        ["reddit.com", "https://reddit.com/r/cats"]
    );
    assert_eq!(found(&conn, "GAME"), ["game.exe"]);
    assert_eq!(
        covered_ms(&conn, MatchType::Domain, "reddit.com").expect("ms"),
        1000
    );
    assert_eq!(
        covered_ms(&conn, MatchType::Title, "secret").expect("ms"),
        1000
    );
    assert_eq!(
        covered_ms(&conn, MatchType::Domain, "not a site").expect("ms"),
        0
    );

    let rule = new_rule(MatchType::Domain, "reddit.com", Level::Hidden);
    add_rule(&mut conn, &rule, 0).expect("add");
    assert!(found(&conn, "reddit").is_empty());
    assert_eq!(
        covered_ms(&conn, MatchType::Domain, "reddit.com").expect("ms"),
        0
    );
    let _revealed = crate::cover::reveal();
    assert_eq!(found(&conn, "reddit").len(), 2);
}

#[test]
fn an_alias_in_use_stays() {
    let mut conn = history();
    let reading = alias_id(&conn, "Reading").expect("alias");
    let other = alias_id(&conn, "Other").expect("alias");
    let mut rule = new_rule(MatchType::App, "game.exe", Level::Alias);
    rule.alias = Some(reading);
    add_rule(&mut conn, &rule, 0).expect("add");
    assert!(delete_alias(&conn, reading).is_err());
    assert!(rename_alias(&conn, reading, "Other").is_err());
    rename_alias(&conn, reading, "Books").expect("rename");
    delete_alias(&conn, other).expect("delete");
    assert_eq!(
        aliases(&conn).expect("aliases"),
        [(reading, "Books".to_owned())]
    );
}

/// The site, and whether alias and title are gone, of the first segment.
fn first(conn: &Connection) -> (Option<String>, bool, bool) {
    conn.query_row(
        "SELECT s.domain, g.alias_id IS NULL, g.title_id IS NULL FROM segments g \
         LEFT JOIN sites s ON s.id = g.site_id ORDER BY g.start_ms LIMIT 1",
        [],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )
    .expect("row")
}

#[test]
fn a_deleted_alias_rule_can_give_the_past_back_to_its_site() {
    let mut conn = history();
    conn.execute(
        "UPDATE sites SET domain = 'old.reddit.com' WHERE domain = 'reddit.com'",
        [],
    )
    .expect("subdomain");
    let salt = Salt::default();
    let mut rule = new_rule(MatchType::Domain, "*.reddit.com", Level::Alias);
    rule.alias = Some(alias_id(&conn, "Reading").expect("alias"));
    let id = add_rule(&mut conn, &rule, 0).expect("add");
    change_past(&mut conn, &PastChange::Convert(vec![id]), &salt).expect("convert");
    assert_eq!(count(&conn, "sites"), 1, "reddit is gone");
    let stored = Box::new(Rule {
        id,
        match_type: MatchType::Domain,
        pattern: "*.reddit.com".into(),
        level: Level::Alias,
        alias: rule.alias,
        record_duration: false,
    });
    let restore = PastChange::Restore(stored);
    // Still named by the rule: nothing comes back.
    assert_eq!(change_past(&mut conn, &restore, &salt).expect("kept"), 0);
    delete_rule(&mut conn, id).expect("delete");
    assert_eq!(change_past(&mut conn, &restore, &salt).expect("back"), 1);
    assert_eq!(first(&conn), (Some("reddit.com".into()), true, true));
}
