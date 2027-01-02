//! Composable, zero-allocation layout combinators over logical pixel rectangles.
//!
//! Layout modules compute hit-test and paint rectangles once from a shared
//! root rectangle so geometry never lives inside rendering or theme code.

pub type Rect = (f32, f32, f32, f32);

/// Reserve the rightmost square for full screen, alongside Appearance.
pub const fn window_buttons(right: f32, top: f32, width: f32, height: f32) -> (Rect, Rect) {
    let x = right - height;
    ((x - 6.0 - width, top, width, height), (x, top, height, height))
}

/// Shrink `r` symmetrically by `dx` horizontally and `dy` vertically.
pub const fn inset(r: Rect, dx: f32, dy: f32) -> Rect {
    let w = r.2 - 2.0 * dx;
    let h = r.3 - 2.0 * dy;
    (
        r.0 + dx,
        r.1 + dy,
        if w > 0.0 { w } else { 0.0 },
        if h > 0.0 { h } else { 0.0 },
    )
}

/// Shrink `r` uniformly on all four sides by `pad`.
pub const fn inset_all(r: Rect, pad: f32) -> Rect {
    inset(r, pad, pad)
}

/// Split off a top strip of height `h`, returning `(top, remainder)` separated by `gap`.
pub const fn split_top(r: Rect, h: f32, gap: f32) -> (Rect, Rect) {
    let top_h = if h < r.3 {
        if h > 0.0 { h } else { 0.0 }
    } else if r.3 > 0.0 {
        r.3
    } else {
        0.0
    };
    let rem_y = r.1 + top_h + gap;
    let rem_h = r.3 - top_h - gap;
    (
        (r.0, r.1, r.2, top_h),
        (r.0, rem_y, r.2, if rem_h > 0.0 { rem_h } else { 0.0 }),
    )
}

/// Split off a bottom strip of height `h`, returning `(remainder, bottom)` separated by `gap`.
pub const fn split_bottom(r: Rect, h: f32, gap: f32) -> (Rect, Rect) {
    let bot_h = if h < r.3 {
        if h > 0.0 { h } else { 0.0 }
    } else if r.3 > 0.0 {
        r.3
    } else {
        0.0
    };
    let rem_h = r.3 - bot_h - gap;
    let bot_y = r.1 + r.3 - bot_h;
    (
        (r.0, r.1, r.2, if rem_h > 0.0 { rem_h } else { 0.0 }),
        (r.0, bot_y, r.2, bot_h),
    )
}

/// Split off a left strip of width `w`, returning `(left, remainder)` separated by `gap`.
pub const fn split_left(r: Rect, w: f32, gap: f32) -> (Rect, Rect) {
    let left_w = if w < r.2 {
        if w > 0.0 { w } else { 0.0 }
    } else if r.2 > 0.0 {
        r.2
    } else {
        0.0
    };
    let rem_x = r.0 + left_w + gap;
    let rem_w = r.2 - left_w - gap;
    (
        (r.0, r.1, left_w, r.3),
        (rem_x, r.1, if rem_w > 0.0 { rem_w } else { 0.0 }, r.3),
    )
}

/// Split off a right strip of width `w`, returning `(remainder, right)` separated by `gap`.
pub const fn split_right(r: Rect, w: f32, gap: f32) -> (Rect, Rect) {
    let right_w = if w < r.2 {
        if w > 0.0 { w } else { 0.0 }
    } else if r.2 > 0.0 {
        r.2
    } else {
        0.0
    };
    let rem_w = r.2 - right_w - gap;
    let right_x = r.0 + r.2 - right_w;
    (
        (r.0, r.1, if rem_w > 0.0 { rem_w } else { 0.0 }, r.3),
        (right_x, r.1, right_w, r.3),
    )
}

/// Divide `r` horizontally into `N` equal-width cells separated by `gap`.
pub fn row_equal<const N: usize>(r: Rect, gap: f32) -> [Rect; N] {
    if N == 0 {
        return [(0.0, 0.0, 0.0, 0.0); N];
    }
    let total_gap = gap * (N.saturating_sub(1) as f32);
    let cell_w = ((r.2 - total_gap) / N as f32).max(0.0);
    std::array::from_fn(|i| (r.0 + i as f32 * (cell_w + gap), r.1, cell_w, r.3))
}

/// Divide `r` vertically into `N` equal-height cells separated by `gap`.
pub fn col_equal<const N: usize>(r: Rect, gap: f32) -> [Rect; N] {
    if N == 0 {
        return [(0.0, 0.0, 0.0, 0.0); N];
    }
    let total_gap = gap * (N.saturating_sub(1) as f32);
    let cell_h = ((r.3 - total_gap) / N as f32).max(0.0);
    std::array::from_fn(|i| (r.0, r.1 + i as f32 * (cell_h + gap), r.2, cell_h))
}

/// Place a `(w, h)` box vertically centered and aligned to the right edge of `r`.
pub const fn align_right(r: Rect, w: f32, h: f32, margin_right: f32) -> Rect {
    (r.0 + r.2 - margin_right - w, r.1 + (r.3 - h) * 0.5, w, h)
}

/// Center a `(w, h)` box inside `r`.
pub const fn center_in(r: Rect, w: f32, h: f32) -> Rect {
    (r.0 + (r.2 - w) * 0.5, r.1 + (r.3 - h) * 0.5, w, h)
}

/// Half-open containment test matching `point_in_rect`.
pub fn contains(r: Rect, x: f32, y: f32) -> bool {
    crate::point_in_rect(x, y, r)
}

pub const fn right(r: Rect) -> f32 {
    r.0 + r.2
}

pub const fn bottom(r: Rect) -> f32 {
    r.1 + r.3
}

pub const fn center_x(r: Rect) -> f32 {
    r.0 + r.2 * 0.5
}

pub const fn center_y(r: Rect) -> f32 {
    r.1 + r.3 * 0.5
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_and_insets_preserve_bounds_without_negative_sizes() {
        let root = (0.0, 0.0, 800.0, 500.0);
        let (header, rest) = split_top(root, 56.0, 12.0);
        assert_eq!(header, (0.0, 0.0, 800.0, 56.0));
        assert_eq!(rest, (0.0, 68.0, 800.0, 432.0));

        let (body, tooltip) = split_bottom(rest, 40.0, 12.0);
        assert_eq!(body, (0.0, 68.0, 800.0, 380.0));
        assert_eq!(tooltip, (0.0, 460.0, 800.0, 40.0));

        let padded = inset_all(body, 16.0);
        assert_eq!(padded, (16.0, 84.0, 768.0, 348.0));

        let (left, right_panel) = split_left(padded, 200.0, 12.0);
        assert_eq!(left, (16.0, 84.0, 200.0, 348.0));
        assert_eq!(right_panel, (228.0, 84.0, 556.0, 348.0));

        let (main, side) = split_right(right_panel, 156.0, 12.0);
        assert_eq!(main, (228.0, 84.0, 388.0, 348.0));
        assert_eq!(side, (628.0, 84.0, 156.0, 348.0));

        // Over-insetting clamps cleanly to 0 width/height.
        let collapsed = inset_all((10.0, 10.0, 10.0, 10.0), 20.0);
        assert_eq!(collapsed.2, 0.0);
        assert_eq!(collapsed.3, 0.0);
    }

    #[test]
    fn row_and_col_equal_tile_exact_span() {
        let r = (16.0, 80.0, 424.0, 120.0);
        let cols = row_equal::<4>(r, 8.0);
        assert_eq!(cols[0], (16.0, 80.0, 100.0, 120.0));
        assert!((right(cols[3]) - right(r)).abs() < 1e-4);

        let rows = col_equal::<3>(r, 15.0);
        assert_eq!(rows[0], (16.0, 80.0, 424.0, 30.0));
        assert!((bottom(rows[2]) - bottom(r)).abs() < 1e-4);
    }

    #[test]
    fn alignment_and_contains_helpers() {
        let header = (0.0, 0.0, 800.0, 56.0);
        let btn = align_right(header, 80.0, 28.0, 16.0);
        assert_eq!(btn, (704.0, 14.0, 80.0, 28.0));
        assert!(contains(btn, 740.0, 28.0));
        assert!(!contains(btn, 700.0, 28.0));

        let centered = center_in(header, 100.0, 20.0);
        assert_eq!(centered, (350.0, 18.0, 100.0, 20.0));
        assert_eq!(center_x(centered), 400.0);
        assert_eq!(center_y(centered), 28.0);
    }
}
