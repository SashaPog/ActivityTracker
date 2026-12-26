use super::*;
use crate::model::Outcome;
use crate::model::Subject;

const WORK: CategoryId = CategoryId(1);
const PROG: CategoryId = CategoryId(2);
const VIDEO: CategoryId = CategoryId(7);

fn seeded() -> Tree {
    Tree::load(&tracker_store::open_in_memory().expect("db")).expect("seeds")
}

fn apply(tree: &mut Tree, change: Change) -> Result<()> {
    tree.apply(&change, &QueryAllowlist::default())
}

fn draft(match_type: MatchType, pattern: &str, category: CategoryId) -> RuleDraft {
    RuleDraft {
        id: None,
        match_type,
        pattern: pattern.into(),
        title_contains: None,
        category: Some(category),
        productivity: None,
        enabled: true,
    }
}

fn site(host: &str) -> Subject {
    Subject {
        exe: "chrome.exe".into(),
        host: Some(host.into()),
        ..Subject::default()
    }
}

fn resolved(tree: &Tree, subject: &Subject) -> Outcome {
    tree.matcher().resolve(subject)
}

#[test]
fn the_seeds_put_known_apps_and_sites() {
    let tree = seeded();
    assert_eq!(tree.categories.len(), 11);
    assert_eq!(resolved(&tree, &site("youtube.com")).category, Some(VIDEO));
    let code = Subject {
        exe: "code.exe".into(),
        ..Subject::default()
    };
    assert_eq!(resolved(&tree, &code).category, Some(PROG));
}

#[test]
fn a_saved_rule_is_normalized_and_replaces_one_that_looks_at_the_same() {
    let mut tree = seeded();
    let rules = tree.rules.len();
    let change = draft(MatchType::Domain, "*.WWW.YouTube.com", WORK);
    apply(&mut tree, Change::SaveRule(change)).expect("saved");
    assert_eq!(tree.rules.len(), rules, "replaced, not added");
    assert_eq!(resolved(&tree, &site("youtube.com")).category, Some(WORK));

    let app = draft(MatchType::App, r"C:\Tools\Wt", PROG);
    apply(&mut tree, Change::SaveRule(app)).expect("saved");
    assert_eq!(
        tree.rules.last().map(|r| r.pattern.as_str()),
        Some("wt.exe")
    );
}

#[test]
fn a_rule_needs_a_pattern_and_something_to_set() {
    let mut tree = seeded();
    let nothing = RuleDraft {
        category: None,
        ..draft(MatchType::App, "a.exe", WORK)
    };
    for bad in [
        nothing,
        draft(MatchType::Domain, "not a site", WORK),
        draft(MatchType::AppKind, "browser", WORK),
        draft(MatchType::Title, "  ", WORK),
        draft(MatchType::App, "a.exe", CategoryId(99)),
    ] {
        let before = tree.clone();
        assert!(apply(&mut tree, Change::SaveRule(bad)).is_err());
        assert_eq!(tree, before);
    }
}

#[test]
fn moving_a_rule_up_puts_it_above_the_ones_it_meets() {
    let mut tree = seeded();
    let broad = draft(MatchType::App, "chrome.exe", WORK);
    apply(&mut tree, Change::SaveRule(broad)).expect("saved");
    let youtube = resolved(&tree, &site("youtube.com"));
    assert_eq!(youtube.category, Some(VIDEO));
    let change = Change::MoveRuleUp {
        id: youtube.others[0],
        others: vec![youtube.winner.expect("won")],
    };
    apply(&mut tree, change).expect("moved");
    assert_eq!(resolved(&tree, &site("youtube.com")).category, Some(WORK));
}

#[test]
fn a_deleted_category_hands_over_its_children_and_rules() {
    let mut tree = seeded();
    let to = Change::DeleteCategory {
        id: WORK,
        to: Some(VIDEO),
    };
    apply(&mut tree, to).expect("deleted");
    assert_eq!(tree.category(PROG).expect("child").parent, None);

    let without = Change::DeleteCategory {
        id: VIDEO,
        to: None,
    };
    apply(&mut tree, without).expect("deleted");
    assert!(tree.rules.iter().all(|r| r.category != Some(VIDEO)));
    assert_eq!(resolved(&tree, &site("youtube.com")).category, None);
}

#[test]
fn categories_move_in_order_and_never_into_themselves() {
    let mut tree = seeded();
    let into_child = Change::MoveCategory {
        id: WORK,
        parent: Some(PROG),
        index: 0,
    };
    assert!(apply(&mut tree, into_child).is_err());
    let first = Change::MoveCategory {
        id: VIDEO,
        parent: Some(WORK),
        index: 0,
    };
    apply(&mut tree, first).expect("moved");
    let mut children: Vec<_> = tree.siblings(Some(WORK)).map(|c| (c.sort, c.id)).collect();
    children.sort_by_key(|c| c.0);
    let ids: Vec<i64> = children.iter().map(|c| c.1.0).collect();
    assert_eq!(ids, [7, 2, 3]);
}

/// The list in `change.rs` says what the migrations seed.
#[test]
fn default_colors_bring_the_seeded_ones_back() {
    let seeds = seeded();
    let mut tree = seeded();
    for category in &mut tree.categories {
        category.color = "#000000".into();
    }
    apply(&mut tree, Change::ResetColors).expect("reset");
    assert_eq!(tree.categories, seeds.categories);
}
