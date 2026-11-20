//! The pistol's stances on the Morrowind skeleton (src/combat/gun/pistolStance.js): where the gun hand's wrist goes
//! so the pistol stands in the stance, the pair's second hand in the mirror, the free hand at the side - a climb rig
//! request (dfo-mw `climb_rig`), solved by that rig's own solver.
//!
//! Every distance is a share of the right arm's length, read off the posed skeleton: the table holds no number about
//! any one body.

// NaN must fall through these guards as the JS's `!(a > b)` does.
#![allow(clippy::neg_cmp_op_on_partial_ord)]
use dfo_mw::affine::Affine;
use dfo_mw::climb_rig::{apply_climb_rig, climb_bones, hand_frame, ClimbBones, ClimbOut, ClimbReq, Limb, LimbBones};
use dfo_mw::jsmath::{hypot, v8math};
use dfo_mw::nif::Ref;
use dfo_mw::skin::{skeleton_space_matrices, Pose, Skeleton};
use std::collections::HashMap;
use std::f64::consts::PI;

type V3 = [f64; 3];
/// A row-major 3x3 in f64 (the JS's plain arrays); products rounded to f32 where the JS's mat33Mul stores them.
type M3 = [f64; 9];

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn len(a: V3) -> f64 {
    hypot(&a)
}
fn norm(a: V3) -> V3 {
    let l = len(a);
    if l > 1e-12 {
        [a[0] / l, a[1] / l, a[2] / l]
    } else {
        [0.0; 3]
    }
}
fn lerp3(a: V3, b: V3, t: f64) -> V3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
fn apply(m: &M3, v: V3) -> V3 {
    [
        m[0] * v[0] + m[1] * v[1] + m[2] * v[2],
        m[3] * v[0] + m[4] * v[1] + m[5] * v[2],
        m[6] * v[0] + m[7] * v[1] + m[8] * v[2],
    ]
}
fn transpose(m: &M3) -> M3 {
    [m[0], m[3], m[6], m[1], m[4], m[7], m[2], m[5], m[8]]
}
/// src/formats/morrowind/mwNifMesh.js mat33Mul: f64 products stored in a Float32Array.
fn mul(a: &M3, b: &M3) -> M3 {
    let mut o = [0.0; 9];
    for r in 0..3 {
        for c in 0..3 {
            o[r * 3 + c] = (a[r * 3] * b[c] + a[r * 3 + 1] * b[3 + c] + a[r * 3 + 2] * b[6 + c]) as f32 as f64;
        }
    }
    o
}
/// A rig matrix's turn, its uniform scale divided out.
fn turn_of(a: &M3) -> M3 {
    let s = hypot(&[a[0], a[3], a[6]]);
    let s = if s == 0.0 || s.is_nan() { 1.0 } else { s };
    a.map(|v| v / s)
}
fn from_columns(x: V3, y: V3, z: V3) -> M3 {
    [x[0], y[0], z[0], x[1], y[1], z[1], x[2], y[2], z[2]]
}
fn mirrored(v: V3) -> V3 {
    [-v[0], v[1], v[2]]
}
const RAD: f64 = PI / 180.0;
const MIRROR_X: M3 = [-1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
const IDENTITY: M3 = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
const L: usize = 0;
const R: usize = 1;

/// A gun hand's stance, for the right hand: the grip from its anchor (a share of the arm), the barrel's pitch down,
/// yaw toward the body's left and cant (degrees), and the elbow's way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GunStance {
    pub grip: V3,
    pub pitch: f64,
    pub yaw: f64,
    pub cant: f64,
    pub pole: V3,
}
/// The free left hand's stance: the wrist from the left shoulder (or the eye), its fingers', palm's and elbow's ways,
/// and how far the fingers close.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FreeStance {
    pub at: V3,
    pub fingers: V3,
    pub palm: V3,
    pub pole: V3,
    pub curl: f64,
}
/// One view's stances: the single gun's idle and aim, the pair's, the free hand's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StanceSet {
    pub low: GunStance,
    pub aim: GunStance,
    pub pair_low: GunStance,
    pub pair_aim: GunStance,
    pub free_low: FreeStance,
    pub free_aim: FreeStance,
}
/// The table, third person and first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PistolStances {
    pub third: StanceSet,
    pub first: StanceSet,
}

const fn gs(grip: V3, pitch: f64, yaw: f64, pole: V3) -> GunStance {
    GunStance { grip, pitch, yaw, cant: 0.0, pole }
}
const fn fs(at: V3, fingers: V3, pole: V3, curl: f64) -> FreeStance {
    FreeStance { at, fingers, palm: [1.0, 0.0, 0.0], pole, curl }
}

/// PISTOL_STANCES: the owner's picks.
pub const PISTOL_STANCES: PistolStances = PistolStances {
    third: StanceSet {
        low: gs([0.06, 0.2, -0.92], 60.0, 0.0, [0.2, -1.0, 0.0]),
        aim: gs([-0.14, 1.12, 0.06], 0.0, 7.0, [0.4, 0.0, -1.0]),
        pair_low: gs([0.1, 0.2, -0.9], 60.0, 0.0, [0.2, -1.0, 0.0]),
        pair_aim: gs([0.04, 1.15, -0.04], 0.0, 0.0, [0.4, 0.0, -1.0]),
        free_low: fs([-0.08, 0.06, -0.9], [0.0, 0.2, -1.0], [-0.2, -1.0, 0.0], 0.45),
        free_aim: fs([-0.1, 0.05, -0.85], [0.0, 0.25, -1.0], [-0.3, -1.0, 0.0], 0.6),
    },
    first: StanceSet {
        low: gs([0.34, 0.6, -0.46], 45.0, 22.0, [0.6, -0.6, -1.0]),
        aim: gs([0.22, 0.82, -0.35], 2.0, 12.0, [0.6, -0.2, -1.0]),
        pair_low: gs([0.4, 0.6, -0.46], 45.0, 15.0, [0.6, -0.6, -1.0]),
        pair_aim: gs([0.38, 0.82, -0.38], 3.0, 8.0, [0.6, -0.2, -1.0]),
        free_low: fs([-0.35, 0.1, -0.9], [0.0, 0.2, -1.0], [-0.4, -1.0, 0.0], 0.45),
        free_aim: fs([-0.35, 0.1, -0.9], [0.0, 0.2, -1.0], [-0.4, -1.0, 0.0], 0.6),
    },
};

/// PISTOL_HOLD: how far a gun hand's fingers close round the grip (radians).
pub const PISTOL_HOLD_CURL: f64 = 1.25;

/// The view the stance is posed for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StanceView {
    Third,
    First,
}

/// The request's options (pistolStanceRequest's).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StanceOpts {
    pub w: f64,
    pub ready: f64,
    pub view: StanceView,
    /// The eye's node (first person).
    pub eye: Option<Ref>,
    /// The gun's own attitude on its bone: rotation (row-major) and translation.
    pub attitude: Option<(M3, V3)>,
    pub pair: bool,
    /// Solve that hand's gun alone (0 L, 1 R).
    pub only: Option<usize>,
    /// The lone gun's free hand's weight (None: `only`'s hand alone, else the free hand whole).
    pub free: Option<f64>,
    pub stances: PistolStances,
}
impl Default for StanceOpts {
    fn default() -> Self {
        StanceOpts {
            w: 1.0,
            ready: 0.0,
            view: StanceView::Third,
            eye: None,
            attitude: None,
            pair: false,
            only: None,
            free: None,
            stances: PISTOL_STANCES,
        }
    }
}

struct Frame {
    right: V3,
    fwd: V3,
    up: V3,
    /// Each hand's anchor, L then R.
    anchor: [V3; 2],
    arm: f64,
}

fn pos(mats: &HashMap<Ref, Affine>, r: Option<Ref>) -> Option<V3> {
    mats.get(&r?).map(|m| m.t)
}

fn body_frame(mats: &HashMap<Ref, Affine>, bones: &ClimbBones, view: StanceView, eye: Option<Ref>) -> Option<Frame> {
    let br = &bones.sides[R];
    let (s_r, e_r, w_r) = (pos(mats, br.upper)?, pos(mats, br.fore)?, pos(mats, br.hand)?);
    let arm = len(sub(e_r, s_r)) + len(sub(w_r, e_r));
    if !(arm > 1e-6) {
        return None;
    }
    if view == StanceView::First {
        let eye = pos(mats, eye)?;
        return Some(Frame {
            right: [1.0, 0.0, 0.0],
            fwd: [0.0, 1.0, 0.0],
            up: [0.0, 0.0, 1.0],
            anchor: [eye, eye],
            arm,
        });
    }
    let s_l = pos(mats, bones.sides[L].upper)?;
    let right = norm(sub(s_r, s_l));
    let low = pos(mats, bones.spine.first().copied());
    let high = pos(mats, bones.neck);
    let mut up = match (low, high) {
        (Some(l), Some(h)) => norm(sub(h, l)),
        _ => [0.0, 0.0, 1.0],
    };
    up = norm(sub(up, scale(right, dot(up, right))));
    if !(len(up) > 0.5) {
        up = [0.0, 0.0, 1.0];
    }
    Some(Frame { right, fwd: norm(cross(up, right)), up, anchor: [s_l, s_r], arm })
}

fn in_body(f: &Frame, v: V3) -> V3 {
    add(add(scale(f.right, v[0]), scale(f.fwd, v[1])), scale(f.up, v[2]))
}

struct GunFrame {
    grip: V3,
    barrel: V3,
    top: V3,
}

fn stance_frame(f: &Frame, st: &GunStance, s: usize) -> GunFrame {
    let left = s == L;
    let p = st.pitch * RAD;
    let y = (if left { -st.yaw } else { st.yaw }) * RAD;
    let c = (if left { -st.cant } else { st.cant }) * RAD;
    let (sin, cos) = (v8math::sin, v8math::cos);
    let barrel = norm(add(add(scale(f.fwd, cos(p) * cos(y)), scale(f.right, -cos(p) * sin(y))), scale(f.up, -sin(p))));
    let level = norm(sub(f.up, scale(barrel, dot(f.up, barrel))));
    let side = cross(barrel, level);
    let top = norm(add(scale(level, cos(c)), scale(side, sin(c))));
    let g = if left { mirrored(st.grip) } else { st.grip };
    GunFrame { grip: add(f.anchor[s], scale(in_body(f, g), f.arm)), barrel, top }
}

/// handOnGun: the wrist and the hand's ways that stand the gun (on `bone`, at `attitude`) in frame `g` with its grip
/// at `grip`. `mirror`: the part is placed mirrored in x before its bone.
#[allow(clippy::too_many_arguments)]
fn hand_on_gun(
    mats: &HashMap<Ref, Affine>,
    limb: &LimbBones,
    right: bool,
    bone: Ref,
    g: &M3,
    grip: V3,
    attitude: Option<(M3, V3)>,
    mirror: bool,
) -> Option<(V3, V3, V3)> {
    let hand = mats.get(&limb.hand?)?;
    let bone = mats.get(&bone)?;
    let fr = hand_frame(mats, limb, right)?;
    let palm = fr.palm?;
    let (a, at) = attitude.unwrap_or((IDENTITY, [0.0; 3]));
    let gm = if mirror { mul(g, &MIRROR_X) } else { *g };
    let rwb =
        if mirror { mul(&mul(&gm, &transpose(&turn_of(&a))), &MIRROR_X) } else { mul(&gm, &transpose(&turn_of(&a))) };
    let p_wb = sub(grip, apply(&rwb, if mirror { apply(&MIRROR_X, at) } else { at }));
    let rh = turn_of(&hand.a.map(|v| v as f64));
    let rb = turn_of(&bone.a.map(|v| v as f64));
    let rel_r = mul(&transpose(&rh), &rb);
    let rel_t = apply(&transpose(&rh), sub(bone.t, hand.t));
    let rh_want = mul(&rwb, &transpose(&rel_r));
    let in_hand = |v: V3| apply(&rh_want, apply(&transpose(&rh), v));
    Some((sub(p_wb, apply(&rh_want, rel_t)), norm(in_hand(fr.fingers)), norm(in_hand(palm))))
}

/// pistolStanceRequest: the climb rig's request (rig space) for the stance, read off `mats` (the skeleton as the clip
/// posed it this frame). None where the body has no arms, no Weapon Bone, no eye, or a pair with no Weapon Bone Left.
pub fn pistol_stance_request(sk: &Skeleton, mats: &HashMap<Ref, Affine>, o: &StanceOpts) -> Option<ClimbReq> {
    if !(o.w > 0.0) {
        return None;
    }
    let bones = climb_bones(sk);
    stance_request_with(sk, mats, &bones, o)
}

fn stance_request_with(
    sk: &Skeleton,
    mats: &HashMap<Ref, Affine>,
    bones: &ClimbBones,
    o: &StanceOpts,
) -> Option<ClimbReq> {
    if !(o.w > 0.0) {
        return None;
    }
    let wb = sk.by_name.get("weapon bone").copied();
    let wb_l = sk.by_name.get("weapon bone left").copied();
    let need_r = o.only != Some(L);
    let need_l = o.pair || o.only == Some(L);
    let has = |b: Option<Ref>| b.is_some_and(|b| mats.contains_key(&b));
    if (need_r && !has(wb)) || (need_l && !has(wb_l)) {
        return None;
    }
    let f = body_frame(mats, bones, o.view, o.eye)?;
    let set = match o.view {
        StanceView::First => &o.stances.first,
        StanceView::Third => &o.stances.third,
    };
    let (low, aim) = if o.pair { (&set.pair_low, &set.pair_aim) } else { (&set.low, &set.aim) };
    let k = o.ready.clamp(0.0, 1.0);
    let k = if o.ready.is_nan() { f64::NAN } else { k };
    let gun_hand = |s: usize| -> Option<Limb> {
        let (a, b) = (stance_frame(&f, low, s), stance_frame(&f, aim, s));
        let top0 = norm(lerp3(a.top, b.top, k));
        let barrel = norm(lerp3(a.barrel, b.barrel, k));
        let top = norm(sub(top0, scale(barrel, dot(top0, barrel))));
        let grip = lerp3(a.grip, b.grip, k);
        let g = from_columns(cross(barrel, top), barrel, top);
        let bone = if s == L { wb_l? } else { wb? };
        let (at, fingers, palm) = hand_on_gun(mats, &bones.sides[s], s == R, bone, &g, grip, o.attitude, s == L)?;
        let pole = lerp3(low.pole, aim.pole, k);
        let pole = norm(in_body(&f, if s == L { mirrored(pole) } else { pole }));
        Some(Limb {
            at: Some(at),
            fingers: Some(fingers),
            palm: Some(palm),
            pole: Some(pole),
            curl: Some(PISTOL_HOLD_CURL),
            shrug: Some(0.0),
            ..Limb::default()
        })
    };
    let free_hand = |w: f64| -> Limb {
        let (lo, hi) = (&set.free_low, &set.free_aim);
        let at = add(f.anchor[L], scale(in_body(&f, lerp3(lo.at, hi.at, k)), f.arm));
        let fingers = norm(in_body(&f, lerp3(lo.fingers, hi.fingers, k)));
        let palm0 = norm(in_body(&f, lerp3(lo.palm, hi.palm, k)));
        Limb {
            at: Some(at),
            fingers: Some(fingers),
            palm: Some(norm(sub(palm0, scale(fingers, dot(palm0, fingers))))),
            pole: Some(norm(in_body(&f, lerp3(lo.pole, hi.pole, k)))),
            curl: Some(lo.curl + (hi.curl - lo.curl) * k),
            shrug: Some(0.0),
            w: Some(w),
            ..Limb::default()
        }
    };
    let free_w = match o.free {
        None => {
            if o.only.is_some() {
                0.0
            } else {
                1.0
            }
        }
        Some(v) if v.is_nan() => f64::NAN,
        Some(v) => v.clamp(0.0, 1.0),
    };
    let r = if need_r { Some(gun_hand(R)?) } else { None };
    let l = if need_l {
        Some(gun_hand(L)?)
    } else if o.only == Some(L) || (o.only == Some(R) && !(free_w > 0.0)) {
        None
    } else {
        Some(free_hand(free_w))
    };
    Some(ClimbReq { w: o.w, hands: [l, r], ..ClimbReq::default() })
}

/// applyPistolStance: the request solved by the climb rig on this frame's body, written into `pose`.
pub fn apply_pistol_stance(sk: &Skeleton, pose: &mut Pose, root: Ref, o: &StanceOpts) -> Option<ClimbOut> {
    let bones = climb_bones(sk);
    let mats = skeleton_space_matrices(sk, pose, root);
    let req = stance_request_with(sk, &mats, &bones, o)?;
    apply_climb_rig(sk, pose, mats, &bones, &req)
}
