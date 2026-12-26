//! What a category rule is, what it looks at and what it gives.

use serde::{Deserialize, Serialize};
use tracker_base::model::{AppKind, CategoryId};

/// What a rule looks at, from the broadest: the order of the variants is the
/// order of precedence (SPEC §5.3.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchType {
    /// All apps of a kind; the pattern is `game`.
    AppKind,
    /// An exe name.
    App,
    /// A word in a window or tab title, in any app.
    Title,
    /// A site and its subdomains.
    Domain,
    /// The category a page says it has, such as `Music`.
    Genre,
    /// The start of a normalized URL.
    UrlPrefix,
}

tracker_base::db_text_enum!(MatchType {
    AppKind => "app_kind",
    App => "app",
    Title => "title",
    Domain => "domain",
    Genre => "genre",
    UrlPrefix => "url_prefix",
});

/// How useful time was, in the fixed order of the five levels.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Productivity {
    FocusWork,
    OtherWork,
    #[default]
    Neutral,
    Personal,
    Distracting,
}

impl Productivity {
    pub const ALL: [Self; 5] = [
        Self::FocusWork,
        Self::OtherWork,
        Self::Neutral,
        Self::Personal,
        Self::Distracting,
    ];

    /// The number stored in the database, 0 to 4.
    pub fn level(self) -> i64 {
        self as i64
    }

    pub fn from_level(level: i64) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.level() == level)
    }
}

/// One rule. Its patterns are as stored: lowercase exe names and domains,
/// normalized URL starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub id: i64,
    pub match_type: MatchType,
    pub pattern: String,
    /// Narrows the rule, case-insensitively.
    pub title_contains: Option<String>,
    pub category: Option<CategoryId>,
    pub productivity: Option<Productivity>,
    /// "Move this rule up"; 0 for most.
    pub rank: i64,
}

/// One activity, as rules see it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Subject {
    /// Lowercase file name.
    pub exe: String,
    pub kind: AppKind,
    pub title: String,
    /// The host of the page; not of a browser's own pages.
    pub host: Option<String>,
    pub url: Option<String>,
    pub genre: Option<String>,
}

/// What the rules make of an activity.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Outcome {
    /// `None`: Uncategorized.
    pub category: Option<CategoryId>,
    pub productivity: Productivity,
    /// The rule that gave the category; without one, the rule that gave the
    /// productivity.
    pub winner: Option<i64>,
    /// The other rules that match, in the order of precedence.
    pub others: Vec<i64>,
}
