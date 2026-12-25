//! The PIN commands (SPEC §6.5), of the dashboard window only.

use jiff::Timestamp;
use rusqlite::Connection;
use serde::Serialize;
use tauri::{AppHandle, Manager};
use tracker_engine::collector::PastChange;
use tracker_store::pin::{self, Try};
use tracker_store::settings::{PIN_DETAILED, PIN_LOCKED_UNTIL_MS};

use super::{CmdResult, blocking};
use crate::Tracker;
use crate::lock::{self, Lock};

/// What the UI needs to know about the PIN.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PinStatus"))]
pub struct PinStatusDto {
    pub has_pin: bool,
    /// Protected things are open: unlocked, or there is no PIN.
    pub unlocked: bool,
    /// No PIN is looked at before this (epoch ms), after too many wrong ones.
    #[cfg_attr(test, ts(type = "number | null"))]
    pub locked_until_ms: Option<i64>,
    pub detailed_requires_pin: bool,
}

fn status(app: &AppHandle, conn: &Connection) -> CmdResult<PinStatusDto> {
    let until = PIN_LOCKED_UNTIL_MS.read(conn)?;
    Ok(PinStatusDto {
        has_pin: pin::has_pin(conn)?,
        unlocked: lock::allowed(app, conn)?,
        locked_until_ms: (until > Timestamp::now().as_millisecond()).then_some(until),
        detailed_requires_pin: PIN_DETAILED.read(conn)?,
    })
}

/// Runs `work` with the writer and returns how things stand after it.
async fn with_pin(
    app: AppHandle,
    work: impl FnOnce(&AppHandle, &Connection) -> CmdResult<()> + Send + 'static,
) -> CmdResult<PinStatusDto> {
    blocking(app, |app| {
        let tracker = app.state::<Tracker>();
        let conn = tracker.writer()?;
        work(app, &conn)?;
        status(app, &conn)
    })
    .await
}

#[tauri::command]
pub async fn pin_status(app: AppHandle) -> CmdResult<PinStatusDto> {
    blocking(app, |app| {
        status(app, &*app.state::<Tracker>().live_reader()?)
    })
    .await
}

/// Opens the session if `pin` is right.
#[tauri::command]
pub async fn pin_unlock(app: AppHandle, pin: String) -> CmdResult<PinStatusDto> {
    with_pin(app, move |app, conn| {
        let now = Timestamp::now().as_millisecond();
        if pin::try_pin(conn, &pin, now)? == Try::Right {
            app.state::<Lock>().open();
        }
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn pin_lock(app: AppHandle) -> CmdResult<()> {
    app.state::<Lock>().close();
    Ok(())
}

/// The UI is being used: an open session stays open.
#[tauri::command]
pub async fn pin_touch(app: AppHandle) -> CmdResult<()> {
    app.state::<Lock>().touch();
    Ok(())
}

/// Sets or changes the PIN, and leaves the session open.
#[tauri::command]
pub async fn pin_set(app: AppHandle, pin: String) -> CmdResult<PinStatusDto> {
    with_pin(app, move |app, conn| {
        lock::require(app, conn)?;
        pin::set_pin(conn, &pin)?;
        app.state::<Lock>().open();
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn pin_remove(app: AppHandle) -> CmdResult<PinStatusDto> {
    with_pin(app, |app, conn| {
        lock::require(app, conn)?;
        Ok(pin::remove_pin(conn)?)
    })
    .await
}

#[tauri::command]
pub async fn pin_set_detailed(app: AppHandle, on: bool) -> CmdResult<PinStatusDto> {
    with_pin(app, move |app, conn| {
        lock::require(app, conn)?;
        PIN_DETAILED.write(conn, on)?;
        Ok(())
    })
    .await
}

/// "Reset PIN" for a forgotten one: the PIN and every rule go, and Hidden
/// names with them. The UI has asked the user to confirm that.
#[tauri::command]
pub async fn pin_reset(app: AppHandle) -> CmdResult<PinStatusDto> {
    blocking(app, |app| {
        let tracker = app.state::<Tracker>();
        tracker.change_past(PastChange::Reset)?;
        // Without the rules, from the next sample on.
        tracker.change(|_| Ok(()))?;
        app.state::<Lock>().close();
        status(app, &*tracker.live_reader()?)
    })
    .await
}
