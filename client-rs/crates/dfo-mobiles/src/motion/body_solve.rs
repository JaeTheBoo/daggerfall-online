//! The body measured and the solve (src/characters/bodyMotion/bodyKit.js bodyOf, src/characters/bodyMotion/bodySolve.js): a whole body's request
//! laid on a Morrowind skeleton over the clip's pose, from the ground up - the hips turned and moved, the chest's turn
//! spread up the spine, the neck and collarbones put back on the chest, the head turned level, the legs reached to
//! their ankles and the arms to their wrists (dfo-mw's climb_rig two-bone solve). Every turn is toward the request by
//! the layer's weight from wherever the clip put the bone, so the layer eases in and out without a pop.
//!
//! Rotations are f32 where the JS keeps them in a Float32Array; acos, cos and sin come from the platform, which may
//! round one ulp apart from V8, so the tests compare poses within a tolerance far below what a screen shows.
// NaN must fall through these guards as the JS's `!(a > b)` does.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use super::body_kit::{
    add, apply, body_turn, clamp, clamp01, cross, dot, from_columns, js_max, len, lerp3, mul, norm, scale, sub,
    transpose, M3, RAD, V3,
};
use dfo_mw::affine::Affine;
use dfo_mw::climb_rig::{
    climb_bones, hand_frame, orthonormal, rest_axes, rot_fraction, rot_frames, rot_from_to, rotation_part, solve_reach,
    ClimbBones, Reach,
};
use dfo_mw::jsmath::v8math;
use dfo_mw::nif::Ref;
use dfo_mw::skin::{skeleton_space_matrices, Local, Pose, Skeleton};
use std::collections::HashMap;

pub type Mats = HashMap<Ref, Affine>;
const IDENT: M3 = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
/// L, R: the index of a side in [`ClimbBones::sides`] and every pair here.
pub const L: usize = 0;
pub const R: usize = 1;

/// mat33Mul over doubles (a `fromColumns` frame is a plain array in the JS): the product in double, stored in f32.
pub(crate) fn mul64(a: &[f64; 9], b: &[f64; 9]) -> M3 {
    let mut o = [0f32; 9];
    for r in 0..3 {
        for c in 0..3 {
            o[r * 3 + c] = (a[r * 3] * b[c] + a[r * 3 + 1] * b[3 + c] + a[r * 3 + 2] * b[6 + c]) as f32;
        }
    }
    o
}
pub(crate) fn wide(m: &M3) -> [f64; 9] {
    m.map(|v| v as f64)
}

/// The body measured once per skeleton off its rest pose (src/characters/bodyMotion/bodyKit.js bodyOf): lengths, widths, the trunk's bones, the
/// rest's turns and the frames that square it. None where the skeleton is not a biped with two legs, two arms and a
/// trunk.
#[derive(Clone, Debug)]
pub struct Body {
    pub bones: ClimbBones,
    pub leg: f64,
    pub arm: f64,
    pub legs: [f64; 2],
    pub arms: [f64; 2],
    pub hip_width: f64,
    pub shoulder_width: f64,
    pub ankle: f64,
    pub hip_bone: Ref,
    pub trunk: Vec<Ref>,
    pub chest: Ref,
    pub rest_rot: HashMap<Ref, M3>,
    /// The order `rest_rot`'s entries were read in (the JS Map's).
    pub rest_rot_order: Vec<Ref>,
    pub hip_fix: M3,
    pub chest_fix: M3,
    pub rest_hip: V3,
    pub rest_chest_up: V3,
    /// Each foot's rest (forward, up) in its own frame.
    pub foot_axes: [(V3, V3); 2],
    pub ankle_rest: [f64; 2],
    pub head_axes: Option<(V3, V3)>,
    pub wb: Option<Ref>,
    pub wb_l: Option<Ref>,
}

fn at(mats: &Mats, r: Option<Ref>) -> Option<V3> {
    mats.get(&r?).map(|m| m.t)
}
fn turn_of(mats: &Mats, r: Option<Ref>) -> Option<M3> {
    mats.get(&r?).map(|m| rotation_part(&m.a))
}
fn is_ancestor(sk: &Skeleton, anc: Ref, r: Ref) -> bool {
    let mut p = sk.node(r).map(|n| n.parent);
    while let Some(x) = p.filter(|&x| x >= 0 && sk.node(x).is_some()) {
        if x == anc {
            return true;
        }
        p = sk.node(x).map(|n| n.parent);
    }
    false
}

/// bodyOf: the body measured off `sk`'s rest pose in the space of `root_ref` (GRAPH_ROOT for the rig's own).
pub fn body_of(sk: &Skeleton, root_ref: Ref) -> Option<Body> {
    let bones = climb_bones(sk);
    let [bl, br] = [&bones.sides[L], &bones.sides[R]];
    let need = [
        bl.thigh, bl.calf, bl.foot, br.thigh, br.calf, br.foot, bl.upper, bl.fore, bl.hand, br.upper, br.fore, br.hand,
    ];
    if need.iter().any(Option::is_none) || bones.spine.is_empty() || bones.root.is_none() {
        return None;
    }
    let rest = skeleton_space_matrices(sk, &Pose::new(), root_ref);
    let p = |r: Option<Ref>| at(&rest, r);
    if need.iter().any(|&r| p(r).is_none()) {
        return None;
    }
    let q = |r: Option<Ref>| p(r).unwrap();
    let leg_of = |s: &dfo_mw::climb_rig::LimbBones| len(sub(q(s.calf), q(s.thigh))) + len(sub(q(s.foot), q(s.calf)));
    let arm_of = |s: &dfo_mw::climb_rig::LimbBones| len(sub(q(s.fore), q(s.upper))) + len(sub(q(s.hand), q(s.fore)));
    let leg = (leg_of(bl) + leg_of(br)) / 2.0;
    let arm = (arm_of(bl) + arm_of(br)) / 2.0;
    if !(leg > 1e-3 && arm > 1e-3) {
        return None;
    }
    let tp_l = sk.node(bl.thigh?).map(|n| n.parent);
    let tp_r = sk.node(br.thigh?).map(|n| n.parent);
    let hip_bone = match (tp_l, tp_r) {
        (Some(a), Some(b)) if a == b && sk.node(a).is_some() => a,
        _ => bones.pelvis.unwrap_or(bones.spine[0]),
    };
    let trunk: Vec<Ref> = bones
        .spine
        .iter()
        .copied()
        .filter(|&r| r != hip_bone && !is_ancestor(sk, r, hip_bone) && !is_ancestor(sk, r, bl.thigh.unwrap()))
        .collect();
    let chest = *trunk.last()?;
    let mut rest_rot = HashMap::new();
    let mut rest_rot_order = Vec::new();
    let mut wanted = vec![bones.pelvis, Some(hip_bone)];
    wanted.extend(trunk.iter().map(|&r| Some(r)));
    wanted.extend([bones.neck, bones.head]);
    for r in wanted.into_iter().flatten() {
        if let Some(m) = rest.get(&r) {
            if rest_rot.insert(r, rotation_part(&m.a)).is_none() {
                rest_rot_order.push(r);
            }
        }
    }
    let hip_right = norm(sub(q(br.thigh), q(bl.thigh)));
    let shoulder_right = norm(sub(q(br.upper), q(bl.upper)));
    let flat = |v: V3| norm([v[0], v[1], 0.0]);
    let neck_at = p(bones.neck).or(p(bones.head)).unwrap_or_else(|| add(q(Some(chest)), [0.0, 0.0, leg * 0.15]));
    let foot_axes = [rest_axes(sk, bl.foot.unwrap()), rest_axes(sk, br.foot.unwrap())];
    let ankle_at = |s: &dfo_mw::climb_rig::LimbBones, ax: (V3, V3)| {
        let rf = rotation_part(&rest[&s.foot.unwrap()].a);
        clamp(dot(norm(sub(q(s.calf), q(s.foot))), norm(apply(&rf, ax.0))), -1.0, 1.0).acos()
    };
    let x = [1.0, 0.0, 0.0];
    Some(Body {
        leg,
        arm,
        legs: [leg_of(bl), leg_of(br)],
        arms: [arm_of(bl), arm_of(br)],
        hip_width: len(sub(q(br.thigh), q(bl.thigh))),
        shoulder_width: len(sub(q(br.upper), q(bl.upper))),
        ankle: js_max(0.0, q(bl.foot)[2].min(q(br.foot)[2])),
        hip_bone,
        trunk: trunk.clone(),
        chest,
        rest_rot,
        rest_rot_order,
        hip_fix: rot_from_to(if flat(hip_right)[0] > 0.5 { hip_right } else { x }, x),
        chest_fix: rot_from_to(if flat(shoulder_right)[0] > 0.5 { shoulder_right } else { x }, x),
        rest_hip: scale(add(q(bl.thigh), q(br.thigh)), 0.5),
        rest_chest_up: norm(sub(neck_at, q(Some(chest)))),
        ankle_rest: [ankle_at(bl, foot_axes[L]), ankle_at(br, foot_axes[R])],
        foot_axes,
        head_axes: bones.head.map(|h| rest_axes(sk, h)),
        wb: sk.by_name.get("weapon bone").copied(),
        wb_l: sk.by_name.get("weapon bone left").copied(),
        bones,
    })
}

/// The body's frames as they stand in `mats` (src/characters/bodyMotion/bodySolve.js bodyFrames): the chest's [right, forward, up] and each
/// shoulder's and wrist's point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frames {
    pub chest: M3,
    pub right: V3,
    pub fwd: V3,
    pub up: V3,
    pub shoulder: [Option<V3>; 2],
    pub wrist: [Option<V3>; 2],
}

pub fn body_frames(body: &Body, mats: &Mats) -> Option<Frames> {
    let rc = turn_of(mats, Some(body.chest))?;
    let rr = body.rest_rot.get(&body.chest)?;
    let m = mul(&rc, &mul(&transpose(rr), &transpose(&body.chest_fix)));
    let col = |i: usize| [m[i] as f64, m[3 + i] as f64, m[6 + i] as f64];
    let side = |s: usize| &body.bones.sides[s];
    Some(Frames {
        chest: m,
        right: col(0),
        fwd: col(1),
        up: col(2),
        shoulder: [at(mats, side(L).upper), at(mats, side(R).upper)],
        wrist: [at(mats, side(L).hand), at(mats, side(R).hand)],
    })
}

/// The ankle's range (degrees off the rest's shin-to-toe angle) for a foot in the air.
pub const ANKLE_DORSI: f64 = 25.0;
pub const ANKLE_PLANTAR: f64 = 50.0;

/// A body-frame turn (radians, src/characters/bodyMotion/bodyKit.js bodyTurn's sense).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Turn {
    pub yaw: f64,
    pub roll: f64,
    pub pitch: f64,
}
/// The hips: the middle's point (None: not moved) and their turn.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HipReq {
    pub at: Option<V3>,
    pub turn: Turn,
}
/// A foot: the ankle's point, the toes' way, the sole's up, its own weight and whether it stands (`Some(false)`: in
/// the air, within the ankle's range).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FootReq {
    pub at: Option<V3>,
    pub toe: Option<V3>,
    pub up: Option<V3>,
    pub w: Option<f64>,
    pub stance: Option<bool>,
}
/// A weapon's frame: the blade's way, its true edge's and the blade's flat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeaponWays {
    pub blade: V3,
    pub edge: V3,
    pub flat: V3,
}
/// A climb hand request: the wrist's point, the fingers' and the palm's ways, the elbow's way and the weight; a grip
/// request adds where the grip stands and the weapon's frame; a haft hand how far along the haft it closed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HandReq {
    pub at: Option<V3>,
    pub fingers: Option<V3>,
    pub palm: Option<V3>,
    pub pole: Option<V3>,
    pub w: Option<f64>,
    pub grip: Option<V3>,
    pub frame: Option<WeaponWays>,
    pub along: Option<f64>,
}

/// What the arms' request is asked with once the trunk stands.
pub struct ArmCtx<'a> {
    pub body: &'a Body,
    pub mats: &'a Mats,
    pub frames: &'a Frames,
    pub skeleton: &'a Skeleton,
}
pub type ArmsFn<'a> = dyn Fn(&ArmCtx) -> Option<[Option<HandReq>; 2]> + 'a;

/// The solve's plan (see the module's head); `arm_w` each arm's share of the layer (L, R).
pub struct Plan<'a> {
    pub w: f64,
    pub hip: Option<HipReq>,
    pub chest: Option<Turn>,
    pub head: Option<Turn>,
    pub feet: Option<[Option<FootReq>; 2]>,
    pub arm_w: [Option<f64>; 2],
    pub arms: Option<&'a ArmsFn<'a>>,
}

/// The solve's report: where the hips' middle now stands, how far each wrist fell short, where each ankle stands,
/// and the composed matrices.
#[derive(Clone, Debug)]
pub struct Report {
    pub hip: Option<V3>,
    pub reach: [Option<f64>; 2],
    pub feet: [Option<V3>; 2],
    pub mats: Mats,
}

/// A bone's rotation `rt` taken toward by `w` from its own `rc`.
fn toward(rc: &M3, rt: &M3, w: f64) -> M3 {
    if w >= 1.0 {
        *rt
    } else {
        mul(&rot_fraction(&mul(rt, &transpose(rc)), w), rc)
    }
}

/// The trunk pass's state: what it has decided and the clip's rotations, memoised.
struct Pass<'a> {
    sk: &'a Skeleton,
    pose: &'a Pose,
    root_ref: Ref,
    decided: HashMap<Ref, M3>,
    clip: HashMap<Ref, M3>,
}
impl Pass<'_> {
    fn local_rot(&self, r: Ref) -> M3 {
        self.pose.get(&r).map(|l| l.rotation).unwrap_or_else(|| self.sk.node(r).unwrap().rest.rotation)
    }
    fn r0(&mut self, r: Ref) -> Option<M3> {
        if let Some(m) = self.clip.get(&r) {
            return Some(*m);
        }
        let node = self.sk.node(r)?;
        if r == self.root_ref {
            return Some(IDENT);
        }
        let p = node.parent;
        let lr = self.local_rot(r);
        let m = if p != self.root_ref && self.sk.node(p).is_some() { mul(&self.r0(p)?, &lr) } else { lr };
        self.clip.insert(r, m);
        Some(m)
    }
    fn touched(&self, r: Ref) -> bool {
        let mut at = Some(r);
        while let Some(x) = at.filter(|&x| self.sk.node(x).is_some()) {
            if self.decided.contains_key(&x) {
                return true;
            }
            at = Some(self.sk.node(x).unwrap().parent);
        }
        false
    }
    fn rot_now(&mut self, r: Ref) -> Option<M3> {
        if let Some(m) = self.decided.get(&r) {
            return Some(*m);
        }
        let p = self.sk.node(r)?.parent;
        if self.sk.node(p).is_some() && self.touched(p) {
            Some(mul(&self.rot_now(p)?, &self.local_rot(r)))
        } else {
            self.r0(r)
        }
    }
}

/// A bone's rest rotation in the rig: the body's where it kept one, else composed down the chain.
fn rest_rot_of(sk: &Skeleton, body: &Body, r: Ref) -> Option<M3> {
    if let Some(m) = body.rest_rot.get(&r) {
        return Some(*m);
    }
    let mut chain = Vec::new();
    let mut at = r;
    while at >= 0 {
        let Some(n) = sk.node(at) else { break };
        chain.push(n);
        at = n.parent;
    }
    if chain.is_empty() {
        return None;
    }
    Some(chain.iter().rev().fold(IDENT, |m, n| mul(&m, &n.rest.rotation)))
}

/// THE SOLVE (src/characters/bodyMotion/bodySolve.js solveBody): writes new entries into `pose`; None when nothing was posed.
pub fn solve_body(sk: &Skeleton, pose: &mut Pose, root_ref: Ref, plan: &Plan) -> Option<Report> {
    let w = clamp01(plan.w);
    if !(w > 0.0) {
        return None;
    }
    let body = body_of(sk, root_ref)?;
    solve_body_on(sk, pose, root_ref, &body, plan)
}

/// [`solve_body`] on a body already measured (the JS keeps one per skeleton).
pub fn solve_body_on(sk: &Skeleton, pose: &mut Pose, root_ref: Ref, body: &Body, plan: &Plan) -> Option<Report> {
    let w = clamp01(plan.w);
    if !(w > 0.0) {
        return None;
    }
    let bones = &body.bones;
    let mut report = Report { hip: None, reach: [None; 2], feet: [None; 2], mats: Mats::new() };
    let mut order: Vec<Ref> = Vec::new();
    let arm_l = clamp01(plan.arm_w[L].unwrap_or(1.0));
    let arm_r = clamp01(plan.arm_w[R].unwrap_or(1.0));
    let arm_any = js_max(arm_l, arm_r);
    let writes: Vec<(Ref, Local)> = {
        let mut ps = Pass { sk, pose, root_ref, decided: HashMap::new(), clip: HashMap::new() };
        let decide = |ps: &mut Pass, order: &mut Vec<Ref>, r: Option<Ref>, rt: M3| {
            let Some(r) = r else { return };
            if ps.r0(r).is_none() {
                return;
            }
            let now = ps.rot_now(r).unwrap();
            ps.decided.insert(r, toward(&now, &rt, w));
            order.push(r);
        };
        if let Some(h) = plan.hip {
            let d = mul(&body_turn(h.turn.yaw, h.turn.roll, h.turn.pitch), &body.hip_fix);
            let mut seen = Vec::new();
            for r in [bones.pelvis, Some(body.hip_bone)].into_iter().flatten() {
                if seen.contains(&r) {
                    continue;
                }
                seen.push(r);
                if let Some(rest) = body.rest_rot.get(&r) {
                    decide(&mut ps, &mut order, Some(r), mul(&d, rest));
                }
            }
        }
        if let Some(c) = plan.chest {
            let own = mul(&mul(&body_turn(c.yaw, c.roll, c.pitch), &body.chest_fix), &body.rest_rot[&body.chest]);
            let rt0 = if arm_any >= 1.0 { own } else { toward(&ps.r0(body.chest).unwrap(), &own, arm_any) };
            let chest_now = ps.rot_now(body.chest).unwrap();
            let rt = toward(&chest_now, &rt0, w);
            let qm = mul(&rt, &transpose(&chest_now));
            let shares: &[f64] = match body.trunk.len() {
                2 => &[0.45],
                3 => &[0.3, 0.65],
                _ => &[],
            };
            let carried: Vec<M3> = body.trunk.iter().map(|&r| ps.rot_now(r).unwrap()).collect();
            for (i, &r) in body.trunk.iter().enumerate() {
                let m = if r == body.chest {
                    rt
                } else {
                    mul(&rot_fraction(&qm, shares.get(i).copied().unwrap_or(0.5)), &carried[i])
                };
                ps.decided.insert(r, m);
                order.push(r);
            }
            for r in [bones.neck, bones.sides[L].clavicle, bones.sides[R].clavicle] {
                let Some(r) = r else { continue };
                let parent = sk.node(r).unwrap().parent;
                let rest_of = rest_rot_of(sk, body, r);
                let rest_parent = rest_rot_of(sk, body, parent);
                let share = if Some(r) == bones.sides[L].clavicle {
                    arm_l
                } else if Some(r) == bones.sides[R].clavicle {
                    arm_r
                } else {
                    arm_any
                };
                if let (Some(ro), Some(rp)) = (rest_of, rest_parent) {
                    let now = ps.rot_now(r).unwrap();
                    let par = ps.rot_now(parent).unwrap();
                    decide(&mut ps, &mut order, Some(r), toward(&now, &mul(&par, &mul(&transpose(&rp), &ro)), share));
                }
            }
        }
        if let (Some(hd), Some(head)) = (plan.head, bones.head) {
            if let Some(rest) = body.rest_rot.get(&head) {
                let now = ps.rot_now(head).unwrap();
                let rt = toward(&now, &mul(&body_turn(hd.yaw, hd.roll, hd.pitch), rest), arm_any);
                decide(&mut ps, &mut order, Some(head), rt);
            }
        }
        // written as locals, top down, each against its parent's new rotation (no decided bone's pose is read here)
        let mut out = Vec::new();
        for &r in &order {
            let node = sk.node(r).unwrap();
            let local = ps.pose.get(&r).copied().unwrap_or(node.rest);
            let rp = if sk.node(node.parent).is_some() { ps.rot_now(node.parent) } else { None };
            let d = ps.decided[&r];
            let rot = orthonormal(&match rp {
                Some(rp) => mul(&transpose(&rp), &d),
                None => d,
            });
            out.push((r, Local { rotation: rot, ..local }));
        }
        out
    };
    for (r, l) in writes {
        pose.insert(r, l);
    }
    let mut mats = skeleton_space_matrices(sk, pose, root_ref);
    let (lt, rt) = (bones.sides[L].thigh, bones.sides[R].thigh);
    if let Some(hip_at) = plan.hip.and_then(|h| h.at) {
        let mid = scale(add(at(&mats, lt).unwrap(), at(&mats, rt).unwrap()), 0.5);
        let dv = scale(sub(hip_at, mid), w);
        if len(dv) > 1e-6 {
            move_subtree(sk, pose, &mut mats, bones, bones.root.unwrap(), dv);
        }
        report.hip = Some(scale(add(at(&mats, lt).unwrap(), at(&mats, rt).unwrap()), 0.5));
    }
    if let Some(feet) = plan.feet {
        for side in [L, R] {
            if let Some(f) = feet[side] {
                report.feet[side] = pose_foot(sk, pose, &mats, body, side, &f, w);
            }
        }
    }
    if let Some(arms) = plan.arms {
        if let Some(frames) = body_frames(body, &mats) {
            let req = arms(&ArmCtx { body, mats: &mats, frames: &frames, skeleton: sk });
            if let Some(req) = req {
                for side in [L, R] {
                    let Some(h) = req[side] else { continue };
                    let Some(hat) = h.at else { continue };
                    if let Some(wr) = pose_hand(sk, pose, &mats, body, side, &h, w) {
                        report.reach[side] = Some(len(sub(wr, hat)));
                    }
                }
            }
        }
    }
    report.mats = mats;
    Some(report)
}

/// Move bone `r`'s joint and everything under it by the rig-space `dv`.
fn move_subtree(sk: &Skeleton, pose: &mut Pose, mats: &mut Mats, bones: &ClimbBones, r: Ref, dv: V3) {
    let node = sk.node(r).unwrap();
    let local = pose.get(&r).copied().unwrap_or(node.rest);
    let mut lv = dv;
    if let Some(parent) = mats.get(&node.parent) {
        let a = parent.a;
        let sp = len([a[0] as f64, a[3] as f64, a[6] as f64]);
        let sp = if sp == 0.0 || sp.is_nan() { 1.0 } else { sp };
        lv = scale(apply(&transpose(&rotation_part(&a)), dv), 1.0 / sp);
    }
    let t = local.translation;
    pose.insert(r, Local { translation: [t[0] + lv[0], t[1] + lv[1], t[2] + lv[2]], ..local });
    let mut stack = vec![r];
    while let Some(x) = stack.pop() {
        if let Some(m) = mats.get_mut(&x) {
            m.t = add(m.t, dv);
        }
        stack.extend(bones.children.get(&x).into_iter().flatten().copied());
    }
}

type EndFn<'a> = dyn Fn(&M3, &M3, &Reach) -> Option<M3> + 'a;

/// A two-bone limb (`a` upper, `b` lower, `c` the end) reached to `target`, its middle toward `pole`, the end turned
/// by `end`; written as locals. Answers where the end's joint now stands.
#[allow(clippy::too_many_arguments)]
fn reach_limb(
    sk: &Skeleton,
    pose: &mut Pose,
    mats: &Mats,
    a: Option<Ref>,
    b: Option<Ref>,
    c: Option<Ref>,
    target: V3,
    pole: V3,
    end: &EndFn,
) -> Option<V3> {
    let (a, b, c) = (a?, b?, c?);
    let (nb, nc) = (sk.node(b)?, sk.node(c)?);
    if nb.parent != a || nc.parent != b {
        return None;
    }
    let (s, e, wp) = (at(mats, Some(a))?, at(mats, Some(b))?, at(mats, Some(c))?);
    let (ra, rb, rc) = (turn_of(mats, Some(a))?, turn_of(mats, Some(b))?, turn_of(mats, Some(c))?);
    let rp = turn_of(mats, sk.node(a).map(|n| n.parent));
    let sol = solve_reach(s, len(sub(e, s)), len(sub(wp, e)), target, pole, 0.999);
    let da = rot_from_to(norm(sub(e, s)), norm(sub(sol.mid, s)));
    let db = rot_from_to(norm(apply(&da, sub(wp, e))), norm(sub(sol.end, sol.mid)));
    let ra1 = mul(&da, &ra);
    let rb1 = mul(&db, &mul(&da, &rb));
    let rc0 = mul(&db, &mul(&da, &rc));
    let rc1 = end(&rc0, &mul(&db, &da), &sol).unwrap_or(rc0);
    let mut write = |r: Ref, rparent: Option<M3>, m: M3| {
        let local = pose.get(&r).copied().unwrap_or(sk.node(r).unwrap().rest);
        let rot = orthonormal(&match rparent {
            Some(p) => mul(&transpose(&p), &m),
            None => m,
        });
        pose.insert(r, Local { rotation: rot, ..local });
    };
    write(a, rp, ra1);
    write(b, Some(ra1), rb1);
    write(c, Some(rb1), rc1);
    Some(sol.end)
}

fn pose_foot(sk: &Skeleton, pose: &mut Pose, mats: &Mats, body: &Body, side: usize, f: &FootReq, w: f64) -> Option<V3> {
    let limb = &body.bones.sides[side];
    let k = clamp01(f.w.unwrap_or(1.0) * w);
    let a = at(mats, limb.foot);
    let (Some(fat), Some(a)) = (f.at, a) else { return None };
    if !(k > 0.0) {
        return None;
    }
    let toe = f.toe.unwrap_or([0.0, 1.0, 0.0]);
    let out = if side == R { 1.0 } else { -1.0 };
    let pole = norm(add([toe[0], toe[1], 0.0], [out * 0.12, 0.0, 0.02]));
    let ax = body.foot_axes[side];
    let ankle_rest = body.ankle_rest[side];
    let end = |rf: &M3, _d: &M3, sol: &Reach| -> Option<M3> {
        let ft = f.toe?;
        let cur_toe = norm(apply(rf, ax.0));
        let cur_up = norm(apply(rf, ax.1));
        let mut toe_to = norm(lerp3(cur_toe, ft, k));
        let mut up_to = norm(lerp3(cur_up, f.up.unwrap_or([0.0, 0.0, 1.0]), k));
        if f.stance == Some(false) {
            let shin = norm(sub(sol.mid, sol.end));
            let a = clamp(dot(shin, toe_to), -1.0, 1.0).acos();
            let want = clamp(a, ankle_rest - ANKLE_DORSI * RAD, ankle_rest + ANKLE_PLANTAR * RAD);
            let across = sub(toe_to, scale(shin, dot(toe_to, shin)));
            if want != a && len(across) > 1e-6 {
                let t2 = add(scale(shin, v8math::cos(want)), scale(norm(across), v8math::sin(want)));
                up_to = norm(apply(&rot_from_to(toe_to, t2), up_to));
                toe_to = t2;
            }
        }
        Some(mul(&rot_frames(cur_toe, cur_up, toe_to, up_to), rf))
    };
    reach_limb(sk, pose, mats, limb.thigh, limb.calf, limb.foot, lerp3(a, fat, k), pole, &end)
}

fn pose_hand(sk: &Skeleton, pose: &mut Pose, mats: &Mats, body: &Body, side: usize, h: &HandReq, w: f64) -> Option<V3> {
    let limb = &body.bones.sides[side];
    let k = clamp01(h.w.unwrap_or(1.0) * w);
    let (s, e, wp) = (at(mats, limb.upper), at(mats, limb.fore), at(mats, limb.hand));
    let (Some(hat), Some(s), Some(e), Some(wp)) = (h.at, s, e, wp) else { return None };
    if !(k > 0.0) {
        return None;
    }
    let sw = norm(sub(wp, s));
    let clip_elbow = norm(sub(e, add(s, scale(sw, dot(sub(e, s), sw)))));
    let pole = match h.pole {
        Some(hp) => norm(lerp3(if len(clip_elbow) > 0.5 { clip_elbow } else { hp }, hp, k)),
        None => clip_elbow,
    };
    let fr = if h.fingers.is_some() { hand_frame(mats, limb, side == R) } else { None };
    let end = |rh: &M3, d: &M3, _sol: &Reach| -> Option<M3> {
        let fr = fr?;
        let f0 = norm(apply(d, fr.fingers));
        let p0 = fr.palm.map(|p| norm(apply(d, p)));
        let want = norm(lerp3(f0, h.fingers.unwrap(), k));
        let turn = match (p0, h.palm) {
            (Some(p0), Some(hp)) => rot_frames(f0, p0, want, norm(lerp3(p0, hp, k))),
            _ => rot_from_to(f0, want),
        };
        Some(mul(&turn, rh))
    };
    reach_limb(sk, pose, mats, limb.upper, limb.fore, limb.hand, lerp3(wp, hat, k), pole, &end)
}

/// Where a grip asks the hand (gripRequest's options): the grip's point or the wrist's, the blade's and the edge's
/// ways, the elbow's way and the weight.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GripAsk {
    pub grip: Option<V3>,
    pub wrist: Option<V3>,
    pub blade: V3,
    pub edge: V3,
    pub pole: Option<V3>,
    pub w: Option<f64>,
}

/// A hand that holds a weapon, asked by the weapon (src/characters/bodyMotion/bodySolve.js gripRequest): the climb hand request that stands the
/// Weapon Bone `wb` at the grip with the blade and edge asked. None where the hand or the bone is missing.
pub fn grip_request(mats: &Mats, body: &Body, side: usize, wb: Option<Ref>, ask: &GripAsk) -> Option<HandReq> {
    let limb = &body.bones.sides[side];
    let hand = mats.get(&limb.hand?)?;
    let wbm = mats.get(&wb?)?;
    let fr = hand_frame(mats, limb, side == R)?;
    let palm = fr.palm?;
    let b = norm(ask.blade);
    let mut e = sub(ask.edge, scale(b, dot(ask.edge, b)));
    if len(e) < 1e-4 {
        e = sub([0.0, 0.0, -1.0], scale(b, -b[2]));
    }
    let e = norm(e);
    let rwb = from_columns(e, b, cross(e, b));
    let rh = turn_of(mats, limb.hand)?;
    let rb = turn_of(mats, wb)?;
    let rel_r = mul(&transpose(&rh), &rb);
    let rel_t = apply(&transpose(&rh), sub(wbm.t, hand.t));
    let rh_want = mul64(&rwb, &wide(&transpose(&rel_r)));
    let in_hand = |v: V3| norm(apply(&rh_want, apply(&transpose(&rh), v)));
    let off = apply(&rh_want, rel_t);
    let wrist_at = ask.wrist.unwrap_or_else(|| sub(ask.grip.unwrap_or([f64::NAN; 3]), off));
    Some(HandReq {
        at: Some(wrist_at),
        fingers: Some(in_hand(fr.fingers)),
        palm: Some(in_hand(palm)),
        pole: ask.pole,
        w: Some(ask.w.unwrap_or(1.0)),
        grip: Some(ask.grip.unwrap_or_else(|| add(wrist_at, off))),
        frame: Some(WeaponWays { blade: b, edge: e, flat: cross(e, b) }),
        along: None,
    })
}

/// Where the Weapon Bone stands and how it is turned (src/characters/bodyMotion/bodySolve.js weaponFrame): (grip, ways).
pub fn weapon_frame(mats: &Mats, wb: Option<Ref>) -> Option<(V3, WeaponWays)> {
    let m = mats.get(&wb?)?;
    let r = rotation_part(&m.a).map(|v| v as f64);
    Some((m.t, WeaponWays { blade: [r[1], r[4], r[7]], edge: [r[0], r[3], r[6]], flat: [r[2], r[5], r[8]] }))
}
