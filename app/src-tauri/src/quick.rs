//! Making things more private at once (SPEC §6.6): "Hide this site" of the
//! extension's popup, "Hide current app" of the tray, and private mode. More
//! private never needs the PIN; turning private mode off does.

use std::net::IpAddr;
use std::sync::{Mutex, PoisonError};
use std::thread;

use jiff::Timestamp;
use rusqlite::Connection;
use tauri::{AppHandle, Emitter, Manager};
use tracker_base::flavour::Flavour;
use tracker_base::model::RuleId;
use tracker_base::privacy::{Level, MatchType, Subject};
use tracker_base::web::psl::registrable_domain;
use tracker_engine::collector::PastChange;
use tracker_store::repo::{self, RuleInput};
use tracker_store::settings::PRIVATE_MODE;

use crate::commands::{CmdResult, CommandError};
use crate::tray::MAIN_WINDOW;
use crate::{Tracker, lock};

/// Tells the dashboard that a rule window is waiting.
pub const RULE_REQUEST_EVENT: &str = "rule-request";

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

/// What the dashboard is asked to open for "Hide this site".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleRequest {
    /// The site rule that covers the host already.
    pub rule: Option<RuleId>,
    /// The pattern of a new rule: the whole site.
    pub pattern: String,
}

/// The request the dashboard has not taken yet.
#[derive(Debug, Default)]
pub struct Requests(Mutex<Option<RuleRequest>>);

impl Requests {
    pub fn take(&self) -> Option<RuleRequest> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).take()
    }

    fn put(&self, request: RuleRequest) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(request);
    }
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

fn rule_request(conn: &Connection, host: &str) -> CmdResult<RuleRequest> {
    let subject = Subject {
        exe: String::new(),
        title: String::new(),
        host: Some(host.to_owned()),
        url: None,
    };
    let rules = repo::privacy_rules(conn)?;
    Ok(RuleRequest {
        rule: rules.winner(&subject).map(|r| r.id),
        pattern: whole_site(host),
    })
}

/// The popup's "Hide this site": the dashboard opens on the Privacy screen
/// with the rule window of `host`, which asks for the PIN where needed.
pub fn open_rule(app: &AppHandle, host: &str) {
    let found = app.try_state::<Tracker>().map(|tracker| {
        let conn = tracker.live_reader()?;
        rule_request(&conn, host)
    });
    let request = match found {
        Some(Ok(request)) => request,
        Some(Err(e)) => return tracing::error!(error = %e, "rule window not opened"),
        None => return,
    };
    let Some(requests) = app.try_state::<Requests>() else {
        return;
    };
    requests.put(request);
    let main = app.clone();
    let shown = app.run_on_main_thread(move || {
        crate::tray::open_dashboard(&main);
        // A window that is just being built asks by itself once loaded.
        let _ = main.emit_to(MAIN_WINDOW, RULE_REQUEST_EVENT, ());
    });
    if let Err(e) = shown {
        tracing::warn!(error = %e, "rule window not shown");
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
            keep_name: false,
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
    fn hide_this_site_offers_the_whole_site() {
        assert_eq!(whole_site("old.reddit.com"), "*.reddit.com");
        assert_eq!(whole_site("www.bbc.co.uk"), "*.bbc.co.uk");
        assert_eq!(whole_site("192.168.0.1"), "192.168.0.1");
        assert_eq!(whole_site("localhost"), "localhost");
    }

    #[test]
    fn it_opens_the_rule_a_site_is_under_already() {
        let mut conn = tracker_store::open_in_memory().expect("db");
        let new = rule_request(&conn, "old.reddit.com").expect("read");
        assert_eq!(new.rule, None);
        assert_eq!(new.pattern, "*.reddit.com");
        let input = RuleInput {
            match_type: MatchType::Domain,
            pattern: new.pattern,
            level: Level::Ignore,
            alias: None,
            record_duration: true,
            keep_name: false,
        };
        let rule = repo::checked_rule(&conn, &input, None).expect("rule");
        let id = repo::add_rule(&mut conn, &rule, 0).expect("add");
        let again = rule_request(&conn, "new.reddit.com").expect("read");
        assert_eq!(again.rule, Some(id));
    }
}
