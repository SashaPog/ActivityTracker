//! What the user is told when the app can't start because of its database
//! (SPEC §10.1, task R.0.3). Release builds have no console, so without a
//! message box the app would just disappear.

use std::path::Path;
use tracker_base::flavour::APP_NAME;

use tracker_store::StoreError;

const CAPTION: &str = APP_NAME;

/// Shows a blocking error message (Windows); elsewhere it only logs.
pub fn error_box(text: &str) {
    #[cfg(windows)]
    tracker_win::error_box(CAPTION, text);
    #[cfg(not(windows))]
    tracing::error!(CAPTION, text, "error box");
}

/// The step that failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// The data of the app under its old name.
    TakeOver,
    Backup,
    Open,
}

/// The text of the message box: what happened, that nothing was changed, and
/// what to do.
fn message(step: Step, e: &StoreError, data_dir: &Path) -> String {
    let dir = data_dir.display();
    if let StoreError::SchemaTooNew { .. } = e {
        return "Your data was last used by a newer version of Hourprint, which this \
                version can't read. Nothing was changed.\n\n\
                Install the newest version to continue."
            .to_owned();
    }
    if e.is_damaged_database() {
        return format!(
            "The database is damaged and can't be opened, so the app did not start. Nothing \
             was changed.\n\n\
             To go back to a backup, open this folder:\n{dir}\n\n\
             Move tracker.db, tracker.db-wal and tracker.db-shm somewhere else, then copy the \
             newest file from \"backups\" here and name it tracker.db. Without a backup, the \
             app starts with an empty database once the three files are moved.\n\n{e}"
        );
    }
    match step {
        Step::TakeOver => format!(
            "Hourprint is the new name of Activity Tracker. Its data could not be moved to the \
             new folder, so the app did not start; nothing is lost.\n\n\
             Quit Activity Tracker from the tray, or restart the PC, then start Hourprint \
             again.\n\nNew folder: {dir}\n\n{e}"
        ),
        Step::Backup => format!(
            "Could not back up the database before upgrading, so the app did not start and \
             nothing was changed.\n\nFolder: {dir}\n\n{e}"
        ),
        Step::Open => format!(
            "The database can't be opened, so the app did not start. Check that the disk is \
             not full and that no other program uses the file, then start the app \
             again.\n\nFolder: {dir}\n\n{e}"
        ),
    }
}

/// Logs the failure, tells the user and ends the app.
pub fn fail(step: Step, e: &StoreError, data_dir: &Path) -> ! {
    tracing::error!(error = %e, ?step, "database unavailable; not starting");
    error_box(&message(step, e, data_dir));
    std::process::exit(1);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_db(tag: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("hourprint-startup-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("mkdir");
        dir.join(tracker_store::DB_FILE)
    }

    fn start(db: &Path) -> (Step, StoreError) {
        let now = jiff::Timestamp::now();
        match tracker_store::backup::backup_before_upgrade(db, "9.9.9", now) {
            Err(e) => (Step::Backup, e),
            Ok(_) => (
                Step::Open,
                tracker_store::open(db).expect_err("must not open"),
            ),
        }
    }

    #[test]
    fn a_damaged_database_names_the_backups() {
        let db = temp_db("damaged");
        std::fs::write(&db, vec![b'x'; 8192]).expect("write");
        let (step, e) = start(&db);
        let dir = db.parent().expect("dir");
        let text = message(step, &e, dir);
        assert!(text.contains("is damaged"), "{text}");
        assert!(text.contains(&dir.display().to_string()), "{text}");
        assert_eq!(
            std::fs::read(&db).expect("read"),
            vec![b'x'; 8192],
            "the file is left as it was"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_database_from_a_newer_version_asks_for_an_update_and_makes_no_backup() {
        let db = temp_db("newer");
        let conn = tracker_store::open(&db).expect("open");
        conn.pragma_update(None, "user_version", 999).expect("bump");
        drop(conn);
        let (step, e) = start(&db);
        let dir = db.parent().expect("dir");
        let text = message(step, &e, dir);
        assert!(text.contains("newer version"), "{text}");
        // Each failed start would push a real backup out of the last five.
        assert!(!dir.join("backups").exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn other_errors_say_which_step_failed() {
        let e = StoreError::from(tracker_base::Error::Invariant("disk".into()));
        let dir = Path::new("data");
        assert!(message(Step::Backup, &e, dir).starts_with("Could not back up"));
        assert!(message(Step::Open, &e, dir).starts_with("The database can't be opened"));
    }
}
