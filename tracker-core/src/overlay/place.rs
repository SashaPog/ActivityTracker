//! Where the overlay panels go and how big they are (SPEC §9.10). Pure:
//! monitors and the front window come in as plain rects in physical px.

use tracker_base::model::Rect;

use super::settings::{Corner, Layout, OverlaySettings, Position, WidgetId, Widgets};

/// Window width in logical px: the widest a panel may grow with long names
/// (task 4.7.1). Panels are at least [`PANEL_MIN_WIDTH`] and fit their text
/// in between; the rest of the window is transparent. Kept in step with
/// `--overlay-panel-min/max` in `tokens.css` (a test checks).
pub const WIDTH: u32 = 300;
/// The narrowest panel (the mockup's 236).
pub const PANEL_MIN_WIDTH: u32 = 236;
/// Distance from the work area edges for corner presets, logical px.
pub const MARGIN: u32 = 16;
/// Gap between stacked panels, logical px.
pub const STACK_GAP: u32 = 8;
/// The Done / Cancel bar shown in Move mode, logical px.
pub const MOVE_BAR: u32 = 36;
const PILL_HEIGHT: u32 = 34;
const PAD: u32 = 12;
/// A panel with no item on still shows the widget's name in one row.
const EMPTY_ROW: u32 = 18;

/// A monitor: its device name, work area (physical px) and scale factor.
#[derive(Debug, Clone, PartialEq)]
pub struct Monitor {
    pub name: String,
    pub work: Rect,
    pub scale: f64,
    pub primary: bool,
}

/// A window rect in physical px.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placement {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// One overlay window: the Combined panel or one widget's (Separate).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Panel {
    Combined,
    Widget(WidgetId),
}

impl Panel {
    /// The Tauri window label.
    pub fn label(self) -> &'static str {
        match self {
            Panel::Combined => "overlay",
            Panel::Widget(WidgetId::Pill) => "overlay-pill",
            Panel::Widget(WidgetId::Card) => "overlay-card",
            Panel::Widget(WidgetId::Blocks) => "overlay-blocks",
        }
    }

    pub const LABELS: [&'static str; 4] =
        ["overlay", "overlay-pill", "overlay-card", "overlay-blocks"];
}

/// A planned window: which widgets it shows (in order), where, and which
/// side its panels hug (`true` = right, for the right corners).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelPlan {
    pub panel: Panel,
    pub widgets: Vec<WidgetId>,
    pub placement: Placement,
    pub align_right: bool,
    pub align_bottom: bool,
}

fn rows_height(rows: &[(bool, u32)], gap: u32) -> u32 {
    let on: Vec<u32> = rows.iter().filter(|r| r.0).map(|r| r.1).collect();
    if on.is_empty() {
        return 2 * PAD + EMPTY_ROW;
    }
    let n = u32::try_from(on.len()).unwrap_or(0);
    2 * PAD + on.iter().sum::<u32>() + gap * (n - 1)
}

/// One widget's panel size in logical px. Rows that come and go (the game
/// line) keep their room.
pub fn widget_size(id: WidgetId, w: &Widgets) -> (u32, u32) {
    let h = match id {
        WidgetId::Pill => PILL_HEIGHT,
        WidgetId::Card => {
            let i = &w.card.items;
            rows_height(
                &[
                    (i.state, 18),
                    (i.session, 24),
                    (i.bar, 5),
                    (i.today, 16),
                    // The app-today line and, for browsers, the site line
                    // under it: both keep their room (task 3.12.1).
                    (i.app_today, 16),
                    (i.app_today, 16),
                ],
                9,
            )
        }
        WidgetId::Blocks => {
            let i = &w.blocks.items;
            rows_height(
                &[
                    (i.app, 18),
                    (i.browser, 23),
                    (i.games, 23),
                    (i.apps, 23),
                    (i.today, 16),
                ],
                8,
            )
        }
    };
    (WIDTH, h)
}

/// The size of a window stacking `ids` (logical px), with the Move bar.
pub fn stack_size(ids: &[WidgetId], w: &Widgets, move_mode: bool) -> (u32, u32) {
    let mut h = 0;
    for (n, &id) in ids.iter().enumerate() {
        if n > 0 {
            h += STACK_GAP;
        }
        h += widget_size(id, w).1;
    }
    (
        WIDTH,
        h.max(EMPTY_ROW) + if move_mode { MOVE_BAR } else { 0 },
    )
}

fn scaled(v: u32, scale: f64) -> u32 {
    // Rounded; sizes are small, so the cast cannot overflow.
    (f64::from(v) * scale).round() as u32
}

fn to_i32(v: u32) -> i32 {
    i32::try_from(v).unwrap_or(i32::MAX)
}

fn contains(r: &Rect, x: i32, y: i32) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

fn primary(monitors: &[Monitor]) -> Option<&Monitor> {
    monitors.iter().find(|m| m.primary).or(monitors.first())
}

/// The monitor holding the center of `rect`, else the primary one.
fn monitor_of<'m>(monitors: &'m [Monitor], rect: Option<&Rect>) -> Option<&'m Monitor> {
    rect.and_then(|r| {
        let (cx, cy) = (
            r.left + (r.right - r.left) / 2,
            r.top + (r.bottom - r.top) / 2,
        );
        monitors.iter().find(|m| contains(&m.work, cx, cy))
    })
    .or_else(|| primary(monitors))
}

/// Clamps a `w`×`h` rect at (`x`, `y`) into `work`; a rect larger than the
/// work area sticks to its top-left.
fn clamp_into(work: &Rect, x: i32, y: i32, w: u32, h: u32) -> (i32, i32) {
    let max_x = work.right.saturating_sub(to_i32(w)).max(work.left);
    let max_y = work.bottom.saturating_sub(to_i32(h)).max(work.top);
    (x.clamp(work.left, max_x), y.clamp(work.top, max_y))
}

/// The window rect for `position`, pushed `stack` logical px away from a
/// corner (stacking at a shared corner). Corner presets use the monitor of
/// the window in front (`front`); a custom position uses its own monitor,
/// or the primary one if that is gone, and is clamped onto the work area.
/// `None` only when there is no monitor at all.
pub fn place(
    position: &Position,
    monitors: &[Monitor],
    front: Option<&Rect>,
    size_logical: (u32, u32),
    stack: u32,
) -> Option<Placement> {
    let m = match position {
        Position::Corner { .. } => monitor_of(monitors, front)?,
        Position::Custom { monitor, .. } => monitors
            .iter()
            .find(|m| &m.name == monitor)
            .or_else(|| primary(monitors))?,
    };
    let (w, h) = (
        scaled(size_logical.0, m.scale),
        scaled(size_logical.1, m.scale),
    );
    let wk = &m.work;
    let (x, y) = match position {
        Position::Corner { corner } => {
            let margin = to_i32(scaled(MARGIN, m.scale));
            let push = to_i32(scaled(stack, m.scale));
            let x = if corner.is_left() {
                wk.left + margin
            } else {
                wk.right - margin - to_i32(w)
            };
            let y = if corner.is_bottom() {
                wk.bottom - margin - to_i32(h) - push
            } else {
                wk.top + margin + push
            };
            (x, y)
        }
        Position::Custom { x, y, .. } => (wk.left + x, wk.top + y),
    };
    let (x, y) = clamp_into(wk, x, y, w, h);
    Some(Placement {
        x,
        y,
        width: w,
        height: h,
    })
}

fn align(position: &Position) -> (bool, bool) {
    match position {
        Position::Corner { corner } => (!corner.is_left(), corner.is_bottom()),
        Position::Custom { .. } => (false, false),
    }
}

/// The overlay windows for `s`: one in Combined (if any widget is on), one
/// per widget that is on in Separate. Widgets of Separate that share a corner
/// preset are stacked there in order.
pub fn plan(
    s: &OverlaySettings,
    monitors: &[Monitor],
    front: Option<&Rect>,
    move_mode: bool,
) -> Vec<PanelPlan> {
    let on = s.widgets.on_in_order();
    if on.is_empty() {
        return Vec::new();
    }
    match s.layout {
        Layout::Combined => {
            // Repeated rows are left out (task 4.7.2); a stack whose widgets
            // all have nothing on keeps them (they show their placeholder).
            let shown = s.widgets.combined();
            let (on, widgets) = match shown.on_in_order() {
                v if v.is_empty() => (on, s.widgets.clone()),
                v => (v, shown),
            };
            let size = stack_size(&on, &widgets, move_mode);
            let (align_right, align_bottom) = align(&s.position);
            place(&s.position, monitors, front, size, 0)
                .map(|placement| PanelPlan {
                    panel: Panel::Combined,
                    widgets: on,
                    placement,
                    align_right,
                    align_bottom,
                })
                .into_iter()
                .collect()
        }
        Layout::Separate => {
            // Logical px already used at each corner.
            let mut used: Vec<(Corner, u32)> = Vec::new();
            let mut out = Vec::with_capacity(on.len());
            for id in on {
                let position = s.widgets.position(id);
                let size = stack_size(&[id], &s.widgets, move_mode);
                let stack = match position {
                    Position::Corner { corner } => {
                        match used.iter_mut().find(|(c, _)| c == corner) {
                            Some((_, u)) => {
                                let at = *u;
                                *u += size.1 + STACK_GAP;
                                at
                            }
                            None => {
                                used.push((*corner, size.1 + STACK_GAP));
                                0
                            }
                        }
                    }
                    Position::Custom { .. } => 0,
                };
                let (align_right, align_bottom) = align(position);
                if let Some(placement) = place(position, monitors, front, size, stack) {
                    out.push(PanelPlan {
                        panel: Panel::Widget(id),
                        widgets: vec![id],
                        placement,
                        align_right,
                        align_bottom,
                    });
                }
            }
            out
        }
    }
}

/// The custom position for a window dragged to `rect` in Move mode: the
/// monitor holding its center (else the primary one) and the offset from
/// that monitor's work area, clamped so the whole window is on it.
pub fn custom_position(monitors: &[Monitor], rect: &Rect) -> Option<Position> {
    let m = monitor_of(monitors, Some(rect))?;
    let w = u32::try_from(rect.right - rect.left).unwrap_or(0);
    let h = u32::try_from(rect.bottom - rect.top).unwrap_or(0);
    let (x, y) = clamp_into(&m.work, rect.left, rect.top, w, h);
    Some(Position::Custom {
        monitor: m.name.clone(),
        x: x - m.work.left,
        y: y - m.work.top,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::overlay::settings::CardItems;

    fn rect(left: i32, top: i32, right: i32, bottom: i32) -> Rect {
        Rect {
            left,
            top,
            right,
            bottom,
        }
    }

    /// A 1920×1080 primary (taskbar 40 px) and a 150 % 2560×1440 monitor to
    /// its right.
    fn monitors() -> Vec<Monitor> {
        vec![
            Monitor {
                name: "D1".into(),
                work: rect(0, 0, 1920, 1040),
                scale: 1.0,
                primary: true,
            },
            Monitor {
                name: "D2".into(),
                work: rect(1920, 0, 4480, 1400),
                scale: 1.5,
                primary: false,
            },
        ]
    }

    fn corner(c: Corner) -> Position {
        Position::Corner { corner: c }
    }

    fn all_on() -> OverlaySettings {
        let mut s = OverlaySettings {
            enabled: true,
            ..OverlaySettings::default()
        };
        s.widgets.pill.on = true;
        s.widgets.blocks.on = true;
        s
    }

    #[test]
    fn sizes_follow_items() {
        let w = Widgets::default();
        assert_eq!(widget_size(WidgetId::Pill, &w), (300, 34));
        assert_eq!(
            widget_size(WidgetId::Card, &w),
            (300, 24 + 18 + 24 + 5 + 16 + 16 + 16 + 5 * 9)
        );
        assert_eq!(
            widget_size(WidgetId::Blocks, &w),
            (300, 24 + 18 + 3 * 23 + 16 + 4 * 8)
        );
        let mut few = w.clone();
        few.card.items = CardItems {
            state: false,
            session: true,
            bar: false,
            today: false,
            app_today: false,
        };
        assert_eq!(widget_size(WidgetId::Card, &few), (300, 24 + 24));
        few.card.items.session = false;
        assert_eq!(
            widget_size(WidgetId::Card, &few),
            (300, 24 + 18),
            "name row"
        );
        let stack = stack_size(&[WidgetId::Pill, WidgetId::Card], &w, true);
        assert_eq!(stack, (300, 34 + 8 + 164 + 36));
    }

    #[test]
    fn corners_sit_on_the_front_windows_monitor() {
        let m = monitors();
        let s = (236, 100);
        let p = place(&corner(Corner::TopRight), &m, None, s, 0).expect("p");
        assert_eq!(
            (p.x, p.y, p.width, p.height),
            (1920 - 16 - 236, 16, 236, 100)
        );
        let p = place(&corner(Corner::BottomLeft), &m, None, s, 0).expect("p");
        assert_eq!((p.x, p.y), (16, 1040 - 16 - 100));
        // A window mostly on D2: scaled size and margin there.
        let front = rect(2000, 100, 3000, 900);
        let p = place(&corner(Corner::BottomRight), &m, Some(&front), s, 0).expect("p");
        assert_eq!((p.width, p.height), (354, 150));
        assert_eq!((p.x, p.y), (4480 - 24 - 354, 1400 - 24 - 150));
        // Front window off every monitor: the primary one.
        let off = rect(-5000, -5000, -4000, -4000);
        let p = place(&corner(Corner::TopLeft), &m, Some(&off), s, 0).expect("p");
        assert_eq!((p.x, p.y), (16, 16));
    }

    #[test]
    fn custom_positions_stay_on_their_monitor_and_are_clamped() {
        let m = monitors();
        let s = (236, 100);
        let on_d2 = Position::Custom {
            monitor: "D2".into(),
            x: 100,
            y: 200,
        };
        let front = rect(0, 0, 500, 500);
        let p = place(&on_d2, &m, Some(&front), s, 0).expect("p");
        assert_eq!((p.x, p.y), (2020, 200), "ignores the front window");
        let far = Position::Custom {
            monitor: "D1".into(),
            x: 2500,
            y: 1200,
        };
        let p = place(&far, &m, None, s, 0).expect("p");
        assert_eq!((p.x, p.y), (1920 - 236, 1040 - 100));
        let gone = Position::Custom {
            monitor: "D3".into(),
            x: 1800,
            y: 10,
        };
        let p = place(&gone, &m, None, s, 0).expect("p");
        assert_eq!((p.x, p.y), (1920 - 236, 10), "primary, clamped");
        assert_eq!(place(&gone, &[], None, s, 0), None);
    }

    #[test]
    fn combined_is_one_window_in_order() {
        let mut s = all_on();
        s.widgets.order = vec![WidgetId::Blocks, WidgetId::Pill, WidgetId::Card];
        s.position = corner(Corner::BottomRight);
        let plans = plan(&s, &monitors(), None, false);
        assert_eq!(plans.len(), 1);
        let p = &plans[0];
        assert_eq!(p.panel, Panel::Combined);
        // The pill would only repeat the blocks' header: left out, and the
        // height is that of the deduplicated stack (task 4.7.2).
        assert_eq!(p.widgets, [WidgetId::Blocks, WidgetId::Card]);
        assert!(p.align_right && p.align_bottom);
        let h = stack_size(&p.widgets, &s.widgets.combined(), false).1;
        assert!(h < stack_size(&p.widgets, &s.widgets, false).1);
        assert_eq!(p.placement.height, h);
        assert_eq!(p.placement.y, 1040 - 16 - i32::try_from(h).expect("h"));
        s.widgets = Widgets {
            card: crate::overlay::settings::Widget {
                on: false,
                ..Widgets::default().card
            },
            ..Widgets::default()
        };
        assert!(plan(&s, &monitors(), None, false).is_empty(), "nothing on");
    }

    #[test]
    fn separate_stacks_widgets_sharing_a_corner_and_keeps_custom_ones() {
        let mut s = all_on();
        s.layout = Layout::Separate;
        s.widgets.order = vec![WidgetId::Card, WidgetId::Pill, WidgetId::Blocks];
        s.widgets.blocks.position = Position::Custom {
            monitor: "D1".into(),
            x: 300,
            y: 400,
        };
        let plans = plan(&s, &monitors(), None, false);
        let labels: Vec<&str> = plans.iter().map(|p| p.panel.label()).collect();
        assert_eq!(labels, ["overlay-card", "overlay-pill", "overlay-blocks"]);
        let card_h = widget_size(WidgetId::Card, &s.widgets).1;
        assert_eq!(plans[0].placement.y, 16);
        assert_eq!(
            plans[1].placement.y,
            16 + i32::try_from(card_h + STACK_GAP).expect("h"),
            "pill below the card at the same corner"
        );
        assert_eq!((plans[2].placement.x, plans[2].placement.y), (300, 400));
        assert!(!plans[2].align_right);
        // Move mode adds the bar to every panel.
        let moving = plan(&s, &monitors(), None, true);
        assert_eq!(moving[1].placement.height, 34 + MOVE_BAR);
    }

    #[test]
    fn a_dragged_window_becomes_a_custom_position() {
        let m = monitors();
        let pos = custom_position(&m, &rect(2100, 50, 2454, 200)).expect("pos");
        assert_eq!(
            pos,
            Position::Custom {
                monitor: "D2".into(),
                x: 180,
                y: 50
            }
        );
        let pos = custom_position(&m, &rect(-100, 500, 136, 600)).expect("pos");
        assert_eq!(
            pos,
            Position::Custom {
                monitor: "D1".into(),
                x: 0,
                y: 500
            }
        );
    }
}
