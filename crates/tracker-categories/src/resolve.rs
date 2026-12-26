//! Which rule wins (SPEC §5.3.2). Pure: rules and an activity in, the result
//! out.

use std::cmp::Reverse;
use std::collections::HashMap;

use tracker_base::model::CategoryId;

use crate::model::{MatchType, Outcome, Productivity, Rule, Subject};

/// The rules in the order of precedence, ready to match.
#[derive(Debug, Clone, Default)]
pub struct Rules {
    /// With the lowercase forms of the texts that are compared case-blind.
    rules: Vec<Ready>,
    /// The default productivity of each category.
    defaults: HashMap<CategoryId, Productivity>,
}

#[derive(Debug, Clone)]
struct Ready {
    rule: Rule,
    pattern_lower: String,
    title_lower: Option<String>,
}

/// An activity with its title in lowercase, so that each rule does not do it
/// again.
struct Lowered<'a> {
    subject: &'a Subject,
    title: String,
}

/// Higher rank, then the narrower condition (a longer domain or URL start,
/// then "title contains"), then the lower id.
fn precedence(rule: &Rule) -> impl Ord + use<> {
    let length = match rule.match_type {
        MatchType::Domain | MatchType::UrlPrefix => rule.pattern.len(),
        _ => 0,
    };
    (
        Reverse(rule.rank),
        Reverse(rule.match_type),
        Reverse(length),
        Reverse(rule.title_contains.is_some()),
        rule.id,
    )
}

impl Ready {
    fn new(rule: Rule) -> Self {
        Self {
            pattern_lower: rule.pattern.to_lowercase(),
            title_lower: rule.title_contains.as_deref().map(str::to_lowercase),
            rule,
        }
    }

    fn matches(&self, s: &Lowered<'_>) -> bool {
        let narrowed = self
            .title_lower
            .as_deref()
            .is_none_or(|t| s.title.contains(t));
        narrowed && self.condition(s)
    }

    fn condition(&self, s: &Lowered<'_>) -> bool {
        let pattern = self.rule.pattern.as_str();
        let subject = s.subject;
        match self.rule.match_type {
            MatchType::AppKind => subject.kind.as_str() == pattern,
            MatchType::App => subject.exe == pattern,
            MatchType::Title => s.title.contains(&self.pattern_lower),
            MatchType::Domain => subject.host.as_deref().is_some_and(|h| under(h, pattern)),
            MatchType::Genre => subject
                .genre
                .as_deref()
                .is_some_and(|g| g.to_lowercase() == self.pattern_lower),
            MatchType::UrlPrefix => subject
                .url
                .as_deref()
                .is_some_and(|u| u.starts_with(pattern)),
        }
    }
}

/// `host` is `domain` or one of its subdomains.
fn under(host: &str, domain: &str) -> bool {
    host.strip_suffix(domain)
        .is_some_and(|rest| rest.is_empty() || rest.ends_with('.'))
}

impl Rules {
    pub fn new(mut rules: Vec<Rule>, defaults: HashMap<CategoryId, Productivity>) -> Self {
        rules.retain(|r| r.enabled);
        rules.sort_by_key(precedence);
        Self {
            rules: rules.into_iter().map(Ready::new).collect(),
            defaults,
        }
    }

    /// The category of the first matching rule that sets one. The
    /// productivity of the first that sets one, unless that rule comes after
    /// the category's: then the category's default.
    pub fn resolve(&self, subject: &Subject) -> Outcome {
        let lowered = Lowered {
            subject,
            title: subject.title.to_lowercase(),
        };
        let matched: Vec<&Rule> = self
            .rules
            .iter()
            .filter(|r| r.matches(&lowered))
            .map(|r| &r.rule)
            .collect();
        let category = matched.iter().position(|r| r.category.is_some());
        let productivity = matched.iter().position(|r| r.productivity.is_some());
        let own = productivity.filter(|&p| category.is_none_or(|c| p <= c));
        let winner = category.or(own);
        let id_at = |i: usize| matched.get(i).map(|r| r.id);
        let category_id = category.and_then(|i| matched.get(i)?.category);
        let fallback = category_id
            .and_then(|c| self.defaults.get(&c).copied())
            .unwrap_or_default();
        Outcome {
            category: category_id,
            productivity: own
                .and_then(|i| matched.get(i)?.productivity)
                .unwrap_or(fallback),
            winner: winner.and_then(id_at),
            others: (0..matched.len())
                .filter(|&i| Some(i) != winner)
                .filter_map(id_at)
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests;
