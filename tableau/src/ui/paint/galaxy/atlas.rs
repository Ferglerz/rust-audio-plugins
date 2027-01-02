//! Galaxy map labels. Keep the nested cloud of orbs unobstructed.
use super::*;

pub(super) fn labels(
    d: &mut Draw,
    state: &GalaxyState,
    bounds: Rect,
    projected: &[(usize, Projected)],
    input: &GalaxyRenderInput<'_>,
) {
    let mut order = projected.to_vec();
    let active = |i: usize| &state.galaxies[i].bank == input.active_bank;
    order.sort_by_key(|&(i, p)| {
        let radius = atlas_radius(&state.galaxies[i], p.scale);
        (!active(i), input.hovered_atlas != Some(i), -(radius as i32))
    });
    let mut occupied: Vec<Rect> = order
        .iter()
        .map(|&(i, p)| {
            let r = atlas_radius(&state.galaxies[i], p.scale);
            (p.sx - r, p.sy - r * 0.7, 2. * r, 1.4 * r)
        })
        .collect();
    if input.hud.panels.presets {
        occupied.push(crate::ui::layout::ORBIT_PRESET_DRAWER);
    }
    let old_font = d.font;
    d.font = input.bold_font.or(old_font);
    let center = bounds.0 + bounds.2 * 0.5;
    let shadow = if d.light {
        rgb(249, 251, 255)
    } else {
        rgb(3, 6, 14)
    };
    for (i, p) in order {
        if occupied.len() >= projected.len() + 12 {
            break;
        }
        let bank = &state.galaxies[i];
        let focus = active(i) || input.hovered_atlas == Some(i);
        let size = if focus { 15. } else { 13. };
        let name = d.fit_text(bank.bank.label(), 165., size);
        let count = match bank.preset_count {
            1 => "1 patch".to_owned(),
            n => format!("{n} patches"),
        };
        let w = d.text_width(&name, size).max(if focus {
            d.with_label_font(|d| d.text_width(&count, 12.))
        } else {
            0.
        });
        let h = if focus { 36. } else { 18. };
        let r = atlas_radius(bank, p.scale);
        let outward = if p.sx < center { -1. } else { 1. };
        // Prefer a short leader on the outer side. Try above and below in a dense knot.
        let mut placement = None;
        'search: for dy in [
            0.0_f32, -28., 28., -52., 52., -82., 82., -120., 120., -166., -212.,
        ] {
            if !focus && dy.abs() > 82. {
                break;
            }
            for side in [outward, -outward] {
                let end = p.sx + side * (r + 21.);
                let x = if side < 0. { end - 6. - w } else { end + 6. };
                let y = p.sy + dy;
                let top = y - 9.;
                let overlaps = occupied.iter().any(|&(l, t, width, height)| {
                    x < l + width + 7.
                        && x + w + 7. > l
                        && top < t + height + 6.
                        && top + h + 6. > t
                });
                if x > bounds.0 + 14.
                    && x + w < bounds.0 + bounds.2 - 14.
                    && top >= 120.
                    && top + h <= 556.
                    && !overlaps
                {
                    placement = Some((x, y, side, end));
                    break 'search;
                }
            }
        }
        let Some((x, y, side, end)) = placement else {
            continue;
        };
        occupied.push((x, y - 9., w, h));
        let hue = if active(i) { AQUA } else { bank.primary_hue };
        let ink = if d.light {
            darken(hue, 0.61)
        } else {
            brighten(hue, if focus { 0.25 } else { 0.68 })
        };
        workspace::shade(d, x + 0.5 * w, y, w * 0.75 + 14., h + 11.);
        let leader = [
            (p.sx + side * r * 0.78, p.sy),
            (end - side * 9., y),
            (end, y),
        ];
        raw_poly(d, &leader, tint(ink, if focus { 0.95 } else { 0.58 }), 1.);
        raw_circle(d, end, y, if focus { 2.2 } else { 1.4 }, ink, true, 1.);
        d.with_raw_colors(|d| {
            d.text_middle(x, y + 1., &name, size, tint(shadow, 0.86));
            d.text_middle(x, y, &name, size, ink);
            if focus {
                d.with_label_font(|d| {
                    let text = if d.light { rgb(38, 47, 62) } else { TEXT };
                    d.text_middle(x, y + 18., &count, 12., tint(shadow, 0.82));
                    d.text_middle(x, y + 17., &count, 12., text);
                });
            }
        });
    }
    d.font = old_font;
}
