//! Start with Windows (SPEC §10, task 3.8): `tauri-plugin-autostart` writes
//! the HKCU Run key with `--minimized`, so the app starts in the tray. Prod
//! only: the dev flavour never registers the plugin and these commands
//! refuse there.

use serde::Serialize;
use tauri::{AppHandle, Manager};
use tauri_plugin_autostart::ManagerExt;
use tracker_core::flavour::Flavour;

use crate::commands::CommandError;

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

fn flavour(app: &AppHandle) -> Flavour {
    app.try_state::<Flavour>().map_or(Flavour::Prod, |f| *f)
}

#[tauri::command]
pub fn autostart_get(app: AppHandle) -> Result<AutostartDto, CommandError> {
    status_in(flavour(&app), || {
        app.autolaunch().is_enabled().map_err(|e| e.to_string())
    })
}

#[tauri::command]
pub fn autostart_set(app: AppHandle, on: bool) -> Result<(), CommandError> {
    set_in(flavour(&app), on, |on| {
        let launch = app.autolaunch();
        let result = if on {
            launch.enable()
        } else {
            launch.disable()
        };
        result.map_err(|e| e.to_string())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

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
