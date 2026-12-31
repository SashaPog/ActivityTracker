//! The data folder of Activity Tracker, as the app was called up to 0.7.0
//! (SPEC §10.1): its files move into the new folder on the first start.
//!
//! File by file, not the folder as a whole: a browser may still run the old
//! native host from it, and Windows does not rename a folder in use. The
//! database moves under a name of its own first and gets its real one last,
//! so a move that was cut short goes on at the next start and an unfinished
//! one is never opened.

use std::fs;
use std::io;
use std::path::Path;

use tracker_store::DB_FILE;

/// What the database is called until everything else is there.
const MOVING: &str = "tracker.db.moving";
/// What moves with it. The salt belongs to the aliases (SPEC §6.3).
const WITH_IT: [&str; 5] = [
    "tracker.db-wal",
    "tracker.db-shm",
    "salt.bin",
    "backups",
    "logs",
];
/// Made anew by the app, so not worth moving.
const LEFT_BEHIND: [&str; 2] = ["native-host", "EBWebView"];

/// Moves the data from `old` to `new`, if there is any and `new` has none.
/// Returns whether it did. `running`: the old app still writes to it.
pub fn take_over(old: &Path, new: &Path, running: bool) -> io::Result<bool> {
    if new.join(DB_FILE).exists() {
        clean_up(old);
        return Ok(false);
    }
    if !new.join(MOVING).exists() {
        if !old.join(DB_FILE).exists() {
            return Ok(false);
        }
        if running {
            return Err(io::Error::other("Activity Tracker is still running"));
        }
        fs::rename(old.join(DB_FILE), new.join(MOVING))?;
    }
    for name in WITH_IT {
        let from = old.join(name);
        if from.exists() {
            fs::rename(from, new.join(name))?;
        }
    }
    fs::rename(new.join(MOVING), new.join(DB_FILE))?;
    clean_up(old);
    Ok(true)
}

/// Deletes what is left of the old folder, unless it has a database (then
/// somebody still uses the old app). What a browser holds goes next time.
fn clean_up(old: &Path) {
    if !old.exists() || old.join(DB_FILE).exists() {
        return;
    }
    for dir in LEFT_BEHIND {
        let _ = fs::remove_dir_all(old.join(dir));
    }
    let _ = fs::remove_file(old.join("native-host.json"));
    let _ = fs::remove_dir(old); // only if nothing else is in it
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// An old folder with a database that was not closed (its rows are in
    /// the WAL), and an empty new one.
    fn folders(tag: &str) -> (PathBuf, PathBuf) {
        let root =
            std::env::temp_dir().join(format!("hourprint-old-folder-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let (old, new, live) = (root.join("old"), root.join("new"), root.join("live"));
        for dir in [&old.join("backups"), &old.join("native-host"), &new, &live] {
            fs::create_dir_all(dir).expect("mkdir");
        }
        let conn = tracker_store::open(&live.join(DB_FILE)).expect("open");
        conn.execute("INSERT INTO titles (text) VALUES ('kept')", [])
            .expect("row");
        for file in [DB_FILE, "tracker.db-wal", "tracker.db-shm"] {
            fs::copy(live.join(file), old.join(file)).expect("copy");
        }
        fs::write(old.join("salt.bin"), b"salt").expect("salt");
        fs::write(old.join("backups").join("one.db"), b"backup").expect("backup");
        fs::write(old.join("native-host").join("host.exe"), b"host").expect("host");
        (old, new)
    }

    fn assert_moved(old: &Path, new: &Path) {
        let conn = tracker_store::open(&new.join(DB_FILE)).expect("open");
        let kept: i64 = conn
            .query_row("SELECT count(*) FROM titles WHERE text = 'kept'", [], |r| {
                r.get(0)
            })
            .expect("count");
        assert_eq!(kept, 1, "also what was only in the WAL");
        assert_eq!(fs::read(new.join("salt.bin")).expect("salt"), b"salt");
        assert!(new.join("backups").join("one.db").exists());
        assert!(!new.join(MOVING).exists());
        assert!(!old.exists(), "nothing is left of the old folder");
    }

    #[test]
    fn the_data_moves_once() {
        let (old, new) = folders("once");
        assert!(take_over(&old, &new, false).expect("moved"));
        assert_moved(&old, &new);
        assert!(!take_over(&old, &new, false).expect("nothing to do"));
    }

    #[test]
    fn a_move_cut_short_goes_on() {
        let (old, new) = folders("cut-short");
        fs::rename(old.join(DB_FILE), new.join(MOVING)).expect("first step");
        fs::rename(old.join("tracker.db-wal"), new.join("tracker.db-wal")).expect("second");
        assert!(take_over(&old, &new, false).expect("moved"));
        assert_moved(&old, &new);
    }

    #[test]
    fn nothing_moves_while_the_old_app_runs() {
        let (old, new) = folders("running");
        assert!(take_over(&old, &new, true).is_err());
        assert!(old.join(DB_FILE).exists() && !new.join(MOVING).exists());
    }

    #[test]
    fn data_in_the_new_folder_is_never_replaced() {
        let (old, new) = folders("both");
        fs::write(new.join(DB_FILE), b"new").expect("new data");
        assert!(!take_over(&old, &new, false).expect("left alone"));
        assert_eq!(fs::read(new.join(DB_FILE)).expect("read"), b"new");
        assert!(old.join(DB_FILE).exists(), "the old data stays too");
    }

    #[test]
    fn a_new_install_has_nothing_to_move() {
        let (old, new) = folders("new");
        fs::remove_dir_all(&old).expect("no old app");
        assert!(!take_over(&old, &new, false).expect("nothing"));
        assert!(!new.join(DB_FILE).exists());
    }
}
