//! The widgets of the overlay (SPEC §9.10): what each shows, where it is, and
//! their order.

use serde::{Deserialize, Serialize};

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

/// The overlay widgets (SPEC §9.10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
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
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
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
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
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
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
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
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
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
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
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
    pub(super) fn normalize(mut self) -> Self {
        let mut seen = Vec::with_capacity(WidgetId::ALL.len());
        for id in self.order.iter().copied().chain(WidgetId::ALL) {
            if !seen.contains(&id) {
                seen.push(id);
            }
        }
        self.order = seen;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
