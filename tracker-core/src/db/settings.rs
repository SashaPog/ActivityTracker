//! Reads of the `settings` table (SPEC §5): JSON values by key.

use rusqlite::{Connection, OptionalExtension};

use crate::error::Result;

/// Settings key for the hour the day starts at (SPEC §5.2).
pub const DAY_START_HOUR: &str = "day_start_hour";
/// Default for [`DAY_START_HOUR`].
pub const DEFAULT_DAY_START_HOUR: u32 = 4;

/// The raw JSON value of a setting, `None` when unset.
pub fn get_setting(conn: &Connection, key: &str) -> Result<Option<String>> {
    let value = conn
        .prepare_cached("SELECT value FROM settings WHERE key = ?1")?
        .query_row([key], |r| r.get(0))
        .optional()?;
    Ok(value)
}

/// `day_start_hour` (0–23). Unset or invalid values give the default, 4.
pub fn day_start_hour(conn: &Connection) -> Result<u32> {
    let Some(raw) = get_setting(conn, DAY_START_HOUR)? else {
        return Ok(DEFAULT_DAY_START_HOUR);
    };
    match raw.trim().parse::<u32>() {
        Ok(h) if h < 24 => Ok(h),
        _ => {
            tracing::warn!(
                key = DAY_START_HOUR,
                len = raw.len(),
                "invalid setting value; using the default"
            );
            Ok(DEFAULT_DAY_START_HOUR)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

    fn set(conn: &Connection, key: &str, value: &str) {
        conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
            [key, value],
        )
        .expect("insert");
    }

    #[test]
    fn day_start_hour_defaults_to_4() {
        let conn = open_in_memory().expect("db");
        assert_eq!(day_start_hour(&conn).expect("read"), 4);
    }

    #[test]
    fn day_start_hour_reads_the_stored_value() {
        let conn = open_in_memory().expect("db");
        set(&conn, DAY_START_HOUR, "0");
        assert_eq!(day_start_hour(&conn).expect("read"), 0);
        set(&conn, DAY_START_HOUR, "23");
        assert_eq!(day_start_hour(&conn).expect("read"), 23);
    }

    #[test]
    fn invalid_day_start_hour_falls_back_to_default() {
        let conn = open_in_memory().expect("db");
        for bad in ["24", "-1", "\"6\"", "x", ""] {
            set(&conn, DAY_START_HOUR, bad);
            assert_eq!(day_start_hour(&conn).expect("read"), 4, "value {bad:?}");
        }
    }
}
