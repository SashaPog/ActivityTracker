//! Overlay settings (SPEC §9.10): one `settings` row per key, JSON values.
//! Reading never fails on a bad value (it is logged and the default used);
//! writing validates first and stores nothing on an invalid value.

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::db::settings::get_setting;
use crate::error::{Error, Result};

pub const ENABLED: &str = "overlay.enabled";
pub const VISIBLE: &str = "overlay.visible";
pub const HOTKEY: &str = "overlay.hotkey";
pub const POSITION: &str = "overlay.position";
pub const ITEMS: &str = "overlay.items";
pub const OPACITY: &str = "overlay.opacity";
pub const AUTO_HIDE: &str = "overlay.auto_hide";

pub const DEFAULT_HOTKEY: &str = "Ctrl+Shift+O";
pub const MIN_OPACITY: u8 = 30;
pub const MAX_OPACITY: u8 = 100;
pub const DEFAULT_OPACITY: u8 = 85;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

/// A corner preset or a position saved by Move mode: the top-left offset in
/// physical px from the work area of the monitor named `monitor`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Position {
    Corner { corner: Corner },
    Custom { monitor: String, x: i32, y: i32 },
}

impl Default for Position {
    fn default() -> Self {
        Position::Corner {
            corner: Corner::TopRight,
        }
    }
}

const fn yes() -> bool {
    true
}

/// Which items the overlay shows; all on by default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Items {
    /// The app in front and the time on it.
    #[serde(default = "yes")]
    pub app: bool,
    #[serde(default = "yes")]
    pub used: bool,
    #[serde(default = "yes")]
    pub active: bool,
    #[serde(default = "yes")]
    pub afk: bool,
    /// With a game in front: its played and AFK time today.
    #[serde(default = "yes")]
    pub game: bool,
}

impl Default for Items {
    fn default() -> Self {
        Self {
            app: true,
            used: true,
            active: true,
            afk: true,
            game: true,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AutoHide {
    #[default]
    Off,
    /// Shown only while a `game`-kind app is in front.
    Games,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OverlaySettings {
    pub enabled: bool,
    pub visible: bool,
    /// Canonical form, e.g. `Ctrl+Shift+O` (see [`parse_hotkey`]).
    pub hotkey: String,
    pub position: Position,
    pub items: Items,
    /// 30–100 (%).
    pub opacity: u8,
    pub auto_hide: AutoHide,
}

impl Default for OverlaySettings {
    fn default() -> Self {
        Self {
            enabled: false,
            visible: true,
            hotkey: DEFAULT_HOTKEY.to_owned(),
            position: Position::default(),
            items: Items::default(),
            opacity: DEFAULT_OPACITY,
            auto_hide: AutoHide::Off,
        }
    }
}

/// A parsed hotkey: modifiers plus one key (`A`–`Z`, `0`–`9`, `F1`–`F24`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hotkey {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
    pub key: String,
}

impl Hotkey {
    /// `Ctrl+Alt+Shift+Win+Key`, the form stored and shown.
    pub fn canonical(&self) -> String {
        self.join("Win")
    }

    /// The form `tauri-plugin-global-shortcut` parses (`Super` for Win).
    pub fn shortcut(&self) -> String {
        self.join("Super")
    }

    fn join(&self, win: &str) -> String {
        let mut parts: Vec<&str> = Vec::with_capacity(5);
        if self.ctrl {
            parts.push("Ctrl");
        }
        if self.alt {
            parts.push("Alt");
        }
        if self.shift {
            parts.push("Shift");
        }
        if self.win {
            parts.push(win);
        }
        parts.push(&self.key);
        parts.join("+")
    }
}

fn valid_key(key: &str) -> Option<String> {
    let up = key.to_ascii_uppercase();
    let mut chars = up.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) if c.is_ascii_alphanumeric() => return Some(up),
        _ => {}
    }
    let n: u8 = up.strip_prefix('F')?.parse().ok()?;
    (1..=24).contains(&n).then_some(up)
}

/// Parses `Ctrl+Shift+O` and the like (case and spaces ignored; `Control`,
/// `Win`, `Super` and `Meta` accepted). It needs Ctrl, Alt or Win, so a
/// hotkey never swallows plain typing.
pub fn parse_hotkey(text: &str) -> Result<Hotkey> {
    let invalid = |reason| Error::InvalidSetting {
        key: HOTKEY,
        reason,
    };
    let mut hk = Hotkey {
        ctrl: false,
        alt: false,
        shift: false,
        win: false,
        key: String::new(),
    };
    for part in text.split('+').map(str::trim) {
        let flag = match part.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => &mut hk.ctrl,
            "alt" => &mut hk.alt,
            "shift" => &mut hk.shift,
            "win" | "super" | "meta" => &mut hk.win,
            _ => {
                if !hk.key.is_empty() {
                    return Err(invalid("more than one key"));
                }
                hk.key = valid_key(part).ok_or_else(|| invalid("unknown key"))?;
                continue;
            }
        };
        *flag = true;
    }
    if hk.key.is_empty() {
        return Err(invalid("no key"));
    }
    if !(hk.ctrl || hk.alt || hk.win) {
        return Err(invalid("needs Ctrl, Alt or Win"));
    }
    Ok(hk)
}

/// Checks `s` and returns it with the hotkey in canonical form.
pub fn validate(mut s: OverlaySettings) -> Result<OverlaySettings> {
    s.hotkey = parse_hotkey(&s.hotkey)?.canonical();
    if !(MIN_OPACITY..=MAX_OPACITY).contains(&s.opacity) {
        return Err(Error::InvalidSetting {
            key: OPACITY,
            reason: "must be 30-100",
        });
    }
    Ok(s)
}

/// One key's value, or `default` when unset or invalid (logged by length).
fn read<T: for<'de> Deserialize<'de>>(conn: &Connection, key: &str, default: T) -> Result<T> {
    let Some(raw) = get_setting(conn, key)? else {
        return Ok(default);
    };
    match serde_json::from_str(&raw) {
        Ok(v) => Ok(v),
        Err(_) => {
            tracing::warn!(
                key,
                len = raw.len(),
                "invalid setting value; using the default"
            );
            Ok(default)
        }
    }
}

/// The stored settings; unset or invalid keys give their defaults.
pub fn load(conn: &Connection) -> Result<OverlaySettings> {
    let d = OverlaySettings::default();
    let hotkey: String = read(conn, HOTKEY, d.hotkey.clone())?;
    let hotkey = match parse_hotkey(&hotkey) {
        Ok(hk) => hk.canonical(),
        Err(_) => {
            tracing::warn!(key = HOTKEY, "invalid setting value; using the default");
            d.hotkey.clone()
        }
    };
    let opacity: u8 = read(conn, OPACITY, d.opacity)?;
    Ok(OverlaySettings {
        enabled: read(conn, ENABLED, d.enabled)?,
        visible: read(conn, VISIBLE, d.visible)?,
        hotkey,
        position: read(conn, POSITION, d.position)?,
        items: read(conn, ITEMS, d.items)?,
        opacity: opacity.clamp(MIN_OPACITY, MAX_OPACITY),
        auto_hide: read(conn, AUTO_HIDE, d.auto_hide)?,
    })
}

fn write<T: Serialize>(conn: &Connection, key: &str, value: &T) -> Result<()> {
    let json = serde_json::to_string(value).map_err(|e| Error::Invariant(e.to_string()))?;
    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
        [key, json.as_str()],
    )?;
    Ok(())
}

/// Validates and stores all overlay settings in one transaction; returns
/// what was stored.
pub fn save(conn: &mut Connection, s: OverlaySettings) -> Result<OverlaySettings> {
    let s = validate(s)?;
    let tx = conn.transaction()?;
    write(&tx, ENABLED, &s.enabled)?;
    write(&tx, VISIBLE, &s.visible)?;
    write(&tx, HOTKEY, &s.hotkey)?;
    write(&tx, POSITION, &s.position)?;
    write(&tx, ITEMS, &s.items)?;
    write(&tx, OPACITY, &s.opacity)?;
    write(&tx, AUTO_HIDE, &s.auto_hide)?;
    tx.commit()?;
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

    #[test]
    fn defaults_when_unset() {
        let conn = open_in_memory().expect("db");
        let s = load(&conn).expect("load");
        assert_eq!(s, OverlaySettings::default());
        assert!(!s.enabled, "off until the owner turns it on");
        assert!(s.visible);
        assert_eq!(s.hotkey, "Ctrl+Shift+O");
        assert_eq!(
            s.position,
            Position::Corner {
                corner: Corner::TopRight
            }
        );
        assert_eq!(s.opacity, 85);
        assert_eq!(s.auto_hide, AutoHide::Off);
        assert!(s.items.app && s.items.used && s.items.active && s.items.afk && s.items.game);
    }

    #[test]
    fn save_and_load_round_trip() {
        let mut conn = open_in_memory().expect("db");
        let s = OverlaySettings {
            enabled: true,
            visible: false,
            hotkey: "shift + ctrl + f9".into(),
            position: Position::Custom {
                monitor: r"\\.\DISPLAY2".into(),
                x: 40,
                y: -3,
            },
            items: Items {
                afk: false,
                ..Items::default()
            },
            opacity: 30,
            auto_hide: AutoHide::Games,
        };
        let stored = save(&mut conn, s.clone()).expect("save");
        assert_eq!(stored.hotkey, "Ctrl+Shift+F9", "canonical form");
        assert_eq!(load(&conn).expect("load"), stored);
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
                Err(Error::InvalidSetting { key: OPACITY, .. })
            ));
        }
        let s = OverlaySettings {
            hotkey: "Shift+A".into(),
            ..OverlaySettings::default()
        };
        assert!(save(&mut conn, s).is_err());
        assert_eq!(get_setting(&conn, ENABLED).expect("get"), None);
    }

    #[test]
    fn bad_stored_values_fall_back_per_key() {
        let conn = open_in_memory().expect("db");
        for (k, v) in [
            (ENABLED, "true"),
            (HOTKEY, "\"nonsense\""),
            (OPACITY, "300"),
            (POSITION, "{\"type\":\"middle\"}"),
            (ITEMS, "{\"afk\":false}"),
        ] {
            conn.execute("INSERT INTO settings (key, value) VALUES (?1, ?2)", [k, v])
                .expect("insert");
        }
        let s = load(&conn).expect("load");
        assert!(s.enabled);
        assert_eq!(s.hotkey, DEFAULT_HOTKEY);
        assert_eq!(s.opacity, 85, "300 does not fit a u8: default");
        assert_eq!(s.position, Position::default());
        assert!(!s.items.afk && s.items.app, "missing items default to on");
    }

    #[test]
    fn hotkeys_parse_to_canonical_form() {
        let ok = |t: &str| parse_hotkey(t).expect(t).canonical();
        assert_eq!(ok("Ctrl+Shift+O"), "Ctrl+Shift+O");
        assert_eq!(ok("shift+control+o"), "Ctrl+Shift+O");
        assert_eq!(ok("Win + Alt + 5"), "Alt+Win+5");
        assert_eq!(ok("Ctrl+F12"), "Ctrl+F12");
        assert_eq!(ok("meta+f24"), "Win+F24");
        assert_eq!(
            parse_hotkey("Super+Ctrl+K").expect("k").shortcut(),
            "Ctrl+Super+K"
        );
        for bad in [
            "",
            "O",
            "Shift+O",
            "Ctrl",
            "Ctrl+O+P",
            "Ctrl+F25",
            "Ctrl+Space",
            "Ctrl+é",
        ] {
            assert!(parse_hotkey(bad).is_err(), "{bad:?}");
        }
    }
}
