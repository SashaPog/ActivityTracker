//! Prod and dev flavours (SPEC §0, §7.1, §10.1): one per Tauri identifier,
//! each with its own data dir, single-instance lock, native host name and
//! named pipe, so the installed app and a development build never share
//! data.

/// The installed app used daily.
pub const PROD_IDENTIFIER: &str = "com.hourprint.app";
/// `pnpm tauri dev` (the `tauri.dev.conf.json` overlay).
pub const DEV_IDENTIFIER: &str = "com.hourprint.app.dev";

/// What the identifiers and the native host began with up to 0.7.0, when the
/// app was called Activity Tracker, and what they begin with now.
const OLD_PREFIX: &str = "com.activitytracker.";
const PREFIX: &str = "com.hourprint.";

/// The name of the app for people.
pub const APP_NAME: &str = "Hourprint";
/// The app's own program, the same in every flavour.
pub const APP_EXE: &str = "hourprint.exe";

/// Extension IDs (§7.1), derived from the public `key` in the extension
/// manifests (first 32 hex digits of its SHA-256, mapped `0-f` → `a-p`).
pub const PROD_EXTENSION_ID: &str = "egnhcmfflkbnaklomgapkgdhcfpghbkb";
pub const DEV_EXTENSION_ID: &str = "fmfgnfafdjfgjmpdknnoildfbpiigbod";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flavour {
    Prod,
    Dev,
}

/// An identifier or a host name as it was up to 0.7.0: old data and
/// registry keys are found by it.
pub fn old_name(name: &str) -> Option<String> {
    let rest = name.strip_prefix(PREFIX)?;
    Some(format!("{OLD_PREFIX}{rest}"))
}

impl Flavour {
    /// The flavour of a Tauri identifier: the dev identifier and those below
    /// it (`….dev.measure`, the build `pnpm perf` measures) are dev, any
    /// other one prod (so an unexpected identifier gets prod's caution).
    pub fn from_identifier(identifier: &str) -> Self {
        let below = identifier.strip_prefix(DEV_IDENTIFIER);
        if below.is_some_and(|rest| rest.is_empty() || rest.starts_with('.')) {
            Flavour::Dev
        } else {
            Flavour::Prod
        }
    }

    pub fn identifier(self) -> &'static str {
        match self {
            Flavour::Prod => PROD_IDENTIFIER,
            Flavour::Dev => DEV_IDENTIFIER,
        }
    }

    /// Native Messaging host name (§7.1).
    pub fn host_name(self) -> &'static str {
        match self {
            Flavour::Prod => "com.hourprint.host",
            Flavour::Dev => "com.hourprint.host.dev",
        }
    }

    /// The extension ID of this flavour, fixed by the `key` in its manifest
    /// (§7.1): `browser-extension/` is prod, the generated
    /// `browser-extension-dev/` is dev.
    pub fn extension_id(self) -> &'static str {
        match self {
            Flavour::Prod => PROD_EXTENSION_ID,
            Flavour::Dev => DEV_EXTENSION_ID,
        }
    }

    /// The `allowed_origins` entry of this flavour's host manifest.
    pub fn extension_origin(self) -> String {
        format!("chrome-extension://{}/", self.extension_id())
    }

    /// The flavour of a Native Messaging caller, from the origin the browser
    /// passes as the host's first argument (`chrome-extension://<ID>/`).
    /// `None` for any other caller (§7.1: the host exits then).
    pub fn from_origin(origin: &str) -> Option<Self> {
        let id = origin.strip_prefix("chrome-extension://")?;
        let id = id.strip_suffix('/').unwrap_or(id);
        [Flavour::Prod, Flavour::Dev]
            .into_iter()
            .find(|f| f.extension_id() == id)
    }

    /// The host ⇄ app pipe for the user with SID `sid` (§7.1).
    pub fn pipe_name(self, sid: &str) -> String {
        match self {
            Flavour::Prod => format!(r"\\.\pipe\hourprint-{sid}"),
            Flavour::Dev => format!(r"\\.\pipe\hourprint-dev-{sid}"),
        }
    }

    /// The marker shown in the title and tray tooltip, if any.
    pub fn label(self) -> Option<&'static str> {
        match self {
            Flavour::Prod => None,
            Flavour::Dev => Some("DEV"),
        }
    }

    /// Only prod registers autostart (§10).
    pub fn allows_autostart(self) -> bool {
        self == Flavour::Prod
    }

    /// A debug build must not run as prod, so development never writes to
    /// the data used daily (§0).
    pub fn may_start(self, debug_build: bool) -> bool {
        !(debug_build && self == Flavour::Prod)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers_map_to_flavours() {
        assert_eq!(Flavour::from_identifier(PROD_IDENTIFIER), Flavour::Prod);
        assert_eq!(Flavour::from_identifier(DEV_IDENTIFIER), Flavour::Dev);
        assert_eq!(Flavour::from_identifier("something.else"), Flavour::Prod);
        let below = |s: &str| Flavour::from_identifier(&format!("{DEV_IDENTIFIER}{s}"));
        assert_eq!(below(".measure"), Flavour::Dev);
        assert_eq!(below("elopment"), Flavour::Prod);
        for f in [Flavour::Prod, Flavour::Dev] {
            assert_eq!(Flavour::from_identifier(f.identifier()), f);
        }
    }

    #[test]
    fn old_names_are_those_of_0_7_0() {
        let old = |name: &str| old_name(name);
        assert_eq!(
            old(PROD_IDENTIFIER).as_deref(),
            Some("com.activitytracker.app")
        );
        assert_eq!(
            old(DEV_IDENTIFIER).as_deref(),
            Some("com.activitytracker.app.dev")
        );
        assert_eq!(
            old(Flavour::Prod.host_name()).as_deref(),
            Some("com.activitytracker.host")
        );
        assert_eq!(old("something.else"), None);
    }

    #[test]
    fn names_differ_per_flavour() {
        let sid = "S-1-5-21-1";
        assert_eq!(Flavour::Prod.host_name(), "com.hourprint.host");
        assert_eq!(Flavour::Dev.host_name(), "com.hourprint.host.dev");
        assert_eq!(
            Flavour::Prod.pipe_name(sid),
            r"\\.\pipe\hourprint-S-1-5-21-1"
        );
        assert_eq!(
            Flavour::Dev.pipe_name(sid),
            r"\\.\pipe\hourprint-dev-S-1-5-21-1"
        );
        assert_eq!(Flavour::Prod.label(), None);
        assert_eq!(Flavour::Dev.label(), Some("DEV"));
    }

    #[test]
    fn origins_map_to_flavours() {
        for f in [Flavour::Prod, Flavour::Dev] {
            assert_eq!(Flavour::from_origin(&f.extension_origin()), Some(f));
            let bare = format!("chrome-extension://{}", f.extension_id());
            assert_eq!(Flavour::from_origin(&bare), Some(f));
        }
        assert_ne!(PROD_EXTENSION_ID, DEV_EXTENSION_ID);
        for other in [
            "",
            "chrome-extension://aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/",
            "moz-extension://egnhcmfflkbnaklomgapkgdhcfpghbkb/",
            "egnhcmfflkbnaklomgapkgdhcfpghbkb",
            "chrome-extension://egnhcmfflkbnaklomgapkgdhcfpghbkb/x",
        ] {
            assert_eq!(Flavour::from_origin(other), None, "{other}");
        }
    }

    #[test]
    fn only_prod_autostarts_and_debug_builds_never_run_as_prod() {
        assert!(Flavour::Prod.allows_autostart());
        assert!(!Flavour::Dev.allows_autostart());
        assert!(!Flavour::Prod.may_start(true));
        assert!(Flavour::Prod.may_start(false));
        assert!(Flavour::Dev.may_start(true));
        assert!(Flavour::Dev.may_start(false));
    }
}
