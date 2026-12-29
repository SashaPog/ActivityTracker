//! The privacy gate (SPEC §6): the only way from a name in clear to the
//! database.
//!
//! [`clear`] is the only function that makes a [`Cleared`], and the
//! [`super::dictionary::Dictionary`] gives ids to nothing else. So code that
//! skips the gate doesn't compile. It always runs, also without any rule.
//!
//! What it does per level is the table of SPEC §6.3.

use tracker_base::draft::Names;
use tracker_base::model::{AddrHash, AliasId, RuleId};
use tracker_base::privacy::{Incognito, Level, MatchType, Rule, Rules, Subject};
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
    pub hash: Option<AddrHash>,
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
    marks: Marks,
    real: Option<Box<Real<'a>>>,
}

/// The names an alias rule keeps apart (SPEC §6.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Real<'a> {
    pub rule: RuleId,
    pub names: Names<'a>,
    /// Without the rule they would be "Private time" (an incognito window).
    pub private: bool,
}

impl Real<'_> {
    pub fn to_owned(&self) -> Real<'static> {
        Real {
            rule: self.rule,
            names: self.names.to_owned(),
            private: self.private,
        }
    }
}

/// How cleared names are stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Marks {
    /// False: the app may not be stored, nor anything about it.
    pub app_kept: bool,
    /// "Private time": only that it is private may be shown.
    pub private: bool,
    pub alias: Option<Alias>,
    /// The Hidden rule that covers these names on screen.
    pub hidden: Option<RuleId>,
}

impl<'a> Cleared<'a> {
    /// What may be stored of the names. The exe is always there, for the
    /// idle rules of the app; whether it may be stored says
    /// [`Marks::app_kept`].
    pub fn names(&self) -> &Names<'a> {
        &self.names
    }

    /// False: nothing at all is stored, not even the time.
    pub fn is_recorded(&self) -> bool {
        self.recorded
    }

    pub fn marks(&self) -> Marks {
        self.marks
    }

    /// For [`super::dictionary::Dictionary`] only: these go to `kept_names`.
    pub fn real(&self) -> Option<&Real<'a>> {
        self.real.as_deref()
    }

    fn all(names: Names<'a>) -> Self {
        Self {
            names,
            recorded: true,
            marks: Marks {
                app_kept: true,
                private: false,
                alias: None,
                hidden: None,
            },
            real: None,
        }
    }

    /// Without title and address.
    fn bare(mut self) -> Self {
        self.names.title = "".into();
        self.names.url = None;
        self.names.genre = None;
        self.marks.hidden = None;
        self
    }

    /// "Private time" with no app; kept in the database or not.
    fn private_time(names: Names<'a>, recorded: bool) -> Self {
        let mut cleared = Self::all(names).bare();
        cleared.recorded = recorded;
        cleared.marks.app_kept = false;
        cleared.marks.private = true;
        cleared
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
        (Level::Hidden, _) => {
            let mut cleared = Cleared::all(names);
            cleared.marks.hidden = Some(rule.id);
            cleared
        }
    }
}

fn aliased<'a>(
    names: Names<'a>,
    rule: &Rule,
    alias: AliasId,
    subject: &Subject,
    salt: &Salt,
) -> Cleared<'a> {
    let hash = rule.address(subject).map(|a| AddrHash(salt.digest(a)));
    let real = (rule.keep_name == Some(true)).then(|| {
        Box::new(Real {
            rule: rule.id,
            names: names.clone(),
            private: false,
        })
    });
    let mut cleared = Cleared::all(names).bare();
    cleared.real = real;
    cleared.marks.app_kept = rule.match_type != MatchType::App;
    cleared.marks.alias = Some(Alias { id: alias, hash });
    cleared
}

/// An incognito window: the browser and the time, or nothing. A rule that
/// keeps less wins.
fn of_incognito(cleared: Cleared<'_>, mode: Incognito) -> Cleared<'_> {
    if mode == Incognito::NotTracked {
        return Cleared {
            recorded: false,
            real: None,
            ..cleared.bare()
        };
    }
    let mut cleared = cleared.bare();
    cleared.marks.private = cleared.marks.alias.is_none();
    // Of an incognito window only the app may be kept, rule or not.
    if let Some(real) = cleared.real.as_mut() {
        real.names.title = "".into();
        real.names.url = None;
        real.names.genre = None;
        real.private = true;
    }
    cleared
}

#[cfg(test)]
mod tests;
