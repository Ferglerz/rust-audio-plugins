use super::{Rect, SLOTS};

/// Reserve space for the fixed targets, then place names in scene order.
/// The moving cursor and changing halo sizes must not make the names jump.
pub(super) struct Labels {
    pad: Rect,
    nodes: [(f32, f32); SLOTS.len()],
    axes: Option<[Rect; 2]>,
    names: [Rect; SLOTS.len()],
}

impl Labels {
    pub(super) fn new(
        pad: Rect,
        nodes: [(f32, f32); SLOTS.len()],
        axes: Option<[Rect; 2]>,
    ) -> Self {
        Self {
            pad,
            nodes,
            axes,
            names: [(0., 0., 0., 0.); SLOTS.len()],
        }
    }

    pub(super) fn place(&mut self, slot: usize, width: f32, size: f32) -> Rect {
        let (x, y) = self.nodes[slot];
        let (left, top, pw, ph) = self.pad;
        let (cx, cy) = (left + pw / 2., top + ph / 2.);
        let h = size + 2.;
        let mut w = width.ceil().min(pw - 8.);
        let mut best = (f32::INFINITY, (0., 0., w, h));
        loop {
            let right = x + 12.;
            let left_side = x - w - 12.;
            let centered = x - w / 2.;
            let above = y - h - 9.;
            let below = y + 10.;
            let side = y - h / 2.;
            let mut choices = [
                (right, side),
                (left_side, side),
                (centered, above),
                (centered, below),
                (right, above),
                (left_side, above),
                (right, below),
                (left_side, below),
            ];
            if x > cx {
                choices.swap(0, 1);
            }
            // Keep the top and bottom of the default pentagon open to the center.
            if y < cy - ph * 0.3 {
                choices[..3].rotate_right(1);
            } else if y > cy + ph * 0.24 {
                choices[..4].rotate_right(1);
            }
            for (l, t) in choices {
                let r = (
                    l.clamp(left + 4., left + pw - w - 4.),
                    t.clamp(top + 1.5, top + ph - h - 1.5),
                    w,
                    h,
                );
                let overlap = |&(a, b, aw, ah): &Rect| {
                    ((r.0 + w).min(a + aw + 2.) - r.0.max(a - 2.)).max(0.)
                        * ((r.1 + h).min(b + ah + 2.) - r.1.max(b - 2.)).max(0.)
                };
                let mut covered = 0.;
                for &(nx, ny) in self.nodes.iter().chain([(cx, cy)].iter()) {
                    covered += overlap(&(nx - 7., ny - 7., 14., 14.));
                }
                covered += self.names[..slot]
                    .iter()
                    .filter(|r| r.2 > 0.)
                    .map(overlap)
                    .sum::<f32>();
                if let Some(axes) = &self.axes {
                    covered += axes.iter().map(overlap).sum::<f32>();
                }
                if covered == 0. {
                    self.names[slot] = r;
                    return r;
                }
                if covered < best.0 {
                    best = (covered, r);
                }
            }
            // Only shorten after trying the full name on all sides. In a very
            // dense cluster retain the least obstructed placement.
            if w <= 2. * size {
                self.names[slot] = best.1;
                return best.1;
            }
            w = (w - size).max(2. * size);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::layout::{orbit_control, orbit_screen, ORBIT_GRAPH, ORBIT_HIT};

    #[test]
    fn orbit_uses_free_space_for_long_names_and_avoids_the_axes() {
        let nodes = crate::studio::Pad::default()
            .nodes
            .map(|v| orbit_screen(ORBIT_GRAPH, v));
        for axes in [None, Some([orbit_control(196), orbit_control(197)])] {
            let mut labels = Labels::new(ORBIT_HIT, nodes, axes);
            for (i, width) in [73., 66., 70., 78., 42.].into_iter().enumerate() {
                let (x, y, w, h) = labels.place(i, width, 14.);
                assert_eq!(w, width);
                if i == 0 {
                    assert!(y + h < nodes[i].1, "the top name belongs above its node");
                }
                for &(l, t, a, b) in labels.names[..i].iter().chain(axes.iter().flatten()) {
                    assert!(x + w <= l || l + a <= x || y + h <= t || t + b <= y);
                }
            }
        }
    }

    #[test]
    fn orbit_edge_cluster_keeps_labels_inside_the_pad() {
        let nodes = [(0., 0.), (1., 0.), (1., 1.), (0., 1.), (0.1, 0.1)]
            .map(|(x, y)| orbit_screen(ORBIT_GRAPH, [x, y]));
        let mut labels = Labels::new(ORBIT_HIT, nodes, None);
        let (l, t, pw, ph) = ORBIT_HIT;
        for i in 0..nodes.len() {
            let (x, y, w, h) = labels.place(i, 80., 14.);
            assert!(x >= l && x + w <= l + pw && y >= t && y + h <= t + ph);
            for &(a, b, width, height) in &labels.names[..i] {
                assert!(x + w <= a || a + width <= x || y + h <= b || b + height <= y);
            }
        }
    }
}
