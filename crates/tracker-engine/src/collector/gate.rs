//! The privacy gate (SPEC §6): the only way from a name in clear to the
//! database.
//!
//! [`clear`] is the only function that makes a [`Cleared`], and the
//! [`super::dictionary::Dictionary`] gives ids to nothing else. So code that
//! skips the gate doesn't compile. It always runs, also without any rule.
//!
//! What it does per level is the table of SPEC §6.3.

use tracker_base::draft::Names;
use tracker_base::model::{AliasId, RuleId};
use tracker_base::privacy::{Incognito, Level, Rule, Rules, Subject};
use tracker_base::web::url::QueryAllowlist;
use tracker_store::salt::Salt;

/// What the gate goes by.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Policy {
    pub rules: Rules,
    pub salt: Salt,
    /// "Everything now = Private time" (SPEC §6.6).
    pub private_mode: bool,
    pub incognito: Incognito,
    /// Query keys kept per domain (SPEC §5.1).
    pub allowlist: QueryAllowlist,
}

/// The alias of an aliased sample.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Alias {
    pub id: AliasId,
    /// Of the address the rule matched; none for a title rule.
    pub hash: Option<[u8; 32]>,
}

/// Names that may be stored, and how.
///
/// Only the gate can make one:
///
/// ```compile_fail,E0451
/// use tracker_base::draft::{Draft, Names};
/// use tracker_engine::collector::gate::Cleared;
/// fn around_the_gate(names: Names<'_>) -> Cleared<'_> {
///     Cleared { names, private: false }
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cleared<'a> {
    names: Names<'a>,
    recorded: bool,
    app_kept: bool,
    private: bool,
    alias: Option<Alias>,
    hidden: Option<RuleId>,
}

impl<'a> Cleared<'a> {
    /// What may be stored of the names. The exe is always there, for the
    /// idle rules of the app; whether it may be stored says
    /// [`Self::app_kept`].
    pub fn names(&self) -> &Names<'a> {
        &self.names
    }

    /// False: nothing at all is stored, not even the time.
    pub fn is_recorded(&self) -> bool {
        self.recorded
    }

    pub fn app_kept(&self) -> bool {
        self.app_kept
    }

    /// "Private time": only that it is private may be shown.
    pub fn is_private(&self) -> bool {
        self.private
    }

    pub fn alias(&self) -> Option<Alias> {
        self.alias
    }

    /// The Hidden rule that covers these names on screen.
    pub fn hidden_by(&self) -> Option<RuleId> {
        self.hidden
    }

    fn all(names: Names<'a>) -> Self {
        Self {
            names,
            recorded: true,
            app_kept: true,
            private: false,
            alias: None,
            hidden: None,
        }
    }

    /// Without title and address.
    fn bare(mut self) -> Self {
        self.names.title = "".into();
        self.names.url = None;
        self.hidden = None;
        self
    }

    /// "Private time" with no app; kept in the database or not.
    fn private_time(names: Names<'a>, recorded: bool) -> Self {
        Self {
            recorded,
            app_kept: false,
            private: true,
            ..Self::all(names).bare()
        }
    }
}

/// Takes out what must not be stored.
pub fn clear<'a>(names: Names<'a>, policy: &Policy) -> Cleared<'a> {
    if policy.private_mode {
        return Cleared::private_time(names, true);
    }
    let incognito = names.incognito;
    let cleared = apply_rules(names, policy);
    if incognito {
        of_incognito(cleared, policy.incognito)
    } else {
        cleared
    }
}

fn apply_rules<'a>(names: Names<'a>, policy: &Policy) -> Cleared<'a> {
    if policy.rules.is_empty() {
        return Cleared::all(names);
    }
    let subject = Subject::of_page(
        &names.exe_name,
        &names.title,
        names.url.as_deref(),
        &policy.allowlist,
    );
    let Some(rule) = policy.rules.winner(&subject) else {
        return Cleared::all(names);
    };
    match (rule.level, rule.alias) {
        (Level::Ignore, _) => Cleared::private_time(names, rule.record_duration),
        (Level::Alias, Some(alias)) => aliased(names, rule, alias, &subject, &policy.salt),
        // An alias rule without its alias can't be stored as anything.
        (Level::Alias, None) => Cleared::private_time(names, true),
        (Level::Hidden, _) => Cleared {
            hidden: Some(rule.id),
            ..Cleared::all(names)
        },
    }
}

fn aliased<'a>(
    names: Names<'a>,
    rule: &Rule,
    alias: AliasId,
    subject: &Subject,
    salt: &Salt,
) -> Cleared<'a> {
    let hash = subject.address(rule.match_type).map(|a| salt.digest(a));
    Cleared {
        app_kept: rule.match_type != tracker_base::privacy::MatchType::App,
        alias: Some(Alias { id: alias, hash }),
        ..Cleared::all(names).bare()
    }
}

/// An incognito window: the browser and the time, or nothing. A rule that
/// keeps less wins.
fn of_incognito(cleared: Cleared<'_>, mode: Incognito) -> Cleared<'_> {
    if mode == Incognito::NotTracked {
        return Cleared {
            recorded: false,
            ..cleared.bare()
        };
    }
    let private = cleared.alias.is_none();
    Cleared {
        private,
        ..cleared.bare()
    }
}

#[cfg(test)]
mod tests;
