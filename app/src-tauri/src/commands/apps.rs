//! The app list of Settings and the rules of an app.

use jiff::Timestamp;
use rusqlite::Connection;
use tauri::{AppHandle, Manager};
use tracker_base::model::{AppId, PassivePolicy};
use tracker_base::privacy::MatchType;

use super::{AppDto, AppKindArg, CmdResult, SignalsArg, blocking, query};
use crate::Tracker;
use crate::lock;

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
    signals: Option<SignalsArg>,
) -> CmdResult<()> {
    tracker_store::set_app_idle(conn, AppId(id), threshold_s, signals.map(Into::into))?;
    Ok(())
}

/// The app list is sorted by use over this long.
const APPS_USED_OVER_MS: i64 = 30 * 24 * 3_600_000;

/// Every seen app; without `all`, not those a privacy rule names (SPEC §6.5).
pub(super) fn apps_in(conn: &Connection, now_ms: i64, all: bool) -> CmdResult<Vec<AppDto>> {
    let ruled = if all { Vec::new() } else { ruled_apps(conn)? };
    let afk = tracker_store::settings::afk_thresholds(conn)?;
    let apps = tracker_store::list_apps(conn, now_ms.saturating_sub(APPS_USED_OVER_MS))?;
    Ok(apps
        .into_iter()
        .filter(|a| !ruled.contains(&a.exe_name))
        .map(|a| AppDto {
            id: a.id.0,
            name: a.display_name.unwrap_or_else(|| a.exe_name.clone()),
            exe_name: a.exe_name,
            kind: a.kind.into(),
            kind_manual: a.kind_manual,
            auto_kind: a.auto_kind.into(),
            threshold_s: a.threshold_s,
            signals: a.signals.map(Into::into),
            default_threshold_s: afk.for_kind(a.kind),
            default_signals: PassivePolicy::default_signals(a.kind).into(),
        })
        .collect())
}

/// The exe names of the app rules.
fn ruled_apps(conn: &Connection) -> CmdResult<Vec<String>> {
    let rules = tracker_store::repo::privacy_rules(conn)?;
    Ok(rules
        .iter()
        .filter(|r| r.match_type == MatchType::App)
        .map(|r| r.pattern.clone())
        .collect())
}

/// A change the tracker goes by.
async fn change(
    app: AppHandle,
    store: impl FnOnce(&Connection) -> CmdResult<()> + Send + 'static,
) -> CmdResult<()> {
    blocking(app, |app| app.state::<Tracker>().change(|conn| store(conn))).await
}

/// Every seen app with its kind, threshold and signals, most used first.
#[tauri::command]
pub async fn apps_list(app: AppHandle) -> CmdResult<Vec<AppDto>> {
    let handle = app.clone();
    query(app, move |conn| {
        let all = lock::allowed(&handle, conn)?;
        apps_in(conn, Timestamp::now().as_millisecond(), all)
    })
    .await
}

/// Sets an app's own AFK threshold and passive signals; `null` uses its
/// kind's. It counts at once.
#[tauri::command]
pub async fn app_update(
    app: AppHandle,
    id: i64,
    threshold_s: Option<u32>,
    signals: Option<SignalsArg>,
) -> CmdResult<()> {
    change(app, move |conn| {
        update_app_in(conn, id, threshold_s, signals)
    })
    .await
}

/// Sets an app's kind by hand, or with `kind: null` hands it back to
/// automatic detection (SPEC §4.2).
#[tauri::command]
pub async fn app_set_kind(app: AppHandle, id: i64, kind: Option<AppKindArg>) -> CmdResult<()> {
    blocking(app, move |app| {
        let tracker = app.state::<Tracker>();
        tracker.change(|conn| {
            set_app_kind_in(conn, id, kind)?;
            // A rule may look at the kind.
            Ok(tracker_categories::refresh(conn)?)
        })
    })
    .await
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn app_kind_can_be_set_by_hand_and_reset() {
        let conn = tracker_store::open_in_memory().expect("db");
        let aion = tracker_store::upsert_app(&conn, "aion2.exe", None, 0).expect("app");
        let kind: Option<AppKindArg> = serde_json::from_value(json!("browser")).expect("kind");
        set_app_kind_in(&conn, aion.0, kind).expect("set");
        let row = || -> (String, bool) {
            conn.query_row(
                "SELECT kind, kind_manual FROM apps WHERE id = ?1",
                [aion.0],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .expect("row")
        };
        assert_eq!(row(), ("browser".into(), true));
        let none: Option<AppKindArg> = serde_json::from_value(json!(null)).expect("null");
        set_app_kind_in(&conn, aion.0, none).expect("reset");
        assert_eq!(row(), ("game".into(), false));
        assert_eq!(
            set_app_kind_in(&conn, 999, None)
                .expect_err("missing")
                .code(),
            "invalid_argument"
        );
    }

    #[test]
    fn apps_are_listed_with_their_own_and_inherited_rules() {
        let conn = tracker_store::open_in_memory().expect("db");
        let aion = tracker_store::upsert_app(&conn, "aion2.exe", None, 0).expect("app");
        tracker_store::settings::AFK_GAME_S
            .write(&conn, 90)
            .expect("threshold");
        let signals: SignalsArg = serde_json::from_value(json!({
            "sound": false, "video": false, "fullscreen": false, "mic": false
        }))
        .expect("signals");
        update_app_in(&conn, aion.0, Some(30), Some(signals)).expect("update");
        assert_eq!(
            serde_json::to_value(apps_in(&conn, 0, true).expect("apps")).expect("json"),
            json!([{
                "id": aion.0, "name": "aion2.exe", "exe_name": "aion2.exe",
                "kind": "game", "kind_manual": false, "auto_kind": "game",
                "threshold_s": 30,
                "signals": {"sound": false, "video": false, "fullscreen": false, "mic": false},
                "default_threshold_s": 90,
                "default_signals": {"sound": false, "video": true, "fullscreen": false, "mic": true}
            }])
        );
        update_app_in(&conn, aion.0, None, None).expect("inherit");
        let app = apps_in(&conn, 0, true).expect("apps").remove(0);
        assert_eq!((app.threshold_s, app.signals), (None, None));
        for bad in [0, 29, 1801] {
            let e = update_app_in(&conn, aion.0, Some(bad), None).expect_err("range");
            assert_eq!(e.code(), "invalid_argument");
        }
    }
}
