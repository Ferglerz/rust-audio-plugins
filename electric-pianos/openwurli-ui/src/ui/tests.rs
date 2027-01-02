use super::*;

pub(super) fn view(model: PianoType, era: Era) -> PianoView {
    let mut p = OpenWurliUiParams {
        piano: EnumParam::new("Piano", model),
        ..Default::default()
    };
    p.stage.era = EnumParam::new("Era", era);
    let keyboard = Rc::new(PlayableKeyboard::new(p.keyboard.clone(), || {}));
    PianoView {
        slide: Slide::new(model),
        params: Arc::new(p),
        keyboard,
        strikes: Rc::default(),
        fonts: pleasant_ui::UiFonts::default(),
        hover: None,
        drag: None,
        eq_drag: None,
        eq_cache: Default::default(),
        era_open: false,
        piano_menu_open: false,
        regulation_open: false,
        rig_open: false,
    }
}

#[test]
fn studio_and_global_controls_stay_reachable_with_the_instrument() {
    let mut v = view(PianoType::Stage, Era::LateI);
    let hit = |v: &PianoView, (x, y, w, h): Rect| v.hit(x + w * 0.5, y + h * 0.5);
    assert!(
        THEME.0 > piano_menu::SELECTOR.0 + piano_menu::SELECTOR.2
            && THEME.1 == piano_menu::SELECTOR.1
    );
    assert_eq!(hit(&v, piano_menu::SELECTOR), Some(Target::PianoMenu));
    assert_eq!(hit(&v, EQ_OVERRIDE), Some(Target::EqOverride));
    assert_eq!(hit(&v, REPLAY), Some(Target::Replay));
    assert_eq!(hit(&v, MODEL_SWITCH), Some(Target::Peterson));
    assert_eq!(hit(&v, studio::POWER), Some(Target::StudioPower));
    assert_eq!(hit(&v, studio::LOCK), Some(Target::StudioLock));
    assert_eq!(hit(&v, studio::SELECTOR), Some(Target::StudioMenu));
    assert_eq!(hit(&v, studio::MENU), None);
    v.rig_open = true;
    let (x, y, w, h) = studio::MENU;
    for rig in Rig::ALL {
        let mid = (rig.to_index() as f32 + 0.5) / Rig::ALL.len() as f32;
        assert_eq!(
            v.hit(x + w / 2., y + 4. + (h - 8.) * mid),
            Some(Target::StudioRig(rig))
        );
    }
    v.rig_open = false;
    for out in [false, true] {
        let k = Knob::StudioTrim(v.studio_index(), out);
        assert_eq!(hit(&v, k.rect()), Some(Target::Dial(k)));
    }
    for touch in Touch::ALL {
        assert_eq!(hit(&v, touch_rect(touch)), Some(Target::Touch(touch)));
    }
    assert_eq!(hit(&v, KEYS), Some(Target::Keyboard));
    assert_eq!(hit(&v, Knob::Age.rect()), Some(Target::Dial(Knob::Age)));
    v.piano_menu_open = true;
    let mut seen = [false; Instrument::VIEW_COUNT];
    for (rect, _, model) in piano_menu::entries() {
        assert_eq!(hit(&v, rect), model.map(Target::PianoChoice));
        if let Some(m) = model {
            assert!(!seen[m.index()]);
            seen[m.index()] = true;
        }
    }
    assert!(seen.into_iter().all(|present| present));
}

#[test]
fn mk8_controls_use_vertical_knob_gestures_on_all_pages() {
    use mk8::{FxKnob, Part};
    let mut v = view(PianoType::Wurli, Era::LateI);
    let p = Arc::get_mut(&mut v.params).unwrap();
    p.select_model(Instrument::Mk8);
    p.mk8.fx.fitted = BoolParam::new("Factory FX Board", true);
    v.slide = Slide::new(Instrument::Mk8);
    for (page, part) in [
        (0, Part::Drive),
        (1, Part::Fx(FxKnob::Time)),
        (2, Part::Fx(FxKnob::DriveOut)),
    ] {
        v.params.mk8.fx.set_page(page);
        let (x, y, w, h) = part.rect();
        let target = v.hit(x + w / 2., y + h / 2.).unwrap();
        assert_eq!(target, Target::Mk8(part));
        assert_eq!(target.knob().unwrap().rect(), part.rect());
        assert_eq!(target.horizontal_slider_value(x), None);
    }
}

#[test]
fn pianet_pad_and_duo_help_follow_the_visible_action() {
    let mut v = view(PianoType::Wurli, Era::LateI);
    for r in [
        pianet_n::Model::N,
        pianet_n::Model::T,
        pianet_n::Model::C,
        pianet_n::Model::L,
    ] {
        let m = Instrument::Reed(r);
        Arc::get_mut(&mut v.params).unwrap().select_model(m);
        v.slide = Slide::new(m);
        for y in [139., 170., 176.] {
            assert_eq!(v.hit(420., y), Some(Target::HohnerKey));
        }
    }
    let p = Arc::get_mut(&mut v.params).unwrap();
    p.select_model(Instrument::Duo);
    p.sustain_mod.duo.enabled = BoolParam::new("Sustain Mod", true);
    let help = v.help(Some(Target::Duo(duo::Part::Foot)));
    assert!(help.contains("MIDI CC64 holds the Pianet pads"));
}

#[cfg(target_os = "macos")]
fn preview(
    gl: &mut pleasant_ui::preview::OffscreenGl,
    v: &PianoView,
    light: bool,
    path: std::path::PathBuf,
) {
    let (font, labels) = v.fonts.load(gl.canvas_mut());
    let appearance = if light {
        Appearance::Light
    } else {
        Appearance::Dark
    };
    gl.render_ppm(EDITOR_WIDTH as u32, HEIGHT as u32, path, |c| {
        let mut d = Draw::new_fitted(c, light, (0., 0., EDITOR_WIDTH, HEIGHT), SIZE, font).unwrap();
        d.with_readable_style(labels, |d| v.paint(d, appearance));
    });
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "offscreen Studio and instrument layout proofs"]
fn render_studio_previews() {
    let mut gl = pleasant_ui::preview::OffscreenGl::new();
    for (name, model, rig, enabled, lock, menu) in [
        (
            "mark-ii",
            Instrument::Piano(PianoType::Stage),
            Rig::Clean,
            true,
            false,
            false,
        ),
        ("duo", Instrument::Duo, Rig::Driven, false, false, false),
        (
            "wurli",
            Instrument::Piano(PianoType::Wurli),
            Rig::Clean,
            false,
            false,
            false,
        ),
        (
            "cp70b",
            Instrument::Piano(PianoType::Grand),
            Rig::Clean,
            false,
            false,
            false,
        ),
        (
            "console",
            Instrument::StereoVibe,
            Rig::Console,
            true,
            true,
            false,
        ),
        (
            "grand",
            Instrument::Piano(PianoType::Grand),
            Rig::Driven,
            true,
            true,
            false,
        ),
        (
            "menu",
            Instrument::Piano(PianoType::Wurli),
            Rig::Clean,
            true,
            false,
            true,
        ),
    ] {
        let mut v = view(PianoType::Stage, Era::MarkII);
        let p = Arc::get_mut(&mut v.params).unwrap();
        p.select_model(model);
        if let Instrument::Piano(piano) = model {
            p.piano = EnumParam::new("Piano", piano);
        }
        if name == "duo" {
            p.extended_notes = BoolParam::new("Extended Notes", true);
        }
        if name == "cp70b" {
            p.grand_model = EnumParam::new("Grand", GrandModel::Cp70B);
        }
        if name != "wurli" {
            p.age = crate::params::percent_param("Age", if enabled { 0.75 } else { 1. });
        }
        p.studio.locked = BoolParam::new("Locked", lock);
        let slot = p.studio.active(p.studio_slot(model));
        let setup = p.studio.test_setup_mut(slot);
        setup.enabled = BoolParam::new("Studio", enabled);
        setup.rig = EnumParam::new("Setup", rig);
        v.slide = Slide::new(model);
        v.rig_open = name == "mark-ii";
        v.piano_menu_open = menu;
        if !menu {
            v.params.keyboard.publish_with_pedal(|| {
                (
                    1 << 60,
                    if model == Instrument::Duo {
                        0
                    } else {
                        (1 << 52) | (1 << 55)
                    },
                )
            });
            v.keyboard.poll();
        }
        if lock {
            v.hover = Some((studio::LOCK.0 + 20., studio::LOCK.1 + 10.));
        }
        for light in [false, true] {
            let path = std::env::temp_dir().join(format!("ep-studio-{name}-{light}.ppm"));
            preview(&mut gl, &v, light, path);
        }
    }
}

#[test]
fn cp70b_diagram_and_model_buttons_follow_the_selected_grand() {
    let mut v = view(PianoType::Grand, Era::LateI);
    Arc::get_mut(&mut v.params).unwrap().grand_model =
        EnumParam::new("Grand Model", GrandModel::Cp70B);
    for model in [GrandModel::Cp80, GrandModel::Cp70B] {
        let (x, y, w, h) = grand_model_button(model);
        assert_eq!(
            v.hit(x + w / 2., y + h / 2.),
            Some(Target::GrandModel(model))
        );
    }
    assert!(matches!(v.hit(220., 285.), Some(Target::Eq(_))));
    for model in [GrandModel::Cp70B, GrandModel::Cp80] {
        Arc::get_mut(&mut v.params).unwrap().grand_model = EnumParam::new("Grand Model", model);
        for i in 0..3 {
            let (x, y, w, h) = brilliance(i);
            assert_eq!(
                v.hit(x + w / 2., y + h / 2.),
                (model == GrandModel::Cp80).then_some(Target::Brilliance(i))
            );
        }
    }
    assert_eq!(v.hit(554., 166.), Some(Target::String(StringPart::Piezo)));
}

#[test]
fn controls_and_era_dropdown_remain_reachable_in_short_hosts() {
    for model in PianoType::ALL {
        for era in [Era::Sparkletop, Era::LateI] {
            let mut v = view(model, era);
            for bounds in [(EDITOR_WIDTH, HEIGHT), (720., 340.), (360., 550.)] {
                let fit = EditorViewport::fit((0., 0., bounds.0, bounds.1), SIZE).unwrap();
                let check = |view: &PianoView, r: Rect, want: Target| {
                    assert!(
                        r.0 >= 0. && r.1 >= 0. && r.0 + r.2 <= EDITOR_WIDTH && r.1 + r.3 <= HEIGHT
                    );
                    let (x, y) = fit.to_local(
                        fit.x + (r.0 + r.2 * 0.5) * fit.scale,
                        fit.y + (r.1 + r.3 * 0.5) * fit.scale,
                    );
                    assert_eq!(view.hit(x, y), Some(want));
                };
                check(&v, piano_menu::SELECTOR, Target::PianoMenu);
                for &k in visible(model, era, false) {
                    check(&v, k.rect(), Target::Dial(k));
                }
                check(&v, Knob::Volume.rect(), Target::Dial(Knob::Volume));
                check(&v, EXTENDED, Target::Extended);
                check(&v, THEME, Target::Theme);
                check(&v, FULLSCREEN, Target::Fullscreen);
                check(&v, studio::POWER, Target::StudioPower);
                for out in [false, true] {
                    let k = Knob::StudioTrim(v.studio_index(), out);
                    check(&v, k.rect(), Target::Dial(k));
                }
                if model == PianoType::Stage {
                    check(&v, ERA, Target::Era);
                    v.era_open = true;
                    for i in 0..6 {
                        let row = (
                            ERA_MENU.0 + 4.,
                            ERA_MENU.1 + 4. + 26. * i as f32,
                            ERA_MENU.2 - 8.,
                            26.,
                        );
                        check(&v, row, Target::EraChoice(i));
                    }
                    v.era_open = false;
                }
                if model == PianoType::Wurli {
                    for ((x, y), k) in [
                        ((234., 185.), Knob::HammerHardness),
                        ((314., 156.), Knob::ReedDecay),
                        ((546., 151.), Knob::PickupHeight),
                    ] {
                        assert_eq!(v.hit(x, y), Some(Target::Reed(k)));
                    }
                }
            }
        }
    }
}

#[test]
fn output_switches_show_the_controls_for_the_selected_instrument() {
    let mut stage = view(PianoType::Stage, Era::LateI);
    assert_eq!(
        stage.hit(MODEL_SWITCH.0 + 24., 285.),
        Some(Target::Peterson)
    );
    Arc::get_mut(&mut stage.params).unwrap().stage.peterson =
        BoolParam::new("Peterson Suitcase", true);
    for k in [Knob::StageVolume, Knob::Cable] {
        let (x, y, w, h) = k.rect();
        assert_ne!(stage.hit(x + w / 2., y + h / 2.), Some(Target::Dial(k)));
    }
    for k in [Knob::PetersonVolume, Knob::VibratoSpeed, Knob::Intensity] {
        let (x, y, w, h) = k.rect();
        assert_eq!(stage.hit(x + w / 2., y + h / 2.), Some(Target::Dial(k)));
    }
    assert_ne!(
        view(PianoType::Stage, Era::Sparkletop).hit(MODEL_SWITCH.0 + 24., 285.),
        Some(Target::Peterson)
    );
    let mut grand = view(PianoType::Grand, Era::LateI);
    for model in [GrandModel::Cp80, GrandModel::Cp70B] {
        Arc::get_mut(&mut grand.params).unwrap().grand_model = EnumParam::new("Grand Model", model);
        assert_eq!(grand.hit(353., 285.), None);
    }
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "offscreen editor previews in the temporary directory"]
fn render_piano_previews() {
    let mut gl = pleasant_ui::preview::OffscreenGl::new();
    for (model, era, menu, peterson, grand) in [
        (PianoType::Wurli, Era::LateI, false, false, GrandModel::Cp80),
        (PianoType::Stage, Era::LateI, false, false, GrandModel::Cp80),
        (PianoType::Stage, Era::LateI, false, true, GrandModel::Cp80),
        (
            PianoType::Stage,
            Era::Sparkletop,
            true,
            false,
            GrandModel::Cp80,
        ),
        (PianoType::Grand, Era::LateI, false, false, GrandModel::Cp80),
        (
            PianoType::Grand,
            Era::LateI,
            false,
            false,
            GrandModel::Cp70B,
        ),
    ] {
        let mut v = view(model, era);
        v.era_open = menu;
        let params = Arc::get_mut(&mut v.params).unwrap();
        params.stage.peterson = BoolParam::new("Peterson Suitcase", peterson);
        params.grand_model = EnumParam::new("Grand Model", grand);
        for light in [false, true] {
            let path = std::env::temp_dir().join(format!(
                "electric-pianos-{model:?}-{era:?}{}{}-{light}.ppm",
                if peterson { "-peterson" } else { "" },
                if grand == GrandModel::Cp70B {
                    "-cp70b"
                } else {
                    ""
                }
            ));
            preview(&mut gl, &v, light, path);
        }
    }
}

#[test]
fn tab_slide_can_reverse_or_retarget_without_jump() {
    use std::time::Duration;
    let mut v = view(PianoType::Wurli, Era::LateI);
    let start = Instant::now();
    let half = Duration::from_secs_f32(pleasant_ui::page_slide::DURATION / 2.);
    let layers = |slide: &Slide| {
        slide
            .panels()
            .filter_map(|(page, x)| {
                if let Instrument::Piano(p) = page {
                    Some((p, x))
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
    };
    assert!(v.slide.select(PianoType::Grand, start));
    v.slide.tick(start + half);
    assert_eq!(
        layers(&v.slide),
        [(PianoType::Wurli, 0.), (PianoType::Grand, 0.5)]
    );
    assert_eq!(v.hit(51., 459.), Some(Target::Dial(Knob::Volume)));
    assert_eq!(v.hit(300., 540.), Some(Target::Keyboard));
    assert_eq!(
        v.hit(piano_menu::SELECTOR.0 + 20., 24.),
        Some(Target::PianoMenu)
    );
    assert_eq!(v.hit(350., 340.), None);
    assert_eq!(
        v.hit(studio::POWER.0 + 15., studio::POWER.1 + 15.),
        Some(Target::StudioPower)
    );
    assert!(v.slide.select(PianoType::Stage, start + half));
    v.slide.tick(start + half);
    assert_eq!(
        layers(&v.slide),
        [
            (PianoType::Wurli, 0.),
            (PianoType::Grand, 0.5),
            (PianoType::Stage, -1.)
        ]
    );
    v.slide.tick(start + 2 * half);
    let partial = layers(&v.slide);
    assert!(v.slide.select(PianoType::Wurli, start + 2 * half));
    assert_eq!(partial, layers(&v.slide));
    v.slide.tick(start + 4 * half);
    assert_eq!(layers(&v.slide), [(PianoType::Wurli, 0.)]);
    assert!(!v.slide.moving());
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "render actual tab animation frames to the temporary directory"]
fn render_tab_animation() {
    use std::time::Duration;
    let mut gl = pleasant_ui::preview::OffscreenGl::new();
    let mut v = view(PianoType::Wurli, Era::LateI);
    let dir = std::env::temp_dir().join("electric-pianos-tab-animation");
    std::fs::create_dir_all(&dir).unwrap();
    let start = Instant::now();
    for (leg, model) in [PianoType::Stage, PianoType::Grand, PianoType::Wurli]
        .into_iter()
        .enumerate()
    {
        Arc::get_mut(&mut v.params).unwrap().piano = EnumParam::new("Piano", model);
        let t = start + Duration::from_secs(leg as u64);
        v.slide.select(model, t);
        for frame in 0..=15 {
            v.slide
                .tick(t + Duration::from_secs_f64(frame as f64 / 60.));
            preview(
                &mut gl,
                &v,
                false,
                dir.join(format!("{leg}-{frame:02}.ppm")),
            );
        }
    }
}

#[test]
fn pickup_and_extended_controls_follow_each_keyboard() {
    for model in PianoType::ALL
        .into_iter()
        .map(Instrument::Piano)
        .chain(Instrument::extra_models())
    {
        let mut view = view(PianoType::Wurli, Era::LateI);
        let p = Arc::get_mut(&mut view.params).unwrap();
        p.select_model(model);
        if let Instrument::Piano(piano) = model {
            p.piano = EnumParam::new("Piano", piano);
        }
        p.extended_notes = BoolParam::new("Extended Notes", true);
        assert_eq!(p.key_range(), 0..=127);
        view.slide = Slide::new(model);
        assert_eq!(
            view.hit(EXTENDED.0 + 20., EXTENDED.1 + 12.),
            Some(Target::Extended)
        );
        assert_eq!(
            view.hit(regulation::BUTTON.0 + 30., regulation::BUTTON.1 + 16.),
            Some(Target::PickupMenu)
        );
        use crate::regulation::Adjustment::{Bridge, Gap, ReedGap};
        match model {
            Instrument::Vibanet => {
                assert_eq!(crate::regulation::adjustments(model), &[Gap, Bridge])
            }
            Instrument::Road => assert_eq!(
                crate::regulation::adjustments(model),
                &[Gap, Bridge, ReedGap]
            ),
            _ => {}
        }
        if model == Instrument::Piano(PianoType::Grand) {
            assert!(view.help(Some(Target::PickupMenu)).contains("bonded"));
            assert!(crate::regulation::adjustments(model).is_empty());
        } else {
            view.regulation_open = true;
            for &kind in crate::regulation::adjustments(model) {
                let (x, y, w, h) = regulation::row(model, kind);
                let target = Target::PickupSetting(model, kind);
                assert_eq!(view.hit(x + w / 2., y + h / 2.), Some(target));
                assert_eq!(target.knob().unwrap().rect(), (x, y, w, h));
                let field = target.knob().unwrap().param(&view.params);
                if kind == crate::regulation::Adjustment::PadReturn {
                    assert_eq!(field.value(), 1.);
                    assert!(field
                        .normalized_value_to_string(field.unmodulated_normalized_value(), true)
                        .contains('%'));
                } else {
                    assert_eq!(field.value(), 0.);
                }
            }
        }
    }
}

#[test]
fn hohner_selectors_and_action_targets_are_reachable() {
    let mut v = view(PianoType::Grand, Era::LateI);
    for page in Instrument::extra_models() {
        Arc::get_mut(&mut v.params).unwrap().select_model(page);
        v.slide = Slide::new(page);
        let key = if page == Instrument::Vv64 {
            use vv64::Part;
            for part in [Part::Volume, Part::Sustain] {
                let (x, y, w, h) = part.rect();
                assert_eq!(v.hit(x + w / 2., y + h / 2.), Some(Target::Vv64(part)));
            }
            (180., 155.)
        } else if page == Instrument::StereoVibe {
            use stereovibe::Part;
            for part in [
                Part::Volume,
                Part::Rate,
                Part::Depth,
                Part::Tremolo,
                Part::Half,
                Part::Input,
                Part::Sustain,
            ] {
                let (x, y, w, h) = part.rect();
                assert_eq!(
                    v.hit(x + w / 2., y + h / 2.),
                    Some(Target::StereoVibe(part))
                );
            }
            (180., 155.)
        } else if page == Instrument::Road {
            use road::Part;
            for part in [Part::Jack, Part::Board, Part::Pedal] {
                let (x, y, w, h) = part.rect();
                assert_eq!(v.hit(x + w / 2., y + h / 2.), Some(Target::Road(part)));
            }
            (180., 155.)
        } else if page == Instrument::Baldwin {
            use baldwin::Part;
            for part in [Part::Volume, Part::Soft, Part::Sustain] {
                let (x, y, w, h) = part.rect();
                assert_eq!(v.hit(x + w / 2., y + h / 2.), Some(Target::Baldwin(part)));
            }
            (180., 155.)
        } else if page == Instrument::Mk8 {
            use mk8::Part;
            for part in [
                Part::Volume,
                Part::Drive,
                Part::Envelope,
                Part::Resonance,
                Part::Rate,
                Part::Depth,
                Part::Enable,
                Part::Wave,
                Part::Sustain,
            ] {
                let (x, y, w, h) = part.rect();
                assert_eq!(v.hit(x + w / 2., y + h / 2.), Some(Target::Mk8(part)));
            }
            (180., 155.)
        } else if page == Instrument::Vibanet {
            use vibanet::Part;
            for part in [
                Part::Volume,
                Part::Sensitivity,
                Part::Mute,
                Part::Wah,
                Part::Pickup(2),
            ] {
                let (x, y, w, h) = part.rect();
                assert_eq!(v.hit(x + w / 2., y + h / 2.), Some(Target::Vibanet(part)));
            }
            (180., 155.)
        } else if page == Instrument::Valente {
            use valente::Part;
            for part in [Part::Volume, Part::Sustain] {
                let (x, y, w, h) = part.rect();
                assert_eq!(v.hit(x + w / 2., y + h / 2.), Some(Target::Valente(part)));
            }
            (180., 155.)
        } else if page == Instrument::Vivi {
            use vivi::Part;
            for part in [Part::Volume, Part::Expression, Part::Bass, Part::Sustain] {
                let (x, y, w, h) = part.rect();
                assert_eq!(v.hit(x + w / 2., y + h / 2.), Some(Target::Vivi(part)));
            }
            (180., 155.)
        } else if page == Instrument::Elepian {
            use elepian::Part;
            for part in [Part::Volume, Part::Alignment, Part::Sustain] {
                let (x, y, w, h) = part.rect();
                assert_eq!(v.hit(x + w / 2., y + h / 2.), Some(Target::Elepian(part)));
            }
            (180., 155.)
        } else if page == Instrument::Neo {
            (180., 150.)
        } else if let Instrument::Claviset(which) = page {
            use claviset::Part;
            let parts: Vec<_> = match which {
                pianet_n::claviset::Instrument::Claviset200 => (0..9)
                    .map(Part::Register)
                    .chain((0..4).map(Part::Modulation))
                    .chain([Part::FootSwell, Part::Power, Part::Sustain])
                    .collect(),
                pianet_n::claviset::Instrument::Pianotron => {
                    vec![Part::KneeSwell, Part::Depth, Part::Rate]
                }
            };
            for part in parts {
                let (x, y, w, h) = part.rect();
                assert_eq!(v.hit(x + w / 2., y + h / 2.), Some(Target::Claviset(part)));
            }
            (192., 140.)
        } else if page == Instrument::Electra {
            assert_eq!(v.hit(187., 128.), Some(Target::ElectraFork));
            assert_eq!(v.hit(510., 160.), Some(Target::ElectraPickup));
            assert_eq!(v.hit(120., 320.), Some(Target::ElectraSoft));
            assert_eq!(v.hit(120., 364.), Some(Target::ElectraSustain));
            (309., 200.)
        } else if matches!(page, Instrument::Clavinet(_)) {
            (522., 125.)
        } else {
            (420., 140.)
        };
        let target = if matches!(page, Instrument::Reed(m) if m.is_cembalet()) {
            assert_eq!(v.hit(435., 199.), Some(Target::CembaletPlectrum));
            assert_eq!(v.hit(490., 172.), Some(Target::CembaletElectrode));
            Target::CembaletDamper
        } else {
            Target::HohnerKey
        };
        assert_eq!(v.hit(key.0, key.1), Some(target));
        if page == Instrument::Storytone {
            for part in [
                storytone::Part::Optimum,
                storytone::Part::Manual,
                storytone::Part::Swell,
                storytone::Part::Soft,
                storytone::Part::Sustain,
            ] {
                let (x, y, w, h) = part.rect();
                assert_eq!(v.hit(x + w / 2., y + h / 2.), Some(Target::Storytone(part)));
                if let Some(knob) = part.level() {
                    assert_eq!(knob.rect(), part.rect());
                    assert!((part.slider_value(x + w / 2.) - 0.5).abs() < 1e-6);
                }
            }
        }
        if page == Instrument::Duo {
            assert_eq!(v.hit(490., 234.), Some(Target::Duo(duo::Part::Two)));
            assert_eq!(v.hit(635., 234.), Some(Target::Duo(duo::Part::Foot)));
            assert_eq!(v.hit(569., 371.), Some(Target::Duo(duo::Part::Tone(2))));
        }
        if let Instrument::Reed(m @ (pianet_n::Model::C | pianet_n::Model::L)) = page {
            assert_eq!(v.hit(100., 357.), Some(Target::EarlyLocalOut));
            assert_eq!(
                v.hit(478., 287.),
                if m == pianet_n::Model::C {
                    Some(Target::PianetVibrato)
                } else {
                    None
                }
            );
        }
        if page == Instrument::Clavinet(ClavinetModel::E7) {
            assert_eq!(v.hit(640., 371.), Some(Target::E7Power));
        }
        assert_eq!(
            v.hit(EXTENDED.0 + 30., EXTENDED.1 + 14.),
            Some(Target::Extended)
        );
        if matches!(page, Instrument::Clavinet(_)) {
            assert_eq!(v.hit(640., 350.), None);
            for (i, mode) in Pickup::ALL.into_iter().enumerate() {
                assert_eq!(
                    v.hit(390. + 84. * i as f32, 287.),
                    Some(Target::Pickup(mode))
                );
                assert_eq!(v.hit(390. + 84. * i as f32, 326.), Some(Target::ToneTab(i)));
            }
        }
    }
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "offscreen production editor previews"]
fn render_hohner_previews() {
    let mut gl = pleasant_ui::preview::OffscreenGl::new();
    for page in Instrument::extra_models() {
        let mut v = view(PianoType::Wurli, Era::LateI);
        Arc::get_mut(&mut v.params).unwrap().select_model(page);
        v.slide = Slide::new(page);
        let previews: &[(bool, bool, &str)] = if page == Instrument::Duo {
            &[
                (false, false, ""),
                (false, false, "-pickups"),
                (false, false, "-sustain"),
            ]
        } else if page == Instrument::Mk8 {
            &[
                (false, false, ""),
                (false, false, "-fx"),
                (false, false, "-alt"),
            ]
        } else if page == Instrument::Storytone {
            &[
                (false, false, ""),
                (false, true, "-light"),
                (true, false, "-menu"),
            ]
        } else if v.params.sustain_mod.for_model(page).is_some() {
            &[(false, false, ""), (false, false, "-sustain")]
        } else {
            &[(false, false, "")]
        };
        for &(menu, light, suffix) in previews {
            v.piano_menu_open = menu;
            v.regulation_open = suffix == "-pickups";
            if matches!(suffix, "-fx" | "-alt") {
                let fx = &mut Arc::get_mut(&mut v.params).unwrap().mk8.fx;
                fx.fitted = BoolParam::new("Factory FX Board", true);
                fx.set_page(if suffix == "-fx" { 1 } else { 2 });
            }
            if suffix == "-sustain" {
                let c = &mut Arc::get_mut(&mut v.params).unwrap().sustain_mod;
                for p in [&mut c.n, &mut c.c, &mut c.l, &mut c.t, &mut c.duo] {
                    p.enabled = BoolParam::new("Sustain Mod", true);
                    p.pedal = BoolParam::new("Sustain Pedal", true);
                }
                // Key is up while the pedal holds the pad above middle C.
                c.publish_catches(1u128 << 60);
            }
            let path = std::env::temp_dir().join(format!("electric-pianos-{page:?}{suffix}.ppm"));
            preview(&mut gl, &v, light, path);
        }
    }
}

#[test]
fn sustain_mod_buttons_follow_only_the_four_pads_and_duo() {
    let mut v = view(PianoType::Wurli, Era::LateI);
    for model in Instrument::extra_models() {
        use pianet_n::Model::{C, L, N, T};
        let enabled = matches!(model, Instrument::Duo | Instrument::Reed(C | L | N | T));
        let p = Arc::get_mut(&mut v.params).unwrap();
        p.select_model(model);
        let c = &mut p.sustain_mod;
        for which in [&mut c.c, &mut c.l, &mut c.n, &mut c.t, &mut c.duo] {
            which.enabled = BoolParam::new("Sustain Mod", false);
        }
        v.slide = Slide::new(model);
        let (s, pedal) = sustain_rects(model);
        let center = |(x, y, w, h): Rect| (x + w / 2., y + h / 2.);
        let (x, y) = center(s);
        assert_eq!(v.hit(x, y) == Some(Target::SustainMod), enabled);
        let (x, y) = center(pedal);
        assert_ne!(v.hit(x, y), Some(Target::ModPedal));
        if enabled {
            let c = &mut Arc::get_mut(&mut v.params).unwrap().sustain_mod;
            for which in [&mut c.c, &mut c.l, &mut c.n, &mut c.t, &mut c.duo] {
                which.enabled = BoolParam::new("Sustain Mod", true);
            }
            assert_eq!(v.hit(x, y), Some(Target::ModPedal));
        }
    }
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "offscreen editor previews with non-neutral EQ"]
fn render_eq_previews() {
    use crate::params::percent_param;
    let mut gl = pleasant_ui::preview::OffscreenGl::new();
    for (name, instrument) in [
        ("MK8", Instrument::Mk8),
        ("CP80", Instrument::Piano(PianoType::Grand)),
        ("Peterson", Instrument::Piano(PianoType::Stage)),
        ("Vibanet", Instrument::Vibanet),
        ("StereoVibe", Instrument::StereoVibe),
        ("D6", Instrument::Clavinet(ClavinetModel::D6)),
        ("E7", Instrument::Clavinet(ClavinetModel::E7)),
        (
            "Claviset",
            Instrument::Claviset(pianet_n::claviset::Instrument::Claviset200),
        ),
        ("Duo", Instrument::Duo),
        ("VV64", Instrument::Vv64),
    ] {
        let mut v = view(
            if let Instrument::Piano(m) = instrument {
                m
            } else {
                PianoType::Wurli
            },
            Era::LateI,
        );
        let p = Arc::get_mut(&mut v.params).unwrap();
        p.select_model(instrument);
        let gain = |n| {
            FloatParam::new(
                "Gain",
                n,
                FloatRange::Linear {
                    min: -15.,
                    max: 15.,
                },
            )
        };
        p.eq.enabled = BoolParam::new("EQ Frequency Override", name != "E7");
        p.eq.mk8.bands[1].hz = FloatParam::new("High", 5500., p.eq.mk8.bands[1].hz.range());
        p.d6.medium = BoolParam::new("Medium", false);
        p.duo.treble = BoolParam::new("Treble", false);
        p.claviset.register = EnumParam::new("Register", crate::claviset::ToneTab::ALL[8]);
        p.mk8.low = gain(7.);
        p.mk8.mid = gain(-9.);
        p.mk8.high = gain(5.);
        p.grand.bass = percent_param("Bass", 0.74);
        p.grand.middle = percent_param("Middle", 0.25);
        p.grand.treble = percent_param("Treble", 0.75);
        p.stage.peterson = BoolParam::new("Peterson", true);
        p.stage.peterson_bass = percent_param("Bass", 0.86);
        p.stage.peterson_treble = percent_param("Treble", 0.23);
        let step = |n| IntParam::new("Step", n, IntRange::Linear { min: -2, max: 2 });
        p.vibanet.low = step(-2);
        p.vibanet.mid = step(1);
        p.vibanet.high = step(-1);
        p.stereovibe.bass = percent_param("Bass", 0.8);
        p.stereovibe.treble = percent_param("Treble", 0.2);
        p.vv64.bass = percent_param("Bass", 0.2);
        p.vv64.treble = percent_param("Treble", 0.3);
        v.slide = Slide::new(instrument);
        for light in [false, true] {
            let path = std::env::temp_dir().join(format!("electric-pianos-eq-{name}-{light}.ppm"));
            preview(&mut gl, &v, light, path);
        }
    }
}
