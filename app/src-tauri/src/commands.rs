//! Tauri commands (SPEC §9.9): typed arguments and results for the UI, and the
//! shared `{code, message}` error. TS wrappers live in `app/src/api/`.
//!
//! The pure parts (argument resolution and result mapping) take plain values
//! so they can be tested without a running app.

use rusqlite::Connection;
use tauri::{AppHandle, Manager};

use crate::Tracker;

pub mod apps;
mod args;
pub mod categories;
pub mod counts;
pub mod data;
mod error;
pub mod habits;
pub mod pin;
pub mod privacy;
pub mod reports;
mod results;
#[cfg(test)]
mod same_totals;
pub mod stats;
pub mod timeline;

pub use args::{AppDto, AppKindArg, RangeArg, SignalsArg};
#[cfg(test)]
pub use error::CODES as ERROR_CODES;
pub use error::CommandError;
pub use results::{
    BackgroundDto, BlocksDto, DayStripDto, DayTotalsDto, DaysDto, DetailDto, RailDto, StripBarDto,
    StripStateDto, StripsDto, SummaryDto, TopDto, TopKeyDto,
};

pub type CmdResult<T> = Result<T, CommandError>;

/// A change the tracker goes by.
async fn change(
    app: AppHandle,
    store: impl FnOnce(&Connection) -> CmdResult<()> + Send + 'static,
) -> CmdResult<()> {
    blocking(app, |app| app.state::<Tracker>().change(|conn| store(conn))).await
}

/// Runs work with the database, the registry or files on a thread of its
/// own, so that the windows and the tray go on meanwhile.
pub async fn blocking<T: Send + 'static>(
    app: AppHandle,
    work: impl FnOnce(&AppHandle) -> CmdResult<T> + Send + 'static,
) -> CmdResult<T> {
    tauri::async_runtime::spawn_blocking(move || work(&app))
        .await
        .map_err(|e| CommandError::Internal(e.to_string()))?
}

/// A query for the dashboard, in the local time zone.
async fn query<T: Send + 'static>(
    app: AppHandle,
    run: impl FnOnce(&Connection) -> CmdResult<T> + Send + 'static,
) -> CmdResult<T> {
    blocking(app, |app| {
        let tracker = app.state::<Tracker>();
        let conn = tracker.stats_reader()?;
        let _revealed = crate::lock::reveal_if_allowed(app, &conn);
        run(&conn)
    })
    .await
}
