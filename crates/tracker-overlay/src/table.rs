//! The widget table (SPEC §9.10, task R.18.1): the one place that names the
//! overlay's widgets. For each: its name, its items (what each shows, how
//! much room it takes, whether it repeats the header or the total in the
//! Combined layout), its default place, its size and the module it needs.
//! Settings, placing and the content are read from here; a new widget is one
//! entry (plus its component in the UI).

use tracker_base::modules::ModuleId;

use crate::settings::Corner;
use crate::view::content::{self, Fill};

/// What an item repeats when widgets are stacked in one panel (Combined,
/// task 4.7.2): the header (app, site, session) and today's total show once,
/// in the first widget in order that has them on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Part of the header: later widgets drop it.
    Header,
    /// Only meant beside the header: dropped when the header is shown above.
    WithHeader,
    /// Today's total: later widgets drop it.
    Total,
    /// Always kept.
    Free,
}

/// One item of a widget: a checkbox in Settings and a part of its content.
#[derive(Debug)]
pub struct ItemDef {
    pub key: &'static str,
    pub label: &'static str,
    /// The key it was stored under before, if renamed.
    pub alias: Option<&'static str>,
    pub role: Role,
    /// Heights of its rows in logical px. A row keeps its room when it has
    /// nothing to show (the game line), so the window does not jump.
    pub rows: &'static [u32],
    /// Puts its data in the widget's content.
    pub fill: Fill,
}

/// How a widget's height comes about.
#[derive(Debug, Clone, Copy)]
pub enum Shape {
    /// One line of this height whatever its items.
    Fixed(u32),
    /// The rows of its items that are on, with this gap between them.
    Rows { gap: u32 },
}

/// One widget.
#[derive(Debug)]
pub struct WidgetDef {
    /// The key in the stored settings and in the payload.
    pub id: &'static str,
    pub name: &'static str,
    pub hint: &'static str,
    /// The Tauri window label in the Separate layout.
    pub window: &'static str,
    /// Without this module the widget is not offered or shown.
    pub module: Option<ModuleId>,
    pub default_on: bool,
    /// Where it sits in the Separate layout until it is moved.
    pub default_corner: Corner,
    pub shape: Shape,
    pub items: &'static [ItemDef],
}

const fn item(
    key: &'static str,
    label: &'static str,
    role: Role,
    rows: &'static [u32],
    fill: Fill,
) -> ItemDef {
    ItemDef {
        key,
        label,
        alias: None,
        role,
        rows,
        fill,
    }
}

/// How many categories widget D lists.
pub const TOP_CATEGORIES: usize = 3;

const APP_AND_SESSION: ItemDef = item(
    "app",
    "App and session",
    Role::Header,
    &[18],
    content::who_and_session,
);

const TODAY_USED: ItemDef = item(
    "today",
    "Today used",
    Role::Total,
    &[16],
    content::today_used,
);

/// The widgets, in their default order.
pub static WIDGETS: &[WidgetDef] = &[
    WidgetDef {
        id: "pill",
        name: "A · Mini pill",
        hint: "One line: app, session time, AFK.",
        window: "overlay-pill",
        module: None,
        default_on: false,
        default_corner: Corner::TopRight,
        shape: Shape::Fixed(34),
        items: &[
            item("app", "App", Role::Header, &[], content::who),
            item(
                "session",
                "Session time",
                Role::Header,
                &[],
                content::session,
            ),
            item(
                "afk",
                "AFK in session",
                Role::WithHeader,
                &[],
                content::session_afk,
            ),
        ],
    },
    WidgetDef {
        id: "card",
        name: "B · Card",
        hint: "Session time first, today's state bar, what is in front and its time today.",
        window: "overlay-card",
        module: None,
        default_on: true,
        default_corner: Corner::TopRight,
        shape: Shape::Rows { gap: 9 },
        items: &[
            item("state", "App and state", Role::Header, &[18], content::who),
            item(
                "session",
                "Session time",
                Role::Header,
                &[24],
                content::session,
            ),
            item("bar", "Today's state bar", Role::Free, &[5], content::bar),
            item(
                "today",
                "Today used / AFK",
                Role::Total,
                &[16],
                content::today,
            ),
            // The app-today line and, for browsers, the site line under it.
            ItemDef {
                alias: Some("game"),
                ..item(
                    "app_today",
                    "App today",
                    Role::Free,
                    &[16, 16],
                    content::app_today,
                )
            },
        ],
    },
    WidgetDef {
        id: "blocks",
        name: "C · Blocks",
        hint: "Browser / Games / Apps today, as in Compact.",
        window: "overlay-blocks",
        module: None,
        default_on: false,
        default_corner: Corner::TopRight,
        shape: Shape::Rows { gap: 8 },
        items: &[
            APP_AND_SESSION,
            item("browser", "Browser", Role::Free, &[23], content::browser),
            item("games", "Games", Role::Free, &[23], content::games),
            item("apps", "Apps", Role::Free, &[23], content::apps),
            TODAY_USED,
        ],
    },
    WidgetDef {
        id: "categories",
        name: "D · Categories",
        hint: "Today's top three categories with their shares.",
        window: "overlay-categories",
        module: Some(ModuleId::Categories),
        default_on: false,
        default_corner: Corner::TopRight,
        shape: Shape::Rows { gap: 8 },
        items: &[
            APP_AND_SESSION,
            item(
                "top",
                "Top categories",
                Role::Free,
                &[23; TOP_CATEGORIES],
                content::categories,
            ),
            TODAY_USED,
        ],
    },
];

/// The widget with this id.
pub fn def(id: &str) -> Option<&'static WidgetDef> {
    WIDGETS.iter().find(|d| d.id == id)
}

/// Whether the widget can be used with the modules in effect.
pub fn usable(d: &WidgetDef, modules: tracker_base::modules::ModuleSet) -> bool {
    d.module.is_none_or(|m| modules.contains(m))
}

/// Window label of the Combined panel.
pub const COMBINED_WINDOW: &str = "overlay";

/// Every overlay window label: Combined, then one per widget.
pub fn window_labels() -> Vec<&'static str> {
    std::iter::once(COMBINED_WINDOW)
        .chain(WIDGETS.iter().map(|d| d.window))
        .collect()
}

#[cfg(test)]
mod tests {
    use tracker_base::modules::ModuleSet;

    use super::*;

    #[test]
    fn ids_windows_and_item_keys_are_unique() {
        let labels = window_labels();
        for (i, l) in labels.iter().enumerate() {
            assert!(!labels[..i].contains(l), "window {l} twice");
            assert!(l.starts_with("overlay"), "capability matches overlay*");
        }
        for (i, d) in WIDGETS.iter().enumerate() {
            assert!(WIDGETS[..i].iter().all(|o| o.id != d.id), "id {}", d.id);
            for (j, it) in d.items.iter().enumerate() {
                assert!(d.items[..j].iter().all(|o| o.key != it.key));
            }
        }
    }

    #[test]
    fn a_widget_needing_a_module_is_usable_only_with_it() {
        let needs = WidgetDef {
            module: Some(ModuleId::Browser),
            ..WidgetDef {
                id: "x",
                name: "X",
                hint: "",
                window: "overlay-x",
                module: None,
                default_on: false,
                default_corner: Corner::TopLeft,
                shape: Shape::Fixed(10),
                items: &[],
            }
        };
        assert!(usable(&needs, ModuleSet::all()));
        assert!(!usable(&needs, ModuleSet::EMPTY));
        assert!(usable(&WIDGETS[0], ModuleSet::EMPTY), "no module needed");
    }
}
