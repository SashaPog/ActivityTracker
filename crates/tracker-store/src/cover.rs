//! Whether Hidden names may be read (SPEC §6.5). Every query of a connection
//! asks the SQL function `revealed()`: false, so covered, unless the thread
//! that runs the query holds a [`Revealed`].

use std::cell::Cell;

use rusqlite::Connection;
use rusqlite::functions::FunctionFlags;

use crate::Result;

thread_local! {
    static REVEALED: Cell<bool> = const { Cell::new(false) };
}

/// Hidden names are shown to the queries of this thread while this lives.
/// Only the dashboard takes one, and only while it is unlocked.
#[derive(Debug)]
#[must_use = "names are covered again when it is dropped"]
pub struct Revealed {
    before: bool,
}

pub fn reveal() -> Revealed {
    Revealed {
        before: REVEALED.replace(true),
    }
}

impl Drop for Revealed {
    fn drop(&mut self) {
        REVEALED.set(self.before);
    }
}

/// Gives `conn` the function; every connection that reads names needs it.
pub(crate) fn register(conn: &Connection) -> Result<()> {
    conn.create_scalar_function("revealed", 0, FunctionFlags::SQLITE_UTF8, |_| {
        Ok(REVEALED.get())
    })?;
    Ok(())
}
