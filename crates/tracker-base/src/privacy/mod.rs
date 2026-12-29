//! Privacy rules (SPEC §6): what a rule is, which rules match something and
//! which of them wins. The gate of the engine applies them before storage; the
//! store applies them to what is stored; the test box only shows them.
//!
//! A pattern is never logged.

use serde::{Deserialize, Serialize};

use crate::model::{AliasId, RuleId};
use crate::web::title::strip_counter;
use crate::web::url::{BROWSER_SITE, Normalized, QueryAllowlist, normalize};

mod pattern;
pub use pattern::normalize_pattern;

/// What a rule looks at, from the most specific.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum MatchType {
    /// One exact normalized URL.
    Url,
    /// `reddit.com` (that host) or `*.reddit.com` (it and all subdomains).
    Domain,
    /// A word in a window or tab title, in any app.
    Title,
    /// An exe name.
    App,
}

/// What a rule does with what it matches, from the most private.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum Level {
    /// Nothing is stored.
    Ignore,
    /// Only the alias is stored.
    Alias,
    /// Stored in full, shown only with the PIN.
    Hidden,
}

crate::model::db_text_enum!(MatchType {
    Url => "url", Domain => "domain", Title => "title", App => "app",
});
crate::model::db_text_enum!(Level { Ignore => "ignore", Alias => "alias", Hidden => "hidden" });

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub id: RuleId,
    pub match_type: MatchType,
    /// As [`normalize_pattern`] makes it.
    pub pattern: String,
    pub level: Level,
    /// The name of an alias rule; the cover name of a Hidden one.
    pub alias: Option<AliasId>,
    /// Of an ignore rule: keep the time as "Private time".
    pub record_duration: bool,
    /// Of an alias rule: the real names are stored too, apart, and come back
    /// when the rule is deleted. `None`: made before there was the choice.
    pub keep_name: Option<bool>,
}

/// The real names behind aliased time (SPEC §6.3). Empty is none.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeptName {
    pub exe_name: String,
    pub exe_path: String,
    pub description: String,
    pub title: String,
    pub site: String,
    pub url: String,
    /// It was "Private time" (an incognito window).
    pub private: bool,
}

/// What an incognito window records (SPEC §6.6).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Incognito {
    /// The browser and the time, as "Private browsing".
    #[default]
    TimeOnly,
    /// Nothing.
    NotTracked,
}

/// One thing to judge: an app with its window or tab, as it would be stored.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Subject {
    /// Lowercase file name.
    pub exe: String,
    pub title: String,
    /// The host of the page without `www.`; not of a browser's own pages.
    pub host: Option<String>,
    /// The normalized URL.
    pub url: Option<String>,
}

impl Subject {
    /// From names in clear: the URL is normalized and the title cut as it
    /// is when stored.
    pub fn of_page(exe: &str, title: &str, url: Option<&str>, allow: &QueryAllowlist) -> Self {
        let title = match url {
            Some(_) => strip_counter(title),
            None => title,
        };
        let page = url.and_then(|u| normalize(u, allow));
        let (host, url) = match page {
            Some(Normalized { site, url }) => ((site != BROWSER_SITE).then_some(site), url),
            None => (None, None),
        };
        Self {
            exe: exe.to_owned(),
            title: title.to_owned(),
            host,
            url,
        }
    }

    /// What the alias of a rule of `match_type` is remembered by; none for a
    /// title rule.
    pub fn address(&self, match_type: MatchType) -> Option<&str> {
        match match_type {
            MatchType::Url => self.url.as_deref(),
            MatchType::Domain => self.host.as_deref(),
            MatchType::App => Some(&self.exe),
            MatchType::Title => None,
        }
    }
}

/// The host a `domain` pattern is about, and whether subdomains count too.
fn domain_of(pattern: &str) -> (&str, bool) {
    match pattern.strip_prefix("*.") {
        Some(domain) => (domain, true),
        None => (pattern, false),
    }
}

impl Rule {
    pub fn matches(&self, s: &Subject) -> bool {
        match self.match_type {
            MatchType::Url => s.url.as_deref() == Some(self.pattern.as_str()),
            MatchType::Domain => {
                let (domain, subdomains) = domain_of(&self.pattern);
                s.host.as_deref().is_some_and(|host| {
                    host == domain
                        || subdomains
                            && host
                                .strip_suffix(domain)
                                .is_some_and(|rest| rest.ends_with('.'))
                })
            }
            MatchType::Title => s
                .title
                .to_lowercase()
                .contains(&self.pattern.to_lowercase()),
            MatchType::App => s.exe == self.pattern,
        }
    }

    /// What the alias of this rule is remembered by, for what it matched:
    /// its own domain for a site rule (whatever the subdomain, so that
    /// deleting it can give the time back), else [`Subject::address`].
    pub fn address<'a>(&'a self, subject: &'a Subject) -> Option<&'a str> {
        match self.match_type {
            MatchType::Domain => Some(domain_of(&self.pattern).0),
            other => subject.address(other),
        }
    }

    /// The order of precedence, smallest first: the more specific type, the
    /// longer domain, the more private level.
    fn rank(&self) -> (MatchType, std::cmp::Reverse<usize>, Level, i64) {
        let domain_len = match self.match_type {
            MatchType::Domain => domain_of(&self.pattern).0.len(),
            _ => 0,
        };
        (
            self.match_type,
            std::cmp::Reverse(domain_len),
            self.level,
            self.id.0,
        )
    }
}

/// The rules there are.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Rules(Vec<Rule>);

impl Rules {
    pub fn new(mut rules: Vec<Rule>) -> Self {
        rules.sort_by_key(Rule::rank);
        Self(rules)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Rule> {
        self.0.iter()
    }

    /// The rule that decides about `s`, if any.
    pub fn winner(&self, s: &Subject) -> Option<&Rule> {
        self.0.iter().find(|r| r.matches(s))
    }

    /// Every rule that matches, the winner first.
    pub fn matching(&self, s: &Subject) -> Vec<&Rule> {
        self.0.iter().filter(|r| r.matches(s)).collect()
    }
}

#[cfg(test)]
mod tests;
