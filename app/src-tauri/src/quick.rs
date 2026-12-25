//! Making things more private at once (SPEC §6.6): quick add from the
//! extension's popup and the tray, and private mode. More private never
//! needs the PIN; turning private mode off does.

use std::net::IpAddr;
use std::thread;

use jiff::Timestamp;
use tauri::{AppHandle, Manager};
use tracker_base::flavour::Flavour;
use tracker_base::privacy::{Level, MatchType};
use tracker_base::web::psl::registrable_domain;
use tracker_browser::protocol::{AppMessage, ExtMessage, QuickAddLevel};
use tracker_engine::collector::PastChange;
use tracker_store::repo::{self, RuleInput};
use tracker_store::settings::PRIVATE_MODE;

use crate::commands::{CmdResult, CommandError};
use crate::{Tracker, lock};

/// Adds a rule; it counts from the next sample. With `apply_past` it also
/// converts what is recorded, which cannot be undone.
fn add_rule(app: &AppHandle, input: &RuleInput, apply_past: bool) -> CmdResult<()> {
    let tracker = app
        .try_state::<Tracker>()
        .ok_or_else(|| CommandError::Internal("tracker not started".into()))?;
    let id = tracker.change(|conn| {
        let rule = repo::checked_rule(conn, input, None)?;
        Ok(repo::add_rule(
            conn,
            &rule,
            Timestamp::now().as_millisecond(),
        )?)
    })?;
    if apply_past {
        tracker.change_past(PastChange::Convert(vec![id]))?;
    }
    crate::browser::broadcast_status(app);
    Ok(())
}

/// The whole site of `host`, its subdomains included (the owner, Dec 25):
/// `*.reddit.com` for `old.reddit.com`. An address or a bare name stays.
fn whole_site(host: &str) -> String {
    let site = registrable_domain(host);
    if host.parse::<IpAddr>().is_ok() || !site.contains('.') {
        return host.to_owned();
    }
    format!("*.{site}")
}

/// The rule of the popup's "Hide this site".
fn site_rule(host: &str, level: QuickAddLevel, alias: Option<&str>) -> RuleInput {
    let level = match level {
        QuickAddLevel::Ignore => Level::Ignore,
        QuickAddLevel::Alias => Level::Alias,
    };
    RuleInput {
        match_type: MatchType::Domain,
        pattern: whole_site(host),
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
            apply_past,
        } => {
            let rule = site_rule(host, *level, alias_name.as_deref());
            // The reasons of a refusal never quote the input.
            let error = add_rule(app, &rule, *apply_past)
                .err()
                .map(|e| e.to_string());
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

fn own_exe() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|p| Some(p.file_name()?.to_string_lossy().to_lowercase()))
        .unwrap_or_default()
}

/// The tray's "Hide current app": an Ignore rule, once confirmed.
#[cfg(windows)]
pub fn hide_current_app(app: &AppHandle) {
    use tracker_win::dialog::{Choice, ask_box, info_box};

    // Asked at once: our own boxes come to the front after this.
    let found = tracker_win::recent::last_used_app(&own_exe());
    beside(app, move |app| {
        let caption = caption(app);
        let Some(exe) = found else {
            return info_box(&caption, "No app to hide.");
        };
        let question = format!(
            "Stop recording {exe}?\n\n\
             Yes: also remove its time recorded so far (cannot be undone).\n\
             No: only from now on."
        );
        let apply_past = match ask_box(&caption, &question) {
            Choice::Yes => true,
            Choice::No => false,
            Choice::Cancel => return,
        };
        let rule = RuleInput {
            match_type: MatchType::App,
            pattern: exe,
            level: Level::Ignore,
            alias: None,
            record_duration: false,
        };
        if let Err(e) = add_rule(app, &rule, apply_past) {
            info_box(&caption, &format!("Not done: {e}"));
        }
    });
}

#[cfg(not(windows))]
pub fn hide_current_app(_app: &AppHandle) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hide_this_site_hides_the_whole_site() {
        let rule = site_rule("old.reddit.com", QuickAddLevel::Ignore, None);
        assert_eq!(rule.match_type, MatchType::Domain);
        assert_eq!(rule.pattern, "*.reddit.com");
        assert_eq!(rule.level, Level::Ignore);
        assert!(!rule.record_duration);
        let alias = site_rule("www.bbc.co.uk", QuickAddLevel::Alias, Some("News"));
        assert_eq!(alias.pattern, "*.bbc.co.uk");
        assert_eq!(alias.alias.as_deref(), Some("News"));
        assert_eq!(whole_site("192.168.0.1"), "192.168.0.1");
        assert_eq!(whole_site("localhost"), "localhost");
    }
}
