use super::super::*;
use super::support::*;
use nih_plug_vizia::vizia::backend::BackendContext;

#[test]
fn voice_leading_display_cycles_mode_and_modulation_is_one_column() {
    use crate::engine::routing::{ARP_MOD_SOURCES, ARP_POSITION_SOURCE, PERF_MOD_SOURCES};
    let mut view = view(1, false);
    assert!(PIANO_LEADING.1 + PIANO_LEADING.3 + 2.0 < PIANO_SPLITS.1);
    assert!(PIANO_SPLITS.1 + PIANO_SPLITS.3 < PIANO_KEYS.1);
    let (mut cx, target, changes) = context();
    let leading = view.voice_leading_rect();
    click(&mut view, &mut cx, target, leading);
    assert_eq!(
        changes.borrow().last().copied(),
        Some((
            view.params.voice_leading.as_ptr(),
            view.params
                .voice_leading
                .preview_normalized((view.params.voice_leading.value() + 1) % 3)
        ))
    );
    let cards = (0..ARP_MOD_SOURCES.start)
        .chain([ARP_POSITION_SOURCE])
        .chain(ARP_MOD_SOURCES)
        .chain(PERF_MOD_SOURCES);
    let mut previous_bottom = MOD_SURFACE.1;
    for source in cards {
        let r = meter_rect(source);
        assert_eq!(r.0, meter_rect(0).0);
        assert!(r.1 + r.3 < MOD_SURFACE.1 + MOD_SURFACE.3);
        assert!(r.1 > previous_bottom);
        previous_bottom = r.1 + r.3;
    }
}
#[test]
fn clicking_x_opens_the_default_connection_without_changing_parameters() {
    let mut view = view(2, false);
    let (mut cx, target, changes) = context();
    click(&mut view, &mut cx, target, meter_rect(7));
    assert_eq!(view.panel, Some(Panel::Routes));
    assert_eq!(view.route_slot, 0);
    assert!(changes.borrow().is_empty());
    assert_eq!(view.params.routes[0].source.value(), 8);
}
#[test]
fn self_modulation_is_rejected_by_drag_and_both_route_menus() {
    let mut view = view(2, false);
    let r = meter_rect(7);
    let (mut cx, target, changes) = context();
    view.finish_route_drag(
        &mut EventContext::new_with_current(&mut cx, target),
        7,
        r.0 + 20.0,
        r.1 + 10.0,
    );
    BackendContext::new_with_event_manager(&mut cx).process_events();
    assert!(changes.borrow().is_empty());
    assert!(view.status.contains("cannot modulate"));
    let index = crate::engine::routing::available_targets()
        .position(|(_, t)| t.id == "x_reverse")
        .unwrap();
    assert!(!view.route_menu_allowed(Menu::RouteTarget, index));
    view.select_menu(
        &mut EventContext::new_with_current(&mut cx, target),
        Menu::RouteTarget,
        index,
    );
    BackendContext::new_with_event_manager(&mut cx).process_events();
    assert!(changes.borrow().is_empty());
    Arc::get_mut(&mut view.params).unwrap().routes[0].target = IntParam::new(
        "Destination",
        crate::engine::routing::TARGETS
            .iter()
            .position(|t| t.id == "x_reverse")
            .unwrap() as i32,
        IntRange::Linear {
            min: 0,
            max: (crate::engine::routing::TARGETS.len() - 1) as i32,
        },
    );
    assert!(!view.route_menu_allowed(Menu::RouteSource, 8));
    view.select_menu(
        &mut EventContext::new_with_current(&mut cx, target),
        Menu::RouteSource,
        8,
    );
    BackendContext::new_with_event_manager(&mut cx).process_events();
    assert!(changes.borrow().is_empty());
}
#[test]
fn tempo_targets_fit_the_tracker_header() {
    let controls = [METER_NUM, METER_DEN, TEMPO_SYNC, TEMPO_CONTROL, DAW_ALIGNMENT];
    for pair in controls.windows(2) {
        assert!(pair[0].0 + pair[0].2 + 8.0 <= pair[1].0);
        assert_eq!(pair[0].1 + pair[0].3 * 0.5, pair[1].1 + pair[1].3 * 0.5);
    }
    for r in controls {
        assert!(r.0 >= tracker::transport_rect().0 + tracker::transport_rect().2);
        assert!(r.0 + r.2 <= TRACKER_SURFACE.0 + TRACKER_SURFACE.2);
        assert!(r.1 >= TRACKER_SURFACE.1 && r.1 + r.3 <= TRACKER_SURFACE.1 + MODULE_HEADER_H);
    }
    let tabs = [midi_fx::PROGRAMMING_TAB, midi_fx::PERFORMANCE_TAB, midi_fx::FX_TAB];
    for r in tabs { assert_eq!((r.1, r.3), (0.0, HEADER_H)); }
    assert_eq!((tabs[0].0 + tabs[2].0 + tabs[2].2) * 0.5, W * 0.5);
}

#[test]
fn chord_readout_tracks_slash_bass_inversions_transpose_and_sustain() {
    let mut view = view(0, false);
    let mut engine = crate::engine::Engine::default();
    let config = crate::engine::Config {
        bass_split: 36,
        ..Default::default()
    };
    assert_eq!(view.chord_readout(), "—");
    engine.configure(config, &mut |_| {});
    engine.midi_note(true, 0, 60, 0.8, &mut |_| {});
    view.snapshot = engine.snapshot();
    assert_eq!(view.chord_readout(), "C");

    engine.configure(
        crate::engine::Config {
            inversion: 1,
            ..config
        },
        &mut |_| {},
    );
    view.snapshot = engine.snapshot();
    assert_eq!(view.chord_readout(), "C/E");

    engine.midi_note(true, 0, 31, 0.8, &mut |_| {});
    engine.control(0, 64, 1.0, &mut |_| {});
    engine.midi_note(false, 0, 31, 0.0, &mut |_| {});
    view.snapshot = engine.snapshot();
    assert_eq!(view.snapshot.bass_note, Some(31));
    assert_eq!(view.chord_readout(), "C/G");
    engine.control(0, 64, 0.0, &mut |_| {});
    view.snapshot = engine.snapshot();
    assert_eq!(view.snapshot.bass_note, None);
    assert_eq!(view.chord_readout(), "C/E");

    engine.midi_note(true, 0, 24, 0.8, &mut |_| {});
    view.snapshot = engine.snapshot();
    assert_eq!(view.chord_readout(), "C");
    engine.midi_note(false, 0, 24, 0.0, &mut |_| {});
    engine.configure(
        crate::engine::Config {
            inversion: 1,
            transpose: 2,
            ..config
        },
        &mut |_| {},
    );
    view.snapshot = engine.snapshot();
    assert_eq!(view.chord_readout(), "D/F#");
}
#[test]
fn keyboard_settings_share_one_body_row_and_mpe_hides_bend_controls() {
    for mpe in [false, true] {
        let view = view(1, mpe);
        let controls = view.keyboard_controls();
        assert!(!controls
            .iter()
            .any(|(c, _)| matches!(c.id, "bend_range" | "master_range")));
        for (c, r) in controls {
            if !matches!(c.id, "bass_channel" | "output_channel" | "upper_channel") {
                assert_eq!(r.1, ALWAYS_BASS.1);
            }
        }
        for r in [
            ALWAYS_BASS,
            affect_chords_rect(mpe),
            melody_split_rect(mpe),
            inversion_control_rect(mpe, 0),
            output_protocol_rect(mpe, 0),
        ] {
            assert_eq!(r.1, ALWAYS_BASS.1);
        }
    }
}
#[test]
fn selection_button_cycles_all_three_modes_and_preserves_saved_flags() {
    for selected in 0..3 {
        let mut view = view(2, false);
        view.params = Arc::new(ChordboardParams {
            root_on_select: BoolParam::new("Root", selected == 1),
            always_chord: BoolParam::new("Chord", selected == 2),
            ..ChordboardParams::default()
        });
        assert_eq!(view.selection_mode(), selected);
        let (mut cx, target, changes) = context();
        click(&mut view, &mut cx, target, ROOT_ON_SELECT);
        let next = (selected + 1) % 3;
        for (ptr, enabled) in [
            (view.params.root_on_select.as_ptr(), next == 1),
            (view.params.always_chord.as_ptr(), next == 2),
        ] {
            assert!(changes.borrow().contains(&(ptr, enabled as u8 as f32)));
        }
    }
}
#[test]
fn scale_layout_pointer_and_typing_resolve_the_same_notes_without_overlapping_tiles() {
    for layout in 1..=2 {
        for scale in 0..8 {
            let mut view = view(2, false);
            view.params = Arc::new(ChordboardParams {
                scale_layout: IntParam::new("Layout", layout, IntRange::Linear { min: 0, max: 2 }),
                scale: IntParam::new("Scale", scale, IntRange::Linear { min: 0, max: 7 }),
                key: IntParam::new("Key", 1, IntRange::Linear { min: 0, max: 11 }),
                key_spelling: IntParam::new("Spelling", 2, IntRange::Linear { min: 0, max: 2 }),
                ..ChordboardParams::default()
            });
            let (mut cx, target, _) = context();
            for i in 0..KEY_COUNT {
                let Some(chord) = view.keyboard_chord(i) else {
                    view.play_key(i);
                    assert!(view.bridge.commands.pop().is_none());
                    continue;
                };
                let r = view.keyboard_key_rect(i);
                assert!(r.0 >= CHORDS_SURFACE.0 && r.0 + r.2 < CHORDS_SURFACE.0 + CHORDS_SURFACE.2);
                for j in i + 1..KEY_COUNT {
                    let other = view.keyboard_key_rect(j);
                    assert!(
                        other.2 == 0.0
                            || r.1 != other.1
                            || r.0 + r.2 <= other.0
                            || other.0 + other.2 <= r.0,
                        "overlapping keys {i} and {j}, layout {layout}, scale {scale}"
                    );
                }
                click(&mut view, &mut cx, target, r);
                let pointer: Vec<_> = std::iter::from_fn(|| view.bridge.commands.pop()).collect();
                assert!(pointer.iter().any(|c| matches!(c, Command::KeyDown(_, note, quality) if *note == 48 + chord.root && *quality == chord.quality)));
                view.play_key(i);
                assert!(
                    matches!(view.bridge.commands.pop(), Some(Command::KeyDown(_, note, quality)) if note == 48 + chord.root && quality == chord.quality)
                );
            }
        }
    }
}
#[test]
fn compact_layout_preserves_keyboard_velocity_heights_and_memory_gap() {
    assert!(PIANO_LEADING.1 - PIANO_SURFACE.1 <= 28.0);
    assert_eq!(PIANO_KEYS.3, 60.0);
    assert_eq!(PERF_SURFACE.3, CHORDS_SURFACE.3);
    let tile = key_rect(KEY_COLUMNS * 2);
    assert_eq!(memory_rect(0).1 - tile.1 - tile.3, 10.0);
    assert!(tile.3 / tile.2 < 1.3);
    assert_eq!(PIANO_SURFACE.2, EDITOR_W - 32.0);
    assert_eq!(PIANO_SURFACE.0 + PIANO_SURFACE.2, MOD_SURFACE.0 + MOD_SURFACE.2);
    assert_eq!(MOD_SURFACE.1 + MOD_SURFACE.3, ARP_SURFACE.1 + ARP_SURFACE.3);
    assert_eq!(PIANO_KEYS.0 + PIANO_KEYS.2, W - 32.0);
    let first = key_rect(0);
    let last = memory_rect(MEMORY_COUNT - 1);
    let body_top = CHORDS_SURFACE.1 + MODULE_HEADER_H;
    let body_bottom = CHORDS_SURFACE.1 + CHORDS_SURFACE.3;
    assert_eq!(first.1 - body_top, body_bottom - last.1 - last.3);
    for r in (0..KEY_COUNT)
        .map(key_rect)
        .chain((0..MEMORY_COUNT).map(memory_rect))
    {
        assert_eq!((r.2, r.3), (TILE_WIDTH, TILE_HEIGHT));
        assert!(r.0 >= CHORDS_SURFACE.0 + 16.0);
        assert!(r.0 + r.2 <= CHORDS_SURFACE.0 + CHORDS_SURFACE.2 - 16.0);
    }
    let readout = chord_readout_rect();
    assert!(readout.1 + readout.3 < HEADER_H);
    assert!(readout.0 + readout.2 < METER_NUM.0);
}
#[test]
fn all_layouts_keep_the_physical_keyboard_stagger() {
    for layout in 0..=2 {
        let mut view = view(1, false);
        view.params = Arc::new(ChordboardParams {
            scale_layout: IntParam::new("Layout", layout, IntRange::Linear { min: 0, max: 2 }),
            ..ChordboardParams::default()
        });
        for i in 0..KEY_COUNT {
            if view.keyboard_chord(i).is_some() {
                assert_eq!(view.keyboard_key_rect(i), key_rect(i));
            }
        }
    }
    assert_eq!(key_rect(KEY_COLUMNS).0 - key_rect(0).0, KEY_PITCH * 0.25);
    assert_eq!(
        key_rect(KEY_COLUMNS * 2).0 - key_rect(0).0,
        KEY_PITCH * 0.75
    );
}
#[test]
fn split_learning_buttons_swap_crossed_boundaries_and_cancel() {
    for (target_kind, key, expected) in [(5, 80, (60, 80)), (6, 20, (12, 20)), (5, 60, (60, 61))] {
        let mut view = view(2, false);
        let (mut cx, target, changes) = context();
        let r = if target_kind == 5 {
            keyboard_control_rect("bass_split", false)
        } else {
            melody_split_rect(false)
        };
        click(&mut view, &mut cx, target, r);
        assert_eq!(view.learning(), target_kind);
        click(&mut view, &mut cx, target, r);
        assert_eq!(view.learning(), 0);
        click(&mut view, &mut cx, target, r);
        let key_rect = piano_key_rect(key);
        click(
            &mut view,
            &mut cx,
            target,
            (key_rect.0, key_rect.1 + key_rect.3 - 4.0, key_rect.2, 2.0),
        );
        assert_eq!(view.learning(), 0);
        for (param, value) in [
            (&view.params.bass_split, expected.0),
            (&view.params.split_note, expected.1),
        ] {
            if param.value() != value {
                assert!(changes
                    .borrow()
                    .contains(&(param.as_ptr(), param.preview_normalized(value))));
            }
        }
    }
}
#[test]
fn expanded_manual_field_preserves_all_four_insets() {
    let insets = |pad: Rect, field: Rect| {
        (
            field.0 - pad.0,
            field.1 - pad.1,
            pad.0 + pad.2 - field.0 - field.2,
            pad.1 + pad.3 - field.1 - field.3,
        )
    };
    for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
        assert_eq!(
            insets(pad_rect(t), play_pad_rect(t)),
            (50.0, 50.0, 20.5, 72.0)
        );
    }
}
#[test]
fn bass_bypass_and_inline_controls_share_the_header() {
    let mut view = view(2, false);
    let (mut cx, target, changes) = context();
    click(&mut view, &mut cx, target, BASS_BYPASS);
    assert!(changes
        .borrow()
        .contains(&(view.params.bass_enabled.as_ptr(), 0.0)));
    for r in [
        ALWAYS_BASS,
        SPLIT_NOTE,
        AFFECT_CHORDS,
        keyboard_control_rect("bass_split", false),
    ] {
        assert_eq!(r.1 + r.3 * 0.5, module_header_mid(BASS_CONTAINER.1));
    }
}
#[test]
fn split_drag_repairs_extreme_loaded_boundaries() {
    let mut view = view(2, false);
    view.params = Arc::new(ChordboardParams {
        bass_split: IntParam::new("Bass", 127, IntRange::Linear { min: -1, max: 127 }),
        split_note: IntParam::new("Melody", 0, IntRange::Linear { min: 0, max: 127 }),
        ..ChordboardParams::default()
    });
    let (mut cx, target, changes) = context();
    view.move_bass_split(
        &mut EventContext::new_with_current(&mut cx, target),
        piano_note_x(127),
        PIANO_SPLITS.1,
    );
    BackendContext::new_with_event_manager(&mut cx).process_events();
    assert!(changes.borrow().contains(&(
        view.params.split_note.as_ptr(),
        view.params.split_note.preview_normalized(1)
    )));
    assert!(changes.borrow().contains(&(
        view.params.bass_split.as_ptr(),
        view.params.bass_split.preview_normalized(0)
    )));
    changes.borrow_mut().clear();
    view.move_split(
        &mut EventContext::new_with_current(&mut cx, target),
        piano_note_x(0),
        PIANO_SPLITS.1,
    );
    BackendContext::new_with_event_manager(&mut cx).process_events();
    assert!(changes.borrow().contains(&(
        view.params.bass_split.as_ptr(),
        view.params.bass_split.preview_normalized(126)
    )));
    assert!(changes
        .borrow()
        .contains(&(view.params.split_note.as_ptr(), 1.0)));
}
#[test]
fn module_header_controls_fit_inline_without_overlap() {
    let chords = vec![Menu::Key.trigger_rect(), ORDER, ROOT_ON_SELECT];
    for (module, title_width, controls) in [(CHORDS_SURFACE, 78.0, chords)] {
        let mut right = module.0 + title_width;
        for r in controls {
            assert!(r.0 >= right + 2.0, "header overlap: {r:?}");
            assert_eq!(r.1 + r.3 * 0.5, module_header_mid(module.1));
            right = r.0 + r.2;
            assert!(right <= module.0 + module.2 - 10.0);
        }
    }
    assert!(key_rect(0).1 >= CHORDS_SURFACE.1 + MODULE_HEADER_H);
    assert!(TEMPO_SYNC.1 + TEMPO_SYNC.3 <= TRACKER_SURFACE.1 + MODULE_HEADER_H);
    assert!(TEMPO_CONTROL.0 >= TEMPO_SYNC.0 + TEMPO_SYNC.2 + 8.0);
    assert!(TEMPO_CONTROL.0 + TEMPO_CONTROL.2 < APPEARANCE.0);
}
#[test]
fn strum_bypass_header_toggles_in_collapsed_and_expanded_views() {
    for expanded in [false, true] {
        let mut view = view(2, false);
        if expanded {
            view.expand_progress = 1.0;
            view.expand_target = 1.0;
        }
        let (mut cx, target, changes) = context();
        let rect = strum_bypass_rect(view.expand_t());
        click(&mut view, &mut cx, target, rect);
        assert_eq!(
            &*changes.borrow(),
            &[(view.params.strum_enabled.as_ptr(), 0.0)]
        );
    }
    let mut view = view(1, false);
    assert!(
        view.params.strum_enabled.value(),
        "Strumfield must start enabled"
    );
    let (mut cx, target, changes) = context();
    click(&mut view, &mut cx, target, STRUM_BYPASS);
    assert_eq!(
        &*changes.borrow(),
        &[(view.params.strum_enabled.as_ptr(), 0.0)]
    );
}
#[test]
fn strum_header_controls_remain_adjacent_through_expansion() {
    for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let surface = perf_surface_rect(t);
        let zoom = expand_rect(t);
        let latch = strum_latch_rect(t);
        assert_eq!(surface.0 + surface.2 - zoom.0 - zoom.2, 16.0);
        assert_eq!(zoom.1 + zoom.3 * 0.5, module_header_mid(surface.1));
        assert_eq!(zoom.3, latch.3);
        assert_eq!(zoom.0 - latch.0 - latch.2, 8.0);
        assert_eq!(zoom.1 + zoom.3 * 0.5, latch.1 + latch.3 * 0.5);
    }
    assert_eq!(initial_editor_size(), (EDITOR_W as u32, H as u32));
}

#[test]
fn bound_labels_flip_without_colliding_with_handles_or_each_other() {
    let overlaps =
        |a: Rect, b: Rect| a.0 < b.0 + b.2 && a.0 + a.2 > b.0 && a.1 < b.1 + b.3 && a.1 + a.3 > b.1;
    for expand in [0.0, 0.5, 1.0] {
        let field = play_pad_rect(expand);
        let pad = pad_rect(expand);
        for x in [(0.0, 1.0), (0.0, 0.25), (0.75, 1.0), (0.375, 0.625)] {
            for y in [(0.0, 1.0), (0.0, 0.01), (0.99, 1.0), (0.495, 0.505)] {
                let labels = strum_bound_labels(pad, field, x, y);
                let handles =
                    [(false, x.0), (false, x.1), (true, y.0), (true, y.1)].map(|(axis, value)| {
                        let (x, y, pointer) = strum_bound_anchor_in(field, axis, value);
                        pleasant_ui::handles::tag_body_rect(x, y, pointer)
                    });
                for (i, r) in labels.iter().copied().enumerate() {
                    assert!(r.0 >= pad.0 && r.0 + r.2 <= pad.0 + pad.2);
                    assert!(r.1 >= pad.1 && r.1 + r.3 <= pad.1 + pad.3);
                    assert!(
                        handles.iter().all(|&h| !overlaps(r, h)),
                        "label {i} overlaps a handle: {x:?}, {y:?}"
                    );
                    assert!(
                        labels[..i].iter().all(|&other| !overlaps(r, other)),
                        "labels overlap: {x:?}, {y:?}"
                    );
                }
            }
        }
        let labels = strum_bound_labels(pad, field, (0.0, 1.0), (0.0, 1.0));
        for (i, value) in [0.0, 1.0].into_iter().enumerate() {
            let (x, y, pointer) = strum_bound_anchor_in(field, false, value);
            let body = pleasant_ui::handles::tag_body_rect(x, y, pointer);
            assert_eq!(labels[i].1 + labels[i].3 * 0.5, body.1 + body.3 * 0.5);
            if i == 0 {
                assert!(labels[i].0 > body.0 + body.2, "X min sits to the right");
            } else {
                assert!(labels[i].0 + labels[i].2 < body.0, "X max sits to the left");
            }
        }
    }
}

#[test]
fn modulator_cards_fill_the_module_and_appearance_aligns_with_its_edge() {
    let first = meter_rect(0);
    let last = meter_rect(crate::engine::routing::SOURCE_COUNT - 1);
    assert_eq!(first.1, MOD_SURFACE.1 + MODULE_HEADER_H + 12.0);
    assert!((last.1 + last.3 - (MOD_SURFACE.1 + MOD_SURFACE.3 - 12.0)).abs() < 0.001);
    assert!(
        first.3 > 40.0,
        "cards need breathing room above their meters"
    );
    assert!(APPEARANCE.0 + APPEARANCE.2 < FULLSCREEN.0);
    assert_eq!(FULLSCREEN.0 + FULLSCREEN.2, MOD_SURFACE.0 + MOD_SURFACE.2);
}

#[test]
fn arp_editor_bypass_is_local_to_each_program() {
    let mut view = view(3, false);
    let (mut cx, target, changes) = context();
    click(&mut view, &mut cx, target, arp_power_rect());
    assert!(view.params.arpeggiator.snapshot().performance.enabled);
    assert!(view.params.arpeggiator.snapshot().rows[0].enabled);
    click(&mut view, &mut cx, target, midi_fx::PROGRAMMING_TAB);
    click(&mut view, &mut cx, target, arp_power_rect());
    assert!(!view.params.arpeggiator.snapshot().rows[0].enabled);
    assert!(view.params.arpeggiator.snapshot().performance.enabled);
    assert!(changes.borrow().is_empty());
}

#[test]
fn global_footer_fits_short_host_windows_and_hit_testing_uses_the_same_scale() {
    for (width, height) in [
        (EDITOR_W, H),
        (EDITOR_W, H - 200.0),
        (EDITOR_W * 0.6, H),
        (EDITOR_W * 1.4, H * 0.7),
    ] {
        let scale = editor_scale(width, height);
        assert!(EDITOR_W * scale <= width + 0.001);
        assert!(H * scale <= height + 0.001);
        let r = globals::global_rect("gate_scale");
        let x = r.0 + r.2 * 0.5;
        let y = r.1 + r.3 * 0.5;
        let local = pleasant_ui::local_xy(
            0.0,
            0.0,
            scale * EDITOR_W,
            EDITOR_W,
            (x + CONTENT_X) * scale,
            y * scale,
        )
        .unwrap();
        assert!((local.0 - CONTENT_X - x).abs() < 0.001 && (local.1 - y).abs() < 0.001);
        assert!((PIANO_SURFACE.1 + PIANO_SURFACE.3) * scale < height);
    }
}

#[test]
fn glissando_direction_opens_without_hidden_transpose_action() {
    let mut view = view(2, false);
    let (mut cx, target, changes) = context();
    click(&mut view, &mut cx, target, GLISS_DIRECTION);
    assert_eq!(view.menu, Some(Menu::GlissDirection));
    assert!(changes.borrow().is_empty());
}

#[test]
fn chord_readout_follows_complexity_without_changing_saved_recipe() {
    let mut view = view(0, false);
    let mut engine = crate::engine::Engine::default();
    let config = crate::engine::Config::default();
    engine.configure(config, &mut |_| {});
    engine.midi_note(true, 0, 60, 0.8, &mut |_| {});
    let saved = engine.snapshot().captured;
    for (complexity, expected) in [(0, "C"), (1, "C"), (2, "Cmaj7"), (3, "Cmaj9"),
        (4, "Cmaj9(add11)"), (5, "Cmaj9(add11,add13)"), (1, "C"), (0, "C")] {
        engine.configure(crate::engine::Config { complexity, ..config }, &mut |_| {});
        view.snapshot = engine.snapshot();
        assert_eq!(view.chord_readout(), expected);
        assert_eq!(view.snapshot.captured, saved);
    }
    engine.configure(crate::engine::Config { complexity: 3, inversion: 1, transpose: 2, ..config }, &mut |_| {});
    view.snapshot = engine.snapshot();
    assert_eq!(view.chord_readout(), "Dmaj9/F#");
}
