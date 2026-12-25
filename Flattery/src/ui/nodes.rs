use super::*;

impl FlatteryView {
    pub(super) fn hit_node(&self, x: f32, y: f32) -> Option<u64> {
        self.layout
            .hit_node(&self.nodes(), f64::from(self.params.amount.value()), x, y)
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
                self.layout.y_to_amount(y) - f64::from(self.params.amount.value()),
            );
            let position = (x - self.layout.gx) / self.layout.gw;
            node.shape = if position < 0.22 {
                BandShape::LowShelf
            } else if position > 0.78 {
                BandShape::HighShelf
            } else {
                BandShape::Bell
            };
            nodes.push(node);
            id
        });
        self.selected = Some(id);
        self.drag = Some(DragState::StrengthNode { id, last_y: y });
        self.active_preset = None;
    }

    pub(super) fn delete_selected(&mut self) {
        if let Some(id) = self.selected.take() {
            self.with_nodes_mut(|nodes| nodes.retain(|n| n.id != id));
            self.active_preset = None;
        }
    }

    pub(super) fn apply_preset(&mut self, cx: &mut EventContext, index: usize) {
        let Some(preset) = PRESETS.get(index) else {
            return;
        };
        let p = &self.params;
        pleasant_ui::param::set_normalized_once(
            cx,
            p.amount.as_ptr(),
            p.amount.preview_normalized(preset.amount_pct),
        );
        pleasant_ui::param::set_normalized_once(
            cx,
            p.drive.as_ptr(),
            p.drive.preview_normalized(preset.drive_pct),
        );
        pleasant_ui::param::set_normalized_once(
            cx,
            p.color.as_ptr(),
            p.color.preview_normalized(preset.color_pct),
        );
        pleasant_ui::param::set_normalized_once(
            cx,
            p.space.as_ptr(),
            p.space.preview_normalized(preset.space_pct),
        );
        pleasant_ui::param::set_normalized_once(
            cx,
            p.speed.as_ptr(),
            p.speed.preview_normalized(preset.speed_pct),
        );
        pleasant_ui::param::set_normalized_once(
            cx,
            p.tilt.as_ptr(),
            p.tilt.preview_normalized(preset.tilt_db),
        );
        pleasant_ui::param::set_normalized_once(
            cx,
            p.ceiling_db.as_ptr(),
            p.ceiling_db.preview_normalized(preset.ceiling_db),
        );
        pleasant_ui::param::set_normalized_once(
            cx,
            p.mix.as_ptr(),
            p.mix.preview_normalized(preset.mix_pct),
        );
        pleasant_ui::param::set_normalized_once(cx, p.quality.as_ptr(), preset.quality.as_norm());
        pleasant_ui::param::set_normalized_once(
            cx,
            p.auto_gain.as_ptr(),
            f32::from(preset.auto_gain),
        );
        pleasant_ui::param::set_normalized_once(cx, p.delta.as_ptr(), 0.0);
        self.with_nodes_mut(|nodes| {
            *nodes = preset.build_nodes();
        });
        self.selected = None;
        self.active_preset = Some(index);
        self.preset_menu_open = false;
    }
}
