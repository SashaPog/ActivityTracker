//! Development helpers, never shipped (SPEC §10.1).
#![forbid(unsafe_code)]

pub mod measure;
mod screens;
#[cfg(windows)]
pub mod sources;
pub mod tick;
pub mod url_keys;

use std::path::{Path, PathBuf};

use jiff::Timestamp;
use tracker_base::error::Error;
use tracker_base::flavour::{Flavour, old_name};
use tracker_store::DB_FILE;
use tracker_store::Result;
use tracker_store::backup::{BACKUP_DIR, KEEP_BACKUPS, backup_name, backup_to, prune};

/// The data dir of `flavour` under `%LOCALAPPDATA%` (Tauri's
/// `app_local_data_dir`).
pub fn data_dir(local_app_data: &Path, flavour: Flavour) -> PathBuf {
    local_app_data.join(flavour.identifier())
}

/// Where the prod DB is: in the old folder until prod is updated to 0.8.0.
pub fn prod_dir(local_app_data: &Path) -> PathBuf {
    let new = data_dir(local_app_data, Flavour::Prod);
    let old = old_name(Flavour::Prod.identifier()).map(|n| local_app_data.join(n));
    match old {
        Some(old) if !new.join(DB_FILE).exists() && old.join(DB_FILE).exists() => old,
        _ => new,
    }
}

/// What [`copy_prod_to_dev`] did.
#[derive(Debug, PartialEq, Eq)]
pub struct CopyReport {
    pub dev_db: PathBuf,
    /// The backup of the dev DB it replaced, if there was one.
    pub dev_backup: Option<PathBuf>,
}

/// Copies the prod DB over the dev DB. Prod is only read (`VACUUM INTO`
/// gives a consistent copy while prod runs); the old dev DB is backed up
/// first. The caller makes sure the dev app is not running.
pub fn copy_prod_to_dev(local_app_data: &Path, now: Timestamp) -> Result<CopyReport> {
    let prod_db = prod_dir(local_app_data).join(DB_FILE);
    if !prod_db.exists() {
        return Err(Error::NotFound("prod database (is the prod data dir there?)").into());
    }
    let dev_dir = data_dir(local_app_data, Flavour::Dev);
    std::fs::create_dir_all(&dev_dir).map_err(|e| io("create dev dir", &e))?;
    let dev_db = dev_dir.join(DB_FILE);

    let dev_backup = if dev_db.exists() {
        let backups = dev_dir.join(BACKUP_DIR);
        let path = backup_to(
            &dev_db,
            &backups,
            &backup_name(Some("dev-before-copy"), now),
        )?;
        prune(&backups, KEEP_BACKUPS);
        Some(path)
    } else {
        None
    };

    let tmp_name = format!("{DB_FILE}.copying");
    let tmp = dev_dir.join(&tmp_name);
    if tmp.exists() {
        std::fs::remove_file(&tmp).map_err(|e| io("remove old temp copy", &e))?;
    }
    backup_to(&prod_db, &dev_dir, &tmp_name)?;
    for side in ["-wal", "-shm"] {
        let p = dev_dir.join(format!("{DB_FILE}{side}"));
        if p.exists() {
            std::fs::remove_file(&p).map_err(|e| io("remove dev WAL files", &e))?;
        }
    }
    std::fs::rename(&tmp, &dev_db).map_err(|e| io("move the copy into place", &e))?;
    Ok(CopyReport { dev_db, dev_backup })
}

fn io(what: &str, e: &std::io::Error) -> Error {
    Error::Invariant(format!("{what}: {e}"))
}

#[cfg(test)]
mod tests {
    use rusqlite::Connection;

    use super::*;

    fn titles(db: &Path) -> Vec<String> {
        let c = Connection::open(db).expect("open");
        c.prepare("SELECT text FROM titles ORDER BY text")
            .expect("prepare")
            .query_map([], |r| r.get(0))
            .expect("query")
            .collect::<rusqlite::Result<_>>()
            .expect("rows")
    }

    #[test]
    fn prod_is_copied_into_dev_and_the_old_dev_db_backed_up() {
        let local = std::env::temp_dir().join(format!(
            "devtools-copy-{}-{}",
            std::process::id(),
            Timestamp::now().as_nanosecond()
        ));
        let now = Timestamp::now();
        assert!(copy_prod_to_dev(&local, now).is_err(), "no prod DB yet");

        let prod_db = data_dir(&local, Flavour::Prod).join(DB_FILE);
        std::fs::create_dir_all(prod_db.parent().expect("dir")).expect("mkdir");
        let prod = tracker_store::open(&prod_db).expect("prod");
        prod.execute("INSERT INTO titles (text) VALUES ('from prod')", [])
            .expect("row");

        let first = copy_prod_to_dev(&local, now).expect("copy");
        assert_eq!(first.dev_backup, None, "no dev DB to back up");
        assert_eq!(titles(&first.dev_db), ["from prod"]);

        let dev = tracker_store::open(&first.dev_db).expect("dev");
        dev.execute("INSERT INTO titles (text) VALUES ('dev only')", [])
            .expect("row");
        drop(dev);
        let second = copy_prod_to_dev(&local, now).expect("copy again");
        let backup = second.dev_backup.expect("old dev DB backed up");
        assert_eq!(titles(&backup), ["dev only", "from prod"]);
        assert_eq!(titles(&second.dev_db), ["from prod"]);
        assert_eq!(titles(&prod_db), ["from prod"], "prod unchanged");
        drop(prod);
        std::fs::remove_dir_all(&local).expect("cleanup");
    }
}
