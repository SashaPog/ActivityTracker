//! The tray icons: the paused one, and the orange one of a dev build. Pure
//! functions over RGBA bytes.

/// The paused tray icon: `rgba` (`width` × `height`) greyed and dimmed,
/// with a white pause sign on a dark badge in the lower right corner.
pub fn paused_icon(rgba: &[u8], width: u32, height: u32) -> Vec<u8> {
    let (w, h) = (width as usize, height as usize);
    let mut out = rgba.to_vec();
    for px in out.as_chunks_mut::<4>().0 {
        let lum = (u32::from(px[0]) * 30 + u32::from(px[1]) * 59 + u32::from(px[2]) * 11) / 100;
        // Dimmed to 60 %; fits in u8 since lum <= 255.
        let grey = u8::try_from(lum * 3 / 5).unwrap_or(u8::MAX);
        px[0] = grey;
        px[1] = grey;
        px[2] = grey;
    }
    // Badge: the lower right 55 % square; bars inside it.
    let side = w.min(h) * 55 / 100;
    let (bx, by) = (w - side, h - side);
    let bar_w = (side * 22 / 100).max(1);
    let gap = (side * 16 / 100).max(1);
    let bar_h = side * 60 / 100;
    let bars_x = bx + (side - 2 * bar_w - gap) / 2;
    let bars_y = by + (side - bar_h) / 2;
    for y in by..h {
        for x in bx..w {
            let in_bar = (bars_y..bars_y + bar_h).contains(&y)
                && ((bars_x..bars_x + bar_w).contains(&x)
                    || (bars_x + bar_w + gap..bars_x + 2 * bar_w + gap).contains(&x));
            let color = if in_bar {
                [255, 255, 255]
            } else {
                [24, 27, 34]
            };
            let i = (y * w + x) * 4;
            if let Some(px) = out.get_mut(i..i + 4) {
                px.copy_from_slice(&[color[0], color[1], color[2], 255]);
            }
        }
    }
    out
}

/// The dev tray icon: `rgba` recoloured orange by brightness (alpha kept),
/// so a dev build is told apart from prod at a glance.
pub fn dev_icon(rgba: &[u8]) -> Vec<u8> {
    const DARK: [u32; 3] = [70, 38, 6];
    const LIGHT: [u32; 3] = [255, 176, 48];
    let mut out = rgba.to_vec();
    for px in out.as_chunks_mut::<4>().0 {
        let lum = (u32::from(px[0]) * 30 + u32::from(px[1]) * 59 + u32::from(px[2]) * 11) / 100;
        for ((channel, dark), light) in px.iter_mut().zip(DARK).zip(LIGHT) {
            let v = (dark * (255 - lum) + light * lum) / 255;
            *channel = u8::try_from(v).unwrap_or(u8::MAX);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paused_icon_is_grey_with_a_white_pause_sign() {
        let (w, h) = (32u32, 32u32);
        let rgba: Vec<u8> = [91u8, 140, 255, 255].repeat((w * h) as usize);
        let out = paused_icon(&rgba, w, h);
        assert_eq!(out.len(), rgba.len());
        let px = |x: usize, y: usize| &out[(y * 32 + x) * 4..(y * 32 + x) * 4 + 4];
        let top_left = px(2, 2);
        assert!(
            top_left[0] == top_left[1] && top_left[1] == top_left[2],
            "grey"
        );
        assert!(top_left[0] < 140, "dimmed");
        // Badge: x, y in 15..32; bars 3 px wide at x 19..22 and 24..27,
        // y 18..28.
        assert_eq!(px(20, 24), &[255, 255, 255, 255], "left bar");
        assert_eq!(px(25, 24), &[255, 255, 255, 255], "right bar");
        assert_eq!(px(23, 24), &[24, 27, 34, 255], "gap between bars");
        assert_eq!(px(20, 16), &[24, 27, 34, 255], "above the bars");
        assert_eq!(px(16, 16), &[24, 27, 34, 255], "badge corner");
    }

    #[test]
    fn the_dev_icon_is_orange_and_keeps_its_alpha() {
        let blue = [91u8, 140, 255, 200];
        let out = dev_icon(&blue);
        assert!(out[0] > out[2], "orange, not blue: {out:?}");
        assert_eq!(out[3], 200, "alpha kept");
    }
}
