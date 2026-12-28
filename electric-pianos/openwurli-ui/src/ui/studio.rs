//! Shared view controls stay outside the sliding instrument panels.
use super::*;
use pleasant_ui::instrument_action::{hardware, CASTING, FELT, STEEL, WOOD};
use pleasant_ui::theme::rgb;

pub(super) const CARD: Rect = (EDITOR_WIDTH - 264., 62., 246., 336.);
pub(super) const POWER: Rect = (CARD.0 + 204., 68., 28., 28.);
pub(super) const LOCK: Rect = (CARD.0 + 82., 68., 112., 28.);
pub(super) const SELECTOR: Rect = (CARD.0 + 14., 240., 218., 32.);
pub(super) const MENU: Rect = (SELECTOR.0, 138., SELECTOR.2, 98.);

pub(super) fn trim_rect(output: bool) -> Rect {
    (CARD.0 + if output { 123. } else { 13. }, 285., 110., 100.)
}

impl PianoView {
    pub(super) fn studio_index(&self) -> usize {
        let p = &self.params;
        p.studio.active(p.studio_slot(p.instrument()))
    }

    pub(super) fn studio_name(&self) -> String {
        let p = &self.params;
        let model = p.instrument();
        let name = crate::studio::name(p.studio_slot(model));
        match model {
            Instrument::Piano(PianoType::Stage | PianoType::Grand) => {
                format!("{} · {name}", model.label())
            }
            _ => name.into(),
        }
    }

    pub(super) fn studio_hit(&self, x: f32, y: f32) -> Option<Target> {
        let on = |r| point_in_rect(x, y, r);
        if self.rig_open && on(MENU) {
            return pleasant_ui::draw::dropdown_menu_hit(MENU, Rig::ALL.len(), x, y)
                .map(|i| Target::StudioRig(Rig::ALL[i]));
        }
        for (rect, target) in [
            (POWER, Target::StudioPower),
            (LOCK, Target::StudioLock),
            (SELECTOR, Target::StudioMenu),
        ] {
            if on(rect) {
                return Some(target);
            }
        }
        for output in [false, true] {
            if on(trim_rect(output)) {
                return Some(Target::Dial(Knob::StudioTrim(self.studio_index(), output)));
            }
        }
        None
    }

    pub(super) fn source_label(&self) -> &'static str {
        let p = &self.params;
        match p.instrument() {
            Instrument::Piano(PianoType::Wurli) => "POWER AMP · MONO",
            Instrument::Piano(PianoType::Stage) if p.stage.era.value() == Era::Sparkletop => {
                "JORDAN · MONO"
            }
            Instrument::Piano(PianoType::Stage) if p.stage.peterson.value() => "PETERSON · STEREO",
            Instrument::Piano(PianoType::Stage) => "PASSIVE · MONO",
            Instrument::Piano(PianoType::Grand) => "JACKS · STEREO",
            Instrument::StereoVibe => "STEREOVIBE · STEREO",
            Instrument::Mk8 if p.mk8.fx.fitted.value() => "FACTORY FX · STEREO",
            Instrument::Mk8 => "PREAMP · STEREO",
            Instrument::Duo => "MIX · MONO",
            Instrument::Reed(pianet_n::Model::T) => "PASSIVE · MONO",
            Instrument::Road if p.road.board.value() => "SOUNDBOARD · MONO",
            Instrument::Road => "PICKUPS · MONO",
            Instrument::Electra | Instrument::Storytone => "AUX · MONO",
            Instrument::Reed(pianet_n::Model::C) if p.early_local_output.value() => {
                "HEADPHONES · MONO"
            }
            Instrument::Reed(pianet_n::Model::L) if p.early_local_output.value() => {
                "SPEAKERS · MONO"
            }
            _ => "MONO",
        }
    }

    pub(super) fn paint_studio(&self, d: &mut Draw) {
        let p = &self.params;
        let index = self.studio_index();
        let setup = p.studio.setup(index);
        let on = setup.enabled.value();
        let rig = setup.rig.value();
        d.module_card(CARD, "STUDIO", TEXT);
        let locked = p.studio.locked.value();
        d.button(
            LOCK,
            if locked {
                "Unlock Studio"
            } else {
                "Lock Studio"
            },
            locked,
            GOLD,
        );
        d.bypass_button(POWER, !on, TEAL, d.is_hovered(POWER), 0.);

        // Fit the existing cabinet and console illustrations over the selector.
        hardware(d, |d| {
            d.dimmed = !on;
            let scale = 0.86;
            d.ox += (CARD.0 + CARD.2 * 0.5 - 540. * scale) * d.s;
            d.oy += (170. - 151. * scale) * d.s;
            d.s *= scale;
            match rig {
                Rig::Console => console(d, on),
                _ => combo(d, rig == Rig::Driven, on),
            }
        });
        d.button(
            SELECTOR,
            Rig::variants()[rig.to_index()],
            self.rig_open,
            GOLD,
        );
        let x = SELECTOR.0 + SELECTOR.2 - 16.;
        d.poly(&[(x - 4., 254.), (x, 258.), (x + 4., 254.)], MUTED, 1.4);
        for output in [false, true] {
            self.draw_dial(d, Knob::StudioTrim(index, output));
        }
        if self.rig_open {
            d.dropdown_menu(MENU, Rig::variants(), Some(rig.to_index()), GOLD);
        }
    }
}

fn combo(d: &mut Draw, driven: bool, on: bool) {
    let vinyl = rgb(46, 50, 56);
    let cloth = if driven { WOOD } else { FELT };
    let rail = if driven { rgb(101, 67, 51) } else { CASTING };
    d.poly(
        &[(497., 94.), (497., 84.), (567., 84.), (567., 94.)],
        STEEL,
        5.,
    );
    d.rounded_rect(438., 91., 192., 123., 7., vinyl);
    d.rect(445., 98., 178., 25., rail);
    for i in 0..7 {
        let x = 463. + 20. * i as f32;
        d.circle(x, 110., 6., vinyl, true);
        d.line(
            x,
            110.,
            x + if i == 0 && driven { 4. } else { -2. },
            106.,
            FELT,
            1.5,
        );
    }
    d.circle(
        607.,
        110.,
        3.,
        if on { rgb(255, 175, 56) } else { vinyl },
        true,
    );
    d.rect(445., 129., 178., 78., cloth);
    for i in 0..44 {
        let x = 447. + i as f32 * 4.;
        d.line(x, 129., x, 207., rail, 1.5);
    }
    for i in 0..19 {
        let y = 131. + i as f32 * 4.;
        d.line(445., y, 623., y, rail, 1.);
    }
    d.rect(585., 134., 33., 8., vinyl);
    d.line(590., 138., 613., 138., cloth, 2.);
    d.poly(&[(591., 174.), (652., 189.), (633., 218.)], STEEL, 4.);
    d.line(610., 218., 656., 218., STEEL, 3.);
    d.line(580., 171., 640., 186., vinyl, 13.);
    d.line(576., 170., 596., 175., STEEL, 17.);
    for i in 0..4 {
        let dx = i as f32 * 5.;
        d.line(
            581. + dx,
            163. + dx * 0.25,
            577. + dx,
            179. + dx * 0.25,
            CASTING,
            2.,
        );
    }
}

fn console(d: &mut Draw, on: bool) {
    let strip = rgb(49, 55, 62);
    d.rect(426., 93., 218., 118., WOOD);
    d.rect(432., 93., 206., 118., strip);
    for i in 0..8 {
        let x = 447. + i as f32 * 25.;
        d.circle(x, 107., 5., WOOD, true);
        d.circle(x, 123., 5., STEEL, true);
        d.line(x, 137., x, 195., CASTING, 3.);
        d.rect(x - 7., 152. + (i * 11 % 26) as f32, 14., 8., FELT);
        d.rect(
            x - 5.,
            201.,
            10.,
            4.,
            if on && i < 2 {
                rgb(96, 214, 186)
            } else {
                CASTING
            },
        );
    }
}
