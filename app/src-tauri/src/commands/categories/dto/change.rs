//! A change to the tree or the rules, as the UI sends it.

use serde::{Deserialize, Serialize};
use tracker_base::model::CategoryId;
use tracker_categories::{Change, MatchType, Productivity, RuleDraft};

/// What a category rule looks at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CategoryMatch"))]
#[serde(rename_all = "snake_case")]
pub enum MatchArg {
    AppKind,
    App,
    Title,
    Domain,
    Genre,
    UrlPrefix,
}

impl From<MatchArg> for MatchType {
    fn from(m: MatchArg) -> Self {
        match m {
            MatchArg::AppKind => Self::AppKind,
            MatchArg::App => Self::App,
            MatchArg::Title => Self::Title,
            MatchArg::Domain => Self::Domain,
            MatchArg::Genre => Self::Genre,
            MatchArg::UrlPrefix => Self::UrlPrefix,
        }
    }
}

impl From<MatchType> for MatchArg {
    fn from(m: MatchType) -> Self {
        match m {
            MatchType::AppKind => Self::AppKind,
            MatchType::App => Self::App,
            MatchType::Title => Self::Title,
            MatchType::Domain => Self::Domain,
            MatchType::Genre => Self::Genre,
            MatchType::UrlPrefix => Self::UrlPrefix,
        }
    }
}

/// A productivity level, 0 (Focus work) to 4 (Distracting).
fn level(n: i64) -> Productivity {
    Productivity::from_level(n.clamp(0, 4)).unwrap_or_default()
}

/// What a rule says: a stored one and a typed one have it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CategoryRuleFields"))]
pub struct RuleFieldsDto {
    pub match_type: MatchArg,
    pub pattern: String,
    pub title_contains: Option<String>,
    #[cfg_attr(test, ts(type = "number | null"))]
    pub category: Option<i64>,
    #[cfg_attr(test, ts(type = "number | null"))]
    pub productivity: Option<i64>,
    pub enabled: bool,
}

/// A rule as typed.
#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CategoryRuleDraft"))]
pub struct RuleDraftArg {
    #[cfg_attr(test, ts(type = "number | null"))]
    pub id: Option<i64>,
    #[serde(flatten)]
    pub rule: RuleFieldsDto,
}

impl From<RuleDraftArg> for RuleDraft {
    fn from(draft: RuleDraftArg) -> Self {
        let r = draft.rule;
        Self {
            id: draft.id,
            match_type: r.match_type.into(),
            pattern: r.pattern,
            title_contains: r.title_contains,
            category: r.category.map(CategoryId),
            productivity: r.productivity.map(level),
            enabled: r.enabled,
        }
    }
}

/// A change to the tree or the rules.
#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CategoryChange"))]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ChangeArg {
    AddCategory {
        #[cfg_attr(test, ts(type = "number | null"))]
        parent: Option<i64>,
        name: String,
        color: String,
        #[cfg_attr(test, ts(type = "number"))]
        productivity: i64,
    },
    EditCategory {
        #[cfg_attr(test, ts(type = "number"))]
        id: i64,
        name: String,
        color: String,
        #[cfg_attr(test, ts(type = "number"))]
        productivity: i64,
    },
    MoveCategory {
        #[cfg_attr(test, ts(type = "number"))]
        id: i64,
        #[cfg_attr(test, ts(type = "number | null"))]
        parent: Option<i64>,
        index: u32,
    },
    DeleteCategory {
        #[cfg_attr(test, ts(type = "number"))]
        id: i64,
        #[cfg_attr(test, ts(type = "number | null"))]
        to: Option<i64>,
    },
    SaveRule {
        rule: RuleDraftArg,
    },
    SaveRules {
        rules: Vec<RuleDraftArg>,
    },
    DeleteRule {
        #[cfg_attr(test, ts(type = "number"))]
        id: i64,
    },
    MoveRuleUp {
        #[cfg_attr(test, ts(type = "number"))]
        id: i64,
        #[cfg_attr(test, ts(type = "number[]"))]
        others: Vec<i64>,
    },
    ResetColors,
}

impl From<ChangeArg> for Change {
    fn from(change: ChangeArg) -> Self {
        match change {
            ChangeArg::AddCategory {
                parent,
                name,
                color,
                productivity,
            } => Self::AddCategory {
                parent: parent.map(CategoryId),
                name,
                color,
                productivity: level(productivity),
            },
            ChangeArg::EditCategory {
                id,
                name,
                color,
                productivity,
            } => Self::EditCategory {
                id: CategoryId(id),
                name,
                color,
                productivity: level(productivity),
            },
            ChangeArg::MoveCategory { id, parent, index } => Self::MoveCategory {
                id: CategoryId(id),
                parent: parent.map(CategoryId),
                index: index as usize,
            },
            ChangeArg::DeleteCategory { id, to } => Self::DeleteCategory {
                id: CategoryId(id),
                to: to.map(CategoryId),
            },
            ChangeArg::SaveRule { rule } => Self::SaveRule(rule.into()),
            ChangeArg::SaveRules { rules } => {
                Self::SaveRules(rules.into_iter().map(RuleDraft::from).collect())
            }
            ChangeArg::DeleteRule { id } => Self::DeleteRule(id),
            ChangeArg::MoveRuleUp { id, others } => Self::MoveRuleUp { id, others },
            ChangeArg::ResetColors => Self::ResetColors,
        }
    }
}
