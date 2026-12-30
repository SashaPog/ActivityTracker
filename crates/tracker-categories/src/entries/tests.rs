use super::*;
use crate::{classify_new, shares};

const ALL: TimeRange = TimeRange {
    from_ms: 0,
    to_ms: 10_000,
};

/// code.exe under two titles, two pages of one site in chrome.exe, alias
/// time.
fn db() -> Connection {
    let mut conn = tracker_store::open_in_memory().expect("db");
    conn.execute_batch(
        "INSERT INTO apps (id, exe_name, display_name, kind, first_seen_ms) VALUES \
           (1, 'code.exe', 'Editor', 'app', 0), (2, 'chrome.exe', NULL, 'browser', 0); \
         INSERT INTO sites (id, domain) VALUES (1, 'youtube.com'); \
         INSERT INTO urls (id, site_id, url) VALUES \
           (1, 1, 'https://youtube.com/watch?v=a'), (2, 1, 'https://youtube.com/watch?v=b'); \
         INSERT INTO titles (id, text) VALUES (1, 'main.rs'), (2, 'Lecture'), (3, 'lib.rs'); \
         INSERT INTO activities (id, app_id, site_id, url_id, title_id) VALUES \
           (1, 1, NULL, NULL, 1), (2, 1, NULL, NULL, 3), (3, 2, 1, 1, 2), (4, 2, 1, 2, NULL); \
         INSERT INTO aliases (id, name, category_id) VALUES (1, 'Reading', 5); \
         INSERT INTO segments (start_ms, end_ms, state, app_id, title_id, url_id, site_id, \
                               activity_id, alias_id) VALUES \
           (0, 60, 'active', 1, 1, NULL, NULL, 1, NULL), \
           (60, 70, 'afk', 1, 3, NULL, NULL, 2, NULL), \
           (70, 100, 'passive', 2, 2, 1, 1, 3, NULL), \
           (100, 105, 'active', 2, NULL, 2, 1, 4, NULL), \
           (105, 125, 'active', NULL, NULL, NULL, NULL, NULL, 1);",
    )
    .expect("fixture");
    classify_new(&mut conn).expect("classify");
    conn
}

#[test]
fn each_app_and_site_has_its_pages_and_the_rule_that_put_it_there() {
    let conn = db();
    let got = entries(&conn, ALL).expect("entries");
    let names: Vec<_> = got.iter().map(|e| (e.name.as_str(), e.ms)).collect();
    assert_eq!(
        names,
        [("Editor", 70), ("youtube.com", 35), ("Reading", 20)]
    );
    let [editor, site, alias] = got.as_slice() else {
        panic!("three entries");
    };
    assert_eq!((editor.value.as_str(), editor.rules.len()), ("code.exe", 1));
    let titles: Vec<_> = editor.pages.iter().map(|p| p.title.as_str()).collect();
    assert_eq!(titles, ["main.rs", "lib.rs"]);
    assert_eq!((site.kind, site.pages.len()), (EntryKind::Site, 2));
    assert_eq!((alias.kind, alias.rules.len()), (EntryKind::Alias, 0));
    assert_eq!(alias.category, Some(CategoryId(5)));
    // The entries of a category add up to its time (7.2.4).
    for time in shares(&conn, ALL).expect("shares").categories {
        let own: i64 = got
            .iter()
            .filter(|e| e.category == Some(time.id))
            .map(|e| e.ms)
            .sum();
        assert_eq!(own, time.own_ms);
    }
}

#[test]
fn an_app_of_the_kind_game_says_so() {
    let conn = db();
    conn.execute("UPDATE apps SET kind = 'game' WHERE id = 1", [])
        .expect("kind");
    let got = entries(&conn, ALL).expect("entries");
    let games: Vec<_> = got.iter().filter(|e| e.game).map(|e| &e.name).collect();
    assert_eq!(games, ["Editor"]);
}

#[test]
fn the_search_finds_by_name_address_or_title_and_no_hidden_name() {
    let conn = db();
    let found = |text: &str| -> Vec<String> {
        let hits = search(&conn, text, 8).expect("search");
        hits.into_iter().map(|h| h.entry.value).collect()
    };
    assert_eq!(found("edit"), ["code.exe"]);
    assert_eq!(found("lecture"), ["youtube.com"]);
    assert_eq!(found("v=b"), ["youtube.com"]);
    assert!(found(" ").is_empty() && found("reading").is_empty());
    conn.execute_batch(
        "INSERT INTO privacy_rules (id, match_type, pattern, level, created_ms) \
             VALUES (1, 'app', 'code.exe', 'hidden', 0); \
         INSERT INTO hidden_activities (activity_id, rule_id) VALUES (1, 1), (2, 1);",
    )
    .expect("hidden");
    assert!(found("edit").is_empty() && found("main.rs").is_empty());
}

#[test]
fn the_search_puts_a_name_before_a_longer_time_under_such_a_title() {
    let conn = db();
    conn.execute("UPDATE titles SET text = 'youtube.md' WHERE id = 3", [])
        .expect("title");
    let hits = search(&conn, "youtube", 8).expect("search");
    let names: Vec<_> = hits
        .iter()
        .map(|h| (h.entry.name.as_str(), h.entry.ms, h.found_in.as_deref()))
        .collect();
    assert_eq!(
        names,
        [
            ("youtube.com", 35, None),
            ("Editor", 70, Some("youtube.md"))
        ]
    );
    let titles: Vec<_> = hits[1]
        .entry
        .pages
        .iter()
        .map(|p| p.title.as_str())
        .collect();
    assert_eq!(titles, ["youtube.md", "main.rs"]);
    let first = search(&conn, "youtube", 1).expect("search");
    assert_eq!(first[0].entry.name, "youtube.com");
    let by_address = search(&conn, "v=b", 8).expect("search");
    let address = Some("https://youtube.com/watch?v=b");
    assert_eq!(by_address[0].found_in.as_deref(), address);
}

#[test]
fn the_entries_of_a_level_add_up_to_its_time() {
    let conn = db();
    let got = entries(&conn, ALL).expect("entries");
    for (level, &ms) in shares(&conn, ALL)
        .expect("shares")
        .levels
        .iter()
        .enumerate()
    {
        assert_eq!(got.iter().map(|e| e.level_ms[level]).sum::<i64>(), ms);
    }
}
