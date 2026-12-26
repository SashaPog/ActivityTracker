//! "Weekly report ready" (SPEC §9.4): a local Windows notification, said
//! once for each finished week, when the app starts or the dashboard opens.

use std::thread;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use tauri::{AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;
use tracker_base::modules::ModuleId;
use tracker_store::settings::{DAY_START_HOUR, REPORT_ANNOUNCED_WEEK, REPORT_NOTIFY};

use crate::Tracker;
use crate::commands::CmdResult;

/// Looks, off the event loop, whether there is a week to announce.
pub fn check(app: &AppHandle) {
    let app = app.clone();
    let spawned = thread::Builder::new()
        .name("report-notice".into())
        .spawn(move || {
            if let Err(e) = announce(&app) {
                tracing::warn!(error = %e, "report notice failed");
            }
        });
    if let Err(e) = spawned {
        tracing::warn!(error = %e, "report notice thread failed");
    }
}

fn announce(app: &AppHandle) -> CmdResult<()> {
    if crate::modules::require(app, ModuleId::Reports).is_err() {
        return Ok(());
    }
    let tracker = app.state::<Tracker>();
    // Held across the check and the write, so it is said once.
    let conn = tracker.writer()?;
    if !REPORT_NOTIFY.read(&conn)? {
        return Ok(());
    }
    let hour = DAY_START_HOUR.read(&conn)?;
    let said = REPORT_ANNOUNCED_WEEK.read(&conn)?;
    let now = Timestamp::now().as_millisecond();
    let due = tracker_reports::week_to_announce(&conn, &TimeZone::system(), now, hour, &said)?;
    let Some(week) = due else {
        return Ok(());
    };
    REPORT_ANNOUNCED_WEEK.write(&conn, week)?;
    let shown = app
        .notification()
        .builder()
        .title("Weekly report ready")
        .body("Last week's report is under Reports.")
        .show();
    match shown {
        Ok(()) => tracing::info!("report notice shown"),
        Err(e) => tracing::warn!(error = %e, "report notice not shown"),
    }
    Ok(())
}
