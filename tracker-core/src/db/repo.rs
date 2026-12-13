//! Writes: dictionary upserts (SPEC §5).
//!
//! Each upsert returns the row id for a string, inserting it on first sight.
//! Lookups go first so the steady state (string already known) does not write.
//! Statements are prepared through the connection's statement cache.

use rusqlite::{Connection, OptionalExtension, params};

use crate::db::{Result, settings, settings::MAX_AFK_S, settings::MIN_AFK_S};
use crate::error::Error;
use crate::model::{
    AppId, AppKind, AwayReason, IdleRules, Layer, PassivePolicy, Segment, SegmentId, SiteId,
    TitleId, UrlId,
};

/// Returns the id of the app `exe_name` (stored lowercase), inserting it if new.
///
/// `exe_path` is the last seen full path: it is updated when it changes and a
/// `None` never clears a known path. `now_ms` sets `first_seen_ms` on insert only.
/// A new app gets its automatic kind ([`AppKind::detect`]). When a known
/// app's path changes, an automatic `app` kind is upgraded if the new path
/// says browser or game; a kind set by the user is never touched.
/// Sets the app's display name (its FileDescription) unless it has one, so
/// a name set by hand is kept. No write when nothing changes.
pub fn set_display_name_if_missing(conn: &Connection, id: AppId, name: &str) -> Result<()> {
    conn.prepare_cached(
        "UPDATE apps SET display_name = ?1 WHERE id = ?2 AND display_name IS NULL",
    )?
    .execute(params![name, id.0])?;
    Ok(())
}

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

/// Sets an app's own AFK threshold (seconds; the caller checks the range)
/// and passive policy; `None` inherits from its kind. Fails with
/// [`Error::NotFound`] for an unknown app.
pub fn set_app_idle(
    conn: &Connection,
    app: AppId,
    threshold_s: Option<u32>,
    policy: Option<PassivePolicy>,
) -> Result<()> {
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

/// Returns the id of a window title, inserting it if new.
pub fn upsert_title(conn: &Connection, text: &str) -> Result<TitleId> {
    upsert_text(
        conn,
        "SELECT id FROM titles WHERE text = ?1",
        "INSERT INTO titles (text) VALUES (?1)",
        text,
    )
    .map(TitleId)
}

/// Returns the id of a site (`domain`: lowercase host without `www.`), inserting it if new.
pub fn upsert_site(conn: &Connection, domain: &str) -> Result<SiteId> {
    upsert_text(
        conn,
        "SELECT id FROM sites WHERE domain = ?1",
        "INSERT INTO sites (domain) VALUES (?1)",
        domain,
    )
    .map(SiteId)
}

/// Returns the id of a normalized URL (SPEC §5.1) on `site_id`, inserting it if new.
///
/// The site is derived from the URL, so an existing row keeps its `site_id`.
pub fn upsert_url(conn: &Connection, site_id: SiteId, url: &str) -> Result<UrlId> {
    let existing: Option<i64> = conn
        .prepare_cached("SELECT id FROM urls WHERE url = ?1")?
        .query_row([url], |r| r.get(0))
        .optional()?;
    if let Some(id) = existing {
        return Ok(UrlId(id));
    }
    conn.prepare_cached("INSERT INTO urls (site_id, url) VALUES (?1, ?2)")?
        .execute(params![site_id.0, url])?;
    Ok(UrlId(conn.last_insert_rowid()))
}

/// Inserts a segment and returns its row id. `seg.id` is ignored.
pub fn insert_segment(conn: &Connection, seg: &Segment) -> Result<SegmentId> {
    let k = &seg.key;
    conn.prepare_cached(
        "INSERT INTO segments (start_ms, end_ms, layer, state, app_id, title_id, url_id, \
         site_id, alias_id, addr_hash, private, passive_reason, away_reason, category_id, \
         category_manual) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
    )?
    .execute(params![
        seg.start_ms,
        seg.end_ms,
        k.layer.as_str(),
        k.state.as_str(),
        k.app_id.map(|i| i.0),
        k.title_id.map(|i| i.0),
        k.url_id.map(|i| i.0),
        seg.site_id.map(|i| i.0),
        k.alias_id.map(|i| i.0),
        seg.addr_hash,
        k.private,
        seg.passive_reason.0,
        k.away_reason.map(AwayReason::as_str),
        seg.category_id.map(|i| i.0),
        seg.category_manual,
    ])?;
    Ok(SegmentId(conn.last_insert_rowid()))
}

/// Stores the grown end of a segment and the passive reasons seen by then.
fn update_grown_segment(conn: &Connection, id: SegmentId, seg: &Segment) -> Result<()> {
    let n = conn
        .prepare_cached("UPDATE segments SET end_ms = ?1, passive_reason = ?2 WHERE id = ?3")?
        .execute(params![seg.end_ms, seg.passive_reason.0, id.0])?;
    if n == 1 {
        Ok(())
    } else {
        Err(Error::Invariant(format!("segment {} not found", id.0)).into())
    }
}

/// Moves the end of a stored segment. Fails if the row does not exist.
pub fn update_segment_end(conn: &Connection, id: SegmentId, end_ms: i64) -> Result<()> {
    let n = conn
        .prepare_cached("UPDATE segments SET end_ms = ?1 WHERE id = ?2")?
        .execute(params![end_ms, id.0])?;
    if n == 1 {
        Ok(())
    } else {
        Err(Error::Invariant(format!("segment {} not found", id.0)).into())
    }
}

/// Writes a batch of segments in one transaction (SPEC §3.2): a segment with
/// an id has its end and passive reasons updated, one without is inserted. Returns each
/// segment's id in order. On error nothing is written.
pub fn write_segments(conn: &mut Connection, segs: &[Segment]) -> Result<Vec<SegmentId>> {
    let tx = conn.transaction()?;
    let mut ids = Vec::with_capacity(segs.len());
    for seg in segs {
        let id = match seg.id {
            Some(id) => {
                update_grown_segment(&tx, id, seg)?;
                id
            }
            None => insert_segment(&tx, seg)?,
        };
        ids.push(id);
    }
    tx.commit()?;
    Ok(ids)
}

/// The rows of a layer (`?1`) overlapping `[?2, ?3)`.
pub(crate) const OVERLAPPING_SQL: &str = "SELECT id, start_ms, end_ms \
     FROM segments INDEXED BY seg_layer_end \
     WHERE layer = ?1 AND start_ms < ?3 AND end_ms > ?2";

/// Removes `[from_ms, to_ms)` from the stored segments of `layer`: a segment
/// overlapping the range is trimmed, split in two (the tail is a copy of the
/// row) or deleted when it lies inside it.
pub fn cut_range(conn: &Connection, layer: Layer, from_ms: i64, to_ms: i64) -> Result<()> {
    if to_ms <= from_ms {
        return Ok(());
    }
    let hits: Vec<(i64, i64, i64)> = conn
        .prepare_cached(OVERLAPPING_SQL)?
        .query_map(params![layer.as_str(), from_ms, to_ms], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?))
        })?
        .collect::<rusqlite::Result<_>>()?;

    for (id, start, end) in hits {
        if start < from_ms && end > to_ms {
            // Split: copy the row as the tail [to, end), then trim the head.
            conn.prepare_cached(
                "INSERT INTO segments (start_ms, end_ms, layer, state, app_id, title_id, url_id, \
                 site_id, alias_id, addr_hash, private, passive_reason, away_reason, \
                 category_id, category_manual) \
                 SELECT ?1, end_ms, layer, state, app_id, title_id, url_id, site_id, alias_id, \
                 addr_hash, private, passive_reason, away_reason, category_id, category_manual \
                 FROM segments WHERE id = ?2",
            )?
            .execute(params![to_ms, id])?;
            update_segment_end(conn, SegmentId(id), from_ms)?;
        } else if start < from_ms {
            update_segment_end(conn, SegmentId(id), from_ms)?;
        } else if end > to_ms {
            conn.prepare_cached("UPDATE segments SET start_ms = ?1 WHERE id = ?2")?
                .execute(params![to_ms, id])?;
        } else {
            conn.prepare_cached("DELETE FROM segments WHERE id = ?1")?
                .execute([id])?;
        }
    }
    Ok(())
}

/// The retroactive rewrite (SPEC §4.3), in one transaction: for each of
/// `segs` (non-overlapping, one layer each), cuts its range out of the stored
/// segments of its layer and inserts it. Returns the new ids in order.
pub fn replace_segments(conn: &mut Connection, segs: &[Segment]) -> Result<Vec<SegmentId>> {
    let tx = conn.transaction()?;
    let mut ids = Vec::with_capacity(segs.len());
    for seg in segs {
        cut_range(&tx, seg.key.layer, seg.start_ms, seg.end_ms)?;
        ids.push(insert_segment(&tx, seg)?);
    }
    tx.commit()?;
    Ok(ids)
}

fn upsert_text(conn: &Connection, select: &str, insert: &str, value: &str) -> Result<i64> {
    let existing: Option<i64> = conn
        .prepare_cached(select)?
        .query_row([value], |r| r.get(0))
        .optional()?;
    if let Some(id) = existing {
        return Ok(id);
    }
    conn.prepare_cached(insert)?.execute([value])?;
    Ok(conn.last_insert_rowid())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::StoreError;
    use crate::db::schema::open_in_memory;

    const T0: i64 = 1_765_000_000_000;

    fn count(conn: &Connection, table: &str) -> i64 {
        conn.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
            .expect("count")
    }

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
        let t = settings::AfkThresholds {
            default_s: 100,
            browser_s: 200,
            game_s: 90,
        };
        settings::set_afk_thresholds(&conn, t).expect("settings");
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
        use crate::model::{SampleKey, State};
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

    #[test]
    fn titles_are_deduplicated() {
        let conn = open_in_memory().expect("open");
        let a = upsert_title(&conn, "README.md - Code").expect("a");
        let b = upsert_title(&conn, "README.md - Code").expect("b");
        let c = upsert_title(&conn, "readme.md - Code").expect("c");
        assert_eq!(a, b);
        assert_ne!(a, c, "titles are case-sensitive");
        assert_eq!(count(&conn, "titles"), 2);
    }

    #[test]
    fn sites_and_urls_are_deduplicated() {
        let conn = open_in_memory().expect("open");
        let yt = upsert_site(&conn, "youtube.com").expect("site");
        assert_eq!(upsert_site(&conn, "youtube.com").expect("site again"), yt);
        let u1 = upsert_url(&conn, yt, "https://youtube.com/watch?v=abc").expect("url");
        let u2 = upsert_url(&conn, yt, "https://youtube.com/watch?v=abc").expect("url again");
        let u3 = upsert_url(&conn, yt, "https://youtube.com/watch?v=def").expect("other url");
        assert_eq!(u1, u2);
        assert_ne!(u1, u3);
        assert_eq!(count(&conn, "sites"), 1);
        assert_eq!(count(&conn, "urls"), 2);
    }

    #[test]
    fn segment_insert_and_end_update_round_trip() {
        use crate::model::{Layer, SampleKey, State};
        let conn = open_in_memory().expect("open");
        let app = upsert_app(&conn, "code.exe", None, T0).expect("app");
        let key = SampleKey {
            layer: Layer::Main,
            state: State::Afk,
            app_id: Some(app),
            title_id: None,
            url_id: None,
            site_id: None,
            alias_id: None,
            private: false,
            away_reason: None,
        };
        let seg = Segment::new(T0, T0 + 1000, key).expect("segment");
        let id = insert_segment(&conn, &seg).expect("insert");
        update_segment_end(&conn, id, T0 + 5000).expect("update");
        let row: (i64, i64, String, String, Option<i64>, Option<String>) = conn
            .query_row(
                "SELECT start_ms, end_ms, layer, state, app_id, away_reason FROM segments \
                 WHERE id = ?1",
                [id.0],
                |r| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                    ))
                },
            )
            .expect("row");
        assert_eq!(
            row,
            (
                T0,
                T0 + 5000,
                "main".into(),
                "afk".into(),
                Some(app.0),
                None
            )
        );
        assert!(update_segment_end(&conn, SegmentId(id.0 + 1), T0).is_err());
        assert!(
            update_segment_end(&conn, id, T0 - 1).is_err(),
            "end < start"
        );
    }

    fn main_key(app: AppId, state: crate::model::State) -> crate::model::SampleKey {
        crate::model::SampleKey {
            layer: Layer::Main,
            state,
            app_id: Some(app),
            title_id: None,
            url_id: None,
            site_id: None,
            alias_id: None,
            private: false,
            away_reason: None,
        }
    }

    /// (start, end, layer, state, app) relative to T0, ordered by start.
    fn spans(conn: &Connection) -> Vec<(i64, i64, String, String, Option<i64>)> {
        let mut stmt = conn
            .prepare(
                "SELECT start_ms - ?1, end_ms - ?1, layer, state, app_id FROM segments \
                 ORDER BY layer, start_ms",
            )
            .expect("prepare");
        stmt.query_map([T0], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
        })
        .expect("query")
        .collect::<rusqlite::Result<_>>()
        .expect("rows")
    }

    #[test]
    fn cut_range_trims_splits_and_deletes() {
        use crate::model::State;
        let conn = open_in_memory().expect("open");
        let app = upsert_app(&conn, "code.exe", None, T0).expect("app");
        let k = main_key(app, State::Active);
        for (s, e) in [(0, 100), (100, 200), (200, 300), (300, 400)] {
            insert_segment(&conn, &Segment::new(T0 + s, T0 + e, k).expect("seg")).expect("ins");
        }
        let mut bg = Segment::new(T0 + 150, T0 + 160, k).expect("bg");
        bg.key.layer = Layer::BgAudio;
        insert_segment(&conn, &bg).expect("bg");

        // [50, 120): trims the first's end and the second's start.
        cut_range(&conn, Layer::Main, T0 + 50, T0 + 120).expect("cut");
        // [210, 290): splits the third.
        cut_range(&conn, Layer::Main, T0 + 210, T0 + 290).expect("split");
        // [300, 400): deletes the fourth exactly.
        cut_range(&conn, Layer::Main, T0 + 300, T0 + 400).expect("delete");
        // Empty range: no-op.
        cut_range(&conn, Layer::Main, T0 + 10, T0 + 10).expect("empty");

        let a = Some(app.0);
        assert_eq!(
            spans(&conn),
            [
                (150, 160, "bg_audio".into(), "active".into(), a),
                (0, 50, "main".into(), "active".into(), a),
                (120, 200, "main".into(), "active".into(), a),
                (200, 210, "main".into(), "active".into(), a),
                (290, 300, "main".into(), "active".into(), a),
            ],
            "other layers are untouched; the split tail keeps the row's columns"
        );
    }

    #[test]
    fn replace_segments_cuts_then_inserts_atomically() {
        use crate::model::State;
        let mut conn = open_in_memory().expect("open");
        let app = upsert_app(&conn, "code.exe", None, T0).expect("app");
        let other = upsert_app(&conn, "popup.exe", None, T0).expect("app");
        insert_segment(
            &conn,
            &Segment::new(T0, T0 + 60, main_key(app, State::Active)).expect("seg"),
        )
        .expect("ins");
        insert_segment(
            &conn,
            &Segment::new(T0 + 60, T0 + 100, main_key(other, State::Active)).expect("seg"),
        )
        .expect("ins");

        let runs = [
            Segment::new(T0 + 10, T0 + 60, main_key(app, State::Afk)).expect("run"),
            Segment::new(T0 + 60, T0 + 100, main_key(other, State::Afk)).expect("run"),
        ];
        let ids = replace_segments(&mut conn, &runs).expect("replace");
        assert_eq!(ids.len(), 2);
        assert_eq!(
            spans(&conn),
            [
                (0, 10, "main".into(), "active".into(), Some(app.0)),
                (10, 60, "main".into(), "afk".into(), Some(app.0)),
                (60, 100, "main".into(), "afk".into(), Some(other.0)),
            ]
        );

        // A failing insert rolls the whole rewrite back.
        let mut bad =
            Segment::new(T0 + 20, T0 + 30, main_key(AppId(999), State::Afk)).expect("bad");
        bad.key.title_id = Some(TitleId(999));
        let before = spans(&conn);
        assert!(replace_segments(&mut conn, &[runs[0].clone(), bad]).is_err());
        assert_eq!(spans(&conn), before);
    }

    #[test]
    fn write_segments_inserts_and_updates_in_one_transaction() {
        use crate::model::State;
        let mut conn = open_in_memory().expect("open");
        let app = upsert_app(&conn, "code.exe", None, T0).expect("app");
        let k = main_key(app, State::Active);
        let mut stored = Segment::new(T0, T0 + 10, k).expect("seg");
        stored.id = Some(insert_segment(&conn, &stored).expect("ins"));

        stored.end_ms = T0 + 50;
        let fresh = Segment::new(T0 + 50, T0 + 80, k).expect("seg");
        let ids = write_segments(&mut conn, &[stored.clone(), fresh]).expect("write");
        assert_eq!(ids.len(), 2);
        assert_eq!(
            ids[0],
            stored.id.expect("id"),
            "an existing row keeps its id"
        );
        let a = Some(app.0);
        let expected = [
            (0, 50, "main".into(), "active".into(), a),
            (50, 80, "main".into(), "active".into(), a),
        ];
        assert_eq!(spans(&conn), expected);

        // A failing row rolls the whole batch back.
        stored.end_ms = T0 + 60;
        let mut missing = Segment::new(T0 + 80, T0 + 90, k).expect("seg");
        missing.id = Some(SegmentId(999));
        assert!(write_segments(&mut conn, &[stored, missing]).is_err());
        assert_eq!(spans(&conn), expected);
    }

    #[test]
    fn url_requires_an_existing_site() {
        let conn = open_in_memory().expect("open");
        assert!(upsert_url(&conn, SiteId(42), "https://example.com/").is_err());
    }
}
