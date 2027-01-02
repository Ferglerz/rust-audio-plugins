//! Native stills for design review. Only linked into the macOS preview test.
use super::super::*;
use super::{solo, GalaxyRenderInput, RecordVisual};
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::ui) enum View {
    Current,
    Orbit,
    Halo,
    Cue,
    Morph,
    Solo(usize, u8),
    Design,
    Motion,
    Record,
    Browser,
    Galaxy,
    Clear,
}

impl View {
    pub(in crate::ui) fn is_mockup(self) -> bool {
        self != Self::Current
    }
}

// Freeze the sky as well as the instrument for accurate A/B comparisons.
pub(in crate::ui) fn freeze(mut input: GalaxyRenderInput<'_>) -> GalaxyRenderInput<'_> {
    if let Some(view) = input.study {
        input.time = SKY_TIME;
        if view == View::Record {
            input.record_state = Some(RecordVisual::Recording(1.7));
        }
    }
    input
}

pub(in crate::ui) fn render(mut ui: Surface, dir: &std::path::Path) {
    use self::View::*;
    std::fs::create_dir_all(dir).unwrap();
    let states = [
        ("current", Current),
        ("orbit", Orbit),
        ("design", Design),
        ("halo", Halo),
        ("morph", Morph),
        ("motion", Motion),
        ("record", Record),
        ("browser", Browser),
        ("galaxy", Galaxy),
        ("clear", Clear),
        ("cue", Cue),
        ("solo-keys", Solo(0, END)),
        ("solo-air", Solo(1, END)),
        ("solo-tine", Solo(2, END)),
        ("solo-ripple", Solo(3, END)),
        ("solo-strike", Solo(4, END)),
    ];
    let views = std::env::var("TABLEAU_ORBIT_VIEWS").unwrap_or_else(|_| "all".into());
    if views == "live" {
        return render_live(ui, dir);
    }
    if views == "catalog" {
        return super::planet_catalog::audit(dir);
    }
    let theme = std::env::var("TABLEAU_ORBIT_THEME").unwrap_or_else(|_| "both".into());
    assert!(
        matches!(theme.as_str(), "dark" | "light" | "both"),
        "Invalid theme: {theme}"
    );
    for name in views.split(',') {
        assert!(
            matches!(name, "all" | "solo") || states.iter().any(|(s, _)| *s == name),
            "Unknown view: {name}"
        );
    }
    ui.page = Page::Orbit;
    ui.orbit_expanded = true;
    ui.browser.refresh_in(None);
    ui.ensure_galaxy_neighbors();
    {
        let mut design = ui.controls.design.write();
        let pad = &mut design.pad;
        let stroke: Vec<_> = (0..=48)
            .map(|i| {
                let t = i as f32 / 48.;
                (
                    t * 2.,
                    [
                        0.5 + 0.36 * (TAU * t).sin(),
                        0.5 - 0.27 * (2. * TAU * t).sin(),
                    ],
                )
            })
            .collect();
        pad.record_timed_stroke(&stroke);
    }
    let pad = ui.controls.design.read().pad;
    let mut performance = (false, None);
    let mut frame = held_chord(&mut ui, false);
    *ui.monitor.frame.write() = frame;
    let sound = ui.sound();
    let amounts = ui.scene_weights(&ui.controls.bank.read(), &sound, &frame);
    // Derive the local viewer's clickable targets from the same projections.
    // Write the whole map even when only one still is being replaced.
    let mut map = serde_json::Map::new();
    for (name, view) in states {
        if matches!(view, Current | Galaxy | Design) {
            continue;
        }
        let weights = if matches!(view, Cue | Solo(..)) {
            [0.; SLOTS.len()]
        } else {
            amounts
        };
        map.insert(name.to_owned(), solo::targets(&pad, view, weights));
        if let Solo(slot, _) = view {
            for step in 1..END {
                map.insert(
                    format!("{name}-{step:02}"),
                    solo::targets(&pad, Solo(slot, step), weights),
                );
            }
        }
    }
    let mut gl = pleasant_ui::preview::OffscreenGl::new();
    let export = views.split(',').any(|s| matches!(s, "design" | "all"))
        || std::env::var_os("TABLEAU_ORBIT_NEED_ATLAS").is_some();
    let (skins, metadata) = super::planet::prepare(&mut gl, dir, export);
    std::fs::write(
        dir.join("planets.js"),
        format!(
            "window.planetMap = {};\nwindow.worlds = {};\n",
            serde_json::Value::Object(map),
            metadata
        ),
    )
    .unwrap();
    for (name, view) in states {
        let solo = if let Solo(i, _) = view { Some(i) } else { None };
        if !views
            .split(',')
            .any(|s| s == "all" || s == name || (s == "solo" && solo.is_some()))
        {
            continue;
        }
        ui.orbit_panels = OrbitPanels {
            presets: view == Browser,
            motion: view == Motion,
            clear: view == Clear,
            atlas: view == Galaxy,
            ..Default::default()
        };
        ui.galaxy.get_mut().skins = skins.map(Some);
        ui.record_path = view == Record;

        ui.set_orbit_latch(view == Motion);
        ui.controls.orbit_locks.write().orbit_playback = view == Motion;
        if performance != (view == Cue, solo) {
            performance = (view == Cue, solo);
            ui.controls.set_solo(solo);
            frame = held_chord(&mut ui, view == Cue);
        }
        *ui.monitor.frame.write() = frame;
        for (tone, light) in [("dark", false), ("light", true)] {
            if theme != "both" && theme != tone {
                continue;
            }
            let first = if solo.is_some() { 1 } else { END };
            for step in first..=END {
                let shot = solo.map_or(view, |i| Solo(i, step));
                ui.orbit_study = Some(shot);
                ui.galaxy.get_mut().camera = Default::default();
                let file = if step == END {
                    dir.join(format!("{name}-{tone}.ppm"))
                } else {
                    dir.join(format!("{name}-{tone}-{step:02}.ppm"))
                };
                gl.render_ppm(SIZE.0 as u32, SIZE.1 as u32, file, |canvas| {
                    ui.render(
                        canvas,
                        (0., 0., SIZE.0, SIZE.1),
                        light,
                        if light { "LIGHT" } else { "DARK" },
                    );
                });
            }
        }
    }
}

// Recall centres the listener and stops the path. Render the same held chord
// from that scene so the spectrum and weights match the recalled sound.
fn held_chord(ui: &mut Surface, cued: bool) -> Frame {
    use nih_plug::prelude::{FloatParam, IntParam, IntRange};
    // A single-view render and a full pass should start with the same history.
    ui.galaxy.get_mut().trail_len = 0;
    *ui.scope.get_mut() = Default::default();
    let controls = Arc::get_mut(&mut ui.controls).unwrap();
    controls.cue = IntParam::new(
        "Cue",
        if cued { FIRST + FOCUS } else { LIVE } as i32,
        IntRange::Linear {
            min: LIVE as i32,
            max: (FIRST + SLOTS.len() - 1) as i32,
        },
    );
    let (mode, jitter) = if cued { (0., 0.) } else { (0.2, 0.08) };
    for (key, n) in [
        (196, 0.5),
        (197, 0.5),
        (199, mode),
        (200, 0.5),
        (209, jitter),
    ] {
        let p = &mut controls.live[CHANNEL[key]].knob;
        *p = FloatParam::new(p.name(), n, p.range());
    }
    let mut engine = crate::engine::Engine::new(48000.);
    controls.update_engine(&mut engine, None);
    for key in [48, 55, 63, 70] {
        engine.note_on(0, key, 0.82, None);
    }
    {
        let lib = controls.library.read();
        let mut trace = ui.monitor.trace.write();
        for _ in 0..16000 {
            trace.push(engine.tick_with(&lib));
        }
    }
    ui.monitor.keyboard.publish(|| engine.held());
    ui.keyboard.poll();
    engine.frame()
}

// The native renderer supplies the camera, projected stars, patch and scene
// weights. Only the annotation and control layers differ between studies.
pub(super) const END: u8 = 17;
pub(super) const SKY_TIME: f32 = 4.2;

const FOCUS: usize = 1;

// These two design variables can be changed without rebuilding Rust.
pub(super) fn setting(key: &str, default: u8, min: u8, max: u8) -> u8 {
    let Ok(value) = std::env::var(key) else {
        return default;
    };
    value
        .parse::<u8>()
        .ok()
        .filter(|n| (min..=max).contains(n))
        .unwrap_or_else(|| panic!("{key} must be between {min} and {max}"))
}

impl View {
    pub(in crate::ui) fn help(self) -> &'static str {
        match self {
            Self::Design => "Choose a colour palette for this scene. Auto follows the sound. Changing the palette keeps the same terrain and weather.",
            Self::Cue => "Air is cued. Click Live to return to the working sound.",
            Self::Galaxy => "Click a galaxy to explore its presets. Drag it onto the piano to audition darker sounds on the left and brighter sounds on the right.",
            Self::Motion => "Drag a motion source to a scene arc to modulate its blend. Drop it on X or Y to move the listener.",
            Self::Solo(..) => "Click another planet to hear it alone. Click the solo planet again or press Escape to return to the blend.",
            Self::Record => "Release to play back the path with its recorded timing.",
            Self::Browser => "Choose a patch to audition it. Drag the galaxy onto a key to audition by brightness.",
            Self::Clear => "Click the corners at the top right to restore your controls.",
            Self::Halo => "Click a planet to solo it. Click its name to cue it or drag the ring to blend. Shift-drag the planet to move it.",
            _ => "Click a planet to solo it. Click its name to cue it or drag the arc to blend. Shift-drag the planet to move it.",
        }
    }
}

// Exercise the production renderer and real hit targets. Nothing here supplies
// precomputed images, a simulated camera, or the comparison viewer's controls.
fn render_live(mut ui: Surface, dir: &std::path::Path) {
    use nih_plug_vizia::vizia::prelude::*;
    let mut gl = pleasant_ui::preview::OffscreenGl::new();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let mut click = |ui: &mut Surface, r: Rect| {
        for button in [
            WindowEvent::MouseDown(MouseButton::Left),
            WindowEvent::MouseUp(MouseButton::Left),
        ] {
            ui.input(&mut ev, &button, r.0 + r.2 / 2., r.1 + r.3 / 2.);
        }
    };
    let mut capture = |ui: &Surface, name: &str, light: bool| {
        let start = std::time::Instant::now();
        loop {
            gl.render_ppm(
                SIZE.0 as u32,
                SIZE.1 as u32,
                dir.join(format!("{name}.ppm")),
                |canvas| {
                    ui.render(
                        canvas,
                        (0., 0., SIZE.0, SIZE.1),
                        light,
                        if light { "LIGHT" } else { "DARK" },
                    );
                },
            );
            let state = ui.galaxy.borrow();
            let ready = state.skins.iter().all(Option::is_some)
                && ui.controls.solo().is_none_or(|slot| {
                    state.skins[slot]
                        .is_some_and(|skin| skin.weather.is_some() && skin.overview != skin.close)
                });
            if ready && state.flight.at_rest(ui.controls.solo()) && !state.atlas_animating() {
                break;
            }
            assert!(start.elapsed().as_secs() < 12, "{name} timed out");
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
    };
    let frame = held_chord(&mut ui, false);
    *ui.monitor.frame.write() = frame;
    ui.browser.refresh_in(None);
    click(&mut ui, tab(Page::Orbit.section_index().unwrap()));
    ui.orbit_slide = None;
    capture(&ui, "orbit", false);
    let find = |ui: &Surface, hit| {
        ui.galaxy
            .borrow()
            .targets
            .rect(hit)
            .expect("projected control")
    };
    for i in 0..SLOTS.len() {
        for hit in [
            Hit::Solo(i),
            Hit::Cue(FIRST + i),
        ] {
            let (x, y, w, h) = find(&ui, hit);
            assert_eq!(ui.hit_at(x + w / 2., y + h / 2.), Some(hit));
        }
    }
    let air = find(&ui, Hit::Solo(1));
    ui.selected = Some(0);
    assert_eq!(ui.hit_at(air.0, air.1), Some(Hit::Solo(1)));
    ui.drag = Some(Drag::Route(0));
    assert_eq!(ui.hit_at(air.0, air.1), Some(Hit::Solo(1)));
    assert!(ui.galaxy.borrow().targets.rect(Hit::Value(Value::Morph(1))).is_none());
    ui.drag = None;
    click(&mut ui, air);
    assert_eq!(ui.controls.solo(), Some(1));
    capture(&ui, "solo", false);
    click(&mut ui, ORBIT_BIOSPHERES);
    capture(&ui, "biospheres", false);
    for slot in 0..SLOTS.len() {
        let (x, y, ..) = find(&ui, Hit::Solo(slot));
        assert_eq!(ui.hit_at(x, y), Some(Hit::Solo(slot)));
    }
    for (i, family) in crate::biosphere::Biosphere::ALL.into_iter().enumerate() {
        let (x, y, w, h) = biosphere_choice(i);
        assert_eq!(
            ui.hit_at(x + w * 0.5, y + h * 0.5),
            Some(Hit::Biosphere(family))
        );
    }
    click(&mut ui, biosphere_choice(0));
    assert_eq!(
        ui.controls.bank.read().slots[1].as_ref().unwrap().biosphere,
        Some(crate::biosphere::Biosphere::Dune)
    );
    capture(&ui, "dune", true);
    click(&mut ui, ORBIT_BIOSPHERES);
    let tine = find(&ui, Hit::Solo(2));
    click(&mut ui, tine);
    assert_eq!(ui.controls.solo(), Some(2));
    capture(&ui, "tine", false);
    let focus = find(&ui, Hit::Solo(2));
    click(&mut ui, focus);
    assert!(ui.controls.solo().is_none());
    capture(&ui, "return", true);
    click(&mut ui, DOCK_MORE_BTN);
    capture(&ui, "motion", false);
    click(&mut ui, DOCK_MORE_BTN);
    click(&mut ui, PRESET);
    capture(&ui, "browser", false);
    click(&mut ui, ORBIT_PRESET_COLLAPSE);
    click(&mut ui, ORBIT_VIEW_GALAXY);
    assert!(ui.orbit_panels.atlas);
    capture(&ui, "galaxy", false);
    let juno = library::PresetBank::Factory("JUNO-60");
    let point = {
        let sky = ui.galaxy.borrow();
        let position = sky.galaxy_profile(&juno).unwrap().atlas_world_pos;
        sky.sky_camera().project_world(WIDE_ORBIT, position).unwrap()
    };
    click(&mut ui, (point.sx, point.sy, 0., 0.));
    assert_eq!(ui.browser.bank, juno);
    assert!(ui.browsing_galaxy());
    capture(&ui, "browsing", false);
    assert!(ui.galaxy.borrow().targets.rect(Hit::Solo(0)).is_none());
    click(&mut ui, PRESET);
    capture(&ui, "browsing-list", true);
    click(&mut ui, ORBIT_VIEW_SOLAR);
    assert!(!ui.browsing_galaxy());
    click(&mut ui, tab(Page::Oscillators(0).section_index().unwrap()));
    ui.orbit_slide = None;
    ui.slide = None;
    capture(&ui, "compact", false);
}
