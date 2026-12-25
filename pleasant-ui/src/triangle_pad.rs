//! Strictly equilateral 3-way triangle blend pad geometry and coordinate math.

/// Exact height / width ratio for an equilateral triangle (`sqrt(3) / 2`).
pub const EQUILATERAL_HEIGHT_RATIO: f32 = 0.866_025_4;

/// Fit and center a strictly equilateral triangle bounding box inside `bounds`.
pub fn fit_equilateral(bounds: (f32, f32, f32, f32)) -> (f32, f32, f32, f32) {
    let (bx, by, bw, bh) = bounds;
    let width = bw.min(bh / EQUILATERAL_HEIGHT_RATIO).max(0.0);
    let height = width * EQUILATERAL_HEIGHT_RATIO;
    (bx + (bw - width) * 0.5, by + (bh - height) * 0.5, width, height)
}

/// Return `[top_apex, bottom_left, bottom_right]` vertices for an equilateral rect.
pub fn vertices(tri_rect: (f32, f32, f32, f32)) -> [(f32, f32); 3] {
    let (x, y, w, h) = tri_rect;
    [(x + 0.5 * w, y), (x, y + h), (x + w, y + h)]
}

/// Convert normalized `(x_blend, y_blend)` in `0..=1` to canvas point inside `tri_rect`.
/// `y_blend = 0` is the bottom base; `y_blend = 1` is the top apex.
pub fn blend_to_point(tri_rect: (f32, f32, f32, f32), x_blend: f32, y_blend: f32) -> (f32, f32) {
    let (x, y, w, h) = tri_rect;
    let a = x_blend.clamp(0.0, 1.0);
    let b = y_blend.clamp(0.0, 1.0);
    (x + w * (a * (1.0 - b) + 0.5 * b), y + h * (1.0 - b))
}

/// Convert canvas point `(px, py)` to normalized `[x_blend, y_blend]` in `0..=1`.
pub fn point_to_blend(tri_rect: (f32, f32, f32, f32), px: f32, py: f32) -> [f32; 2] {
    let (x, y, w, h) = tri_rect;
    if w <= 0.0 || h <= 0.0 {
        return [0.5, 0.0];
    }
    let a = ((px - x) / w).clamp(0.0, 1.0);
    let b = ((py - y) / h).clamp(0.0, 1.0);
    let horizontal = if b < 0.001 {
        0.5
    } else {
        (0.5 + (a - 0.5) / b).clamp(0.0, 1.0)
    };
    [horizontal, 1.0 - b]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fit_equilateral_preserves_ratio_and_centers() {
        for bounds in [
            (0.0, 0.0, 200.0, 100.0),
            (10.0, 20.0, 100.0, 200.0),
            (5.0, 5.0, 120.0, 120.0),
        ] {
            let tri = fit_equilateral(bounds);
            let ratio = tri.3 / tri.2;
            assert!((ratio - EQUILATERAL_HEIGHT_RATIO).abs() < 1.0e-5);
            let cx_bounds = bounds.0 + bounds.2 * 0.5;
            let cy_bounds = bounds.1 + bounds.3 * 0.5;
            let cx_tri = tri.0 + tri.2 * 0.5;
            let cy_tri = tri.1 + tri.3 * 0.5;
            assert!((cx_bounds - cx_tri).abs() < 1.0e-4);
            assert!((cy_bounds - cy_tri).abs() < 1.0e-4);
            assert!(tri.2 <= bounds.2 + 1.0e-4);
            assert!(tri.3 <= bounds.3 + 1.0e-4);
        }
    }

    #[test]
    fn blend_round_trips_interior_and_vertices() {
        let tri = fit_equilateral((0.0, 0.0, 200.0, 200.0));
        for [a, b] in [[0.0, 0.0], [1.0, 0.0], [0.5, 0.0], [0.25, 0.5], [0.75, 0.2]] {
            let (px, py) = blend_to_point(tri, a, b);
            let back = point_to_blend(tri, px, py);
            assert!((back[0] - a).abs() < 1.0e-4, "a={a}, back={back:?}");
            assert!((back[1] - b).abs() < 1.0e-4, "b={b}, back={back:?}");
        }
        let apex = blend_to_point(tri, 0.2, 1.0);
        assert_eq!(apex, vertices(tri)[0]);
        assert!((point_to_blend(tri, apex.0, apex.1)[1] - 1.0).abs() < 1.0e-5);
    }
}
