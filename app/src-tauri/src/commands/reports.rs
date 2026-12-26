//! The weekly report (SPEC §9.4).

use jiff::Timestamp;
use jiff::tz::TimeZone;
use tauri::AppHandle;
use tracker_base::modules::ModuleId;
use tracker_reports::{Report, Request};
use tracker_stats::range::DayKey;
use tracker_store::settings::DAY_START_HOUR;

use super::{CmdResult, CommandError};

/// `week`: any day of the week wanted; none: the last finished week.
#[tauri::command]
pub async fn report_get(app: AppHandle, week: Option<String>, detailed: bool) -> CmdResult<Report> {
    crate::modules::require(&app, ModuleId::Reports)?;
    let categories = super::habits::categories(&app).await?;
    let week = week
        .map(|d| d.parse::<DayKey>())
        .transpose()
        .map_err(|_| CommandError::InvalidArgument("not a day".into()))?;
    super::query(app, move |conn| {
        let request = Request {
            tz: TimeZone::system(),
            day_start_hour: DAY_START_HOUR.read(conn)?,
            now_ms: Timestamp::now().as_millisecond(),
            week,
            categories,
            detailed,
        };
        Ok(tracker_reports::report(conn, &request)?)
    })
    .await
}
