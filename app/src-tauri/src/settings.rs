//! All settings of the app: each crate lists its own
//! (`tracker_store::settings::table`), and one command each reads and writes
//! them.

use rusqlite::Connection;
use serde_json::{Map, Value};
use tauri::{AppHandle, Manager};
use tracker_store::settings::table::{AnySetting, Writer};

use crate::Tracker;
use crate::commands::{CmdResult, CommandError, blocking};

pub fn all() -> impl Iterator<Item = &'static dyn AnySetting> {
    let core = tracker_store::settings::SETTINGS.iter();
    core.chain(tracker_overlay::settings::SETTINGS).copied()
}

/// What the two commands reach: never what only the app may write. The
/// overlay's settings belong together with its hotkey and windows, so they
/// have commands of their own.
pub fn for_ui() -> impl Iterator<Item = &'static dyn AnySetting> {
    all().filter(|s| s.writer() == Writer::Ui && s.module() != "overlay")
}

/// Every setting of [`for_ui`] by key.
#[tauri::command]
pub async fn settings_get(app: AppHandle) -> CmdResult<Map<String, Value>> {
    blocking(app, |app| read(&*app.state::<Tracker>().live_reader()?)).await
}

/// What each setting of [`for_ui`] is after a new install.
#[tauri::command]
pub async fn settings_defaults(app: AppHandle) -> CmdResult<Map<String, Value>> {
    blocking(app, |_| defaults()).await
}

/// Read from a new database, so they are what a new install starts with, also
/// where an upgraded one keeps something else.
fn defaults() -> CmdResult<Map<String, Value>> {
    let conn = tracker_store::open_in_memory()?;
    tracker_store::settings::seed_new_database(&conn)?;
    read(&conn)
}

/// Whether Windows shows the time of day with 24 hours.
#[tauri::command]
pub async fn windows_clock_24h(app: AppHandle) -> CmdResult<bool> {
    blocking(app, |_| Ok(tracker_win::clock::is_24h())).await
}

/// Stores the given settings, all or none. They count at once.
#[tauri::command]
pub async fn settings_set(app: AppHandle, changes: Map<String, Value>) -> CmdResult<()> {
    blocking(app, move |app| {
        app.state::<Tracker>()
            .change(|conn| write(conn, &changes))?;
        if changes.contains_key(tracker_store::settings::UI_THEME.key) {
            crate::webview::apply_theme(app);
        }
        // Open popups show seconds or not, and the theme.
        crate::browser::broadcast_status(app);
        Ok(())
    })
    .await
}

fn read(conn: &Connection) -> CmdResult<Map<String, Value>> {
    for_ui()
        .map(|s| Ok((s.key().to_owned(), s.read_json(conn)?)))
        .collect()
}

fn write(conn: &mut Connection, changes: &Map<String, Value>) -> CmdResult<()> {
    let tx = conn
        .transaction()
        .map_err(tracker_store::StoreError::from)?;
    for (key, value) in changes {
        let setting = for_ui()
            .find(|s| s.key() == key)
            .ok_or_else(|| CommandError::InvalidArgument("unknown setting".into()))?;
        setting.write_json(&tx, value.clone())?;
    }
    tx.commit().map_err(tracker_store::StoreError::from)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use rusqlite::OptionalExtension;
    use serde_json::json;
    use tracker_base::modules::{ModuleId, TABLE};
    use tracker_store::open_in_memory;

    use super::*;

    /// What every setting has to do, written down a second time by hand.
    struct Case {
        key: &'static str,
        default: Value,
        /// Rows as 0.5.0 wrote them: read and written back unchanged.
        stored: &'static [&'static str],
        /// Rows that are not valid, besides those in [`DAMAGED`].
        bad: &'static [&'static str],
    }

    /// Never valid, whatever the key.
    const DAMAGED: [&str; 4] = ["", "{", "soon", "[[0]]"];

    fn case(
        key: &'static str,
        default: Value,
        stored: &'static [&'static str],
        bad: &'static [&'static str],
    ) -> Case {
        Case {
            key,
            default,
            stored,
            bad,
        }
    }

    const BOOL: &[&str] = &["true", "false"];
    const NO_BOOL: &[&str] = &["1", "null", "\"true\""];
    const AFK: &[&str] = &["30", "180", "1800"];
    const NO_AFK: &[&str] = &["29", "1801", "-1", "60.5", "\"60\"", "null"];
    const WIDGETS: &str = concat!(
        r#"{"order":["blocks","pill","card"],"#,
        r#""pill":{"on":true,"items":{"app":true,"session":false,"afk":true},"#,
        r#""position":{"type":"custom","monitor":"\\\\.\\DISPLAY2","x":40,"y":-3}},"#,
        r#""card":{"on":false,"items":{"state":true,"session":true,"bar":false,"today":true,"#,
        r#""app_today":true},"position":{"type":"corner","corner":"top_right"}},"#,
        r#""blocks":{"on":true,"items":{"app":true,"browser":true,"games":false,"apps":true,"#,
        r#""today":true},"position":{"type":"corner","corner":"bottom_left"}}}"#
    );

    fn core_cases() -> Vec<Case> {
        let hours = &["24", "-1", "4.5", "\"4\"", "null"];
        let caps = &["0", "25", "-1", "1.5", "null"];
        let pauses = &["1765000000000", "null"];
        let versions = &["\"0.3.0\"", "\"0.5.0\""];
        let lists = &[r#"{"example.com":["id"]}"#, "{}"];
        vec![
            case("day_start_hour", json!(4), &["0", "4", "23"], hours),
            case("dashboard.show_seconds", json!(true), BOOL, NO_BOOL),
            case(
                "privacy.incognito",
                json!("time_only"),
                &["\"not_tracked\"", "\"time_only\""],
                &["\"other\"", "true", "null"],
            ),
            case("tracking.private_mode", json!(false), BOOL, NO_BOOL),
            case("pin.hash", json!(""), &["\"$argon2id$x\""], &["1", "null"]),
            case("pin.detailed_requires_pin", json!(false), BOOL, NO_BOOL),
            case("pin.failures", json!(0), &["0", "7"], &["-1", "null"]),
            case(
                "pin.locked_until_ms",
                json!(0),
                &["0", "1765000000000"],
                &["null"],
            ),
            case("ui.calm", json!(false), BOOL, NO_BOOL),
            case(
                "ui.motion",
                json!("on"),
                &["\"on\"", "\"off\"", "\"system\""],
                &["\"other\"", "true", "null"],
            ),
            case(
                "ui.block_levels",
                json!({}),
                &["{}", r#"{"browser":"compact","games":"detailed"}"#],
                &[r#"{"other":"compact"}"#, r#"{"games":"all"}"#, "[]"],
            ),
            case(
                "ui.layout",
                json!("classic"),
                &["\"ledger\"", "\"classic\""],
                &["\"other\"", "true", "null"],
            ),
            case(
                "dashboard.one_row",
                json!([]),
                &["[]", r#"["app:3","site:youtube.com"]"#],
                &["[1]", "{}", "null"],
            ),
            case(
                "dashboard.hidden",
                json!([]),
                &["[]", r#"["focus"]"#],
                &["[1]", "null"],
            ),
            case(
                "dashboard.order",
                json!([]),
                &["[]", r#"["games","apps"]"#],
                &["[1]", "null"],
            ),
            case(
                "dashboard.block_number",
                json!("used"),
                &["\"used\"", "\"active\""],
                &["\"open\"", "null"],
            ),
            case(
                "dashboard.strip_span",
                json!("last"),
                &["\"last\"", "\"day\"", "\"active\""],
                &["\"week\"", "null"],
            ),
            case(
                "dashboard.strip_height",
                json!("normal"),
                &["\"normal\"", "\"tall\""],
                &["112", "null"],
            ),
            case(
                "ui.theme",
                json!("dark"),
                &["\"dark\"", "\"light\"", "\"system\""],
                &["\"blue\"", "null"],
            ),
            case(
                "ui.time_format",
                json!("24h"),
                &["\"24h\"", "\"12h\"", "\"system\""],
                &["24", "null"],
            ),
            case(
                "ui.open_kind",
                json!("day"),
                &["\"day\"", "\"week\"", "\"month\""],
                &["\"days\"", "null"],
            ),
            case("report.notify", json!(true), BOOL, NO_BOOL),
            case(
                "report.announced_week",
                json!(""),
                &["\"2026-12-07\""],
                &["1", "null"],
            ),
            case("popup.show_seconds", json!(true), BOOL, NO_BOOL),
            case("afk.default_s", json!(180), AFK, NO_AFK),
            case("afk.browser_s", json!(300), AFK, NO_AFK),
            case("afk.game_s", json!(60), AFK, NO_AFK),
            case("afk.trust_synthetic", json!(false), BOOL, NO_BOOL),
            case("afk.passive_cap_h", json!(3), &["1", "3", "24"], caps),
            // The default, not paused, has no JSON of its own: tested below.
            case("tracking.paused_until_ms", json!(null), pauses, &["\"x\""]),
            case("app.last_version", json!(null), versions, &["5"]),
            case(
                "categories.productivity_labels",
                json!([
                    "Focus work",
                    "Other work",
                    "Neutral",
                    "Personal",
                    "Distracting"
                ]),
                &[r#"["a","b","c","d","e"]"#],
                &[r#"["a","b","c","d"]"#, r#"["a","b","c","d"," "]"#, "null"],
            ),
            case("url.query_allowlist", json!({}), lists, &["[1]", "null"]),
        ]
        .into_iter()
        .chain(module_cases())
        .collect()
    }

    /// Every module has a switch, on if never chosen (an upgrade).
    fn module_cases() -> Vec<Case> {
        let keys = TABLE.iter().filter(|d| d.id != ModuleId::Overlay);
        let keys = keys.map(|d| &*Box::leak(format!("modules.{}", d.key).into_boxed_str()));
        keys.map(|key| case(key, json!(true), BOOL, NO_BOOL))
            .collect()
    }

    fn overlay_cases() -> Vec<Case> {
        let item = json!({"app": true, "session": true, "afk": true});
        let card =
            json!({"state": true, "session": true, "bar": true, "today": true, "app_today": true});
        let blocks =
            json!({"app": true, "browser": true, "games": true, "apps": true, "today": true});
        let corner = json!({"type": "corner", "corner": "top_right"});
        let widgets = json!({
            "order": ["pill", "card", "blocks", "categories"],
            "categories": {"on": false, "items": {"app": true, "top": true, "today": true},
                           "position": corner},
            "pill": {"on": false, "items": item, "position": corner},
            "card": {"on": true, "items": card, "position": corner},
            "blocks": {"on": false, "items": blocks, "position": corner},
        });
        let positions = &[
            r#"{"type":"corner","corner":"bottom_left"}"#,
            r#"{"type":"custom","monitor":"\\\\.\\DISPLAY1","x":-8,"y":0}"#,
        ];
        let hotkeys = &["\"Ctrl+Shift+F9\"", "\"Alt+Win+5\""];
        let no_hotkeys = &["\"Shift+O\"", "\"nonsense\"", "7"];
        let no_opacity = &["29", "101", "300", "-1"];
        let items = &[r#"{"app":true,"used":false,"active":false,"afk":true,"game":false}"#];
        vec![
            case("overlay.enabled", json!(false), BOOL, NO_BOOL),
            case("overlay.visible", json!(true), BOOL, NO_BOOL),
            case("overlay.hotkey", json!("Ctrl+Shift+O"), hotkeys, no_hotkeys),
            case(
                "overlay.layout",
                json!("combined"),
                &["\"separate\""],
                &["\"grid\""],
            ),
            case(
                "overlay.position",
                corner,
                positions,
                &[r#"{"type":"middle"}"#],
            ),
            case("overlay.widgets", widgets, &[WIDGETS], &["[1,2]"]),
            case(
                "overlay.opacity",
                json!(85),
                &["30", "85", "100"],
                no_opacity,
            ),
            case("overlay.auto_hide", json!("off"), &["\"games\""], &["true"]),
            case(
                "overlay.session_rule",
                json!("keep"),
                &["\"restart\""],
                &["\"x\""],
            ),
            case(
                "overlay.session_keep_min",
                json!(5),
                &["1", "30"],
                &["0", "31", "256"],
            ),
            case("overlay.show_seconds", json!(true), BOOL, NO_BOOL),
            case("overlay.items", json!(null), items, &["3"]),
        ]
    }

    fn cases() -> Vec<Case> {
        core_cases().into_iter().chain(overlay_cases()).collect()
    }

    fn setting(key: &str) -> &'static dyn AnySetting {
        all().find(|s| s.key() == key).expect("in the table")
    }

    fn put(conn: &Connection, key: &str, raw: &str) {
        let sql = "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)";
        conn.execute(sql, [key, raw]).expect("insert");
    }

    fn raw(conn: &Connection, key: &str) -> Option<String> {
        let sql = "SELECT value FROM settings WHERE key = ?1";
        conn.query_row(sql, [key], |r| r.get(0))
            .optional()
            .expect("query")
    }

    #[test]
    fn every_setting_has_a_case_and_its_own_key() {
        let keys: Vec<_> = all().map(AnySetting::key).collect();
        let unique: BTreeSet<_> = keys.iter().copied().collect();
        assert_eq!(unique.len(), keys.len(), "a key is there twice");
        let tested: BTreeSet<_> = cases().iter().map(|c| c.key).collect();
        assert_eq!(unique, tested);
    }

    #[test]
    fn unset_or_not_valid_gives_the_default() {
        let conn = open_in_memory().expect("db");
        for c in cases() {
            let s = setting(c.key);
            assert_eq!(s.read_json(&conn).expect("read"), c.default, "{}", c.key);
            for bad in DAMAGED.iter().chain(c.bad) {
                put(&conn, c.key, bad);
                let got = s.read_json(&conn).expect("read");
                assert_eq!(got, c.default, "{} = {bad}", c.key);
            }
            s.reset(&conn).expect("reset");
            assert_eq!(raw(&conn, c.key), None, "{}", c.key);
        }
    }

    /// Widgets added after 0.5.0 join what it stored, turned off.
    fn with_new_widgets(stored: &mut Value) -> bool {
        let Some(order) = stored["order"].as_array_mut() else {
            return false;
        };
        order.push(json!("categories"));
        stored["categories"] = json!({"on": false,
            "items": {"app": true, "top": true, "today": true},
            "position": {"type": "corner", "corner": "top_right"}});
        true
    }

    #[test]
    fn what_0_5_0_stored_is_read_and_written_unchanged() {
        let conn = open_in_memory().expect("db");
        for c in cases() {
            let s = setting(c.key);
            for &old in c.stored {
                put(&conn, c.key, old);
                let value = s.read_json(&conn).expect("read");
                let mut expected: Value = serde_json::from_str(old).expect("json");
                let grown = c.key == "overlay.widgets" && with_new_widgets(&mut expected);
                assert_eq!(value, expected, "{} = {old}", c.key);
                s.write_json(&conn, value).expect("write");
                if !grown {
                    assert_eq!(raw(&conn, c.key).as_deref(), Some(old), "{}", c.key);
                }
            }
        }
    }

    #[test]
    fn a_value_outside_the_limits_is_not_stored() {
        let conn = open_in_memory().expect("db");
        for c in cases() {
            for bad in c.bad {
                let value = serde_json::from_str(bad).expect("json");
                let done = setting(c.key).write_json(&conn, value);
                assert!(done.is_err(), "{} = {bad}", c.key);
                assert_eq!(raw(&conn, c.key), None, "{}", c.key);
            }
        }
    }

    fn changes(json: Value) -> Map<String, Value> {
        serde_json::from_value(json).expect("an object")
    }

    #[test]
    fn what_is_set_is_read_back() {
        let mut conn = open_in_memory().expect("db");
        let defaults = read(&conn).expect("read");
        assert_eq!(defaults["day_start_hour"], json!(4));
        assert_eq!(defaults.len(), for_ui().count());
        let new = changes(json!({"afk.game_s": 45, "dashboard.show_seconds": false}));
        write(&mut conn, &new).expect("write");
        let now = read(&conn).expect("read");
        assert_eq!(now["afk.game_s"], json!(45));
        assert_eq!(now["dashboard.show_seconds"], json!(false));
        assert_eq!(now["afk.default_s"], json!(180), "the others stay");
    }

    #[test]
    fn the_defaults_are_those_of_a_new_install() {
        let defaults = defaults().expect("defaults");
        assert_eq!(defaults.len(), for_ui().count());
        assert_eq!(defaults["dashboard.show_seconds"], json!(false));
        assert_eq!(defaults["afk.default_s"], json!(180));
    }

    #[test]
    fn one_value_that_is_not_valid_stores_none() {
        let mut conn = open_in_memory().expect("db");
        for bad in [
            json!({"afk.browser_s": 60, "afk.default_s": 29}),
            json!({"afk.browser_s": 60, "afk.game_s": "60"}),
            json!({"afk.browser_s": 60, "no.such_key": 1}),
            // Not for the UI, though in the table.
            json!({"afk.browser_s": 60, "app.last_version": "0.1.0"}),
            json!({"afk.browser_s": 60, "tracking.paused_until_ms": 1}),
            json!({"afk.browser_s": 60, "overlay.opacity": 50}),
        ] {
            let e = write(&mut conn, &changes(bad)).expect_err("refused");
            assert_eq!(e.code(), "invalid_argument");
            assert_eq!(raw(&conn, "afk.browser_s"), None);
        }
    }

    /// The write command goes by this.
    #[test]
    fn the_ui_may_not_write_what_only_the_app_knows() {
        let own: Vec<_> = all()
            .filter(|s| s.writer() == Writer::App)
            .map(AnySetting::key)
            .collect();
        assert_eq!(
            own,
            [
                "tracking.paused_until_ms",
                "app.last_version",
                "url.query_allowlist",
                "modules.browser",
                "modules.video",
                "modules.sound",
                "modules.microphone",
                "modules.fullscreen",
                "modules.gamepad",
                "modules.background",
                "modules.categories",
                "modules.reports",
                "report.announced_week",
                "tracking.private_mode",
                "pin.hash",
                "pin.detailed_requires_pin",
                "pin.failures",
                "pin.locked_until_ms",
                "categories.productivity_labels",
                "overlay.items"
            ]
        );
    }

    #[test]
    fn every_setting_names_its_module() {
        for s in all() {
            let module = match s.key().split('.').next() {
                Some("overlay") => "overlay",
                Some("popup" | "url") => "browser",
                Some("categories") => "categories",
                Some("report") => "reports",
                _ => "core",
            };
            assert_eq!(s.module(), module, "{}", s.key());
        }
    }
}
