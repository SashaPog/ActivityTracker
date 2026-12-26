use tracker_base::model::AppKind;

use super::*;

const WORK: CategoryId = CategoryId(1);
const VIDEO: CategoryId = CategoryId(2);
const PROG: CategoryId = CategoryId(3);
const GAMES: CategoryId = CategoryId(4);
const MUSIC: CategoryId = CategoryId(5);

fn rule(id: i64, match_type: MatchType, pattern: &str, category: Option<CategoryId>) -> Rule {
    Rule {
        id,
        match_type,
        pattern: pattern.into(),
        title_contains: None,
        category,
        productivity: None,
        rank: 0,
        enabled: true,
    }
}

fn rules(list: Vec<Rule>) -> Rules {
    let defaults = HashMap::from([
        (WORK, Productivity::OtherWork),
        (VIDEO, Productivity::Distracting),
        (PROG, Productivity::FocusWork),
        (GAMES, Productivity::Personal),
        (MUSIC, Productivity::Personal),
    ]);
    Rules::new(list, defaults)
}

fn page(url: &str, host: &str, title: &str) -> Subject {
    Subject {
        exe: "chrome.exe".into(),
        kind: AppKind::Browser,
        title: title.into(),
        host: Some(host.into()),
        url: Some(url.into()),
        genre: None,
    }
}

fn app(exe: &str, kind: AppKind) -> Subject {
    Subject {
        exe: exe.into(),
        kind,
        ..Subject::default()
    }
}

#[test]
fn the_narrower_condition_wins() {
    let list = rules(vec![
        rule(1, MatchType::App, "chrome.exe", Some(WORK)),
        rule(2, MatchType::Title, "rust", Some(PROG)),
        rule(3, MatchType::Domain, "youtube.com", Some(VIDEO)),
        rule(4, MatchType::Genre, "Music", Some(MUSIC)),
        rule(
            5,
            MatchType::UrlPrefix,
            "https://youtube.com/@mitocw",
            Some(WORK),
        ),
    ]);
    let mut subject = page(
        "https://youtube.com/@mitocw/videos",
        "youtube.com",
        "Rust talks",
    );
    subject.genre = Some("music".into());
    let got = list.resolve(&subject);
    assert_eq!((got.category, got.winner), (Some(WORK), Some(5)));
    assert_eq!(got.others, [4, 3, 2, 1]);
}

#[test]
fn a_local_address_takes_a_site_rule() {
    let list = rules(vec![rule(1, MatchType::Domain, "localhost", Some(WORK))]);
    let local = page("http://localhost:3000/x", "localhost", "");
    assert_eq!(list.resolve(&local).category, Some(WORK));
}

#[test]
fn a_longer_site_or_address_beats_a_shorter_one() {
    let list = rules(vec![
        rule(1, MatchType::Domain, "google.com", Some(WORK)),
        rule(2, MatchType::Domain, "mail.google.com", Some(PROG)),
        rule(3, MatchType::UrlPrefix, "https://example.com/", Some(WORK)),
        rule(
            4,
            MatchType::UrlPrefix,
            "https://example.com/tv/",
            Some(VIDEO),
        ),
    ]);
    let mail = page("https://mail.google.com/", "mail.google.com", "");
    assert_eq!(list.resolve(&mail).category, Some(PROG));
    let tv = page("https://example.com/tv/1", "example.com", "");
    assert_eq!(list.resolve(&tv).category, Some(VIDEO));
}

#[test]
fn a_site_rule_takes_its_subdomains_and_nothing_that_only_ends_alike() {
    let list = rules(vec![rule(1, MatchType::Domain, "x.com", Some(VIDEO))]);
    for (host, category) in [
        ("x.com", Some(VIDEO)),
        ("m.x.com", Some(VIDEO)),
        ("dropbox.com", None),
    ] {
        assert_eq!(
            list.resolve(&page("", host, "")).category,
            category,
            "{host}"
        );
    }
}

#[test]
fn title_contains_narrows_and_beats_the_same_condition_without() {
    let narrowed = Rule {
        title_contains: Some("Lecture".into()),
        ..rule(9, MatchType::Domain, "youtube.com", Some(WORK))
    };
    let list = rules(vec![
        rule(1, MatchType::Domain, "youtube.com", Some(VIDEO)),
        narrowed,
    ]);
    let lecture = page("", "youtube.com", "LECTURE 1");
    assert_eq!(list.resolve(&lecture).category, Some(WORK));
    let other = page("", "youtube.com", "Cats");
    assert_eq!(list.resolve(&other).category, Some(VIDEO));
}

#[test]
fn a_higher_rank_then_a_lower_id_decide() {
    let moved = Rule {
        rank: 1,
        ..rule(3, MatchType::App, "chrome.exe", Some(WORK))
    };
    let list = rules(vec![
        moved,
        rule(1, MatchType::Domain, "youtube.com", Some(VIDEO)),
    ]);
    assert_eq!(
        list.resolve(&page("", "youtube.com", "")).category,
        Some(WORK)
    );
    let twins = rules(vec![
        rule(2, MatchType::App, "a.exe", Some(VIDEO)),
        rule(1, MatchType::App, "a.exe", Some(WORK)),
    ]);
    assert_eq!(twins.resolve(&app("a.exe", AppKind::App)).winner, Some(1));
}

#[test]
fn the_game_rule_loses_to_any_rule_of_the_user() {
    let list = rules(vec![
        rule(1, MatchType::AppKind, "game", Some(GAMES)),
        rule(2, MatchType::App, "cs2.exe", Some(VIDEO)),
    ]);
    let game = |exe: &str| list.resolve(&app(exe, AppKind::Game)).category;
    assert_eq!(game("doom.exe"), Some(GAMES));
    assert_eq!(game("cs2.exe"), Some(VIDEO));
}

/// The two examples of SPEC §5.3.2.
#[test]
fn a_productivity_counts_only_from_a_rule_as_narrow_as_the_category() {
    let level = |id, match_type, pattern: &str, p| Rule {
        productivity: Some(p),
        ..rule(id, match_type, pattern, None)
    };
    let list = rules(vec![
        level(1, MatchType::App, "chrome.exe", Productivity::Distracting),
        rule(2, MatchType::Domain, "github.com", Some(PROG)),
        rule(3, MatchType::Domain, "youtube.com", Some(VIDEO)),
        level(
            4,
            MatchType::UrlPrefix,
            "https://youtube.com/@mitocw",
            Productivity::FocusWork,
        ),
    ]);
    let github = list.resolve(&page("", "github.com", ""));
    assert_eq!(
        (github.productivity, github.winner),
        (Productivity::FocusWork, Some(2))
    );
    let mit = list.resolve(&page("https://youtube.com/@mitocw", "youtube.com", ""));
    assert_eq!(
        (mit.category, mit.productivity),
        (Some(VIDEO), Productivity::FocusWork)
    );
    // With no category rule the productivity rule counts, and wins.
    let other = list.resolve(&page("", "example.com", ""));
    assert_eq!(
        (other.category, other.productivity, other.winner),
        (None, Productivity::Distracting, Some(1))
    );
}

#[test]
fn nothing_that_matches_is_uncategorized_and_neutral() {
    let list = rules(vec![rule(1, MatchType::App, "code.exe", Some(PROG))]);
    assert_eq!(
        list.resolve(&app("other.exe", AppKind::App)),
        Outcome::default()
    );
}
