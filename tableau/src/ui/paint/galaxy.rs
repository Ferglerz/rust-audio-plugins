use super::orbit::Invader;
use super::{
    rgb, tint, Draw, Frame, Ink, Patch, Rect, AQUA, GOLD, MUTED, ROSE, SCENE, SKY, SLOTS, TEXT,
};
use crate::patch::Bank;
use crate::program::{self, SHIPPED};
use crate::studio::{Pad, GRAVITY_RADIUS};
use crate::ui::library::{Browser, PresetBank, PresetEntry, PresetSource};
use nih_plug_vizia::vizia::vg::{CompositeOperation, LineCap, LineJoin, Paint, Path};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::time::Instant;

mod atlas;
mod planet;
#[cfg(all(test, target_os = "macos"))]
mod planet_catalog;
mod solo;
#[cfg(all(test, target_os = "macos"))]
pub(in crate::ui) mod study;
mod surfaces;
mod terrain;
pub(in crate::ui) mod workspace;

const DEFAULT_YAW: f32 = 0.0;
const MAX_YAW: f32 = 0.92;
const DEFAULT_PITCH: f32 = 0.60;
pub(crate) const RECORD_TOP_DOWN_PITCH: f32 = 0.95;
const PITCH_ANIM_DURATION: f32 = 0.42;
const DEFAULT_ZOOM: f32 = 1.0;
const MIN_PITCH: f32 = 0.24;
const MAX_PITCH: f32 = 1.24;
const MIN_ZOOM: f32 = 0.68;
const MAX_ZOOM: f32 = 1.60;
const CAM_DIST: f32 = 3.75;
const MAX_NEIGHBORS: usize = 24;
const ORBIT_RADIUS: f32 = 1.44;
const TRAIL_CAP: usize = 22;
const WARP_DURATION: f32 = 0.68;
const ATLAS_TRANSITION_DURATION: f32 = 0.42;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum RecordVisual {
    Armed,
    Recording(f32),
}

#[inline]
pub(crate) fn ease_in_out_cubic(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    if x < 0.5 {
        4. * x * x * x
    } else {
        1. - (-2. * x + 2.).powi(3) * 0.5
    }
}

#[inline]
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// Heavy, sluggish, overdamped parallax tuning for calm cinematic camera pans.
const PARALLAX_ANCHOR_TAU: f32 = 1.90;
const PARALLAX_OMEGA: f32 = 0.44;
const PARALLAX_ZETA: f32 = 0.94;
const PARALLAX_MAX_POS: f32 = 1.0;
const PARALLAX_MAX_VEL: f32 = 0.38;

// -----------------------------------------------------------------------------
// 3D Perspective Camera
// -----------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub(crate) struct Projected {
    pub sx: f32,
    pub sy: f32,
    pub cz: f32,
    pub scale: f32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Camera3D {
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: f32,
    pub pan: [f32; 3],
}

impl Default for Camera3D {
    fn default() -> Self {
        Self {
            yaw: DEFAULT_YAW,
            pitch: DEFAULT_PITCH,
            zoom: DEFAULT_ZOOM,
            pan: [0.; 3],
        }
    }
}

impl Camera3D {
    fn center_and_focal(&self, bounds: Rect) -> (f32, f32, f32) {
        let cx = bounds.0 + bounds.2 * 0.5;
        // Keep low placement at skewed angles for nearby star clicks, and shift up
        // smoothly in top-down view so the bottom of the grid clears the transport dock.
        let top_down = smoothstep(DEFAULT_PITCH, MAX_PITCH, self.pitch);
        let cy = bounds.1 + bounds.3 * (0.56 - 0.085 * top_down);
        let focal = bounds.3 * 1.32 * self.zoom;
        (cx, cy, focal)
    }

    pub(crate) fn project_world(&self, bounds: Rect, pos: [f32; 3]) -> Option<Projected> {
        let (center_x, center_y, focal) = self.center_and_focal(bounds);
        let lx = pos[0] - self.pan[0];
        let ly = pos[1] - self.pan[1];
        let lz = pos[2] - self.pan[2];
        let (sy, cy) = self.yaw.sin_cos();
        let x1 = lx * cy - lz * sy;
        let z1 = lx * sy + lz * cy;
        let y1 = ly;
        let (sp, cp) = self.pitch.sin_cos();
        let cx = x1;
        let cy_cam = y1 * cp - z1 * sp;
        let cz = CAM_DIST - y1 * sp - z1 * cp;
        if cz <= 0.25 {
            return None;
        }
        let scale = focal / cz;
        Some(Projected {
            sx: center_x + cx * scale,
            sy: center_y - cy_cam * scale,
            cz,
            scale,
        })
    }

    pub(crate) fn project_orbit(
        &self,
        bounds: Rect,
        uv: [f32; 2],
        elevation: f32,
    ) -> Option<Projected> {
        self.project_world(bounds, [(uv[0] - 0.5) * 2., elevation, (uv[1] - 0.5) * 2.])
    }

    /// Exact analytic ray-plane intersection onto the `y = 0` ecliptic plane.
    pub(crate) fn unproject_ecliptic(&self, bounds: Rect, sx: f32, sy: f32) -> Option<[f32; 2]> {
        let (center_x, center_y, focal) = self.center_and_focal(bounds);
        if focal <= 1e-4 {
            return None;
        }
        let nx = (sx - center_x) / focal;
        let ny = -(sy - center_y) / focal;
        let (sp, cp) = self.pitch.sin_cos();
        let y1 = -self.pan[1];
        let denom = ny * cp - sp;
        if denom.abs() < 1e-5 {
            return None;
        }
        let z1 = (ny * (CAM_DIST - y1 * sp) - y1 * cp) / denom;
        let cz = CAM_DIST - y1 * sp - z1 * cp;
        if cz <= 0.25 {
            return None;
        }
        let x1 = nx * cz;
        let (sy_a, cy_a) = self.yaw.sin_cos();
        let lx = x1 * cy_a + z1 * sy_a + self.pan[0];
        let lz = -x1 * sy_a + z1 * cy_a + self.pan[2];
        Some([lx * 0.5 + 0.5, lz * 0.5 + 0.5])
    }

    pub(crate) fn orbit_by(&mut self, dx_px: f32, dy_px: f32) {
        self.yaw = (self.yaw + dx_px * 0.0055).clamp(-MAX_YAW, MAX_YAW);
        self.pitch = (self.pitch + dy_px * 0.0045).clamp(MIN_PITCH, MAX_PITCH);
    }

    pub(crate) fn zoom_by(&mut self, delta: f32) {
        self.zoom = (self.zoom * (1. + delta * 0.08)).clamp(MIN_ZOOM, MAX_ZOOM);
    }

    pub(crate) fn reset(&mut self) {
        self.yaw = DEFAULT_YAW;
        self.pitch = DEFAULT_PITCH;
        self.zoom = DEFAULT_ZOOM;
        self.pan = [0.; 3];
    }

    fn with_parallax(&self, px: f32, py: f32, warp_progress: f32, warp_dir: [f32; 3]) -> Self {
        let mut cam = *self;
        // Subtle cinematic camera pan with gentle counter-tilt so deep stars stay anchored
        // while midground nebulae and foreground bokeh drift gracefully across them.
        let (sy, cy) = self.yaw.sin_cos();
        let pan_right = px * 0.22;
        let pan_up = -py * 0.12;
        cam.pan[0] += pan_right * cy;
        cam.pan[1] += pan_up;
        cam.pan[2] -= pan_right * sy;
        cam.yaw += px * 0.006;
        cam.pitch = (cam.pitch - py * 0.003).clamp(MIN_PITCH * 0.85, MAX_PITCH * 1.05);
        if warp_progress > 0. && warp_progress < 1. {
            // Smooth forward hyperjump pulse that peaks near t=0.25 and eases to rest.
            let ease_out = (1. - warp_progress).powi(3);
            cam.pan = [
                cam.pan[0] + warp_dir[0] * ease_out * 1.15,
                cam.pan[1] + warp_dir[1] * ease_out * 0.65,
                cam.pan[2] + warp_dir[2] * ease_out * 1.25,
            ];
            let zoom_bump = (warp_progress * PI).sin() * 0.22;
            cam.zoom = (cam.zoom + zoom_bump).clamp(MIN_ZOOM, MAX_ZOOM + 0.25);
        }
        cam
    }
}

fn wrap_angle(mut a: f32) -> f32 {
    while a > PI {
        a -= TAU;
    }
    while a < -PI {
        a += TAU;
    }
    a
}

// -----------------------------------------------------------------------------
// Galaxy Preset Map & State
// -----------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub(crate) enum GalaxyMorphology {
    Spiral { arms: u8, twist: f32 },
    BarredSpiral { arms: u8, bar_angle: f32 },
    RingNebula,
    EllipticalCluster,
}

#[derive(Clone, Debug)]
pub(crate) struct GalaxyProfile {
    pub bank: PresetBank,
    pub seed: u64,
    pub morphology: GalaxyMorphology,
    pub primary_hue: Ink,
    pub secondary_hue: Ink,
    pub mean_brightness: f32,
    pub preset_count: usize,
    pub atlas_world_pos: [f32; 3],
    pub tilt: f32,
}

impl GalaxyProfile {
    /// Sublinear patch-count size factor with clamping so tiny/empty banks stay
    /// visible dwarf clusters while huge banks stay well-proportioned.
    pub(crate) fn size_factor(&self) -> f32 {
        let c = self.preset_count as f32;
        let t = (1.0 + c).ln() / (1.0 + 180.0_f32).ln();
        (0.56 + 0.92 * t.clamp(0., 1.)).clamp(0.56, 1.48)
    }
}

pub(crate) fn atlas_radius(profile: &GalaxyProfile, proj_scale: f32) -> f32 {
    (proj_scale * 0.245 * profile.size_factor()).clamp(19., 86.)
}

/// Spectral color ramp for cached preset brightness (`0.0` dark .. `1.0` bright).
pub(crate) fn brightness_ink(b: f32) -> Ink {
    let t = b.clamp(0., 1.);
    if t < 0.35 {
        mix_ink(rgb(112, 96, 232), rgb(232, 146, 86), t / 0.35)
    } else if t < 0.72 {
        mix_ink(rgb(232, 146, 86), rgb(246, 212, 108), (t - 0.35) / 0.37)
    } else {
        mix_ink(rgb(246, 212, 108), rgb(104, 240, 232), (t - 0.72) / 0.28)
    }
}

#[derive(Clone)]
pub(crate) struct NeighborStar {
    pub key: String,
    pub name: String,
    pub bank: PresetBank,
    pub source: PresetSource,
    pub tags: u16,
    pub fav: bool,
    pub brightness: f32,
    pub world_pos: [f32; 3],
    pub color: Ink,
    pub distance_ly: f32,
    pub similarity: f32,
    pub micro_planets: u8,
    pub phase_seed: f32,
    pub ring_tilt: f32,
}

#[derive(Clone)]
struct WarpAnim {
    start: Instant,
    dir: [f32; 3],
    accent: Ink,
}

pub(crate) struct GalaxyState {
    skins: [Option<planet::Skin>; SLOTS.len()],
    surfaces: surfaces::Surfaces,
    flight: solo::Flight,
    pub(in crate::ui) targets: workspace::Targets,
    pub camera: Camera3D,
    cache_key: Option<(String, PresetBank, u64)>,
    pub(in crate::ui) patch_bank: Option<PresetBank>,
    pub(in crate::ui) outside_bank: bool,
    neighbors: Vec<NeighborStar>,
    captions: [workspace::Caption; MAX_NEIGHBORS],
    galaxies: Vec<GalaxyProfile>,
    trail: [[f32; 2]; TRAIL_CAP],
    trail_len: usize,
    last_trail_time: Option<Instant>,
    warp: Option<WarpAnim>,
    atlas_anim: Option<(f32, f32, Instant)>,
    pitch_anim: Option<(f32, f32, Instant)>,
    parallax: [f32; 2],
    parallax_vel: [f32; 2],
    parallax_anchor: [f32; 2],
    last_parallax_time: Option<Instant>,
}

impl Default for GalaxyState {
    fn default() -> Self {
        Self {
            skins: [None; SLOTS.len()],
            surfaces: Default::default(),
            flight: Default::default(),
            targets: Default::default(),
            camera: Camera3D::default(),
            cache_key: None,
            patch_bank: None,
            outside_bank: false,
            neighbors: Vec::new(),
            captions: Default::default(),
            galaxies: Vec::new(),
            trail: [[0.5, 0.5]; TRAIL_CAP],
            trail_len: 0,
            last_trail_time: None,
            warp: None,
            atlas_anim: None,
            pitch_anim: None,
            parallax: [0.; 2],
            parallax_vel: [0.; 2],
            parallax_anchor: [0.; 2],
            last_parallax_time: None,
        }
    }
}

impl GalaxyState {
    pub(in crate::ui) fn animate_pitch_to(&mut self, target: f32) {
        let clamped = target.clamp(MIN_PITCH, MAX_PITCH);
        if (self.camera.pitch - clamped).abs() < 1e-4 {
            self.camera.pitch = clamped;
            self.pitch_anim = None;
            return;
        }
        self.pitch_anim = Some((self.camera.pitch, clamped, Instant::now()));
    }

    pub(in crate::ui) fn cancel_pitch_anim(&mut self) {
        self.pitch_anim = None;
    }

    pub(in crate::ui) fn step_camera_anim(&mut self) -> bool {
        let Some((from, to, start)) = self.pitch_anim else {
            return false;
        };
        let raw = (start.elapsed().as_secs_f32() / PITCH_ANIM_DURATION).clamp(0., 1.);
        if raw >= 1. {
            self.camera.pitch = to;
            self.pitch_anim = None;
            false
        } else {
            self.camera.pitch = from + (to - from) * ease_in_out_cubic(raw);
            true
        }
    }

    pub(in crate::ui) fn update_planets(
        &mut self,
        d: &mut Draw,
        bank: &Bank,
        controls: &crate::params::Controls,
        solo: Option<usize>,
        acoustic: Option<&[Option<crate::biosphere::AcousticMetrics>; SLOTS.len()]>,
    ) {
        self.skins = self.surfaces.update(d, bank, controls, solo, acoustic);
    }

    pub(in crate::ui) fn planet_overview(
        &self,
        slot: usize,
    ) -> Option<(nih_plug_vizia::vizia::vg::ImageId, Ink)> {
        let skin = self.skins[slot]?;
        let c = planet::PALETTES[skin.family as usize].colors[2];
        Some((skin.overview, rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)))
    }

    // Drawing and hit testing both consult the sky. Keep the catalog sort
    // and cloning off the frame loop, including for an empty galaxy.
    pub(in crate::ui) fn ensure_catalog(&mut self, current: &str, browser: &Browser) {
        match &self.cache_key {
            Some((name, bank, revision)) if *revision == browser.catalog_revision => {
                if name == current && *bank == browser.bank {
                    return;
                }
            }
            _ => self.galaxies = build_galaxy_profiles(&browser.banks, browser.all_entries()),
        }
        let entries = browser.entries_for_bank(&browser.bank);
        self.targets = Default::default();
        self.captions = Default::default();
        self.patch_bank = browser.patch_bank(current).cloned();
        (self.neighbors, self.outside_bank) =
            build_neighbors(current, self.patch_bank.as_ref(), &browser.bank, &entries);
        self.cache_key = Some((
            current.to_owned(),
            browser.bank.clone(),
            browser.catalog_revision,
        ));
    }

    pub(crate) fn galaxy_profile(&self, bank: &PresetBank) -> Option<&GalaxyProfile> {
        self.galaxies.iter().find(|g| &g.bank == bank)
    }

    pub(crate) fn hit_atlas_galaxy(&self, bounds: Rect, x: f32, y: f32) -> Option<usize> {
        let cam = self.sky_camera();
        let mut best: Option<(usize, f32)> = None;
        for (i, g) in self.galaxies.iter().enumerate() {
            let Some(p) = cam.project_world(bounds, g.atlas_world_pos) else {
                continue;
            };
            let hit_r = (atlas_radius(g, p.scale) * 1.12).clamp(20., 82.);
            let d = (x - p.sx).hypot(y - p.sy);
            if d <= hit_r && best.is_none_or(|(_, bd)| d < bd) {
                best = Some((i, d));
            }
        }
        best.map(|(i, _)| i)
    }

    #[cfg(test)]
    pub(crate) fn neighbors(&self) -> &[NeighborStar] {
        &self.neighbors
    }

    pub(crate) fn neighbor(&self, index: usize) -> Option<&NeighborStar> {
        self.neighbors.get(index)
    }

    pub(crate) fn start_warp(&mut self, target_pos: [f32; 3], accent: Ink) {
        let len = (target_pos[0] * target_pos[0]
            + target_pos[1] * target_pos[1]
            + target_pos[2] * target_pos[2])
            .sqrt()
            .max(1e-4);
        self.warp = Some(WarpAnim {
            start: Instant::now(),
            dir: [target_pos[0] / len, target_pos[1] / len, target_pos[2] / len],
            accent,
        });
        self.trail_len = 0;
    }

    pub(crate) fn warp_progress(&self) -> Option<(f32, [f32; 3], Ink)> {
        let w = self.warp.as_ref()?;
        let t = w.start.elapsed().as_secs_f32() / WARP_DURATION;
        if t >= 1. {
            None
        } else {
            Some((t.clamp(0., 1.), w.dir, w.accent))
        }
    }

    pub(crate) fn start_atlas_transition(&mut self, to_atlas: bool) {
        let target = if to_atlas { 1. } else { 0. };
        let current = self.atlas_progress(!to_atlas);
        if (current - target).abs() < 1e-4 {
            self.atlas_anim = None;
            return;
        }
        self.atlas_anim = Some((current, target, Instant::now()));
    }

    pub(crate) fn atlas_progress(&self, target_atlas: bool) -> f32 {
        let Some((from, to, start)) = self.atlas_anim else {
            return if target_atlas { 1. } else { 0. };
        };
        let raw = (start.elapsed().as_secs_f32() / ATLAS_TRANSITION_DURATION).clamp(0., 1.);
        if raw >= 1. {
            to
        } else {
            from + (to - from) * ease_in_out_cubic(raw)
        }
    }

    pub(crate) fn atlas_animating(&self) -> bool {
        self.atlas_anim
            .is_some_and(|(_, _, start)| start.elapsed().as_secs_f32() < ATLAS_TRANSITION_DURATION)
    }

    pub(crate) fn active_camera(&self) -> Camera3D {
        if let Some((t, dir, _)) = self.warp_progress() {
            self.camera.with_parallax(0., 0., t, dir)
        } else {
            self.camera
        }
    }

    fn sky_camera(&self) -> Camera3D {
        let (wt, dir) = self
            .warp_progress()
            .map_or((0., [0.; 3]), |(t, d, _)| (t, d));
        self.camera
            .with_parallax(self.parallax[0], self.parallax[1], wt, dir)
    }

    pub(crate) fn update_parallax(&mut self, bounds: Rect, hover: Option<(f32, f32)>, locked: bool) {
        let now = Instant::now();
        let dt = self
            .last_parallax_time
            .replace(now)
            .map_or(0., |prev| now.duration_since(prev).as_secs_f32().clamp(0., 0.1));
        let target = if locked {
            [0., 0.]
        } else if let Some((hx, hy)) = hover {
            let half_w = (bounds.2 * 0.5).max(1.);
            let half_h = (bounds.3 * 0.5).max(1.);
            let nx = ((hx - (bounds.0 + half_w)) / half_w).clamp(-1., 1.);
            let ny = ((hy - (bounds.1 + half_h)) / half_h).clamp(-1., 1.);
            [nx, ny]
        } else {
            [0., 0.]
        };
        self.step_parallax(target, dt);
    }

    pub(crate) fn step_parallax(&mut self, target: [f32; 2], dt: f32) {
        if dt <= 1e-6 {
            return;
        }
        let clamped = [
            target[0].clamp(-PARALLAX_MAX_POS, PARALLAX_MAX_POS),
            target[1].clamp(-PARALLAX_MAX_POS, PARALLAX_MAX_POS),
        ];
        let substeps = (dt / (1. / 120.)).ceil().clamp(1., 16.) as usize;
        let h = dt / substeps as f32;
        let anchor_alpha = 1. - (-h / PARALLAX_ANCHOR_TAU).exp();
        let k = PARALLAX_OMEGA * PARALLAX_OMEGA;
        let c = 2. * PARALLAX_ZETA * PARALLAX_OMEGA;

        for _ in 0..substeps {
            for (axis, target) in clamped.iter().enumerate() {
                self.parallax_anchor[axis] +=
                    (target - self.parallax_anchor[axis]) * anchor_alpha;
                let disp = self.parallax_anchor[axis] - self.parallax[axis];
                let acc = k * disp - c * self.parallax_vel[axis];
                self.parallax_vel[axis] = (self.parallax_vel[axis] + acc * h)
                    .clamp(-PARALLAX_MAX_VEL, PARALLAX_MAX_VEL);
                self.parallax[axis] = (self.parallax[axis] + self.parallax_vel[axis] * h)
                    .clamp(-PARALLAX_MAX_POS, PARALLAX_MAX_POS);
            }
        }
    }

    pub(crate) fn push_trail(&mut self, xy: [f32; 2]) {
        let now = Instant::now();
        let should_push = self
            .last_trail_time
            .is_none_or(|prev| now.duration_since(prev).as_secs_f32() >= 0.022);
        if !should_push {
            return;
        }
        self.last_trail_time = Some(now);
        if self.trail_len > 0 {
            let last = self.trail[self.trail_len - 1];
            if (last[0] - xy[0]).hypot(last[1] - xy[1]) < 0.0025 {
                // Gently retract the tail when resting so no stale comet streak hangs frozen.
                if self.trail_len > 1 {
                    self.trail.copy_within(1..self.trail_len, 0);
                    self.trail_len -= 1;
                }
                return;
            }
        }
        if self.trail_len < TRAIL_CAP {
            self.trail[self.trail_len] = xy;
            self.trail_len += 1;
        } else {
            self.trail.copy_within(1..TRAIL_CAP, 0);
            self.trail[TRAIL_CAP - 1] = xy;
        }
    }

    pub(crate) fn hit_neighbor(&self, bounds: Rect, x: f32, y: f32) -> Option<usize> {
        self.neighbor_hover(bounds, x, y)
            .filter(|&(_, strength)| strength == 1.)
            .map(|(i, _)| i)
    }

    pub(super) fn neighbor_hover(&self, bounds: Rect, x: f32, y: f32) -> Option<(usize, f32)> {
        if self.outside_bank {
            if let Some(crate::ui::Hit::GalaxyPreset(i)) = self.targets.hit(x, y, true) {
                return Some((i, 1.));
            }
        }
        let cam = self.sky_camera();
        let mut best: Option<(usize, f32, f32)> = None;
        for (i, star) in self.neighbors.iter().enumerate() {
            let Some(p) = cam.project_world(bounds, star.world_pos) else {
                continue;
            };
            if p.sx < bounds.0 + 10.
                || p.sx > bounds.0 + bounds.2 - 10.
                || p.sy < bounds.1 + 10.
                || p.sy > bounds.1 + bounds.3 - 10.
            {
                continue;
            }
            let distance = (x - p.sx).hypot(y - p.sy);
            let strength = neighbor_strength(distance, star.similarity);
            if strength > 0. && best.is_none_or(|(_, prev, dist)| {
                strength > prev || (strength == prev && distance < dist)
            }) {
                best = Some((i, strength, distance));
            }
        }
        best.map(|(i, strength, _)| (i, strength))
    }

    pub(crate) fn in_active_field(&self, bounds: Rect, x: f32, y: f32) -> bool {
        let cam = self.active_camera();
        let Some(uv) = cam.unproject_ecliptic(bounds, x, y) else {
            return false;
        };
        let dx = (uv[0] - 0.5) * 2.;
        let dy = (uv[1] - 0.5) * 2.;
        // Generous rounded astrolabe envelope covering the full [0,1]x[0,1] square.
        uv[0] >= -0.07 && uv[0] <= 1.07 && uv[1] >= -0.07 && uv[1] <= 1.07 && dx.hypot(dy) <= 1.52
    }

    #[expect(clippy::too_many_arguments)]
    pub(crate) fn near_planet_3d(
        &self,
        bounds: Rect,
        pad: &Pad,
        bank: &Bank,
        gravity: &[f32; SLOTS.len()],
        amounts: &[f32; SLOTS.len()],
        x: f32,
        y: f32,
    ) -> Option<usize> {
        let cam = self.active_camera();
        let mut best: Option<(usize, f32)> = None;
        for (i, &uv) in pad.nodes.iter().enumerate() {
            let enabled = bank.slots[i].is_some() && !pad.disabled[i];
            let elev = planet_elevation(i, enabled, amounts[i], 0.);
            let well_y = well_elevation(uv, pad, bank, gravity, amounts);
            for y_try in [elev, well_y] {
                if let Some(p) = cam.project_orbit(bounds, uv, y_try) {
                    let r = (13. * (p.scale / 210.)).clamp(11., 22.);
                    let dist = (x - p.sx).hypot(y - p.sy);
                    if dist <= r && best.is_none_or(|(_, bd)| dist < bd) {
                        best = Some((i, dist));
                    }
                }
            }
        }
        best.map(|(i, _)| i)
    }

    pub(crate) fn nearest_path_node_3d(
        &self,
        bounds: Rect,
        pad: &Pad,
        x: f32,
        y: f32,
    ) -> Option<usize> {
        let cam = self.active_camera();
        pad.path
            .iter()
            .take(pad.count as usize)
            .enumerate()
            .filter_map(|(i, &v)| {
                let p = cam.project_orbit(bounds, v, 0.04)?;
                Some((i, (x - p.sx).hypot(y - p.sy)))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }
}

// -----------------------------------------------------------------------------
// Deterministic Hash & Preset Galaxy Coordinate Builder
// -----------------------------------------------------------------------------

fn fnv1a(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

fn hash_unit(seed: u64, salt: u64) -> f32 {
    let mut x = seed ^ salt.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    x ^= x >> 30;
    x = x.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^= x >> 31;
    ((x >> 40) as u32) as f32 / ((1u32 << 24) - 1) as f32
}

/// Spectral color for each of the 16 Tableau preset tags.
const TAG_COLORS: [Ink; 16] = [
    rgb(252, 142, 86),  // 0: Bass (molten amber)
    rgb(255, 118, 152), // 1: Lead (plasma rose)
    rgb(104, 198, 255), // 2: Pad (nebula cyan)
    rgb(244, 214, 118), // 3: Keys (warm gold)
    rgb(108, 238, 174), // 4: Pluck (emerald starlight)
    rgb(196, 134, 255), // 5: FX (ionized violet)
    rgb(250, 176, 88),  // 6: Brass (solar gold)
    rgb(168, 232, 255), // 7: Bell (ice blue)
    rgb(255, 224, 96),  // 8: Seq (pulsar yellow)
    rgb(122, 166, 255), // 9: Texture (deep cerulean)
    rgb(174, 218, 128), // 10: Hybrid (spectral lime)
    rgb(255, 156, 186), // 11: Expressive (aurora pink)
    rgb(142, 116, 246), // 12: Deep (abyssal indigo)
    rgb(248, 132, 108), // 13: Percussion (nova coral)
    rgb(92, 226, 232),  // 14: Cosmic (O-III teal)
    rgb(232, 206, 164), // 15: Real (warm starlight ivory)
];

pub(crate) fn tag_galaxy_color(tags: u16, seed: u64) -> Ink {
    let (mut r, mut g, mut b, mut count) = (0., 0., 0., 0.);
    for (i, &col) in TAG_COLORS.iter().enumerate() {
        if (tags & (1 << i)) != 0 {
            r += col.r;
            g += col.g;
            b += col.b;
            count += 1.;
        }
    }
    if count > 0. {
        Ink {
            r: (r / count).clamp(0., 1.),
            g: (g / count).clamp(0., 1.),
            b: (b / count).clamp(0., 1.),
            a: 1.,
        }
    } else {
        TAG_COLORS[(seed as usize) % TAG_COLORS.len()]
    }
}

/// Deterministic 3D coordinate in the abstract Tableau Galaxy for a preset.
fn preset_galaxy_coord(name: &str, bank_label: &str, tags: u16) -> [f32; 3] {
    let seed = fnv1a(name) ^ fnv1a(bank_label).rotate_left(17);
    let (mut gx, mut gy, mut gz, mut w) = (0., 0., 0., 0.);
    for i in 0..program::TAGS.len() {
        if (tags & (1 << i)) != 0 {
            let angle = (i as f32 / program::TAGS.len() as f32) * TAU;
            let arm_r = 2.2 + (i % 4) as f32 * 0.9;
            gx += angle.cos() * arm_r;
            gz += angle.sin() * arm_r;
            gy += ((i as f32 * 1.618).sin()) * 1.15;
            w += 1.;
        }
    }
    if w > 0. {
        gx /= w;
        gy /= w;
        gz /= w;
    }
    let bank_h = fnv1a(bank_label);
    let bank_ang = hash_unit(bank_h, 1) * TAU;
    gx += bank_ang.cos() * 0.85 + (hash_unit(seed, 2) - 0.5) * 2.2;
    gy += (hash_unit(bank_h, 3) - 0.5) * 0.65 + (hash_unit(seed, 4) - 0.5) * 1.5;
    gz += bank_ang.sin() * 0.85 + (hash_unit(seed, 5) - 0.5) * 2.2;
    [gx, gy, gz]
}

/// Elevation `y` that projects onto the vertical center of the screen at a given `z` depth
/// under the default camera pitch (`y = z * tan(DEFAULT_PITCH)`).
#[inline]
fn horizon_y(z: f32) -> f32 {
    z * DEFAULT_PITCH.tan()
}

fn build_galaxy_profiles(banks: &[PresetBank], all_entries: &[PresetEntry]) -> Vec<GalaxyProfile> {
    let mut profiles = Vec::with_capacity(banks.len());
    let golden_angle: f32 = 2.399_963_1;
    let total = banks.len().max(1) as f32;

    for (idx, bank) in banks.iter().enumerate() {
        let seed = fnv1a(bank.label()) ^ 0x4741_4c41_5859_u64;
        let matching: Vec<&PresetEntry> = match bank {
            PresetBank::All => all_entries.iter().collect(),
            PresetBank::Recents => all_entries
                .iter()
                .filter(|e| e.last_used.is_some())
                .collect(),
            PresetBank::Favourites => all_entries.iter().filter(|e| e.fav).collect(),
            _ => all_entries.iter().filter(|e| &e.bank == bank).collect(),
        };
        let count = matching.len();
        let mean_brightness = if count > 0 {
            matching.iter().map(|e| e.brightness).sum::<f32>() / count as f32
        } else {
            0.35 + hash_unit(seed, 5) * 0.45
        };

        let mut r_sum = 0.0f32;
        let mut g_sum = 0.0f32;
        let mut b_sum = 0.0f32;
        let mut w_sum = 0.0f32;
        for e in &matching {
            let col = tag_galaxy_color(e.tags, fnv1a(&e.key));
            r_sum += col.r;
            g_sum += col.g;
            b_sum += col.b;
            w_sum += 1.;
        }
        let tag_avg = if w_sum > 0. {
            Ink {
                r: (r_sum / w_sum).clamp(0., 1.),
                g: (g_sum / w_sum).clamp(0., 1.),
                b: (b_sum / w_sum).clamp(0., 1.),
                a: 1.,
            }
        } else {
            TAG_COLORS[(seed as usize) % TAG_COLORS.len()]
        };
        let bright_tint = brightness_ink(mean_brightness);
        let (primary_hue, secondary_hue, morphology) = match bank {
            PresetBank::Recents => (
                AQUA,
                rgb(138, 124, 255),
                GalaxyMorphology::RingNebula,
            ),
            PresetBank::Favourites => (
                GOLD,
                rgb(255, 134, 174),
                GalaxyMorphology::Spiral {
                    arms: 3,
                    twist: 3.1,
                },
            ),
            PresetBank::All => (
                SKY,
                rgb(186, 136, 255),
                GalaxyMorphology::BarredSpiral {
                    arms: 4,
                    bar_angle: 0.42,
                },
            ),
            _ => {
                let primary = mix_ink(tag_avg, bright_tint, 0.34);
                let secondary = mix_ink(
                    TAG_COLORS[((seed >> 8) as usize) % TAG_COLORS.len()],
                    primary,
                    0.35,
                );
                let morph = match seed % 4 {
                    0 => GalaxyMorphology::Spiral {
                        arms: 2 + ((seed >> 4) % 3) as u8,
                        twist: 2.3 + hash_unit(seed, 7) * 1.6,
                    },
                    1 => GalaxyMorphology::BarredSpiral {
                        arms: 2 + ((seed >> 6) % 2) as u8,
                        bar_angle: hash_unit(seed, 9) * PI,
                    },
                    2 => GalaxyMorphology::RingNebula,
                    _ => GalaxyMorphology::EllipticalCluster,
                };
                (primary, secondary, morph)
            }
        };

        // Organic 3D Intergalactic Supercluster placement:
        // Curved golden-angle cosmic filaments + brightness-tinted longitude (darker left, brighter right),
        // varied depth Z and elevation Y — strictly non-grid!
        let rank = idx as f32;
        let theta = rank * golden_angle + 0.62;
        let shell = if idx == 0 {
            0.0
        } else {
            0.85 + (rank / total).sqrt() * 2.15
        };
        let bright_bias_x = (mean_brightness - 0.5) * 1.65;
        let wx = theta.cos() * shell * 1.25 + bright_bias_x + (hash_unit(seed, 31) - 0.5) * 0.42;
        let wz = -1.1 - shell * 0.88 + theta.sin() * 0.92 + (hash_unit(seed, 33) - 0.5) * 0.55;
        let wy = horizon_y(wz)
            + theta.sin() * (0.48 + 0.45 * (rank / total).sqrt())
            + (hash_unit(seed, 37) - 0.5) * 0.58;

        profiles.push(GalaxyProfile {
            bank: bank.clone(),
            seed,
            morphology,
            primary_hue,
            secondary_hue,
            mean_brightness,
            preset_count: count,
            atlas_world_pos: [wx, wy, wz],
            tilt: (hash_unit(seed, 41) - 0.5) * 1.05,
        });
    }

    // 3D repulsion pass keeps galaxies comfortably separated along the cosmic filaments,
    // accounting for each galaxy's patch-count size factor.
    for _ in 0..10 {
        for i in 0..profiles.len() {
            for j in (i + 1)..profiles.len() {
                let a = profiles[i].atlas_world_pos;
                let b = profiles[j].atlas_world_pos;
                let dx = b[0] - a[0];
                let dy = b[1] - a[1];
                let dz = b[2] - a[2];
                let dist = (dx * dx + dy * dy + dz * dz).sqrt().max(1e-4);
                let min_sep =
                    1.15 + 0.34 * (profiles[i].size_factor() + profiles[j].size_factor());
                if dist < min_sep {
                    let push = (min_sep - dist) * 0.34 / dist;
                    profiles[i].atlas_world_pos[0] -= dx * push;
                    profiles[i].atlas_world_pos[1] -= dy * push * 0.72;
                    profiles[i].atlas_world_pos[2] -= dz * push * 0.65;
                    profiles[j].atlas_world_pos[0] += dx * push;
                    profiles[j].atlas_world_pos[1] += dy * push * 0.72;
                    profiles[j].atlas_world_pos[2] += dz * push * 0.65;
                }
            }
        }
    }
    profiles
}

fn build_neighbors(
    current_name: &str,
    patch_bank: Option<&PresetBank>,
    active_bank: &PresetBank,
    entries: &[PresetEntry],
) -> (Vec<NeighborStar>, bool) {
    struct Candidate {
        key: String,
        name: String,
        bank: PresetBank,
        source: PresetSource,
        tags: u16,
        fav: bool,
        brightness: f32,
        coord: [f32; 3],
    }

    let mut all: Vec<Candidate> = if !entries.is_empty() {
        entries
            .iter()
            .map(|e| Candidate {
                key: e.key.clone(),
                name: e.name.clone(),
                bank: e.bank.clone(),
                source: e.source.clone(),
                tags: e.tags,
                fav: e.fav,
                brightness: e.brightness,
                coord: preset_galaxy_coord(&e.name, e.bank.label(), e.tags),
            })
            .collect()
    } else if *active_bank == PresetBank::All {
        SHIPPED
            .iter()
            .enumerate()
            .map(|(idx, s)| {
                let tags = program::shipped_tags(s.name);
                Candidate {
                    key: s.name.to_owned(),
                    name: s.name.to_owned(),
                    bank: PresetBank::Factory(s.bank),
                    source: PresetSource::Shipped(idx),
                    tags,
                    fav: false,
                    brightness: program::shipped_brightness(idx),
                    coord: preset_galaxy_coord(s.name, s.bank, tags),
                }
            })
            .collect()
    } else {
        Vec::new()
    };

    // Match the full bank identity, including folders with identically named
    // patches. Recents and Favourites use membership in the unfiltered sky.
    let current = all.iter().position(|c| {
        c.name == current_name
            && (patch_bank == Some(&c.bank) || (patch_bank.is_none() && entries.is_empty()))
    });
    let outside_bank = *active_bank != PresetBank::All && current.is_none();
    let (cur_tags, cur_bank, cur_coord) = if let Some(i) = current {
        let c = all.remove(i);
        (c.tags, c.bank.label().to_owned(), c.coord)
    } else {
        let tags = program::shipped_tags(current_name);
        let bank = patch_bank.map_or("Tableau", PresetBank::label);
        (tags, bank.to_owned(), preset_galaxy_coord(current_name, bank, tags))
    };
    if all.is_empty() {
        return (Vec::new(), outside_bank);
    }

    // Score each candidate by tag overlap, bank kinship, and galactic coordinate distance.
    let mut scored: Vec<(usize, f32, f32)> = all
        .iter()
        .enumerate()
        .map(|(idx, c)| {
            let shared = (c.tags & cur_tags).count_ones() as f32;
            let union = (c.tags | cur_tags).count_ones().max(1) as f32;
            let jaccard = shared / union;
            let same_bank = if c.bank.label() == cur_bank { 0.25 } else { 0. };
            let fav_bonus = if c.fav { 0.12 } else { 0. };
            let dx = c.coord[0] - cur_coord[0];
            let dy = c.coord[1] - cur_coord[1];
            let dz = c.coord[2] - cur_coord[2];
            let raw_dist = (dx * dx + dy * dy + dz * dz).sqrt();
            let score = raw_dist * 0.45 - jaccard * 1.85 - same_bank - fav_bonus;
            (idx, score, (jaccard + same_bank * 0.6).clamp(0., 1.))
        })
        .collect();

    scored.sort_by(|a, b| a.1.total_cmp(&b.1));
    scored.truncate(MAX_NEIGHBORS);
    if outside_bank {
        scored.sort_by(|a, b| all[a.0].brightness.total_cmp(&all[b.0].brightness));
    }

    let min_b = scored
        .iter()
        .map(|&(idx, ..)| all[idx].brightness)
        .fold(1.0f32, f32::min);
    let max_b = scored
        .iter()
        .map(|&(idx, ..)| all[idx].brightness)
        .fold(0.0f32, f32::max);
    let span_b = (max_b - min_b).max(1e-4);

    // Place neighboring preset star systems across the 3D galaxy sky, aligning horizontal
    // longitude with Darker (left) -> Brighter (right) so the sky mirrors the piano below!
    let count = scored.len();
    let mut stars: Vec<NeighborStar> = Vec::with_capacity(count);
    for (rank, (idx, _, sim)) in scored.into_iter().enumerate() {
        let c = &all[idx];
        let seed = fnv1a(&c.key);
        let b_norm = ((c.brightness - min_b) / span_b).clamp(0., 1.);
        let jitter_a = hash_unit(seed, 11) - 0.5;
        let jitter_b = hash_unit(seed, 13) - 0.5;
        let (wx, wy, wz) = if outside_bank {
            // Fill the space normally reserved for the active system. Spread
            // the stars by brightness with a golden-ratio step between heights.
            let u = (rank as f32 + 0.5 + jitter_a * 0.44) / count as f32;
            let v = (rank as f32 * 0.618_034 + 0.5).fract();
            let depth = 1.2 + hash_unit(seed, 12) * 2.4;
            let scale = CAM_DIST + depth;
            let x = (u - 0.5) * 0.98 * scale;
            let y = (0.5 - v + jitter_b * 0.08) * 0.52 * scale;
            let (s, c) = DEFAULT_PITCH.sin_cos();
            (x, y * c - depth * s, -y * s - depth * c)
        } else {
            let frac = rank as f32 / MAX_NEIGHBORS as f32;
            let z = -(2.4 + frac * 5.2 + hash_unit(seed, 12) * 1.3);
            let depth_scale = (CAM_DIST - z * DEFAULT_PITCH.cos()) / CAM_DIST;
            let x = ((b_norm - 0.5) * 6.8 + jitter_a * 0.65) * (0.74 + 0.28 * depth_scale);
            let sky_lift = if x.abs() < 2.2 {
                1.42 + hash_unit(seed, 19) * 1.35
            } else {
                -0.55 + hash_unit(seed, 19) * 2.45 + jitter_b * 0.35
            };
            let y = horizon_y(z) + sky_lift * (0.70 + 0.30 * depth_scale);
            (x, y, z)
        };

        let dist_3d = (wx * wx + wy * wy + wz * wz).sqrt();
        let distance_ly = (1.6 + dist_3d * 1.85 + (1. - sim) * 3.8).max(1.2);
        let star_color = mix_ink(tag_galaxy_color(c.tags, seed), brightness_ink(b_norm), 0.38);
        stars.push(NeighborStar {
            key: c.key.clone(),
            name: c.name.clone(),
            bank: c.bank.clone(),
            source: c.source.clone(),
            tags: c.tags,
            fav: c.fav,
            brightness: c.brightness,
            world_pos: [wx, wy, wz],
            color: star_color,
            distance_ly,
            similarity: sim,
            micro_planets: 2 + (seed % 4) as u8,
            phase_seed: hash_unit(seed, 23) * TAU,
            ring_tilt: 0.28 + hash_unit(seed, 29) * 0.42,
        });
    }

    if outside_bank {
        return (stars, true);
    }

    // Repulsion pass keeps neighbor star systems nicely spaced in 3D.
    for _ in 0..5 {
        for i in 0..stars.len() {
            for j in (i + 1)..stars.len() {
                let dx = stars[j].world_pos[0] - stars[i].world_pos[0];
                let dy = stars[j].world_pos[1] - stars[i].world_pos[1];
                let dz = stars[j].world_pos[2] - stars[i].world_pos[2];
                let dist = (dx * dx + dy * dy + dz * dz).sqrt().max(1e-4);
                let min_sep = 1.45;
                if dist < min_sep {
                    let push = (min_sep - dist) * 0.36 / dist;
                    stars[i].world_pos[0] -= dx * push;
                    stars[i].world_pos[1] -= dy * push;
                    stars[i].world_pos[2] -= dz * push;
                    stars[j].world_pos[0] += dx * push;
                    stars[j].world_pos[1] += dy * push;
                    stars[j].world_pos[2] += dz * push;
                }
            }
        }
    }

    // Keep every neighbor star cleanly outside the central active solar system cone
    // (both in 3D heliosphere AND in sightline projection around the active astrolabe!).
    for s in &mut stars {
        let horiz = s.world_pos[0].hypot(s.world_pos[2]);
        if horiz < 2.25 && s.world_pos[1].abs() < 1.15 {
            let push = 2.35 / horiz.max(0.1);
            s.world_pos[0] *= push;
            s.world_pos[2] = s.world_pos[2].min(-1.5) * push.min(1.6);
        }
        // Check projection around the active solar system center in camera-normalized sightline.
        let depth_scale = (CAM_DIST - s.world_pos[2] * DEFAULT_PITCH.cos()).max(1.) / CAM_DIST;
        let nx = s.world_pos[0] / (1.88 * depth_scale);
        let ny = (s.world_pos[1] - horizon_y(s.world_pos[2])) / (1.18 * depth_scale);
        let ell = nx.hypot(ny);
        if ell < 1.0 {
            let scale = 1.08 / ell.max(0.15);
            s.world_pos[0] = nx * scale * 1.88 * depth_scale;
            s.world_pos[1] = horizon_y(s.world_pos[2]) + ny * scale * 1.18 * depth_scale;
        }
    }

    (stars, false)
}

// -----------------------------------------------------------------------------
// Gravitational Surface & Planet Helpers
// -----------------------------------------------------------------------------

fn gravity_falloff(dist: f32) -> f32 {
    if dist >= GRAVITY_RADIUS {
        return 0.;
    }
    let u = dist / GRAVITY_RADIUS;
    1. - u * u * (3. - 2. * u)
}

pub(crate) fn well_elevation(
    uv: [f32; 2],
    pad: &Pad,
    bank: &Bank,
    gravity: &[f32; SLOTS.len()],
    amounts: &[f32; SLOTS.len()],
) -> f32 {
    let mut depth = 0.;
    for (i, slot) in bank.slots.iter().enumerate() {
        if slot.is_some() && !pad.disabled[i] {
            let d = (uv[0] - pad.nodes[i][0]).hypot(uv[1] - pad.nodes[i][1]);
            let f = gravity_falloff(d);
            if f > 0. {
                let mass = 0.14 + 0.20 * gravity[i] + 0.18 * amounts[i];
                depth += mass * f * f;
            }
        }
    }
    -depth.min(0.46)
}

fn planet_elevation(slot: usize, enabled: bool, amount: f32, time: f32) -> f32 {
    if !enabled {
        return 0.05;
    }
    let bob = (time * (0.65 + slot as f32 * 0.14) + slot as f32 * 1.45).sin() * 0.018;
    0.13 + 0.09 * amount + bob
}

fn mix_ink(a: Ink, b: Ink, t: f32) -> Ink {
    let t = t.clamp(0., 1.);
    Ink {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

fn brighten(c: Ink, amount: f32) -> Ink {
    mix_ink(c, rgb(255, 255, 255), amount)
}

fn darken(c: Ink, amount: f32) -> Ink {
    mix_ink(c, rgb(6, 9, 18), amount)
}

// -----------------------------------------------------------------------------
// Low-level Vector Primitives (Raw-color Space Canvas)
// -----------------------------------------------------------------------------

fn screen_xy(d: &Draw, x: f32, y: f32) -> (f32, f32) {
    (d.ox + (x + d.offset_x) * d.s, d.oy + y * d.s)
}

#[expect(clippy::too_many_arguments)]
fn gas_plume(
    d: &mut Draw,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    angle: f32,
    core: Ink,
    mid: Ink,
) {
    if rx <= 1. || ry <= 1. || (core.a <= 1e-4 && mid.a <= 1e-4) {
        return;
    }
    let (sx, sy) = screen_xy(d, cx, cy);
    let r = rx * d.s;
    let y_scale = (ry / rx).max(0.06);
    let c0 = d.raw_color(core);
    let c1 = d.raw_color(mid);
    let c2 = tint(c1, 0.);
    let mut path = Path::new();
    path.circle(0., 0., r);
    let paint = Paint::radial_gradient_stops(0., 0., 0., r, [(0., c0), (0.44, c1), (1., c2)]);
    d.c.save();
    d.c.translate(sx, sy);
    if angle.abs() > 1e-4 {
        d.c.rotate(angle);
    }
    d.c.scale(1., y_scale);
    d.c.fill_path(&path, &paint);
    d.c.restore();
}

fn raw_circle(d: &mut Draw, cx: f32, cy: f32, r: f32, color: Ink, fill: bool, width: f32) {
    if r <= 0.1 || color.a <= 1e-4 {
        return;
    }
    let (sx, sy) = screen_xy(d, cx, cy);
    let mut path = Path::new();
    path.circle(sx, sy, r * d.s);
    let mut paint = Paint::color(d.raw_color(color));
    if fill {
        d.c.fill_path(&path, &paint);
    } else {
        paint.set_line_width(width * d.s);
        d.c.stroke_path(&path, &paint);
    }
}

fn raw_radial_glow(d: &mut Draw, cx: f32, cy: f32, r: f32, inner: Ink, mid: Ink) {
    if r <= 0.5 || inner.a <= 1e-4 {
        return;
    }
    let (sx, sy) = screen_xy(d, cx, cy);
    let sr = r * d.s;
    let c0 = d.raw_color(inner);
    let c1 = d.raw_color(mid);
    let mut path = Path::new();
    path.circle(sx, sy, sr);
    let paint =
        Paint::radial_gradient_stops(sx, sy, 0., sr, [(0., c0), (0.38, c1), (1., tint(c1, 0.))]);
    d.c.fill_path(&path, &paint);
}

fn raw_poly(d: &mut Draw, pts: &[(f32, f32)], color: Ink, width: f32) {
    if pts.len() < 2 || color.a <= 1e-4 {
        return;
    }
    let mut path = Path::new();
    for (i, &(x, y)) in pts.iter().enumerate() {
        let (sx, sy) = screen_xy(d, x, y);
        if i == 0 {
            path.move_to(sx, sy);
        } else {
            path.line_to(sx, sy);
        }
    }
    let mut paint = Paint::color(d.raw_color(color));
    paint.set_line_width(width * d.s);
    paint.set_line_cap(LineCap::Round);
    paint.set_line_join(LineJoin::Round);
    d.c.stroke_path(&path, &paint);
}

fn raw_line(d: &mut Draw, a: (f32, f32), b: (f32, f32), color: Ink, width: f32) {
    if color.a <= 1e-4 {
        return;
    }
    let (ax, ay) = screen_xy(d, a.0, a.1);
    let (bx, by) = screen_xy(d, b.0, b.1);
    let mut path = Path::new();
    path.move_to(ax, ay);
    path.line_to(bx, by);
    let mut paint = Paint::color(d.raw_color(color));
    paint.set_line_width(width * d.s);
    paint.set_line_cap(LineCap::Round);
    d.c.stroke_path(&path, &paint);
}

fn star_flare(d: &mut Draw, cx: f32, cy: f32, span: f32, color: Ink, anamorphic: f32) {
    if span <= 1. || color.a <= 1e-4 {
        return;
    }
    let (sx, sy) = screen_xy(d, cx, cy);
    let c = d.raw_color(color);
    let clear = tint(c, 0.);
    // Horizontal anamorphic streak
    let hx = span * anamorphic * d.s;
    let mut hpath = Path::new();
    hpath.move_to(sx - hx, sy);
    hpath.line_to(sx + hx, sy);
    let mut hpaint = Paint::linear_gradient_stops(
        sx - hx,
        sy,
        sx + hx,
        sy,
        [(0., clear), (0.5, c), (1., clear)],
    );
    hpaint.set_line_width(1.15 * d.s);
    d.c.stroke_path(&hpath, &hpaint);

    // Subtle vertical cross spike
    let vy = span * 0.58 * d.s;
    let mut vpath = Path::new();
    vpath.move_to(sx, sy - vy);
    vpath.line_to(sx, sy + vy);
    let mut vpaint = Paint::linear_gradient_stops(
        sx,
        sy - vy,
        sx,
        sy + vy,
        [(0., clear), (0.5, tint(c, c.a * 0.72)), (1., clear)],
    );
    vpaint.set_line_width(0.9 * d.s);
    d.c.stroke_path(&vpath, &vpaint);
}

// -----------------------------------------------------------------------------
// Main Cinematic 3D Expanded Orbit Renderer
// -----------------------------------------------------------------------------

pub(crate) struct GalaxyRenderInput<'a> {
    #[cfg(all(test, target_os = "macos"))]
    pub(in crate::ui) study: Option<study::View>,
    pub canvas: Rect,
    pub bounds: Rect,
    pub(in crate::ui) hud: workspace::Hud,
    pub solo: Option<usize>,
    pub galaxy_alpha: f32,
    pub browsing: bool,
    pub solar_alpha: f32,
    pub atlas_mode: bool,
    pub active_bank: &'a PresetBank,
    pub hovered_atlas: Option<usize>,
    pub dragging_bank: Option<usize>,
    pub patch: &'a Patch,
    pub bank: &'a Bank,
    pub pad: Pad,
    pub gravity: [f32; SLOTS.len()],
    pub amounts: [f32; SLOTS.len()],
    pub frame: &'a Frame,
    pub live_xy: [f32; 2],
    pub time: f32,
    pub preset_name: &'a str,
    pub preset_tags: u16,
    pub hovered_neighbor: Option<(usize, f32)>,
    pub hovered_planet: Option<usize>,
    pub axes_rects: Option<[Rect; 2]>,
    pub scope_wave: &'a [[f32; 2]],
    pub scope_opacity: f32,
    pub bold_font: Option<nih_plug_vizia::vizia::vg::FontId>,
    pub record_state: Option<RecordVisual>,
    pub hover_orbit_uv: Option<[f32; 2]>,
    pub ghost_orbit_xy: Option<[f32; 2]>,
}

impl GalaxyRenderInput<'_> {
    fn neighbor_strength(&self, index: usize) -> f32 {
        self.hovered_neighbor.filter(|&(i, _)| i == index).map_or(0., |(_, k)| k)
    }
}

pub(crate) fn draw_expanded_galaxy(
    d: &mut Draw,
    state: &mut GalaxyState,
    invader: &mut Invader,
    input: &GalaxyRenderInput<'_>,
    effects_layer: impl FnOnce(&mut Draw),
) {
    let canvas = input.canvas;
    let bounds = input.bounds;
    let light = d.light;
    let prev_alpha = d.alpha_mul;
    state.targets = Default::default();
    let sky_cam = state.sky_camera();
    let cam = state.active_camera();
    let show_system = !input.browsing && !input.atlas_mode && input.galaxy_alpha > 1e-4;
    if !show_system {
        state.flight = Default::default();
    }
    let flight = if show_system {
        state.flight.frame(input.solo, Instant::now())
    } else {
        None
    };
    #[cfg(all(test, target_os = "macos"))]
    let flight = match input.study {
        Some(study::View::Solo(i, step)) => Some((i, step as f32 / study::END as f32)),
        Some(_) => None,
        None => flight,
    };
    let audio_energy = input.frame.peak[0].max(input.frame.peak[1]).clamp(0., 1.);
    let warp_info = state.warp_progress();

    // Harmonize interstellar gas palette with the active dynamic bank galaxy + preset identity.
    let bank_profile = state.galaxy_profile(input.active_bank).cloned();
    let preset_seed = bank_profile.as_ref().map_or_else(
        || fnv1a(input.preset_name),
        |g| g.seed ^ fnv1a(input.preset_name),
    );
    let base_preset_tint = tag_galaxy_color(input.preset_tags, preset_seed);
    let preset_tint = bank_profile.as_ref().map_or(base_preset_tint, |g| {
        mix_ink(base_preset_tint, g.primary_hue, 0.56)
    });
    let active_scene_tint = {
        let (mut r, mut g, mut b, mut w) = (0., 0., 0., 0.);
        for (i, &amt) in input.amounts.iter().enumerate() {
            let wt = amt.max(0.);
            r += SCENE[i].r * wt;
            g += SCENE[i].g * wt;
            b += SCENE[i].b * wt;
            w += wt;
        }
        if w > 0.05 {
            mix_ink(
                preset_tint,
                Ink {
                    r: (r / w).clamp(0., 1.),
                    g: (g / w).clamp(0., 1.),
                    b: (b / w).clamp(0., 1.),
                    a: 1.,
                },
                (0.42 * w).min(0.48),
            )
        } else if let Some(prof) = &bank_profile {
            mix_ink(preset_tint, prof.secondary_hue, 0.25)
        } else {
            preset_tint
        }
    };

    d.scissor(canvas.0, canvas.1, canvas.2, canvas.3);
    d.alpha_mul = prev_alpha;

    // 1. Deep Cosmic Backdrop & Soft Full-Window Vignette (always visible across full window)
    draw_cosmic_backdrop(d, canvas, light, active_scene_tint, audio_energy);
    if let Some((_,amount))=flight {
        d.alpha_mul *= 1. - 0.45 * smoothstep(0., 1., amount);
    }

    // 2. Distant Galaxies & Far Starfield spanning the full plugin window
    draw_deep_sky(
        d,
        canvas,
        canvas,
        &sky_cam,
        light,
        input.time,
        warp_info,
        preset_seed,
    );

    // 3. Volumetric Interstellar Gases (Multi-layered Emission Nebulae + Dark Molecular Dust Lanes!)
    draw_interstellar_gases(
        d,
        canvas,
        &sky_cam,
        light,
        input.time,
        preset_tint,
        active_scene_tint,
        audio_energy,
        preset_seed,
    );

    // Continuous Solar (0.0) <-> Galaxy Atlas (1.0) ease-in-out zoom transition.
    let atlas_t = state.atlas_progress(input.atlas_mode).clamp(0., 1.);
    if !state.atlas_animating() {
        state.atlas_anim = None;
    }

    // 3a. Procedural active bank galaxy arms/ring signature floating in deep background.
    // During Solar -> Galaxy transition, this exact orb bridges seamlessly into the
    // active galaxy's Atlas orb so we literally zoom out of the galaxy we're inside.
    let active_world_pos = bank_profile
        .as_ref()
        .map_or([0., 0., -3.0], |g| g.atlas_world_pos);
    let atlas_anchor = sky_cam
        .project_world(bounds, active_world_pos)
        .map_or(
            (bounds.0 + bounds.2 * 0.5, bounds.1 + bounds.3 * 0.45),
            |p| (p.sx, p.sy),
        );
    if let Some(prof) = &bank_profile {
        if atlas_t <= 1e-4 {
            draw_procedural_galaxy_orb(
                d,
                bounds.0 + bounds.2 * 0.5,
                bounds.1 + bounds.3 * 0.45,
                bounds.2.min(bounds.3) * 0.52,
                prof,
                input.time,
                light,
                0.24 * input.galaxy_alpha.max(0.24),
                false,
                false,
            );
        }
    }

    // 3b. Merge audio-reactive effects backdrop directly into the cosmic sky & nebulae!
    d.alpha_mul = prev_alpha;
    effects_layer(d);
    d.scissor(canvas.0, canvas.1, canvas.2, canvas.3);

    #[cfg(all(test, target_os = "macos"))]
    if input.study == Some(study::View::Design) {
        d.alpha_mul = prev_alpha;
        d.reset_scissor();
        return;
    }
    if let Some((slot, amount)) = flight {
        d.alpha_mul *= input.galaxy_alpha;
        solo::draw(d, cam, input, slot, amount, state);
        d.alpha_mul = prev_alpha;
        d.reset_scissor();
        return;
    }

    if input.galaxy_alpha <= 1e-4 {
        // Near-plane bokeh dust & edge wisps still drift behind the editor for multi-layer depth.
        draw_foreground_dust(
            d,
            canvas,
            canvas,
            &sky_cam,
            light,
            input.time,
            active_scene_tint,
        );
        if let Some((t, _, accent)) = warp_info {
            draw_warp_effect(d, canvas, canvas, t, accent, light);
        }
        d.alpha_mul = prev_alpha;
        d.reset_scissor();
        return;
    }

    // 3c. Intergalactic Atlas layer (drawn whenever atlas_t > 0, zooming directly out of / into active galaxy)
    if atlas_t > 1e-4 {
        let zoom_in = 1. - atlas_t;
        let mut atlas_cam = sky_cam;
        // Center pan on active galaxy as we dive in, sweeping neighbor galaxies outward past edges.
        let pan_follow = 1. - smoothstep(0.05, 0.95, atlas_t);
        atlas_cam.pan = [
            sky_cam.pan[0] + (active_world_pos[0] - sky_cam.pan[0]) * pan_follow,
            sky_cam.pan[1] + (active_world_pos[1] - sky_cam.pan[1]) * pan_follow,
            sky_cam.pan[2] + (active_world_pos[2] - sky_cam.pan[2]) * pan_follow * 0.65,
        ];
        atlas_cam.zoom = sky_cam.zoom * (1. + zoom_in.powf(2.05) * 6.8);
        let label_alpha = smoothstep(0.62, 0.96, atlas_t);
        d.alpha_mul = prev_alpha * input.galaxy_alpha;
        draw_intergalactic_atlas(
            d,
            state,
            bounds,
            &atlas_cam,
            input,
            light,
            atlas_t,
            label_alpha,
        );
    }

    if atlas_t >= 0.999 {
        d.alpha_mul = prev_alpha;
        draw_foreground_dust(
            d,
            canvas,
            canvas,
            &sky_cam,
            light,
            input.time,
            active_scene_tint,
        );
        if let Some((t, _, accent)) = warp_info {
            draw_warp_effect(d, bounds, canvas, t, accent, light);
        }
        d.alpha_mul = prev_alpha;
        d.reset_scissor();
        return;
    }

    // Solar System layer recedes straight into the active galaxy's glowing core as atlas_t -> 1.
    let solar_fade = 1. - smoothstep(0.06, 0.66, atlas_t);
    let solar_label_fade = 1. - smoothstep(0.0, 0.34, atlas_t);
    let shift_t = atlas_t.powf(1.25);
    let solar_bounds = (
        bounds.0 + (atlas_anchor.0 - (bounds.0 + bounds.2 * 0.5)) * shift_t,
        bounds.1 + (atlas_anchor.1 - (bounds.1 + bounds.3 * 0.56)) * shift_t,
        bounds.2,
        bounds.3,
    );
    let zoom_out = 1. / (1. + atlas_t.powf(1.65) * 7.2);
    let mut solar_cam = cam;
    solar_cam.zoom = cam.zoom * zoom_out;
    let mut solar_sky_cam = sky_cam;
    solar_sky_cam.zoom = sky_cam.zoom * zoom_out;

    if solar_fade > 1e-3 {
        d.alpha_mul = prev_alpha * input.galaxy_alpha * input.solar_alpha * solar_fade;

        // 4. Midground Starfield & Nearby Presets behind our Solar System
        let center_cz = solar_cam
            .project_world(solar_bounds, [0., 0., 0.])
            .map_or(CAM_DIST, |p| p.cz);
        let mut projected_neighbors: Vec<(usize, Projected)> = state
            .neighbors
            .iter()
            .enumerate()
            .filter_map(|(i, s)| Some((i, solar_sky_cam.project_world(solar_bounds, s.world_pos)?)))
            .filter(|(_, p)| {
                if input.browsing {
                    return p.sx >= bounds.0 + 10.
                        && p.sx <= bounds.0 + bounds.2 - 10.
                        && p.sy >= bounds.1 + 10.
                        && p.sy <= bounds.1 + bounds.3 - 10.;
                }
                p.sx >= canvas.0 - 40.
                    && p.sx <= canvas.0 + canvas.2 + 40.
                    && p.sy >= canvas.1 - 40.
                    && p.sy <= canvas.1 + canvas.3 + 40.
            })
            .collect();
        // Back-to-front depth sort (larger cz = farther away).
        projected_neighbors.sort_by(|a, b| b.1.cz.total_cmp(&a.1.cz));

        // Faint constellation filaments between related nearby preset systems.
        draw_constellation_web(
            d,
            &state.neighbors,
            &projected_neighbors,
            solar_bounds,
            &solar_cam,
            input.hovered_neighbor.filter(|_| !input.browsing),
            light,
        );

        // Neighbor star systems farther than our active solar system.
        for &(idx, proj) in &projected_neighbors {
            if proj.cz > center_cz {
                draw_neighbor_system(
                    d,
                    &state.neighbors[idx],
                    proj,
                    input.time,
                    input.neighbor_strength(idx),
                    light,
                );
            }
        }

        if !input.browsing {
            // 5. Local Circumstellar Nebula Aura reacting to the 5 Scene Planets & Audio
            draw_circumstellar_glow(
                d,
                solar_bounds,
                &solar_cam,
                &input.pad,
                input.bank,
                &input.amounts,
                audio_energy,
                light,
            );

            // 6. Live Audio 3D Equatorial Waveform Ring
            draw_3d_audio_ring(
                d,
                solar_bounds,
                &solar_cam,
                input.scope_wave,
                input.scope_opacity,
                light,
            );

            // 7. 3D Warped Gravitational Spacetime Fabric & Ecliptic Astrolabe
            draw_spacetime_grid(
                d,
                solar_bounds,
                &solar_cam,
                &input.pad,
                input.bank,
                &input.gravity,
                &input.amounts,
                light,
            );

            // 7b. Rec Arm / Recording 3D ecliptic ring & reticle
            if let Some(rec) = input.record_state {
                draw_3d_record_overlay(
                    d,
                    solar_bounds,
                    &solar_cam,
                    rec,
                    input.hover_orbit_uv,
                    input.time,
                    light,
                );
            }

            // 8. 3D Central Star Beacon (Rest Origin)
            draw_central_star(
                d,
                solar_bounds,
                &solar_cam,
                &input.pad,
                input.bank,
                &input.gravity,
                &input.amounts,
                audio_energy,
                input.time,
                light,
            );

            // 9. 3D Recorded Orbit Trajectory Ribbon + Control Buoys
            draw_3d_orbit_path(
                d,
                solar_bounds,
                &solar_cam,
                &input.pad,
                input.bank,
                &input.gravity,
                &input.amounts,
                light,
            );

            // 9b. Live moving orbit ghost ring while manual override / Jump Speed return is active
            if let Some(ghost_xy) = input.ghost_orbit_xy {
                draw_3d_orbit_ghost(
                    d,
                    solar_bounds,
                    &solar_cam,
                    &input.pad,
                    input.bank,
                    &input.gravity,
                    &input.amounts,
                    ghost_xy,
                    input.live_xy,
                    light,
                );
            }

            // 10. Gravitational Energy Filaments linking active planets to the listener probe
            draw_gravity_tethers(
                d,
                solar_bounds,
                &solar_cam,
                &input.pad,
                input.bank,
                &input.gravity,
                &input.amounts,
                input.live_xy,
                input.time,
                light,
            );

            // 11. Depth-Sorted 3D Active Scene Planets, Per-Voice Probes, Listener Comet & 3D Invader
            draw_active_bodies_3d(d, state, invader, solar_bounds, &solar_cam, input, light);
        }

        // 12. Foreground Nearby Preset Systems (closer than active solar system center)
        for &(idx, proj) in &projected_neighbors {
            if proj.cz <= center_cz {
                draw_neighbor_system(
                    d,
                    &state.neighbors[idx],
                    proj,
                    input.time,
                    input.neighbor_strength(idx),
                    light,
                );
            }
        }

        // 14. Star-Chart Typography: Active Scene Labels & Nearby Preset Labels (Collision-Free)
        if solar_label_fade > 1e-3 {
            d.alpha_mul = prev_alpha * input.galaxy_alpha * input.solar_alpha * solar_label_fade;
            workspace::labels(
                d,
                solar_bounds,
                &solar_cam,
                state,
                &projected_neighbors,
                input,
            );
        }
    }

    // 13. Subtle Foreground Nebula Mist & Floating Bokeh Stardust (full-window depth layer)
    d.alpha_mul = prev_alpha;
    draw_foreground_dust(
        d,
        canvas,
        canvas,
        &sky_cam,
        light,
        input.time,
        active_scene_tint,
    );

    // 14b. Subtle radial zoom-speed streaks peaking at mid-transition
    let zoom_vel = (atlas_t * PI).sin().powi(2);
    if zoom_vel > 0.02 {
        let focus = (
            bounds.0 + bounds.2 * 0.5 + (atlas_anchor.0 - (bounds.0 + bounds.2 * 0.5)) * atlas_t,
            bounds.1 + bounds.3 * 0.5 + (atlas_anchor.1 - (bounds.1 + bounds.3 * 0.5)) * atlas_t,
        );
        let accent = bank_profile.as_ref().map_or(AQUA, |g| g.primary_hue);
        draw_zoom_streaks(d, canvas, focus, zoom_vel, accent, light);
    }

    // 15. Hyperspace Warp Streaks Overlay (when jumping between presets!)
    if let Some((t, _, accent)) = warp_info {
        draw_warp_effect(d, bounds, canvas, t, accent, light);
    }

    d.alpha_mul = prev_alpha;
    d.reset_scissor();
}

// -----------------------------------------------------------------------------
// Pass Implementations
// -----------------------------------------------------------------------------

fn draw_cosmic_backdrop(
    d: &mut Draw,
    canvas: Rect,
    light: bool,
    scene_tint: Ink,
    audio_energy: f32,
) {
    let (x, y, w, h) = canvas;
    let (sx, sy) = screen_xy(d, x, y);
    let sw = w * d.s;
    let sh = h * d.s;
    let mut bg_path = Path::new();
    bg_path.rect(sx, sy, sw, sh);

    if light {
        let top = mix_ink(rgb(220, 226, 238), scene_tint, 0.08);
        let mid = rgb(238, 240, 244);
        let bot = rgb(228, 226, 222);
        let paint = Paint::linear_gradient_stops(
            sx,
            sy,
            sx + sw * 0.2,
            sy + sh,
            [
                (0., d.raw_color(top)),
                (0.52, d.raw_color(mid)),
                (1., d.raw_color(bot)),
            ],
        );
        d.c.fill_path(&bg_path, &paint);
    } else {
        // Rich obsidian-indigo space canvas with subtle diagonal deep-space temperature gradient.
        let top_left = mix_ink(rgb(6, 9, 20), scene_tint, 0.06);
        let core = mix_ink(rgb(11, 14, 28), scene_tint, 0.08 + 0.04 * audio_energy);
        let bot_right = rgb(4, 6, 13);
        let paint = Paint::linear_gradient_stops(
            sx,
            sy,
            sx + sw,
            sy + sh,
            [
                (0., d.raw_color(top_left)),
                (0.46, d.raw_color(core)),
                (1., d.raw_color(bot_right)),
            ],
        );
        d.c.fill_path(&bg_path, &paint);

        // Soft cinematic corner vignette to frame the wide lens.
        let cx = sx + sw * 0.5;
        let cy = sy + sh * 0.52;
        let vr = sw.max(sh) * 0.64;
        let vig = Paint::radial_gradient_stops(
            cx,
            cy,
            vr * 0.35,
            vr,
            [
                (0., d.raw_color(tint(rgb(0, 0, 0), 0.))),
                (1., d.raw_color(tint(rgb(2, 3, 7), 0.58))),
            ],
        );
        d.c.fill_path(&bg_path, &vig);
    }
}

#[expect(clippy::too_many_arguments)]
fn draw_deep_sky(
    d: &mut Draw,
    bounds: Rect,
    canvas: Rect,
    cam: &Camera3D,
    light: bool,
    time: f32,
    warp: Option<(f32, [f32; 3], Ink)>,
    seed: u64,
) {
    // Distant galaxy groups & interacting spiral pairs in deep space (subtle Star Wars horizon feel).
    let galaxies = [
        // Upper-left binary spiral group
        ([-7.4, horizon_y(-14.5) + 3.6, -14.5], 40., 12.0, -0.34, rgb(172, 206, 255)),
        ([-6.1, horizon_y(-15.2) + 4.3, -15.2], 21., 6.8, 0.24, rgb(216, 186, 255)),
        ([-8.5, horizon_y(-16.8) + 2.8, -16.8], 15., 4.6, -0.52, rgb(148, 224, 252)),
        // Upper-right warm spiral cluster
        ([8.2, horizon_y(-15.5) + 3.1, -15.5], 34., 9.6, 0.38, rgb(255, 208, 156)),
        ([9.5, horizon_y(-16.4) + 2.3, -16.4], 18., 5.2, -0.18, rgb(255, 174, 198)),
        // Lower-left distant edge-on nebula pair
        ([-9.0, horizon_y(-16.2) - 2.5, -16.2], 26., 7.4, -0.22, rgb(208, 174, 255)),
        ([-7.7, horizon_y(-17.4) - 3.1, -17.4], 14., 4.2, 0.14, rgb(162, 210, 255)),
        // Far-right cyan galaxy group
        ([11.2, horizon_y(-15.0) - 1.2, -15.0], 31., 8.8, -0.28, rgb(146, 224, 252)),
        ([10.1, horizon_y(-17.2) - 2.2, -17.2], 16., 5.0, 0.42, rgb(246, 214, 152)),
    ];
    d.c.save();
    if !light {
        d.c.global_composite_operation(CompositeOperation::Lighter);
    }
    let slow_sway = (time * 0.035).sin() * 0.08;
    let mut group_pts: [Option<(f32, f32, Ink)>; 9] = [None; 9];
    for (idx, &(pos, rx, ry, ang, col)) in galaxies.iter().enumerate() {
        let drifted = [
            pos[0] + slow_sway * if idx % 2 == 0 { 1. } else { -0.7 },
            pos[1] + (time * 0.028 + idx as f32).cos() * 0.05,
            pos[2],
        ];
        if let Some(p) = cam.project_world(bounds, drifted) {
            let s = (p.scale / 55.).clamp(0.55, 1.85);
            let a = if light { 0.27 } else { 0.36 };
            let gc = if light { darken(col, 0.36) } else { col };
            let rot = ang + slow_sway * 0.15;
            gas_plume(
                d,
                p.sx,
                p.sy,
                rx * s,
                ry * s,
                rot,
                tint(gc, a * 1.15),
                tint(gc, a * 0.38),
            );
            gas_plume(
                d,
                p.sx,
                p.sy,
                rx * 0.55 * s,
                ry * 0.45 * s,
                rot,
                tint(if light { gc } else { rgb(255, 248, 232) }, a * 1.35),
                tint(gc, a * 0.30),
            );
            raw_circle(
                d,
                p.sx,
                p.sy,
                1.7 * s,
                tint(if light { gc } else { rgb(255, 252, 244) }, a * 2.2),
                true,
                1.,
            );
            group_pts[idx] = Some((p.sx, p.sy, gc));
        }
    }
    // Faint tidal bridges linking paired distant galaxies inside each group.
    for (a_i, b_i) in [(0, 1), (0, 2), (3, 4), (5, 6), (7, 8)] {
        if let (Some((ax, ay, ac)), Some((bx, by, bc))) = (group_pts[a_i], group_pts[b_i]) {
            let mid_col = mix_ink(ac, bc, 0.5);
            let mx = (ax + bx) * 0.5;
            let my = (ay + by) * 0.5 - 6.;
            let pts = [
                (ax, ay),
                (ax * 0.5 + mx * 0.5, ay * 0.5 + my * 0.5),
                (mx, my),
                (bx * 0.5 + mx * 0.5, by * 0.5 + my * 0.5),
                (bx, by),
            ];
            raw_poly(d, &pts, tint(mid_col, if light { 0.08 } else { 0.13 }), 1.2);
        }
    }

    // Multi-depth interstellar starfield (520 stratified stars spanning z = -2.4..-25.5).
    let spectral_dark = [
        rgb(172, 212, 255),
        rgb(242, 247, 255),
        rgb(255, 230, 182),
        rgb(255, 188, 148),
        rgb(142, 236, 252),
    ];
    let spectral_light = [
        rgb(38, 74, 146),
        rgb(54, 66, 88),
        rgb(148, 96, 34),
        rgb(156, 62, 74),
        rgb(24, 114, 138),
    ];
    let palette = if light { &spectral_light } else { &spectral_dark };
    let (center_x, center_y) = (bounds.0 + bounds.2 * 0.5, bounds.1 + bounds.3 * 0.54);
    let warp_stretch = warp.map_or(0., |(t, _, _)| ((1. - t) * (t * PI).sin()).max(0.) * 42.);

    // Batch dim background stars by spectral class into 5 draw calls for high FPS.
    let mut batches: [Path; 5] = std::array::from_fn(|_| Path::new());
    for i in 0..520u64 {
        let st_seed = seed.wrapping_add(i.wrapping_mul(0x517c_c1b7_2722_0a95));
        let u1 = hash_unit(st_seed, 1);
        let u2 = hash_unit(st_seed, 2);
        let u3 = hash_unit(st_seed, 3);
        let u4 = hash_unit(st_seed, 4);

        // Concentrate ~62% of stars inside the sweeping diagonal Milky Way gas ridge
        // with deeper z-stratification and subtle parallax drift.
        let in_band = i % 10 < 6;
        let z = -(2.4 + u3.powf(1.15) * 23.2);
        let depth_span = (CAM_DIST - z * DEFAULT_PITCH.cos()) / CAM_DIST;
        let drift_rate = (0.012 + 0.025 * (1. - u3)) * depth_span;
        let x = (u1 - 0.50) * 14.8 * depth_span + (time * drift_rate + u2 * TAU).sin() * 0.09;
        // Diagonal galactic band running from lower-left (-x, -y) to upper-right (+x, +y).
        let band_slope = 0.24 * x + 0.22 * depth_span;
        let spread = if in_band { 1.55 } else { 6.2 } * depth_span;
        let y = horizon_y(z)
            + band_slope
            + (u2 - 0.5) * spread
            + (time * drift_rate * 0.8 + u1 * TAU).cos() * 0.06;

        let Some(p) = cam.project_world(bounds, [x, y, z]) else {
            continue;
        };
        if p.sx < canvas.0 - 4.
            || p.sx > canvas.0 + canvas.2 + 4.
            || p.sy < canvas.1 - 4.
            || p.sy > canvas.1 + canvas.3 + 4.
        {
            continue;
        }
        let depth_fade = (1. - (p.cz - 3.5) / 26.).clamp(0.18, 1.);
        let twinkle = 0.74 + 0.26 * (time * (0.9 + u4 * 2.5) + u1 * TAU).sin();
        let spec_idx = (i as usize) % 5;
        let radius = (0.42 + u4.powi(4) * 2.15) * (0.52 + 0.64 * depth_fade);

        if warp_stretch > 1.2 {
            let dx = p.sx - center_x;
            let dy = p.sy - center_y;
            let dlen = dx.hypot(dy).max(1.);
            let streak = warp_stretch * depth_fade * (0.4 + 0.6 * u4);
            let col = tint(palette[spec_idx], (0.30 + 0.55 * depth_fade) * twinkle);
            raw_line(
                d,
                (p.sx, p.sy),
                (p.sx + (dx / dlen) * streak, p.sy + (dy / dlen) * streak),
                col,
                radius * 0.9,
            );
            continue;
        }

        if radius > 1.62 {
            let col = palette[spec_idx];
            let alpha = (0.55 + 0.42 * depth_fade) * twinkle * if light { 0.78 } else { 1. };
            raw_radial_glow(
                d,
                p.sx,
                p.sy,
                radius * 5.8,
                tint(col, alpha * 0.46),
                tint(col, alpha * 0.11),
            );
            raw_circle(
                d,
                p.sx,
                p.sy,
                radius,
                tint(if light { col } else { brighten(col, 0.58) }, alpha),
                true,
                1.,
            );
            if radius > 1.92 {
                star_flare(d, p.sx, p.sy, radius * 6.2, tint(col, alpha * 0.52), 1.85);
            }
        } else {
            let (sx, sy) = screen_xy(d, p.sx, p.sy);
            batches[spec_idx].circle(sx, sy, radius * d.s);
        }
    }

    for (i, path) in batches.iter().enumerate() {
        let base_a = if light { 0.46 } else { 0.68 };
        let col = d.raw_color(tint(palette[i], base_a));
        d.c.fill_path(path, &Paint::color(col));
    }
    d.c.restore();
}

#[expect(clippy::too_many_arguments)]
fn draw_interstellar_gases(
    d: &mut Draw,
    bounds: Rect,
    cam: &Camera3D,
    light: bool,
    time: f32,
    preset_tint: Ink,
    scene_tint: Ink,
    audio_energy: f32,
    seed: u64,
) {
    // Cinematic James-Webb / Interstellar emission nebula palette harmonized with the current sound.
    let col_indigo = mix_ink(rgb(42, 54, 168), preset_tint, 0.18);
    let col_cyan = mix_ink(rgb(24, 186, 224), scene_tint, 0.24);
    let col_teal = mix_ink(rgb(36, 206, 178), scene_tint, 0.20);
    let col_rose = mix_ink(rgb(228, 68, 138), preset_tint, 0.24);
    let col_gold = mix_ink(rgb(252, 172, 74), scene_tint, 0.26);
    let col_violet = mix_ink(rgb(148, 68, 228), preset_tint, 0.22);

    let breath = 1. + 0.12 * audio_energy + 0.045 * (time * 0.30).sin();
    let drift_a = (time * 0.07).sin() * 0.04;
    let drift_b = (time * 0.10).cos() * 0.035;

    // Helper: place a nebula cloud in true 3D relative to the camera's sightline `horizon_y(z)`
    // so the diagonal galactic band sweeps dramatically across the entire widescreen frame!
    let at = |x: f32, y_rel: f32, z: f32| [x, horizon_y(z) + y_rel, z];

    // 16 sweeping volumetric nebula gas clouds along a curved diagonal Milky Way spine
    // (lower-left -> galactic starburst behind upper-center -> sweeping upper-right nebula cliffs!).
    // Tuple: (3D pos, rx_world, ry_world, tilt_angle, color, opacity_weight)
    let clouds: [([f32; 3], f32, f32, f32, Ink, f32); 16] = [
        // Deep galactic spine (rich indigo & amethyst foundation)
        (at(-7.4, -1.6, -10.8), 5.8, 2.5, -0.34 + drift_a, col_indigo, 0.36),
        (at(-3.6, -0.1, -11.4), 6.4, 2.8, -0.30 - drift_b, col_violet, 0.34),
        (at(1.2, 1.2, -11.2), 6.2, 2.7, -0.26 + drift_a, col_indigo, 0.36),
        (at(6.2, 2.2, -10.6), 5.6, 2.4, -0.22 - drift_a, col_violet, 0.34),
        // Sweeping O-III Cyan & Teal ionized gas curtains
        (at(-5.8, 0.4, -8.8), 4.2, 1.75, -0.40 + drift_b, col_cyan, 0.34),
        (at(-1.2, 2.1, -9.2), 4.6, 1.65, -0.24 + drift_a, col_cyan, 0.32),
        (at(4.4, 1.8, -8.6), 4.1, 1.60, -0.32 - drift_b, col_teal, 0.32),
        (at(6.8, -1.4, -8.4), 3.6, 1.55, 0.24 + drift_a, col_cyan, 0.24),
        // Hydrogen-Alpha Rose & Magenta emission clouds
        (at(-5.4, -1.9, -8.2), 3.7, 1.55, -0.36 + drift_a, col_rose, 0.30),
        (at(-2.2, 1.1, -8.6), 4.0, 1.50, -0.28 - drift_b, col_rose, 0.28),
        (at(2.8, 2.4, -8.8), 4.3, 1.60, -0.38 - drift_a, col_rose, 0.32),
        (at(5.6, 0.6, -8.2), 3.5, 1.45, -0.18 + drift_b, col_rose, 0.25),
        // Warm Golden-Amber starburst core & sunlit dust edges
        (at(-3.4, -0.6, -7.8), 3.2, 1.25, -0.32 - drift_b, col_gold, 0.28),
        (at(0.6, 1.6, -8.0), 3.6, 1.35, -0.26 + drift_a, col_gold, 0.30),
        (at(4.2, 2.3, -7.8), 3.1, 1.20, -0.40 + drift_b, col_gold, 0.26),
        (at(-6.2, 2.4, -9.4), 3.4, 1.40, 0.18 - drift_a, col_violet, 0.24),
    ];

    // Pass A0: Deep far-plane Milky Way core haze (z = -15..-18) for extra parallax depth.
    d.c.save();
    if !light {
        d.c.global_composite_operation(CompositeOperation::Lighter);
    }
    let far_drift_x = (time * 0.032).sin() * 0.22;
    let far_drift_y = (time * 0.025).cos() * 0.14;
    for &(pos, rw, rh, ang, base_col, op) in &[
        (at(-6.8 + far_drift_x, -1.4 + far_drift_y, -16.8), 9.0, 3.6, -0.32, col_indigo, 0.22),
        (at(-0.8 + far_drift_x * 0.8, 0.9 - far_drift_y, -17.5), 10.2, 4.0, -0.28, col_gold, 0.18),
        (at(5.8 - far_drift_x, 2.2 + far_drift_y, -16.4), 8.8, 3.5, -0.24, col_cyan, 0.20),
    ] {
        if let Some(p) = cam.project_world(bounds, pos) {
            let rx = (rw * p.scale).clamp(50., 680.);
            let ry = (rh * p.scale).clamp(26., 340.);
            let a = op * breath * if light { 0.45 } else { 0.85 };
            let c = if light { darken(base_col, 0.14) } else { base_col };
            gas_plume(d, p.sx, p.sy, rx, ry, ang, tint(c, a * 0.68), tint(c, a * 0.20));
        }
    }
    d.c.restore();

    // Pass A: Broad luminous emission nebulae (additive in dark mode, rich watercolor wash in light).
    d.c.save();
    if !light {
        d.c.global_composite_operation(CompositeOperation::Lighter);
    }
    for (idx, &(pos, rw, rh, ang, base_col, weight)) in clouds.iter().enumerate() {
        let jitter_x = (hash_unit(seed, idx as u64 * 3 + 7) - 0.5) * 0.85;
        let jitter_y = (hash_unit(seed, idx as u64 * 3 + 8) - 0.5) * 0.55;
        let p_world = [pos[0] + jitter_x, pos[1] + jitter_y, pos[2]];
        let Some(p) = cam.project_world(bounds, p_world) else {
            continue;
        };
        let rx = (rw * p.scale).clamp(32., 560.);
        let ry = (rh * p.scale).clamp(20., 320.);
        let a = weight * breath * if light { 0.62 } else { 0.88 };
        let col = if light { darken(base_col, 0.12) } else { base_col };

        // Primary billowing gas cloud
        gas_plume(
            d,
            p.sx,
            p.sy,
            rx,
            ry,
            ang,
            tint(col, a * 0.64),
            tint(col, a * 0.26),
        );
        // Secondary sheared plume for organic turbulent cosmic cloud structure
        let lobe_ang = ang + 0.52;
        let ox = ang.cos() * rx * 0.28;
        let oy = ang.sin() * rx * 0.28;
        gas_plume(
            d,
            p.sx + ox,
            p.sy + oy,
            rx * 0.74,
            ry * 0.56,
            lobe_ang,
            tint(brighten(col, 0.14), a * 0.44),
            tint(col, a * 0.16),
        );
        // Third soft offset curl lobe to break up elliptical symmetry into natural billowing clouds
        let curl_ang = ang - 0.36;
        gas_plume(
            d,
            p.sx - ox * 0.65,
            p.sy - oy * 0.45 + ry * 0.18,
            rx * 0.68,
            ry * 0.48,
            curl_ang,
            tint(brighten(col, 0.18), a * 0.34),
            tint(col, a * 0.12),
        );
    }
    // Subtle outer corner ambient cosmic mist so all 4 full-window corners stay richly dimensional
    // even during wide elastic parallax swings.
    for &(pos, rw, rh, ang, col, op) in &[
        (at(-9.6, 3.0, -10.5), 5.0, 2.5, -0.20, col_indigo, 0.24),
        (at(-9.8, -2.2, -9.8), 4.6, 2.2, -0.28, col_rose, 0.20),
        (at(7.6, -2.8, -10.2), 4.6, 2.3, 0.26, col_teal, 0.20),
        (at(10.2, 1.8, -10.4), 5.2, 2.6, -0.24, col_violet, 0.26),
        (at(10.8, -0.8, -9.2), 4.4, 2.1, -0.16, col_cyan, 0.24),
        (at(9.4, 2.8, -8.8), 4.0, 1.8, -0.30, col_rose, 0.22),
    ] {
        if let Some(p) = cam.project_world(bounds, pos) {
            let rx = (rw * p.scale).clamp(40., 460.);
            let ry = (rh * p.scale).clamp(24., 260.);
            let a = op * breath * if light { 0.52 } else { 0.85 };
            gas_plume(d, p.sx, p.sy, rx, ry, ang, tint(col, a * 0.7), tint(col, a * 0.2));
        }
    }
    d.c.restore();

    // Pass B: Sculpted Dark Molecular Dust Lanes (Bok globules & dark absorbing canyons!)
    // Painted in SourceOver right across the glowing gas clouds to create deep backlit volumetric relief!
    let dust_col = if light {
        rgb(234, 237, 244)
    } else {
        rgb(3, 5, 11)
    };
    let dust_lanes: [([f32; 3], f32, f32, f32, f32); 10] = [
        (at(-6.2, -1.0, -8.2), 3.4, 0.90, -0.34, 0.62),
        (at(-3.2, 0.1, -8.4), 3.2, 0.82, -0.30, 0.66),
        (at(-0.2, 1.0, -8.2), 3.5, 0.88, -0.28, 0.60),
        (at(2.8, 1.7, -8.0), 3.4, 0.84, -0.30, 0.64),
        (at(5.6, 1.9, -7.8), 3.0, 0.78, -0.24, 0.56),
        (at(-4.5, -1.6, -7.2), 2.5, 0.70, -0.44, 0.52),
        (at(1.8, 0.6, -7.6), 2.4, 0.66, -0.20, 0.48),
        (at(-1.8, 1.9, -8.6), 2.6, 0.68, -0.38, 0.54),
        (at(4.8, -0.6, -7.4), 2.3, 0.64, 0.16, 0.44),
        (at(-6.8, 1.4, -8.8), 2.6, 0.72, -0.18, 0.46),
    ];
    for (idx, &(pos, rw, rh, ang, op)) in dust_lanes.iter().enumerate() {
        let wobble = (time * 0.055 + idx as f32 * 0.9).sin() * 0.04;
        let Some(p) = cam.project_world(bounds, pos) else {
            continue;
        };
        let rx = (rw * p.scale).clamp(22., 340.);
        let ry = (rh * p.scale).clamp(12., 130.);
        let alpha = op * if light { 0.40 } else { 1. };
        gas_plume(
            d,
            p.sx,
            p.sy,
            rx,
            ry,
            ang + wobble,
            tint(dust_col, alpha),
            tint(dust_col, alpha * 0.45),
        );
    }

    // Pass C: Soft Ionization Rims & Luminous Cloud Ridges spilling from behind the dark dust!
    d.c.save();
    if !light {
        d.c.global_composite_operation(CompositeOperation::Lighter);
    }
    let filaments: [([f32; 3], f32, f32, f32, Ink, f32); 9] = [
        (at(-5.2, 0.2, -7.6), 2.7, 0.72, -0.36, brighten(col_cyan, 0.22), 0.22),
        (at(-2.2, 1.2, -7.8), 2.5, 0.68, -0.30, brighten(col_gold, 0.20), 0.24),
        (at(0.9, 1.8, -7.7), 2.9, 0.74, -0.26, brighten(col_rose, 0.20), 0.22),
        (at(3.9, 2.2, -7.5), 2.6, 0.68, -0.32, brighten(col_cyan, 0.20), 0.21),
        (at(5.8, 0.7, -7.2), 2.2, 0.64, -0.18, brighten(col_gold, 0.18), 0.19),
        (at(-4.2, -1.6, -7.0), 2.3, 0.66, -0.40, brighten(col_rose, 0.18), 0.19),
        (at(-0.4, 0.4, -7.4), 2.5, 0.76, -0.24, brighten(scene_tint, 0.22), 0.18),
        (at(5.2, -1.3, -7.1), 2.1, 0.62, 0.22, brighten(col_teal, 0.18), 0.17),
        (at(-6.0, 2.0, -8.2), 2.3, 0.68, -0.22, brighten(col_violet, 0.22), 0.19),
    ];
    for &(pos, rw, rh, ang, col, op) in &filaments {
        let Some(p) = cam.project_world(bounds, pos) else {
            continue;
        };
        let rx = (rw * p.scale).clamp(24., 320.);
        let ry = (rh * p.scale).clamp(16., 130.);
        let alpha = op * breath * if light { 0.56 } else { 0.90 };
        let c = if light { darken(col, 0.24) } else { col };
        gas_plume(
            d,
            p.sx,
            p.sy,
            rx,
            ry,
            ang,
            tint(c, alpha),
            tint(c, alpha * 0.28),
        );
    }
    d.c.restore();
}

fn neighbor_strength(distance: f32, similarity: f32) -> f32 {
    let radius = (11. + 7. * similarity).clamp(11., 20.);
    if distance <= radius {
        1.
    } else {
        0.5 * (1. - smoothstep(0., 48., distance - radius))
    }
}

fn draw_constellation_web(
    d: &mut Draw,
    neighbors: &[NeighborStar],
    projected: &[(usize, Projected)],
    bounds: Rect,
    cam: &Camera3D,
    hovered: Option<(usize, f32)>,
    light: bool,
) {
    // Build fast screen-position lookup for projected neighbors.
    let mut screen_pos: [Option<(f32, f32, f32)>; MAX_NEIGHBORS] = [None; MAX_NEIGHBORS];
    for &(idx, p) in projected {
        if idx < MAX_NEIGHBORS {
            screen_pos[idx] = Some((p.sx, p.sy, p.cz));
        }
    }

    // Subtle galactic filaments linking each top neighbor to its closest spatial peer.
    let link_count = neighbors.len().min(14);
    for i in 0..link_count {
        let Some((ax, ay, _)) = screen_pos[i] else {
            continue;
        };
        let mut nearest: Option<(usize, f32)> = None;
        for j in (i + 1)..link_count {
            if screen_pos[j].is_none() {
                continue;
            }
            let dx = neighbors[i].world_pos[0] - neighbors[j].world_pos[0];
            let dy = neighbors[i].world_pos[1] - neighbors[j].world_pos[1];
            let dz = neighbors[i].world_pos[2] - neighbors[j].world_pos[2];
            let dist = (dx * dx + dy * dy + dz * dz).sqrt();
            if dist < 4.6 && nearest.is_none_or(|(_, bd)| dist < bd) {
                nearest = Some((j, dist));
            }
        }
        if let Some((j, _)) = nearest {
            if let Some((bx, by, _)) = screen_pos[j] {
                let hot = hovered.filter(|&(idx, _)| idx == i || idx == j).map_or(0., |(_, k)| k);
                let col = mix_ink(neighbors[i].color, neighbors[j].color, 0.5);
                let alpha = if light { 0.13 + 0.29 * hot } else { 0.10 + 0.26 * hot };
                raw_line(
                    d,
                    (ax, ay),
                    (bx, by),
                    tint(if light { darken(col, 0.38) } else { col }, alpha),
                    0.75 + 0.40 * hot,
                );
            }
        }
    }

    // When hovering a nearby preset star, illuminate a curved navigation vector from our core!
    if let Some((hi, strength)) = hovered {
        if let (Some((tx, ty, _)), Some(origin)) =
            (screen_pos.get(hi).copied().flatten(), cam.project_world(bounds, [0., 0.08, 0.]))
        {
            let star = &neighbors[hi];
            let col = if light {
                darken(star.color, 0.32)
            } else {
                brighten(star.color, 0.18)
            };
            let mx = (origin.sx + tx) * 0.5;
            let my = (origin.sy + ty) * 0.5 - 24.;
            let mut pts = [(0., 0.); 17];
            for (k, pt) in pts.iter_mut().enumerate() {
                let u = k as f32 / 16.;
                let inv = 1. - u;
                *pt = (
                    inv * inv * origin.sx + 2. * inv * u * mx + u * u * tx,
                    inv * inv * origin.sy + 2. * inv * u * my + u * u * ty,
                );
            }
            raw_poly(d, &pts, tint(col, 0.45 * strength), 1.35);
            raw_poly(d, &pts, tint(col, 0.14 * strength), 4.5);
        }
    }
}

fn draw_neighbor_system(
    d: &mut Draw,
    star: &NeighborStar,
    proj: Projected,
    time: f32,
    hover: f32,
    light: bool,
) {
    let blend = |base: f32, full: f32| base + hover * (full - base);
    let alpha = d.alpha_mul;
    let depth_scale = (proj.scale / 145.).clamp(0.42, 1.45);
    let col = if light {
        darken(star.color, 0.32)
    } else {
        star.color
    };
    let brightness = (0.45 + 0.55 * star.similarity).clamp(0.45, 1.);

    d.c.save();
    if !light {
        d.c.global_composite_operation(CompositeOperation::Lighter);
    }

    // Soft circumstellar nebula haze around the preset star.
    let hover_pulse = 0.72 + 0.28 * (time * 2.8 + star.phase_seed).sin();
    let glow_r = blend(19., 48. * (0.94 + 0.10 * hover_pulse)) * depth_scale;
    raw_radial_glow(
        d,
        proj.sx,
        proj.sy,
        glow_r,
        tint(col, blend(0.24, 0.56) * brightness),
        tint(col, blend(0.07, 0.22) * brightness),
    );
    // Localized hover atmosphere: expanding ripple rings & ambient stardust halo around the star
    // (purely local visual energy; never shifts the camera).
    if hover > 0. {
        d.alpha_mul = alpha * hover;
        let field_r = 68. * depth_scale;
        gas_plume(
            d,
            proj.sx,
            proj.sy,
            field_r,
            field_r * 0.72,
            time * 0.22 + star.phase_seed,
            tint(col, if light { 0.16 } else { 0.24 }),
            tint(brighten(col, 0.35), if light { 0.04 } else { 0.07 }),
        );
        for wave in 0..2 {
            let phase = (time * 0.68 + wave as f32 * 0.5).fract();
            let wr = (14. + phase * 48.) * depth_scale;
            let wa = (1. - phase).powi(2) * if light { 0.42 } else { 0.54 };
            raw_circle(d, proj.sx, proj.sy, wr, tint(brighten(col, 0.35), wa), false, 1.15);
        }
        for spark in 0..6u64 {
            let ang = star.phase_seed + (spark as f32 / 6.) * TAU + time * (0.55 + 0.12 * spark as f32);
            let sr = (26. + 18. * ((time * 1.4 + spark as f32).sin() * 0.5 + 0.5)) * depth_scale;
            let sx = proj.sx + ang.cos() * sr;
            let sy = proj.sy + ang.sin() * sr * 0.74;
            let sa = 0.45 + 0.35 * (time * 2.2 + spark as f32 * 1.3).sin().abs();
            raw_circle(d, sx, sy, 1.4 * depth_scale, tint(brighten(col, 0.5), sa), true, 1.);
        }
    }

    // Closer / hovered presets reveal miniature tilted orbital rings & slowly orbiting micro-planets!
    let show_mini = star.similarity > 0.22 && depth_scale > 0.55;
    if show_mini || hover > 0. {
        d.alpha_mul = if show_mini { alpha } else { alpha * hover };
        let orbit_rx = blend(11.5, 18.) * depth_scale;
        let orbit_ry = orbit_rx * star.ring_tilt;
        let ring_rot = star.phase_seed * 0.5 - 0.35;
        let (sr, cr) = ring_rot.sin_cos();
        let mut ring_pts = [(0., 0.); 25];
        for (k, pt) in ring_pts.iter_mut().enumerate() {
            let a = (k as f32 / 24.) * TAU;
            let ex = a.cos() * orbit_rx;
            let ey = a.sin() * orbit_ry;
            *pt = (proj.sx + ex * cr - ey * sr, proj.sy + ex * sr + ey * cr);
        }
        raw_poly(
            d,
            &ring_pts,
            tint(col, blend(0.20, 0.46)),
            blend(0.75, 1.1),
        );

        let count = star.micro_planets as usize;
        for m in 0..count {
            let ang = star.phase_seed
                + (m as f32 / count as f32) * TAU
                + time * (0.28 + m as f32 * 0.08);
            let mult = 0.72 + (m % 2) as f32 * 0.34;
            let ex = ang.cos() * orbit_rx * mult;
            let ey = ang.sin() * orbit_ry * mult;
            let px = proj.sx + ex * cr - ey * sr;
            let py = proj.sy + ex * sr + ey * cr;
            let mcol = if light {
                darken(SCENE[m % SLOTS.len()], 0.24)
            } else {
                SCENE[m % SLOTS.len()]
            };
            raw_circle(
                d,
                px,
                py,
                blend(1.3, 2.0) * depth_scale,
                tint(mcol, blend(0.68, 0.92)),
                true,
                1.,
            );
        }
    }

    d.alpha_mul = alpha;
    // Crisp central preset star + 4-point diffraction cross-flare.
    let core_r = blend(2.2 + 1.1 * brightness, 4.2) * depth_scale;
    raw_circle(
        d,
        proj.sx,
        proj.sy,
        core_r,
        tint(if light { col } else { brighten(col, 0.62) }, 0.95),
        true,
        1.,
    );
    star_flare(
        d,
        proj.sx,
        proj.sy,
        blend(9.5, 20.) * depth_scale,
        tint(col, blend(0.36 * brightness, 0.78)),
        1.8,
    );

    if star.fav {
        // Tiny golden diamond ring marks favourited presets in the galaxy.
        let r = core_r + 3.5;
        let pts = [
            (proj.sx, proj.sy - r),
            (proj.sx + r, proj.sy),
            (proj.sx, proj.sy + r),
            (proj.sx - r, proj.sy),
            (proj.sx, proj.sy - r),
        ];
        raw_poly(d, &pts, tint(GOLD, 0.72), 1.0);
    }

    d.c.restore();

    // Crisp animated orbital targeting reticle when hovered.
    if hover > 0. {
        d.alpha_mul = alpha * hover;
        let r = (22. * depth_scale).clamp(16., 28.) * (1. + 0.045 * (time * 3.1).sin());
        let ret_col = if light { col } else { brighten(col, 0.35) };
        raw_circle(d, proj.sx, proj.sy, r, tint(ret_col, 0.62), false, 1.2);
        let rot = time * 0.45;
        for q in 0..4 {
            let a = rot + q as f32 * FRAC_PI_2;
            let (sa, ca) = a.sin_cos();
            raw_line(
                d,
                (proj.sx + ca * (r + 2.), proj.sy + sa * (r + 2.)),
                (proj.sx + ca * (r + 8.), proj.sy + sa * (r + 8.)),
                tint(ret_col, 0.88),
                1.35,
            );
        }
    }
    d.alpha_mul = alpha;
}

#[expect(clippy::too_many_arguments)]
fn draw_circumstellar_glow(
    d: &mut Draw,
    bounds: Rect,
    cam: &Camera3D,
    pad: &Pad,
    bank: &Bank,
    amounts: &[f32; SLOTS.len()],
    audio_energy: f32,
    light: bool,
) {
    d.c.save();
    if !light {
        d.c.global_composite_operation(CompositeOperation::Lighter);
    }
    for (i, slot) in bank.slots.iter().enumerate() {
        if slot.is_none() || pad.disabled[i] {
            continue;
        }
        let Some(p) = cam.project_orbit(bounds, pad.nodes[i], 0.02) else {
            continue;
        };
        let amt = amounts[i];
        let rx = (0.55 + 0.42 * amt + 0.14 * audio_energy) * p.scale;
        let ry = rx * 0.52;
        let a = (0.07 + 0.16 * amt + 0.06 * audio_energy) * if light { 0.45 } else { 1. };
        let col = if light {
            darken(SCENE[i], 0.22)
        } else {
            SCENE[i]
        };
        gas_plume(d, p.sx, p.sy, rx, ry, 0., tint(col, a), tint(col, a * 0.25));
    }
    d.c.restore();
}

fn draw_3d_audio_ring(
    d: &mut Draw,
    bounds: Rect,
    cam: &Camera3D,
    wave: &[[f32; 2]],
    opacity: f32,
    light: bool,
) {
    if wave.is_empty() || opacity <= 0.01 {
        return;
    }
    let peak = wave
        .iter()
        .flatten()
        .map(|v| v.abs())
        .fold(0.0f32, f32::max);
    if peak < 1e-5 {
        return;
    }
    let gain = 0.22 / peak.max(0.05);
    const SEGMENTS: usize = 96;
    for (ch, base_ink, radius) in [(1, SKY, 1.30f32), (0, AQUA, 1.24f32)] {
        let mut pts = Vec::with_capacity(SEGMENTS + 1);
        for k in 0..=SEGMENTS {
            let frac = k as f32 / SEGMENTS as f32;
            let ang = frac * TAU;
            let sample_idx = ((frac * (wave.len() - 1) as f32) as usize).min(wave.len() - 1);
            let amp = wave[sample_idx][ch] * gain;
            let r = radius + amp * 0.18;
            let y = amp * 0.26;
            if let Some(p) = cam.project_world(bounds, [ang.cos() * r, y, ang.sin() * r]) {
                pts.push((p.sx, p.sy));
            }
        }
        let col = if light {
            darken(base_ink, 0.35)
        } else {
            base_ink
        };
        raw_poly(
            d,
            &pts,
            tint(col, (if light { 0.26 } else { 0.24 }) * opacity),
            1.4,
        );
    }
}

#[expect(clippy::too_many_arguments)]
fn draw_spacetime_grid(
    d: &mut Draw,
    bounds: Rect,
    cam: &Camera3D,
    pad: &Pad,
    bank: &Bank,
    gravity: &[f32; SLOTS.len()],
    amounts: &[f32; SLOTS.len()],
    light: bool,
) {
    let grid_col = if light {
        rgb(92, 108, 134)
    } else {
        rgb(120, 174, 224)
    };
    let line_alpha = if light { 0.16 } else { 0.15 };

    // 1. Warped spacetime coordinate lines across the playable [0, 1] x [0, 1] ecliptic plane.
    const LINES: usize = 9;
    const SAMPLES: usize = 24;
    let mut pts = Vec::with_capacity(SAMPLES + 1);

    for i in 0..LINES {
        let coord = i as f32 / (LINES - 1) as f32;
        let is_edge = i == 0 || i == LINES - 1;
        let is_mid = i == LINES / 2;
        let alpha = if is_edge {
            line_alpha * 1.45
        } else if is_mid {
            line_alpha * 1.3
        } else {
            line_alpha * 0.78
        };
        let width = if is_edge { 1.1 } else { 0.8 };

        // Horizontal (constant w) warped curves
        pts.clear();
        for s in 0..=SAMPLES {
            let u = s as f32 / SAMPLES as f32;
            let uv = [u, coord];
            let y = well_elevation(uv, pad, bank, gravity, amounts);
            if let Some(p) = cam.project_orbit(bounds, uv, y) {
                pts.push((p.sx, p.sy));
            }
        }
        raw_poly(d, &pts, tint(grid_col, alpha), width);

        // Vertical (constant u) warped curves
        pts.clear();
        for s in 0..=SAMPLES {
            let w = s as f32 / SAMPLES as f32;
            let uv = [coord, w];
            let y = well_elevation(uv, pad, bank, gravity, amounts);
            if let Some(p) = cam.project_orbit(bounds, uv, y) {
                pts.push((p.sx, p.sy));
            }
        }
        raw_poly(d, &pts, tint(grid_col, alpha), width);
    }

    // 2. Outer 3D astrolabe ecliptic ring with subtle cardinal ticks.
    const RING_SEGS: usize = 72;
    let mut ring = Vec::with_capacity(RING_SEGS + 1);
    for k in 0..=RING_SEGS {
        let a = (k as f32 / RING_SEGS as f32) * TAU;
        if let Some(p) = cam.project_world(bounds, [a.cos() * ORBIT_RADIUS, 0., a.sin() * ORBIT_RADIUS]) {
            ring.push((p.sx, p.sy));
        }
    }
    raw_poly(
        d,
        &ring,
        tint(grid_col, if light { 0.26 } else { 0.24 }),
        1.1,
    );
    for k in 0..12 {
        let a = (k as f32 / 12.) * TAU;
        let major = k % 3 == 0;
        let r0 = if major { 1.38 } else { 1.41 };
        let r1 = if major { 1.50 } else { 1.47 };
        if let (Some(p0), Some(p1)) = (
            cam.project_world(bounds, [a.cos() * r0, 0., a.sin() * r0]),
            cam.project_world(bounds, [a.cos() * r1, 0., a.sin() * r1]),
        ) {
            raw_line(
                d,
                (p0.sx, p0.sy),
                (p1.sx, p1.sy),
                tint(grid_col, if major { 0.42 } else { 0.24 }),
                if major { 1.25 } else { 0.85 },
            );
        }
    }

    // 4. Stepped 3D Gravity Funnel Contour Rings + glowing gravitational well throat!
    for (i, slot) in bank.slots.iter().enumerate() {
        if slot.is_none() || pad.disabled[i] {
            continue;
        }
        let g = gravity[i];
        let amt = amounts[i];
        let col = if light {
            darken(SCENE[i], 0.26)
        } else {
            SCENE[i]
        };
        let center_uv = pad.nodes[i];
        let well_y = well_elevation(center_uv, pad, bank, gravity, amounts);
        if let Some(cp) = cam.project_orbit(bounds, center_uv, well_y) {
            let rx = (0.34 + 0.22 * amt + 0.14 * g) * cp.scale;
            let ry = rx * 0.50;
            gas_plume(
                d,
                cp.sx,
                cp.sy,
                rx,
                ry,
                0.,
                tint(col, (0.12 + 0.18 * amt + 0.10 * g) * if light { 0.45 } else { 1. }),
                tint(col, 0.03),
            );
        }
        let steps = if g > 0.05 || amt > 0.05 { 3 } else { 2 };
        for step in 0..steps {
            let frac = match step {
                0 => 1.0,
                1 => 0.58,
                _ => 0.28,
            };
            let radius = GRAVITY_RADIUS * frac;
            pts.clear();
            const FUNNEL_SEGS: usize = 36;
            for k in 0..=FUNNEL_SEGS {
                let a = (k as f32 / FUNNEL_SEGS as f32) * TAU;
                let uv = [center_uv[0] + a.cos() * radius, center_uv[1] + a.sin() * radius];
                let y = well_elevation(uv, pad, bank, gravity, amounts);
                if let Some(p) = cam.project_orbit(bounds, uv, y) {
                    pts.push((p.sx, p.sy));
                }
            }
            let alpha = (0.14 + 0.22 * g + 0.18 * amt) * (0.55 + 0.45 * (1. - frac));
            raw_poly(d, &pts, tint(col, alpha.min(0.62)), if step == 0 { 1.0 } else { 1.2 });
        }
    }
}

#[expect(clippy::too_many_arguments)]
fn draw_central_star(
    d: &mut Draw,
    bounds: Rect,
    cam: &Camera3D,
    pad: &Pad,
    bank: &Bank,
    gravity: &[f32; SLOTS.len()],
    amounts: &[f32; SLOTS.len()],
    audio_energy: f32,
    time: f32,
    light: bool,
) {
    let well_y = well_elevation([0.5, 0.5], pad, bank, gravity, amounts);
    let Some(p) = cam.project_orbit(bounds, [0.5, 0.5], well_y) else {
        return;
    };
    let pulse = 1. + 0.18 * audio_energy + 0.05 * (time * 1.4).sin();
    let star_col = if light {
        rgb(168, 126, 44)
    } else {
        rgb(255, 232, 168)
    };
    d.c.save();
    if !light {
        d.c.global_composite_operation(CompositeOperation::Lighter);
    }
    raw_radial_glow(
        d,
        p.sx,
        p.sy,
        24. * pulse,
        tint(star_col, if light { 0.26 } else { 0.42 }),
        tint(GOLD, if light { 0.08 } else { 0.14 }),
    );
    star_flare(
        d,
        p.sx,
        p.sy,
        16. * pulse,
        tint(star_col, if light { 0.42 } else { 0.58 }),
        2.1,
    );
    raw_circle(d, p.sx, p.sy, 4.8, tint(star_col, 0.48), false, 1.0);
    raw_circle(
        d,
        p.sx,
        p.sy,
        2.4,
        if light { star_col } else { rgb(255, 252, 236) },
        true,
        1.,
    );
    d.c.restore();
}

#[expect(clippy::too_many_arguments)]
fn draw_3d_orbit_path(
    d: &mut Draw,
    bounds: Rect,
    cam: &Camera3D,
    pad: &Pad,
    bank: &Bank,
    gravity: &[f32; SLOTS.len()],
    _amounts: &[f32; SLOTS.len()],
    light: bool,
) {
    let segs = pad.segment_count();
    if segs == 0 {
        return;
    }
    let c = if light { darken(GOLD, 0.26) } else { GOLD };
    // Anchor the track to the static gravity landscape (zero live-morph amounts) and
    // filter sub-pixel duplicate vertices so moving playback never introduces stroke kinks.
    let static_amounts = [0.; SLOTS.len()];
    let mut shadow_pts: Vec<(f32, f32)> = Vec::with_capacity(segs * 8 + 1);
    let mut ribbon_pts: Vec<(f32, f32)> = Vec::with_capacity(segs * 8 + 1);
    let push_filtered = |list: &mut Vec<(f32, f32)>, pt: (f32, f32)| {
        if list
            .last()
            .is_none_or(|&(lx, ly)| (pt.0 - lx).hypot(pt.1 - ly) >= 0.85)
        {
            list.push(pt);
        }
    };
    for seg in 0..segs {
        for step in 0..8 {
            let u = step as f32 / 8.;
            let uv = pad.eval_segment(seg, u);
            let wy = well_elevation(uv, pad, bank, gravity, &static_amounts);
            if let Some(ps) = cam.project_orbit(bounds, uv, wy) {
                push_filtered(&mut shadow_pts, (ps.sx, ps.sy));
            }
            if let Some(pr) = cam.project_orbit(bounds, uv, wy + 0.085) {
                push_filtered(&mut ribbon_pts, (pr.sx, pr.sy));
            }
        }
    }
    let last_uv = pad.eval_segment(segs - 1, 1.);
    let last_wy = well_elevation(last_uv, pad, bank, gravity, &static_amounts);
    if let Some(ps) = cam.project_orbit(bounds, last_uv, last_wy) {
        shadow_pts.push((ps.sx, ps.sy));
    }
    if let Some(pr) = cam.project_orbit(bounds, last_uv, last_wy + 0.085) {
        ribbon_pts.push((pr.sx, pr.sy));
    }

    // Projected shadow trace on the spacetime grid.
    raw_poly(d, &shadow_pts, tint(c, if light { 0.22 } else { 0.20 }), 1.2);
    // Soft glowing aura around the elevated 3D orbital track.
    raw_poly(d, &ribbon_pts, tint(c, if light { 0.16 } else { 0.22 }), 5.2);
    // Crisp luminous 3D trajectory ribbon.
    raw_poly(d, &ribbon_pts, tint(brighten(c, 0.25), 0.88), 1.85);

    // Path control knots rendered as tiny orbital buoys (skip knots tightly bunched together).
    let mut last_knot: Option<(f32, f32)> = None;
    for &v in pad.path.iter().take(pad.count as usize) {
        let wy = well_elevation(v, pad, bank, gravity, &static_amounts);
        if let Some(p) = cam.project_orbit(bounds, v, wy + 0.085) {
            if last_knot.is_some_and(|(lx, ly)| (p.sx - lx).hypot(p.sy - ly) < 7.) {
                continue;
            }
            last_knot = Some((p.sx, p.sy));
            let r = (2.1 * (p.scale / 210.)).clamp(1.4, 3.2);
            raw_circle(d, p.sx, p.sy, r, brighten(c, 0.35), true, 1.);
        }
    }
}

#[expect(clippy::too_many_arguments)]
fn draw_gravity_tethers(
    d: &mut Draw,
    bounds: Rect,
    cam: &Camera3D,
    pad: &Pad,
    bank: &Bank,
    gravity: &[f32; SLOTS.len()],
    amounts: &[f32; SLOTS.len()],
    live_xy: [f32; 2],
    time: f32,
    light: bool,
) {
    let listener_y = well_elevation(live_xy, pad, bank, gravity, amounts) + 0.10;
    let l_world = [(live_xy[0] - 0.5) * 2., listener_y, (live_xy[1] - 0.5) * 2.];
    d.c.save();
    if !light {
        d.c.global_composite_operation(CompositeOperation::Lighter);
    }
    for (i, slot) in bank.slots.iter().enumerate() {
        let amt = amounts[i];
        if slot.is_none() || pad.disabled[i] || amt <= 0.025 {
            continue;
        }
        let py = planet_elevation(i, true, amt, time);
        let p_world = [
            (pad.nodes[i][0] - 0.5) * 2.,
            py,
            (pad.nodes[i][1] - 0.5) * 2.,
        ];
        // Graceful 3D arch rising between planet and listener probe.
        let mid = [
            (p_world[0] + l_world[0]) * 0.5,
            (p_world[1] + l_world[1]) * 0.5 + 0.14 + 0.10 * amt,
            (p_world[2] + l_world[2]) * 0.5,
        ];
        let mut pts = Vec::with_capacity(17);
        for k in 0..=16 {
            let u = k as f32 / 16.;
            let inv = 1. - u;
            let pos = [
                inv * inv * p_world[0] + 2. * inv * u * mid[0] + u * u * l_world[0],
                inv * inv * p_world[1] + 2. * inv * u * mid[1] + u * u * l_world[1],
                inv * inv * p_world[2] + 2. * inv * u * mid[2] + u * u * l_world[2],
            ];
            if let Some(pr) = cam.project_world(bounds, pos) {
                pts.push((pr.sx, pr.sy));
            }
        }
        let col = if light {
            darken(SCENE[i], 0.22)
        } else {
            SCENE[i]
        };
        raw_poly(d, &pts, tint(col, 0.14 + 0.24 * amt), 4.2 * amt + 1.4);
        raw_poly(d, &pts, tint(brighten(col, 0.3), 0.28 + 0.52 * amt), 1.35);
    }
    d.c.restore();
}

fn draw_active_bodies_3d(
    d: &mut Draw,
    state: &mut GalaxyState,
    invader: &mut Invader,
    bounds: Rect,
    cam: &Camera3D,
    input: &GalaxyRenderInput<'_>,
    light: bool,
) {
    // Update listener comet trail ring buffer.
    state.push_trail(input.live_xy);

    // Draw listener comet plasma trail before sorting foreground bodies.
    if state.trail_len >= 2 {
        let mut trail_screen = Vec::with_capacity(state.trail_len);
        for idx in 0..state.trail_len {
            let uv = state.trail[idx];
            let wy = well_elevation(uv, &input.pad, input.bank, &input.gravity, &input.amounts);
            if let Some(p) = cam.project_orbit(bounds, uv, wy + 0.10) {
                trail_screen.push((p.sx, p.sy));
            }
        }
        if trail_screen.len() >= 2 {
            let trail_col = if light {
                rgb(46, 98, 168)
            } else {
                rgb(184, 232, 255)
            };
            d.c.save();
            if !light {
                d.c.global_composite_operation(CompositeOperation::Lighter);
            }
            for k in 1..trail_screen.len() {
                let frac = k as f32 / (trail_screen.len() - 1) as f32;
                let a = frac * frac * if light { 0.42 } else { 0.56 };
                raw_line(
                    d,
                    trail_screen[k - 1],
                    trail_screen[k],
                    tint(trail_col, a),
                    1.0 + 3.2 * frac,
                );
            }
            d.c.restore();
        }
    }

    // Collect depth-sortable active bodies (5 scene planets + listener + per-voice probes + invader).
    enum Body {
        Planet(usize),
        VoiceProbe(usize),
        Listener,
        SpaceInvader,
    }
    let mut items: Vec<(f32, Body)> = Vec::with_capacity(24);
    for (i, slot) in input.bank.slots.iter().enumerate() {
        let enabled = slot.is_some() && !input.pad.disabled[i];
        let elev = planet_elevation(i, enabled, input.amounts[i], input.time);
        if let Some(p) = cam.project_orbit(bounds, input.pad.nodes[i], elev) {
            items.push((p.cz, Body::Planet(i)));
        }
    }
    let show_voices =
        input.frame.voices > 1 && (input.pad.per_voice || input.patch.knobs[201] > 0.);
    if show_voices {
        for (v_idx, &vxy) in input.frame.orbit_dots[..input.frame.voices].iter().enumerate() {
            let wy = well_elevation(vxy, &input.pad, input.bank, &input.gravity, &input.amounts);
            if let Some(p) = cam.project_orbit(bounds, vxy, wy + 0.08) {
                items.push((p.cz, Body::VoiceProbe(v_idx)));
            }
        }
    }
    let listener_wy = well_elevation(
        input.live_xy,
        &input.pad,
        input.bank,
        &input.gravity,
        &input.amounts,
    );
    if let Some(p) = cam.project_orbit(bounds, input.live_xy, listener_wy + 0.10) {
        items.push((p.cz, Body::Listener));
    }

    let active_planets =
        std::array::from_fn(|i| input.bank.slots[i].is_some() && !input.pad.disabled[i]);
    invader.step(&input.pad.nodes, &active_planets);
    if let Some(inv_pos) = invader.position() {
        if let Some(p) = cam.project_orbit(bounds, inv_pos, 0.14) {
            items.push((p.cz, Body::SpaceInvader));
        }
    }

    // Painter's algorithm: far -> near.
    items.sort_by(|a, b| b.0.total_cmp(&a.0));

    let audio_energy = input.frame.peak[0].max(input.frame.peak[1]).clamp(0., 1.);
    for (_, body) in items {
        match body {
            Body::Planet(i) => {
                draw_3d_planet(
                    d,
                    bounds,
                    cam,
                    i,
                    input.pad.nodes[i],
                    input.bank.slots[i].is_some(),
                    !input.pad.disabled[i],
                    input.amounts[i],
                    &input.pad,
                    input.bank,
                    &input.gravity,
                    &input.amounts,
                    input.hovered_planet == Some(i),
                    audio_energy,
                    input.time,
                    light,
                    None,
                    state.skins[i],
                );
            }
            Body::VoiceProbe(v_idx) => {
                let vxy = input.frame.orbit_dots[v_idx];
                let wy = well_elevation(vxy, &input.pad, input.bank, &input.gravity, &input.amounts);
                if let (Some(foot), Some(p)) = (
                    cam.project_orbit(bounds, vxy, wy),
                    cam.project_orbit(bounds, vxy, wy + 0.08),
                ) {
                    let col = if light { darken(GOLD, 0.25) } else { GOLD };
                    raw_line(d, (foot.sx, foot.sy), (p.sx, p.sy), tint(col, 0.35), 0.9);
                    let r = (3.6 * (p.scale / 210.)).clamp(2.2, 5.5);
                    raw_radial_glow(d, p.sx, p.sy, r * 3.2, tint(col, 0.42), tint(col, 0.08));
                    raw_circle(d, p.sx, p.sy, r, brighten(col, 0.35), true, 1.);
                }
            }
            Body::Listener => {
                draw_3d_listener_probe(
                    d,
                    bounds,
                    cam,
                    input.live_xy,
                    listener_wy,
                    audio_energy,
                    input.time,
                    light,
                );
            }
            Body::SpaceInvader => {
                invader.draw_projected(d, |uv| {
                    cam.project_orbit(bounds, uv, 0.14).map_or(
                        (bounds.0 - 100., bounds.1 - 100., 0.),
                        |p| (p.sx, p.sy, p.scale / 200.),
                    )
                });
            }
        }
    }
}

#[expect(clippy::too_many_arguments)]
fn draw_3d_planet(
    d: &mut Draw,
    bounds: Rect,
    cam: &Camera3D,
    slot: usize,
    uv: [f32; 2],
    occupied: bool,
    not_disabled: bool,
    amount: f32,
    pad: &Pad,
    bank: &Bank,
    gravity: &[f32; SLOTS.len()],
    amounts: &[f32; SLOTS.len()],
    hovered: bool,
    audio_energy: f32,
    time: f32,
    light: bool,
    close_up_scale: Option<f32>,
    skin: Option<planet::Skin>,
) {
    let enabled = occupied && not_disabled;
    let well_y = well_elevation(uv, pad, bank, gravity, amounts);
    let elev = planet_elevation(slot, enabled, amount, time);
    let (Some(foot), Some(p)) = (
        cam.project_orbit(bounds, uv, well_y),
        cam.project_orbit(bounds, uv, elev),
    ) else {
        return;
    };

    let base_ink = if enabled { SCENE[slot] } else { MUTED };
    let ink = if light {
        darken(base_ink, 0.18)
    } else {
        base_ink
    };
    let persp = (p.scale / 210.).clamp(0.55, 1.55);
    let persp = close_up_scale.unwrap_or(persp);

    // 1. Vertical tether & footprint halo on the warped spacetime grid.
    let before_tether = d.alpha_mul;
    if close_up_scale.is_some() {
        d.alpha_mul *= 1. - smoothstep(1.5, 3., persp);
    }
    raw_line(
        d,
        (foot.sx, foot.sy),
        (p.sx, p.sy),
        tint(ink, if enabled { 0.42 + 0.30 * amount } else { 0.22 }),
        if enabled { 1.15 } else { 0.85 },
    );
    raw_circle(
        d,
        foot.sx,
        foot.sy,
        3.5 * persp,
        tint(ink, if enabled { 0.55 } else { 0.25 }),
        false,
        1.0,
    );
    {
        d.alpha_mul = before_tether;
    }

    if !enabled {
        // Empty or disabled scene slot: sleek orbital ghost beacon.
        let r = 8.5 * persp;
        raw_circle(d, p.sx, p.sy, r, tint(MUTED, 0.16), true, 1.);
        raw_circle(
            d,
            p.sx,
            p.sy,
            r,
            tint(MUTED, if hovered { 0.85 } else { 0.52 }),
            false,
            1.25,
        );
        return;
    }

    if let Some(skin) = skin {
        if hovered {
            raw_circle(
                d,
                p.sx,
                p.sy,
                planet::radius(persp, amount) + 4.,
                ink,
                false,
                1.4,
            );
        }
        return planet::draw(d, skin, p, persp, amount, audio_energy, light, time);
    }

    // Distinct planet archetypes across the 5 scene slots!
    let radius = (11.5 + 5.8 * amount + 1.6 * audio_energy) * persp;
    let has_rings = matches!(slot, 1 | 3 | 4);
    let ring_rx = radius * match slot {
        1 => 2.15,
        3 => 1.95,
        _ => 1.82,
    };
    let ring_ry = ring_rx * (0.28 + 0.14 * cam.pitch.sin());
    let ring_tilt = match slot {
        1 => -0.26,
        3 => 0.22,
        _ => -0.14,
    };

    // 2. Volumetric Atmospheric Halo (additive in dark mode!).
    d.c.save();
    if !light {
        d.c.global_composite_operation(CompositeOperation::Lighter);
    }
    let halo_r = radius * (2.6 + 1.1 * amount + 0.45 * audio_energy);
    raw_radial_glow(
        d,
        p.sx,
        p.sy,
        halo_r,
        tint(ink, (0.34 + 0.28 * amount) * if light { 0.48 } else { 1. }),
        tint(ink, (0.10 + 0.12 * amount) * if light { 0.35 } else { 1. }),
    );
    d.c.restore();

    // 3. Back half of tilted planetary ring (behind the sphere).
    if has_rings {
        draw_planet_ring_half(d, p.sx, p.sy, ring_rx, ring_ry, ring_tilt, ink, true, light);
    }

    // 4. 3D Shaded Planet Sphere with consistent directional key light + dark terminator!
    let (sx, sy) = screen_xy(d, p.sx, p.sy);
    let sr = radius * d.s;
    let mut sphere = Path::new();
    sphere.circle(sx, sy, sr);

    // Light comes from upper-left front/side so every planet reads as a solid 3D orb.
    let lit_x = sx - sr * 0.34;
    let lit_y = sy - sr * 0.36;
    let hi_col = brighten(ink, if light { 0.58 } else { 0.72 });
    let mid_col = ink;
    let shadow_col = if light {
        darken(ink, 0.52)
    } else {
        darken(ink, 0.84)
    };
    let sphere_paint = Paint::radial_gradient_stops(
        lit_x,
        lit_y,
        sr * 0.08,
        sr * 1.48,
        [
            (0.0, d.raw_color(hi_col)),
            (0.32, d.raw_color(mid_col)),
            (0.76, d.raw_color(shadow_col)),
            (1.0, d.raw_color(mix_ink(shadow_col, rgb(8, 12, 24), 0.55))),
        ],
    );
    d.c.fill_path(&sphere, &sphere_paint);

    // Subtle atmospheric cloud band curves clipped inside the sphere silhouette.
    d.c.save();
    let band_col = tint(brighten(ink, 0.45), if light { 0.22 } else { 0.20 });
    for b_idx in 0..2 {
        let offset = (b_idx as f32 - 0.5) * radius * 0.52;
        let phase = time * 0.22 + slot as f32;
        let mut band = [(0., 0.); 11];
        for (k, pt) in band.iter_mut().enumerate() {
            let t = (k as f32 / 10.) * 2. - 1.;
            let half_chord = (1. - (offset / radius).powi(2)).max(0.05).sqrt() * radius * 0.86;
            let bx = t * half_chord;
            let by = offset + (t * 1.8 + phase).sin() * radius * 0.08 + (1. - t * t) * radius * 0.12;
            *pt = (p.sx + bx, p.sy + by);
        }
        raw_poly(d, &band, band_col, (1.4 * persp).clamp(0.8, 2.2));
    }
    d.c.restore();

    // Crisp atmospheric Fresnel rim light on the lit upper-left crescent.
    let mut rim = [(0., 0.); 15];
    for (k, pt) in rim.iter_mut().enumerate() {
        let a = -PI * 0.92 + (k as f32 / 14.) * (PI * 0.68);
        *pt = (p.sx + a.cos() * (radius - 0.5), p.sy + a.sin() * (radius - 0.5));
    }
    raw_poly(
        d,
        &rim,
        tint(brighten(ink, 0.82), if light { 0.58 } else { 0.72 }),
        1.25 * persp.sqrt(),
    );

    // 5. Front half of tilted planetary ring (cleanly crossing in front of the sphere!).
    if has_rings {
        draw_planet_ring_half(d, p.sx, p.sy, ring_rx, ring_ry, ring_tilt, ink, false, light);
    }

    // 6. Active hover / grab selection halo.
    if hovered {
        raw_circle(
            d,
            p.sx,
            p.sy,
            radius + 5.5,
            tint(brighten(ink, 0.55), 0.78),
            false,
            1.35,
        );
    }
}

#[expect(clippy::too_many_arguments)]
fn draw_planet_ring_half(
    d: &mut Draw,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    tilt: f32,
    ink: Ink,
    back: bool,
    light: bool,
) {
    let (st, ct) = tilt.sin_cos();
    let start = if back { PI } else { 0. };
    let end = if back { TAU } else { PI };
    let mut outer = [(0., 0.); 25];
    let mut inner = [(0., 0.); 25];
    for k in 0..25 {
        let a = start + (end - start) * (k as f32 / 24.);
        let (sa, ca) = a.sin_cos();
        let ox = ca * rx;
        let oy = sa * ry;
        outer[k] = (cx + ox * ct - oy * st, cy + ox * st + oy * ct);
        let ix = ca * rx * 0.78;
        let iy = sa * ry * 0.78;
        inner[k] = (cx + ix * ct - iy * st, cy + ix * st + iy * ct);
    }
    let ring_col = brighten(ink, if light { 0.15 } else { 0.40 });
    let alpha = if back { 0.30 } else { 0.56 } * if light { 0.78 } else { 1. };
    raw_poly(d, &outer, tint(ring_col, alpha), if back { 1.4 } else { 1.9 });
    raw_poly(
        d,
        &inner,
        tint(ring_col, alpha * 0.52),
        if back { 0.9 } else { 1.15 },
    );
}

#[expect(clippy::too_many_arguments)]
fn draw_3d_listener_probe(
    d: &mut Draw,
    bounds: Rect,
    cam: &Camera3D,
    uv: [f32; 2],
    well_y: f32,
    audio_energy: f32,
    time: f32,
    light: bool,
) {
    let (Some(foot), Some(p)) = (
        cam.project_orbit(bounds, uv, well_y),
        cam.project_orbit(bounds, uv, well_y + 0.10),
    ) else {
        return;
    };
    let persp = (p.scale / 210.).clamp(0.65, 1.45);
    let probe_col = if light {
        rgb(24, 34, 52)
    } else {
        rgb(244, 249, 255)
    };
    let glow_col = if light { rgb(42, 118, 212) } else { AQUA };

    // Drop pin onto the warped ecliptic plane + ripple ring.
    raw_line(d, (foot.sx, foot.sy), (p.sx, p.sy), tint(probe_col, 0.52), 1.2);
    raw_circle(d, foot.sx, foot.sy, 4.5 * persp, tint(glow_col, 0.65), false, 1.1);
    raw_circle(d, foot.sx, foot.sy, 1.8 * persp, probe_col, true, 1.);

    // Luminous probe halo.
    d.c.save();
    if !light {
        d.c.global_composite_operation(CompositeOperation::Lighter);
    }
    raw_radial_glow(
        d,
        p.sx,
        p.sy,
        (22. + 10. * audio_energy) * persp,
        tint(glow_col, if light { 0.25 } else { 0.52 }),
        tint(SKY, if light { 0.08 } else { 0.16 }),
    );
    d.c.restore();

    // Twin tilted gyroscopic gimbal rings revolving smoothly around the probe.
    for (rot, rx, ry, alpha) in [
        (time * 0.9, 10.5 * persp, 4.6 * persp, 0.72),
        (-time * 0.65 + FRAC_PI_2, 8.8 * persp, 3.8 * persp, 0.48),
    ] {
        let (sr, cr) = rot.sin_cos();
        let mut pts = [(0., 0.); 25];
        for (k, pt) in pts.iter_mut().enumerate() {
            let a = (k as f32 / 24.) * TAU;
            let ex = a.cos() * rx;
            let ey = a.sin() * ry;
            *pt = (p.sx + ex * cr - ey * sr, p.sy + ex * sr + ey * cr);
        }
        raw_poly(d, &pts, tint(probe_col, alpha), 1.15);
    }

    // Blazing core orb.
    raw_circle(d, p.sx, p.sy, 4.4 * persp, probe_col, true, 1.);
    raw_circle(
        d,
        p.sx,
        p.sy,
        2.1 * persp,
        if light { rgb(255, 255, 255) } else { rgb(255, 254, 240) },
        true,
        1.,
    );
}

fn draw_foreground_dust(
    d: &mut Draw,
    bounds: Rect,
    canvas: Rect,
    cam: &Camera3D,
    light: bool,
    time: f32,
    scene_tint: Ink,
) {
    d.c.save();
    if !light {
        d.c.global_composite_operation(CompositeOperation::Lighter);
    }
    // Delicate translucent foreground edge wisps to pull the viewer inside the nebula.
    let edge_wisps = [
        ([-3.8, -1.3, 1.3], 2.0, 0.80, -0.32, scene_tint, 0.085),
        ([3.8, 1.4, 1.15], 1.9, 0.72, 0.28, SKY, 0.075),
        ([5.2, -0.5, 1.05], 1.8, 0.76, -0.22, GOLD, 0.065),
        ([-4.6, 1.5, 1.10], 1.7, 0.70, -0.18, SKY, 0.065),
    ];
    for &(pos, rw, rh, ang, col, op) in &edge_wisps {
        if let Some(p) = cam.project_world(bounds, pos) {
            let rx = (rw * p.scale).clamp(40., 260.);
            let ry = (rh * p.scale).clamp(24., 130.);
            let a = op * if light { 0.35 } else { 1. };
            gas_plume(d, p.sx, p.sy, rx, ry, ang, tint(col, a), tint(col, a * 0.2));
        }
    }

    // 28 subtle floating foreground cosmic dust bokeh motes for instant 3D depth-of-field.
    for i in 0..28u64 {
        let s = i.wrapping_mul(0x94d0_49bb_1331_11eb).wrapping_add(19);
        let base_x = (hash_unit(s, 1) - 0.50) * 12.0;
        let base_y = (hash_unit(s, 2) - 0.50) * 6.0;
        let z = 0.85 + hash_unit(s, 3) * 1.55;
        let drift_x = (time * (0.14 + hash_unit(s, 4) * 0.12) + i as f32).sin() * 0.18;
        let drift_y = (time * (0.11 + hash_unit(s, 5) * 0.10) + i as f32 * 1.7).cos() * 0.14;
        let Some(p) = cam.project_world(bounds, [base_x + drift_x, base_y + drift_y, z]) else {
            continue;
        };
        if p.sx < canvas.0
            || p.sx > canvas.0 + canvas.2
            || p.sy < canvas.1
            || p.sy > canvas.1 + canvas.3
        {
            continue;
        }
        let r = 2.4 + hash_unit(s, 6) * 4.4;
        let col = if i % 3 == 0 {
            scene_tint
        } else if i % 3 == 1 {
            SKY
        } else {
            GOLD
        };
        let alpha = (0.05 + 0.07 * hash_unit(s, 7)) * if light { 0.45 } else { 1. };
        raw_radial_glow(d, p.sx, p.sy, r, tint(col, alpha), tint(col, alpha * 0.25));
    }
    d.c.restore();
}

pub(crate) fn neighbor_tooltip(star: &NeighborStar) -> String {
    let tags = program::tags_from_mask(star.tags);
    let tag_part = if tags.is_empty() {
        String::new()
    } else {
        format!(" · {}", tags.join(", "))
    };
    format!(
        "{} ({}){} · {:.1} ly — Click to warp to this preset. Undo returns.",
        star.name,
        star.bank.label(),
        tag_part,
        star.distance_ly
    )
}

fn draw_warp_effect(d: &mut Draw, bounds: Rect, canvas: Rect, t: f32, accent: Ink, light: bool) {
    let pulse = (t * PI).sin().powf(1.2);
    if pulse <= 0.01 {
        return;
    }
    let cx = bounds.0 + bounds.2 * 0.5;
    let cy = bounds.1 + bounds.3 * 0.52;
    d.c.save();
    if !light {
        d.c.global_composite_operation(CompositeOperation::Lighter);
    }
    raw_radial_glow(
        d,
        cx,
        cy,
        canvas.2 * 0.48 * (0.4 + 0.7 * pulse),
        tint(brighten(accent, 0.55), 0.30 * pulse),
        tint(accent, 0.08 * pulse),
    );
    // Radial hyperspace streak lines fanning outward from the focal core.
    for i in 0..32u64 {
        let ang = (i as f32 / 32.) * TAU + hash_unit(i, 7) * 0.16;
        let inner = 48. + hash_unit(i, 8) * 140. + t * 180.;
        let len = (45. + hash_unit(i, 9) * 110.) * pulse;
        let a = (cx + ang.cos() * inner, cy + ang.sin() * inner);
        let b = (cx + ang.cos() * (inner + len), cy + ang.sin() * (inner + len));
        let col = if i % 2 == 0 {
            brighten(accent, 0.45)
        } else {
            SKY
        };
        raw_line(d, a, b, tint(col, 0.42 * pulse), 1.35);
    }
    d.c.restore();
}

#[expect(clippy::too_many_arguments)]
pub(crate) fn draw_procedural_galaxy_orb(
    d: &mut Draw,
    cx: f32,
    cy: f32,
    radius: f32,
    profile: &GalaxyProfile,
    time: f32,
    light: bool,
    alpha: f32,
    hovered: bool,
    active: bool,
) {
    if radius < 4. || alpha <= 1e-4 {
        return;
    }
    let (scx, scy) = screen_xy(d, cx, cy);
    let sr = radius * d.s;
    let boost = if hovered { 1.24 } else if active { 1.12 } else { 1.0 };
    let eff_alpha = (alpha * d.alpha_mul * boost).clamp(0., 1.);
    let (st, ct) = profile.tilt.sin_cos();

    // Soft glowing tilted elliptical nebula halo matching the galaxy's 3D orientation.
    d.c.save();
    if !light {
        d.c.global_composite_operation(CompositeOperation::Lighter);
    }
    let disc_scale = if hovered { 1.48 } else { 1.32 };
    gas_plume(
        d,
        cx,
        cy,
        radius * disc_scale * 1.18,
        radius * disc_scale * 0.64,
        profile.tilt,
        tint(brighten(profile.primary_hue, 0.35), 0.48 * eff_alpha),
        tint(profile.secondary_hue, 0.16 * eff_alpha),
    );
    gas_plume(
        d,
        cx,
        cy,
        radius * 0.62,
        radius * 0.42,
        profile.tilt,
        tint(brighten(profile.primary_hue, 0.60), 0.56 * eff_alpha),
        tint(profile.primary_hue, 0.18 * eff_alpha),
    );

    // Procedural star arms / rings / elliptical clusters scaled by patch richness.
    let density_stars = 28 + ((profile.preset_count as f32).sqrt() * 8.5) as usize;
    let max_stars = if sr > 48. { 128 } else { 76 };
    let star_count = density_stars.clamp(28, max_stars);
    let spin = time * (0.04 + 0.03 * hash_unit(profile.seed, 51));
    for i in 0..star_count {
        let u = hash_unit(profile.seed, 100 + i as u64);
        let j1 = hash_unit(profile.seed, 300 + i as u64) - 0.5;
        let j2 = hash_unit(profile.seed, 500 + i as u64) - 0.5;
        let (lx, ly) = match profile.morphology {
            GalaxyMorphology::Spiral { arms, twist } => {
                let arm = (i % arms.max(2) as usize) as f32;
                let r = (0.10 + 0.90 * u.powf(0.85)) * radius;
                let ang = (arm / arms.max(2) as f32) * TAU + u * twist + j1 * 0.55 + spin;
                (ang.cos() * r * 1.18, ang.sin() * r * 0.54 + j2 * radius * 0.08)
            }
            GalaxyMorphology::BarredSpiral { arms, bar_angle } => {
                if i < star_count / 4 {
                    let t = (u - 0.5) * 0.95 * radius;
                    let (sb, cb) = (bar_angle + spin * 0.4).sin_cos();
                    (
                        t * cb + j1 * radius * 0.10,
                        (t * sb + j2 * radius * 0.10) * 0.55,
                    )
                } else {
                    let arm = (i % arms.max(2) as usize) as f32;
                    let r = (0.28 + 0.72 * u) * radius;
                    let ang = bar_angle
                        + (arm / arms.max(2) as f32) * TAU
                        + u * 2.55
                        + j1 * 0.48
                        + spin;
                    (ang.cos() * r * 1.16, ang.sin() * r * 0.52)
                }
            }
            GalaxyMorphology::RingNebula => {
                let r = (0.48 + 0.44 * u + j2 * 0.14) * radius;
                let ang = (i as f32 / star_count as f32) * TAU + j1 * 0.25 + spin * 0.8;
                (ang.cos() * r * 1.12, ang.sin() * r * 0.58)
            }
            GalaxyMorphology::EllipticalCluster => {
                let r = u.sqrt() * 0.92 * radius;
                let ang = hash_unit(profile.seed, 700 + i as u64) * TAU + spin * 0.35;
                (ang.cos() * r * 1.05, ang.sin() * r * 0.64)
            }
        };
        let rx = cx + lx * ct - ly * st;
        let ry = cy + lx * st + ly * ct;
        let col = if i % 3 == 0 {
            brighten(profile.primary_hue, 0.35)
        } else if i % 3 == 1 {
            profile.secondary_hue
        } else {
            brightness_ink(profile.mean_brightness)
        };
        let star_r = (0.75 + (1. - u) * 1.45) * (radius / 48.).clamp(0.65, 1.55);
        let star_a = (0.28 + 0.62 * (1. - u * 0.7)) * eff_alpha;
        let (px, py) = screen_xy(d, rx, ry);
        let mut sp = Path::new();
        sp.circle(px, py, star_r * d.s);
        d.c.fill_path(&sp, &Paint::color(d.raw_color(tint(col, star_a))));
    }

    // Bright galactic core nucleus + subtle diffraction flare when active or hovered.
    let mut core = Path::new();
    core.circle(scx, scy, (sr * 0.15).clamp(2.2, 9.5));
    d.c.fill_path(
        &core,
        &Paint::color(d.raw_color(tint(
            brighten(profile.primary_hue, 0.72),
            (0.88 * eff_alpha).clamp(0., 1.),
        ))),
    );
    if hovered || active {
        star_flare(
            d,
            cx,
            cy,
            (radius * if hovered { 0.82 } else { 0.58 }).clamp(12., 48.),
            tint(brighten(profile.primary_hue, 0.45), (0.65 * eff_alpha).clamp(0., 1.)),
            1.75,
        );
    }
    d.c.restore();

    if hovered || active {
        let ring_col = if hovered {
            brighten(profile.primary_hue, 0.42)
        } else {
            AQUA
        };
        let ring_rx = radius * if hovered { 1.24 } else { 1.12 };
        let ring_ry = ring_rx * 0.58;
        let mut ring = [(0., 0.); 37];
        for (k, pt) in ring.iter_mut().enumerate() {
            let a = (k as f32 / 36.) * TAU;
            let ex = a.cos() * ring_rx;
            let ey = a.sin() * ring_ry;
            *pt = (cx + ex * ct - ey * st, cy + ex * st + ey * ct);
        }
        raw_poly(
            d,
            &ring,
            tint(ring_col, if hovered { 0.76 } else { 0.46 }),
            if hovered { 1.25 } else { 0.95 },
        );
        if hovered {
            for side in [-1., 1.] {
                let p0 = (cx + side * (ring_rx + 3.) * ct, cy + side * (ring_rx + 3.) * st);
                let p1 = (cx + side * (ring_rx + 9.) * ct, cy + side * (ring_rx + 9.) * st);
                raw_line(d, p0, p1, tint(ring_col, 0.85), 1.3);
            }
        }
    }
}

fn draw_3d_record_overlay(
    d: &mut Draw,
    bounds: Rect,
    cam: &Camera3D,
    rec: RecordVisual,
    hover_uv: Option<[f32; 2]>,
    time: f32,
    light: bool,
) {
    let pulse = 0.55 + 0.45 * (time * 5.2).sin();
    let (ring_alpha, label) = match rec {
        RecordVisual::Armed => (0.36 + 0.34 * pulse, "REC ARM".to_owned()),
        RecordVisual::Recording(secs) => (0.88, format!("REC  {secs:.1} s")),
    };
    let ink = if light { darken(ROSE, 0.14) } else { ROSE };

    // Pulsing rose boundary ring on the 3D ecliptic plane.
    let mut ring = Vec::with_capacity(65);
    for k in 0..=64 {
        let a = k as f32 / 64. * TAU;
        let uv = [0.5 + 0.52 * a.cos(), 0.5 + 0.52 * a.sin()];
        if let Some(p) = cam.project_orbit(bounds, uv, 0.02) {
            ring.push((p.sx, p.sy));
        }
    }
    if ring.len() >= 3 {
        raw_poly(d, &ring, tint(ink, ring_alpha * 0.25), 5.5);
        raw_poly(d, &ring, tint(ink, ring_alpha), 1.6);
    }

    // Live rose target reticle on the ecliptic under the mouse while armed.
    if let (RecordVisual::Armed, Some(uv)) = (rec, hover_uv) {
        if let Some(p) = cam.project_orbit(bounds, uv, 0.06) {
            let r = (10. * (p.scale / 210.)).clamp(7., 14.);
            raw_circle(d, p.sx, p.sy, r, tint(ink, 0.42 + 0.38 * pulse), false, 1.3);
            raw_circle(d, p.sx, p.sy, 2.5, ink, true, 1.);
            raw_line(d, (p.sx - r - 4., p.sy), (p.sx - r + 2., p.sy), tint(ink, 0.72), 1.2);
            raw_line(d, (p.sx + r - 2., p.sy), (p.sx + r + 4., p.sy), tint(ink, 0.72), 1.2);
            raw_line(d, (p.sx, p.sy - r - 4.), (p.sx, p.sy - r + 2.), tint(ink, 0.72), 1.2);
            raw_line(d, (p.sx, p.sy + r - 2.), (p.sx, p.sy + r + 4.), tint(ink, 0.72), 1.2);
        }
    }

    // Crisp status badge tucked directly below the Solar/Galaxy HUD pill.
    let bw = d.text_width(&label, 11.) + 26.;
    let bh = 22.;
    let bx = bounds.0 + bounds.2 * 0.5 - bw * 0.5;
    let by = 108.;
    d.with_raw_colors(|d| {
        let bg = if light {
            tint(rgb(252, 244, 246), 0.90)
        } else {
            tint(rgb(28, 10, 16), 0.84)
        };
        d.rounded_rect(bx, by, bw, bh, bh * 0.5, bg);
        d.outline_rounded(bx, by, bw, bh, bh * 0.5, tint(ink, ring_alpha), 1.1);
        let dot_a = match rec {
            RecordVisual::Armed => 0.35 + 0.65 * pulse,
            RecordVisual::Recording(_) => 1.0,
        };
        d.circle(bx + 11., by + bh * 0.5, 3.4, tint(ink, dot_a), true);
        d.text_middle(bx + 20., by + bh * 0.5, &label, 11., ink);
    });
}

#[expect(clippy::too_many_arguments)]
fn draw_3d_orbit_ghost(
    d: &mut Draw,
    bounds: Rect,
    cam: &Camera3D,
    pad: &Pad,
    bank: &Bank,
    gravity: &[f32; SLOTS.len()],
    amounts: &[f32; SLOTS.len()],
    ghost_xy: [f32; 2],
    live_xy: [f32; 2],
    light: bool,
) {
    let g_wy = well_elevation(ghost_xy, pad, bank, gravity, amounts);
    let l_wy = well_elevation(live_xy, pad, bank, gravity, amounts);
    let Some(gp) = cam.project_orbit(bounds, ghost_xy, g_wy + 0.10) else {
        return;
    };
    let col = if light { darken(GOLD, 0.20) } else { GOLD };
    if let Some(lp) = cam.project_orbit(bounds, live_xy, l_wy + 0.10) {
        let dist = (gp.sx - lp.sx).hypot(gp.sy - lp.sy);
        if dist > 8. {
            raw_line(d, (lp.sx, lp.sy), (gp.sx, gp.sy), tint(col, 0.36), 1.15);
        }
    }
    let r = (7.2 * (gp.scale / 210.)).clamp(4.5, 10.);
    raw_circle(d, gp.sx, gp.sy, r, tint(col, 0.62), false, 1.3);
    raw_circle(d, gp.sx, gp.sy, 2.2, tint(brighten(col, 0.3), 0.78), true, 1.);
}

fn draw_zoom_streaks(
    d: &mut Draw,
    canvas: Rect,
    focus: (f32, f32),
    intensity: f32,
    accent: Ink,
    light: bool,
) {
    let max_r = canvas.2.hypot(canvas.3) * 0.56;
    let col = if light { darken(accent, 0.24) } else { brighten(accent, 0.45) };
    d.c.save();
    if !light {
        d.c.global_composite_operation(CompositeOperation::Lighter);
    }
    for i in 0..28 {
        let h1 = hash_unit(0x5a00_9911, i);
        let h2 = hash_unit(0x5a00_9911, i + 71);
        let angle = h1 * TAU;
        let r0 = max_r * (0.14 + 0.42 * h2);
        let len = max_r * (0.09 + 0.16 * h1) * intensity;
        let (sa, ca) = angle.sin_cos();
        let p0 = (focus.0 + ca * r0, focus.1 + sa * r0);
        let p1 = (focus.0 + ca * (r0 + len), focus.1 + sa * (r0 + len));
        raw_line(d, p0, p1, tint(col, 0.24 * intensity * (0.5 + 0.5 * h2)), 1.15);
    }
    d.c.restore();
}

#[expect(clippy::too_many_arguments)]
fn draw_intergalactic_atlas(
    d: &mut Draw,
    state: &GalaxyState,
    bounds: Rect,
    cam: &Camera3D,
    input: &GalaxyRenderInput<'_>,
    light: bool,
    atlas_t: f32,
    label_alpha: f32,
) {
    // Compute gentle 3D sway & subtle figure-eight binary interaction for very close galaxy pairs.
    let mut world_positions: Vec<[f32; 3]> = state
        .galaxies
        .iter()
        .enumerate()
        .map(|(i, g)| {
            let p = g.atlas_world_pos;
            let phase = hash_unit(g.seed, 91) * TAU;
            let drift_x = (input.time * 0.14 + phase).sin() * 0.032;
            let drift_y = (input.time * 0.11 + phase * 1.3 + i as f32).cos() * 0.024;
            let drift_z = (input.time * 0.09 + phase * 0.7).sin() * 0.028;
            [p[0] + drift_x, p[1] + drift_y, p[2] + drift_z]
        })
        .collect();
    let mut close_pairs: Vec<(usize, usize, f32)> = Vec::new();
    for i in 0..state.galaxies.len() {
        for j in (i + 1)..state.galaxies.len() {
            let a = state.galaxies[i].atlas_world_pos;
            let b = state.galaxies[j].atlas_world_pos;
            let dx = b[0] - a[0];
            let dy = b[1] - a[1];
            let dz = b[2] - a[2];
            let dist = (dx * dx + dy * dy + dz * dz).sqrt();
            if dist < 2.25 {
                let proximity = (1. - dist / 2.25).clamp(0., 1.);
                let t = input.time * (0.28 + 0.18 * proximity)
                    + hash_unit(state.galaxies[i].seed ^ state.galaxies[j].seed, 63) * TAU;
                // Subtle 3D figure-eight (Lissajous) binary dance at close range.
                let amp = 0.065 * proximity;
                let fx = t.sin() * amp;
                let fy = (2. * t).sin() * 0.5 * amp;
                let fz = t.cos() * 0.75 * amp;
                world_positions[i][0] += fx;
                world_positions[i][1] += fy;
                world_positions[i][2] += fz;
                world_positions[j][0] -= fx;
                world_positions[j][1] -= fy;
                world_positions[j][2] -= fz;
                close_pairs.push((i, j, proximity));
            }
        }
    }

    let mut projected: Vec<(usize, Projected)> = world_positions
        .iter()
        .enumerate()
        .filter_map(|(i, &pos)| Some((i, cam.project_world(bounds, pos)?)))
        .collect();
    if projected.is_empty() {
        return;
    }

    let other_alpha = smoothstep(0.10, 0.58, atlas_t);
    let web_alpha = smoothstep(0.28, 0.85, atlas_t);

    // Faint curved intergalactic cosmic-web filaments linking neighboring galaxies.
    if web_alpha > 1e-3 {
        for a_idx in 0..projected.len() {
            let (ia, pa) = projected[a_idx];
            let ga = &state.galaxies[ia];
            for &(ib, pb) in projected.iter().skip(a_idx + 1) {
                let gb = &state.galaxies[ib];
                let dx = world_positions[ia][0] - world_positions[ib][0];
                let dy = world_positions[ia][1] - world_positions[ib][1];
                let dz = world_positions[ia][2] - world_positions[ib][2];
                let dist = (dx * dx + dy * dy + dz * dz).sqrt();
                if dist < 2.65 {
                    let focus =
                        input.hovered_atlas == Some(ia) || input.hovered_atlas == Some(ib);
                    let fade = (1. - dist / 2.65).clamp(0., 1.);
                    let alpha = fade * web_alpha * if focus { 0.42 } else { 0.14 };
                    let col = mix_ink(ga.primary_hue, gb.primary_hue, 0.5);
                    let mid_x = (pa.sx + pb.sx) * 0.5;
                    let mid_y = (pa.sy + pb.sy) * 0.5 - 12. * fade;
                    let pts = [
                        (pa.sx, pa.sy),
                        (pa.sx * 0.5 + mid_x * 0.5, pa.sy * 0.5 + mid_y * 0.5),
                        (mid_x, mid_y),
                        (pb.sx * 0.5 + mid_x * 0.5, pb.sy * 0.5 + mid_y * 0.5),
                        (pb.sx, pb.sy),
                    ];
                    d.poly(&pts, tint(col, alpha), if focus { 1.35 } else { 0.9 });
                }
            }
        }
        // Subtle 3D tidal star stream bridging very close interacting galaxies.
        d.c.save();
        if !light {
            d.c.global_composite_operation(CompositeOperation::Lighter);
        }
        for &(ia, ib, prox) in &close_pairs {
            let (Some((_, pa)), Some((_, pb))) = (
                projected.iter().find(|&&(i, _)| i == ia),
                projected.iter().find(|&&(i, _)| i == ib),
            ) else {
                continue;
            };
            let col = mix_ink(state.galaxies[ia].primary_hue, state.galaxies[ib].primary_hue, 0.5);
            let dx = pb.sx - pa.sx;
            let dy = pb.sy - pa.sy;
            let nx = -dy * 0.14;
            let ny = dx * 0.14;
            let mut stream = [(0., 0.); 17];
            for (k, pt) in stream.iter_mut().enumerate() {
                let u = k as f32 / 16.;
                let wave = (u * TAU).sin() * (0.65 + 0.35 * (input.time * 0.45).sin());
                *pt = (
                    pa.sx + dx * u + nx * wave,
                    pa.sy + dy * u + ny * wave,
                );
            }
            raw_poly(
                d,
                &stream,
                tint(brighten(col, 0.3), web_alpha * prox * if light { 0.18 } else { 0.30 }),
                1.6,
            );
            for k in 0..5 {
                let u = ((k as f32 / 5.) + input.time * 0.05).fract();
                let wave = (u * TAU).sin();
                let sx = pa.sx + dx * u + nx * wave;
                let sy = pa.sy + dy * u + ny * wave;
                raw_circle(
                    d,
                    sx,
                    sy,
                    1.2,
                    tint(brighten(col, 0.5), web_alpha * prox * 0.55),
                    true,
                    1.,
                );
            }
        }
        d.c.restore();
    }

    // Back-to-front depth sort (larger cz = farther away).
    projected.sort_by(|a, b| b.1.cz.total_cmp(&a.1.cz));

    let bg_cx = bounds.0 + bounds.2 * 0.5;
    let bg_cy = bounds.1 + bounds.3 * 0.45;
    let bg_r = bounds.2.min(bounds.3) * 0.52;

    for &(idx, proj) in &projected {
        let g = &state.galaxies[idx];
        let dragging_this = input.dragging_bank == Some(idx);
        let hovered = !dragging_this && input.hovered_atlas == Some(idx) && atlas_t > 0.75;
        let active = &g.bank == input.active_bank;
        let atlas_r = atlas_radius(g, proj.scale);
        let depth_alpha = (1. - (proj.cz - 3.5) / 14.).clamp(0.45, 1.0);

        let (draw_x, draw_y, draw_r, draw_a) = if active {
            // Seamlessly morph between enveloping deep-background galaxy (atlas_t = 0)
            // and crisp Atlas orb (atlas_t = 1).
            let sx = bg_cx + (proj.sx - bg_cx) * atlas_t;
            let sy = bg_cy + (proj.sy - bg_cy) * atlas_t;
            let r = bg_r + (atlas_r - bg_r) * atlas_t;
            let a = (0.24 + (depth_alpha - 0.24) * atlas_t).clamp(0.24, 1.0);
            (sx, sy, r, a)
        } else {
            if other_alpha <= 1e-3 {
                continue;
            }
            (proj.sx, proj.sy, atlas_r, depth_alpha * other_alpha)
        };

        if dragging_this {
            // Darken and softly diffuse the origin galaxy while it is being dragged so
            // it never looks like two identical galaxies on screen.
            gas_plume(
                d,
                draw_x,
                draw_y,
                draw_r * 1.48,
                draw_r * 0.84,
                g.tilt,
                tint(darken(g.primary_hue, 0.55), 0.26 * draw_a),
                tint(darken(g.secondary_hue, 0.65), 0.08 * draw_a),
            );
            gas_plume(
                d,
                draw_x,
                draw_y,
                draw_r * 0.88,
                draw_r * 0.54,
                g.tilt,
                tint(darken(g.primary_hue, 0.45), 0.20 * draw_a),
                tint(darken(g.primary_hue, 0.70), 0.04 * draw_a),
            );
            continue;
        }

        draw_procedural_galaxy_orb(
            d,
            draw_x,
            draw_y,
            draw_r,
            g,
            input.time,
            light,
            draw_a,
            hovered,
            active && atlas_t > 0.35,
        );
    }
    if label_alpha > 1e-3 && !input.hud.panels.clear {
        let before = d.alpha_mul;
        d.alpha_mul *= label_alpha;
        atlas::labels(d, state, bounds, &projected, input);
        d.alpha_mul = before;
    }
}

// -----------------------------------------------------------------------------
// Unit Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::layout::WIDE_ORBIT;

    #[test]
    fn camera_ecliptic_project_and_unproject_round_trip_exactly() {
        for (yaw, pitch, zoom) in [
            (0., DEFAULT_PITCH, 1.),
            (0.45, 0.42, 1.25),
            (-0.82, 0.95, 0.8),
            (1.6, 0.55, 1.1),
        ] {
            let cam = Camera3D {
                yaw,
                pitch,
                zoom,
                pan: [0.; 3],
            };
            for uv in [[0.5, 0.5], [0.25, 0.75], [0.75, 0.25], [0.1, 0.9], [0.9, 0.1]] {
                let p = cam.project_orbit(WIDE_ORBIT, uv, 0.).expect("visible");
                let back = cam
                    .unproject_ecliptic(WIDE_ORBIT, p.sx, p.sy)
                    .expect("unprojects");
                assert!(
                    (back[0] - uv[0]).abs() < 1e-4 && (back[1] - uv[1]).abs() < 1e-4,
                    "round trip failed for {uv:?}: got {back:?}"
                );
            }
        }
    }

    #[test]
    fn perspective_scales_near_planets_larger_than_far_planets() {
        let cam = Camera3D::default();
        let far = cam.project_orbit(WIDE_ORBIT, [0.5, 0.1], 0.).unwrap();
        let near = cam.project_orbit(WIDE_ORBIT, [0.5, 0.9], 0.).unwrap();
        assert!(near.scale > far.scale * 1.25);
        assert!(near.sy > far.sy);
    }

    #[test]
    fn neighbor_preview_never_expands_the_click_target() {
        let mut state = GalaxyState::default();
        state.ensure_catalog("Solar veil", &Browser::default());
        state.neighbors.truncate(1);
        state.neighbors[0].world_pos = [0.; 3];
        state.neighbors[0].similarity = 0.;
        let p = state.sky_camera().project_world(WIDE_ORBIT, [0.; 3]).unwrap();
        let hover = |dx| state.neighbor_hover(WIDE_ORBIT, p.sx + dx, p.sy);
        assert_eq!(hover(60.), None);
        assert_eq!(hover(35.), Some((0, 0.25)));
        assert!((0.49..=0.5).contains(&hover(11.1).unwrap().1));
        assert_eq!(state.hit_neighbor(WIDE_ORBIT, p.sx + 11.1, p.sy), None);
        assert_eq!(hover(11.), Some((0, 1.)));
        assert_eq!(state.hit_neighbor(WIDE_ORBIT, p.sx + 11., p.sy), Some(0));
    }

    #[test]
    fn galaxy_neighbors_exclude_active_preset_and_stay_outside_heliosphere() {
        let mut state = GalaxyState::default();
        state.ensure_catalog("Solar veil", &Browser::default());
        let stars = state.neighbors();
        assert_eq!(stars.len(), MAX_NEIGHBORS);
        assert!(stars.iter().all(|s| !s.name.eq_ignore_ascii_case("Solar veil")));
        // Solar veil is tagged Pad; closest neighbors should include other Pads.
        let pad_bit = program::tag_mask(&["Pad"]);
        assert!(stars[..6].iter().any(|s| (s.tags & pad_bit) != 0));
        for s in stars {
            assert!(s.world_pos.iter().all(|v| v.is_finite()));
            let horiz = s.world_pos[0].hypot(s.world_pos[2]);
            assert!(horiz >= 1.9 || s.world_pos[1] >= 0.9);
        }
    }

    #[test]
    fn procedural_galaxies_generate_organically_for_banks_and_recents() {
        let mut state = GalaxyState::default();
        let banks = vec![
            PresetBank::All,
            PresetBank::Recents,
            PresetBank::Favourites,
            PresetBank::Factory("Tableau"),
            PresetBank::Factory("Pads"),
            PresetBank::User,
        ];
        let mut browser = Browser::default();
        browser.banks = banks.clone();
        state.ensure_catalog("Initial sound", &browser);
        assert_eq!(state.galaxies.len(), banks.len());
        // Verify galaxies are well-separated in 3D space (not collapsed or grid-identical).
        for i in 0..state.galaxies.len() {
            for j in (i + 1)..state.galaxies.len() {
                let a = state.galaxies[i].atlas_world_pos;
                let b = state.galaxies[j].atlas_world_pos;
                let dist = ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
                assert!(dist > 0.8, "galaxies {i} and {j} overlap: dist={dist}");
            }
        }
    }

    #[test]
    fn camera_orbit_and_zoom_respect_safe_clamps() {
        let mut cam = Camera3D::default();
        cam.orbit_by(2000., 5000.);
        assert!(cam.pitch <= MAX_PITCH && cam.pitch >= MIN_PITCH);
        assert!(cam.yaw.abs() <= MAX_YAW + 1e-5);
        cam.orbit_by(-4000., -10000.);
        assert!((cam.pitch - MIN_PITCH).abs() < 1e-5);
        assert!((cam.yaw + MAX_YAW).abs() < 1e-5);
        for _ in 0..40 {
            cam.zoom_by(10.);
        }
        assert!(cam.zoom <= MAX_ZOOM + 1e-5);
        for _ in 0..40 {
            cam.zoom_by(-10.);
        }
        assert!(cam.zoom >= MIN_ZOOM - 1e-5);
    }

    #[test]
    fn galaxy_sizes_scale_by_patch_count_with_clamping() {
        let make = |count: usize| GalaxyProfile {
            bank: PresetBank::User,
            seed: 42,
            morphology: GalaxyMorphology::EllipticalCluster,
            primary_hue: AQUA,
            secondary_hue: SKY,
            mean_brightness: 0.5,
            preset_count: count,
            atlas_world_pos: [0., 0., -4.],
            tilt: 0.,
        };
        let r0 = atlas_radius(&make(0), 200.);
        let r5 = atlas_radius(&make(5), 200.);
        let r40 = atlas_radius(&make(40), 200.);
        let r200 = atlas_radius(&make(200), 200.);
        let r10000 = atlas_radius(&make(10_000), 200.);
        assert!(r0 >= 16., "empty galaxy stays visible and clickable: {r0}");
        assert!(r5 > r0 + 4., "5-patch galaxy should be larger than empty: {r5} vs {r0}");
        assert!(r40 > r5 + 4., "40-patch galaxy should be larger than 5-patch: {r40} vs {r5}");
        assert!(r200 > r40 + 4., "200-patch galaxy should be larger than 40-patch: {r200} vs {r40}");
        assert!(
            (r10000 - r200).abs() < 1.0 && r10000 <= 86.,
            "huge patch counts clamp cleanly: r200={r200}, r10000={r10000}"
        );
    }

    #[test]
    fn cinematic_parallax_is_heavy_sluggish_and_non_oscillatory() {
        let dt = 1. / 60.;
        let mut g = GalaxyState::default();
        // Rapid jump to right edge (+1.0): first 0.5s should barely budge (heavy inertia).
        for _ in 0..30 {
            g.step_parallax([1., 0.], dt);
        }
        assert!(
            g.parallax[0] > 0.001 && g.parallax[0] < 0.06,
            "expected very sluggish initial response at 0.5s, got {}",
            g.parallax[0]
        );
        // Holding +1.0 for 20s settles smoothly near +1.0 with practically zero overshoot.
        let mut peak = 0.0f32;
        for _ in 0..1200 {
            g.step_parallax([1., 0.], dt);
            peak = peak.max(g.parallax[0]);
            assert!(g.parallax_vel[0].abs() <= PARALLAX_MAX_VEL + 1e-5);
        }
        assert!(
            peak <= 1.01,
            "cinematic pan should not bounce past target, got peak {peak}"
        );
        assert!(
            (g.parallax[0] - 1.0).abs() < 0.04,
            "expected smooth settle near +1.0, got {}",
            g.parallax[0]
        );

        // Quick mouse flick back and forth should barely disturb the heavy camera.
        let mut g_flick = GalaxyState::default();
        for step in 0..18 {
            let target = if step < 9 { 1.0 } else { -1.0 };
            g_flick.step_parallax([target, 0.], dt);
        }
        assert!(
            g_flick.parallax[0].abs() < 0.03,
            "quick cursor flick should barely move heavy camera, got {}",
            g_flick.parallax[0]
        );
    }

    #[test]
    fn parallax_separates_near_and_far_depth_layers() {
        let base = Camera3D::default();
        let shifted = base.with_parallax(1.0, 0.0, 0., [0.; 3]);
        let far_a = base.project_world(WIDE_ORBIT, [0., horizon_y(-20.), -20.]).unwrap();
        let far_b = shifted.project_world(WIDE_ORBIT, [0., horizon_y(-20.), -20.]).unwrap();
        let mid_a = base.project_world(WIDE_ORBIT, [0., horizon_y(-8.), -8.]).unwrap();
        let mid_b = shifted.project_world(WIDE_ORBIT, [0., horizon_y(-8.), -8.]).unwrap();
        let near_a = base.project_world(WIDE_ORBIT, [0., 0., 1.2]).unwrap();
        let near_b = shifted.project_world(WIDE_ORBIT, [0., 0., 1.2]).unwrap();

        let d_far = (far_b.sx - far_a.sx).abs();
        let d_mid = (mid_b.sx - mid_a.sx).abs();
        let d_near = (near_b.sx - near_a.sx).abs();
        assert!(
            d_near > d_mid * 2.5 && d_mid > d_far * 2.0,
            "expected strong depth parallax separation: far={d_far:.1}, mid={d_mid:.1}, near={d_near:.1}"
        );
    }

    #[test]
    fn solar_to_galaxy_transition_eases_in_out_and_redirects_smoothly() {
        assert_eq!(ease_in_out_cubic(0.0), 0.0);
        assert!((ease_in_out_cubic(0.5) - 0.5).abs() < 1e-5);
        assert_eq!(ease_in_out_cubic(1.0), 1.0);
        assert!(ease_in_out_cubic(0.25) < 0.25, "ease-in should start slower than linear");
        assert!(ease_in_out_cubic(0.75) > 0.75, "ease-out should decelerate near end");

        let mut g = GalaxyState::default();
        assert_eq!(g.atlas_progress(false), 0.0);
        assert_eq!(g.atlas_progress(true), 1.0);
        g.start_atlas_transition(true);
        assert!(g.atlas_animating());
        let p0 = g.atlas_progress(true);
        assert!((0.0..=1.0).contains(&p0));
        g.start_atlas_transition(false);
        let p1 = g.atlas_progress(false);
        assert!(
            (p1 - p0).abs() < 0.15,
            "mid-flight redirect should start smoothly from current progress: p0={p0}, p1={p1}"
        );
    }
}
