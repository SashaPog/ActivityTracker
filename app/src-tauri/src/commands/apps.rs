//! The app list of Settings and the rules of an app.

use chrono::Local;
use rusqlite::Connection;
use tauri::{AppHandle, Manager};
use tracker_base::model::{AppId, PassivePolicy};

use super::{AppDto, AppKindArg, CmdResult, PolicyArg, blocking, query};
use crate::Tracker;

pub(super) fn set_app_kind_in(
    conn: &Connection,
    id: i64,
    kind: Option<AppKindArg>,
) -> CmdResult<()> {
    tracker_store::set_app_kind(conn, AppId(id), kind.map(Into::into))?;
    Ok(())
}

pub(super) fn update_app_in(
    conn: &Connection,
    id: i64,
    threshold_s: Option<u32>,
    policy: Option<PolicyArg>,
) -> CmdResult<()> {
    tracker_store::set_app_idle(conn, AppId(id), threshold_s, policy.map(Into::into))?;
    Ok(())
}

/// The app list is sorted by use over this long.
const APPS_USED_OVER_MS: i64 = 30 * 24 * 3_600_000;

pub(super) fn apps_in(conn: &Connection, now_ms: i64) -> CmdResult<Vec<AppDto>> {
    let afk = tracker_store::settings::afk_thresholds(conn)?;
    let apps = tracker_store::list_apps(conn, now_ms.saturating_sub(APPS_USED_OVER_MS))?;
    Ok(apps
        .into_iter()
        .map(|a| AppDto {
            id: a.id.0,
            name: a.display_name.unwrap_or_else(|| a.exe_name.clone()),
            exe_name: a.exe_name,
            kind: a.kind.into(),
            kind_manual: a.kind_manual,
            auto_kind: a.auto_kind.into(),
            threshold_s: a.threshold_s,
            policy: a.policy.map(Into::into),
            default_threshold_s: afk.for_kind(a.kind),
            default_policy: PassivePolicy::for_kind(a.kind).into(),
        })
        .collect())
}

/// A change the tracker goes by.
async fn change(
    app: AppHandle,
    store: impl FnOnce(&Connection) -> CmdResult<()> + Send + 'static,
) -> CmdResult<()> {
    blocking(app, |app| app.state::<Tracker>().change(|conn| store(conn))).await
}

/// Every seen app with its kind, threshold and policy, most used first.
#[tauri::command]
pub async fn apps_list(app: AppHandle) -> CmdResult<Vec<AppDto>> {
    query(app, move |conn| {
        apps_in(conn, Local::now().timestamp_millis())
    })
    .await
}

/// Sets an app's own AFK threshold and passive policy; `null` uses its
/// kind's. It counts at once.
#[tauri::command]
pub async fn app_update(
    app: AppHandle,
    id: i64,
    threshold_s: Option<u32>,
    policy: Option<PolicyArg>,
) -> CmdResult<()> {
    change(app, move |conn| {
        update_app_in(conn, id, threshold_s, policy)
    })
    .await
}

/// Sets an app's kind by hand, or with `kind: null` hands it back to
/// automatic detection (SPEC §4.2).
#[tauri::command]
pub async fn app_set_kind(app: AppHandle, id: i64, kind: Option<AppKindArg>) -> CmdResult<()> {
    change(app, move |conn| set_app_kind_in(conn, id, kind)).await
}
