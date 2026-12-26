//! The changes a user makes to the tree and the rules, as edits of a [`Tree`]
//! in memory: the preview and the save go by the same code.

use tracker_base::error::Error;
use tracker_base::model::CategoryId;
use tracker_base::privacy::{MatchType as PrivacyMatch, normalize_pattern};
use tracker_base::web::url::QueryAllowlist;
use tracker_store::Result;

use crate::model::{Category, MatchType, Productivity, Rule};
use crate::tree::Tree;

/// The longest category name and "title contains", in characters.
const MAX_NAME: usize = 80;

/// A rule as typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleDraft {
    /// `None`: a new rule.
    pub id: Option<i64>,
    pub match_type: MatchType,
    pub pattern: String,
    pub title_contains: Option<String>,
    pub category: Option<CategoryId>,
    pub productivity: Option<Productivity>,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    AddCategory {
        parent: Option<CategoryId>,
        name: String,
        color: String,
        productivity: Productivity,
    },
    EditCategory {
        id: CategoryId,
        name: String,
        color: String,
        productivity: Productivity,
    },
    /// Under `parent`, as the `index`th of its children.
    MoveCategory {
        id: CategoryId,
        parent: Option<CategoryId>,
        index: usize,
    },
    /// Its time goes `to` another category, or is decided again without it.
    DeleteCategory {
        id: CategoryId,
        to: Option<CategoryId>,
    },
    SaveRule(RuleDraft),
    /// Several at once, as assigning several entries does.
    SaveRules(Vec<RuleDraft>),
    DeleteRule(i64),
    /// "Move this rule up": above the rules it conflicts with.
    MoveRuleUp {
        id: i64,
        others: Vec<i64>,
    },
    /// The seeded categories take their first colors again.
    ResetColors,
}

/// The seeded categories' colors (migration 007), by id.
const DEFAULT_COLORS: [(i64, &str); 11] = [
    (1, "#8b5cf6"),
    (2, "#a78bfa"),
    (3, "#c4b5fd"),
    (4, "#a3e635"),
    (5, "#16a34a"),
    (6, "#f472b6"),
    (7, "#fb7185"),
    (8, "#e879f9"),
    (9, "#f9a8d4"),
    (10, "#ef4444"),
    (11, "#b08968"),
];

fn reset_colors(categories: &mut [Category]) {
    for category in categories {
        if let Some((_, color)) = DEFAULT_COLORS.iter().find(|d| d.0 == category.id.0) {
            category.color = (*color).to_owned();
        }
    }
}

fn invalid(key: &'static str, reason: &'static str) -> tracker_store::StoreError {
    Error::InvalidSetting { key, reason }.into()
}

/// Trimmed, 1 to [`MAX_NAME`] characters.
fn name_of(key: &'static str, typed: &str) -> Result<String> {
    let name = typed.trim();
    if name.is_empty() || name.chars().count() > MAX_NAME {
        return Err(invalid(key, "1 to 80 characters"));
    }
    Ok(name.to_owned())
}

/// `#rrggbb`, lowercase.
fn color_of(typed: &str) -> Result<String> {
    let hex = typed.strip_prefix('#').unwrap_or_default();
    if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(invalid("color", "a color is #rrggbb"));
    }
    Ok(typed.to_ascii_lowercase())
}

/// The stored form of a pattern.
fn pattern_of(match_type: MatchType, typed: &str, allow: &QueryAllowlist) -> Result<String> {
    let as_privacy = match match_type {
        MatchType::App => PrivacyMatch::App,
        MatchType::Domain => PrivacyMatch::Domain,
        MatchType::UrlPrefix => PrivacyMatch::Url,
        MatchType::Title => PrivacyMatch::Title,
        MatchType::Genre => return name_of("pattern", typed),
        MatchType::AppKind if typed == "game" => return Ok(typed.to_owned()),
        MatchType::AppKind => return Err(invalid("pattern", "the kind of a rule is game")),
    };
    // A site rule always takes its subdomains, so "*." says nothing.
    let typed = match match_type {
        MatchType::Domain => typed.trim().trim_start_matches("*."),
        _ => typed,
    };
    normalize_pattern(as_privacy, typed, allow).map_err(|reason| invalid("pattern", reason))
}

/// The smallest id above all of `ids`.
fn next_id(ids: impl Iterator<Item = i64>) -> i64 {
    ids.max().unwrap_or(0) + 1
}

impl Tree {
    /// Makes the change, or says why it can't be made and changes nothing.
    /// `allow`: the query keys that stored URLs keep.
    pub fn apply(&mut self, change: &Change, allow: &QueryAllowlist) -> Result<()> {
        match change {
            Change::AddCategory {
                parent,
                name,
                color,
                productivity,
            } => self.add_category(*parent, name, color, *productivity),
            Change::EditCategory {
                id,
                name,
                color,
                productivity,
            } => self.edit_category(*id, name, color, *productivity),
            Change::MoveCategory { id, parent, index } => self.move_category(*id, *parent, *index),
            Change::DeleteCategory { id, to } => self.delete_category(*id, *to),
            Change::SaveRule(draft) => self.save_rule(draft, allow),
            // A failed one leaves nothing to write.
            Change::SaveRules(drafts) => drafts.iter().try_for_each(|d| self.save_rule(d, allow)),
            Change::DeleteRule(id) => self.delete_rule(*id),
            Change::MoveRuleUp { id, others } => self.move_rule_up(*id, others),
            Change::ResetColors => {
                reset_colors(&mut self.categories);
                Ok(())
            }
        }
    }

    fn known(&self, id: Option<CategoryId>) -> Result<()> {
        match id {
            Some(id) if self.category(id).is_none() => Err(Error::NotFound("category").into()),
            _ => Ok(()),
        }
    }

    fn category_mut(&mut self, id: CategoryId) -> Result<&mut Category> {
        let found = self.categories.iter_mut().find(|c| c.id == id);
        found.ok_or_else(|| Error::NotFound("category").into())
    }

    fn siblings(&self, parent: Option<CategoryId>) -> impl Iterator<Item = &Category> {
        self.categories.iter().filter(move |c| c.parent == parent)
    }

    fn add_category(
        &mut self,
        parent: Option<CategoryId>,
        name: &str,
        color: &str,
        productivity: Productivity,
    ) -> Result<()> {
        self.known(parent)?;
        let category = Category {
            id: CategoryId(next_id(self.categories.iter().map(|c| c.id.0))),
            parent,
            name: name_of("name", name)?,
            color: color_of(color)?,
            productivity,
            sort: next_id(self.siblings(parent).map(|c| c.sort)),
        };
        self.categories.push(category);
        Ok(())
    }

    fn edit_category(
        &mut self,
        id: CategoryId,
        name: &str,
        color: &str,
        productivity: Productivity,
    ) -> Result<()> {
        let (name, color) = (name_of("name", name)?, color_of(color)?);
        let category = self.category_mut(id)?;
        category.name = name;
        category.color = color;
        category.productivity = productivity;
        Ok(())
    }

    /// Whether `id` is `under` or one of its descendants.
    fn holds(&self, under: CategoryId, id: CategoryId) -> bool {
        let mut at = Some(id);
        for _ in 0..=self.categories.len() {
            match at {
                Some(c) if c == under => return true,
                Some(c) => at = self.category(c).and_then(|c| c.parent),
                None => return false,
            }
        }
        true
    }

    fn move_category(
        &mut self,
        id: CategoryId,
        parent: Option<CategoryId>,
        index: usize,
    ) -> Result<()> {
        self.known(parent)?;
        if parent.is_some_and(|p| self.holds(id, p)) {
            return Err(invalid("parent", "a category can't be inside itself"));
        }
        self.category_mut(id)?.parent = parent;
        let mut order: Vec<(i64, CategoryId)> = self
            .siblings(parent)
            .filter(|c| c.id != id)
            .map(|c| (c.sort, c.id))
            .collect();
        order.sort_by_key(|&(sort, c)| (sort, c.0));
        order.insert(index.min(order.len()), (0, id));
        for (sort, (_, sibling)) in (0..).zip(order) {
            self.category_mut(sibling)?.sort = sort;
        }
        Ok(())
    }

    /// Children move one level up; rules and time go as `to` says
    /// (SPEC §5.3.5).
    fn delete_category(&mut self, id: CategoryId, to: Option<CategoryId>) -> Result<()> {
        self.known(to)?;
        if to == Some(id) {
            return Err(invalid("to", "the category is being deleted"));
        }
        let parent = self.category_mut(id)?.parent;
        self.categories.retain(|c| c.id != id);
        for child in self.categories.iter_mut().filter(|c| c.parent == Some(id)) {
            child.parent = parent;
        }
        for rule in self.rules.iter_mut().filter(|r| r.category == Some(id)) {
            rule.category = to;
        }
        self.rules
            .retain(|r| r.category.is_some() || r.productivity.is_some());
        Ok(())
    }

    fn save_rule(&mut self, draft: &RuleDraft, allow: &QueryAllowlist) -> Result<()> {
        self.known(draft.category)?;
        if draft.category.is_none() && draft.productivity.is_none() {
            return Err(invalid("rule", "a rule sets a category or a productivity"));
        }
        let title = draft.title_contains.as_deref().map(str::trim);
        let title = match title.filter(|t| !t.is_empty()) {
            Some(t) => Some(name_of("title_contains", t)?),
            None => None,
        };
        let mut rule = Rule {
            id: next_id(self.rules.iter().map(|r| r.id)),
            match_type: draft.match_type,
            pattern: pattern_of(draft.match_type, &draft.pattern, allow)?,
            title_contains: title,
            category: draft.category,
            productivity: draft.productivity,
            rank: 0,
            enabled: draft.enabled,
        };
        if let Some(id) = draft.id {
            let old = self.rules.iter().find(|r| r.id == id);
            let old = old.ok_or(Error::NotFound("rule"))?;
            (rule.id, rule.rank) = (id, old.rank);
        }
        // A rule that looks at the same replaces the old one (SPEC §9.5).
        self.rules
            .retain(|r| r.id != rule.id && !same_condition(r, &rule));
        self.rules.push(rule);
        self.rules.sort_by_key(|r| r.id);
        Ok(())
    }

    fn delete_rule(&mut self, id: i64) -> Result<()> {
        let before = self.rules.len();
        self.rules.retain(|r| r.id != id);
        if self.rules.len() == before {
            return Err(Error::NotFound("rule").into());
        }
        Ok(())
    }

    fn move_rule_up(&mut self, id: i64, others: &[i64]) -> Result<()> {
        let conflicting = self.rules.iter().filter(|r| others.contains(&r.id));
        let above = next_id(conflicting.map(|r| r.rank));
        let rule = self.rules.iter_mut().find(|r| r.id == id);
        rule.ok_or(Error::NotFound("rule"))?.rank = above;
        Ok(())
    }
}

fn same_condition(a: &Rule, b: &Rule) -> bool {
    let title = |r: &Rule| r.title_contains.as_deref().map(str::to_lowercase);
    a.match_type == b.match_type
        && a.pattern.to_lowercase() == b.pattern.to_lowercase()
        && title(a) == title(b)
}

#[cfg(test)]
mod tests;
