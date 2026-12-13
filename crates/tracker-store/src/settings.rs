//! The `settings` table (SPEC §5): JSON values by key.

use rusqlite::{Connection, OptionalExtension};
use tracker_base::model::AppKind;
use tracker_base::pause::Pause;

use crate::Result;

/// Settings key for the current pause (SPEC §6.6): a number is the wall
/// time it ends (UTC epoch ms), `null` means until resumed; no row means
/// not paused.
pub const PAUSED_UNTIL_MS: &str = "tracking.paused_until_ms";

/// Settings key: the extension popup shows durations with seconds (task
/// 4.7.2; JSON bool, default on).
pub const POPUP_SHOW_SECONDS: &str = "popup.show_seconds";

/// Settings key: idle time is AFK once the last input is more than this many
/// hours ago, whatever plays (SPEC §4.2.1; whole hours).
pub const PASSIVE_CAP_H: &str = "afk.passive_cap_h";
pub const DEFAULT_PASSIVE_CAP_H: u32 = 3;
pub const MAX_PASSIVE_CAP_H: u32 = 24;

/// Settings keys: seconds without input before time is idle, for apps
/// (and the desktop), browsers and games (SPEC §4.2).
pub const AFK_DEFAULT_S: &str = "afk.default_s";
pub const AFK_BROWSER_S: &str = "afk.browser_s";
pub const AFK_GAME_S: &str = "afk.game_s";
/// Allowed range of every AFK threshold, per-app ones included.
pub const MIN_AFK_S: u32 = 30;
pub const MAX_AFK_S: u32 = 1800;

/// Settings key for the hour the day starts at (SPEC §5.2).
/// Dashboard → every duration shows seconds (task 4.10.1); default on.
pub const DASHBOARD_SHOW_SECONDS: &str = "dashboard.show_seconds";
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

/// [`PASSIVE_CAP_H`]; unset or invalid gives the default, 3.
pub fn passive_cap_h(conn: &Connection) -> Result<u32> {
    let Some(raw) = get_setting(conn, PASSIVE_CAP_H)? else {
        return Ok(DEFAULT_PASSIVE_CAP_H);
    };
    match raw.trim().parse::<u32>() {
        Ok(h) if (1..=MAX_PASSIVE_CAP_H).contains(&h) => Ok(h),
        _ => {
            tracing::warn!(
                key = PASSIVE_CAP_H,
                len = raw.len(),
                "invalid setting value; using the default"
            );
            Ok(DEFAULT_PASSIVE_CAP_H)
        }
    }
}

/// Stores [`PASSIVE_CAP_H`]; the caller checks the range.
pub fn set_passive_cap_h(conn: &Connection, hours: u32) -> Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
        [PASSIVE_CAP_H, hours.to_string().as_str()],
    )?;
    Ok(())
}

/// The AFK threshold per app kind, in seconds (SPEC §4.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AfkThresholds {
    pub default_s: u32,
    pub browser_s: u32,
    pub game_s: u32,
}

impl Default for AfkThresholds {
    fn default() -> Self {
        Self {
            default_s: 180,
            browser_s: 300,
            game_s: 60,
        }
    }
}

impl AfkThresholds {
    pub const fn for_kind(&self, kind: AppKind) -> u32 {
        match kind {
            AppKind::App | AppKind::System => self.default_s,
            AppKind::Browser => self.browser_s,
            AppKind::Game => self.game_s,
        }
    }
}

/// The stored thresholds; each one unset or invalid gives its default.
pub fn afk_thresholds(conn: &Connection) -> Result<AfkThresholds> {
    let read = |key: &str, default: u32| -> Result<u32> {
        let Some(raw) = get_setting(conn, key)? else {
            return Ok(default);
        };
        match raw.trim().parse::<u32>() {
            Ok(s) if (MIN_AFK_S..=MAX_AFK_S).contains(&s) => Ok(s),
            _ => {
                tracing::warn!(
                    key,
                    len = raw.len(),
                    "invalid setting value; using the default"
                );
                Ok(default)
            }
        }
    };
    let d = AfkThresholds::default();
    Ok(AfkThresholds {
        default_s: read(AFK_DEFAULT_S, d.default_s)?,
        browser_s: read(AFK_BROWSER_S, d.browser_s)?,
        game_s: read(AFK_GAME_S, d.game_s)?,
    })
}

/// Stores all three thresholds; the caller checks the range.
pub fn set_afk_thresholds(conn: &Connection, t: AfkThresholds) -> Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2), (?3, ?4), (?5, ?6)",
        [
            AFK_DEFAULT_S,
            t.default_s.to_string().as_str(),
            AFK_BROWSER_S,
            t.browser_s.to_string().as_str(),
            AFK_GAME_S,
            t.game_s.to_string().as_str(),
        ],
    )?;
    Ok(())
}

/// The stored pause, `None` when not paused. An invalid value is logged and
/// read as not paused.
pub fn paused_until(conn: &Connection) -> Result<Option<Pause>> {
    let Some(raw) = get_setting(conn, PAUSED_UNTIL_MS)? else {
        return Ok(None);
    };
    let raw = raw.trim();
    if raw == "null" {
        return Ok(Some(Pause::UntilResumed));
    }
    match raw.parse::<i64>() {
        Ok(t) => Ok(Some(Pause::Until(t))),
        Err(_) => {
            tracing::warn!(
                key = PAUSED_UNTIL_MS,
                len = raw.len(),
                "invalid setting value; not paused"
            );
            Ok(None)
        }
    }
}

/// Stores the pause; `None` removes it.
pub fn set_paused_until(conn: &Connection, pause: Option<Pause>) -> Result<()> {
    let value = match pause {
        None => {
            conn.execute("DELETE FROM settings WHERE key = ?1", [PAUSED_UNTIL_MS])?;
            return Ok(());
        }
        Some(Pause::UntilResumed) => "null".to_owned(),
        Some(Pause::Until(t)) => t.to_string(),
    };
    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
        [PAUSED_UNTIL_MS, value.as_str()],
    )?;
    Ok(())
}

/// A `true` / `false` setting; unset or invalid gives `default`.
fn bool_setting(conn: &Connection, key: &str, default: bool) -> Result<bool> {
    Ok(match get_setting(conn, key)?.as_deref().map(str::trim) {
        Some("false") => false,
        Some("true") => true,
        None => default,
        Some(raw) => {
            tracing::warn!(
                key,
                len = raw.len(),
                "invalid setting value; using the default"
            );
            default
        }
    })
}

fn set_bool_setting(conn: &Connection, key: &str, on: bool) -> Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
        [key, if on { "true" } else { "false" }],
    )?;
    Ok(())
}

/// [`POPUP_SHOW_SECONDS`]; unset or invalid gives the default, on.
pub fn popup_show_seconds(conn: &Connection) -> Result<bool> {
    bool_setting(conn, POPUP_SHOW_SECONDS, true)
}

pub fn set_popup_show_seconds(conn: &Connection, on: bool) -> Result<()> {
    set_bool_setting(conn, POPUP_SHOW_SECONDS, on)
}

/// [`DASHBOARD_SHOW_SECONDS`]; unset or invalid gives the default, on.
pub fn dashboard_show_seconds(conn: &Connection) -> Result<bool> {
    bool_setting(conn, DASHBOARD_SHOW_SECONDS, true)
}

pub fn set_dashboard_show_seconds(conn: &Connection, on: bool) -> Result<()> {
    set_bool_setting(conn, DASHBOARD_SHOW_SECONDS, on)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::open_in_memory;

    #[test]
    fn popup_seconds_default_on_and_round_trip() {
        let conn = open_in_memory().expect("db");
        assert!(popup_show_seconds(&conn).expect("get"));
        set_popup_show_seconds(&conn, false).expect("set");
        assert!(!popup_show_seconds(&conn).expect("get"));
        set_popup_show_seconds(&conn, true).expect("set");
        assert!(popup_show_seconds(&conn).expect("get"));
        set(&conn, POPUP_SHOW_SECONDS, "\"x\"");
        assert!(popup_show_seconds(&conn).expect("get"), "invalid: default");
        assert!(dashboard_show_seconds(&conn).expect("get"));
        set_dashboard_show_seconds(&conn, false).expect("set");
        assert!(!dashboard_show_seconds(&conn).expect("get"));
        assert!(popup_show_seconds(&conn).expect("get"), "separate keys");
    }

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

    #[test]
    fn passive_cap_defaults_to_3_hours_and_round_trips() {
        let conn = open_in_memory().expect("db");
        assert_eq!(passive_cap_h(&conn).expect("read"), 3);
        for h in [1, 24] {
            set_passive_cap_h(&conn, h).expect("write");
            assert_eq!(passive_cap_h(&conn).expect("read"), h);
        }
        for bad in ["0", "25", "-1", "1.5", "x"] {
            set(&conn, PASSIVE_CAP_H, bad);
            assert_eq!(passive_cap_h(&conn).expect("read"), 3, "value {bad:?}");
        }
    }

    #[test]
    fn afk_thresholds_default_round_trip_and_reject_invalid_values() {
        let conn = open_in_memory().expect("db");
        let defaults = AfkThresholds::default();
        assert_eq!(afk_thresholds(&conn).expect("read"), defaults);
        let t = AfkThresholds {
            default_s: 30,
            browser_s: 1800,
            game_s: 45,
        };
        set_afk_thresholds(&conn, t).expect("write");
        assert_eq!(afk_thresholds(&conn).expect("read"), t);
        for bad in ["29", "1801", "-1", "x"] {
            set(&conn, AFK_GAME_S, bad);
            let got = afk_thresholds(&conn).expect("read");
            assert_eq!((got.game_s, got.browser_s), (60, 1800), "value {bad:?}");
        }
    }

    #[test]
    fn pause_round_trips() {
        let conn = open_in_memory().expect("db");
        assert_eq!(paused_until(&conn).expect("read"), None);
        for p in [
            Some(Pause::Until(1_765_000_000_000)),
            Some(Pause::UntilResumed),
            None,
        ] {
            set_paused_until(&conn, p).expect("write");
            assert_eq!(paused_until(&conn).expect("read"), p);
        }
    }

    #[test]
    fn invalid_pause_reads_as_not_paused() {
        let conn = open_in_memory().expect("db");
        set(&conn, PAUSED_UNTIL_MS, "\"soon\"");
        assert_eq!(paused_until(&conn).expect("read"), None);
    }
}
