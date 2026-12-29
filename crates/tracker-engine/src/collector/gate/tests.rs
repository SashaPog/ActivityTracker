use tracker_base::model::{AddrHash, RuleId};
use tracker_base::privacy::MatchType;

use super::*;

const URL: &str = "https://old.reddit.com/r/x";

fn names(incognito: bool) -> Names<'static> {
    Names {
        exe_name: "chrome.exe".into(),
        exe_path: r"C:\chrome.exe".into(),
        description: None,
        title: "Secret page".into(),
        url: Some(URL.into()),
        genre: Some("Music".into()),
        incognito,
    }
}

fn policy(rules: Vec<Rule>) -> Policy {
    Policy {
        rules: Rules::new(rules),
        ..Policy::default()
    }
}

fn rule(match_type: MatchType, pattern: &str, level: Level) -> Rule {
    Rule {
        id: RuleId(7),
        match_type,
        pattern: pattern.into(),
        level,
        alias: (level != Level::Ignore).then_some(AliasId(3)),
        record_duration: false,
        keep_name: None,
    }
}

/// recorded, app kept, private, alias, Hidden, title and address kept.
type Row = (bool, bool, bool, bool, bool, bool);

fn row(c: &Cleared<'_>) -> Row {
    let names = c.names();
    assert_eq!(names.title.is_empty(), names.url.is_none());
    // The genre goes wherever the address goes (SPEC §7.6).
    assert_eq!(names.genre.is_some(), names.url.is_some());
    (
        c.is_recorded(),
        c.marks().app_kept,
        c.marks().private,
        c.marks().alias.is_some(),
        c.marks().hidden.is_some(),
        names.url.is_some(),
    )
}

/// Every row of SPEC §6.3.
#[test]
fn each_level_keeps_what_the_table_says() {
    use Level::{Alias, Hidden, Ignore};
    use MatchType::{App, Domain, Title, Url};
    let normal = (true, true, false, false, false, true);
    let hidden = (true, true, false, false, true, true);
    let alias_kept_app = (true, true, false, true, false, false);
    let alias_app_rule = (true, false, false, true, false, false);
    let ignored = (false, false, true, false, false, false);
    let cases: &[(MatchType, &str, Level, Row)] = &[
        (Domain, "other.com", Ignore, normal),
        (Domain, "old.reddit.com", Hidden, hidden),
        (App, "chrome.exe", Hidden, hidden),
        (Domain, "old.reddit.com", Alias, alias_kept_app),
        (Url, URL, Alias, alias_kept_app),
        (Title, "secret", Alias, alias_kept_app),
        (App, "chrome.exe", Alias, alias_app_rule),
        (Domain, "old.reddit.com", Ignore, ignored),
        (App, "chrome.exe", Ignore, ignored),
    ];
    for &(match_type, pattern, level, expected) in cases {
        let cleared = clear(
            names(false),
            &policy(vec![rule(match_type, pattern, level)]),
        );
        assert_eq!(row(&cleared), expected, "{match_type:?} {level:?}");
    }
    let mut keeps = rule(App, "chrome.exe", Ignore);
    keeps.record_duration = true;
    let cleared = clear(names(false), &policy(vec![keeps]));
    assert_eq!(row(&cleared), (true, false, true, false, false, false));
}

#[test]
fn the_alias_is_remembered_by_the_address_its_rule_matched() {
    let salt = Salt::default();
    let cases = [
        (MatchType::Domain, "*.reddit.com", Some("reddit.com")),
        (MatchType::Url, URL, Some(URL)),
        (MatchType::App, "chrome.exe", Some("chrome.exe")),
        (MatchType::Title, "secret", None),
    ];
    for (match_type, pattern, address) in cases {
        let rules = policy(vec![rule(match_type, pattern, Level::Alias)]);
        let alias = clear(names(false), &rules).marks().alias.expect("alias");
        assert_eq!(alias.id, AliasId(3));
        assert_eq!(
            alias.hash,
            address.map(|a| AddrHash(salt.digest(a))),
            "{match_type:?}"
        );
    }
}

#[test]
fn private_mode_leaves_nothing_but_the_time() {
    let mut policy = policy(vec![rule(MatchType::App, "chrome.exe", Level::Ignore)]);
    policy.private_mode = true;
    let cleared = clear(names(false), &policy);
    assert_eq!(row(&cleared), (true, false, true, false, false, false));
}

#[test]
fn of_an_incognito_window_only_the_app_is_left() {
    let mut names = names(true);
    names.url = None;
    names.title = "".into();
    let time_only = clear(names.clone(), &Policy::default());
    assert_eq!(row(&time_only), (true, true, true, false, false, false));
    assert_eq!(time_only.names().exe_name, "chrome.exe");

    let not_tracked = Policy {
        incognito: Incognito::NotTracked,
        ..Policy::default()
    };
    assert!(!clear(names.clone(), &not_tracked).is_recorded());

    // A rule that keeps less wins.
    let hidden = policy(vec![rule(MatchType::App, "chrome.exe", Level::Hidden)]);
    let cleared = clear(names.clone(), &hidden);
    assert_eq!(
        (cleared.marks().private, cleared.marks().hidden),
        (true, None)
    );
    let aliased = policy(vec![rule(MatchType::App, "chrome.exe", Level::Alias)]);
    let cleared = clear(names, &aliased);
    assert_eq!(
        (cleared.marks().private, cleared.marks().app_kept),
        (false, false)
    );
}

#[test]
fn a_keeping_alias_carries_the_names_apart_and_of_incognito_only_the_app() {
    let mut keeping = rule(MatchType::Domain, "old.reddit.com", Level::Alias);
    keeping.keep_name = Some(true);
    let policy = policy(vec![keeping]);
    let cleared = clear(names(false), &policy);
    assert!(cleared.names().title.is_empty() && cleared.names().url.is_none());
    let real = cleared.real().expect("kept");
    assert_eq!((&*real.names.title, real.private), ("Secret page", false));

    let mut app = rule(MatchType::App, "chrome.exe", Level::Alias);
    app.keep_name = Some(true);
    let cleared = clear(names(true), &self::policy(vec![app]));
    let real = cleared.real().expect("kept");
    assert!(real.names.title.is_empty() && real.names.url.is_none() && real.private);
}
