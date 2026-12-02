use super::*;
const HIT_DIST: f32 = 10.0;
impl GraphLayout {
    pub fn hit_op_min(&self, x: f32, y: f32, op_min_db: f32) -> bool {
        let hy = self.mag_to_y(op_min_db as f64);
        x >= self.gx - 22.0 && x < self.gx && (y - hy).abs() <= HIT_DIST
    }

    pub fn hit_op_max(&self, x: f32, y: f32, op_max_db: f32) -> bool {
        let hy = self.mag_to_y(op_max_db as f64);
        x >= self.gx - 22.0 && x < self.gx && (y - hy).abs() <= HIT_DIST
    }

    pub fn hit_node(&self, nodes: &[StrengthNode], overall: f64, x: f32, y: f32) -> Option<u64> {
        nodes
            .iter()
            .rev()
            .find(|n| {
                (self.freq_to_x(n.freq) - x).hypot(self.node_y(n, overall) - y)
                    <= crate::strength::NODE_HIT_R
            })
            .map(|n| n.id)
    }
}
