use super::*;

fn allow() -> QueryAllowlist {
    QueryAllowlist::default()
}

fn rule(id: i64, match_type: MatchType, pattern: &str, level: Level) -> Rule {
    Rule {
        id: RuleId(id),
        match_type,
        pattern: pattern.into(),
        level,
        alias: None,
        record_duration: false,
        keep_name: None,
    }
}

fn page(exe: &str, title: &str, url: Option<&str>) -> Subject {
    Subject::of_page(exe, title, url, &allow())
}

#[test]
fn each_match_type_matches_only_its_own_thing() {
    use MatchType::{App, Domain, Title, Url};
    let s = page(
        "chrome.exe",
        "(3) Funny cats - Reddit",
        Some("https://www.old.reddit.com/r/cats?utm=1"),
    );
    let cases = [
        (Url, "https://old.reddit.com/r/cats", true),
        (Url, "https://old.reddit.com/r/dogs", false),
        (Domain, "old.reddit.com", true),
        (Domain, "reddit.com", false),
        (Domain, "*.reddit.com", true),
        (Domain, "*.old.reddit.com", true),
        (Domain, "*.ddit.com", false),
        (Title, "funny CATS", true),
        (Title, "(3)", false),
        (App, "chrome.exe", true),
        (App, "msedge.exe", false),
    ];
    for (match_type, pattern, expected) in cases {
        let r = rule(1, match_type, pattern, Level::Ignore);
        assert_eq!(r.matches(&s), expected, "{match_type:?} {pattern}");
    }
}

#[test]
fn a_title_matches_without_regard_to_case_also_beyond_ascii() {
    let s = page("app.exe", "Звіт ЗАРПЛАТА", None);
    assert!(rule(1, MatchType::Title, "зарплата", Level::Hidden).matches(&s));
}

/// Rules as `(id, type, pattern, level)` and the order they win in.
type Precedence<'a> = (&'a [(i64, MatchType, &'a str, Level)], &'a [i64]);

/// The winner and the others, by id.
#[test]
fn precedence_is_fixed() {
    use Level::{Alias, Hidden, Ignore};
    use MatchType::{App, Domain, Title, Url};
    let s = page(
        "chrome.exe",
        "Secret page",
        Some("https://old.reddit.com/r/x"),
    );
    let rules = |list: &[(i64, MatchType, &str, Level)]| {
        Rules::new(list.iter().map(|&(i, m, p, l)| rule(i, m, p, l)).collect())
    };
    let cases: &[Precedence<'_>] = &[
        // url > domain > title > app, whatever the level.
        (
            &[
                (1, App, "chrome.exe", Ignore),
                (2, Title, "secret", Ignore),
                (3, Domain, "old.reddit.com", Ignore),
                (4, Url, "https://old.reddit.com/r/x", Hidden),
            ],
            &[4, 3, 2, 1],
        ),
        // The longer domain.
        (
            &[
                (1, Domain, "*.reddit.com", Ignore),
                (2, Domain, "old.reddit.com", Hidden),
            ],
            &[2, 1],
        ),
        // At equal rank: ignore > alias > hidden.
        (
            &[
                (1, Domain, "old.reddit.com", Hidden),
                (2, Domain, "old.reddit.com", Alias),
                (3, Domain, "*.old.reddit.com", Ignore),
            ],
            &[3, 2, 1],
        ),
        (
            &[(1, Title, "page", Alias), (2, Title, "secret", Ignore)],
            &[2, 1],
        ),
        (&[(1, App, "msedge.exe", Ignore)], &[]),
    ];
    for (list, order) in cases {
        let rules = rules(list);
        let found: Vec<i64> = rules.matching(&s).iter().map(|r| r.id.0).collect();
        assert_eq!(&found, order, "{list:?}");
        assert_eq!(rules.winner(&s).map(|r| r.id.0), order.first().copied());
    }
}

#[test]
fn the_address_an_alias_is_remembered_by() {
    let s = page("chrome.exe", "t", Some("https://reddit.com/r/x"));
    assert_eq!(s.address(MatchType::Url), Some("https://reddit.com/r/x"));
    assert_eq!(s.address(MatchType::Domain), Some("reddit.com"));
    assert_eq!(s.address(MatchType::App), Some("chrome.exe"));
    assert_eq!(s.address(MatchType::Title), None);
    // A browser's own page has no host to match.
    let own = page("chrome.exe", "t", Some("chrome://settings"));
    assert_eq!(own.host, None);
}

#[test]
fn patterns_are_stored_in_the_form_they_are_matched_in() {
    use MatchType::{App, Domain, Title, Url};
    let cases = [
        (App, r"C:\Tools\Obsidian.EXE", Some("obsidian.exe")),
        (App, "Telegram", Some("telegram.exe")),
        (Domain, "https://www.Reddit.com/r/x?y=1", Some("reddit.com")),
        (Domain, "*.reddit.com", Some("*.reddit.com")),
        (Domain, "reddit", None),
        (Domain, "*", None),
        (Url, "Reddit.com/r/x#top", Some("https://reddit.com/r/x")),
        (Url, "chrome://settings", None),
        (Title, "  Salary  ", Some("Salary")),
        (Title, "   ", None),
    ];
    for (match_type, typed, stored) in cases {
        let got = normalize_pattern(match_type, typed, &allow()).ok();
        assert_eq!(got.as_deref(), stored, "{match_type:?} {typed}");
    }
}
