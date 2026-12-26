//! The widgets of the overlay (SPEC §9.10) as the owner set them: which are
//! on, their items, their places and their order. What the widgets are is in
//! the table (`table.rs`).

use std::collections::BTreeMap;

use serde::ser::{SerializeMap, SerializeStruct};
use serde::{Deserialize, Serialize, Serializer};
use tracker_base::modules::ModuleSet;

use crate::table::{Role, WIDGETS, WidgetDef, def, usable};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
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
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "OverlayPosition"))]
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

pub(super) const fn yes() -> bool {
    true
}

/// One widget: whether it is on, its items by key and (Separate layout) its
/// own position.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Widget {
    #[serde(default)]
    pub on: bool,
    /// Item key → shown. A key left out counts as on.
    #[serde(default)]
    pub items: BTreeMap<String, bool>,
    #[serde(default)]
    pub position: Position,
}

impl Widget {
    /// As the table says it starts: items on, its default place.
    fn new(d: &WidgetDef) -> Self {
        Self {
            on: d.default_on,
            items: d.items.iter().map(|i| (i.key.to_owned(), true)).collect(),
            position: Position::Corner {
                corner: d.default_corner,
            },
        }
    }

    pub fn item_on(&self, key: &str) -> bool {
        self.items.get(key).copied().unwrap_or(true)
    }

    pub fn set_item(&mut self, key: &str, on: bool) {
        self.items.insert(key.to_owned(), on);
    }

    /// Exactly the items of `d`: a key stored under its old name moves to
    /// the new one, unknown keys go, missing ones are on.
    fn normalized(self, d: &WidgetDef) -> Self {
        let items = d
            .items
            .iter()
            .map(|i| {
                let stored = self
                    .items
                    .get(i.key)
                    .or_else(|| i.alias.and_then(|a| self.items.get(a)));
                (i.key.to_owned(), stored.copied().unwrap_or(true))
            })
            .collect();
        Self { items, ..self }
    }

    fn any_item(&self, d: &WidgetDef, roles: &[Role]) -> bool {
        d.items
            .iter()
            .any(|i| roles.contains(&i.role) && self.item_on(i.key))
    }
}

/// The widgets and their order (stacking order in Combined, and at a shared
/// corner in Separate).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Widgets {
    pub order: Vec<String>,
    pub widgets: BTreeMap<String, Widget>,
}

/// How the widgets are stored, unchanged since 0.5.0 (an older app reads
/// what a newer one writes, byte for byte): the widgets beside `order`, as
/// `{"order": [...], "card": {...}}`, in the table's order.
#[derive(Deserialize)]
struct Flat {
    #[serde(default)]
    order: Vec<String>,
    #[serde(flatten)]
    widgets: BTreeMap<String, Widget>,
}

/// [`Widgets`] in the shape they are stored in.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(from = "Flat")]
pub struct StoredWidgets(pub Widgets);

impl From<Flat> for StoredWidgets {
    fn from(f: Flat) -> Self {
        Self(Widgets {
            order: f.order,
            widgets: f.widgets,
        })
    }
}

impl Serialize for StoredWidgets {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut map = s.serialize_map(None)?;
        map.serialize_entry("order", &self.0.order)?;
        for d in WIDGETS {
            if let Some(w) = self.0.widgets.get(d.id) {
                map.serialize_entry(d.id, &InOrder(d, w))?;
            }
        }
        map.end()
    }
}

/// A widget written with its fields and items in the table's order.
struct InOrder<'a>(&'a WidgetDef, &'a Widget);

impl Serialize for InOrder<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut st = s.serialize_struct("Widget", 3)?;
        st.serialize_field("on", &self.1.on)?;
        st.serialize_field("items", &ItemsInOrder(self.0, &self.1.items))?;
        st.serialize_field("position", &self.1.position)?;
        st.end()
    }
}

struct ItemsInOrder<'a>(&'a WidgetDef, &'a BTreeMap<String, bool>);

impl Serialize for ItemsInOrder<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut map = s.serialize_map(None)?;
        for item in self.0.items {
            if let Some(on) = self.1.get(item.key) {
                map.serialize_entry(item.key, on)?;
            }
        }
        map.end()
    }
}

impl Default for Widgets {
    /// Every widget as the table starts it (only B, the card, is on).
    fn default() -> Self {
        Self {
            order: Vec::new(),
            widgets: BTreeMap::new(),
        }
        .normalize()
    }
}

impl Widgets {
    pub fn get(&self, id: &str) -> Option<&Widget> {
        self.widgets.get(id)
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut Widget> {
        self.widgets.get_mut(id)
    }

    pub fn is_on(&self, id: &str) -> bool {
        self.get(id).is_some_and(|w| w.on)
    }

    pub fn position(&self, id: &str) -> Position {
        self.get(id).map(|w| w.position.clone()).unwrap_or_default()
    }

    pub fn set_position(&mut self, id: &str, p: Position) {
        if let Some(w) = self.get_mut(id) {
            w.position = p;
        }
    }

    /// The ids of the widgets that are on, in order.
    pub fn on_in_order(&self) -> Vec<&'static str> {
        self.order
            .iter()
            .filter(|id| self.is_on(id))
            .filter_map(|id| def(id).map(|d| d.id))
            .collect()
    }

    /// These widgets with those that need a module that is not in effect
    /// turned off.
    pub fn with_modules(&self, modules: ModuleSet) -> Widgets {
        let mut w = self.clone();
        for d in WIDGETS.iter().filter(|d| !usable(d, modules)) {
            if let Some(x) = w.get_mut(d.id) {
                x.on = false;
            }
        }
        w
    }

    /// What each widget shows in the Combined layout (task 4.7.2): the
    /// header (items with the role `Header`) and today's total appear once,
    /// in the first widget in `order` that has them on; later widgets drop
    /// those rows, and what only goes beside the header. A widget left with
    /// nothing on is dropped. Separate keeps every widget complete (it does
    /// not call this).
    pub fn combined(&self) -> Widgets {
        let mut out = self.clone();
        let (mut header, mut total) = (false, false);
        for id in self.on_in_order() {
            let (Some(d), Some(w)) = (def(id), out.widgets.get_mut(id)) else {
                continue;
            };
            for item in d.items {
                let repeated = match item.role {
                    Role::Header | Role::WithHeader => header,
                    Role::Total => total,
                    Role::Free => false,
                };
                if repeated {
                    w.set_item(item.key, false);
                }
            }
            header |= w.any_item(d, &[Role::Header]);
            total |= w.any_item(d, &[Role::Total]);
            w.on = w.any_item(
                d,
                &[Role::Header, Role::WithHeader, Role::Total, Role::Free],
            );
        }
        out
    }

    /// Every widget of the table once, with exactly its items; `order`
    /// without duplicates and unknown ids, missing widgets appended.
    pub(super) fn normalize(mut self) -> Self {
        let mut order: Vec<String> = Vec::with_capacity(WIDGETS.len());
        let known = WIDGETS.iter().map(|d| d.id);
        for id in self.order.iter().map(String::as_str).chain(known) {
            if def(id).is_some() && !order.iter().any(|o| o == id) {
                order.push(id.to_owned());
            }
        }
        let widgets = WIDGETS
            .iter()
            .map(|d| {
                let w = match self.widgets.remove(d.id) {
                    Some(w) => w.normalized(d),
                    None => Widget::new(d),
                };
                (d.id.to_owned(), w)
            })
            .collect();
        Self { order, widgets }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_on() -> Widgets {
        let mut w = Widgets::default();
        for id in ["pill", "card", "blocks"] {
            w.set_on(id);
        }
        w
    }

    impl Widgets {
        fn set_on(&mut self, id: &str) {
            self.get_mut(id).expect("widget").on = true;
        }

        fn item(&self, id: &str, key: &str) -> bool {
            self.get(id).expect("widget").item_on(key)
        }
    }

    fn order<const N: usize>(ids: [&str; N]) -> Vec<String> {
        ids.map(str::to_owned).to_vec()
    }

    #[test]
    fn combined_shows_the_header_and_total_once() {
        // Pill, card, blocks: the pill has the header; the card has the
        // total; blocks keep only their bars.
        let w = all_on().combined();
        assert!(w.item("pill", "app") && w.item("pill", "session") && w.item("pill", "afk"));
        assert!(!w.item("card", "state") && !w.item("card", "session"));
        assert!(w.item("card", "bar") && w.item("card", "today") && w.item("card", "app_today"));
        assert!(!w.item("blocks", "app") && !w.item("blocks", "today"));
        assert!(
            w.item("blocks", "browser") && w.item("blocks", "games") && w.item("blocks", "apps")
        );
        assert_eq!(w.on_in_order(), ["pill", "card", "blocks"]);

        // Blocks first: they keep header and total; the card drops both.
        let mut o = all_on();
        o.get_mut("pill").expect("pill").on = false;
        o.order = order(["blocks", "card", "pill"]);
        let w = o.combined();
        assert!(w.item("blocks", "app") && w.item("blocks", "today"));
        assert!(!w.item("card", "state") && !w.item("card", "session") && !w.item("card", "today"));
        assert!(w.item("card", "bar") && w.item("card", "app_today"));
    }

    #[test]
    fn combined_drops_a_widget_left_empty_and_ignores_off_ones() {
        // Card first, then a pill that would only repeat the header.
        let mut o = all_on();
        o.get_mut("blocks").expect("blocks").on = false;
        o.order = order(["card", "pill", "blocks"]);
        let w = o.combined();
        assert!(!w.is_on("pill"), "nothing left to show");
        assert_eq!(w.on_in_order(), ["card"]);
        // A widget that is off never takes the header.
        let mut o = all_on();
        o.get_mut("pill").expect("pill").on = false;
        let w = o.combined();
        assert!(w.item("card", "state") && w.item("card", "session"));
        // Only one widget: unchanged.
        assert_eq!(Widgets::default().combined(), Widgets::default());
    }

    #[test]
    fn normalizing_keeps_each_widget_and_item_once() {
        let json = r#"{"order":["card","card","gone","blocks"],
            "card":{"on":true,"items":{"game":false,"extra":true}},"gone":{"on":true}}"#;
        let w: StoredWidgets = serde_json::from_str(json).expect("json");
        let w = w.0.normalize();
        assert_eq!(w.order, order(["card", "blocks", "pill", "categories"]));
        assert!(!w.item("card", "app_today"), "the old name moves");
        assert!(w.item("card", "today") && w.item("pill", "afk"));
        let out = serde_json::to_string(&StoredWidgets(w.clone())).expect("json");
        assert!(!out.contains("\"game\"") && !out.contains("extra") && !out.contains("gone"));
        assert_eq!(w.on_in_order(), ["card"]);
        // What is written reads back the same.
        let back: StoredWidgets = serde_json::from_str(&out).expect("json");
        assert_eq!(back.0.normalize(), w);
    }

    #[test]
    fn modules_turn_off_the_widgets_that_need_them() {
        let all = all_on();
        assert_eq!(all.with_modules(ModuleSet::EMPTY), all, "none needs one");
    }
}
