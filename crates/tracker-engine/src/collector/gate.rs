//! The privacy gate (SPEC §6): the only way from a name in clear to the
//! database.
//!
//! [`clear`] is the only function that makes a [`Cleared`], and the
//! [`super::dictionary::Dictionary`] gives ids to nothing else. So code that
//! skips the gate doesn't compile. It always runs, also without any rule.
//!
//! So far it handles incognito windows; rules follow in phase 6.

use tracker_base::draft::Names;

/// Names that may be stored.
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
    private: bool,
}

impl<'a> Cleared<'a> {
    pub fn names(&self) -> &Names<'a> {
        &self.names
    }

    /// "Private time": only that it is private may be shown.
    pub fn is_private(&self) -> bool {
        self.private
    }
}

/// Takes out what must not be stored. Incognito / InPrivate: the browser,
/// nothing else (SPEC §6.6).
pub fn clear(mut names: Names<'_>) -> Cleared<'_> {
    let private = names.incognito;
    if private {
        names.title = "".into();
        names.url = None;
    }
    Cleared { names, private }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn of_an_incognito_window_only_the_app_is_left() {
        let mut names = Names {
            exe_name: "chrome.exe".into(),
            exe_path: "".into(),
            description: None,
            title: "Secret".into(),
            url: Some("https://secret.example/".into()),
            incognito: false,
        };
        let open = clear(names.clone());
        assert_eq!((open.names(), open.is_private()), (&names, false));

        names.incognito = true;
        let cleared = clear(names);
        assert!(cleared.is_private());
        assert_eq!(cleared.names().exe_name, "chrome.exe");
        assert_eq!(cleared.names().title, "");
        assert_eq!(cleared.names().url, None);
    }
}
