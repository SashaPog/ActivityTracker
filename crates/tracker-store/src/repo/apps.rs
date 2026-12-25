//! The `apps` table: names, kinds, idle rules.

use rusqlite::{Connection, OptionalExtension, params};
use tracker_base::Error;
use tracker_base::model::{AppId, AppKind, IdleRules, PassivePolicy};

use crate::Result;
use crate::settings::{self, MAX_AFK_S, MIN_AFK_S};

/// Sets the app's display name (its FileDescription) unless it has one, so
/// a name set by hand is kept. No write when nothing changes.
pub fn set_display_name_if_missing(conn: &Connection, id: AppId, name: &str) -> Result<()> {
    conn.prepare_cached(
        "UPDATE apps SET display_name = ?1 WHERE id = ?2 AND display_name IS NULL",
    )?
    .execute(params![name, id.0])?;
    Ok(())
}

/// Returns the id of the app `exe_name` (stored lowercase), inserting it if new.
///
/// `exe_path` is the last seen full path: it is updated when it changes and a
/// `None` never clears a known path. `now_ms` sets `first_seen_ms` on insert only.
/// A new app gets its automatic kind ([`AppKind::detect`]). When a known
/// app's path changes, an automatic `app` kind is upgraded if the new path
/// says browser or game; a kind set by the user is never touched.
pub fn upsert_app(
    conn: &Connection,
    exe_name: &str,
    exe_path: Option<&str>,
    now_ms: i64,
) -> Result<AppId> {
    let exe_name = exe_name.to_lowercase();
    let existing: Option<(i64, Option<String>)> = conn
        .prepare_cached("SELECT id, exe_path FROM apps WHERE exe_name = ?1")?
        .query_row([&exe_name], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()?;

    match existing {
        Some((id, known_path)) => {
            if let Some(path) = exe_path
                && known_path.as_deref() != Some(path)
            {
                conn.prepare_cached("UPDATE apps SET exe_path = ?1 WHERE id = ?2")?
                    .execute(params![path, id])?;
                let kind = AppKind::detect(&exe_name, Some(path));
                if kind != AppKind::App {
                    conn.prepare_cached(
                        "UPDATE apps SET kind = ?1 \
                         WHERE id = ?2 AND kind_manual = 0 AND kind = 'app'",
                    )?
                    .execute(params![kind.as_str(), id])?;
                }
            }
            Ok(AppId(id))
        }
        None => {
            conn.prepare_cached(
                "INSERT INTO apps (exe_name, exe_path, kind, first_seen_ms) \
                 VALUES (?1, ?2, ?3, ?4)",
            )?
            .execute(params![
                exe_name,
                exe_path,
                AppKind::detect(&exe_name, exe_path).as_str(),
                now_ms
            ])?;
            Ok(AppId(conn.last_insert_rowid()))
        }
    }
}

/// Re-runs [`AppKind::detect`] on apps whose kind is still the automatic
/// `app`, so apps recorded before a detection rule existed pick it up (SPEC
/// §4.2), and turns automatic `game` kinds of known tools
/// ([`AppKind::is_known_tool`]) back into `app`. Kinds set by the user are
/// never touched. Returns how many apps changed.
pub fn refresh_auto_kinds(conn: &Connection) -> Result<usize> {
    let candidates: Vec<(i64, String, Option<String>)> = conn
        .prepare_cached(
            "SELECT id, exe_name, exe_path FROM apps WHERE kind_manual = 0 AND kind = 'app'",
        )?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let mut changed = 0;
    for (id, exe_name, exe_path) in candidates {
        let kind = AppKind::detect(&exe_name, exe_path.as_deref());
        if kind != AppKind::App {
            changed += conn
                .prepare_cached("UPDATE apps SET kind = ?1 WHERE id = ?2")?
                .execute(params![kind.as_str(), id])?;
        }
    }

    // Known tools that an earlier rule detected as games go back to `app`.
    let games: Vec<(i64, String, Option<String>)> = conn
        .prepare_cached(
            "SELECT id, exe_name, exe_path FROM apps WHERE kind_manual = 0 AND kind = 'game'",
        )?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect::<rusqlite::Result<_>>()?;
    for (id, exe_name, exe_path) in games {
        if AppKind::is_known_tool(&exe_name, exe_path.as_deref())
            && AppKind::detect(&exe_name, exe_path.as_deref()) == AppKind::App
        {
            changed += conn
                .prepare_cached("UPDATE apps SET kind = 'app' WHERE id = ?1")?
                .execute([id])?;
        }
    }
    Ok(changed)
}

/// Sets an app's kind by hand (`Some`), which automatic detection never
/// overrides, or hands it back to detection (`None`). Fails with
/// [`Error::NotFound`] for an unknown app.
pub fn set_app_kind(conn: &Connection, app: AppId, kind: Option<AppKind>) -> Result<()> {
    let updated = match kind {
        Some(kind) => conn
            .prepare_cached("UPDATE apps SET kind = ?1, kind_manual = 1 WHERE id = ?2")?
            .execute(params![kind.as_str(), app.0])?,
        None => {
            let row: Option<(String, Option<String>)> = conn
                .prepare_cached("SELECT exe_name, exe_path FROM apps WHERE id = ?1")?
                .query_row([app.0], |r| Ok((r.get(0)?, r.get(1)?)))
                .optional()?;
            match row {
                Some((exe_name, exe_path)) => conn
                    .prepare_cached("UPDATE apps SET kind = ?1, kind_manual = 0 WHERE id = ?2")?
                    .execute(params![
                        AppKind::detect(&exe_name, exe_path.as_deref()).as_str(),
                        app.0
                    ])?,
                None => 0,
            }
        }
    };
    if updated == 0 {
        return Err(Error::NotFound("app").into());
    }
    Ok(())
}

/// How idle time in `app` is judged (SPEC §4.2): the app's own threshold
/// and policy, else its kind's (the `afk.*` settings). Without an app (the
/// desktop) the global ones.
pub fn idle_rules(conn: &Connection, app: Option<AppId>) -> Result<IdleRules> {
    type Row = (String, Option<u32>, Option<String>);
    let (kind, threshold, policy) = match app {
        None => (AppKind::App, None, None),
        Some(app) => {
            let (kind, threshold, policy): Row = conn
                .prepare_cached(
                    "SELECT kind, afk_threshold_s, passive_policy FROM apps WHERE id = ?1",
                )?
                .query_row([app.0], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
            let policy = policy.as_deref().map(PassivePolicy::parse).transpose()?;
            (AppKind::parse(&kind)?, threshold, policy)
        }
    };
    let threshold_s = match threshold {
        Some(s) => s.clamp(MIN_AFK_S, MAX_AFK_S),
        None => settings::afk_thresholds(conn)?.for_kind(kind),
    };
    Ok(IdleRules {
        threshold_ms: i64::from(threshold_s) * 1000,
        policy: policy.unwrap_or(PassivePolicy::for_kind(kind)),
    })
}

/// [`idle_rules`] for an app whose name may not be stored: its own rules if
/// it has a row already, else those of the kind it would get. Writes nothing.
pub fn idle_rules_of(conn: &Connection, exe_name: &str, exe_path: &str) -> Result<IdleRules> {
    let exe_name = exe_name.to_lowercase();
    let known: Option<i64> = conn
        .prepare_cached("SELECT id FROM apps WHERE exe_name = ?1")?
        .query_row([&exe_name], |r| r.get(0))
        .optional()?;
    if let Some(id) = known {
        return idle_rules(conn, Some(AppId(id)));
    }
    let path = (!exe_path.is_empty()).then_some(exe_path);
    let kind = AppKind::detect(&exe_name, path);
    Ok(IdleRules {
        threshold_ms: i64::from(settings::afk_thresholds(conn)?.for_kind(kind)) * 1000,
        policy: PassivePolicy::for_kind(kind),
    })
}

/// Sets an app's own AFK threshold (seconds, with the limits of the
/// settings) and passive policy; `None` inherits from its kind. Fails with
/// [`Error::NotFound`] for an unknown app.
pub fn set_app_idle(
    conn: &Connection,
    app: AppId,
    threshold_s: Option<u32>,
    policy: Option<PassivePolicy>,
) -> Result<()> {
    let threshold_s = threshold_s
        .map(settings::check_afk_s)
        .transpose()
        .map_err(|reason| Error::InvalidSetting {
            key: "afk_threshold_s",
            reason,
        })?;
    let updated = conn
        .prepare_cached("UPDATE apps SET afk_threshold_s = ?1, passive_policy = ?2 WHERE id = ?3")?
        .execute(params![
            threshold_s,
            policy.map(PassivePolicy::as_str),
            app.0
        ])?;
    if updated == 0 {
        return Err(Error::NotFound("app").into());
    }
    Ok(())
}

/// A seen app with its tracking settings (Settings → Tracking, SPEC §9.7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppInfo {
    pub id: AppId,
    pub exe_name: String,
    pub display_name: Option<String>,
    pub kind: AppKind,
    pub kind_manual: bool,
    /// What detection says, whatever the user set.
    pub auto_kind: AppKind,
    /// Its own threshold and policy; `None` inherits from the kind.
    pub threshold_s: Option<u32>,
    pub policy: Option<PassivePolicy>,
}

/// Every seen app; the most used since `since_ms` first (`main` layer),
/// then by name.
pub fn list_apps(conn: &Connection, since_ms: i64) -> Result<Vec<AppInfo>> {
    type Row = (
        i64,
        String,
        Option<String>,
        Option<String>,
        String,
        bool,
        Option<u32>,
        Option<String>,
    );
    let rows: Vec<Row> = conn
        .prepare_cached(
            "SELECT a.id, a.exe_name, a.exe_path, a.display_name, a.kind, a.kind_manual, \
                    a.afk_threshold_s, a.passive_policy \
             FROM apps a LEFT JOIN ( \
                 SELECT app_id, SUM(end_ms - start_ms) AS used FROM segments \
                 WHERE layer = 'main' AND start_ms >= ?1 GROUP BY app_id \
             ) u ON u.app_id = a.id \
             ORDER BY COALESCE(u.used, 0) DESC, \
                      LOWER(COALESCE(a.display_name, a.exe_name)), a.id",
        )?
        .query_map([since_ms], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
                r.get(6)?,
                r.get(7)?,
            ))
        })?
        .collect::<rusqlite::Result<_>>()?;
    rows.into_iter()
        .map(
            |(id, exe_name, path, display_name, kind, kind_manual, threshold_s, policy)| {
                Ok(AppInfo {
                    id: AppId(id),
                    auto_kind: AppKind::detect(&exe_name, path.as_deref()),
                    exe_name,
                    display_name,
                    kind: AppKind::parse(&kind)?,
                    kind_manual,
                    threshold_s,
                    policy: policy.as_deref().map(PassivePolicy::parse).transpose()?,
                })
            },
        )
        .collect()
}

/// The exe name of the app with `id`.
pub fn app_exe(conn: &Connection, id: AppId) -> Result<Option<String>> {
    Ok(conn
        .query_row("SELECT exe_name FROM apps WHERE id = ?1", [id.0], |r| {
            r.get(0)
        })
        .optional()?)
}

/// The exe name of the app last stored in front, `but` aside.
pub fn last_app_exe(conn: &Connection, but: &str) -> Result<Option<String>> {
    Ok(conn
        .query_row(
            "SELECT a.exe_name FROM segments s JOIN apps a ON a.id = s.app_id \
             WHERE s.layer = 'main' AND a.exe_name <> ?1 ORDER BY s.start_ms DESC LIMIT 1",
            [but],
            |r| r.get(0),
        )
        .optional()?)
}

#[cfg(test)]
mod tests {
    use tracker_base::model::{AwayReason, Segment};

    use super::super::{count, write_segments};
    use super::*;
    use crate::{StoreError, open_in_memory};

    const T0: i64 = 1_765_000_000_000;

    #[test]
    fn upserting_the_same_exe_twice_returns_the_same_id() {
        let conn = open_in_memory().expect("open");
        let a = upsert_app(&conn, "chrome.exe", Some(r"C:\a\chrome.exe"), T0).expect("first");
        let b = upsert_app(&conn, "chrome.exe", Some(r"C:\a\chrome.exe"), T0 + 5).expect("again");
        assert_eq!(a, b);
        assert_eq!(count(&conn, "apps"), 1);
        let c = upsert_app(&conn, "code.exe", None, T0).expect("other");
        assert_ne!(a, c);
    }

    #[test]
    fn new_apps_get_their_kind_from_the_exe_name() {
        let conn = open_in_memory().expect("open");
        let kind = |id: AppId| -> String {
            conn.query_row("SELECT kind FROM apps WHERE id = ?1", [id.0], |r| r.get(0))
                .expect("kind")
        };
        let edge = upsert_app(&conn, "MSEdge.exe", None, T0).expect("edge");
        let code = upsert_app(&conn, "code.exe", None, T0).expect("code");
        assert_eq!(kind(edge), "browser");
        assert_eq!(kind(code), "app");
        // A kind set later (by the user or categories) survives re-sightings.
        conn.execute("UPDATE apps SET kind = 'game' WHERE id = ?1", [code.0])
            .expect("set kind");
        upsert_app(&conn, "code.exe", Some(r"C:\code.exe"), T0 + 1).expect("again");
        assert_eq!(kind(code), "game");
    }

    fn kind_of(conn: &Connection, id: AppId) -> (String, bool) {
        conn.query_row(
            "SELECT kind, kind_manual FROM apps WHERE id = ?1",
            [id.0],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .expect("kind")
    }

    #[test]
    fn games_are_detected_from_the_path_on_insert_and_on_path_change() {
        let conn = open_in_memory().expect("open");
        let steam_path = r"E:\SteamLibrary\steamapps\common\AION2\Aion2\Binaries\Win64\AION2.exe";
        let aion = upsert_app(&conn, "AION2.exe", Some(steam_path), T0).expect("aion");
        assert_eq!(kind_of(&conn, aion), ("game".into(), false));

        // First seen without a path, then the path shows up.
        let g = upsert_app(&conn, "game.exe", None, T0).expect("game");
        assert_eq!(kind_of(&conn, g).0, "app");
        upsert_app(&conn, "game.exe", Some(r"D:\Epic Games\G\game.exe"), T0).expect("again");
        assert_eq!(kind_of(&conn, g).0, "game");

        // A kind set by the user survives a path change.
        let t = upsert_app(&conn, "tool.exe", None, T0).expect("tool");
        set_app_kind(&conn, t, Some(AppKind::App)).expect("set");
        upsert_app(&conn, "tool.exe", Some(r"D:\Epic Games\T\tool.exe"), T0).expect("again");
        assert_eq!(kind_of(&conn, t), ("app".into(), true));
    }

    #[test]
    fn refresh_auto_kinds_upgrades_only_automatic_app_kinds() {
        let conn = open_in_memory().expect("open");
        let insert = |exe: &str, path: Option<&str>, kind: &str, manual: bool| -> AppId {
            conn.execute(
                "INSERT INTO apps (exe_name, exe_path, kind, kind_manual, first_seen_ms) \
                 VALUES (?1, ?2, ?3, ?4, 0)",
                params![exe, path, kind, manual],
            )
            .expect("insert");
            AppId(conn.last_insert_rowid())
        };
        let aion = insert("aion2.exe", None, "app", false);
        let steam = insert(
            "x.exe",
            Some(r"C:\Steam\steamapps\common\X\x.exe"),
            "app",
            false,
        );
        let manual = insert(
            "y.exe",
            Some(r"C:\Steam\steamapps\common\Y\y.exe"),
            "app",
            true,
        );
        let system = insert(
            "z.exe",
            Some(r"C:\Steam\steamapps\common\Z\z.exe"),
            "system",
            false,
        );
        let code = insert("code.exe", None, "app", false);
        // Tools that an earlier rule marked as games: automatic ones go back
        // to `app`, a game kind set by the user stays.
        let wallpaper = insert(
            "wallpaper64.exe",
            Some(r"C:\Steam\steamapps\common\wallpaper_engine\wallpaper64.exe"),
            "game",
            false,
        );
        let soundpad = insert(
            "soundpad.exe",
            Some(r"C:\Steam\steamapps\common\Soundpad\Soundpad.exe"),
            "game",
            true,
        );
        let tool_in_steam = insert(
            "x2.exe",
            Some(r"C:\Steam\steamapps\common\wallpaper_engine\x2.exe"),
            "app",
            false,
        );

        assert_eq!(refresh_auto_kinds(&conn).expect("refresh"), 3);
        assert_eq!(kind_of(&conn, aion).0, "game");
        assert_eq!(kind_of(&conn, steam).0, "game");
        assert_eq!(kind_of(&conn, manual), ("app".into(), true));
        assert_eq!(kind_of(&conn, system).0, "system");
        assert_eq!(kind_of(&conn, code).0, "app");
        assert_eq!(kind_of(&conn, wallpaper), ("app".into(), false));
        assert_eq!(kind_of(&conn, soundpad), ("game".into(), true));
        assert_eq!(kind_of(&conn, tool_in_steam).0, "app");
        assert_eq!(refresh_auto_kinds(&conn).expect("again"), 0);
    }

    #[test]
    fn idle_rules_resolve_app_then_kind_then_global() {
        let conn = open_in_memory().expect("open");
        let rules = |app| {
            let r = idle_rules(&conn, app).expect("rules");
            (r.threshold_ms / 1000, r.policy)
        };
        let code = upsert_app(&conn, "code.exe", None, T0).expect("code");
        let chrome = upsert_app(&conn, "chrome.exe", None, T0).expect("chrome");
        let game = upsert_app(&conn, "aion2.exe", None, T0).expect("game");
        assert_eq!(rules(None), (180, PassivePolicy::All));
        assert_eq!(rules(Some(code)), (180, PassivePolicy::All));
        assert_eq!(rules(Some(chrome)), (300, PassivePolicy::All));
        assert_eq!(rules(Some(game)), (60, PassivePolicy::MicOnly));

        // The settings move the kinds; an app's own values beat them.
        settings::AFK_DEFAULT_S.write(&conn, 100).expect("default");
        settings::AFK_BROWSER_S.write(&conn, 200).expect("browser");
        settings::AFK_GAME_S.write(&conn, 90).expect("game");
        set_app_idle(&conn, code, Some(40), None).expect("threshold");
        set_app_idle(&conn, chrome, None, Some(PassivePolicy::None)).expect("policy");
        assert_eq!(rules(None), (100, PassivePolicy::All));
        assert_eq!(rules(Some(code)), (40, PassivePolicy::All));
        assert_eq!(rules(Some(chrome)), (200, PassivePolicy::None));
        assert_eq!(rules(Some(game)), (90, PassivePolicy::MicOnly));

        // A kind set by hand brings its defaults; clearing inherits again.
        set_app_kind(&conn, code, Some(AppKind::Game)).expect("kind");
        assert_eq!(rules(Some(code)), (40, PassivePolicy::MicOnly));
        set_app_idle(&conn, code, None, None).expect("clear");
        assert_eq!(rules(Some(code)), (90, PassivePolicy::MicOnly));
        assert!(matches!(
            set_app_idle(&conn, AppId(999), None, None),
            Err(StoreError::Base(Error::NotFound(_)))
        ));
    }

    #[test]
    fn list_apps_puts_the_most_used_first() {
        use tracker_base::model::{SampleKey, State};
        let mut conn = open_in_memory().expect("open");
        let b = upsert_app(&conn, "b.exe", None, T0).expect("b");
        upsert_app(&conn, "a.exe", None, T0).expect("a");
        let game = upsert_app(&conn, "aion2.exe", None, T0).expect("game");
        set_app_kind(&conn, game, Some(AppKind::App)).expect("kind");
        set_app_idle(&conn, game, Some(30), Some(PassivePolicy::MicOnly)).expect("idle");
        let key = |app| SampleKey {
            state: State::Active,
            app_id: Some(app),
            away_reason: None,
            ..SampleKey::away(AwayReason::Lock)
        };
        let seg = |s, e, app| Segment::new(T0 + s, T0 + e, key(app)).expect("seg");
        // The long one is older than the period asked for.
        write_segments(
            &mut conn,
            &[seg(-9000, -10, b), seg(0, 10, b), seg(10, 100, game)],
        )
        .expect("write");
        let apps = list_apps(&conn, T0).expect("list");
        let names: Vec<&str> = apps.iter().map(|a| a.exe_name.as_str()).collect();
        assert_eq!(names, ["aion2.exe", "b.exe", "a.exe"]);
        assert_eq!((apps[0].kind, apps[0].kind_manual), (AppKind::App, true));
        assert_eq!(apps[0].auto_kind, AppKind::Game);
        assert_eq!(
            (apps[0].threshold_s, apps[0].policy),
            (Some(30), Some(PassivePolicy::MicOnly))
        );
        assert_eq!((apps[1].threshold_s, apps[1].policy), (None, None));
    }

    #[test]
    fn set_app_kind_overrides_and_resets_to_detection() {
        let conn = open_in_memory().expect("open");
        let aion = upsert_app(&conn, "aion2.exe", None, T0).expect("aion");
        set_app_kind(&conn, aion, Some(AppKind::Browser)).expect("set");
        assert_eq!(kind_of(&conn, aion), ("browser".into(), true));
        // A manual kind is kept by the refresh.
        refresh_auto_kinds(&conn).expect("refresh");
        assert_eq!(kind_of(&conn, aion), ("browser".into(), true));
        set_app_kind(&conn, aion, None).expect("reset");
        assert_eq!(kind_of(&conn, aion), ("game".into(), false));
        assert!(matches!(
            set_app_kind(&conn, AppId(999), Some(AppKind::Game)),
            Err(StoreError::Base(Error::NotFound(_)))
        ));
        assert!(matches!(
            set_app_kind(&conn, AppId(999), None),
            Err(StoreError::Base(Error::NotFound(_)))
        ));
    }

    #[test]
    fn exe_name_is_case_insensitive_and_stored_lowercase() {
        let conn = open_in_memory().expect("open");
        let a = upsert_app(&conn, "Chrome.EXE", None, T0).expect("first");
        let b = upsert_app(&conn, "chrome.exe", None, T0).expect("second");
        assert_eq!(a, b);
        let name: String = conn
            .query_row("SELECT exe_name FROM apps WHERE id = ?1", [a.0], |r| {
                r.get(0)
            })
            .expect("name");
        assert_eq!(name, "chrome.exe");
    }

    #[test]
    fn app_path_tracks_last_seen_and_first_seen_is_kept() {
        let conn = open_in_memory().expect("open");
        let id = upsert_app(&conn, "game.exe", None, T0).expect("insert");
        upsert_app(&conn, "game.exe", Some(r"D:\old\game.exe"), T0 + 1).expect("set path");
        upsert_app(&conn, "game.exe", Some(r"E:\new\game.exe"), T0 + 2).expect("move");
        upsert_app(&conn, "game.exe", None, T0 + 3).expect("no path");
        let (path, first_seen): (Option<String>, i64) = conn
            .query_row(
                "SELECT exe_path, first_seen_ms FROM apps WHERE id = ?1",
                [id.0],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .expect("row");
        assert_eq!(path.as_deref(), Some(r"E:\new\game.exe"));
        assert_eq!(first_seen, T0);
    }
}
