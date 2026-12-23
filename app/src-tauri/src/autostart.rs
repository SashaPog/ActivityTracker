//! Start with Windows (SPEC §10, task 3.8): `tauri-plugin-autostart` writes
//! the HKCU Run key with `--minimized`, so the app starts in the tray. Prod
//! only: the dev flavour never registers the plugin and these commands
//! refuse there.

use serde::Serialize;
use tauri::{AppHandle, Manager};
use tauri_plugin_autostart::ManagerExt;
use tracker_base::flavour::Flavour;

use crate::commands::{CmdResult, CommandError, blocking};

/// The argument autostart passes; the app then opens no window.
pub const MINIMIZED_ARG: &str = "--minimized";

/// True if `args` (the process arguments) ask to start in the tray only.
pub fn starts_minimized<I, S>(args: I) -> bool
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    args.into_iter().any(|a| a.as_ref() == MINIMIZED_ARG)
}

/// `available` is false in the dev flavour (no toggle there).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "Autostart"))]
pub struct AutostartDto {
    pub available: bool,
    pub enabled: bool,
}

/// The status in `flavour`; `enabled` asks the OS (prod only).
pub fn status_in(
    flavour: Flavour,
    enabled: impl FnOnce() -> Result<bool, String>,
) -> Result<AutostartDto, CommandError> {
    if !flavour.allows_autostart() {
        return Ok(AutostartDto {
            available: false,
            enabled: false,
        });
    }
    Ok(AutostartDto {
        available: true,
        enabled: enabled().map_err(CommandError::Internal)?,
    })
}

/// Turns autostart on or off with `apply`; refused in dev before `apply`
/// runs, so a dev build never touches the Run key.
pub fn set_in(
    flavour: Flavour,
    on: bool,
    apply: impl FnOnce(bool) -> Result<(), String>,
) -> Result<(), CommandError> {
    if !flavour.allows_autostart() {
        return Err(CommandError::InvalidArgument(
            "autostart is only available in the installed (prod) app".into(),
        ));
    }
    apply(on).map_err(CommandError::Internal)?;
    tracing::info!(on, "autostart changed");
    Ok(())
}

/// Turns autostart on for a new install (task 4.14): the first prod start,
/// with no database before it. Upgrades keep the user's choice. A failure is
/// only logged; the toggle in Settings still works.
pub fn enable_for_new_install(
    flavour: Flavour,
    had_database: bool,
    apply: impl FnOnce(bool) -> Result<(), String>,
) {
    if had_database || !flavour.allows_autostart() {
        return;
    }
    if let Err(e) = set_in(flavour, true, apply) {
        tracing::warn!(error = ?e, "autostart not turned on for the new install");
    }
}

/// Writes or removes the Run key.
pub fn apply(app: &AppHandle, on: bool) -> Result<(), String> {
    let launch = app.autolaunch();
    let result = if on {
        launch.enable()
    } else {
        launch.disable()
    };
    result.map_err(|e| e.to_string())
}

fn flavour(app: &AppHandle) -> Flavour {
    app.try_state::<Flavour>().map_or(Flavour::Prod, |f| *f)
}

#[tauri::command]
pub async fn autostart_get(app: AppHandle) -> CmdResult<AutostartDto> {
    blocking(app, |app| {
        status_in(flavour(app), || {
            app.autolaunch().is_enabled().map_err(|e| e.to_string())
        })
    })
    .await
}

#[tauri::command]
pub async fn autostart_set(app: AppHandle, on: bool) -> CmdResult<()> {
    blocking(app, move |app| {
        set_in(flavour(app), on, |on| apply(app, on))
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_installer_writes_the_same_argument_back() {
        let hooks = include_str!("../nsis/hooks.nsh");
        assert!(hooks.contains(&format!(".exe {MINIMIZED_ARG}\"")));
    }

    #[test]
    fn minimized_start_is_read_from_the_arguments() {
        assert!(starts_minimized(["app.exe", "--minimized"]));
        assert!(!starts_minimized(["app.exe"]));
        assert!(!starts_minimized(["app.exe", "--minimized=no"]));
    }

    #[test]
    fn dev_never_touches_autostart() {
        let status = status_in(Flavour::Dev, || panic!("must not ask the OS")).expect("status");
        assert_eq!(
            status,
            AutostartDto {
                available: false,
                enabled: false
            }
        );
        let err = set_in(Flavour::Dev, true, |_| panic!("must not write the Run key"));
        assert!(matches!(err, Err(CommandError::InvalidArgument(_))));
    }

    #[test]
    fn only_a_new_prod_install_turns_autostart_on() {
        let mut written = None;
        enable_for_new_install(Flavour::Prod, false, |on| {
            written = Some(on);
            Ok(())
        });
        assert_eq!(written, Some(true));
        // An upgrade keeps the choice, dev never touches the Run key.
        enable_for_new_install(Flavour::Prod, true, |_| panic!("upgrade"));
        enable_for_new_install(Flavour::Dev, false, |_| panic!("dev"));
        // The app starts anyway.
        enable_for_new_install(Flavour::Prod, false, |_| Err("denied".into()));
    }

    #[test]
    fn prod_reads_and_writes_through_the_plugin() {
        assert_eq!(
            status_in(Flavour::Prod, || Ok(true)).expect("status"),
            AutostartDto {
                available: true,
                enabled: true
            }
        );
        let mut written = None;
        set_in(Flavour::Prod, true, |on| {
            written = Some(on);
            Ok(())
        })
        .expect("set");
        assert_eq!(written, Some(true));
        assert!(matches!(
            set_in(Flavour::Prod, false, |_| Err("denied".into())),
            Err(CommandError::Internal(_))
        ));
    }
}
