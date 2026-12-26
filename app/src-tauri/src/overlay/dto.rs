//! The payload of the `overlay` event. The TypeScript types are generated
//! from these (`ts_types.rs`).

use serde::Serialize;
use tracker_base::model::State;
use tracker_base::modules::ModuleSet;
use tracker_overlay::place::{
    MOVE_BAR, MOVE_INSET, PANEL_MIN_WIDTH, STACK_GAP, WIDTH, widget_size,
};
use tracker_overlay::{
    self as core, AppLine, CategoryBar, Content, OverlayData, OverlaySettings, Panel, PanelPlan,
    Widgets,
};
use tracker_stats::Today;

use crate::live::NowLabelDto;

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

/// One widget as the Widgets card lists it.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "WidgetInfo"))]
pub struct WidgetInfoDto {
    id: &'static str,
    name: &'static str,
    hint: &'static str,
    items: Vec<ItemInfoDto>,
    /// Its module is in effect; if not, the card leaves it out.
    available: bool,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "ItemInfo"))]
pub struct ItemInfoDto {
    key: &'static str,
    label: &'static str,
}

/// The table for the UI, in its default order.
pub(super) fn widget_infos(modules: ModuleSet) -> Vec<WidgetInfoDto> {
    core::WIDGETS
        .iter()
        .map(|d| WidgetInfoDto {
            id: d.id,
            name: d.name,
            hint: d.hint,
            items: d
                .items
                .iter()
                .map(|i| ItemInfoDto {
                    key: i.key,
                    label: i.label,
                })
                .collect(),
            available: core::table::usable(d, modules),
        })
        .collect()
}

/// One widget's content: the fields its items on filled in; `null` is an
/// item turned off or one that does not apply. Durations only, formatted by
/// the UI. The same shape for every widget (`core::table`); the groups are
/// only for the size of the structs, the JSON is flat.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "WidgetPayload"))]
pub(crate) struct WidgetDto {
    id: &'static str,
    /// The keys of its items that are on (a row keeps its room when it has
    /// nothing to show).
    on: Vec<&'static str>,
    /// The panel's height in logical px: the window is sized from the same
    /// number.
    height: u32,
    #[serde(flatten)]
    header: HeaderDto,
    #[serde(flatten)]
    today: TodayPartsDto,
    #[serde(flatten)]
    blocks: BlockPartsDto,
    categories: Option<Vec<CategoryBarDto>>,
}

/// What is in front and its session.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
struct HeaderDto {
    label: Option<NowLabelDto>,
    site: Option<String>,
    state: Option<State>,
    session_ms: Option<i64>,
    session_afk_ms: Option<i64>,
}

/// Today's totals.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
struct TodayPartsDto {
    bar: Option<TodayDto>,
    /// Today's used and AFK time.
    used_ms: Option<i64>,
    afk_ms: Option<i64>,
    app_line: Option<AppLineDto>,
}

/// Today's time per block.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
struct BlockPartsDto {
    browser_ms: Option<i64>,
    games_ms: Option<i64>,
    apps_ms: Option<i64>,
}

impl WidgetDto {
    fn new(id: &'static str, on: Vec<&'static str>, height: u32, c: Content) -> Self {
        Self {
            id,
            on,
            height,
            header: HeaderDto {
                label: c.label.map(Into::into),
                site: c.site,
                state: c.state,
                session_ms: c.session_ms,
                session_afk_ms: c.session_afk_ms,
            },
            today: TodayPartsDto {
                bar: c.bar.map(Into::into),
                used_ms: c.used_ms,
                afk_ms: c.afk_ms,
                app_line: c.app_line.map(Into::into),
            },
            blocks: BlockPartsDto {
                browser_ms: c.blocks.browser_ms,
                games_ms: c.blocks.games_ms,
                apps_ms: c.blocks.apps_ms,
            },
            categories: c
                .categories
                .map(|rows| rows.into_iter().map(Into::into).collect()),
        }
    }
}

/// One category in widget D.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "OverlayCategory"))]
struct CategoryBarDto {
    name: String,
    color: Option<String>,
    #[cfg_attr(test, ts(type = "number"))]
    ms: i64,
    share: u8,
}

impl From<CategoryBar> for CategoryBarDto {
    fn from(c: CategoryBar) -> Self {
        Self {
            name: c.name,
            color: c.color,
            ms: c.ms,
            share: c.share,
        }
    }
}

fn widget_dto(id: &'static str, w: &Widgets, d: &OverlayData) -> Option<WidgetDto> {
    let (def, widget) = (core::table::def(id)?, w.get(id)?);
    let on = def
        .items
        .iter()
        .filter(|i| widget.item_on(i.key))
        .map(|i| i.key)
        .collect();
    Some(WidgetDto::new(
        def.id,
        on,
        widget_size(id, w).1,
        core::widget_content(def, widget, d),
    ))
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
    /// The narrowest and widest panel in logical px; the window is as wide
    /// as the widest. They become CSS variables (task R.18.2).
    panel_min: u32,
    panel_max: u32,
    /// Gap between stacked panels, and in Move mode how far the panels sit
    /// inside the dashed frame and how tall the Done / Cancel bar is (with
    /// its gap), in logical px. All become CSS variables.
    stack_gap: u32,
    move_inset: u32,
    move_bar: u32,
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
        Panel::Widget(_) => s.widgets.clone(),
    };
    OverlayDto {
        opacity: s.opacity,
        move_mode,
        align_right: p.align_right,
        align_bottom: p.align_bottom,
        show_seconds: s.show_seconds,
        panel_min: PANEL_MIN_WIDTH,
        panel_max: WIDTH,
        stack_gap: STACK_GAP,
        move_inset: MOVE_INSET,
        move_bar: MOVE_BAR,
        widgets: p
            .widgets
            .iter()
            .filter_map(|&id| widget_dto(id, &w, d))
            .collect(),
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
            categories: Vec::new(),
            app_line: Some(AppLine {
                label: NowLabel::App("Space Game".into()),
                game: true,
                used_ms: 7,
                afk_ms: 1,
                site: None,
            }),
        }
    }

    /// A widget's payload: every field `null` unless `set` gives it.
    fn widget_json(set: serde_json::Value) -> serde_json::Value {
        let mut j = json!({
            "id": null, "on": [], "height": null, "label": null, "site": null, "state": null,
            "session_ms": null, "session_afk_ms": null, "bar": null, "used_ms": null,
            "afk_ms": null, "browser_ms": null, "games_ms": null, "apps_ms": null, "categories": null,
            "app_line": null
        });
        for (k, v) in set.as_object().expect("object") {
            j[k] = v.clone();
        }
        j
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
        let pill = s.widgets.get_mut("pill").expect("pill");
        pill.on = true;
        pill.set_item("afk", false);
        s.widgets
            .get_mut("card")
            .expect("card")
            .set_item("bar", false);
        let plan = PanelPlan {
            panel: Panel::Combined,
            widgets: vec!["pill", "card"],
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
                "panel_min": 236,
                "panel_max": 300,
                "stack_gap": 8,
                "move_inset": 6,
                "move_bar": 36,
                // Combined: the header and session show once, in the pill;
                // the card leaves them out (task 4.7.2).
                "widgets": [
                    widget_json(json!({"id": "pill", "on": ["app", "session"], "height": 34,
                        "label": {"type": "private"}, "state": "active", "session_ms": 5000})),
                    widget_json(json!({"id": "card", "on": ["today", "app_today"], "height": 92,
                        "used_ms": 13, "afk_ms": 2,
                        "app_line": {"label": {"type": "app", "name": "Space Game"}, "game": true,
                                     "used_ms": 7, "afk_ms": 1, "site": null}}))
                ]
            })
        );
        let blocks = widget_dto("blocks", &s.widgets, &data()).expect("blocks");
        assert_eq!(
            serde_json::to_value(blocks).expect("json"),
            widget_json(
                json!({"id": "blocks", "on": ["app", "browser", "games", "apps", "today"], "height": 161,
                "label": {"type": "private"}, "state": "active", "session_ms": 5000,
                "browser_ms": 3, "games_ms": 4, "apps_ms": 6, "used_ms": 13})
            )
        );

        // Separate: the card is its own window and keeps its header and
        // session; seconds off reaches the payload (task 4.7.2).
        s.show_seconds = false;
        let card_plan = PanelPlan {
            panel: Panel::Widget("card"),
            widgets: vec!["card"],
            ..plan
        };
        let j = serde_json::to_value(overlay_dto(&s, false, &card_plan, &data())).expect("json");
        assert_eq!(j["show_seconds"], json!(false));
        assert_eq!(j["widgets"][0]["label"], json!({"type": "private"}));
        assert_eq!(j["widgets"][0]["session_ms"], json!(5000));
    }
}
