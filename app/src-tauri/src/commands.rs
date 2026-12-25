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
pub mod data;
mod error;
mod results;
#[cfg(test)]
mod same_totals;
pub mod stats;

pub use args::{AppDto, AppKindArg, PolicyArg, RangeArg};
#[cfg(test)]
pub use error::CODES as ERROR_CODES;
pub use error::CommandError;
pub use results::{
    BackgroundDto, BlocksDto, DayStripDto, DayTotalsDto, DaysDto, DetailDto, RailDto, StripBarDto,
    StripStateDto, StripsDto, SummaryDto, TopDto, TopKeyDto,
};

pub type CmdResult<T> = Result<T, CommandError>;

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
        // The dashboard shows Hidden names while it is open (SPEC §6.5).
        let _revealed = tracker_store::cover::reveal();
        run(&*app.state::<Tracker>().stats_reader()?)
    })
    .await
}
