use super::*;

pub(super) fn create(params: Arc<FlatteryParams>, shared: Arc<Shared>) -> Option<Box<dyn Editor>> {
    create_vizia_editor(
        params.editor_state.clone(),
        ViziaTheming::Custom,
        move |cx, _| {
            FlatteryView::new(params.clone(), shared.clone())
                .build(cx, |cx| {
                    start_frame_timer(cx, FRAME_INTERVAL, |cx| {
                        if cx.get_view::<FlatteryView>().is_some_and(|view| {
                            let revision = view.shared.display_revision.current();
                            view.drawn.replace(revision) != revision
                                || view.watch.changed()
                                || view.drag.is_some()
                                || view.edit.is_some()
                                || view.preset_menu_open
                        }) {
                            cx.needs_redraw();
                        }
                    });
                })
                .width(Stretch(1.0))
                .height(Stretch(1.0));
        },
    )
}

impl FlatteryView {
    pub(super) fn new(params: Arc<FlatteryParams>, shared: Arc<Shared>) -> Self {
        Self {
            watch: pleasant_ui::param::ParameterWatch::new(params.clone()),
            drawn: Cell::default(),
            params,
            shared,
            layout: GraphLayout::default(),
            fonts: UiFonts::default(),
            bold_font: Cell::new(None),
            display: RefCell::new(probe::DisplayFrame::default()),
            drag: None,
            responses: RefCell::default(),
            selected: None,
            last_graph_press: None,
            hover: None,
            edit: None,
            value_press: None,
            preset_menu_open: false,
            active_preset: Some(0),
        }
    }
}
