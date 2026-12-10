//! Where the overlay goes and how big it is (SPEC §9.10). Pure: monitors
//! and the front window come in as plain rects in physical px.

use super::settings::{Corner, Items, Position};
use crate::model::Rect;

/// Width in logical px.
pub const WIDTH: u32 = 260;
/// Distance from the work area edges for corner presets, logical px.
pub const MARGIN: u32 = 16;
const PAD: u32 = 10;
const ROW: u32 = 22;
/// The Done / Cancel bar shown in Move mode.
const MOVE_BAR: u32 = 36;

/// A monitor: its device name, work area (physical px) and scale factor.
#[derive(Debug, Clone, PartialEq)]
pub struct Monitor {
    pub name: String,
    pub work: Rect,
    pub scale: f64,
    pub primary: bool,
}

/// The overlay's window rect in physical px.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placement {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// Rows the window has room for. The game rows are kept even while no game
/// is in front, so the window does not resize as apps change (the empty
/// part is transparent and click-through).
pub fn rows(items: &Items) -> u32 {
    let flags = [items.app, items.used, items.active, items.afk];
    let n = flags.iter().filter(|&&f| f).count() as u32;
    // The game item is a heading row plus played and AFK.
    n + if items.game { 3 } else { 0 }
}

/// Window size in logical px; at least one row so Move mode has a handle.
pub fn size(items: &Items, move_mode: bool) -> (u32, u32) {
    let h = 2 * PAD + rows(items).max(1) * ROW + if move_mode { MOVE_BAR } else { 0 };
    (WIDTH, h)
}

fn scaled(v: u32, scale: f64) -> u32 {
    // Rounded; sizes are small, so the cast cannot overflow.
    (f64::from(v) * scale).round() as u32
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
    let w = i32::try_from(w).unwrap_or(i32::MAX);
    let h = i32::try_from(h).unwrap_or(i32::MAX);
    let max_x = work.right.saturating_sub(w).max(work.left);
    let max_y = work.bottom.saturating_sub(h).max(work.top);
    (x.clamp(work.left, max_x), y.clamp(work.top, max_y))
}

/// The window rect for `position`. Corner presets use the monitor of the
/// window in front (`front`); a custom position uses its own monitor, or the
/// primary one if that is gone, and is clamped onto the work area. `None`
/// only when there is no monitor at all.
pub fn place(
    position: &Position,
    monitors: &[Monitor],
    front: Option<&Rect>,
    size_logical: (u32, u32),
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
            let margin = i32::try_from(scaled(MARGIN, m.scale)).unwrap_or(0);
            let (wi, hi) = (
                i32::try_from(w).unwrap_or(i32::MAX),
                i32::try_from(h).unwrap_or(i32::MAX),
            );
            let left = wk.left + margin;
            let right = wk.right - margin - wi;
            let top = wk.top + margin;
            let bottom = wk.bottom - margin - hi;
            match corner {
                Corner::TopLeft => (left, top),
                Corner::TopRight => (right, top),
                Corner::BottomLeft => (left, bottom),
                Corner::BottomRight => (right, bottom),
            }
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

    #[test]
    fn size_follows_items() {
        let all = Items::default();
        assert_eq!(rows(&all), 7);
        assert_eq!(size(&all, false), (260, 20 + 7 * 22));
        assert_eq!(size(&all, true), (260, 20 + 7 * 22 + 36));
        let none = Items {
            app: false,
            used: false,
            active: false,
            afk: false,
            game: false,
        };
        assert_eq!(size(&none, false), (260, 42), "one row for the handle");
    }

    #[test]
    fn corners_sit_on_the_front_windows_monitor() {
        let m = monitors();
        let s = (260, 100);
        let p = place(&corner(Corner::TopRight), &m, None, s).expect("p");
        assert_eq!(
            (p.x, p.y, p.width, p.height),
            (1920 - 16 - 260, 16, 260, 100)
        );
        let p = place(&corner(Corner::BottomLeft), &m, None, s).expect("p");
        assert_eq!((p.x, p.y), (16, 1040 - 16 - 100));
        // A window mostly on D2: scaled size and margin there.
        let front = rect(2000, 100, 3000, 900);
        let p = place(&corner(Corner::BottomRight), &m, Some(&front), s).expect("p");
        assert_eq!((p.width, p.height), (390, 150));
        assert_eq!((p.x, p.y), (4480 - 24 - 390, 1400 - 24 - 150));
        // Front window off every monitor: the primary one.
        let off = rect(-5000, -5000, -4000, -4000);
        let p = place(&corner(Corner::TopLeft), &m, Some(&off), s).expect("p");
        assert_eq!((p.x, p.y), (16, 16));
    }

    #[test]
    fn custom_positions_stay_on_their_monitor_and_are_clamped() {
        let m = monitors();
        let s = (260, 100);
        let on_d2 = Position::Custom {
            monitor: "D2".into(),
            x: 100,
            y: 200,
        };
        let front = rect(0, 0, 500, 500);
        let p = place(&on_d2, &m, Some(&front), s).expect("p");
        assert_eq!((p.x, p.y), (2020, 200), "ignores the front window");
        // Saved near the edge of a bigger resolution: clamped back on.
        let far = Position::Custom {
            monitor: "D1".into(),
            x: 2500,
            y: 1200,
        };
        let p = place(&far, &m, None, s).expect("p");
        assert_eq!((p.x, p.y), (1920 - 260, 1040 - 100));
        // Monitor unplugged: the primary one, clamped.
        let gone = Position::Custom {
            monitor: "D3".into(),
            x: 1800,
            y: 10,
        };
        let p = place(&gone, &m, None, s).expect("p");
        assert_eq!((p.x, p.y), (1920 - 260, 10));
        assert_eq!(place(&gone, &[], None, s), None);
    }

    #[test]
    fn a_dragged_window_becomes_a_custom_position() {
        let m = monitors();
        let pos = custom_position(&m, &rect(2100, 50, 2490, 200)).expect("pos");
        assert_eq!(
            pos,
            Position::Custom {
                monitor: "D2".into(),
                x: 180,
                y: 50
            }
        );
        // Dragged half off the left edge of D1: clamped onto it.
        let pos = custom_position(&m, &rect(-100, 500, 160, 600)).expect("pos");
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
