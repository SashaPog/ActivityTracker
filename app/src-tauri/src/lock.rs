//! Whether the dashboard is unlocked (SPEC §6.5). Held in memory only: a
//! closed window, or five minutes without use, lock it.

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use rusqlite::Connection;
use tauri::{AppHandle, Manager};
use tracker_base::unlock::Unlock;
use tracker_store::cover::{Revealed, reveal};
use tracker_store::pin::has_pin;
use tracker_store::settings::PIN_DETAILED;

use crate::commands::{CmdResult, CommandError};

#[derive(Debug)]
pub struct Lock {
    unlock: Mutex<Unlock>,
    start: Instant,
}

impl Default for Lock {
    fn default() -> Self {
        Self {
            unlock: Mutex::default(),
            start: Instant::now(),
        }
    }
}

impl Lock {
    fn session(&self) -> (MutexGuard<'_, Unlock>, u64) {
        let now = u64::try_from(self.start.elapsed().as_millis()).unwrap_or(u64::MAX);
        let unlock = self.unlock.lock().unwrap_or_else(PoisonError::into_inner);
        (unlock, now)
    }

    pub fn open(&self) {
        let (mut unlock, now) = self.session();
        unlock.open(now);
    }

    pub fn touch(&self) {
        let (mut unlock, now) = self.session();
        unlock.touch(now);
    }

    pub fn close(&self) {
        self.session().0.lock();
    }

    pub fn is_open(&self) -> bool {
        let (unlock, now) = self.session();
        unlock.is_open(now)
    }
}

/// Whether protected things may be done: the session is open, or there is no
/// PIN.
pub fn allowed(app: &AppHandle, conn: &Connection) -> CmdResult<bool> {
    let open = app.try_state::<Lock>().is_some_and(|l| l.is_open());
    open_or_no_pin(open, conn)
}

fn open_or_no_pin(open: bool, conn: &Connection) -> CmdResult<bool> {
    Ok(open || !has_pin(conn)?)
}

/// [`allowed`], or the error that makes the UI ask for the PIN.
pub fn require(app: &AppHandle, conn: &Connection) -> CmdResult<()> {
    if allowed(app, conn)? {
        Ok(())
    } else {
        Err(CommandError::PinRequired)
    }
}

/// Hidden names for the queries of this thread, while the guard lives, if
/// they may be seen. An error keeps them covered.
pub fn reveal_if_allowed(app: &AppHandle, conn: &Connection) -> Option<Revealed> {
    allowed(app, conn).unwrap_or(false).then(reveal)
}

/// Whether page addresses and window titles may be shown: with "Detailed
/// needs the PIN" only when [`allowed`].
pub fn detail_allowed(app: &AppHandle, conn: &Connection) -> CmdResult<bool> {
    Ok(!PIN_DETAILED.read(conn)? || allowed(app, conn)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_a_pin_only_an_open_session_is_let_through() {
        let conn = tracker_store::open_in_memory().expect("db");
        let lock = Lock::default();
        let through = |l: &Lock| open_or_no_pin(l.is_open(), &conn).expect("read");
        assert!(through(&lock), "without a PIN everything is open");
        tracker_store::pin::set_pin(&conn, "1234").expect("pin");
        assert!(!through(&lock));
        lock.open();
        lock.touch();
        assert!(through(&lock));
        lock.close();
        assert!(!through(&lock));
    }
}
