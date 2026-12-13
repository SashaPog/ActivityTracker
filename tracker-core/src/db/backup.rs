//! DB backup before an upgrade (SPEC §10.1): before a new app version or a
//! pending migration touches the database, a copy goes to `backups\`, and
//! the newest [`KEEP_BACKUPS`] are kept. Migrations stay forward-only; a
//! backup is the way back.

use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use rusqlite::{Connection, OpenFlags, OptionalExtension};

use super::schema::{SCHEMA_VERSION, schema_version};
use crate::db::{Result, StoreError};
use crate::error::Error;

/// Folder for backups, next to the database.
pub const BACKUP_DIR: &str = "backups";
/// How many backups are kept.
pub const KEEP_BACKUPS: usize = 5;
/// Settings key: the app version that last opened the DB.
pub const LAST_VERSION: &str = "app.last_version";

const PREFIX: &str = "tracker-";
const SUFFIX: &str = ".db";
/// `20261210-184833`: sorts by time as text.
const STAMP_FORMAT: &str = "%Y%m%d-%H%M%S";
const STAMP_LEN: usize = 15;

/// What an existing database file says about the build that last used it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DbVersion {
    pub schema: i64,
    pub app_version: Option<String>,
}

/// Reads the version of the DB at `path` without changing it; `None` if
/// there is no file yet (first start: nothing to back up).
pub fn read_version(path: &Path) -> Result<Option<DbVersion>> {
    if !path.exists() {
        return Ok(None);
    }
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let schema = schema_version(&conn)?;
    let app_version = if schema == 0 {
        None
    } else {
        conn.query_row(
            "SELECT value FROM settings WHERE key = ?1",
            [LAST_VERSION],
            |r| r.get::<_, String>(0),
        )
        .optional()?
        .map(|v| v.trim().trim_matches('"').to_owned())
    };
    Ok(Some(DbVersion {
        schema,
        app_version,
    }))
}

/// A backup is due when this build differs from the last one in app
/// version or schema (a migration is about to run).
pub fn needs_backup(db: &DbVersion, app_version: &str, schema: i64) -> bool {
    db.schema != schema || db.app_version.as_deref() != Some(app_version)
}

/// `tracker-<old version>-<UTC stamp>.db`; the version is reduced to safe
/// file-name characters, `unknown` when the DB never recorded one.
pub fn backup_name(old_version: Option<&str>, now: DateTime<Utc>) -> String {
    let version: String = old_version
        .unwrap_or("unknown")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .collect();
    let version = if version.is_empty() {
        "unknown".to_owned()
    } else {
        version
    };
    format!("{PREFIX}{version}-{}{SUFFIX}", now.format(STAMP_FORMAT))
}

/// The time stamp of a backup file name, for ordering; `None` for other
/// files.
fn stamp_of(name: &str) -> Option<&str> {
    let stem = name.strip_prefix(PREFIX)?.strip_suffix(SUFFIX)?;
    let stamp = stem.get(stem.len().checked_sub(STAMP_LEN)?..)?;
    stamp
        .chars()
        .all(|c| c.is_ascii_digit() || c == '-')
        .then_some(stamp)
}

/// Of the backup file `names`, those to delete so the newest `keep` stay.
pub fn beyond_keep(names: &[String], keep: usize) -> Vec<String> {
    let mut backups: Vec<(&str, &String)> = names
        .iter()
        .filter_map(|n| stamp_of(n).map(|s| (s, n)))
        .collect();
    // Newest first; the name breaks ties.
    backups.sort_by(|a, b| b.cmp(a));
    backups
        .into_iter()
        .skip(keep)
        .map(|(_, n)| n.clone())
        .collect()
}

/// Copies the DB at `db_path` into `dir` as `name` with `VACUUM INTO`: a
/// consistent copy even while another connection writes. Never overwrites.
pub fn backup_to(db_path: &Path, dir: &Path, name: &str) -> Result<PathBuf> {
    std::fs::create_dir_all(dir).map_err(|e| io_error("create backup dir", &e))?;
    let target = dir.join(name);
    if target.exists() {
        return Err(Error::Invariant(format!("backup {name} already exists")).into());
    }
    let conn = Connection::open_with_flags(db_path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let target_str = target
        .to_str()
        .ok_or_else(|| Error::Invariant("backup path is not UTF-8".into()))?;
    conn.execute("VACUUM INTO ?1", [target_str])?;
    Ok(target)
}

/// Deletes the oldest backups in `dir` beyond `keep`. Returns how many.
/// Tidying only, so a failure (a file held open by another program) is
/// logged, never returned; the next backup tries again.
pub fn prune(dir: &Path, keep: usize) -> usize {
    let names: Vec<String> = match std::fs::read_dir(dir) {
        Ok(entries) => entries
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .collect(),
        Err(e) => {
            tracing::warn!(error = %e, "old backups not listed");
            return 0;
        }
    };
    let mut deleted = 0;
    for name in beyond_keep(&names, keep) {
        match std::fs::remove_file(dir.join(&name)) {
            Ok(()) => deleted += 1,
            Err(e) => tracing::warn!(file = %name, error = %e, "old backup not deleted"),
        }
    }
    deleted
}

/// Before opening the DB at `db_path` with `app_version`: backs it up into
/// `backups\` next to it if this build differs from the last one, then
/// prunes old backups. Returns the new backup, if one was made. An error
/// means the start must stop (SPEC §10.1).
pub fn backup_before_upgrade(
    db_path: &Path,
    app_version: &str,
    now: DateTime<Utc>,
) -> Result<Option<PathBuf>> {
    let Some(db) = read_version(db_path)? else {
        return Ok(None);
    };
    // This build can't use it, and a backup per attempt would push the real
    // ones out.
    if db.schema > SCHEMA_VERSION {
        return Err(StoreError::SchemaTooNew {
            found: db.schema,
            supported: SCHEMA_VERSION,
        });
    }
    if !needs_backup(&db, app_version, SCHEMA_VERSION) {
        return Ok(None);
    }
    let dir = db_path
        .parent()
        .map_or_else(|| PathBuf::from(BACKUP_DIR), |p| p.join(BACKUP_DIR));
    let name = backup_name(db.app_version.as_deref(), now);
    let path = backup_to(db_path, &dir, &name)?;
    let pruned = prune(&dir, KEEP_BACKUPS);
    tracing::info!(
        from_schema = db.schema,
        to_schema = SCHEMA_VERSION,
        pruned,
        "database backed up before upgrade"
    );
    Ok(Some(path))
}

/// Records `app_version` as the last version that opened the DB.
pub fn record_version(conn: &Connection, app_version: &str) -> Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
        [LAST_VERSION, &format!("\"{app_version}\"")],
    )?;
    Ok(())
}

fn io_error(what: &str, e: &std::io::Error) -> Error {
    Error::Invariant(format!("{what}: {e}"))
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "tracker-core-backup-{tag}-{}-{}",
            std::process::id(),
            Utc::now().timestamp_nanos_opt().unwrap_or_default()
        ));
        std::fs::create_dir_all(&dir).expect("mkdir");
        dir
    }

    fn at(s: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 10, 18, 0, s)
            .single()
            .expect("time")
    }

    #[test]
    fn backup_is_due_on_a_new_version_or_schema_only() {
        let db = DbVersion {
            schema: 3,
            app_version: Some("0.3.0".into()),
        };
        assert!(!needs_backup(&db, "0.3.0", 3));
        assert!(needs_backup(&db, "0.3.1", 3), "new app version");
        assert!(needs_backup(&db, "0.3.0", 4), "pending migration");
        let never = DbVersion {
            schema: 3,
            app_version: None,
        };
        assert!(needs_backup(&never, "0.3.0", 3), "data from before 3.9");
    }

    #[test]
    fn names_are_safe_and_sort_by_time() {
        assert_eq!(
            backup_name(Some("0.3.0"), at(7)),
            "tracker-0.3.0-20261210-180007.db"
        );
        assert_eq!(
            backup_name(None, at(7)),
            "tracker-unknown-20261210-180007.db"
        );
        assert_eq!(
            backup_name(Some(r"..\evil"), at(7)),
            "tracker-..evil-20261210-180007.db"
        );
        assert_eq!(
            backup_name(Some("/"), at(7)),
            "tracker-unknown-20261210-180007.db"
        );
    }

    #[test]
    fn rotation_keeps_the_newest_by_time_not_version() {
        let names: Vec<String> = [
            backup_name(Some("0.9.0"), at(1)),
            backup_name(Some("0.3.0"), at(2)),
            backup_name(None, at(3)),
            backup_name(Some("0.4.0"), at(4)),
            "notes.txt".to_owned(),
            "tracker-x.db".to_owned(),
        ]
        .into_iter()
        .collect();
        assert_eq!(
            beyond_keep(&names, 2),
            [
                backup_name(Some("0.3.0"), at(2)),
                backup_name(Some("0.9.0"), at(1))
            ]
        );
        assert!(beyond_keep(&names, 5).is_empty());
    }

    #[test]
    fn first_start_makes_no_backup_and_an_upgrade_makes_one() {
        let dir = temp_dir("upgrade");
        let db = dir.join("tracker.db");
        assert_eq!(
            backup_before_upgrade(&db, "0.3.0", at(0)).expect("none"),
            None
        );

        let conn = crate::db::open(&db).expect("open");
        conn.execute("INSERT INTO titles (text) VALUES ('kept')", [])
            .expect("row");
        // Data from before 3.9: no version recorded yet.
        let first = backup_before_upgrade(&db, "0.3.0", at(1))
            .expect("backup")
            .expect("made");
        assert_eq!(
            first,
            dir.join(BACKUP_DIR)
                .join("tracker-unknown-20261210-180001.db")
        );
        let copy = Connection::open(&first).expect("copy");
        let n: i64 = copy
            .query_row("SELECT count(*) FROM titles WHERE text = 'kept'", [], |r| {
                r.get(0)
            })
            .expect("count");
        assert_eq!(n, 1, "the copy holds the data");

        record_version(&conn, "0.3.0").expect("record");
        assert_eq!(
            read_version(&db).expect("read"),
            Some(DbVersion {
                schema: SCHEMA_VERSION,
                app_version: Some("0.3.0".into())
            })
        );
        assert_eq!(
            backup_before_upgrade(&db, "0.3.0", at(2)).expect("same"),
            None
        );
        assert!(
            backup_before_upgrade(&db, "0.4.0", at(3))
                .expect("new")
                .is_some()
        );
        drop(conn);
        drop(copy);
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }

    #[test]
    fn old_backups_are_pruned_to_five() {
        let dir = temp_dir("prune");
        let db = dir.join("tracker.db");
        let conn = crate::db::open(&db).expect("open");
        for s in 0..7 {
            backup_before_upgrade(&db, &format!("0.{s}.0"), at(s))
                .expect("backup")
                .expect("made");
            record_version(&conn, &format!("0.{s}.0")).expect("record");
        }
        let mut left: Vec<String> = std::fs::read_dir(dir.join(BACKUP_DIR))
            .expect("list")
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .collect();
        left.sort();
        assert_eq!(left.len(), KEEP_BACKUPS);
        assert_eq!(
            left.first().map(String::as_str),
            Some("tracker-0.1.0-20261210-180002.db")
        );
        drop(conn);
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }

    /// Task R.0.4: an old backup another program holds open.
    #[cfg(windows)]
    #[test]
    fn a_locked_old_backup_does_not_fail_the_new_one() {
        use std::os::windows::fs::OpenOptionsExt;

        let dir = temp_dir("locked");
        let db = dir.join("tracker.db");
        drop(crate::db::open(&db).expect("open"));
        let backups = dir.join(BACKUP_DIR);
        std::fs::create_dir_all(&backups).expect("mkdir");
        for s in 0..6 {
            std::fs::write(backups.join(backup_name(Some("0.1.0"), at(s))), b"old").expect("old");
        }
        let oldest = backups.join(backup_name(Some("0.1.0"), at(0)));
        let lock = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&oldest)
            .expect("lock");

        let made = backup_before_upgrade(&db, "0.2.0", at(30))
            .expect("the start goes on")
            .expect("made");
        assert!(made.exists());
        assert!(oldest.exists(), "still locked");
        let left = || std::fs::read_dir(&backups).expect("list").count();
        assert_eq!(left(), KEEP_BACKUPS + 1, "the others were tidied up");

        drop(lock);
        assert_eq!(prune(&backups, KEEP_BACKUPS), 1, "the next try deletes it");
        assert_eq!(left(), KEEP_BACKUPS);
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }

    #[test]
    fn a_failed_backup_is_an_error() {
        let dir = temp_dir("fail");
        let db = dir.join("tracker.db");
        drop(crate::db::open(&db).expect("open"));
        // The backups "folder" is a file: the backup cannot be written.
        std::fs::write(dir.join(BACKUP_DIR), b"x").expect("blocker");
        assert!(backup_before_upgrade(&db, "0.3.0", at(0)).is_err());
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }
}
