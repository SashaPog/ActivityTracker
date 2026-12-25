//! Making things more private at once (SPEC §6.6): quick add from the
//! extension's popup and the tray, and private mode. More private never
//! needs the PIN; turning private mode off does.

use std::thread;

use jiff::Timestamp;
use tauri::{AppHandle, Manager};
use tracker_base::flavour::Flavour;
use tracker_base::live::LiveSnapshot;
use tracker_base::model::AppId;
use tracker_base::privacy::{Level, MatchType};
use tracker_browser::protocol::{AppMessage, ExtMessage, QuickAddLevel};
use tracker_store::repo::{self, RuleInput};
use tracker_store::settings::PRIVATE_MODE;

use crate::commands::{CmdResult, CommandError};
use crate::{Tracker, lock};

/// Adds a rule; it counts from the next sample. Recorded time stays.
fn add_rule(app: &AppHandle, input: &RuleInput) -> CmdResult<()> {
    let tracker = app
        .try_state::<Tracker>()
        .ok_or_else(|| CommandError::Internal("tracker not started".into()))?;
    tracker.change(|conn| {
        let rule = repo::checked_rule(conn, input, None)?;
        repo::add_rule(conn, &rule, Timestamp::now().as_millisecond())?;
        Ok(())
    })?;
    crate::browser::broadcast_status(app);
    Ok(())
}

/// The rule of the popup's "Hide this site": a domain rule for its host.
fn site_rule(host: &str, level: QuickAddLevel, alias: Option<&str>) -> RuleInput {
    let level = match level {
        QuickAddLevel::Ignore => Level::Ignore,
        QuickAddLevel::Alias => Level::Alias,
    };
    RuleInput {
        match_type: MatchType::Domain,
        pattern: host.to_owned(),
        level,
        alias: alias.map(str::to_owned),
        record_duration: false,
    }
}

fn alias_names(app: &AppHandle) -> CmdResult<Vec<String>> {
    let tracker = app
        .try_state::<Tracker>()
        .ok_or_else(|| CommandError::Internal("tracker not started".into()))?;
    let names = repo::aliases(&*tracker.live_reader()?)?;
    Ok(names.into_iter().map(|(_, name)| name).collect())
}

/// The reply to what the popup asks for, if `msg` is such a request.
pub fn answer(app: &AppHandle, msg: &ExtMessage) -> Option<AppMessage> {
    match msg {
        ExtMessage::QuickAdd {
            req_id,
            host,
            level,
            alias_name,
        } => {
            let rule = site_rule(host, *level, alias_name.as_deref());
            // The reasons of a refusal never quote the input.
            let error = add_rule(app, &rule).err().map(|e| e.to_string());
            Some(AppMessage::QuickAddResult {
                req_id: *req_id,
                ok: error.is_none(),
                error,
            })
        }
        ExtMessage::GetAliases => Some(AppMessage::Aliases {
            names: alias_names(app).unwrap_or_default(),
        }),
        _ => None,
    }
}

/// Turns private mode on or off.
pub fn set_private_mode(app: &AppHandle, on: bool) -> CmdResult<()> {
    let tracker = app
        .try_state::<Tracker>()
        .ok_or_else(|| CommandError::Internal("tracker not started".into()))?;
    tracker.change(|conn| {
        if !on {
            lock::require(app, conn)?;
        }
        Ok(PRIVATE_MODE.write(conn, on)?)
    })?;
    tracing::info!(on, "private mode");
    crate::tray::show_private(app, on);
    crate::browser::broadcast_status(app);
    Ok(())
}

pub fn private_mode(app: &AppHandle) -> bool {
    let read = |tracker: &Tracker| PRIVATE_MODE.read(&*tracker.live_reader().ok()?).ok();
    app.try_state::<Tracker>()
        .and_then(|t| read(&t))
        .unwrap_or(false)
}

fn caption(app: &AppHandle) -> String {
    let dev = app
        .try_state::<Flavour>()
        .is_some_and(|f| *f == Flavour::Dev);
    let name = "Activity Tracker";
    if dev {
        format!("{name} (dev)")
    } else {
        name.to_owned()
    }
}

/// Runs `work` beside the event loop: it waits for message boxes.
fn beside(app: &AppHandle, work: impl FnOnce(&AppHandle) + Send + 'static) {
    let app = app.clone();
    if let Err(e) = thread::Builder::new()
        .name("tray-privacy".into())
        .spawn(move || work(&app))
    {
        tracing::warn!(error = %e, "tray action not run");
    }
}

/// The tray's "Private mode" was clicked; it now shows `on`.
pub fn private_from_tray(app: &AppHandle, on: bool) {
    beside(app, move |app| {
        let Err(e) = set_private_mode(app, on) else {
            return;
        };
        crate::tray::show_private(app, !on);
        if matches!(e, CommandError::PinRequired) {
            #[cfg(windows)]
            tracker_win::dialog::info_box(
                &caption(app),
                "Turning private mode off needs the PIN. Unlock on the Privacy screen, \
                 then switch it off there or here.",
            );
            crate::tray::open_dashboard(app);
        } else {
            tracing::error!(error = %e, "private mode not changed");
        }
    });
}

/// The apps in front in the time not yet stored, the newest first.
fn unsettled_apps(snap: Option<&LiveSnapshot>) -> impl Iterator<Item = AppId> {
    snap.into_iter()
        .flat_map(|s| s.pieces.iter().rev())
        .filter_map(|p| p.key.app_id)
}

/// The exe name of the app that was in front last, this one aside.
fn last_app(app: &AppHandle, own_exe: &str) -> CmdResult<Option<String>> {
    let tracker = app
        .try_state::<Tracker>()
        .ok_or_else(|| CommandError::Internal("tracker not started".into()))?;
    let snap = tracker.snapshot();
    let conn = tracker.live_reader()?;
    for id in unsettled_apps(snap.as_ref()) {
        if let Some(exe) = repo::app_exe(&conn, id)?.filter(|e| e != own_exe) {
            return Ok(Some(exe));
        }
    }
    Ok(repo::last_app_exe(&conn, own_exe)?)
}

fn own_exe() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|p| Some(p.file_name()?.to_string_lossy().to_lowercase()))
        .unwrap_or_default()
}

/// The tray's "Hide current app": an Ignore rule, once confirmed.
#[cfg(windows)]
pub fn hide_current_app(app: &AppHandle) {
    use tracker_win::dialog::{confirm_box, info_box};

    beside(app, |app| {
        let caption = caption(app);
        let exe = match last_app(app, &own_exe()) {
            Ok(Some(exe)) => exe,
            Ok(None) => return info_box(&caption, "No app to hide yet."),
            Err(e) => return tracing::error!(error = %e, "app to hide not found"),
        };
        let question = format!(
            "Stop recording {exe}?\n\nFrom now on nothing of it is recorded. \
             Undo it on the Privacy screen."
        );
        if !confirm_box(&caption, &question) {
            return;
        }
        let rule = RuleInput {
            match_type: MatchType::App,
            pattern: exe,
            level: Level::Ignore,
            alias: None,
            record_duration: false,
        };
        if let Err(e) = add_rule(app, &rule) {
            info_box(&caption, &format!("Not added: {e}"));
        }
    });
}

#[cfg(not(windows))]
pub fn hide_current_app(_app: &AppHandle) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hide_this_site_leaves_no_trace_of_the_host() {
        let rule = site_rule("old.reddit.com", QuickAddLevel::Ignore, None);
        assert_eq!(rule.match_type, MatchType::Domain);
        assert_eq!(rule.level, Level::Ignore);
        assert!(!rule.record_duration);
        let alias = site_rule("reddit.com", QuickAddLevel::Alias, Some("Reading"));
        assert_eq!(alias.alias.as_deref(), Some("Reading"));
    }

    #[test]
    fn the_app_to_hide_is_the_last_in_front_but_this_one() {
        let conn = tracker_store::open_in_memory().expect("db");
        let code = repo::upsert_app(&conn, "code.exe", None, 0).expect("app");
        let me = repo::upsert_app(&conn, "me.exe", None, 0).expect("app");
        assert_eq!(repo::last_app_exe(&conn, "me.exe").expect("read"), None);
        for (app, start) in [(code, 0), (me, 10)] {
            conn.execute(
                "INSERT INTO segments (layer, state, app_id, start_ms, end_ms, private) \
                 VALUES ('main', 'active', ?1, ?2, ?2 + 5, 0)",
                [app.0, start],
            )
            .expect("segment");
        }
        let last = repo::last_app_exe(&conn, "me.exe").expect("read");
        assert_eq!(last.as_deref(), Some("code.exe"));
        assert_eq!(
            repo::app_exe(&conn, me).expect("read").as_deref(),
            Some("me.exe")
        );
    }
}
