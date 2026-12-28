//! What the categories commands take and return.

mod change;
mod results;

pub use change::ChangeArg;
use change::RuleFieldsDto;
pub use results::{CategoryDayDto, EntryDto, OverviewDto, PreviewDto, RuleTestDto};

use serde::Serialize;
use tracker_categories::{Category, Productivity, Rule, UndoStep};

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "Category"))]
pub struct CategoryDto {
    #[cfg_attr(test, ts(type = "number"))]
    pub id: i64,
    #[cfg_attr(test, ts(type = "number | null"))]
    pub parent: Option<i64>,
    pub name: String,
    pub color: String,
    /// The default level, 0 to 4.
    #[cfg_attr(test, ts(type = "number"))]
    pub productivity: i64,
}

impl From<&Category> for CategoryDto {
    fn from(c: &Category) -> Self {
        Self {
            id: c.id.0,
            parent: c.parent.map(|p| p.0),
            name: c.name.clone(),
            color: c.color.clone(),
            productivity: c.productivity.level(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CategoryRule"))]
pub struct CategoryRuleDto {
    #[cfg_attr(test, ts(type = "number"))]
    pub id: i64,
    #[cfg_attr(test, ts(type = "number"))]
    pub rank: i64,
    #[serde(flatten)]
    pub rule: RuleFieldsDto,
}

impl From<&Rule> for CategoryRuleDto {
    fn from(r: &Rule) -> Self {
        Self {
            id: r.id,
            rank: r.rank,
            rule: RuleFieldsDto {
                match_type: r.match_type.into(),
                pattern: r.pattern.clone(),
                title_contains: r.title_contains.clone(),
                category: r.category.map(|c| c.0),
                productivity: r.productivity.map(Productivity::level),
                enabled: r.enabled,
            },
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CategoryAlias"))]
pub struct CategoryAliasDto {
    #[cfg_attr(test, ts(type = "number"))]
    pub id: i64,
    pub name: String,
    #[cfg_attr(test, ts(type = "number | null"))]
    pub category: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CategoriesPage"))]
pub struct CategoriesDto {
    /// By parent, then by their place among the siblings.
    pub categories: Vec<CategoryDto>,
    pub rules: Vec<CategoryRuleDto>,
    /// The names of the five productivity levels.
    pub levels: Vec<String>,
    /// What "Undo last change" would do; none if there is nothing to take back.
    pub undo: Option<UndoDto>,
    pub aliases: Vec<CategoryAliasDto>,
    pub conflicts: Vec<ConflictDto>,
}

/// The next undo step: when its change was made and what comes of it.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CategoryUndo"))]
pub struct UndoDto {
    #[cfg_attr(test, ts(type = "number"))]
    pub made_ms: i64,
    pub removes: Vec<CategoryRuleDto>,
    pub restores: Vec<CategoryRuleDto>,
    /// As they will be again.
    pub reverts: Vec<CategoryRuleDto>,
}

impl From<UndoStep> for UndoDto {
    fn from(step: UndoStep) -> Self {
        let rules = |found: &[Rule]| found.iter().map(CategoryRuleDto::from).collect();
        Self {
            made_ms: step.made_ms,
            removes: rules(&step.removes),
            restores: rules(&step.restores),
            reverts: rules(&step.reverts),
        }
    }
}

/// A rule that loses against one that says otherwise.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CategoryConflict"))]
pub struct ConflictDto {
    #[cfg_attr(test, ts(type = "number"))]
    pub rule: i64,
    #[cfg_attr(test, ts(type = "number"))]
    pub loses_to: i64,
}
