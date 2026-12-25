use super::*;

impl GraphLayout {
    pub fn hit_node(&self, nodes: &[StrengthNode], overall_pct: f64, x: f32, y: f32) -> Option<u64> {
        nodes
            .iter()
            .rev()
            .find(|n| {
                (self.freq_to_x(n.freq) - x).hypot(self.node_y(n, overall_pct) - y)
                    <= crate::strength::NODE_HIT_R
            })
            .map(|n| n.id)
    }
}
