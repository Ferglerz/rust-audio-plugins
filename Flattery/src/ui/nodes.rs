use super::*;

impl FlatteryView {
    pub(super) fn hit_node(&self, x: f32, y: f32) -> Option<u64> {
        self.layout.hit_node(
            &self.nodes(),
            f64::from(self.params.contrast_db.value()),
            x,
            y,
        )
    }

    pub(super) fn nodes(&self) -> std::sync::MutexGuard<'_, Vec<StrengthNode>> {
        self.params.nodes.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(super) fn selected_node(&self) -> Option<StrengthNode> {
        self.nodes()
            .iter()
            .find(|n| Some(n.id) == self.selected)
            .cloned()
    }

    fn with_nodes_mut<R>(&self, f: impl FnOnce(&mut Vec<StrengthNode>) -> R) -> R {
        let mut nodes = self.nodes();
        let result = f(&mut nodes);
        self.shared.publish_nodes(Arc::from(nodes.as_slice()));
        result
    }

    pub(super) fn change_selected(&self, f: impl FnOnce(&mut StrengthNode)) {
        self.with_nodes_mut(|nodes| {
            if let Some(node) = nodes.iter_mut().find(|n| Some(n.id) == self.selected) {
                f(node);
                node.sanitize();
            }
        });
    }

    pub(super) fn create_node(&mut self, x: f32, y: f32) {
        let id = self.with_nodes_mut(|nodes| {
            let id = next_node_id(nodes);
            let mut node = StrengthNode::new(
                id,
                self.layout.x_to_freq(x),
                self.layout.y_to_db(y) - f64::from(self.params.contrast_db.value()),
            );
            let position = (x - self.layout.gx) / self.layout.gw;
            node.shape = if position < 0.22 {
                BandShape::LowShelf
            } else if position > 0.78 {
                BandShape::HighShelf
            } else {
                BandShape::Bell
            };
            node.radius = self.params.neighbor_radius.value() as usize;
            nodes.push(node);
            id
        });
        self.selected = Some(id);
        self.drag = Some(DragState::StrengthNode { id, last_y: y });
    }

    pub(super) fn delete_selected(&mut self) {
        if let Some(id) = self.selected.take() {
            self.with_nodes_mut(|nodes| nodes.retain(|n| n.id != id));
        }
    }
}
