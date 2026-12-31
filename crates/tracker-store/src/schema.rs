//! Connection setup and schema migrations (SPEC §5).
//!
//! Migrations are embedded SQL files, applied in order. `PRAGMA user_version`
//! holds the number of applied migrations. Each migration runs in its own
//! transaction together with the `user_version` bump, so a failed migration
//! leaves the database at the previous version.

use std::path::Path;
use std::time::Duration;

use rusqlite::{Connection, OpenFlags};

use crate::{Result, StoreError};

/// Embedded migrations; index `i` brings the schema to version `i + 1`.
/// Never edit an entry once it has shipped: append a new one.
const MIGRATIONS: &[&str] = &[
    include_str!("migrations/001_initial.sql"),
    include_str!("migrations/002_browser_kinds.sql"),
    include_str!("migrations/003_segment_end_index.sql"),
    include_str!("migrations/004_privacy.sql"),
    include_str!("migrations/005_categories.sql"),
    include_str!("migrations/006_genres.sql"),
    include_str!("migrations/007_category_colors.sql"),
    include_str!("migrations/008_no_genre_rule.sql"),
    include_str!("migrations/009_what_counts.sql"),
    include_str!("migrations/010_kept_names.sql"),
    include_str!("migrations/011_drop_genres.sql"),
    include_str!("migrations/012_own_name.sql"),
    include_str!("migrations/013_own_program.sql"),
    include_str!("migrations/014_one_own_name.sql"),
];

/// The schema version this build migrates to.
pub const SCHEMA_VERSION: i64 = MIGRATIONS.len() as i64;

/// How long a connection waits on a lock held by another connection.
const BUSY_TIMEOUT: Duration = Duration::from_millis(2000);

/// Opens (creating if needed) the database file, configures it and migrates it.
pub fn open(path: &Path) -> Result<Connection> {
    let mut conn = Connection::open(path)?;
    configure(&conn)?;
    let new = schema_version(&conn)? == 0;
    migrate(&mut conn)?;
    if new {
        crate::settings::seed_new_database(&conn)?;
    }
    refresh_kinds(&conn)?;
    Ok(conn)
}

/// Applies app-kind detection rules added since the apps were recorded.
fn refresh_kinds(conn: &Connection) -> Result<()> {
    let changed = super::repo::refresh_auto_kinds(conn)?;
    if changed > 0 {
        tracing::info!(changed, "app kinds detected");
    }
    Ok(())
}

/// Opens an existing database read-only (for queries). It must already be migrated.
pub fn open_read_only(path: &Path) -> Result<Connection> {
    let conn = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    conn.busy_timeout(BUSY_TIMEOUT)?;
    conn.pragma_update(None, "foreign_keys", true)?;
    crate::cover::register(&conn)?;
    Ok(conn)
}

/// A configured and migrated in-memory database, for tests.
pub fn open_in_memory() -> Result<Connection> {
    let mut conn = Connection::open_in_memory()?;
    configure(&conn)?;
    migrate(&mut conn)?;
    refresh_kinds(&conn)?;
    Ok(conn)
}

/// Applies the connection pragmas from SPEC §5.
///
/// `journal_mode=WAL` is persistent in the file; in-memory databases report
/// `memory` instead, which is fine.
pub fn configure(conn: &Connection) -> Result<()> {
    conn.pragma_update_and_check(None, "journal_mode", "WAL", |_| Ok(()))?;
    conn.pragma_update(None, "synchronous", "NORMAL")?;
    conn.pragma_update(None, "foreign_keys", true)?;
    conn.busy_timeout(BUSY_TIMEOUT)?;
    crate::cover::register(conn)?;
    Ok(())
}

/// The current `user_version`.
pub fn schema_version(conn: &Connection) -> Result<i64> {
    Ok(conn.pragma_query_value(None, "user_version", |r| r.get(0))?)
}

/// Applies all pending migrations. Running it on an up-to-date database is a no-op.
///
/// Fails with [`StoreError::SchemaTooNew`] if the database comes from a newer build.
pub fn migrate(conn: &mut Connection) -> Result<()> {
    let current = schema_version(conn)?;
    if current > SCHEMA_VERSION {
        return Err(StoreError::SchemaTooNew {
            found: current,
            supported: SCHEMA_VERSION,
        });
    }
    for (version, sql) in (1_i64..)
        .zip(MIGRATIONS.iter())
        .skip(current.max(0) as usize)
    {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", version)?;
        tx.commit()?;
        tracing::info!(version, "applied database migration");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table_count(conn: &Connection) -> i64 {
        conn.query_row(
            "SELECT count(*) FROM sqlite_schema WHERE type IN ('table', 'index')",
            [],
            |r| r.get(0),
        )
        .expect("count")
    }

    /// DS.2.2: a new install shows no seconds; a database that exists keeps
    /// what it had, saved or not.
    #[test]
    fn only_a_new_database_starts_without_seconds() {
        use crate::settings::DASHBOARD_SHOW_SECONDS as SECONDS;
        let dir = temp_dir("seconds");
        let path = dir.join("tracker.db");
        let conn = open(&path).expect("new");
        assert!(!SECONDS.read(&conn).expect("read"));

        SECONDS.write(&conn, true).expect("saved by the user");
        drop(conn);
        let conn = open(&path).expect("again");
        assert!(SECONDS.read(&conn).expect("read"));

        conn.execute("DELETE FROM settings", [])
            .expect("never saved");
        drop(conn);
        let conn = open(&path).expect("upgrade");
        assert!(SECONDS.read(&conn).expect("read"));
        drop(conn);
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }

    /// Task 7.12.4: names lose what follows a NUL, and the old passive policy
    /// becomes its signals.
    #[test]
    fn what_counts_is_taken_over_on_upgrade() {
        let conn = Connection::open_in_memory().expect("db");
        for sql in &MIGRATIONS[..8] {
            conn.execute_batch(sql).expect("older schema");
        }
        conn.execute_batch(
            "INSERT INTO apps (exe_name, display_name, passive_policy, first_seen_ms) VALUES \
             ('a.exe', 'Player' || char(0) || 'FileV', 'all', 0), \
             ('b.exe', 'Game', 'mic_only', 0), ('c.exe', NULL, 'none', 0), \
             ('d.exe', 'Editor', NULL, 0)",
        )
        .expect("apps");
        conn.execute_batch(MIGRATIONS[8]).expect("009");
        let mut stmt = conn
            .prepare("SELECT hex(display_name), passive_signals FROM apps ORDER BY exe_name")
            .expect("query");
        let apps: Vec<(String, Option<u8>)> = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .expect("rows")
            .collect::<rusqlite::Result<_>>()
            .expect("apps");
        assert_eq!(
            apps,
            [
                ("506C61796572".into(), Some(15)),
                ("47616D65".into(), Some(12)),
                (String::new(), Some(0)),
                ("456469746F72".into(), None),
            ]
        );
    }

    #[test]
    fn in_memory_db_migrates_to_latest() {
        let conn = open_in_memory().expect("open");
        assert_eq!(schema_version(&conn).expect("version"), SCHEMA_VERSION);
        for table in [
            "apps",
            "titles",
            "sites",
            "urls",
            "categories",
            "category_rules",
            "aliases",
            "privacy_rules",
            "activities",
            "hidden_activities",
            "category_rule_undo",
            "activity_categories",
            "segments",
            "settings",
        ] {
            let n: i64 = conn
                .query_row(
                    "SELECT count(*) FROM sqlite_schema WHERE type = 'table' AND name = ?1",
                    [table],
                    |r| r.get(0),
                )
                .expect("query");
            assert_eq!(n, 1, "missing table {table}");
        }
    }

    /// Task 7.1.1: from the oldest database (0.1.0, schema 1) and the last
    /// release (0.6.0, schema 4) all data stays, and the seeds arrive.
    #[test]
    fn migration_005_keeps_the_data_and_seeds_the_categories() {
        for from in [1, 4] {
            let mut conn = Connection::open_in_memory().expect("open");
            configure(&conn).expect("configure");
            for sql in &MIGRATIONS[..from] {
                conn.execute_batch(sql).expect("old schema");
            }
            conn.pragma_update(None, "user_version", from as i64)
                .expect("version");
            conn.execute_batch(
                "INSERT INTO apps (id, exe_name, first_seen_ms) VALUES (1, 'code.exe', 0); \
                 INSERT INTO aliases (name) VALUES ('Reading'); \
                 INSERT INTO segments (start_ms, end_ms, state, app_id) VALUES (1, 5, 'active', 1);",
            )
            .expect("old data");
            migrate(&mut conn).expect("migrate");
            let count =
                |sql: &str| -> i64 { conn.query_row(sql, [], |r| r.get(0)).expect("count") };
            assert_eq!(count("SELECT count(*) FROM segments WHERE app_id = 1"), 1);
            assert_eq!(count("SELECT count(*) FROM aliases"), 1);
            assert_eq!(count("SELECT count(*) FROM categories"), 11);
            assert_eq!(count("SELECT count(*) FROM category_rules"), 12);
            assert_eq!(count("SELECT count(*) FROM activity_categories"), 0);
        }
    }

    /// Task P.6: genres go, with the rules and rule sets that name one; the
    /// addresses and all other rules stay.
    #[test]
    fn migration_011_takes_the_genres_away_and_nothing_else() {
        let mut conn = Connection::open_in_memory().expect("open");
        configure(&conn).expect("configure");
        for sql in &MIGRATIONS[..10] {
            conn.execute_batch(sql).expect("schema of 0.7.0");
        }
        conn.pragma_update(None, "user_version", 10)
            .expect("version");
        conn.execute_batch(
            "INSERT INTO genres (id, name) VALUES (1, 'Music'); \
             INSERT INTO sites (id, domain) VALUES (1, 'example.com'); \
             INSERT INTO urls (id, site_id, url, genre_id) VALUES \
               (1, 1, 'https://example.com/a', 1), (2, 1, 'https://example.com/b', NULL); \
             INSERT INTO category_rules (match_type, pattern, category_id) \
               VALUES ('genre', 'Music', 9); \
             INSERT INTO category_rule_undo (created_ms, rules_json) VALUES \
               (1, '[{\"match_type\":\"genre\"}]'), (2, '[{\"match_type\":\"app\"}]');",
        )
        .expect("old data");
        migrate(&mut conn).expect("migrate");
        let count = |sql: &str| -> i64 { conn.query_row(sql, [], |r| r.get(0)).expect("count") };
        assert_eq!(count("SELECT count(*) FROM urls WHERE site_id = 1"), 2);
        assert_eq!(count("SELECT count(*) FROM category_rules"), 12);
        assert_eq!(count("SELECT created_ms FROM category_rule_undo"), 2);
        let left =
            "SELECT count(*) FROM sqlite_schema WHERE sql LIKE '%genre_id%' OR name = 'genres'";
        assert_eq!(count(left), 0);
    }

    /// Task P.4.3: the app's own row takes the new program and forgets the old
    /// name, not one set by hand.
    #[test]
    fn migrations_012_and_013_rename_the_app_itself() {
        let app_after = |name: &str| -> (String, Option<String>) {
            let mut conn = Connection::open_in_memory().expect("open");
            configure(&conn).expect("configure");
            for sql in &MIGRATIONS[..11] {
                conn.execute_batch(sql).expect("schema before");
            }
            conn.pragma_update(None, "user_version", 11)
                .expect("version");
            conn.execute(
                "INSERT INTO apps (exe_name, display_name, kind, first_seen_ms) \
                 VALUES ('activity-tracker.exe', ?1, 'app', 0)",
                [name],
            )
            .expect("app");
            migrate(&mut conn).expect("migrate");
            conn.query_row("SELECT exe_name, display_name FROM apps", [], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .expect("app")
        };
        let exe = "hourprint.exe".to_owned();
        assert_eq!(app_after("Activity Tracker"), (exe.clone(), None));
        assert_eq!(app_after("My tracker"), (exe, Some("My tracker".into())));
    }

    #[test]
    fn the_name_of_a_dev_build_goes_but_not_one_set_by_hand() {
        let name_after = |name: &str| -> String {
            let mut conn = Connection::open_in_memory().expect("open");
            configure(&conn).expect("configure");
            for sql in &MIGRATIONS[..13] {
                conn.execute_batch(sql).expect("schema before");
            }
            conn.pragma_update(None, "user_version", 13)
                .expect("version");
            conn.execute(
                "INSERT INTO apps (exe_name, display_name, kind, first_seen_ms) \
                 VALUES ('hourprint.exe', ?1, 'app', 0)",
                [name],
            )
            .expect("app");
            migrate(&mut conn).expect("migrate");
            conn.query_row("SELECT display_name FROM apps", [], |r| r.get(0))
                .expect("name")
        };
        assert_eq!(name_after("Hourprint DEV"), "Hourprint");
        assert_eq!(name_after("My tracker"), "My tracker");
    }

    #[test]
    fn new_category_colors_leave_the_users_own() {
        let mut conn = Connection::open_in_memory().expect("open");
        configure(&conn).expect("configure");
        for sql in &MIGRATIONS[..6] {
            conn.execute_batch(sql).expect("old schema");
        }
        conn.pragma_update(None, "user_version", 6)
            .expect("version");
        conn.execute("UPDATE categories SET color = '#123456' WHERE id = 1", [])
            .expect("the user's color");
        migrate(&mut conn).expect("migrate");
        let color = |id: i64| -> String {
            let sql = "SELECT color FROM categories WHERE id = ?1";
            conn.query_row(sql, [id], |r| r.get(0)).expect("color")
        };
        assert_eq!(color(1), "#123456");
        assert_eq!(color(2), "#a78bfa");
    }

    #[test]
    fn rerunning_migrations_is_a_no_op() {
        let mut conn = open_in_memory().expect("open");
        let before = table_count(&conn);
        migrate(&mut conn).expect("second migrate");
        migrate(&mut conn).expect("third migrate");
        assert_eq!(schema_version(&conn).expect("version"), SCHEMA_VERSION);
        assert_eq!(table_count(&conn), before);
    }

    /// What migration 002 lists. Fixed: newer browsers are detected when
    /// they are first seen.
    const BROWSERS_OF_002: [&str; 6] = [
        "chrome.exe",
        "msedge.exe",
        "brave.exe",
        "vivaldi.exe",
        "opera.exe",
        "chromium.exe",
    ];

    #[test]
    fn migration_002_marks_known_browsers_unless_set_by_the_user() {
        let mut conn = Connection::open_in_memory().expect("open");
        conn.execute_batch(MIGRATIONS[0]).expect("001");
        conn.pragma_update(None, "user_version", 1)
            .expect("version");
        for exe in BROWSERS_OF_002 {
            conn.execute(
                "INSERT INTO apps (exe_name, first_seen_ms) VALUES (?1, 0)",
                [exe],
            )
            .expect("browser");
        }
        conn.execute_batch(
            "INSERT INTO apps (exe_name, first_seen_ms) VALUES ('code.exe', 0); \
             UPDATE apps SET kind = 'game', kind_manual = 1 WHERE exe_name = 'opera.exe';",
        )
        .expect("others");
        migrate(&mut conn).expect("migrate");

        let kind = |exe: &str| -> String {
            conn.query_row("SELECT kind FROM apps WHERE exe_name = ?1", [exe], |r| {
                r.get(0)
            })
            .expect("kind")
        };
        for exe in BROWSERS_OF_002 {
            let expected = if exe == "opera.exe" {
                "game"
            } else {
                "browser"
            };
            assert_eq!(kind(exe), expected, "{exe}");
        }
        assert_eq!(kind("code.exe"), "app");
    }

    /// Task 6.1: from the oldest database (0.1.0, schema 1) and the last
    /// release (0.5.4, schema 3), segments get their activity and keep all
    /// else.
    #[test]
    fn migration_004_gives_stored_segments_their_activity() {
        for from in [1, 3] {
            let mut conn = Connection::open_in_memory().expect("open");
            for sql in &MIGRATIONS[..from] {
                conn.execute_batch(sql).expect("old schema");
            }
            conn.pragma_update(None, "user_version", from as i64)
                .expect("version");
            conn.execute_batch(
                "INSERT INTO apps (id, exe_name, first_seen_ms) VALUES (1, 'code.exe', 0); \
                 INSERT INTO titles (id, text) VALUES (1, 'a'), (2, 'b'); \
                 INSERT INTO aliases (id, name) VALUES (1, 'Reading'); \
                 INSERT INTO segments (start_ms, end_ms, state, app_id, title_id) VALUES \
                   (0, 1, 'active', 1, 1), (1, 2, 'afk', 1, 1), (2, 3, 'active', 1, 2), \
                   (3, 4, 'active', 1, NULL), (4, 5, 'away', NULL, NULL); \
                 INSERT INTO segments (start_ms, end_ms, state, app_id, private) VALUES \
                   (5, 6, 'active', 1, 1); \
                 INSERT INTO segments (start_ms, end_ms, state, app_id, alias_id) VALUES \
                   (6, 7, 'active', 1, 1);",
            )
            .expect("old rows");
            migrate(&mut conn).expect("migrate");

            let rows: Vec<Option<i64>> = conn
                .prepare("SELECT activity_id FROM segments ORDER BY start_ms")
                .and_then(|mut s| s.query_map([], |r| r.get(0))?.collect())
                .expect("rows");
            assert_eq!(rows[0], rows[1], "one activity, {from}");
            assert_ne!(rows[0], rows[2], "another title, {from}");
            assert!(rows[0].is_some() && rows[2].is_some() && rows[3].is_some());
            assert_eq!(rows[4..], [None, None, None], "away, private, alias");
            let n: i64 = conn
                .query_row("SELECT count(*) FROM activities", [], |r| r.get(0))
                .expect("count");
            assert_eq!(n, 3);
        }
    }

    #[test]
    fn newer_schema_is_rejected() {
        let mut conn = open_in_memory().expect("open");
        conn.pragma_update(None, "user_version", SCHEMA_VERSION + 1)
            .expect("bump");
        assert!(matches!(
            migrate(&mut conn),
            Err(StoreError::SchemaTooNew { found, supported })
                if found == SCHEMA_VERSION + 1 && supported == SCHEMA_VERSION
        ));
    }

    #[test]
    fn pragmas_are_applied() {
        let conn = open_in_memory().expect("open");
        let fk: i64 = conn
            .pragma_query_value(None, "foreign_keys", |r| r.get(0))
            .expect("fk");
        assert_eq!(fk, 1);
        // synchronous: NORMAL = 1
        let sync: i64 = conn
            .pragma_query_value(None, "synchronous", |r| r.get(0))
            .expect("sync");
        assert_eq!(sync, 1);
    }

    /// A fresh folder of its own; the test removes it.
    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("time")
            .as_nanos();
        let name = format!("tracker-schema-{tag}-{}-{nanos}", std::process::id());
        let dir = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&dir).expect("mkdir");
        dir
    }

    #[test]
    fn file_db_uses_wal_and_reopens_cleanly() {
        let dir = temp_dir("wal");
        let path = dir.join("tracker.db");
        {
            let conn = open(&path).expect("open");
            let mode: String = conn
                .pragma_query_value(None, "journal_mode", |r| r.get(0))
                .expect("mode");
            assert_eq!(mode, "wal");
        }
        {
            let conn = open(&path).expect("reopen");
            assert_eq!(schema_version(&conn).expect("version"), SCHEMA_VERSION);
            let ro = open_read_only(&path).expect("read-only");
            assert!(ro.execute("DELETE FROM settings", []).is_err());
        }
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }

    #[test]
    fn schema_constraints_are_enforced() {
        let conn = open_in_memory().expect("open");
        // end before start
        assert!(
            conn.execute(
                "INSERT INTO segments (start_ms, end_ms, state) VALUES (10, 5, 'active')",
                [],
            )
            .is_err()
        );
        // unknown state
        assert!(
            conn.execute(
                "INSERT INTO segments (start_ms, end_ms, state) VALUES (1, 5, 'idle')",
                [],
            )
            .is_err()
        );
        // dangling foreign key
        assert!(
            conn.execute(
                "INSERT INTO segments (start_ms, end_ms, state, app_id) VALUES (1, 5, 'active', 999)",
                [],
            )
            .is_err()
        );
        // alias level requires alias_id
        assert!(
            conn.execute(
                "INSERT INTO privacy_rules (match_type, pattern, level, created_ms) \
                 VALUES ('domain', 'a.com', 'alias', 0)",
                [],
            )
            .is_err()
        );
        conn.execute(
            "INSERT INTO segments (start_ms, end_ms, state) VALUES (1, 5, 'active')",
            [],
        )
        .expect("valid segment");
    }
}
