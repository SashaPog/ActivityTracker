//! Privacy rules in use (task 6.3): what reaches the database, on every
//! layer.

use tracker_base::model::{AudioSource, SideWindow};
use tracker_base::privacy::{Level, MatchType};
use tracker_store::repo::NewRule;

use super::*;
use crate::collector::{PastChange, change_past};

impl Harness {
    /// Adds a rule and tells the collector, as the app does.
    fn add_rule(&mut self, match_type: MatchType, pattern: &str, level: Level) -> RuleId {
        let conn = &mut self.collector.journal.store;
        let alias =
            (level == Level::Alias).then(|| repo::alias_id(conn, "Reading").expect("alias"));
        let rule = NewRule {
            match_type,
            pattern: pattern.into(),
            level,
            alias,
            record_duration: false,
            keep_name: None,
        };
        let id = repo::add_rule(conn, &rule, T0).expect("rule");
        self.reconfigure();
        id
    }

    /// Every name stored anywhere, joined.
    fn stored_names(&mut self) -> String {
        self.collector.flush().expect("flush");
        let sql = "SELECT coalesce(group_concat(n, '|'), '') FROM ( \
             SELECT exe_name AS n FROM apps UNION ALL SELECT text FROM titles \
             UNION ALL SELECT url FROM urls UNION ALL SELECT domain FROM sites)";
        let conn = self.collector.store();
        conn.query_row(sql, [], |r| r.get(0)).expect("names")
    }

    fn count(&mut self, sql: &str) -> i64 {
        self.collector.flush().expect("flush");
        let conn = self.collector.store();
        conn.query_row(sql, [], |r| r.get(0)).expect("count")
    }
}

/// `exe` is heard from a window titled `title` on another monitor.
fn heard(exe: &str, title: &str) -> std::sync::Arc<[AudioSource]> {
    [AudioSource {
        exe_name: exe.into(),
        exe_path: format!(r"C:\Apps\{exe}"),
        description: None,
        focused: false,
        windows: vec![SideWindow {
            hwnd: 2,
            monitor: 2,
            area: 100,
            title: title.into(),
        }],
    }]
    .into()
}

/// An app and a site are used in front and beside, then idle.
fn use_both(h: &mut Harness) {
    let editor = window("code.exe", "main.rs");
    let diary = window("diary.exe", "Dear diary");
    let chrome = window("chrome.exe", "Cats - Reddit - Google Chrome");
    h.hello();
    h.tab("https://reddit.com/r/cats", "Cats - Reddit");
    h.audio = true;
    h.ticks(5, Some(&editor), true);
    h.others = heard("diary.exe", "Dear diary");
    h.ticks(5, Some(&chrome), true);
    h.ticks(5, Some(&editor), true);
    h.others = std::sync::Arc::default();
    h.ticks(5, Some(&diary), true);
    h.ticks(100, Some(&diary), false);
    h.ticks(5, Some(&editor), true);
}

#[test]
fn no_name_of_an_ignored_or_aliased_thing_reaches_the_database() {
    for level in [Level::Ignore, Level::Alias] {
        let mut h = Harness::with_modules();
        h.add_rule(MatchType::App, "diary.exe", level);
        h.add_rule(MatchType::Domain, "reddit.com", level);
        use_both(&mut h);

        let names = h.stored_names();
        for secret in ["diary", "Dear", "reddit", "Cats"] {
            assert!(!names.contains(secret), "{level:?}: {secret} in {names}");
        }
        assert!(names.contains("code.exe"));
        let aliased = h.count("SELECT count(*) FROM segments WHERE alias_id IS NOT NULL");
        let background = h.count("SELECT count(*) FROM segments WHERE layer != 'main'");
        assert_eq!(aliased > 0, level == Level::Alias, "{level:?}");
        assert_eq!(background > 0, level == Level::Alias, "{level:?}");
    }
}

#[test]
fn an_ignored_app_leaves_a_hole_and_keeps_the_time_around_it() {
    let mut h = Harness::new();
    h.add_rule(MatchType::App, "diary.exe", Level::Ignore);
    let editor = window("code.exe", "x");
    let diary = window("diary.exe", "y");
    h.ticks(10, Some(&editor), true);
    h.ticks(2, Some(&diary), true);
    h.ticks(10, Some(&editor), true);
    let rows = h.rows();
    let spans: Vec<(i64, i64)> = rows.iter().map(|r| (r.0, r.1)).collect();
    assert_eq!(spans, [(0, 10_000), (12_000, 22_000)]);
}

#[test]
fn a_hidden_rule_is_marked_on_what_is_recorded_under_it() {
    let mut h = Harness::with_modules();
    let rule = h.add_rule(MatchType::Domain, "reddit.com", Level::Hidden);
    use_both(&mut h);
    assert!(h.stored_names().contains("https://reddit.com/r/cats"));
    let hidden = h.count(
        "SELECT count(DISTINCT s.activity_id) FROM segments s \
         JOIN hidden_activities h ON h.activity_id = s.activity_id",
    );
    assert_eq!(hidden, 1);
    repo::delete_rule(&mut h.collector.journal.store, rule).expect("delete");
    assert_eq!(h.count("SELECT count(*) FROM hidden_activities"), 0);
}

#[test]
fn not_tracked_stores_nothing_of_an_incognito_window() {
    for (mode, stored) in [("time_only", 1), ("not_tracked", 0)] {
        let mut h = Harness::with_modules();
        let conn = h.collector.store();
        settings::PRIVACY_INCOGNITO
            .write(conn, mode.to_owned())
            .expect("setting");
        h.reconfigure();
        h.hello();
        h.browser(BrowserEventKind::Message(ExtMessage::Incognito { ts: 0 }));
        h.ticks(5, Some(&window("chrome.exe", "Google Chrome")), true);
        let private = h.count("SELECT count(*) FROM segments WHERE private");
        let all = h.count("SELECT count(*) FROM segments");
        assert_eq!((private, all), (stored, stored), "{mode}");
    }
}

#[test]
fn no_firefox_title_is_stored() {
    let mut h = Harness::new();
    h.ticks(5, Some(&window("firefox.exe", "Private page")), true);
    let names = h.stored_names();
    assert!(names.contains("firefox.exe") && !names.contains("Private"));
}

#[test]
fn converting_the_past_keeps_the_totals_and_forgets_the_names() {
    let mut h = Harness::with_modules();
    use_both(&mut h);
    let total = "SELECT sum(end_ms - start_ms) FROM segments WHERE layer = 'main'";
    let before = h.count(total);
    let app = h.add_rule(MatchType::App, "diary.exe", Level::Ignore);
    let site = h.add_rule(MatchType::Domain, "reddit.com", Level::Alias);
    let changed =
        change_past(&mut h.collector, &PastChange::Convert(vec![app, site])).expect("convert");
    assert!(changed > 0);
    assert_eq!(h.count(total), before);
    let names = h.stored_names();
    for secret in ["diary", "Dear", "reddit", "Cats"] {
        assert!(!names.contains(secret), "{secret} in {names}");
    }
    // Nothing held in memory brings a name back.
    h.ticks(5, Some(&window("code.exe", "main.rs")), true);
    h.ticks(100, Some(&window("code.exe", "main.rs")), false);
    assert!(!h.stored_names().contains("diary"));
}

thread_local! {
    static LOG: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Writes to the log of the thread that logs, so each test sees its own.
struct OfThisThread;

impl std::io::Write for OfThisThread {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        LOG.with_borrow_mut(|log| log.extend_from_slice(buf));
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn the_log_names_no_app_title_or_address() {
    // Global: a subscriber of one thread misses lines that other tests met
    // first.
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_writer(|| OfThisThread)
        .try_init()
        .expect("the only subscriber of these tests");
    let mut h = Harness::with_modules();
    use_both(&mut h);
    let app = h.add_rule(MatchType::App, "diary.exe", Level::Hidden);
    use_both(&mut h);
    let site = h.add_rule(MatchType::Domain, "reddit.com", Level::Ignore);
    use_both(&mut h);
    change_past(&mut h.collector, &PastChange::Convert(vec![app, site])).expect("convert");

    let text = LOG.take();
    let text = String::from_utf8(text).expect("text");
    assert!(
        text.contains("privacy rule added"),
        "nothing captured: {text}"
    );
    for secret in ["diary", "Dear", "reddit", "Cats", "main.rs", "code.exe"] {
        assert!(!text.contains(secret), "{secret} in {text}");
    }
}

#[test]
fn a_keeping_alias_records_as_an_alias_and_gives_the_names_back() {
    let mut h = Harness::new();
    let conn = &mut h.collector.journal.store;
    let rule = NewRule {
        match_type: MatchType::App,
        pattern: "diary.exe".into(),
        level: Level::Alias,
        alias: Some(repo::alias_id(conn, "Reading").expect("alias")),
        record_duration: false,
        keep_name: Some(true),
    };
    let id = repo::add_rule(conn, &rule, T0).expect("rule");
    h.reconfigure();
    h.ticks(5, Some(&window("diary.exe", "Dear diary")), true);
    h.ticks(5, Some(&window("diary.exe", "Another page")), true);
    let names = h.stored_names();
    for secret in ["diary", "Dear", "Another"] {
        assert!(!names.contains(secret), "{secret} in {names}");
    }
    // Two titles stay apart, so that each gets its own back.
    assert_eq!(h.count("SELECT count(*) FROM kept_names"), 2);

    let rules = repo::privacy_rules(h.collector.store()).expect("rules");
    let stored = rules.iter().find(|r| r.id == id).expect("rule").clone();
    repo::delete_rule(&mut h.collector.journal.store, id).expect("delete");
    h.reconfigure();
    change_past(&mut h.collector, &PastChange::Restore(Box::new(stored))).expect("back");
    let names = h.stored_names();
    for name in ["diary.exe", "Dear diary", "Another page"] {
        assert!(names.contains(name), "{name} in {names}");
    }
    assert_eq!(
        h.count("SELECT count(*) FROM segments WHERE alias_id IS NOT NULL"),
        0
    );
}
