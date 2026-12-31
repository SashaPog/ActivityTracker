//! The `settings` table (SPEC §5): JSON values by key, and the settings of
//! the core and the browser module. What a setting is: [`table`].

use std::collections::BTreeMap;

use rusqlite::Connection;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use tracker_base::model::AppKind;
use tracker_base::modules::ModuleId;
use tracker_base::pause::Pause;

use crate::Result;

mod look;
mod report;
pub mod table;

pub use look::{UI_BLOCK_LEVELS, UI_CALM, UI_LAYOUT, UI_MOTION};
pub use report::{REPORT_ANNOUNCED_WEEK, REPORT_NOTIFY};

use table::{AnySetting, Setting, Writer, any, within};

const CORE: &str = "core";
const BROWSER: &str = "browser";
const CATEGORIES: &str = "categories";

/// The settings of this crate.
pub static SETTINGS: &[&dyn AnySetting] = &[
    &DAY_START_HOUR,
    &DASHBOARD_SHOW_SECONDS,
    &DASHBOARD_ONE_ROW,
    &UI_LAYOUT,
    &UI_CALM,
    &UI_MOTION,
    &UI_BLOCK_LEVELS,
    &AFK_DEFAULT_S,
    &AFK_BROWSER_S,
    &AFK_GAME_S,
    &PASSIVE_CAP_H,
    &AFK_TRUST_SYNTHETIC,
    &PAUSED_UNTIL_MS,
    &LAST_VERSION,
    &POPUP_SHOW_SECONDS,
    &QUERY_ALLOWLIST,
    &MODULE_BROWSER,
    &MODULE_VIDEO,
    &MODULE_SOUND,
    &MODULE_MICROPHONE,
    &MODULE_FULLSCREEN,
    &MODULE_GAMEPAD,
    &MODULE_BACKGROUND,
    &MODULE_CATEGORIES,
    &MODULE_REPORTS,
    &REPORT_NOTIFY,
    &REPORT_ANNOUNCED_WEEK,
    &PRIVACY_INCOGNITO,
    &PRIVATE_MODE,
    &PIN_HASH,
    &PIN_DETAILED,
    &PIN_FAILURES,
    &PIN_LOCKED_UNTIL_MS,
    &PRODUCTIVITY_LABELS,
];

/// The names of the five productivity levels, from "Focus work" to
/// "Distracting" (SPEC §5.3): the user renames them, never adds or removes.
pub static PRODUCTIVITY_LABELS: Setting<Vec<String>> = Setting {
    key: "categories.productivity_labels",
    module: CATEGORIES,
    writer: Writer::App,
    default: || DEFAULT_PRODUCTIVITY_LABELS.map(str::to_owned).to_vec(),
    check: five_names,
};

const DEFAULT_PRODUCTIVITY_LABELS: [&str; 5] = [
    "Focus work",
    "Other work",
    "Neutral",
    "Personal",
    "Distracting",
];

/// Five names of 1 to 40 characters, trimmed.
fn five_names(names: Vec<String>) -> std::result::Result<Vec<String>, &'static str> {
    let names: Vec<String> = names.iter().map(|n| n.trim().to_owned()).collect();
    let fits = |n: &String| !n.is_empty() && n.chars().count() <= 40;
    if names.len() == DEFAULT_PRODUCTIVITY_LABELS.len() && names.iter().all(fits) {
        Ok(names)
    } else {
        Err("five names of 1 to 40 characters")
    }
}

/// What the owner chose for each module that has a switch of its own, on
/// unless said otherwise, so that an upgrade leaves everything on that was
/// on. Only the module host writes them (task R.15.2). The overlay keeps
/// `overlay.enabled`.
pub static MODULE_BROWSER: Setting<bool> = module_switch("modules.browser");
pub static MODULE_VIDEO: Setting<bool> = module_switch("modules.video");
pub static MODULE_SOUND: Setting<bool> = module_switch("modules.sound");
pub static MODULE_MICROPHONE: Setting<bool> = module_switch("modules.microphone");
pub static MODULE_FULLSCREEN: Setting<bool> = module_switch("modules.fullscreen");
pub static MODULE_GAMEPAD: Setting<bool> = module_switch("modules.gamepad");
pub static MODULE_BACKGROUND: Setting<bool> = module_switch("modules.background");
pub static MODULE_CATEGORIES: Setting<bool> = module_switch("modules.categories");
pub static MODULE_REPORTS: Setting<bool> = module_switch("modules.reports");

const fn module_switch(key: &'static str) -> Setting<bool> {
    Setting {
        key,
        module: CORE,
        writer: Writer::App,
        default: || true,
        check: any,
    }
}

/// The switch of `id` in the table, `None` for the overlay.
pub fn module_setting(id: ModuleId) -> Option<&'static Setting<bool>> {
    Some(match id {
        ModuleId::Browser => &MODULE_BROWSER,
        ModuleId::Video => &MODULE_VIDEO,
        ModuleId::Sound => &MODULE_SOUND,
        ModuleId::Microphone => &MODULE_MICROPHONE,
        ModuleId::Fullscreen => &MODULE_FULLSCREEN,
        ModuleId::Gamepad => &MODULE_GAMEPAD,
        ModuleId::Background => &MODULE_BACKGROUND,
        ModuleId::Categories => &MODULE_CATEGORIES,
        ModuleId::Reports => &MODULE_REPORTS,
        ModuleId::Overlay => return None,
    })
}

/// What an incognito window records (SPEC §6.6): `time_only` or
/// `not_tracked`.
pub static PRIVACY_INCOGNITO: Setting<String> = Setting {
    key: "privacy.incognito",
    module: CORE,
    writer: Writer::Ui,
    default: || "time_only".to_owned(),
    check: incognito,
};

fn incognito(mode: String) -> std::result::Result<String, &'static str> {
    match mode.as_str() {
        "time_only" | "not_tracked" => Ok(mode),
        _ => Err("must be time_only or not_tracked"),
    }
}

/// "Everything now = Private time" (SPEC §6.6). Not written by the settings
/// command: turning it off early needs the PIN.
pub static PRIVATE_MODE: Setting<bool> = Setting {
    key: "tracking.private_mode",
    module: CORE,
    writer: Writer::App,
    default: || false,
    check: any,
};

/// The Argon2id hash of the PIN (SPEC §6.5); no row without one.
pub static PIN_HASH: Setting<String> = Setting {
    key: "pin.hash",
    module: CORE,
    writer: Writer::App,
    default: String::new,
    check: any,
};

/// Switching to Detailed asks for the PIN. Changing it asks too, so it is not
/// written by the settings command.
pub static PIN_DETAILED: Setting<bool> = Setting {
    key: "pin.detailed_requires_pin",
    module: CORE,
    writer: Writer::App,
    default: || false,
    check: any,
};

/// Wrong tries since the last right one, and until when none is looked at.
pub static PIN_FAILURES: Setting<u32> = Setting {
    key: "pin.failures",
    module: CORE,
    writer: Writer::App,
    default: || 0,
    check: any,
};
pub static PIN_LOCKED_UNTIL_MS: Setting<i64> = Setting {
    key: "pin.locked_until_ms",
    module: CORE,
    writer: Writer::App,
    default: || 0,
    check: any,
};

/// The hour the day starts at (SPEC §5.2).
pub static DAY_START_HOUR: Setting<u32> = Setting {
    key: "day_start_hour",
    module: CORE,
    writer: Writer::Ui,
    default: || DEFAULT_DAY_START_HOUR,
    check: |h| within(h, 0..=23, "must be 0-23"),
};
pub const DEFAULT_DAY_START_HOUR: u32 = 4;

/// Every duration on the dashboard shows seconds (task 4.10.1).
pub static DASHBOARD_SHOW_SECONDS: Setting<bool> = Setting {
    key: "dashboard.show_seconds",
    module: CORE,
    writer: Writer::Ui,
    default: || true,
    check: any,
};

/// What a database made now starts with, where that is not the default an
/// older one keeps: no seconds on the dashboard (DS.2.2, SPEC §9.1).
pub(crate) fn seed_new_database(conn: &Connection) -> Result<()> {
    DASHBOARD_SHOW_SECONDS.write(conn, false)?;
    Ok(())
}

/// The top entries (`app:3`, `site:youtube.com`) that Detailed shows as one
/// row, without their titles or pages (task F.1.14). What is recorded does
/// not change.
pub static DASHBOARD_ONE_ROW: Setting<Vec<String>> = Setting {
    key: "dashboard.one_row",
    module: CORE,
    writer: Writer::Ui,
    default: Vec::new,
    check: entry_ids,
};

/// Each id once, in order; a limit so that no page can grow the table.
fn entry_ids(mut ids: Vec<String>) -> std::result::Result<Vec<String>, &'static str> {
    if ids.len() > 500 || ids.iter().any(|id| id.len() > 300) {
        return Err("too many or too long entry ids");
    }
    ids.sort();
    ids.dedup();
    Ok(ids)
}

/// The extension popup shows durations with seconds (task 4.7.2).
pub static POPUP_SHOW_SECONDS: Setting<bool> = Setting {
    key: "popup.show_seconds",
    module: BROWSER,
    writer: Writer::Ui,
    default: || true,
    check: any,
};

/// The query keys kept per domain, over the built-in ones (SPEC §5.1).
pub static QUERY_ALLOWLIST: Setting<BTreeMap<String, Vec<String>>> = Setting {
    key: "url.query_allowlist",
    module: BROWSER,
    writer: Writer::App,
    default: BTreeMap::new,
    check: any,
};

/// Idle time is AFK once the last input is more than this many hours ago,
/// whatever plays (SPEC §4.2.1).
pub static PASSIVE_CAP_H: Setting<u32> = Setting {
    key: "afk.passive_cap_h",
    module: CORE,
    writer: Writer::Ui,
    default: || DEFAULT_PASSIVE_CAP_H,
    check: |h| within(h, 1..=24, "must be 1-24"),
};
pub const DEFAULT_PASSIVE_CAP_H: u32 = 3;

/// Input that a program made counts as the user's (SPEC §2.2.1).
pub static AFK_TRUST_SYNTHETIC: Setting<bool> = Setting {
    key: "afk.trust_synthetic",
    module: CORE,
    writer: Writer::Ui,
    default: || false,
    check: any,
};

/// Seconds without input before time is idle (SPEC §4.2): apps and the
/// desktop, browsers, games.
pub static AFK_DEFAULT_S: Setting<u32> = afk("afk.default_s", || 180);
pub static AFK_BROWSER_S: Setting<u32> = afk("afk.browser_s", || 300);
pub static AFK_GAME_S: Setting<u32> = afk("afk.game_s", || 60);

const fn afk(key: &'static str, default: fn() -> u32) -> Setting<u32> {
    Setting {
        key,
        module: CORE,
        writer: Writer::Ui,
        default,
        check: check_afk_s,
    }
}

/// The limits of every AFK threshold, per-app ones included.
pub const MIN_AFK_S: u32 = 30;
pub const MAX_AFK_S: u32 = 1800;

pub fn check_afk_s(seconds: u32) -> Result<u32, &'static str> {
    within(seconds, MIN_AFK_S..=MAX_AFK_S, "must be 30-1800")
}

/// The last version of the app that opened the database (SPEC §5.4).
pub static LAST_VERSION: Setting<Option<String>> = Setting {
    key: "app.last_version",
    module: CORE,
    writer: Writer::App,
    default: || None,
    check: any,
};

/// The current pause (SPEC §6.6). Changed with [`set_paused_until`].
static PAUSED_UNTIL_MS: Setting<StoredPause> = Setting {
    key: "tracking.paused_until_ms",
    module: CORE,
    writer: Writer::App,
    default: || StoredPause(None),
    check: any,
};

/// A number is the wall time the pause ends (UTC epoch ms), `null` means
/// until resumed. Not paused is no row, so it is never written.
struct StoredPause(Option<Pause>);

impl Serialize for StoredPause {
    fn serialize<S: Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        match self.0 {
            Some(Pause::Until(t)) => s.serialize_i64(t),
            Some(Pause::UntilResumed) | None => s.serialize_none(),
        }
    }
}

impl<'de> Deserialize<'de> for StoredPause {
    fn deserialize<D: Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let until = Option::<i64>::deserialize(d)?;
        Ok(Self(Some(until.map_or(Pause::UntilResumed, Pause::Until))))
    }
}

/// The stored pause, `None` when not paused.
pub fn paused_until(conn: &Connection) -> Result<Option<Pause>> {
    Ok(PAUSED_UNTIL_MS.read(conn)?.0)
}

/// Stores the pause; `None` removes it.
pub fn set_paused_until(conn: &Connection, pause: Option<Pause>) -> Result<()> {
    if pause.is_none() {
        return PAUSED_UNTIL_MS.reset(conn);
    }
    PAUSED_UNTIL_MS.write(conn, StoredPause(pause)).map(drop)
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
            default_s: (AFK_DEFAULT_S.default)(),
            browser_s: (AFK_BROWSER_S.default)(),
            game_s: (AFK_GAME_S.default)(),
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

pub fn afk_thresholds(conn: &Connection) -> Result<AfkThresholds> {
    Ok(AfkThresholds {
        default_s: AFK_DEFAULT_S.read(conn)?,
        browser_s: AFK_BROWSER_S.read(conn)?,
        game_s: AFK_GAME_S.read(conn)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::open_in_memory;

    #[test]
    fn popup_seconds_default_on_and_round_trip() {
        let conn = open_in_memory().expect("db");
        assert!(POPUP_SHOW_SECONDS.read(&conn).expect("get"));
        POPUP_SHOW_SECONDS.write(&conn, false).expect("set");
        assert!(!POPUP_SHOW_SECONDS.read(&conn).expect("get"));
        POPUP_SHOW_SECONDS.write(&conn, true).expect("set");
        assert!(POPUP_SHOW_SECONDS.read(&conn).expect("get"));
        set(&conn, POPUP_SHOW_SECONDS.key, "\"x\"");
        assert!(
            POPUP_SHOW_SECONDS.read(&conn).expect("get"),
            "invalid: default"
        );
        assert!(DASHBOARD_SHOW_SECONDS.read(&conn).expect("get"));
        DASHBOARD_SHOW_SECONDS.write(&conn, false).expect("set");
        assert!(!DASHBOARD_SHOW_SECONDS.read(&conn).expect("get"));
        assert!(
            POPUP_SHOW_SECONDS.read(&conn).expect("get"),
            "separate keys"
        );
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
        assert_eq!(DAY_START_HOUR.read(&conn).expect("read"), 4);
    }

    #[test]
    fn day_start_hour_reads_the_stored_value() {
        let conn = open_in_memory().expect("db");
        set(&conn, DAY_START_HOUR.key, "0");
        assert_eq!(DAY_START_HOUR.read(&conn).expect("read"), 0);
        set(&conn, DAY_START_HOUR.key, "23");
        assert_eq!(DAY_START_HOUR.read(&conn).expect("read"), 23);
    }

    #[test]
    fn invalid_day_start_hour_falls_back_to_default() {
        let conn = open_in_memory().expect("db");
        for bad in ["24", "-1", "\"6\"", "x", ""] {
            set(&conn, DAY_START_HOUR.key, bad);
            assert_eq!(
                DAY_START_HOUR.read(&conn).expect("read"),
                4,
                "value {bad:?}"
            );
        }
    }

    #[test]
    fn passive_cap_defaults_to_3_hours_and_round_trips() {
        let conn = open_in_memory().expect("db");
        assert_eq!(PASSIVE_CAP_H.read(&conn).expect("read"), 3);
        for h in [1, 24] {
            PASSIVE_CAP_H.write(&conn, h).expect("write");
            assert_eq!(PASSIVE_CAP_H.read(&conn).expect("read"), h);
        }
        for bad in ["0", "25", "-1", "1.5", "x"] {
            set(&conn, PASSIVE_CAP_H.key, bad);
            assert_eq!(PASSIVE_CAP_H.read(&conn).expect("read"), 3, "value {bad:?}");
        }
    }

    #[test]
    fn afk_thresholds_default_round_trip_and_reject_invalid_values() {
        let conn = open_in_memory().expect("db");
        let defaults = AfkThresholds {
            default_s: 180,
            browser_s: 300,
            game_s: 60,
        };
        assert_eq!(afk_thresholds(&conn).expect("read"), defaults);
        let t = AfkThresholds {
            default_s: 30,
            browser_s: 1800,
            game_s: 45,
        };
        AFK_DEFAULT_S.write(&conn, t.default_s).expect("write");
        AFK_BROWSER_S.write(&conn, t.browser_s).expect("write");
        AFK_GAME_S.write(&conn, t.game_s).expect("write");
        assert_eq!(afk_thresholds(&conn).expect("read"), t);
        for bad in ["29", "1801", "-1", "x"] {
            set(&conn, AFK_GAME_S.key, bad);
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
        set(&conn, PAUSED_UNTIL_MS.key, "\"soon\"");
        assert_eq!(paused_until(&conn).expect("read"), None);
    }
}
