//! The gate in the world (src/scenes/gate/gatePool.js), its display side: where the stone stands now (risen out of
//! the ground, sunk again as it collapses), the fire's box and opening, whether a body is sealed in the stone, and the
//! words a gate answers with. When it comes and where are the gate's law (dfo-events::gate).

use dfo_events::gate::law::{gate_phase, gate_yaw, GateTimes, GATE_COLLAPSE_MS, GATE_RISE_MS};
use dfo_events::gate::omen::gate_scene_xz;
use dfo_scene::gate::model::{arch_y1, gate_half_w, gate_height, inside_gate_stone, ARCH_PROFILE_N, ARCH_Y0};
use dfo_scene::makers::js::{cos, sin};

/// The collider's bucket for the stone; the fire's reach; the banner's distance (m).
pub const GATE_BUCKET: &str = "wb:gate";
pub const GATE_REACH: f64 = 4.0;
pub const GATE_BANNER_M: f64 = 60.0;
/// The fire's light's reach; it stands at the opening's middle (PORTAL_CENTRE_Y).
pub const GATE_LIGHT_RANGE: f64 = 24.0;
/// How fast the fire eases between sealed and open (per second).
pub const GATE_OPEN_EASE: f64 = 0.6;
/// How far under the ground the crown waits before it rises (m).
pub const RISE_SLACK_M: f64 = 0.3;
/// A refusal said again no sooner than this (ms); a step through the fire counts within this of its plane (m).
pub const GATE_SAY_MS: f64 = 3000.0;
pub const GATE_STEP_M: f64 = 1.5;

/// GATE_TEXT.
pub const TEXT_NAME: &str = "Dagon's Breach";
pub const TEXT_SEALED: &str = "The gate has sealed.";
pub const TEXT_NOT_YET: &str = "The gate will not open to you yet.";
pub fn text_opens_in(left: &str) -> String {
    format!("The gate opens in {left}.")
}
pub fn text_collapses_in(left: &str) -> String {
    format!("The gate has sealed. It collapses in {left}.")
}

/// The gate as the omen stands it: its day, map pixel, spot in the pixel, times and the kill's word.
#[derive(Clone, Debug, PartialEq)]
pub struct Standing {
    pub day: f64,
    pub px: f64,
    pub py: f64,
    pub spot: [f64; 2],
    pub t: GateTimes,
    pub fell_at: Option<f64>,
}

/// Its place now: its phase, its foot (the rise in y), the ground, its turn, its fade, whether wholly risen, and
/// whether it stands on the coarse ground of a pixel not built yet.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub day: f64,
    pub phase: &'static str,
    pub origin: [f64; 3],
    pub ground: f64,
    pub yaw: f64,
    pub fade: f64,
    pub risen: bool,
    pub coarse: bool,
}

/// gatePlacement: the gate's place in the scene at `now`, or None where it stands nowhere. `pixel_translation` the
/// pixel's place in the scene, `height_at` the built ground, `ground_at` the coarse ground of a pixel not built.
pub fn gate_placement(
    g: &Standing,
    pixel_translation: impl Fn(f64, f64) -> [f64; 3],
    height_at: impl Fn(f64, f64) -> f64,
    now: f64,
    ground_at: Option<&dyn Fn(f64, f64, f64, f64) -> f64>,
) -> Option<Place> {
    let [x, z] = gate_scene_xz(g.spot, pixel_translation(g.px, g.py));
    let mut ground = height_at(x, z);
    let coarse = !ground.is_finite();
    if coarse {
        ground = ground_at.map_or(f64::NAN, |f| f(g.px, g.py, x, z));
    }
    if !ground.is_finite() {
        return None;
    }
    let phase = gate_phase(Some(&g.t), now, g.fell_at);
    let (mut rise, mut fade) = (1.0, 1.0);
    if phase == "rising" {
        rise = ((now - g.t.rise_at) / GATE_RISE_MS).clamp(0.0, 1.0);
        fade = rise;
    }
    if phase == "collapsing" {
        let end = match g.fell_at.filter(|f| f.is_finite()) {
            Some(f) => f.min(g.t.wrath_at),
            None => g.t.wrath_at,
        };
        let sink = ((now - end) / GATE_COLLAPSE_MS).clamp(0.0, 1.0);
        rise = 1.0 - sink;
        fade = 1.0 - sink;
    }
    if matches!(phase, "gone" | "quiet" | "omen") {
        return None;
    }
    let eased = rise * rise * (3.0 - 2.0 * rise);
    let yaw = gate_yaw(g.day);
    let mut sunk = gate_height() + RISE_SLACK_M;
    if rise < 1.0 && !coarse {
        let hw = gate_half_w();
        for e in [-hw, hw] {
            let h = height_at(x + cos(yaw) * e, z - sin(yaw) * e);
            if h.is_finite() {
                sunk = sunk.max(gate_height() + RISE_SLACK_M + (ground - h));
            }
        }
    }
    Some(Place {
        day: g.day,
        phase,
        origin: [x, ground - (1.0 - eased) * sunk, z],
        ground,
        yaw,
        fade,
        risen: rise >= 1.0,
        coarse,
    })
}

/// openingHalfWidth: the fire's half-width at height `y` over the foot, from the arch's profile.
pub fn opening_half_width(profile: &[f32; ARCH_PROFILE_N], y: f64) -> f64 {
    let y1 = arch_y1();
    if !(y >= ARCH_Y0 && y <= y1) {
        return 0.0;
    }
    let t = ((y - ARCH_Y0) / (y1 - ARCH_Y0)) * (ARCH_PROFILE_N - 1) as f64;
    let i = (ARCH_PROFILE_N - 1).min(t.floor() as usize);
    let j = (ARCH_PROFILE_N - 1).min(i + 1);
    let (a, b) = (f64::from(profile[i]), f64::from(profile[j]));
    a + (b - a) * (t - i as f64)
}

/// fireBox: the fire's slab (its widest half-width, the arch's height, a metre deep) turned with the gate and boxed.
pub fn fire_box(place: &Place, profile: &[f32; ARCH_PROFILE_N], half_w: Option<f64>) -> ([f64; 3], [f64; 3]) {
    let w = half_w.unwrap_or_else(|| profile.iter().fold(f64::NEG_INFINITY, |m, &v| m.max(f64::from(v))));
    let (c, s, o) = (cos(place.yaw), sin(place.yaw), place.origin);
    let mut min = [f64::INFINITY, o[1] + ARCH_Y0, f64::INFINITY];
    let mut max = [f64::NEG_INFINITY, o[1] + arch_y1(), f64::NEG_INFINITY];
    for lx in [-w, w] {
        for lz in [-0.5, 0.5] {
            let (x, z) = (o[0] + c * lx + s * lz, o[2] - s * lx + c * lz);
            min[0] = min[0].min(x);
            max[0] = max[0].max(x);
            min[2] = min[2].min(z);
            max[2] = max[2].max(z);
        }
    }
    (min, max)
}

/// The capsule's axis heights a body is asked at: its foot's sphere, its middle, its head's sphere (radius 0.35).
pub const SEALED_AT: [f64; 3] = [0.35, 0.9, 1.8 - 0.35];

/// gateLocal: a scene point in the gate's own frame (x across the arch, y up from its foot, z through the fire).
pub fn gate_local(place: &Place, p: [f64; 3]) -> [f64; 3] {
    let (dx, dz) = (p[0] - place.origin[0], p[2] - place.origin[2]);
    let (c, s) = (cos(place.yaw), sin(place.yaw));
    [c * dx - s * dz, p[1] - place.origin[1], s * dx + c * dz]
}
/// inGateRoot: is a body with its feet at `p` sealed in the stone?
pub fn in_gate_root(place: &Place, p: [f64; 3]) -> bool {
    let [lx, ly, lz] = gate_local(place, p);
    SEALED_AT.iter().any(|h| inside_gate_stone([lx, ly + h, lz]))
}
