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
pub const LAYOUT: &str = "overlay.layout";
pub const POSITION: &str = "overlay.position";
pub const WIDGETS: &str = "overlay.widgets";
pub const OPACITY: &str = "overlay.opacity";
pub const AUTO_HIDE: &str = "overlay.auto_hide";
pub const SESSION_RULE: &str = "overlay.session_rule";
pub const SESSION_KEEP_MIN: &str = "overlay.session_keep_min";
/// Durations with seconds (task 4.7.2; default on).
pub const SHOW_SECONDS: &str = "overlay.show_seconds";
/// The 3.11 item toggles, read only to migrate them into widget B.
pub const LEGACY_ITEMS: &str = "overlay.items";

pub const DEFAULT_HOTKEY: &str = "Ctrl+Shift+O";
pub const MIN_OPACITY: u8 = 30;
pub const MAX_OPACITY: u8 = 100;
pub const DEFAULT_OPACITY: u8 = 85;
pub const MIN_SESSION_KEEP_MIN: u8 = 1;
pub const MAX_SESSION_KEEP_MIN: u8 = 30;
pub const DEFAULT_SESSION_KEEP_MIN: u8 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Corner {
    pub fn is_bottom(self) -> bool {
        matches!(self, Corner::BottomLeft | Corner::BottomRight)
    }

    pub fn is_left(self) -> bool {
        matches!(self, Corner::TopLeft | Corner::BottomLeft)
    }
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

/// The overlay widgets (SPEC §9.10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WidgetId {
    Pill,
    Card,
    Blocks,
}

impl WidgetId {
    pub const ALL: [WidgetId; 3] = [WidgetId::Pill, WidgetId::Card, WidgetId::Blocks];

    pub fn as_str(self) -> &'static str {
        match self {
            WidgetId::Pill => "pill",
            WidgetId::Card => "card",
            WidgetId::Blocks => "blocks",
        }
    }
}

/// A: one line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PillItems {
    #[serde(default = "yes")]
    pub app: bool,
    #[serde(default = "yes")]
    pub session: bool,
    #[serde(default = "yes")]
    pub afk: bool,
}

/// B: the card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardItems {
    #[serde(default = "yes")]
    pub state: bool,
    #[serde(default = "yes")]
    pub session: bool,
    #[serde(default = "yes")]
    pub bar: bool,
    #[serde(default = "yes")]
    pub today: bool,
    /// The "app today" line (3.12.1; stored as `game` before).
    #[serde(default = "yes", alias = "game")]
    pub app_today: bool,
}

/// C: Browser / Games / Apps today.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlocksItems {
    #[serde(default = "yes")]
    pub app: bool,
    #[serde(default = "yes")]
    pub browser: bool,
    #[serde(default = "yes")]
    pub games: bool,
    #[serde(default = "yes")]
    pub apps: bool,
    #[serde(default = "yes")]
    pub today: bool,
}

macro_rules! all_on {
    ($t:ident { $($f:ident),* }) => {
        impl Default for $t {
            fn default() -> Self {
                Self { $($f: true),* }
            }
        }
    };
}
all_on!(PillItems { app, session, afk });
all_on!(CardItems {
    state,
    session,
    bar,
    today,
    app_today
});
all_on!(BlocksItems {
    app,
    browser,
    games,
    apps,
    today
});

/// One widget: whether it is on, its items and (Separate layout) its own
/// position.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Widget<I> {
    #[serde(default)]
    pub on: bool,
    #[serde(default)]
    pub items: I,
    #[serde(default)]
    pub position: Position,
}

impl<I: Default> Widget<I> {
    fn new(on: bool) -> Self {
        Self {
            on,
            items: I::default(),
            position: Position::default(),
        }
    }
}

/// The widgets and their order (stacking order in Combined, and at a shared
/// corner in Separate).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Widgets {
    #[serde(default = "default_order")]
    pub order: Vec<WidgetId>,
    #[serde(default = "off")]
    pub pill: Widget<PillItems>,
    #[serde(default = "on")]
    pub card: Widget<CardItems>,
    #[serde(default = "off")]
    pub blocks: Widget<BlocksItems>,
}

fn default_order() -> Vec<WidgetId> {
    WidgetId::ALL.to_vec()
}

fn off<I: Default>() -> Widget<I> {
    Widget::new(false)
}

fn on<I: Default>() -> Widget<I> {
    Widget::new(true)
}

impl Default for Widgets {
    /// Only B, the card, is on.
    fn default() -> Self {
        Self {
            order: default_order(),
            pill: off(),
            card: on(),
            blocks: off(),
        }
    }
}

impl Widgets {
    pub fn is_on(&self, id: WidgetId) -> bool {
        match id {
            WidgetId::Pill => self.pill.on,
            WidgetId::Card => self.card.on,
            WidgetId::Blocks => self.blocks.on,
        }
    }

    pub fn position(&self, id: WidgetId) -> &Position {
        match id {
            WidgetId::Pill => &self.pill.position,
            WidgetId::Card => &self.card.position,
            WidgetId::Blocks => &self.blocks.position,
        }
    }

    pub fn set_position(&mut self, id: WidgetId, p: Position) {
        match id {
            WidgetId::Pill => self.pill.position = p,
            WidgetId::Card => self.card.position = p,
            WidgetId::Blocks => self.blocks.position = p,
        }
    }

    /// The widgets that are on, in order.
    pub fn on_in_order(&self) -> Vec<WidgetId> {
        self.order
            .iter()
            .copied()
            .filter(|&id| self.is_on(id))
            .collect()
    }

    /// What each widget shows in the Combined layout (task 4.7.2): the
    /// header (app, site, session) and today's total appear once, in the
    /// first widget in `order` that has them on; later widgets drop those
    /// rows. A widget left with nothing on is dropped. Separate keeps every
    /// widget complete (it does not call this).
    pub fn combined(&self) -> Widgets {
        let mut w = self.clone();
        let mut header = false;
        let mut total = false;
        for id in self.on_in_order() {
            match id {
                WidgetId::Pill => {
                    let i = &mut w.pill.items;
                    if header {
                        i.app = false;
                        i.session = false;
                        i.afk = false;
                    }
                    header |= i.app || i.session;
                    w.pill.on = i.app || i.session || i.afk;
                }
                WidgetId::Card => {
                    let i = &mut w.card.items;
                    if header {
                        i.state = false;
                        i.session = false;
                    }
                    if total {
                        i.today = false;
                    }
                    header |= i.state || i.session;
                    total |= i.today;
                    w.card.on = i.state || i.session || i.bar || i.today || i.app_today;
                }
                WidgetId::Blocks => {
                    let i = &mut w.blocks.items;
                    if header {
                        i.app = false;
                    }
                    if total {
                        i.today = false;
                    }
                    header |= i.app;
                    total |= i.today;
                    w.blocks.on = i.app || i.browser || i.games || i.apps || i.today;
                }
            }
        }
        w
    }

    /// `order` with duplicates dropped and missing widgets appended, so it
    /// always names each widget once.
    fn normalize(&mut self) {
        let mut seen = Vec::with_capacity(WidgetId::ALL.len());
        for id in self.order.iter().copied().chain(WidgetId::ALL) {
            if !seen.contains(&id) {
                seen.push(id);
            }
        }
        self.order = seen;
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Layout {
    /// The widgets that are on, stacked in one panel.
    #[default]
    Combined,
    /// Each widget its own panel and window.
    Separate,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AutoHide {
    #[default]
    Off,
    /// Shown only while a `game`-kind app is in front.
    Games,
}

/// When the overlay's session clock restarts (task 3.12.1).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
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
            enabled: false,
            visible: true,
            hotkey: DEFAULT_HOTKEY.to_owned(),
            layout: Layout::Combined,
            position: Position::default(),
            widgets: Widgets::default(),
            opacity: DEFAULT_OPACITY,
            auto_hide: AutoHide::Off,
            session_rule: SessionRule::Keep,
            session_keep_min: DEFAULT_SESSION_KEEP_MIN,
            show_seconds: true,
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

/// Checks `s` and returns it with the hotkey in canonical form and the
/// widget order naming each widget once.
pub fn validate(mut s: OverlaySettings) -> Result<OverlaySettings> {
    s.hotkey = parse_hotkey(&s.hotkey)?.canonical();
    if !(MIN_OPACITY..=MAX_OPACITY).contains(&s.opacity) {
        return Err(Error::InvalidSetting {
            key: OPACITY,
            reason: "must be 30-100",
        });
    }
    if !(MIN_SESSION_KEEP_MIN..=MAX_SESSION_KEEP_MIN).contains(&s.session_keep_min) {
        return Err(Error::InvalidSetting {
            key: SESSION_KEEP_MIN,
            reason: "must be 1-30",
        });
    }
    s.widgets.normalize();
    Ok(s)
}

/// One key's value, `None` when unset or invalid (logged by length).
fn read_opt<T: for<'de> Deserialize<'de>>(conn: &Connection, key: &str) -> Result<Option<T>> {
    let Some(raw) = get_setting(conn, key)? else {
        return Ok(None);
    };
    match serde_json::from_str(&raw) {
        Ok(v) => Ok(Some(v)),
        Err(_) => {
            tracing::warn!(
                key,
                len = raw.len(),
                "invalid setting value; using the default"
            );
            Ok(None)
        }
    }
}

fn read<T: for<'de> Deserialize<'de>>(conn: &Connection, key: &str, default: T) -> Result<T> {
    Ok(read_opt(conn, key)?.unwrap_or(default))
}

/// The 3.11 item toggles (all on by default).
#[derive(Debug, Clone, Copy, Deserialize)]
struct LegacyItems {
    #[serde(default = "yes")]
    app: bool,
    #[serde(default = "yes")]
    used: bool,
    #[serde(default = "yes")]
    active: bool,
    #[serde(default = "yes")]
    afk: bool,
    #[serde(default = "yes")]
    game: bool,
}

/// Widget B from the 3.11 items (SPEC §9.10 migration).
fn migrate(items: LegacyItems) -> Widgets {
    let mut w = Widgets::default();
    w.card.items = CardItems {
        state: items.app,
        session: items.app,
        bar: items.active,
        today: items.used || items.afk,
        app_today: items.game,
    };
    w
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
    let keep: u8 = read(conn, SESSION_KEEP_MIN, d.session_keep_min)?;
    let keep = if (MIN_SESSION_KEEP_MIN..=MAX_SESSION_KEEP_MIN).contains(&keep) {
        keep
    } else {
        tracing::warn!(
            key = SESSION_KEEP_MIN,
            "invalid setting value; using the default"
        );
        d.session_keep_min
    };
    let mut widgets = match read_opt::<Widgets>(conn, WIDGETS)? {
        Some(w) => w,
        None => read_opt::<LegacyItems>(conn, LEGACY_ITEMS)?
            .map(migrate)
            .unwrap_or_default(),
    };
    widgets.normalize();
    Ok(OverlaySettings {
        enabled: read(conn, ENABLED, d.enabled)?,
        visible: read(conn, VISIBLE, d.visible)?,
        hotkey,
        layout: read(conn, LAYOUT, d.layout)?,
        position: read(conn, POSITION, d.position)?,
        widgets,
        opacity: opacity.clamp(MIN_OPACITY, MAX_OPACITY),
        auto_hide: read(conn, AUTO_HIDE, d.auto_hide)?,
        session_rule: read(conn, SESSION_RULE, d.session_rule)?,
        session_keep_min: keep,
        show_seconds: read(conn, SHOW_SECONDS, d.show_seconds)?,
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
/// what was stored. The 3.11 items key is removed once widgets are stored.
pub fn save(conn: &mut Connection, s: OverlaySettings) -> Result<OverlaySettings> {
    let s = validate(s)?;
    let tx = conn.transaction()?;
    write(&tx, ENABLED, &s.enabled)?;
    write(&tx, VISIBLE, &s.visible)?;
    write(&tx, HOTKEY, &s.hotkey)?;
    write(&tx, LAYOUT, &s.layout)?;
    write(&tx, POSITION, &s.position)?;
    write(&tx, WIDGETS, &s.widgets)?;
    write(&tx, OPACITY, &s.opacity)?;
    write(&tx, AUTO_HIDE, &s.auto_hide)?;
    write(&tx, SESSION_RULE, &s.session_rule)?;
    write(&tx, SESSION_KEEP_MIN, &s.session_keep_min)?;
    write(&tx, SHOW_SECONDS, &s.show_seconds)?;
    tx.execute("DELETE FROM settings WHERE key = ?1", [LEGACY_ITEMS])?;
    tx.commit()?;
    Ok(s)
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
        assert_eq!(s.widgets.on_in_order(), [WidgetId::Card], "only B");
        assert_eq!(s.widgets.order, WidgetId::ALL);
        assert_eq!(s.widgets.card.items, CardItems::default());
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
        assert_eq!(
            get_setting(&conn, SESSION_RULE).expect("get").as_deref(),
            Some("\"restart\"")
        );
    }

    #[test]
    fn the_3_12_game_item_loads_as_app_today() {
        let conn = open_in_memory().expect("db");
        set(
            &conn,
            WIDGETS,
            r#"{"order":["card","pill","blocks"],"card":{"on":true,"items":{"game":false}}}"#,
        );
        let s = load(&conn).expect("load");
        assert!(!s.widgets.card.items.app_today);
        assert!(s.widgets.card.items.today);
        let json = serde_json::to_string(&s.widgets).expect("json");
        assert!(json.contains("\"app_today\":false") && !json.contains("\"game\""));
    }

    #[test]
    fn save_and_load_round_trip() {
        let mut conn = open_in_memory().expect("db");
        let mut widgets = Widgets {
            order: vec![WidgetId::Blocks, WidgetId::Pill, WidgetId::Card],
            ..Widgets::default()
        };
        widgets.pill.on = true;
        widgets.blocks.on = true;
        widgets.blocks.items.browser = false;
        widgets.pill.position = Position::Custom {
            monitor: r"\\.\DISPLAY2".into(),
            x: 40,
            y: -3,
        };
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
        assert_eq!(
            loaded.widgets.on_in_order(),
            [WidgetId::Blocks, WidgetId::Pill, WidgetId::Card]
        );
    }

    #[test]
    fn widget_order_always_names_each_widget_once() {
        let mut conn = open_in_memory().expect("db");
        let s = OverlaySettings {
            widgets: Widgets {
                order: vec![WidgetId::Card, WidgetId::Card, WidgetId::Blocks],
                ..Widgets::default()
            },
            ..OverlaySettings::default()
        };
        let stored = save(&mut conn, s).expect("save");
        assert_eq!(
            stored.widgets.order,
            [WidgetId::Card, WidgetId::Blocks, WidgetId::Pill]
        );
        set(&conn, WIDGETS, r#"{"order":[],"pill":{"on":true}}"#);
        let w = load(&conn).expect("load").widgets;
        assert_eq!(w.order, WidgetId::ALL);
        assert_eq!(w.on_in_order(), [WidgetId::Pill, WidgetId::Card]);
        assert_eq!(w.pill.items, PillItems::default(), "missing items on");
    }

    #[test]
    fn the_3_11_items_become_widget_b() {
        let mut conn = open_in_memory().expect("db");
        set(&conn, ENABLED, "true");
        set(
            &conn,
            LEGACY_ITEMS,
            r#"{"app":true,"used":false,"active":false,"afk":true,"game":false}"#,
        );
        let s = load(&conn).expect("load");
        assert!(s.enabled);
        assert_eq!(s.widgets.on_in_order(), [WidgetId::Card]);
        assert_eq!(
            s.widgets.card.items,
            CardItems {
                state: true,
                session: true,
                bar: false,
                today: true,
                app_today: false
            }
        );
        save(&mut conn, s.clone()).expect("save");
        assert_eq!(get_setting(&conn, LEGACY_ITEMS).expect("get"), None);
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
                Err(Error::InvalidSetting { key: OPACITY, .. })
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
                Err(Error::InvalidSetting {
                    key: SESSION_KEEP_MIN,
                    ..
                })
            ));
        }
        for keep in [1, 30] {
            let s = OverlaySettings {
                session_keep_min: keep,
                ..OverlaySettings::default()
            };
            assert!(validate(s).is_ok());
        }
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
            (LAYOUT, "\"grid\""),
            (WIDGETS, "[1,2]"),
            (SESSION_RULE, "\"sometimes\""),
            (SESSION_KEEP_MIN, "45"),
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

    fn all_on() -> Widgets {
        let mut w = Widgets::default();
        w.pill.on = true;
        w.card.on = true;
        w.blocks.on = true;
        w
    }

    #[test]
    fn combined_shows_the_header_and_total_once() {
        // Pill, card, blocks: the pill has the header; the card has the
        // total; blocks keep only their bars.
        let w = all_on().combined();
        assert!(w.pill.items.app && w.pill.items.session && w.pill.items.afk);
        let c = &w.card.items;
        assert!(!c.state && !c.session, "header already in the pill");
        assert!(c.bar && c.today && c.app_today);
        let b = &w.blocks.items;
        assert!(!b.app && !b.today, "header and total already shown");
        assert!(b.browser && b.games && b.apps);
        assert_eq!(w.on_in_order(), WidgetId::ALL.to_vec());

        // Blocks first: they keep header and total; the card drops both.
        let mut o = all_on();
        o.pill.on = false;
        o.order = vec![WidgetId::Blocks, WidgetId::Card, WidgetId::Pill];
        let w = o.combined();
        assert!(w.blocks.items.app && w.blocks.items.today);
        let c = &w.card.items;
        assert!(!c.state && !c.session && !c.today);
        assert!(c.bar && c.app_today);
    }

    #[test]
    fn combined_drops_a_widget_left_empty_and_ignores_off_ones() {
        // Card first, then a pill that would only repeat the header.
        let mut o = all_on();
        o.blocks.on = false;
        o.order = vec![WidgetId::Card, WidgetId::Pill, WidgetId::Blocks];
        let w = o.combined();
        assert!(!w.pill.on, "nothing left to show");
        assert_eq!(w.on_in_order(), vec![WidgetId::Card]);
        // A widget that is off never takes the header.
        let mut o = all_on();
        o.pill.on = false;
        let w = o.combined();
        assert!(w.card.items.state && w.card.items.session);
        // Only one widget: unchanged.
        assert_eq!(Widgets::default().combined(), Widgets::default());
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
