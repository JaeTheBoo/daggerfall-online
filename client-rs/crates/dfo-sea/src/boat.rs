//! The player's own boat at her helm: Come Sail Away's helm and way as the runtime steps them
//! (`src/systems/comeSailAway/comeSailAway.js` updateSailing, lateUpdateSailing, the bob of lateUpdateBoats, the wind's
//! UpdateWind and RotateWind, FixedUpdate's current, UpdateBoatCargoMod), its leaves (`src/systems/comeSailAway/ladenRest.js`, `src/systems/comeSailAway/peaceWay.js`,
//! `src/systems/helmWay.js` sailFreeGain, `src/systems/comeSailAway/comeSailAwayHulls.js`) and Unity's float32 vector and quaternion arithmetic it runs on
//! (`src/systems/comeSailAway/comeSailAway.js` vAdd..quatRotateTowards, `src/world/quat.js`, `src/world/unityAnimator.js` quatEuler). Bit for bit with the
//! JS.
//!
//! The scene stays the caller's: where the hull's five nodes stand on land or water and what her sweeps meet are asked
//! of it through two closures, as the JS asks its terrain and Physics.SphereCastAll. The sails hang from the hull's
//! mesh through their own chains of local rotations, a boom's among them, so the trim moves what the canvas reads.
//!
//! The client decides: her way, her place and her wind are all the helm's own. To own them the game server would run
//! this step on the keys and say her pose, as it says a captain's.

use dfo_motor::jsmath::{cos, fround as f, hypot, max as js_max, min as js_min, sin, sqrt};

use crate::helm::{point_of_sail, sea_wind, steerage, WIND_RATED};

pub use dfo_js::jsmath::acos;

pub type V3 = [f64; 3];
pub type Quat = [f64; 4];

const PI: f64 = std::f64::consts::PI;
const V_UP: V3 = [0.0, 1.0, 0.0];
const V_FORWARD: V3 = [0.0, 0.0, 1.0];
const V_BACK: V3 = [0.0, 0.0, -1.0];
const V_RIGHT: V3 = [1.0, 0.0, 0.0];
const ZERO: V3 = [0.0; 3];

// ── src/world/quat.js and src/world/unityAnimator.js ──────────────────────────────────────────

fn norm3(v: V3) -> V3 {
    let l = hypot(&[v[0], v[1], v[2]]);
    if l > 0.0 {
        [v[0] / l, v[1] / l, v[2] / l]
    } else {
        [0.0; 3]
    }
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// `quatMultiply`: the Hamilton product a * b.
pub fn quat_multiply(a: Quat, b: Quat) -> Quat {
    let [ax, ay, az, aw] = a;
    let [bx, by, bz, bw] = b;
    [
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    ]
}

/// `quatAngleAxis`: Quaternion.AngleAxis(degrees, axis).
pub fn quat_angle_axis(deg: f64, axis: V3) -> Quat {
    let a = norm3(axis);
    let h = (deg * PI) / 180.0 / 2.0;
    let s = sin(h);
    [a[0] * s, a[1] * s, a[2] * s, cos(h)]
}

/// `quatRotate`: a vector turned by a unit quaternion.
pub fn quat_rotate(q: Quat, v: V3) -> V3 {
    let u = [q[0], q[1], q[2]];
    let w = q[3];
    let uv = cross(u, v);
    let uuv = cross(u, uv);
    [v[0] + 2.0 * (w * uv[0] + uuv[0]), v[1] + 2.0 * (w * uv[1] + uuv[1]), v[2] + 2.0 * (w * uv[2] + uuv[2])]
}

/// `quatSlerp`: Quaternion.Slerp, t clamped, the shorter arc.
pub fn quat_slerp(a: Quat, b: Quat, t: f64) -> Quat {
    let k = js_max(0.0, js_min(1.0, t));
    let mut d = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    let mut bb = b;
    if d < 0.0 {
        d = -d;
        bb = [-b[0], -b[1], -b[2], -b[3]];
    }
    let (s0, s1) = if d > 0.9995 {
        (1.0 - k, k)
    } else {
        let th = acos(js_min(1.0, d));
        let sn = sin(th);
        (sin((1.0 - k) * th) / sn, sin(k * th) / sn)
    };
    let out = [a[0] * s0 + bb[0] * s1, a[1] * s0 + bb[1] * s1, a[2] * s0 + bb[2] * s1, a[3] * s0 + bb[3] * s1];
    let l = or_one(hypot(&out));
    [out[0] / l, out[1] / l, out[2] / l, out[3] / l]
}

/// `quatEuler`: Unity's Euler order, y then x then z.
pub fn quat_euler(x: f64, y: f64, z: f64) -> Quat {
    quat_multiply(quat_angle_axis(y, V_UP), quat_multiply(quat_angle_axis(x, V_RIGHT), quat_angle_axis(z, V_FORWARD)))
}

/// JS `x || 1` for a number.
fn or_one(x: f64) -> f64 {
    if x == 0.0 || x.is_nan() {
        1.0
    } else {
        x
    }
}

/// `normalizeQ` (lateUpdateSailing's).
fn normalize_q(q: Quat) -> Quat {
    let l = or_one(hypot(&q));
    [q[0] / l, q[1] / l, q[2] / l, q[3] / l]
}

// ── Unity's float32 vector arithmetic (src/systems/comeSailAway/comeSailAway.js) ─────────────────────────

const K_EPSILON: f64 = 9.999999747378752e-6; // f(1e-5)
const RAD2DEG: f64 = 57.295780181884766; // f(57.29578)
fn k_epsilon_sq() -> f64 {
    f(K_EPSILON * K_EPSILON)
}

pub fn v_add(a: V3, b: V3) -> V3 {
    [f(f(a[0]) + f(b[0])), f(f(a[1]) + f(b[1])), f(f(a[2]) + f(b[2]))]
}
pub fn v_sub(a: V3, b: V3) -> V3 {
    [f(f(a[0]) - f(b[0])), f(f(a[1]) - f(b[1])), f(f(a[2]) - f(b[2]))]
}
pub fn v_scale(a: V3, s: f64) -> V3 {
    [f(f(a[0]) * f(s)), f(f(a[1]) * f(s)), f(f(a[2]) * f(s))]
}
pub fn v_dot(a: V3, b: V3) -> f64 {
    f(f(f(f(a[0]) * f(b[0])) + f(f(a[1]) * f(b[1]))) + f(f(a[2]) * f(b[2])))
}
pub fn v_sqr_magnitude(a: V3) -> f64 {
    v_dot(a, a)
}
pub fn v_magnitude(a: V3) -> f64 {
    f(sqrt(v_sqr_magnitude(a)))
}
/// `vNormalized`: zero under kEpsilon.
pub fn v_normalized(a: V3) -> V3 {
    let m = v_magnitude(a);
    if m > K_EPSILON {
        [f(f(a[0]) / m), f(f(a[1]) / m), f(f(a[2]) / m)]
    } else {
        ZERO
    }
}
/// `vEquals`: Vector3's `==`.
pub fn v_equals(a: V3, b: V3) -> bool {
    v_sqr_magnitude(v_sub(a, b)) < k_epsilon_sq()
}
/// `vProjectOnPlane`.
pub fn v_project_on_plane(v: V3, n: V3) -> V3 {
    let sqr_mag = v_dot(n, n);
    if sqr_mag < 1.401298e-45 {
        return v.map(f);
    }
    let d = v_dot(v, n);
    [0, 1, 2].map(|i| f(f(v[i]) - f(f(f(n[i]) * d) / sqr_mag)))
}
/// `vMoveTowards`: Vector3.MoveTowards and Vector2.MoveTowards.
pub fn v_move_towards<const N: usize>(current: [f64; N], target: [f64; N], max_distance_delta: f64) -> [f64; N] {
    let to: [f64; N] = std::array::from_fn(|i| f(f(target[i]) - f(current[i])));
    let mut sqdist = 0.0;
    for t in to {
        sqdist = f(sqdist + f(t * t));
    }
    let md = f(max_distance_delta);
    if sqdist == 0.0 || (md >= 0.0 && sqdist <= f(md * md)) {
        return target.map(f);
    }
    let dist = f(sqrt(sqdist));
    std::array::from_fn(|i| f(f(current[i]) + f(f(to[i] / dist) * md)))
}
/// `mathfMoveTowards`.
pub fn mathf_move_towards(current: f64, target: f64, max_delta: f64) -> f64 {
    let d = f(f(target) - f(current));
    if d.abs() <= f(max_delta) {
        return f(target);
    }
    f(f(current) + f((if d >= 0.0 { 1.0 } else { -1.0 }) * f(max_delta)))
}
/// `mathfClamp`: a NaN passes through.
pub fn mathf_clamp(v: f64, min: f64, max: f64) -> f64 {
    if v < min {
        min
    } else if v > max {
        max
    } else {
        v
    }
}
pub fn mathf_lerp(a: f64, b: f64, t: f64) -> f64 {
    f(f(a) + f(f(f(b) - f(a)) * mathf_clamp(f(t), 0.0, 1.0)))
}
pub fn mathf_lerp_unclamped(a: f64, b: f64, t: f64) -> f64 {
    f(f(a) + f(f(f(b) - f(a)) * f(t)))
}
pub fn v_cross(a: V3, b: V3) -> V3 {
    [
        f(f(f(a[1]) * f(b[2])) - f(f(a[2]) * f(b[1]))),
        f(f(f(a[2]) * f(b[0])) - f(f(a[0]) * f(b[2]))),
        f(f(f(a[0]) * f(b[1])) - f(f(a[1]) * f(b[0]))),
    ]
}
/// `vAngle`: Vector3.Angle in degrees.
pub fn v_angle(from: V3, to: V3) -> f64 {
    let num = f(sqrt(f(v_sqr_magnitude(from) * v_sqr_magnitude(to))));
    if num < 1e-15 {
        return 0.0;
    }
    let num2 = mathf_clamp(f(v_dot(from, to) / num), -1.0, 1.0);
    f(f(acos(num2)) * RAD2DEG)
}
/// `vSignedAngle`.
pub fn v_signed_angle(from: V3, to: V3, axis: V3) -> f64 {
    let num = v_angle(from, to);
    let c = v_cross(from, to);
    let s = f(f(f(f(axis[0]) * c[0]) + f(f(axis[1]) * c[1])) + f(f(axis[2]) * c[2]));
    f(num * if s >= 0.0 { 1.0 } else { -1.0 })
}
/// `vRotateTowards`: Vector3.RotateTowards, the engine's own.
pub fn v_rotate_towards(current: V3, target: V3, max_radians_delta: f64, max_magnitude_delta: f64) -> V3 {
    let num = v_magnitude(current);
    let num2 = v_magnitude(target);
    if num > K_EPSILON && num2 > K_EPSILON {
        let from = v_scale(current, f(1.0 / num));
        let to = v_scale(target, f(1.0 / num2));
        let num3 = v_dot(from, to);
        if num3 > f(1.0 - K_EPSILON) {
            return v_move_towards(current, target, max_magnitude_delta);
        }
        let turned = |axis: V3, radians: f64| {
            v_scale(
                quat_rotate(quat_angle_axis(f(f(radians) * RAD2DEG), axis), from).map(f),
                clamped_move(num, num2, max_magnitude_delta),
            )
        };
        if num3 < f(-1.0 + K_EPSILON) {
            return turned(ortho_normal_vector_fast(from), max_radians_delta);
        }
        return turned(v_normalized(v_cross(from, to)), js_min(f(max_radians_delta), f(acos(num3))));
    }
    v_move_towards(current, target, max_magnitude_delta)
}
fn clamped_move(lhs: f64, rhs: f64, clamped_delta: f64) -> f64 {
    let delta = f(rhs - lhs);
    if delta > 0.0 {
        f(lhs + js_min(delta, f(clamped_delta)))
    } else {
        f(lhs - js_min(f(-delta), f(clamped_delta)))
    }
}
fn ortho_normal_vector_fast(n: V3) -> V3 {
    if n[2].abs() > f(std::f64::consts::FRAC_1_SQRT_2) {
        let k = f(1.0 / f(sqrt(f(f(n[1] * n[1]) + f(n[2] * n[2])))));
        return [0.0, f(-n[2] * k), f(n[1] * k)];
    }
    let k = f(1.0 / f(sqrt(f(f(n[0] * n[0]) + f(n[1] * n[1])))));
    [f(-n[1] * k), f(n[0] * k), 0.0]
}
/// `quatAngleUnity`: Quaternion.Angle.
pub fn quat_angle_unity(a: Quat, b: Quat) -> f64 {
    let dot = f(f(f(f(a[0] * b[0]) + f(a[1] * b[1])) + f(a[2] * b[2])) + f(a[3] * b[3]));
    if dot > f(1.0 - 0.000001) {
        0.0
    } else {
        f(f(f(acos(js_min(dot.abs(), 1.0))) * 2.0) * RAD2DEG)
    }
}
/// `quatRotateTowards`.
pub fn quat_rotate_towards(from: Quat, to: Quat, max_degrees_delta: f64) -> Quat {
    let num = quat_angle_unity(from, to);
    if num == 0.0 {
        return to;
    }
    quat_slerp(from, to, js_min(1.0, f(max_degrees_delta / num)))
}
fn conj(q: Quat) -> Quat {
    [-q[0], -q[1], -q[2], q[3]]
}
fn flat(v: V3) -> V3 {
    v_project_on_plane(v, V_UP)
}
fn forward_of(rot: Quat) -> V3 {
    quat_rotate(rot, V_FORWARD).map(f)
}

// ── the leaves ──────────────────────────────────────────────────────────────────

/// `src/systems/comeSailAway/ladenRest.js` swingStep: `(rest, toward)`.
pub fn swing_step(swing: f64, current: f64, cargo_mod: f64) -> (bool, f64) {
    let against = swing * current < 0.0 && cargo_mod < 1.0;
    (against || swing.abs() < current.abs(), if against { 0.0 } else { swing })
}
/// `src/systems/comeSailAway/ladenRest.js` wayRests.
pub fn way_rests(wanted: f64, was: f64, dot: f64) -> bool {
    wanted < was && (wanted == 0.0 || dot >= f(f(wanted * was) * 0.999))
}
/// `src/systems/comeSailAway/peaceWay.js` PEACE_WAY.
pub const PEACE_WAY: f64 = 1.15;
/// `src/systems/comeSailAway/peaceWay.js` peaceShare, of a number the seam handed (none is 1).
pub fn peace_share(k: f64) -> f64 {
    if k.is_finite() {
        js_max(1.0, js_min(PEACE_WAY, k))
    } else {
        1.0
    }
}
/// `src/systems/helmWay.js` HELM_WAY's rates: a sail's way coming on, a coast, a sail's helm coming over.
pub const HELM_WAY_SAIL_ACCEL: f64 = 3.5;
pub const HELM_WAY_COAST: f64 = 3.0;
pub const HELM_WAY_TURN_ACCEL_SAIL: f64 = 2.4;
/// `src/systems/helmWay.js` SAIL_FREE.pace and CARGO_HOLD_MISSING.
pub const SAIL_FREE_PACE: f64 = 1.2;
pub const CARGO_HOLD_MISSING: f64 = 3.0;
/// `src/systems/helmWay.js` SAIL_FREE_GAINS, by hull and variant.
pub fn sail_free_gains(hull: i64) -> &'static [f64] {
    match hull {
        1 => &[1.065, 1.159, 2.071, 1.19, 1.233, 1.212, 2.131],
        2 => &[1.643],
        3 => &[2.131],
        4 => &[1.798],
        _ => &[],
    }
}
/// `src/systems/helmWay.js` sailFreeGain: her rig's, her hull's first for a variant it lacks, 1 for none.
pub fn sail_free_gain(hull: i64, variant: i64) -> f64 {
    let g = sail_free_gains(hull);
    usize::try_from(variant).ok().and_then(|v| g.get(v)).or(g.first()).copied().unwrap_or(1.0)
}
/// `src/systems/comeSailAway/comeSailAwayHulls.js` HULL_PRICES and HULL_WEIGHTS.
pub const HULL_PRICES: [f64; 5] = [4000.0, 8000.0, 100000.0, 200000.0, 150000.0];
pub const HULL_WEIGHTS: [f64; 5] = [30.0, 120.0, 2400.0, 48000.0, 240000.0];
pub const PACKED_WEIGHT_MAX: f64 = HULL_WEIGHTS[1];
/// `packedHullWeight`: NaN for a hull the table lacks, as `Math.min(undefined, ..)` is.
pub fn packed_hull_weight(hull: i64) -> f64 {
    usize::try_from(hull).ok().and_then(|h| HULL_WEIGHTS.get(h)).map_or(f64::NAN, |w| js_min(*w, PACKED_WEIGHT_MAX))
}
/// `hullFromMessage` and `variantFromMessage`.
pub fn hull_from_message(message: f64) -> f64 {
    (message / 10.0).trunc() % 10.0
}
pub fn variant_from_message(message: f64) -> f64 {
    message % 10.0
}
/// `cargoModWords`.
pub fn cargo_mod_words(m: f64) -> Option<&'static str> {
    if m < 0.5 {
        Some("You're going to need a bigger boat")
    } else if m < 1.0 {
        Some("The boat draws a little lower than usual")
    } else {
        None
    }
}

// ── the boat, her settings and a frame's inputs ─────────────────────────────────

/// A sail's kind (the Boat's SailsSquare, SailsLateen, SailsGaff, SailsStay; any other drawn as a square one).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SailKind {
    Square,
    Lateen,
    Gaff,
    Stay,
    Other,
}
/// A boom's kind, by its name (`Square`, `Lateen`, `Gaff`, else none the trim moves).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoomKind {
    Square,
    Lateen,
    Gaff,
    Other,
}
/// A link of a node's chain of local rotations from under the hull's mesh: a fixed one, or a boom's.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Link {
    Fixed(Quat),
    Boom(usize),
}
#[derive(Debug, Clone, PartialEq)]
pub struct Sail {
    pub kind: SailKind,
    pub small: bool,
    pub large: bool,
    /// Its Animator's `Stowed`; a sail with no Animator is never stowed or raised.
    pub stowed: bool,
    pub has_animator: bool,
    /// The local rotations from the mesh's child down to the sail itself.
    pub chain: Vec<Link>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Boom {
    pub kind: BoomKind,
    /// The local rotations from the mesh's child down to the boom's parent.
    pub above: Vec<Quat>,
    pub local: Quat,
    /// The sail whose Animator its first active child is (none: read as stowed).
    pub stow_from: Option<usize>,
}
/// The prefab's Handling, Rudder, Animation and Cargo modifiers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Modifiers {
    pub move_speed_oar: f64,
    pub move_accel_oar: f64,
    pub move_speed_sail: f64,
    pub move_accel_sail: f64,
    pub turn_speed_oar: f64,
    pub turn_accel_oar: f64,
    pub turn_speed_sail: f64,
    pub turn_accel_sail: f64,
    pub animation: f64,
    pub rudder: f64,
    pub cargo_threshold: f64,
}
/// The boat at the helm: what of `Boat` the helm reads and moves.
#[derive(Debug, Clone, PartialEq)]
pub struct Hull {
    pub hull: i64,
    pub variant: i64,
    pub crewed: bool,
    pub mods: Modifiers,
    /// Her GameObject's place and rotation, and her MeshObject's local rotation (the bob).
    pub pos: V3,
    pub rot: Quat,
    pub mesh_rot: Quat,
    /// NodeTileMapIndices: centre, bow, stern, starboard, port - 0 is water.
    pub nodes: [f64; 5],
    pub sails: Vec<Sail>,
    pub booms: Vec<Boom>,
    /// PASSAGE-PACE: her way laid each step.
    pub way: f64,
}

impl Hull {
    fn chain_rot(&self, links: impl Iterator<Item = Quat>) -> Quat {
        links.fold(quat_multiply(self.rot, self.mesh_rot), quat_multiply)
    }
    fn sail_rot(&self, i: usize) -> Quat {
        let Some(s) = self.sails.get(i) else { return self.rot };
        self.chain_rot(s.chain.iter().map(|l| match *l {
            Link::Fixed(q) => q,
            Link::Boom(b) => self.booms.get(b).map_or([0.0, 0.0, 0.0, 1.0], |b| b.local),
        }))
    }
    fn boom_rot(&self, b: &Boom) -> Quat {
        self.chain_rot(b.above.iter().copied().chain(std::iter::once(b.local)))
    }
    fn gain(&self) -> f64 {
        sail_free_gain(self.hull, self.variant)
    }
    fn has(&self, k: SailKind) -> bool {
        self.sails.iter().any(|s| s.kind == k)
    }
    /// `CanSail`: every node on water.
    pub fn can_sail(&self) -> bool {
        self.nodes.iter().all(|v| *v == 0.0)
    }
    /// `IsBeached`: more than three nodes off water.
    pub fn is_beached(&self) -> bool {
        self.nodes.iter().filter(|v| **v != 0.0).count() > 3
    }
    fn node_on_water(&self, i: usize) -> bool {
        self.nodes[i] == 0.0
    }
}

/// The mod's settings the helm reads, with its defaults.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    /// Handling.{Oar,Sail}{MoveSpeed,MoveAcceleration,TurnSpeed,TurnAcceleration}.
    pub oar_move_speed: f64,
    pub sail_move_speed: f64,
    pub oar_move_accel: f64,
    pub sail_move_accel: f64,
    pub oar_turn_speed: f64,
    pub sail_turn_speed: f64,
    pub oar_turn_accel: f64,
    pub sail_turn_accel: f64,
    pub auto_trimming: bool,
    pub auto_stow_square: bool,
    pub waves: bool,
    pub cargo_threshold: f64,
    pub player_weight: bool,
    pub player_carried_weight: bool,
    pub cart_carried_weight: bool,
    pub horse_item: bool,
    pub cart_item: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Settings {
            oar_move_speed: 1.0,
            sail_move_speed: 1.0,
            oar_move_accel: 1.0,
            sail_move_accel: 1.0,
            oar_turn_speed: 1.0,
            sail_turn_speed: 1.0,
            oar_turn_accel: 1.0,
            sail_turn_accel: 1.0,
            auto_trimming: true,
            auto_stow_square: true,
            waves: true,
            cargo_threshold: 500.0,
            player_weight: true,
            player_carried_weight: true,
            cart_carried_weight: true,
            horse_item: false,
            cart_item: false,
        }
    }
}

/// SERPENT4: a gale about her.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gale {
    pub wind: f64,
    pub turn: f64,
}
/// HOLDINGS and CAPTAIN-TREE: her refit's numbers (NaN where it has none).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Refit {
    pub speed: f64,
    pub oars: f64,
    pub turn: f64,
    pub cargo: f64,
}
impl Default for Refit {
    fn default() -> Self {
        Refit { speed: f64::NAN, oars: f64::NAN, turn: f64::NAN, cargo: f64::NAN }
    }
}
/// QUAYS: her hands warping her in - her place on the water (x, z) and her turn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Warp {
    pub pos: [f64; 2],
    pub rot: Quat,
}

/// One frame's keys and the host's seams.
#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    /// Time.deltaTime and Time.time.
    pub dt: f64,
    pub time: f64,
    /// Held: MoveRight, MoveLeft, Run, the trim keys.
    pub move_right: bool,
    pub move_left: bool,
    pub run: bool,
    pub trim_right: bool,
    pub trim_left: bool,
    pub trim_modifier: bool,
    /// Pressed this frame: the ladder's up (MoveForwards or sail up), its down, the sail toggle.
    pub up: bool,
    pub down: bool,
    pub toggle_sail: bool,
    pub horizontal: f64,
    pub autorun: bool,
    /// `peaceWay` (NaN: none handed), `wayScale` under oars and under sail, `brake`.
    pub peace: f64,
    pub way_scale: [f64; 2],
    pub brake: f64,
    pub gale: Option<Gale>,
    pub drift: Option<V3>,
    pub warp: Option<Warp>,
    pub refit: Refit,
    pub sail_refused: Option<String>,
    /// The Firmament's `sailSpeed` (percent).
    pub firm_sail: f64,
    /// The player's terrain is built (`playerTerrain() != null`).
    pub ground_built: bool,
}
impl Default for Frame {
    fn default() -> Self {
        Frame {
            dt: 0.0,
            time: 0.0,
            move_right: false,
            move_left: false,
            run: false,
            trim_right: false,
            trim_left: false,
            trim_modifier: false,
            up: false,
            down: false,
            toggle_sail: false,
            horizontal: 0.0,
            autorun: false,
            peace: f64::NAN,
            way_scale: [1.0, 1.0],
            brake: 0.0,
            gale: None,
            drift: None,
            warp: None,
            refit: Refit::default(),
            sail_refused: None,
            firm_sail: 0.0,
            ground_built: true,
        }
    }
}

/// The helm's state: the runtime's fields its step reads and writes.
#[derive(Debug, Clone, PartialEq)]
pub struct BoatState {
    pub sail_position: i32,
    pub oar_throttle: i32,
    pub sail_way: f64,
    pub move_vector_current: V3,
    pub move_vector_target: V3,
    pub wind_vector_target: V3,
    pub wind_vector_current: V3,
    /// RotateWind's coroutines running (each UpdateWind starts one).
    pub wind_turns: u32,
    pub turn_target: f64,
    pub turn_current: f64,
    pub velocity_target: V3,
    pub velocity_current: V3,
    pub collision_vector: V3,
    pub collision_directions: Vec<V3>,
    pub last_boat_position: V3,
    pub last_boat_direction: V3,
    pub input_current: [f64; 2],
    pub oar_mode_timer: f64,
    pub boat_cargo_mod: f64,
    pub cargo_threshold: f64,
    pub last_weight: f64,
    pub current_vector: V3,
    pub time_scale_index: usize,
    pub gale: Option<Gale>,
    pub trim_angle: f64,
    pub trim_angle_square: f64,
    pub irons_for: f64,
    pub irons_told: bool,
    /// This helm's Ship handling, taken at StartSailing: the responsive helm or the mod's own.
    pub responsive: bool,
}
impl Default for BoatState {
    fn default() -> Self {
        BoatState {
            sail_position: 0,
            oar_throttle: 0,
            sail_way: 0.0,
            move_vector_current: ZERO,
            move_vector_target: ZERO,
            wind_vector_target: V_FORWARD,
            wind_vector_current: V_FORWARD,
            wind_turns: 0,
            turn_target: 0.0,
            turn_current: 0.0,
            velocity_target: ZERO,
            velocity_current: ZERO,
            collision_vector: ZERO,
            collision_directions: Vec::new(),
            last_boat_position: ZERO,
            last_boat_direction: ZERO,
            input_current: [0.0; 2],
            oar_mode_timer: 0.0,
            boat_cargo_mod: 1.0,
            cargo_threshold: 0.0,
            last_weight: 0.0,
            current_vector: ZERO,
            time_scale_index: 0,
            gale: None,
            trim_angle: 0.0,
            trim_angle_square: 0.0,
            irons_for: 0.0,
            irons_told: false,
            responsive: true,
        }
    }
}

/// What a step said: the HUD's lines and the fatigue her oars cost.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Said {
    pub hud: Vec<String>,
    pub fatigue: f64,
}

/// `TIME_SCALES`: the helm's time dial's steps.
pub const TIME_SCALES: [f64; 5] = [1.0, 5.0, 10.0, 15.0, 30.0];
/// The texts the helm says.
pub const IRONS_TEXT: &str = "In irons: the wind is dead ahead. Strike sail and row to turn.";
pub const OAR_ASTERN_TEXT: &str = "Already rowing astern.";
const IRONS_TELL_DEG: f64 = 40.0;
const IRONS_TELL_WAY: f64 = 0.4;
const IRONS_TELL_S: f64 = 2.0;
const CSA_BRAKE_MAX: f64 = 20.0;
const OAR_MODE_TIME: f64 = 1.0;
const OAR_FATIGUE: f64 = 11.0;

fn oar_rung_text(rung: i32) -> &'static str {
    match rung {
        -1 => "Oars: backing water.",
        0 => "Oars: at rest.",
        _ => "Oars: pulling ahead.",
    }
}

/// The step's context: the state, the boat, the settings and the frame.
struct Helm<'a> {
    st: &'a mut BoatState,
    b: &'a mut Hull,
    set: &'a Settings,
    fr: &'a Frame,
    said: &'a mut Said,
}

impl Helm<'_> {
    fn dt(&self) -> f64 {
        f(self.fr.dt)
    }
    fn resp(&self) -> bool {
        self.st.responsive
    }
    fn laden(&self, rest: bool) -> f64 {
        if rest {
            1.0
        } else {
            self.st.boat_cargo_mod
        }
    }
    fn peace(&self) -> f64 {
        f(peace_share(if self.fr.peace.is_nan() { 1.0 } else { self.fr.peace }))
    }
    fn way_hurt(&self, under_sail: bool) -> f64 {
        f(js_max(0.0, js_min(1.0, self.fr.way_scale[usize::from(under_sail)])))
    }
    fn rig(&self, k: f64) -> f64 {
        if k.is_finite() && k > 0.0 {
            f(k)
        } else {
            1.0
        }
    }
    fn gale_wind(&self, wind: f64) -> f64 {
        self.st.gale.map_or(wind, |g| js_max(wind, WIND_RATED * g.wind))
    }
    fn gale_turn(&self) -> f64 {
        self.st.gale.map_or(1.0, |g| g.turn)
    }
    fn firm_sail(&self) -> f64 {
        1.0 + self.fr.firm_sail / 100.0
    }
    fn wind_len(&self) -> f64 {
        v_magnitude(self.st.wind_vector_current)
    }
    fn trim_auto(&self) -> bool {
        self.resp() || self.set.auto_trimming
    }
    fn oar_speed(&self, hurt: f64) -> f64 {
        let m = &self.b.mods;
        f(f(f(f(f(f(2.0 * f(self.set.oar_move_speed)) * self.st.boat_cargo_mod) * f(m.move_speed_oar)) * hurt)
            * self.rig(self.fr.refit.oars))
            * self.peace())
    }
    fn sail_speed(&self, hurt: f64) -> f64 {
        let m = &self.b.mods;
        f(f(f(f(f(f(2.0 * f(self.set.sail_move_speed)) * self.st.boat_cargo_mod) * f(m.move_speed_sail)) * hurt)
            * self.rig(self.fr.refit.speed))
            * self.peace())
    }
    fn move_speed(&self) -> f64 {
        let hurt = self.way_hurt(self.st.sail_position != 0);
        if self.st.sail_position == 0 {
            self.oar_speed(hurt)
        } else {
            self.sail_speed(hurt)
        }
    }
    fn move_accel(&self, rest: bool) -> f64 {
        if self.fr.brake > 0.0 {
            f(js_min(CSA_BRAKE_MAX, self.fr.brake))
        } else {
            self.move_accel_own(rest)
        }
    }
    fn move_accel_own(&self, rest: bool) -> f64 {
        let m = &self.b.mods;
        let fr = self.fr;
        if self.st.sail_position == 0
            && (self.st.oar_throttle != 0 || fr.autorun || (fr.run && (fr.move_right || fr.move_left)))
        {
            let oar = f(f(f(f(f(self.set.oar_move_accel)) * self.laden(rest)) * f(m.move_accel_oar)) * self.peace());
            if self.resp() && v_magnitude(self.st.move_vector_current) > v_magnitude(self.st.velocity_target) {
                return js_max(oar, self.coast_accel(rest));
            }
            return oar;
        }
        if self.st.sail_position == 1 {
            let wind = if self.resp() { f(self.gale_wind(sea_wind(self.wind_len()))) } else { self.wind_len() };
            let rate = f(f(f(f(
                f(f(f(f(0.2) * f(self.set.sail_move_accel)) * wind) * self.laden(rest)) * f(m.move_accel_sail)
            ) * if self.resp() { HELM_WAY_SAIL_ACCEL } else { 1.0 })
                * self.rig(fr.refit.speed))
                * self.peace());
            return if self.resp() { f(rate * f(self.b.gain())) } else { rate };
        }
        self.coast_accel(rest)
    }
    fn coast_accel(&self, rest: bool) -> f64 {
        let coast =
            f(f(f(f(f(0.2) * f(self.set.sail_move_accel)) * self.laden(rest)) * f(self.b.mods.move_accel_sail))
                * if self.resp() { HELM_WAY_COAST } else { 1.0 });
        let way = v_magnitude(self.st.move_vector_current);
        let share = if way > 0.0 { js_min(1.0, self.st.sail_way / way) } else { 0.0 };
        if !self.resp() || !(share > 0.0) {
            return coast;
        }
        let gain = self.b.gain();
        if share >= 1.0 {
            f(coast * f(gain))
        } else {
            f(coast * f(1.0 + (gain - 1.0) * share))
        }
    }
    fn turn_speed(&self) -> f64 {
        let m = &self.b.mods;
        let rig = self.rig(self.fr.refit.turn);
        if self.st.sail_position == 0 {
            return f(f(f(f(20.0 * f(self.set.oar_turn_speed)) * self.st.boat_cargo_mod) * f(m.turn_speed_oar)) * rig);
        }
        f(f(f(f(f(10.0 * f(self.set.sail_turn_speed)) * self.st.boat_cargo_mod) * f(m.turn_speed_sail))
            * self.gale_turn())
            * rig)
    }
    fn turn_accel(&self, rest: bool) -> f64 {
        let m = &self.b.mods;
        if self.st.sail_position == 0 && (self.fr.move_right || self.fr.move_left) {
            return f(f(f(10.0 * f(self.set.oar_turn_accel)) * self.laden(rest)) * f(m.turn_accel_oar));
        }
        f(f(f(f(f(5.0 * f(self.set.sail_turn_accel)) * self.laden(rest)) * f(m.turn_accel_sail))
            * if self.resp() { HELM_WAY_TURN_ACCEL_SAIL } else { 1.0 })
            * self.gale_turn())
    }
    fn input_target(&self) -> [f64; 2] {
        let h = f(self.fr.horizontal);
        if !(self.st.oar_throttle != 0 || h != 0.0 || self.fr.autorun) {
            return [0.0, 0.0];
        }
        if self.fr.autorun {
            [h, 1.0]
        } else {
            [h, f64::from(self.st.oar_throttle)]
        }
    }
    /// CanTurnLeft (`right` false) and CanTurnRight: a collision on the side the stern swings into refuses it.
    fn can_turn(&self, right: bool) -> bool {
        let fwd = quat_rotate(self.b.rot, V_FORWARD);
        let side = quat_rotate(self.b.rot, V_RIGHT);
        self.st.collision_directions.iter().all(|c| {
            let (num, num2) = (v_dot(fwd, *c), v_dot(side, *c));
            let refused = if right {
                (num >= 0.0 && num2 >= 0.0) || (num < 0.0 && num2 < 0.0)
            } else {
                (num >= 0.0 && num2 < 0.0) || (num < 0.0 && num2 >= 0.0)
            };
            !refused
        })
    }
    fn say(&mut self, s: &str) {
        self.said.hud.push(s.to_string());
    }
    fn heading_to_wind(&self) -> f64 {
        v_signed_angle(flat(forward_of(self.b.rot)), flat(self.st.wind_vector_current), V_UP)
    }

    // ── the sails ──
    fn get_sail_power(&self, crest: bool, all: bool) -> f64 {
        let mut num = 0.0;
        for (i, sail) in self.b.sails.iter().enumerate() {
            if !all && sail.stowed {
                continue;
            }
            let fwd = forward_of(self.b.sail_rot(i));
            let num3 = if crest {
                if matches!(sail.kind, SailKind::Lateen | SailKind::Gaff | SailKind::Stay) {
                    135.0
                } else {
                    0.0
                }
            } else {
                v_angle(flat(self.st.wind_vector_current), flat(fwd))
            };
            let mut num2;
            match sail.kind {
                SailKind::Lateen => {
                    num2 = if num3 <= 135.0 {
                        f(mathf_lerp(50.0, 100.0, f(num3 / 135.0)) / 100.0)
                    } else if !(num3 <= 165.0) {
                        0.0
                    } else {
                        f(mathf_lerp(100.0, 50.0, f(f(num3 - 135.0) / 30.0)) / 100.0)
                    };
                    if !crest && v_signed_angle(fwd, self.st.wind_vector_current, V_UP) > 0.0 {
                        num2 = f(num2 * f(0.85));
                    }
                    if num2 < 0.0 {
                        num2 = f(num2 * f(0.5));
                    }
                }
                SailKind::Gaff | SailKind::Stay => {
                    let (lo, hi) = if sail.kind == SailKind::Gaff { (50.0, 100.0) } else { (20.0, 80.0) };
                    num2 = if !(num3 <= 135.0) {
                        f(mathf_lerp_unclamped(hi, 0.0, f(f(num3 - 135.0) / 15.0)) / 100.0)
                    } else {
                        f(mathf_lerp_unclamped(lo, hi, f(num3 / 135.0)) / 100.0)
                    };
                    if num2 < 0.0 {
                        num2 = f(num2 * f(0.25));
                    }
                }
                SailKind::Square | SailKind::Other => {
                    num2 = f(mathf_lerp_unclamped(100.0, 0.0, f(num3 / 90.0)) / 100.0);
                    if num2 < 0.0 {
                        num2 = f(num2 * 2.0);
                    }
                }
            }
            if sail.small {
                num2 = match sail.kind {
                    SailKind::Gaff => f(num2 * f(0.5)),
                    SailKind::Stay => f(num2 * f(0.3)),
                    _ => f(num2 * f(0.4)),
                };
            } else if sail.large {
                num2 = f(num2 * f(1.5));
            }
            num = f(num + num2);
        }
        num
    }
    fn free_drive(&self, canvas: f64) -> f64 {
        let off_run = self.heading_to_wind().abs();
        let pos = if self.st.gale.is_some() { 1.0 } else { point_of_sail(off_run) };
        f(f(f(canvas * f(pos)) * f(self.gale_wind(sea_wind(self.wind_len())))) * f(SAIL_FREE_PACE * self.firm_sail()))
    }
    fn stow(&mut self, i: usize, stowed: bool) {
        if let Some(s) = self.b.sails.get_mut(i) {
            if s.has_animator {
                s.stowed = stowed;
            }
        }
    }
    fn stow_all(&mut self, kind: Option<SailKind>, stowed: bool) {
        for i in 0..self.b.sails.len() {
            if kind.is_none_or(|k| self.b.sails[i].kind == k) {
                self.stow(i, stowed);
            }
        }
    }
    fn toggle_sails(&mut self) {
        if self.b.sails.is_empty() {
            self.say("Boat does not have any sail.");
        } else if self.st.sail_position == 0 {
            self.raise_sails();
        } else {
            self.lower_sails();
        }
    }
    fn raise_sails(&mut self) {
        if let Some(refused) = self.fr.sail_refused.clone().filter(|s| !s.is_empty()) {
            self.said.hud.push(refused);
            return;
        }
        if !self.b.can_sail() {
            self.say("Unable to raise sail. Boat is obstructed.");
            return;
        }
        self.say("Sail raised!");
        let flag = self.heading_to_wind().abs() > 90.0;
        for i in 0..self.b.sails.len() {
            if self.b.sails[i].kind != SailKind::Square || !self.set.auto_stow_square || !flag || self.resp() {
                self.stow(i, false);
            }
        }
        self.st.sail_position = 1;
        self.st.oar_throttle = 0;
    }
    fn lower_sails(&mut self) {
        self.say("Sail lowered!");
        self.stow_all(None, true);
        self.st.sail_position = 0;
    }
    fn has_large_square_sail_with_gaff(&self) -> bool {
        self.b.sails.iter().any(|s| s.kind == SailKind::Square && !s.small) && self.b.has(SailKind::Gaff)
    }
    fn first_square(&self) -> Option<&Sail> {
        self.b.sails.iter().find(|s| s.kind == SailKind::Square)
    }
    fn toggle_square_sails(&mut self) {
        let Some(first) = self.first_square() else { return };
        if first.stowed {
            self.say("Square sails raised!");
            self.stow_all(Some(SailKind::Square), false);
        } else {
            self.say("Square sails lowered!");
            self.stow_all(Some(SailKind::Square), true);
        }
    }
    fn square_handled(&self) -> bool {
        self.b.has(SailKind::Square)
            && (self.b.has(SailKind::Lateen) || self.b.has(SailKind::Gaff))
            && !self.set.auto_stow_square
    }
    /// `squareStowed`: a first square sail with no Animator reads as stowed.
    fn square_stowed(&self) -> bool {
        self.first_square().is_none_or(|s| !s.has_animator || s.stowed)
    }
    fn more_sail(&mut self) {
        if self.b.sails.is_empty() {
            return self.say("Boat does not have any sail.");
        }
        if self.st.sail_position == 0 {
            return self.raise_sails();
        }
        if self.square_handled() && self.square_stowed() {
            return self.toggle_square_sails();
        }
        self.say("All sail is set.");
    }
    fn less_sail(&mut self) {
        if self.b.sails.is_empty() {
            return self.say("Boat does not have any sail.");
        }
        if self.st.sail_position == 0 {
            return self.say("The sails are stowed.");
        }
        if self.square_handled() && !self.square_stowed() {
            return self.toggle_square_sails();
        }
        self.lower_sails();
    }
    fn ladder_up(&mut self) {
        if self.st.sail_position > 0 {
            return self.more_sail();
        }
        if self.st.oar_throttle < 1 {
            self.st.oar_throttle += 1;
            return self.say(oar_rung_text(self.st.oar_throttle));
        }
        self.more_sail();
    }
    fn ladder_down(&mut self) {
        if self.st.sail_position > 0 {
            self.less_sail();
            if self.st.sail_position == 0 {
                self.st.oar_throttle = 1;
                self.say(oar_rung_text(1));
            }
            return;
        }
        if self.st.oar_throttle > -1 {
            self.st.oar_throttle -= 1;
            return self.say(oar_rung_text(self.st.oar_throttle));
        }
        self.say(OAR_ASTERN_TEXT);
    }
    fn in_irons(&self) -> bool {
        if self.st.sail_position == 0 || self.b.sails.is_empty() || self.resp() {
            return false;
        }
        if !(self.st.boat_cargo_mod > 0.0) {
            return false;
        }
        self.heading_to_wind().abs() >= 180.0 - IRONS_TELL_DEG && self.st.move_vector_current[2] < IRONS_TELL_WAY
    }
    fn manual_trim(&mut self) {
        let dt = self.dt();
        let square_only = !self.b.has(SailKind::Lateen) && !self.b.has(SailKind::Gaff);
        let st = &mut *self.st;
        if self.fr.trim_right {
            if self.fr.trim_modifier || square_only {
                if st.trim_angle_square < 45.0 {
                    st.trim_angle_square = f(st.trim_angle_square + f(15.0 * dt));
                }
            } else if st.trim_angle < 90.0 {
                st.trim_angle = f(st.trim_angle + f(15.0 * dt));
            }
        }
        if self.fr.trim_left {
            if self.fr.trim_modifier || square_only {
                if st.trim_angle_square > -45.0 {
                    st.trim_angle_square = f(st.trim_angle_square - f(15.0 * dt));
                }
            } else if st.trim_angle > -90.0 {
                st.trim_angle = f(st.trim_angle - f(15.0 * dt));
            }
        }
        for boom in &mut self.b.booms {
            let a = if boom.kind == BoomKind::Square { st.trim_angle_square } else { st.trim_angle };
            boom.local = quat_angle_axis(a, V_UP);
        }
    }
    fn auto_trim(&mut self, num6: f64) {
        let mut num12 = mathf_clamp(num6, -45.0, 45.0);
        let (mut num13, mut num14) = (0.0, 0.0);
        if num6 > 0.0 && num6 <= 90.0 {
            num14 = mathf_lerp(-90.0, -45.0, f(num6 / 90.0));
            num13 = num14;
        } else if num6 > 90.0 && num6 <= 180.0 {
            num14 = mathf_lerp(-45.0, 0.0, f(f(num6 - 90.0) / 60.0));
            num13 = mathf_lerp(-45.0, 0.0, f(f(num6 - 90.0) / 75.0));
        } else if num6 <= 0.0 && num6 > -90.0 {
            num14 = mathf_lerp(90.0, 45.0, f(num6 / -90.0));
            num13 = num14;
        } else if num6 <= -90.0 && num6 > -180.0 {
            num14 = mathf_lerp(45.0, 0.0, f(f(num6 + 90.0) / -60.0));
            num13 = mathf_lerp(45.0, 0.0, f(f(num6 + 90.0) / -75.0));
        }
        if self.has_large_square_sail_with_gaff() {
            num14 = num14.clamp(-30.0, 30.0);
            num12 = num12.clamp(-30.0, 30.0);
        }
        let dt = self.dt();
        let step = f(100.0 * dt);
        for k in 0..self.b.booms.len() {
            let boom = &self.b.booms[k];
            let flag2 = boom.stow_from.and_then(|i| self.b.sails.get(i)).is_none_or(|s| s.stowed);
            let local = boom.local;
            let to = match boom.kind {
                BoomKind::Square => {
                    quat_rotate_towards(local, quat_angle_axis(if flag2 { 0.0 } else { num12 }, V_UP), step)
                }
                BoomKind::Lateen => {
                    quat_rotate_towards(local, quat_angle_axis(if flag2 { 0.0 } else { num13 }, V_UP), step)
                }
                BoomKind::Gaff if flag2 => quat_rotate_towards(local, quat_angle_axis(0.0, V_UP), step),
                BoomKind::Gaff => {
                    let num16 = v_signed_angle(
                        forward_of(self.b.boom_rot(boom)),
                        forward_of(self.b.rot),
                        quat_rotate(self.b.rot, V_UP).map(f),
                    );
                    let num15 =
                        if (num16 < 0.0 && num16 < num14) || (num16 > 0.0 && num16 > num14) { 300.0 } else { 100.0 };
                    quat_rotate_towards(local, quat_angle_axis(num14, V_UP), f(num15 * dt))
                }
                BoomKind::Other => continue,
            };
            self.b.booms[k].local = to;
        }
    }
    fn update_sails(&mut self) {
        if !self.b.can_sail() {
            self.lower_sails();
            self.st.move_vector_current = ZERO;
            self.st.move_vector_target = ZERO;
            self.st.time_scale_index = 0;
        }
        let free = self.resp();
        if !self.b.sails.is_empty() {
            let num6 = self.heading_to_wind();
            let flag = num6.abs() > 90.0;
            if !free && self.set.auto_stow_square {
                for i in 0..self.b.sails.len() {
                    let s = &self.b.sails[i];
                    if s.kind == SailKind::Square && s.has_animator && flag != s.stowed {
                        self.stow(i, flag);
                    }
                }
            }
            if self.trim_auto() {
                self.auto_trim(num6);
            }
        }
        let num17 = f(f(self.get_sail_power(false, false) * self.wind_len()) * f(self.firm_sail()));
        let num18 = if self.fr.move_right {
            1.0
        } else if self.fr.move_left {
            -1.0
        } else {
            0.0
        };
        let way = v_magnitude(self.st.move_vector_current);
        let answer = if self.resp() { steerage(way / self.b.gain()) } else { way };
        self.st.turn_target = f(num18 * f(f(f(answer) * f(self.b.mods.rudder)) / 10.0));
        let drive = if free { self.free_drive(self.get_sail_power(true, false)) } else { num17 };
        self.st.move_vector_target = v_scale(V_FORWARD, drive);
        if (self.st.turn_target > 0.0 && !self.can_turn(true)) || (self.st.turn_target < 0.0 && !self.can_turn(false)) {
            self.st.turn_target = 0.0 - num18;
            self.st.turn_current = self.st.turn_target;
        }
    }
    fn oars(&mut self) {
        let dt = self.dt();
        let fr = self.fr;
        if !self.b.crewed && (v_sqr_magnitude(self.st.move_vector_target) > 0.0 || self.st.turn_target > 0.0) {
            if self.st.oar_mode_timer >= OAR_MODE_TIME {
                self.st.oar_mode_timer = 0.0;
                self.said.fatigue += OAR_FATIGUE;
            } else {
                self.st.oar_mode_timer = f(self.st.oar_mode_timer + dt);
            }
        }
        let (mut num3, mut num4, mut num5) = (0.0, 0.0, 0.0);
        if fr.autorun {
            self.st.oar_throttle = 0;
        }
        if (self.st.oar_throttle > 0 || fr.autorun) && self.b.node_on_water(0) {
            num3 = 1.0;
        } else if self.st.oar_throttle < 0 && self.b.node_on_water(2) {
            num3 = -1.0;
        }
        if fr.run {
            if fr.move_right && self.b.node_on_water(2) {
                num4 = 0.5;
            } else if fr.move_left && self.b.node_on_water(3) {
                num4 = -0.5;
            }
        } else if self.st.oar_throttle < 0 {
            if fr.move_right {
                num5 = -1.0;
            } else if fr.move_left {
                num5 = 1.0;
            }
        } else if fr.move_right {
            num5 = 1.0;
        } else if fr.move_left {
            num5 = -1.0;
        }
        self.st.turn_target = num5;
        self.st.move_vector_target = v_add(v_scale(V_FORWARD, num3), v_scale(V_RIGHT, num4));
        if (self.st.turn_target > 0.0 && !self.can_turn(true)) || (self.st.turn_target < 0.0 && !self.can_turn(false)) {
            self.st.turn_target = 0.0 - num5;
            self.st.turn_current = self.st.turn_target;
        }
    }

    fn update_sailing(&mut self) {
        let dt = self.dt();
        self.st.gale = if self.resp() { self.fr.gale } else { None };
        if self.b.is_beached() && v_sqr_magnitude(self.st.move_vector_current) > 0.0 {
            self.st.move_vector_current = ZERO;
            self.st.move_vector_target = ZERO;
            self.st.time_scale_index = 0;
        }
        if self.fr.up {
            self.ladder_up();
        } else if self.fr.down {
            self.ladder_down();
        }
        let target = self.input_target();
        self.st.input_current =
            v_move_towards(self.st.input_current, target, f(f(self.b.mods.animation) * f(1.0 * dt)));
        if self.fr.toggle_sail {
            if self.st.sail_position > 0
                && self.b.has(SailKind::Square)
                && !self.set.auto_stow_square
                && self.fr.trim_modifier
                && (self.b.has(SailKind::Lateen) || self.b.has(SailKind::Gaff))
            {
                self.toggle_square_sails();
            } else {
                self.toggle_sails();
            }
        }
        let irons = self.in_irons();
        self.st.irons_for = if irons { f(self.st.irons_for + dt) } else { 0.0 };
        if self.st.irons_for >= IRONS_TELL_S && !self.st.irons_told {
            self.st.irons_told = true;
            self.say(IRONS_TEXT);
        } else if !irons {
            self.st.irons_told = false;
        }
        if !self.trim_auto() {
            self.manual_trim();
        }
        if self.st.sail_position == 0 {
            self.oars();
        } else {
            self.update_sails();
        }
        let (rest, toward) =
            swing_step(f(self.st.turn_target * self.turn_speed()), self.st.turn_current, self.st.boat_cargo_mod);
        self.st.turn_current = mathf_move_towards(self.st.turn_current, toward, f(self.turn_accel(rest) * dt));
        self.st.velocity_target = v_scale(self.st.move_vector_target, self.move_speed());
        let was = v_magnitude(self.st.move_vector_current);
        self.st.sail_way = js_min(self.st.sail_way, was);
        let rest = way_rests(
            v_magnitude(self.st.velocity_target),
            was,
            v_dot(self.st.velocity_target, self.st.move_vector_current),
        );
        self.st.move_vector_current =
            v_move_towards(self.st.move_vector_current, self.st.velocity_target, f(self.move_accel(rest) * dt));
        let way = v_magnitude(self.st.move_vector_current);
        self.st.sail_way = if way < was {
            self.st.sail_way * (way / was)
        } else if self.st.sail_position == 1 {
            self.st.sail_way + (way - was)
        } else {
            self.st.sail_way
        };
    }
}

/// StartSailing's part of the helm: her oars at rest, no canvas of this helm's yet, and the Ship handling it keeps.
/// The caller then weighs her load ([`update_boat_cargo_mod`]) and reads her nodes ([`update_current_boat_nodes`]).
pub fn start_sailing(st: &mut BoatState, responsive: bool) {
    st.oar_throttle = 0;
    st.sail_way = 0.0;
    st.responsive = responsive;
}

/// `updateSailing`: Update's sailing arm - the ladder, the sails, the oars, the helm's swing and her way.
pub fn update_sailing(st: &mut BoatState, b: &mut Hull, set: &Settings, fr: &Frame) -> Said {
    let mut said = Said::default();
    Helm { st, b, set, fr, said: &mut said }.update_sailing();
    said
}

/// `UpdateCurrentBoatNodes`: her nodes read (`nodes`), then the sweeps (`sweep`: the directions off what they met, flat
/// and unit, as CheckCollision pushes them).
pub fn update_current_boat_nodes(
    st: &mut BoatState,
    b: &mut Hull,
    nodes: &mut dyn FnMut(&Hull) -> [f64; 5],
    sweep: &mut dyn FnMut(&Hull) -> Vec<V3>,
) {
    b.nodes = nodes(b);
    check_collision(st, b, sweep);
}

fn check_collision(st: &mut BoatState, b: &Hull, sweep: &mut dyn FnMut(&Hull) -> Vec<V3>) {
    st.collision_directions = sweep(b);
    if st.collision_directions.is_empty() {
        st.collision_vector = ZERO;
        return;
    }
    st.time_scale_index = 0;
    let combined = st.collision_directions.iter().fold(ZERO, |v, d| v_add(v, *d));
    st.collision_vector = v_normalized(quat_rotate(conj(b.rot), combined).map(f));
}

/// `lateUpdateSailing`: her nodes and sweeps read again once she has moved, then the move - her way, the current and
/// the drift under her, a collision's push, translated in her own frame and turned about up.
pub fn late_update_sailing(
    st: &mut BoatState,
    b: &mut Hull,
    fr: &Frame,
    nodes: &mut dyn FnMut(&Hull) -> [f64; 5],
    sweep: &mut dyn FnMut(&Hull) -> Vec<V3>,
) {
    let dt = f(fr.dt);
    let fwd = quat_rotate(b.rot, V_FORWARD);
    if !v_equals(st.last_boat_position, b.pos) || !v_equals(st.last_boat_direction, fwd) {
        st.last_boat_position = b.pos.map(f);
        st.last_boat_direction = fwd.map(f);
        update_current_boat_nodes(st, b, nodes, sweep);
    } else if b.is_beached() && fr.ground_built {
        b.nodes = nodes(b);
        if !b.is_beached() {
            check_collision(st, b, sweep);
        }
    }
    b.way = 0.0;
    if b.is_beached() {
        return;
    }
    if let Some(w) = fr.warp {
        st.move_vector_current = ZERO;
        st.velocity_current = ZERO;
        st.turn_current = 0.0;
        let p = [f(w.pos[0]), b.pos[1], f(w.pos[1])];
        if p.iter().all(|x| x.is_finite()) {
            b.pos = p;
        }
        let q = normalize_q(w.rot);
        if q.iter().all(|x| x.is_finite()) {
            b.rot = q;
        }
        return;
    }
    let flow = fr.drift.map_or(st.current_vector, |d| v_add(st.current_vector, d));
    let mut val = quat_rotate(conj(b.rot), flow).map(f);
    if !v_equals(st.collision_vector, ZERO) {
        if v_dot(st.move_vector_current, st.collision_vector) <= 0.0 {
            st.move_vector_current =
                v_add(v_project_on_plane(st.move_vector_current, st.collision_vector), st.collision_vector);
        }
        if v_dot(val, st.collision_vector) < 0.0 {
            val = v_project_on_plane(val, st.collision_vector);
        }
    }
    st.velocity_current = v_add(st.move_vector_current, val);
    b.way = v_magnitude(st.velocity_current);
    let step = v_scale(st.velocity_current, dt);
    let p = v_add(b.pos, quat_rotate(b.rot, step).map(f));
    if p.iter().all(|x| x.is_finite()) {
        b.pos = p;
    }
    let q = normalize_q(quat_multiply(b.rot, quat_angle_axis(f(f(st.turn_current) * dt), V_UP)));
    if q.iter().all(|x| x.is_finite()) {
        b.rot = q;
    }
}

/// lateUpdateBoats' bob of the boat at the helm, `index` her row in AllBoats: rolled into her turn, rocked by the wind.
/// Her canvas hangs from it, so the sails read it.
pub fn bob(st: &BoatState, b: &mut Hull, time: f64, index: usize) {
    if b.is_beached() {
        return;
    }
    let magnitude = v_magnitude(st.wind_vector_current);
    let m = v_magnitude(st.move_vector_current);
    let wake = f(2.0 * f(0.25));
    let num = if m < wake { 0.0 } else { f(f(st.turn_current / 10.0) * f(f(m * f(0.1)) / 2.0)) };
    let mut num2 = f(f(time) + index as f64);
    num2 = f(num2 / TIME_SCALES.get(st.time_scale_index).copied().unwrap_or(1.0));
    let roll =
        f(mathf_clamp(f(f(0.0 - num) * 5.0), -30.0, 30.0) + f(f(sin(f(f(num2 * f(0.5)) * magnitude))) * magnitude));
    let pitch = f(f(f(sin(f(num2 * magnitude))) * magnitude) * f(b.mods.animation));
    b.mesh_rot = quat_euler(pitch, 0.0, roll);
}

/// A boat's load as the cargo rule weighs it: her hold's cargo, the player and what they carry.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Load {
    pub cargo: f64,
    pub female: bool,
    pub carried: f64,
    pub wagon: f64,
    pub horse: bool,
    pub cart: bool,
}

/// `cargoLoad`: her load and the threshold it is weighed against.
pub fn cargo_load(b: &Hull, set: &Settings, load: &Load, refit_cargo: f64, responsive: bool) -> (f64, f64) {
    let mut num = f(load.cargo);
    if set.player_weight {
        num = f(num + if load.female { 120.0 } else { 175.0 });
    }
    if set.player_carried_weight {
        num = f(num + f(load.carried));
    }
    if set.cart_carried_weight {
        num = f(num + f(load.wagon));
    }
    if set.horse_item && load.horse {
        num = f(num + 800.0);
    }
    if set.cart_item && load.cart {
        num = f(num + 400.0);
    }
    let hold = if !(b.mods.cargo_threshold > 0.0) && responsive { CARGO_HOLD_MISSING } else { b.mods.cargo_threshold };
    let k = if refit_cargo.is_finite() && refit_cargo > 0.0 { f(refit_cargo) } else { 1.0 };
    (num, f(f(f(set.cargo_threshold) * f(hold)) * k))
}

/// `UpdateBoatCargoMod`: her load against her hold; the words said when her load changed.
pub fn update_boat_cargo_mod(
    st: &mut BoatState,
    b: &Hull,
    set: &Settings,
    load: &Load,
    refit_cargo: f64,
) -> Option<&'static str> {
    let (num, threshold) = cargo_load(b, set, load, refit_cargo, st.responsive);
    st.boat_cargo_mod = mathf_clamp(f(2.0 - f(num / threshold)), 0.0, 1.0);
    st.cargo_threshold = threshold;
    if st.last_weight != num {
        st.last_weight = num;
        return cargo_mod_words(st.boat_cargo_mod);
    }
    None
}

/// `sailWayOf`: her way under sail as she lies, every sail drawing.
pub fn sail_way_of(st: &BoatState, b: &mut Hull, set: &Settings, fr: &Frame) -> f64 {
    let mut said = Said::default();
    let mut st = st.clone();
    let h = Helm { st: &mut st, b, set, fr, said: &mut said };
    if h.b.sails.is_empty() {
        return 0.0;
    }
    let drive = if h.resp() {
        h.free_drive(h.get_sail_power(true, true))
    } else {
        f(f(h.get_sail_power(false, true) * h.wind_len()) * f(h.firm_sail()))
    };
    f(drive * h.sail_speed(h.way_hurt(true)))
}

/// `oarWayOf`: her way under oars, pulling whole.
pub fn oar_way_of(st: &BoatState, b: &mut Hull, set: &Settings, fr: &Frame) -> f64 {
    let mut said = Said::default();
    let mut st = st.clone();
    let h = Helm { st: &mut st, b, set, fr, said: &mut said };
    h.oar_speed(h.way_hurt(false))
}

/// `WEATHER_TYPE`'s three UpdateWind reads.
pub const WEATHER_FOG: i64 = 3;
pub const WEATHER_RAIN: i64 = 4;
pub const WEATHER_THUNDER: i64 = 5;

/// `UpdateWind`: none indoors; outdoors `strength` (Random.Range(1f, 2f)) scaled by the weather, along right turned by
/// the hour, flipped south of row 250, then `turn` (Random.Range(-4, 4)) fifteen degrees steps; one more RotateWind
/// started, its first step at once.
// The JS reads these from its own seams (the weather, the hour, the map row, two rolls); here each is the caller's.
#[allow(clippy::too_many_arguments)]
pub fn update_wind(
    st: &mut BoatState,
    inside: bool,
    weather: i64,
    hour: f64,
    map_y: f64,
    strength: f64,
    turn: f64,
    dt: f64,
) {
    if inside {
        st.wind_vector_target = ZERO;
        st.wind_vector_current = ZERO;
        return;
    }
    let mut num = f(strength);
    if weather == WEATHER_FOG {
        num = f(num * f(0.1));
    } else if weather == WEATHER_RAIN {
        num = f(num * f(1.5));
    } else if weather == WEATHER_THUNDER {
        num = f(num * 2.0);
    }
    let mut right = if hour <= 6.0 || hour >= 18.0 { v_add(V_RIGHT, V_FORWARD) } else { v_add(V_RIGHT, V_BACK) };
    if map_y > 250.0 {
        right = v_scale(right, -1.0);
    }
    let num2 = f(15.0 * turn);
    let val = quat_rotate(quat_angle_axis(num2, V_UP), right).map(f);
    st.wind_vector_target = v_scale(v_normalized(val), num);
    if rotate_wind(st, dt) {
        st.wind_turns += 1;
    }
}

/// `RotateWind`'s step: the wind turned toward its target; false once the two are one.
pub fn rotate_wind(st: &mut BoatState, dt: f64) -> bool {
    if v_equals(st.wind_vector_current, st.wind_vector_target) {
        return false;
    }
    st.wind_vector_current = v_rotate_towards(st.wind_vector_current, st.wind_vector_target, f(f(0.1) * f(dt)), 1.0);
    true
}

/// `endOfFrame` for the wind: each RotateWind running steps once.
pub fn end_of_frame(st: &mut BoatState, dt: f64) {
    let mut left = 0;
    for _ in 0..st.wind_turns {
        if rotate_wind(st, dt) {
            left += 1;
        }
    }
    st.wind_turns = left;
}

/// FixedUpdate's current (with the waves on): toward the land the player's quarter faces once a pixel's neighbours are
/// known (`neighbors[x][z]`, true for land), else none on a block's water and half the wind on the sea.
pub fn fixed_update_current(
    st: &mut BoatState,
    set: &Settings,
    neighbors: Option<&[[bool; 3]; 3]>,
    player: V3,
    night: bool,
    block_water: bool,
) {
    if !set.waves {
        return;
    }
    if let Some(n) = neighbors {
        let mut num = f(st.wind_vector_current[0]);
        if player[0] > f(614.4) && n[2][1] {
            num = 1.0;
        } else if player[0] < f(204.8) && n[0][1] {
            num = -1.0;
        }
        let mut num2 = f(st.wind_vector_current[2]);
        if player[2] > f(614.4) && n[1][0] {
            num2 = 1.0;
        } else if player[2] < f(204.8) && n[1][2] {
            num2 = -1.0;
        }
        st.current_vector =
            v_scale(v_scale(v_normalized([num, 0.0, num2]), v_magnitude(st.wind_vector_current)), f(0.5));
        if n[1][1] {
            st.current_vector = v_scale(st.current_vector, -1.0);
        }
        if night {
            st.current_vector = v_scale(st.current_vector, -1.0);
        }
    } else if block_water {
        st.current_vector = ZERO;
    } else {
        st.current_vector = v_scale(st.wind_vector_current, f(0.5));
    }
}
