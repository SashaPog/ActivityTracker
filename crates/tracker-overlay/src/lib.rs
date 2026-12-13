//! The overlay (SPEC §9.10): settings, placement and view model. The window
//! itself lives in the app; everything here is pure or plain SQL.
#![forbid(unsafe_code)]

pub mod hotkey;
pub mod place;
pub mod settings;
pub mod view;

pub use hotkey::{Hotkey, parse_hotkey};
pub use place::{Monitor, Panel, PanelPlan, Placement, custom_position, plan};
pub use settings::{
    AutoHide, BlocksItems, CardItems, Corner, Layout, OverlaySettings, PillItems, Position,
    SessionRule, WidgetId, Widgets,
};
pub use view::{
    AppLine, BlockUse, BlocksView, CardView, Front, OverlayData, PillView, StoredCache, Today,
    blocks_view, card_view, front_is_game, overlay_data, pill_view,
};

/// Whether the overlay windows should exist now: enabled, and in Move mode,
/// or toggled visible and not hidden by auto-hide. (Which windows: see
/// [`plan`]; none when no widget is on.)
pub fn should_show(s: &OverlaySettings, move_mode: bool, front_is_game: bool) -> bool {
    s.enabled && (move_mode || (s.visible && (s.auto_hide == AutoHide::Off || front_is_game)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shown_only_when_enabled_visible_and_not_auto_hidden() {
        let on = OverlaySettings {
            enabled: true,
            ..OverlaySettings::default()
        };
        assert!(should_show(&on, false, false));
        assert!(
            !should_show(&OverlaySettings::default(), true, true),
            "disabled"
        );
        let hidden = OverlaySettings {
            visible: false,
            ..on.clone()
        };
        assert!(!should_show(&hidden, false, true));
        assert!(should_show(&hidden, true, false), "Move mode shows it");
        let games = OverlaySettings {
            auto_hide: AutoHide::Games,
            ..on
        };
        assert!(!should_show(&games, false, false));
        assert!(should_show(&games, false, true));
        assert!(should_show(&games, true, false));
    }
}
