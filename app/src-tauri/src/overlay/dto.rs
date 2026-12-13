//! The payload of the `overlay` event. The TypeScript types are generated
//! from these (`ts_types.rs`).

use serde::Serialize;
use tracker_overlay::{
    self as core, AppLine, OverlayData, OverlaySettings, Panel, PanelPlan, WidgetId, Widgets,
};
use tracker_stats::Today;

use crate::live::{NowLabelDto, StateDto};

/// Today's time per state (all apps).
#[derive(Debug, Clone, Copy, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "TodayStates"))]
pub(crate) struct TodayDto {
    active_ms: i64,
    passive_ms: i64,
    afk_ms: i64,
    pending_ms: i64,
}

impl From<Today> for TodayDto {
    fn from(t: Today) -> Self {
        Self {
            active_ms: t.active_ms,
            passive_ms: t.passive_ms,
            afk_ms: t.afk_ms,
            pending_ms: t.pending_ms,
        }
    }
}

/// What is in front and its time today (task 3.12.1).
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "AppLine"))]
pub(crate) struct AppLineDto {
    label: NowLabelDto,
    /// A game: `used_ms` is played time.
    game: bool,
    used_ms: i64,
    afk_ms: i64,
    site: Option<SiteTodayDto>,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "SiteToday"))]
pub(crate) struct SiteTodayDto {
    domain: String,
    today_ms: i64,
}

impl From<AppLine> for AppLineDto {
    fn from(l: AppLine) -> Self {
        Self {
            label: l.label.into(),
            game: l.game,
            used_ms: l.used_ms,
            afk_ms: l.afk_ms,
            site: l
                .site
                .map(|(domain, today_ms)| SiteTodayDto { domain, today_ms }),
        }
    }
}

/// One widget's content; `null` fields are items turned off or not
/// applying. Durations only, formatted by the UI.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "WidgetPayload"))]
#[serde(tag = "id", rename_all = "snake_case")]
pub(crate) enum WidgetDto {
    Pill {
        label: Option<NowLabelDto>,
        site: Option<String>,
        state: Option<StateDto>,
        session_ms: Option<i64>,
        afk_ms: Option<i64>,
    },
    Card {
        label: Option<NowLabelDto>,
        site: Option<String>,
        state: Option<StateDto>,
        session_ms: Option<i64>,
        bar: Option<TodayDto>,
        /// Today's used and AFK time.
        used_ms: Option<i64>,
        afk_ms: Option<i64>,
        /// Whether the app-today line is on (it keeps its room).
        app_line_on: bool,
        app_line: Option<AppLineDto>,
    },
    Blocks {
        label: Option<NowLabelDto>,
        site: Option<String>,
        state: Option<StateDto>,
        session_ms: Option<i64>,
        browser_ms: Option<i64>,
        games_ms: Option<i64>,
        apps_ms: Option<i64>,
        used_ms: Option<i64>,
    },
}

fn widget_dto(id: WidgetId, w: &Widgets, d: &OverlayData) -> WidgetDto {
    match id {
        WidgetId::Pill => {
            let v = core::pill_view(d, &w.pill.items);
            WidgetDto::Pill {
                label: v.label.map(Into::into),
                site: v.site,
                state: v.state.map(Into::into),
                session_ms: v.session_ms,
                afk_ms: v.afk_ms,
            }
        }
        WidgetId::Card => {
            let v = core::card_view(d, &w.card.items);
            WidgetDto::Card {
                label: v.label.map(Into::into),
                site: v.site,
                state: v.state.map(Into::into),
                session_ms: v.session_ms,
                bar: v.bar.map(Into::into),
                used_ms: v.today.map(|t| t.0),
                afk_ms: v.today.map(|t| t.1),
                app_line_on: w.card.items.app_today,
                app_line: v.app_line.map(Into::into),
            }
        }
        WidgetId::Blocks => {
            let v = core::blocks_view(d, &w.blocks.items);
            WidgetDto::Blocks {
                label: v.label.map(Into::into),
                site: v.site,
                state: v.state.map(Into::into),
                session_ms: v.session_ms,
                browser_ms: v.browser_ms,
                games_ms: v.games_ms,
                apps_ms: v.apps_ms,
                used_ms: v.used_ms,
            }
        }
    }
}

/// The `overlay` event payload for one window.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "OverlayPayload"))]
pub(crate) struct OverlayDto {
    opacity: u8,
    move_mode: bool,
    /// Panels hug this side of the window (the corner's side).
    align_right: bool,
    align_bottom: bool,
    /// Durations with seconds (task 4.7.2).
    show_seconds: bool,
    widgets: Vec<WidgetDto>,
}

pub(super) fn overlay_dto(
    s: &OverlaySettings,
    move_mode: bool,
    p: &PanelPlan,
    d: &OverlayData,
) -> OverlayDto {
    // Combined leaves out repeated rows (task 4.7.2); `plan` already
    // dropped widgets left empty.
    let w = match p.panel {
        Panel::Combined => s.widgets.combined(),
        _ => s.widgets.clone(),
    };
    OverlayDto {
        opacity: s.opacity,
        move_mode,
        align_right: p.align_right,
        align_bottom: p.align_bottom,
        show_seconds: s.show_seconds,
        widgets: p.widgets.iter().map(|&id| widget_dto(id, &w, d)).collect(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use tracker_base::model::State;
    use tracker_overlay::{Corner, Front, Placement, Position};
    use tracker_stats::BlockUse;
    use tracker_stats::NowLabel;

    use super::*;

    fn data() -> OverlayData {
        OverlayData {
            front: Some(Front {
                label: NowLabel::Private,
                site: None,
                state: State::Active,
                session_ms: Some(5000),
                session_afk_ms: Some(0),
            }),
            today: Today {
                active_ms: 10,
                passive_ms: 0,
                afk_ms: 2,
                pending_ms: 1,
            },
            blocks: BlockUse {
                browser_ms: 3,
                games_ms: 4,
                apps_ms: 6,
            },
            app_line: Some(AppLine {
                label: NowLabel::App("Space Game".into()),
                game: true,
                used_ms: 7,
                afk_ms: 1,
                site: None,
            }),
        }
    }

    #[test]
    fn payload_has_names_only_and_each_windows_widgets() {
        let mut s = OverlaySettings {
            position: Position::Corner {
                corner: Corner::BottomLeft,
            },
            opacity: 60,
            ..OverlaySettings::default()
        };
        s.widgets.pill.on = true;
        s.widgets.pill.items.afk = false;
        s.widgets.card.items.bar = false;
        let plan = PanelPlan {
            panel: Panel::Combined,
            widgets: vec![WidgetId::Pill, WidgetId::Card],
            placement: Placement {
                x: 0,
                y: 0,
                width: 1,
                height: 1,
            },
            align_right: false,
            align_bottom: true,
        };
        let j = serde_json::to_value(overlay_dto(&s, false, &plan, &data())).expect("json");
        assert_eq!(
            j,
            json!({
                "opacity": 60,
                "move_mode": false,
                "align_right": false,
                "align_bottom": true,
                "show_seconds": true,
                // Combined: the header and session show once, in the pill;
                // the card leaves them out (task 4.7.2).
                "widgets": [
                    {"id": "pill", "label": {"type": "private"}, "site": null, "state": "active",
                     "session_ms": 5000, "afk_ms": null},
                    {"id": "card", "label": null, "site": null, "state": null,
                     "session_ms": null, "bar": null, "used_ms": 13, "afk_ms": 2,
                     "app_line_on": true,
                     "app_line": {"label": {"type": "app", "name": "Space Game"}, "game": true,
                                  "used_ms": 7, "afk_ms": 1, "site": null}}
                ]
            })
        );
        let blocks = widget_dto(WidgetId::Blocks, &s.widgets, &data());
        assert_eq!(
            serde_json::to_value(blocks).expect("json"),
            json!({"id": "blocks", "label": {"type": "private"}, "site": null, "state": "active",
                   "session_ms": 5000, "browser_ms": 3, "games_ms": 4, "apps_ms": 6,
                   "used_ms": 13})
        );

        // Separate: the card is its own window and keeps its header and
        // session; seconds off reaches the payload (task 4.7.2).
        s.show_seconds = false;
        let card_plan = PanelPlan {
            panel: Panel::Widget(WidgetId::Card),
            widgets: vec![WidgetId::Card],
            ..plan
        };
        let j = serde_json::to_value(overlay_dto(&s, false, &card_plan, &data())).expect("json");
        assert_eq!(j["show_seconds"], json!(false));
        assert_eq!(j["widgets"][0]["label"], json!({"type": "private"}));
        assert_eq!(j["widgets"][0]["session_ms"], json!(5000));
    }
}
