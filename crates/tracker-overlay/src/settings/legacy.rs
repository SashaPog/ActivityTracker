//! The setting of 0.3.11, when the overlay had one panel (SPEC §9.10).

use serde::{Deserialize, Serialize};

use super::widgets::{Widgets, yes};

/// The 3.11 item toggles (all on by default).
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct LegacyItems {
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
pub fn migrate(items: LegacyItems) -> Widgets {
    let mut w = Widgets::default();
    if let Some(card) = w.get_mut("card") {
        for (key, on) in [
            ("state", items.app),
            ("session", items.app),
            ("bar", items.active),
            ("today", items.used || items.afk),
            ("app_today", items.game),
        ] {
            card.set_item(key, on);
        }
    }
    w
}
