use nih_plug_vizia::vizia::vg::Color;

pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a: 1.0,
    }
}

/// Return `c` with its alpha replaced by `a`.
pub fn with_alpha(mut c: Color, a: f32) -> Color {
    c.a = a;
    c
}

pub const BG: Color = rgb(19, 22, 27);
pub const PANEL: Color = rgb(27, 31, 37);
pub const LINE: Color = rgb(45, 50, 58);
pub const TEXT: Color = rgb(229, 233, 237);
pub const MUTED: Color = rgb(143, 153, 164);
pub const GOLD: Color = rgb(225, 187, 101);
pub const TEAL: Color = rgb(106, 213, 189);
pub const DANGER: Color = rgb(238, 110, 95);
pub const KNOB_CAP: Color = rgb(28, 33, 40);
pub const KNOB_RING: Color = rgb(48, 56, 68);
/// Theme-invariant modal/control scrim; draw inside `Draw::with_raw_colors`.
pub const SCRIM: Color = Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0.5,
};

#[derive(Clone, Copy, Debug)]
pub struct Radii {
    pub none: f32,
    pub control: f32,
    pub panel: f32,
}

pub const RADII: Radii = Radii {
    none: 0.0,
    control: 5.0,
    panel: 8.0,
};

#[derive(Clone, Copy, Debug)]
pub struct Spacing {
    pub margin: f32,
    pub gap: f32,
    pub inset: f32,
}

pub const SPACING: Spacing = Spacing {
    margin: 16.0,
    gap: 12.0,
    inset: 10.0,
};

#[derive(Clone, Copy, Debug)]
pub struct Typography {
    pub title: f32,
    pub module_title: f32,
    pub value: f32,
    pub label: f32,
    pub axis: f32,
}

pub const TYPOGRAPHY: Typography = Typography {
    title: 24.0,
    module_title: 15.0,
    value: 13.0,
    label: 12.0,
    axis: 11.0,
};

#[derive(Clone, Copy, Debug)]
pub struct ChromeMetrics {
    pub header_h: f32,
    pub header_compact_h: f32,
    pub module_header_h: f32,
    pub tooltip_h: f32,
    pub theme_button_w: f32,
    pub theme_button_h: f32,
}

pub const CHROME: ChromeMetrics = ChromeMetrics {
    header_h: 56.0,
    header_compact_h: 52.0,
    module_header_h: 44.0,
    tooltip_h: 40.0,
    theme_button_w: 80.0,
    theme_button_h: 28.0,
};

/// Higher-contrast foreground roles in light mode.
pub const COLORS: [Color; 6] = [
    rgb(111, 210, 188),
    rgb(171, 151, 238),
    rgb(236, 177, 107),
    rgb(108, 176, 242),
    rgb(228, 130, 164),
    rgb(193, 214, 118),
];

// Reserve graph-line yellow for the CMD ratio control.
pub const EQ_COLORS: [Color; 10] = [
    rgb(111, 210, 188),
    rgb(171, 151, 238),
    rgb(150, 204, 239),
    rgb(108, 176, 242),
    rgb(228, 150, 184),
    rgb(148, 212, 176),
    rgb(172, 183, 242),
    rgb(218, 168, 224),
    rgb(135, 216, 220),
    rgb(191, 173, 222),
];

/// Transform a dark-mode palette color to light-mode if `light` is true.
pub fn transform_color(c: Color, light: bool) -> Color {
    if !light {
        return c;
    }
    let role = with_alpha(c, 1.0);
    let mut result = if role == BG {
        rgb(245, 243, 238)
    } else if role == PANEL {
        rgb(233, 230, 223)
    } else if role == LINE {
        rgb(201, 201, 195)
    } else if role == TEXT {
        rgb(30, 37, 44)
    } else if role == MUTED {
        rgb(70, 81, 91)
    } else if role == GOLD {
        rgb(214, 148, 22)
    } else if role == TEAL {
        rgb(12, 154, 128)
    } else if role == DANGER {
        rgb(198, 62, 48)
    } else if c.r.max(c.g).max(c.b) < 0.35 {
        Color {
            r: 0.90 - c.r * 0.35,
            g: 0.90 - c.g * 0.35,
            b: 0.88 - c.b * 0.35,
            a: c.a,
        }
    } else {
        Color {
            r: c.r * 0.64,
            g: c.g * 0.64,
            b: c.b * 0.64,
            a: c.a,
        }
    };
    result.a = c.a;
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transform_color_keeps_original_light_accents() {
        for (role, original) in [
            (GOLD, rgb(214, 148, 22)),
            (TEAL, rgb(12, 154, 128)),
            (DANGER, rgb(198, 62, 48)),
        ] {
            assert_eq!(transform_color(role, true), original);
            assert_eq!(
                transform_color(with_alpha(role, 0.4), true),
                with_alpha(original, 0.4)
            );
        }
    }

    #[test]
    fn transform_color_preserves_alpha_for_palette_roles() {
        for (role, expected) in [
            (TEXT, rgb(30, 37, 44)),
            (MUTED, rgb(70, 81, 91)),
            (LINE, rgb(201, 201, 195)),
            (BG, rgb(245, 243, 238)),
            (PANEL, rgb(233, 230, 223)),
        ] {
            assert_eq!(transform_color(role, true), expected);
            assert_eq!(
                transform_color(with_alpha(role, 0.5), true),
                with_alpha(expected, 0.5)
            );
        }
    }
}
