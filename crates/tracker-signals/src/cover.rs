//! Whether a window can be seen behind others (SPEC §3.3), without the OS.

use tracker_base::model::Rect;

/// A window counts as seen while at least this share of it shows: a sliver
/// beside the window in front is not.
const SEEN_PERCENT: i64 = 10;

fn area(r: Rect) -> i64 {
    let side = |from: i32, to: i32| (i64::from(to) - i64::from(from)).max(0);
    side(r.left, r.right) * side(r.top, r.bottom)
}

/// The part of `r` inside `bounds` (empty if they do not meet).
pub fn clip(r: Rect, bounds: Rect) -> Rect {
    Rect {
        left: r.left.max(bounds.left),
        top: r.top.max(bounds.top),
        right: r.right.min(bounds.right),
        bottom: r.bottom.min(bounds.bottom),
    }
}

/// `r` without `cover`: up to four rectangles.
fn subtract(r: Rect, cover: Rect, out: &mut Vec<Rect>) {
    let c = clip(cover, r);
    if area(c) == 0 {
        out.push(r);
        return;
    }
    let parts = [
        Rect { bottom: c.top, ..r },
        Rect { top: c.bottom, ..r },
        Rect { right: c.left, ..c },
        Rect { left: c.right, ..c },
    ];
    let [above, below, left, right] = parts;
    let left = Rect {
        left: r.left,
        ..left
    };
    let right = Rect {
        right: r.right,
        ..right
    };
    out.extend(
        [above, below, left, right]
            .into_iter()
            .filter(|p| area(*p) > 0),
    );
}

/// Whether enough of window `r` shows under the windows `above` it.
pub fn is_seen(r: Rect, above: &[Rect]) -> bool {
    let whole = area(r);
    let mut shown = vec![r];
    for &cover in above {
        let mut rest = Vec::with_capacity(shown.len());
        for part in shown {
            subtract(part, cover, &mut rest);
        }
        shown = rest;
        if shown.is_empty() {
            return false;
        }
    }
    let left: i64 = shown.into_iter().map(area).sum();
    whole > 0 && left * 100 >= whole * SEEN_PERCENT
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn rect(left: i32, top: i32, right: i32, bottom: i32) -> Rect {
        Rect {
            left,
            top,
            right,
            bottom,
        }
    }

    const WINDOW: Rect = rect(0, 0, 100, 100);

    #[test]
    fn a_window_is_seen_unless_the_ones_above_cover_it() {
        assert!(is_seen(WINDOW, &[]));
        assert!(is_seen(WINDOW, &[rect(200, 0, 300, 100)]), "beside it");
        assert!(!is_seen(WINDOW, &[rect(-5, -5, 105, 105)]), "under it");
        assert!(is_seen(WINDOW, &[rect(20, 20, 80, 80)]), "a frame shows");
        assert!(is_seen(WINDOW, &[rect(0, 0, 90, 100)]), "10 % shows");
        assert!(!is_seen(WINDOW, &[rect(0, 0, 91, 100)]), "a sliver");
    }

    #[test]
    fn several_windows_cover_together_and_overlaps_count_once() {
        let halves = [rect(0, 0, 50, 100), rect(50, 0, 100, 100)];
        assert!(!is_seen(WINDOW, &halves));
        assert!(is_seen(WINDOW, &[halves[0], halves[0]]));
    }

    #[test]
    fn an_empty_window_is_not_seen() {
        assert!(!is_seen(rect(10, 10, 10, 10), &[]));
    }
}
