//! Overlay settings (SPEC §9.10): one `settings` row per key, JSON values.
//! Reading never fails on a bad value (it is logged and the default used);
//! writing checks first and stores nothing on an invalid value.

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use tracker_store::Result;
use tracker_store::settings::table::{AnySetting, Setting, Writer, any, within};

use super::hotkey::parse_hotkey;

mod legacy;
mod widgets;

use legacy::LegacyItems;
use widgets::StoredWidgets;
use widgets::yes;
pub use widgets::{Corner, Position, Widget, Widgets};

/// The settings of the overlay. [`OverlaySettings`] holds them together.
pub static SETTINGS: &[&dyn AnySetting] = &[
    &ENABLED,
    &VISIBLE,
    &HOTKEY,
    &LAYOUT,
    &POSITION,
    &WIDGETS,
    &OPACITY,
    &AUTO_HIDE,
    &SESSION_RULE,
    &SESSION_KEEP_MIN,
    &SHOW_SECONDS,
    &LEGACY_ITEMS,
];

static ENABLED: Setting<bool> = entry("overlay.enabled", || false, any);
static VISIBLE: Setting<bool> = entry("overlay.visible", || true, any);
/// Stored in canonical form, e.g. `Ctrl+Shift+O` (see [`parse_hotkey`]).
static HOTKEY: Setting<String> = entry(
    "overlay.hotkey",
    || DEFAULT_HOTKEY.to_owned(),
    |text| parse_hotkey(&text).map(|h| h.canonical()),
);
const DEFAULT_HOTKEY: &str = "Ctrl+Shift+O";
static LAYOUT: Setting<Layout> = entry("overlay.layout", Layout::default, any);
/// The Combined panel's position.
static POSITION: Setting<Position> = entry("overlay.position", Position::default, any);
static WIDGETS: Setting<StoredWidgets> = entry(
    "overlay.widgets",
    || StoredWidgets(Widgets::default()),
    |w| Ok(StoredWidgets(w.0.normalize())),
);
/// In %.
static OPACITY: Setting<u8> = entry(
    "overlay.opacity",
    || 85,
    |v| within(v, 30..=100, "must be 30-100"),
);
static AUTO_HIDE: Setting<AutoHide> = entry("overlay.auto_hide", AutoHide::default, any);
static SESSION_RULE: Setting<SessionRule> =
    entry("overlay.session_rule", SessionRule::default, any);
/// In minutes, for [`SessionRule::Keep`].
static SESSION_KEEP_MIN: Setting<u8> = entry(
    "overlay.session_keep_min",
    || 5,
    |v| within(v, 1..=30, "must be 1-30"),
);
/// Durations with seconds (task 4.7.2).
static SHOW_SECONDS: Setting<bool> = entry("overlay.show_seconds", || true, any);
/// The 3.11 item toggles, read only to migrate them into widget B.
static LEGACY_ITEMS: Setting<Option<LegacyItems>> = Setting {
    key: "overlay.items",
    module: "overlay",
    writer: Writer::App,
    default: || None,
    check: any,
};

const fn entry<T>(
    key: &'static str,
    default: fn() -> T,
    check: fn(T) -> Result<T, &'static str>,
) -> Setting<T> {
    Setting {
        key,
        module: "overlay",
        writer: Writer::Ui,
        default,
        check,
    }
}

/// How the widgets that are on are put on the screen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum Layout {
    /// The widgets that are on, stacked in one panel.
    #[default]
    Combined,
    /// Each widget its own panel and window.
    Separate,
}

/// When the overlay hides by itself.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum AutoHide {
    #[default]
    Off,
    /// Shown only while a `game`-kind app is in front.
    Games,
}

/// When the overlay's session clock restarts (task 3.12.1).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum SessionRule {
    /// Any other app in front restarts it.
    Restart,
    /// It continues when the same app comes back within
    /// `session_keep_min` minutes (and no Away came between).
    #[default]
    Keep,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct OverlaySettings {
    pub enabled: bool,
    pub visible: bool,
    /// Canonical form, e.g. `Ctrl+Shift+O` (see [`parse_hotkey`]).
    pub hotkey: String,
    pub layout: Layout,
    /// The Combined panel's position.
    pub position: Position,
    pub widgets: Widgets,
    /// 30–100 (%).
    pub opacity: u8,
    pub auto_hide: AutoHide,
    pub session_rule: SessionRule,
    /// 1–30 (min), for [`SessionRule::Keep`].
    pub session_keep_min: u8,
    /// Durations with seconds (task 4.7.2).
    #[serde(default = "yes")]
    pub show_seconds: bool,
}

impl OverlaySettings {
    /// The longest break a session continues over; `None` restarts it on
    /// any switch.
    pub fn session_keep_ms(&self) -> Option<i64> {
        match self.session_rule {
            SessionRule::Restart => None,
            SessionRule::Keep => Some(i64::from(self.session_keep_min) * 60_000),
        }
    }
}

impl Default for OverlaySettings {
    fn default() -> Self {
        Self {
            enabled: (ENABLED.default)(),
            visible: (VISIBLE.default)(),
            hotkey: (HOTKEY.default)(),
            layout: (LAYOUT.default)(),
            position: (POSITION.default)(),
            widgets: (WIDGETS.default)().0,
            opacity: (OPACITY.default)(),
            auto_hide: (AUTO_HIDE.default)(),
            session_rule: (SESSION_RULE.default)(),
            session_keep_min: (SESSION_KEEP_MIN.default)(),
            show_seconds: (SHOW_SECONDS.default)(),
        }
    }
}

/// The stored settings; unset or invalid keys give their defaults.
pub fn load(conn: &Connection) -> Result<OverlaySettings> {
    Ok(OverlaySettings {
        enabled: ENABLED.read(conn)?,
        visible: VISIBLE.read(conn)?,
        hotkey: HOTKEY.read(conn)?,
        layout: LAYOUT.read(conn)?,
        position: POSITION.read(conn)?,
        widgets: load_widgets(conn)?,
        opacity: OPACITY.read(conn)?,
        auto_hide: AUTO_HIDE.read(conn)?,
        session_rule: SESSION_RULE.read(conn)?,
        session_keep_min: SESSION_KEEP_MIN.read(conn)?,
        show_seconds: SHOW_SECONDS.read(conn)?,
    })
}

/// Without stored widgets: those the items of 0.3.11 become.
fn load_widgets(conn: &Connection) -> Result<Widgets> {
    if let Some(widgets) = WIDGETS.read_stored(conn)? {
        return Ok(widgets.0);
    }
    let items = LEGACY_ITEMS.read(conn)?;
    Ok(items.map(legacy::migrate).unwrap_or_default())
}

/// Checks and stores all overlay settings in one transaction, or none;
/// returns what was stored. The 3.11 items are removed once widgets are
/// stored.
pub fn save(conn: &mut Connection, s: OverlaySettings) -> Result<OverlaySettings> {
    let tx = conn.transaction()?;
    let stored = OverlaySettings {
        enabled: ENABLED.write(&tx, s.enabled)?,
        visible: VISIBLE.write(&tx, s.visible)?,
        hotkey: HOTKEY.write(&tx, s.hotkey)?,
        layout: LAYOUT.write(&tx, s.layout)?,
        position: POSITION.write(&tx, s.position)?,
        widgets: WIDGETS.write(&tx, StoredWidgets(s.widgets))?.0,
        opacity: OPACITY.write(&tx, s.opacity)?,
        auto_hide: AUTO_HIDE.write(&tx, s.auto_hide)?,
        session_rule: SESSION_RULE.write(&tx, s.session_rule)?,
        session_keep_min: SESSION_KEEP_MIN.write(&tx, s.session_keep_min)?,
        show_seconds: SHOW_SECONDS.write(&tx, s.show_seconds)?,
    };
    LEGACY_ITEMS.reset(&tx)?;
    tx.commit()?;
    Ok(stored)
}

#[cfg(test)]
mod tests {
    use tracker_base::error::Error;
    use tracker_store::{StoreError, open_in_memory};

    use super::*;

    fn set(conn: &Connection, key: &str, value: &str) {
        conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
            [key, value],
        )
        .expect("insert");
    }

    fn raw(conn: &Connection, key: &str) -> Option<String> {
        conn.query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| {
            r.get(0)
        })
        .ok()
    }

    #[test]
    fn defaults_when_unset() {
        let conn = open_in_memory().expect("db");
        let s = load(&conn).expect("load");
        assert_eq!(s, OverlaySettings::default());
        assert!(!s.enabled, "off until the owner turns it on");
        assert!(s.visible);
        assert_eq!(s.hotkey, "Ctrl+Shift+O");
        assert_eq!(s.layout, Layout::Combined);
        assert_eq!(s.position, Position::default());
        assert_eq!(s.opacity, 85);
        assert_eq!(s.auto_hide, AutoHide::Off);
        assert_eq!(s.widgets.on_in_order(), ["card"], "only B");
        assert_eq!(s.widgets.order, ["pill", "card", "blocks", "categories"]);
        assert!(
            s.widgets
                .get("card")
                .is_some_and(|c| c.items.values().all(|&on| on))
        );
        assert_eq!(s.session_rule, SessionRule::Keep);
        assert_eq!(s.session_keep_min, 5);
        assert_eq!(s.session_keep_ms(), Some(5 * 60_000));
    }

    #[test]
    fn session_rule_round_trips_and_restart_has_no_keep() {
        let mut conn = open_in_memory().expect("db");
        let s = OverlaySettings {
            session_rule: SessionRule::Restart,
            session_keep_min: 30,
            ..OverlaySettings::default()
        };
        save(&mut conn, s.clone()).expect("save");
        let back = load(&conn).expect("load");
        assert_eq!(back, s);
        assert_eq!(back.session_keep_ms(), None);
        assert_eq!(raw(&conn, SESSION_RULE.key).as_deref(), Some("\"restart\""));
    }

    #[test]
    fn the_3_12_game_item_loads_as_app_today() {
        let conn = open_in_memory().expect("db");
        set(
            &conn,
            WIDGETS.key,
            r#"{"order":["card","pill","blocks"],"card":{"on":true,"items":{"game":false}}}"#,
        );
        let s = load(&conn).expect("load");
        let card = s.widgets.get("card").expect("card");
        assert!(!card.item_on("app_today"));
        assert!(card.item_on("today"));
        let json = serde_json::to_string(&s.widgets).expect("json");
        assert!(json.contains("\"app_today\":false") && !json.contains("\"game\""));
    }

    #[test]
    fn save_and_load_round_trip() {
        let mut conn = open_in_memory().expect("db");
        let mut widgets = Widgets {
            order: ["blocks", "pill", "card"].map(str::to_owned).to_vec(),
            ..Widgets::default()
        };
        widgets.get_mut("pill").expect("pill").on = true;
        let blocks = widgets.get_mut("blocks").expect("blocks");
        blocks.on = true;
        blocks.set_item("browser", false);
        widgets.set_position(
            "pill",
            Position::Custom {
                monitor: r"\\.\DISPLAY2".into(),
                x: 40,
                y: -3,
            },
        );
        let s = OverlaySettings {
            enabled: true,
            visible: false,
            hotkey: "shift + ctrl + f9".into(),
            layout: Layout::Separate,
            position: Position::Corner {
                corner: Corner::BottomLeft,
            },
            widgets,
            opacity: 30,
            auto_hide: AutoHide::Games,
            session_rule: SessionRule::Restart,
            session_keep_min: 12,
            show_seconds: false,
        };
        let stored = save(&mut conn, s).expect("save");
        assert_eq!(stored.hotkey, "Ctrl+Shift+F9", "canonical form");
        let loaded = load(&conn).expect("load");
        assert_eq!(loaded, stored);
        assert_eq!(loaded.widgets.on_in_order(), ["blocks", "pill", "card"]);
    }

    #[test]
    fn widget_order_always_names_each_widget_once() {
        let mut conn = open_in_memory().expect("db");
        let widgets = Widgets {
            order: ["card", "card", "blocks"].map(str::to_owned).to_vec(),
            ..Widgets::default()
        };
        let s = OverlaySettings {
            widgets,
            ..OverlaySettings::default()
        };
        let stored = save(&mut conn, s).expect("save");
        assert_eq!(
            stored.widgets.order,
            ["card", "blocks", "pill", "categories"]
        );
        set(&conn, WIDGETS.key, r#"{"order":[],"pill":{"on":true}}"#);
        let w = load(&conn).expect("load").widgets;
        assert_eq!(w.order, ["pill", "card", "blocks", "categories"]);
        assert_eq!(w.on_in_order(), ["pill", "card"]);
        assert!(
            w.get("pill").is_some_and(|p| p.item_on("afk")),
            "missing items on"
        );
    }

    #[test]
    fn the_3_11_items_become_widget_b() {
        let mut conn = open_in_memory().expect("db");
        set(&conn, ENABLED.key, "true");
        set(
            &conn,
            LEGACY_ITEMS.key,
            r#"{"app":true,"used":false,"active":false,"afk":true,"game":false}"#,
        );
        let s = load(&conn).expect("load");
        assert!(s.enabled);
        assert_eq!(s.widgets.on_in_order(), ["card"]);
        let card = s.widgets.get("card").expect("card");
        let on = |k| card.item_on(k);
        assert!(on("state") && on("session") && !on("bar") && on("today") && !on("app_today"));
        save(&mut conn, s.clone()).expect("save");
        assert_eq!(raw(&conn, LEGACY_ITEMS.key), None);
        assert_eq!(load(&conn).expect("load"), s);
    }

    #[test]
    fn save_rejects_invalid_values_and_stores_nothing() {
        let mut conn = open_in_memory().expect("db");
        for opacity in [0, 29, 101] {
            let s = OverlaySettings {
                enabled: true,
                opacity,
                ..OverlaySettings::default()
            };
            assert!(matches!(
                save(&mut conn, s),
                Err(StoreError::Base(Error::InvalidSetting {
                    key: "overlay.opacity",
                    ..
                }))
            ));
        }
        let s = OverlaySettings {
            hotkey: "Shift+A".into(),
            ..OverlaySettings::default()
        };
        assert!(save(&mut conn, s).is_err());
        for keep in [0, 31, 255] {
            let s = OverlaySettings {
                enabled: true,
                session_keep_min: keep,
                ..OverlaySettings::default()
            };
            assert!(matches!(
                save(&mut conn, s),
                Err(StoreError::Base(Error::InvalidSetting {
                    key: "overlay.session_keep_min",
                    ..
                }))
            ));
        }
        assert_eq!(raw(&conn, ENABLED.key), None);
        for keep in [1, 30] {
            let s = OverlaySettings {
                session_keep_min: keep,
                ..OverlaySettings::default()
            };
            assert!(save(&mut conn, s).is_ok());
        }
    }

    #[test]
    fn bad_stored_values_fall_back_per_key() {
        let conn = open_in_memory().expect("db");
        for (k, v) in [
            (ENABLED.key, "true"),
            (HOTKEY.key, "\"nonsense\""),
            (OPACITY.key, "300"),
            (POSITION.key, "{\"type\":\"middle\"}"),
            (LAYOUT.key, "\"grid\""),
            (WIDGETS.key, "[1,2]"),
            (SESSION_RULE.key, "\"sometimes\""),
            (SESSION_KEEP_MIN.key, "45"),
        ] {
            set(&conn, k, v);
        }
        let s = load(&conn).expect("load");
        assert!(s.enabled);
        assert_eq!(s.hotkey, DEFAULT_HOTKEY);
        assert_eq!(s.opacity, 85, "300 does not fit a u8: default");
        assert_eq!(s.position, Position::default());
        assert_eq!(s.layout, Layout::Combined);
        assert_eq!(s.widgets, Widgets::default());
        assert_eq!(s.session_rule, SessionRule::Keep);
        assert_eq!(s.session_keep_min, 5, "45 is out of range: default");
    }

    #[test]
    fn show_seconds_defaults_on_and_round_trips() {
        let mut conn = open_in_memory().expect("db");
        assert!(load(&conn).expect("load").show_seconds);
        let s = OverlaySettings {
            show_seconds: false,
            ..OverlaySettings::default()
        };
        save(&mut conn, s).expect("save");
        assert!(!load(&conn).expect("load").show_seconds);
    }
}
