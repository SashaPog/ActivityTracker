//! What the preview, the overview and the test box return.

use serde::Serialize;
use tracker_base::model::CategoryId;
use tracker_categories::{CategoryTime, Entry, EntryKind, Outcome, Preview, Productivity, Shares};

/// A category and a productivity level.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CategorySide"))]
pub struct SideDto {
    #[cfg_attr(test, ts(type = "number | null"))]
    pub category: Option<i64>,
    #[cfg_attr(test, ts(type = "number"))]
    pub level: i64,
}

impl From<(Option<CategoryId>, Productivity)> for SideDto {
    fn from((category, level): (Option<CategoryId>, Productivity)) -> Self {
        Self {
            category: category.map(|c| c.0),
            level: level.level(),
        }
    }
}

/// Used time that changes its category or its productivity.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CategoryMove"))]
pub struct MoveDto {
    #[cfg_attr(test, ts(type = "number"))]
    pub ms: i64,
    pub from: SideDto,
    pub to: SideDto,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CategoryPreview"))]
pub struct PreviewDto {
    /// The most time first.
    pub moves: Vec<MoveDto>,
    pub activities: u32,
    /// The recorded time that the saved rules match.
    #[cfg_attr(test, ts(type = "number"))]
    pub covers_ms: i64,
}

impl From<&Preview> for PreviewDto {
    fn from(p: &Preview) -> Self {
        let moves = p.moves.iter().map(|m| MoveDto {
            from: m.from.into(),
            to: m.to.into(),
            ms: m.ms,
        });
        Self {
            moves: moves.collect(),
            activities: u32::try_from(p.activities).unwrap_or(u32::MAX),
            covers_ms: p.covers_ms,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "EntryKind"))]
#[serde(rename_all = "snake_case")]
pub enum EntryKindDto {
    App,
    Site,
    Alias,
    Private,
}

impl From<EntryKind> for EntryKindDto {
    fn from(kind: EntryKind) -> Self {
        match kind {
            EntryKind::App => Self::App,
            EntryKind::Site => Self::Site,
            EntryKind::Alias => Self::Alias,
            EntryKind::Private => Self::Private,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CategoryPage"))]
pub struct PageDto {
    pub title: String,
    pub url: Option<String>,
    #[cfg_attr(test, ts(type = "number"))]
    pub ms: i64,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CategoryEntry"))]
pub struct EntryDto {
    pub kind: EntryKindDto,
    #[cfg_attr(test, ts(type = "number | null"))]
    pub category: Option<i64>,
    pub name: String,
    /// The exe or the domain; empty for alias and private time.
    pub value: String,
    #[cfg_attr(test, ts(type = "number"))]
    pub ms: i64,
    /// Its time at each productivity level, "Focus work" first.
    #[cfg_attr(test, ts(type = "number[]"))]
    pub level_ms: [i64; 5],
    /// An app that is a game.
    pub game: bool,
    #[cfg_attr(test, ts(type = "number[]"))]
    pub rules: Vec<i64>,
    pub pages: Vec<PageDto>,
}

impl From<&Entry> for EntryDto {
    fn from(e: &Entry) -> Self {
        let pages = e.pages.iter().map(|p| PageDto {
            title: p.title.clone(),
            url: p.url.clone(),
            ms: p.ms,
        });
        Self {
            kind: e.kind.into(),
            category: e.category.map(|c| c.0),
            name: e.name.clone(),
            value: e.value.clone(),
            ms: e.ms,
            level_ms: e.level_ms,
            game: e.game,
            rules: e.rules.clone(),
            pages: pages.collect(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CategoryTime"))]
pub struct CategoryTimeDto {
    #[cfg_attr(test, ts(type = "number"))]
    pub id: i64,
    /// With its sub-categories.
    #[cfg_attr(test, ts(type = "number"))]
    pub total_ms: i64,
    /// Of this category alone.
    #[cfg_attr(test, ts(type = "number"))]
    pub own_ms: i64,
}

impl From<&CategoryTime> for CategoryTimeDto {
    fn from(c: &CategoryTime) -> Self {
        Self {
            id: c.id.0,
            total_ms: c.total_ms,
            own_ms: c.own_ms,
        }
    }
}

/// Used time of a range by category and productivity.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CategoriesOverview"))]
pub struct OverviewDto {
    pub categories: Vec<CategoryTimeDto>,
    #[cfg_attr(test, ts(type = "number"))]
    pub uncategorized_ms: i64,
    #[cfg_attr(test, ts(type = "number"))]
    pub private_ms: i64,
    /// Time of each level, "Focus work" first.
    #[cfg_attr(test, ts(type = "number[]"))]
    pub levels: Vec<i64>,
    #[cfg_attr(test, ts(type = "number"))]
    pub total_ms: i64,
    pub entries: Vec<EntryDto>,
    /// For a range of two days or more, each day up to today.
    pub days: Vec<CategoryDayDto>,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CategoryDay"))]
pub struct CategoryDayDto {
    pub day: String,
    pub categories: Vec<CategoryTimeDto>,
    #[cfg_attr(test, ts(type = "number"))]
    pub uncategorized_ms: i64,
    #[cfg_attr(test, ts(type = "number"))]
    pub private_ms: i64,
}

impl CategoryDayDto {
    pub fn new(day: String, shares: &Shares) -> Self {
        Self {
            day,
            categories: shares
                .categories
                .iter()
                .map(CategoryTimeDto::from)
                .collect(),
            uncategorized_ms: shares.uncategorized_ms,
            private_ms: shares.private_ms,
        }
    }
}

impl OverviewDto {
    pub fn new(shares: &Shares, entries: &[Entry]) -> Self {
        Self {
            categories: shares
                .categories
                .iter()
                .map(CategoryTimeDto::from)
                .collect(),
            uncategorized_ms: shares.uncategorized_ms,
            private_ms: shares.private_ms,
            levels: shares.levels.to_vec(),
            total_ms: shares.total_ms,
            entries: entries.iter().map(EntryDto::from).collect(),
            days: Vec::new(),
        }
    }
}

/// What the test box shows.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CategoryRuleTest"))]
pub struct RuleTestDto {
    #[cfg_attr(test, ts(type = "number | null"))]
    pub category: Option<i64>,
    #[cfg_attr(test, ts(type = "number"))]
    pub productivity: i64,
    #[cfg_attr(test, ts(type = "number | null"))]
    pub winner: Option<i64>,
    #[cfg_attr(test, ts(type = "number[]"))]
    pub others: Vec<i64>,
    /// Stored for the address typed (SPEC §7.6).
    pub genre: Option<String>,
}

impl From<&Outcome> for RuleTestDto {
    fn from(o: &Outcome) -> Self {
        Self {
            category: o.category.map(|c| c.0),
            productivity: o.productivity.level(),
            winner: o.winner,
            others: o.others.clone(),
            genre: None,
        }
    }
}
