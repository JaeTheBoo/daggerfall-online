//! The Morrowind body's second hand, ported from src/combat/twoHands/mirrorRig.js: an arm, or the whole body, posed as
//! the mirror of another after the clip has posed it. Every bone's counterpart is found by its name, the mirror's
//! plane is the skeleton's own middle, and each bone moves as its counterpart moves, in the mirror, from its own rest:
//!
//! ```text
//! L'(b) = RestL(b) . K^(b)^-1 . [ RestL(m)^-1 . L(m) ] . K^(b),     K^(b) = the 3x3 of Rest(m)^-1 . S . Rest(b)
//! ```
//!
//! Also: the arm set from another pose, the arm mirrored across the picture (the first-person pair), the guard's dip,
//! the spread, the carry that eases a change of composition, the striking hand, and the Weapon Bone Left a skeleton
//! without one is given. Rotations are f32 where the JS keeps a Float32Array, f64 where it keeps a Float64Array.
// NaN must fall through these guards as the JS's `!(a > b)` does.
#![allow(clippy::neg_cmp_op_on_partial_ord)]
use crate::affine::{affine_mul, mat33_apply, mat33_mul, Affine, Mat3, AFFINE_IDENTITY, IDENTITY3};
use crate::climb_rig::{named, rot_axis_angle, transpose};
use crate::jsmath::{hypot, v8math};
use crate::nif::{Body, Nif, Ref};
use crate::skin::{skeleton_space_matrices, Local, Pose, Skeleton};
use std::collections::HashMap;

type V3 = [f64; 3];
const S3: Mat3 = [-1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

fn scale_of(a: &Mat3) -> f64 {
    let s = hypot(&[a[0] as f64, a[3] as f64, a[6] as f64]);
    if s == 0.0 || s.is_nan() {
        1.0
    } else {
        s
    }
}
/// The inverse of an affine whose 3x3 is a rotation (or reflection) times a uniform scale.
fn inv(m: &Affine) -> Affine {
    let s2 = scale_of(&m.a).powi(2);
    let a = m.a.map(|v| v as f64);
    let ia = [a[0], a[3], a[6], a[1], a[4], a[7], a[2], a[5], a[8]].map(|v| (v / s2) as f32);
    let t = mat33_apply(&ia, m.t[0], m.t[1], m.t[2]);
    Affine { a: ia, t: [-t[0], -t[1], -t[2]] }
}
fn linear(a: Mat3) -> Affine {
    Affine { a, t: [0.0; 3] }
}
/// A pose entry as an affine (rotation times scale, rounded to f32).
fn affine_of(e: &Local) -> Affine {
    Affine { a: e.rotation.map(|v| (v as f64 * e.scale) as f32), t: e.translation }
}
/// An affine as a pose entry: its scale divided out of the rotation.
fn entry_of(a: &[f64; 9], t: V3) -> Local {
    let s = hypot(&[a[0], a[3], a[6]]);
    let s = if s == 0.0 || s.is_nan() { 1.0 } else { s };
    Local { rotation: a.map(|v| (v / s) as f32), translation: t, scale: s }
}
fn entry_of32(m: &Affine) -> Local {
    entry_of(&m.a.map(|v| v as f64), m.t)
}

/// An affine kept in f64 (the JS's Float64Array scratch).
#[derive(Clone, Copy)]
struct Aff64 {
    a: [f64; 9],
    t: V3,
}
fn mul64(a: &Aff64, b: &Aff64) -> Aff64 {
    let mut o = Aff64 { a: [0.0; 9], t: [0.0; 3] };
    for r in 0..3 {
        let (a0, a1, a2) = (a.a[r * 3], a.a[r * 3 + 1], a.a[r * 3 + 2]);
        o.a[r * 3] = a0 * b.a[0] + a1 * b.a[3] + a2 * b.a[6];
        o.a[r * 3 + 1] = a0 * b.a[1] + a1 * b.a[4] + a2 * b.a[7];
        o.a[r * 3 + 2] = a0 * b.a[2] + a1 * b.a[5] + a2 * b.a[8];
        o.t[r] = a0 * b.t[0] + a1 * b.t[1] + a2 * b.t[2] + a.t[r];
    }
    o
}
fn wide(m: &Affine) -> Aff64 {
    Aff64 { a: m.a.map(|v| v as f64), t: m.t }
}

/// A rotation matrix as a unit quaternion [x, y, z, w].
fn quat_of(r: &Mat3) -> [f64; 4] {
    let r = r.map(|v| v as f64);
    let tr = r[0] + r[4] + r[8];
    let (x, y, z, w);
    if tr > 0.0 {
        let s = (tr + 1.0).sqrt() * 2.0;
        w = s / 4.0;
        x = (r[7] - r[5]) / s;
        y = (r[2] - r[6]) / s;
        z = (r[3] - r[1]) / s;
    } else if r[0] > r[4] && r[0] > r[8] {
        let s = (1.0 + r[0] - r[4] - r[8]).sqrt() * 2.0;
        w = (r[7] - r[5]) / s;
        x = s / 4.0;
        y = (r[1] + r[3]) / s;
        z = (r[2] + r[6]) / s;
    } else if r[4] > r[8] {
        let s = (1.0 + r[4] - r[0] - r[8]).sqrt() * 2.0;
        w = (r[2] - r[6]) / s;
        x = (r[1] + r[3]) / s;
        y = s / 4.0;
        z = (r[5] + r[7]) / s;
    } else {
        let s = (1.0 + r[8] - r[0] - r[4]).sqrt() * 2.0;
        w = (r[3] - r[1]) / s;
        x = (r[2] + r[6]) / s;
        y = (r[5] + r[7]) / s;
        z = s / 4.0;
    }
    let n = hypot(&[x, y, z, w]);
    let n = if n == 0.0 || n.is_nan() { 1.0 } else { n };
    [x / n, y / n, z / n, w / n]
}
fn mat_of_quat([x, y, z, w]: [f64; 4]) -> [f64; 9] {
    [
        1.0 - 2.0 * (y * y + z * z),
        2.0 * (x * y - z * w),
        2.0 * (x * z + y * w),
        2.0 * (x * y + z * w),
        1.0 - 2.0 * (x * x + z * z),
        2.0 * (y * z - x * w),
        2.0 * (x * z - y * w),
        2.0 * (y * z + x * w),
        1.0 - 2.0 * (x * x + y * y),
    ]
}
/// The rotation a share `k` of the way from identity to `q`, the short way.
fn quat_pow(q: [f64; 4], k: f64) -> [f64; 4] {
    let [mut x, mut y, mut z, mut w] = q;
    if w < 0.0 {
        (x, y, z, w) = (-x, -y, -z, -w);
    }
    let ang = 2.0 * w.min(1.0).acos();
    let s = v8math::sin(ang / 2.0);
    if s < 1e-9 {
        return [0.0, 0.0, 0.0, 1.0];
    }
    let h = (ang * k) / 2.0;
    let sh = v8math::sin(h) / s;
    [x * sh, y * sh, z * sh, v8math::cos(h)]
}

/// A bone name's counterpart across the middle (lower case): Bip01's " l "/" r ", the attach family's left/right,
/// Morrowind's Weapon Bone and Weapon Bone Left. The name itself for a bone on the middle.
pub fn counterpart_name(name: &str) -> String {
    let n = name.to_lowercase();
    if n == "weapon bone" {
        return "weapon bone left".into();
    }
    if n == "weapon bone left" {
        return "weapon bone".into();
    }
    let mut out = String::with_capacity(n.len());
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String| {
        out.push_str(match word.as_str() {
            "l" => "r",
            "r" => "l",
            "left" => "right",
            "right" => "left",
            w => w,
        });
        word.clear();
    };
    for c in n.chars() {
        if c.is_ascii_alphanumeric() || c == '_' {
            word.push(c);
        } else {
            flush(&mut word, &mut out);
            out.push(c);
        }
    }
    flush(&mut word, &mut out);
    out
}

/// A paired bone's mirror in its own frame: L'(b) = A . L(m) . B.
#[derive(Clone, Copy, Debug)]
pub struct Link {
    pub m: Ref,
    pub a: Affine,
    pub b: Affine,
}

/// The mirror's plan for a skeleton in one graph space, read off it once (mirrorPlan).
#[derive(Clone, Debug)]
pub struct MirrorPlan {
    pub x0: f64,
    pub order: Vec<Ref>,
    pub counterpart: HashMap<Ref, Option<Ref>>,
    pub rest_of: HashMap<Ref, Affine>,
    pub rest_inv: HashMap<Ref, Affine>,
    pub children: HashMap<Ref, Vec<Ref>>,
    pub link: HashMap<Ref, Link>,
    pub s: Affine,
    /// L, R: each arm's bones, its clavicle (else its upper arm) and everything under it, parent first.
    pub arms: [Vec<Ref>; 2],
    pub hands: [Option<Ref>; 2],
    pub uppers: [Ref; 2],
    /// Each arm's way out across the graph's x.
    pub outward: [f64; 2],
}

impl MirrorPlan {
    /// The plan, or None for a skeleton with no pair of arms. `root` is the graph space (skin::GRAPH_ROOT).
    pub fn build(sk: &Skeleton, root: Ref) -> Option<MirrorPlan> {
        let find = |names: Vec<String>| names.iter().find_map(|n| sk.by_name.get(n).copied());
        let rest = skeleton_space_matrices(sk, &Pose::new(), root);
        let up_l = find(named("bip01 l upperarm"))?;
        let up_r = find(named("bip01 r upperarm"))?;
        let (rl, rr) = (rest.get(&up_l)?, rest.get(&up_r)?);
        let x0 = (rl.t[0] + rr.t[0]) / 2.0;
        let children = crate::climb_rig::children_of(sk);
        let mut order = Vec::new();
        fn walk(r: Ref, children: &HashMap<Ref, Vec<Ref>>, order: &mut Vec<Ref>) {
            order.push(r);
            for &k in children.get(&r).map(Vec::as_slice).unwrap_or(&[]) {
                walk(k, children, order);
            }
        }
        for n in &sk.nodes {
            if sk.node(n.parent).is_none() {
                walk(n.node, &children, &mut order);
            }
        }
        let mut counterpart: HashMap<Ref, Option<Ref>> =
            sk.nodes.iter().map(|n| (n.node, sk.by_name.get(&counterpart_name(&n.name)).copied())).collect();
        let mut rest_of = HashMap::new();
        let mut rest_inv = HashMap::new();
        for r in &order {
            if let Some(m) = rest.get(r) {
                rest_of.insert(*r, *m);
                rest_inv.insert(*r, inv(m));
            }
        }
        let arm = |side: &str| {
            let top = find(named(&format!("bip01 {side} clavicle"))).or(find(named(&format!("bip01 {side} upperarm"))));
            let mut set = Vec::new();
            if let Some(t) = top {
                walk(t, &children, &mut set);
            }
            set
        };
        let arms = [arm("l"), arm("r")];
        // a sideless bone in an arm (the Shield Bone) is no bone of the middle: it rides its arm
        for a in &arms {
            for r in a {
                if counterpart.get(r) == Some(&Some(*r)) {
                    counterpart.insert(*r, None);
                }
            }
        }
        let s = Affine { a: S3, t: [2.0 * x0, 0.0, 0.0] };
        let out_r = {
            let d = rr.t[0] - rl.t[0];
            if d > 0.0 {
                1.0
            } else if d < 0.0 {
                -1.0
            } else {
                1.0
            }
        };
        let rest_local = |r: Ref| affine_of(&sk.node(r).unwrap().rest);
        let mut link = HashMap::new();
        for &r in &order {
            let Some(Some(m)) = counterpart.get(&r).copied() else { continue };
            if !rest_of.contains_key(&r) || !rest_of.contains_key(&m) {
                continue;
            }
            let kb = linear(affine_mul(&affine_mul(&rest_inv[&m], &s), &rest_of[&r]).a);
            let a = affine_mul(&affine_mul(&rest_local(r), &inv(&kb)), &inv(&rest_local(m)));
            link.insert(r, Link { m, a, b: kb });
        }
        Some(MirrorPlan {
            x0,
            order,
            counterpart,
            rest_of,
            rest_inv,
            children,
            link,
            s,
            arms,
            hands: [find(named("bip01 l hand")), find(named("bip01 r hand"))],
            uppers: [up_l, up_r],
            outward: [-out_r, out_r],
        })
    }
}

/// limbSkeleton: the bones a limb request for arm `side` (0 L, 1 R) reads from its pose: its own arm, or the arm it
/// mirrors. None where the skeleton has no pair of arms (the whole skeleton is read).
pub fn limb_bones<'a>(plan: Option<&'a MirrorPlan>, side: usize, l: &LimbReq) -> Option<&'a [Ref]> {
    let plan = plan?;
    let from = l.side.unwrap_or(side);
    Some(&plan.arms[if l.mirror && from != side { from } else { side }])
}

fn mirror_local(link: &Link, e: &Local) -> Local {
    let t0 = Aff64 { a: e.rotation.map(|v| v as f64 * e.scale), t: e.translation };
    let t2 = mul64(&wide(&link.a), &mul64(&t0, &wide(&link.b)));
    entry_of(&t2.a, t2.t)
}
fn same_local(p: &Local, q: &Local) -> bool {
    (p.scale - q.scale).abs() <= 1e-6
        && (0..3).all(|i| (p.translation[i] - q.translation[i]).abs() <= 1e-6)
        && (0..9).all(|i| (p.rotation[i] as f64 - q.rotation[i] as f64).abs() <= 1e-6)
}

/// A bone's offset from its new local back to where it was drawn: the turn, the joint's move, the scale's ratio.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Offset {
    pub q: [f64; 4],
    pub d: V3,
    pub ds: f64,
}
/// A local carried a share `k` of its offset back toward where it was drawn.
fn carried(off: &Offset, base: &Local, k: f64) -> Local {
    let qm = mat_of_quat(quat_pow(off.q, k));
    let r = base.rotation.map(|v| v as f64);
    let mut rotation = [0.0f32; 9];
    for i in 0..3 {
        for j in 0..3 {
            rotation[i * 3 + j] = (qm[i * 3] * r[j] + qm[i * 3 + 1] * r[3 + j] + qm[i * 3 + 2] * r[6 + j]) as f32;
        }
    }
    let t = base.translation;
    Local {
        rotation,
        translation: [t[0] + off.d[0] * k, t[1] + off.d[1] * k, t[2] + off.d[2] * k],
        scale: base.scale * off.ds.powf(k),
    }
}

/// The carry's state between frames, one per rig (`carry.state`). Default is a state that has drawn nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CarryState {
    pub key: Option<String>,
    pub from: Option<HashMap<Ref, Offset>>,
    pub k: f64,
    pub last: Option<HashMap<Ref, Local>>,
}

/// The no-pop: a change of `key` carries every bone from where it was drawn onto its new place over `tau`.
pub struct Carry<'a> {
    pub key: String,
    pub dt: f64,
    pub tau: f64,
    pub state: &'a mut CarryState,
}

/// An arm set from a pose: `pose` (None: the clip's own), the arm of it to read (`side`, None: this arm), and whether
/// that arm is mirrored onto this side or copied.
#[derive(Clone, Copy, Debug, Default)]
pub struct LimbReq<'a> {
    pub pose: Option<&'a Pose>,
    pub side: Option<usize>,
    pub mirror: bool,
}

/// The picture's middle: the upright plane through the eye node `eye`, moved `dx` across; `binds` the skins' binds
/// (mirror_bind_sources) the picture's mirror is read off.
#[derive(Clone, Copy, Debug)]
pub struct Plane<'a> {
    pub eye: Ref,
    pub dx: f64,
    pub binds: &'a [HashMap<Ref, Affine>],
}

/// What a frame asks the mirror (all optional).
#[derive(Default)]
pub struct MirrorReq<'a> {
    pub full: bool,
    /// L, R.
    pub limbs: [Option<LimbReq<'a>>; 2],
    pub plane: Option<Plane<'a>>,
    /// Radians each arm is turned down at its shoulder (L, R).
    pub dip: [f64; 2],
    /// Radians both arms are turned outward.
    pub spread: f64,
    pub carry: Option<Carry<'a>>,
}

/// applyMirrorRig: the mirror written into `pose` after the clip's. `plan` is MirrorPlan::build's (None for a
/// skeleton with no pair of arms). Answers the refs written, or None when nothing was asked.
pub fn apply_mirror_rig(
    sk: &Skeleton,
    plan: Option<&MirrorPlan>,
    pose: &mut Pose,
    root: Ref,
    req: Option<MirrorReq>,
) -> Option<Vec<Ref>> {
    let mut req = req?;
    let composing = req.full || req.limbs[0].is_some() || req.limbs[1].is_some();
    let dipping = req.dip[0] > 0.0 || req.dip[1] > 0.0;
    let spreading = req.spread > 0.0;
    let mut carry = req.carry.take();
    if let Some(c) = carry.as_mut() {
        let st = &mut *c.state;
        if st.key.is_none() {
            st.key = Some(c.key.clone());
            st.from = None;
            st.k = 0.0;
            st.last = None;
        }
        if st.key.as_deref() != Some(&c.key)
            && st.last.is_none()
            && st.from.is_none()
            && !composing
            && !dipping
            && !spreading
        {
            st.key = Some(c.key.clone());
            return None;
        }
    }
    let carrying = carry.as_ref().is_some_and(|c| c.state.from.is_some() || c.state.key.as_deref() != Some(&c.key));
    if !composing && !carrying && !dipping && !spreading {
        if let Some(c) = carry {
            c.state.last = None;
        }
        return None;
    }
    let Some(plan) = plan else {
        if let Some(c) = carry {
            c.state.key = Some(c.key.clone());
            c.state.from = None;
            c.state.last = None;
        }
        return None;
    };
    let clip = pose.clone();
    let clip_l = |r: Ref| clip.get(&r).copied().unwrap_or_else(|| sk.node(r).unwrap().rest);
    let mut targets: HashMap<Ref, Local> = HashMap::new();
    // 1. the whole body in the mirror
    if req.full {
        for r in &plan.order {
            if let Some(k) = plan.link.get(r) {
                targets.insert(*r, mirror_local(k, &clip_l(k.m)));
            }
        }
    }
    // 2. an arm set from a pose, copied or mirrored; across the picture under a plane
    let mut world: Option<HashMap<Ref, Affine>> = None;
    for side in 0..2 {
        let Some(l) = req.limbs[side] else { continue };
        let src = l.pose.unwrap_or(&clip);
        let src_l = |r: Ref| src.get(&r).copied().unwrap_or_else(|| sk.node(r).unwrap().rest);
        let from = l.side.unwrap_or(side);
        if l.mirror && from != side {
            if let Some(plane) = &req.plane {
                let w = world.get_or_insert_with(HashMap::new);
                if picture_mirror_arm(sk, plan, w, root, plane, side, from, &src_l, &clip_l, &mut targets) {
                    continue;
                }
            }
        }
        for &r in &plan.arms[side] {
            if l.mirror && from != side {
                match plan.link.get(&r) {
                    Some(k) => {
                        targets.insert(r, mirror_local(k, &src_l(k.m)));
                    }
                    None => {
                        targets.remove(&r);
                    }
                }
            } else {
                targets.insert(r, src_l(r));
            }
        }
    }
    // 2b. the guard: an arm lowered at its shoulder
    if dipping {
        for side in 0..2 {
            let cur = |r: Ref| targets.get(&r).copied().unwrap_or_else(|| clip_l(r));
            if let Some(e) = dip_arm(sk, &cur, plan, side, req.dip[side]) {
                targets.insert(plan.uppers[side], e);
            }
        }
    }
    // 2c. the spread: both arms turned out at their tops
    if spreading {
        for side in 0..2 {
            let Some(&top) = plan.arms[side].first() else { continue };
            let cur = |r: Ref| targets.get(&r).copied().unwrap_or_else(|| clip_l(r));
            let e = cur(top);
            let rot = rot_axis_angle(upright_over(sk, &cur, top), -plan.outward[side] * req.spread);
            targets.insert(top, Local { rotation: mat33_mul(&rot, &e.rotation), ..e });
        }
    }
    // 3. the carry, in each bone's own frame
    if let Some(c) = carry.as_mut() {
        let st = &mut *c.state;
        if st.key.as_deref() != Some(&c.key) {
            let prev_of = st.last.as_ref().unwrap_or(&clip);
            let mut from = HashMap::new();
            for &r in &plan.order {
                let prev = prev_of.get(&r).copied().unwrap_or_else(|| clip_l(r));
                let now = targets.get(&r).copied().unwrap_or_else(|| clip_l(r));
                if same_local(&prev, &now) {
                    continue;
                }
                from.insert(
                    r,
                    Offset {
                        q: quat_of(&mat33_mul(&prev.rotation, &transpose(&now.rotation))),
                        d: [
                            prev.translation[0] - now.translation[0],
                            prev.translation[1] - now.translation[1],
                            prev.translation[2] - now.translation[2],
                        ],
                        ds: prev.scale / now.scale,
                    },
                );
            }
            st.key = Some(c.key.clone());
            st.k = if from.is_empty() { 0.0 } else { 1.0 };
            st.from = Some(from);
        } else if st.k > 0.0 {
            let dt = if c.dt.is_nan() { 0.0 } else { c.dt.max(0.0) };
            let tau = if c.tau == 0.0 || c.tau.is_nan() { 0.06 } else { c.tau };
            st.k *= v8math::exp(-dt / tau.max(1e-4));
        }
        if st.k < 1e-3 {
            st.k = 0.0;
            st.from = None;
        }
    }
    // 4. written: the composition's locals, each carried by its offset while the carry stands
    let k = carry.as_ref().filter(|c| c.state.from.is_some()).map_or(0.0, |c| c.state.k);
    let keep = carry.as_ref().is_some_and(|c| composing || c.state.from.is_some() || dipping || spreading);
    let mut last = keep.then(HashMap::new);
    let mut wrote = Vec::new();
    for &r in &plan.order {
        let mut out = targets.get(&r).copied();
        let off =
            if k > 0.0 { carry.as_ref().and_then(|c| c.state.from.as_ref()).and_then(|f| f.get(&r)) } else { None };
        if let Some(off) = off {
            out = Some(carried(off, &out.unwrap_or_else(|| clip_l(r)), k));
        }
        if let Some(l) = last.as_mut() {
            l.insert(r, out.unwrap_or_else(|| clip_l(r)));
        }
        let Some(o) = out else { continue };
        pose.insert(r, o);
        wrote.push(r);
    }
    if let Some(c) = carry {
        c.state.last = last;
    }
    (!wrote.is_empty()).then_some(wrote)
}

/// The graph-space transform of node `r` under the clip's locals (chainWorld), memoised in `world`.
fn chain_world(
    sk: &Skeleton,
    world: &mut HashMap<Ref, Affine>,
    root: Ref,
    local_of: &dyn Fn(Ref) -> Local,
    r: Ref,
) -> Affine {
    if r == root || r < 0 || sk.node(r).is_none() {
        return AFFINE_IDENTITY;
    }
    if let Some(m) = world.get(&r) {
        return *m;
    }
    let parent = sk.node(r).unwrap().parent;
    let m = affine_mul(&chain_world(sk, world, root, local_of, parent), &affine_of(&local_of(r)));
    world.insert(r, m);
    m
}

/// The arm mirrored across the picture: W'(b) = P . W(m) . K(b), each bone's local re-rooted on its parent as drawn.
/// False (nothing written) where the eye is not on the skeleton.
#[allow(clippy::too_many_arguments)]
fn picture_mirror_arm(
    sk: &Skeleton,
    plan: &MirrorPlan,
    world: &mut HashMap<Ref, Affine>,
    root: Ref,
    plane: &Plane,
    side: usize,
    from: usize,
    src_l: &dyn Fn(Ref) -> Local,
    clip_l: &dyn Fn(Ref) -> Local,
    targets: &mut HashMap<Ref, Local>,
) -> bool {
    if sk.node(plane.eye).is_none() {
        return false;
    }
    let eye = chain_world(sk, world, root, clip_l, plane.eye).t;
    let p = Affine { a: S3, t: [2.0 * (eye[0] + plane.dx), 0.0, 0.0] };
    let mut src: HashMap<Ref, Affine> = HashMap::new();
    let mut drawn: HashMap<Ref, Affine> = HashMap::new();
    for &r in &plan.arms[from] {
        let par = sk.node(r).unwrap().parent;
        let up = match src.get(&par) {
            Some(m) => *m,
            None => chain_world(sk, world, root, clip_l, par),
        };
        src.insert(r, affine_mul(&up, &affine_of(&src_l(r))));
    }
    for &r in &plan.arms[side] {
        let par = sk.node(r).unwrap().parent;
        let up = match drawn.get(&par) {
            Some(m) => *m,
            None => chain_world(sk, world, root, clip_l, par),
        };
        let m = plan.counterpart.get(&r).copied().flatten();
        let wm = m.and_then(|m| src.get(&m));
        let (Some(wm), true) = (wm, plan.rest_of.contains_key(&r)) else {
            drawn.insert(r, affine_mul(&up, &affine_of(&clip_l(r))));
            targets.remove(&r);
            continue;
        };
        let w = affine_mul(&affine_mul(&p, wm), &picture_k(sk, plan, plane.binds, r, m.unwrap()));
        drawn.insert(r, w);
        targets.insert(r, entry_of32(&affine_mul(&inv(&up), &w)));
    }
    true
}

/// The 3x3 of an affine with its uniform scale divided out.
fn turn_of(m: &Affine) -> Mat3 {
    let s = scale_of(&m.a);
    m.a.map(|v| (v as f64 / s) as f32)
}
/// Two binds a mirrored pair: each joint's y and z the other's, to a hundredth of the span between them.
fn mirrored_binds(b: &Affine, c: &Affine) -> bool {
    let span = hypot(&[b.t[0] - c.t[0], b.t[1] - c.t[1], b.t[2] - c.t[2]]).max(1.0);
    (b.t[1] - c.t[1]).abs() <= span * 0.01 && (b.t[2] - c.t[2]).abs() <= span * 0.01
}
/// Bone `r`'s K across the picture: a pair bound mirrored is the bind's turn; an unbound node rule 13 mirrors (its
/// name holds "Left") is X; else the rest's.
fn picture_k(sk: &Skeleton, plan: &MirrorPlan, binds: &[HashMap<Ref, Affine>], r: Ref, m: Ref) -> Affine {
    let mut pair = binds.iter().find_map(|s| match (s.get(&r), s.get(&m)) {
        (Some(b), Some(c)) if mirrored_binds(b, c) => Some((*b, *c)),
        _ => None,
    });
    if pair.is_none() {
        let b = binds.iter().find_map(|s| s.get(&r));
        let c = binds.iter().find_map(|s| s.get(&m));
        if let (Some(b), Some(c)) = (b, c) {
            if mirrored_binds(b, c) {
                pair = Some((*b, *c));
            }
        }
    }
    if let Some((b, c)) = pair {
        return linear(mat33_mul(&transpose(&turn_of(&c)), &mat33_mul(&S3, &turn_of(&b))));
    }
    if sk.node(r).unwrap().name.contains("Left") && !binds.iter().any(|s| s.contains_key(&r)) {
        return linear(S3);
    }
    affine_mul(&affine_mul(&plan.rest_inv[&m], &plan.s), &plan.rest_of[&r])
}

/// The graph's up (+Z) in the frame of bone `r`'s parent, read off the chain's rotations as `loc` has them.
fn upright_over(sk: &Skeleton, loc: &dyn Fn(Ref) -> Local, r: Ref) -> V3 {
    let mut chain = Vec::new();
    let mut at = sk.node(r).unwrap().parent;
    while let Some(n) = sk.node(at) {
        chain.push(at);
        at = n.parent;
    }
    let mut rp = IDENTITY3;
    for &c in chain.iter().rev() {
        rp = mat33_mul(&rp, &loc(c).rotation);
    }
    [rp[6] as f64, rp[7] as f64, rp[8] as f64]
}

/// The guard: arm `side`'s upper arm turned down by `angle` about its own joint, in the upright plane through the
/// shoulder and the wrist. None when there is no way down.
fn dip_arm(sk: &Skeleton, loc: &dyn Fn(Ref) -> Local, plan: &MirrorPlan, side: usize, angle: f64) -> Option<Local> {
    let up = plan.uppers[side];
    let hand = plan.hands[side]?;
    if !(angle > 0.0) {
        return None;
    }
    let upward = upright_over(sk, loc, up);
    let mut down = Vec::new();
    let mut r = hand;
    while r != up {
        let n = sk.node(r)?;
        down.push(r);
        r = n.parent;
    }
    let mut a = Affine { a: IDENTITY3, t: [0.0; 3] };
    for &b in std::iter::once(&up).chain(down.iter().rev()) {
        a = affine_mul(&a, &affine_of(&loc(b)));
    }
    let s0 = loc(up).translation;
    let d = [a.t[0] - s0[0], a.t[1] - s0[1], a.t[2] - s0[2]];
    let n =
        [d[1] * upward[2] - d[2] * upward[1], d[2] * upward[0] - d[0] * upward[2], d[0] * upward[1] - d[1] * upward[0]];
    let nl = hypot(&n);
    if !(nl > 1e-6 * hypot(&d)) {
        return None;
    }
    let e = loc(up);
    Some(Local { rotation: mat33_mul(&rot_axis_angle([n[0] / nl, n[1] / nl, n[2] / nl], -angle), &e.rotation), ..e })
}

/// strikingSide: the hand whose wrist travels the farther between two poses: 0 L, 1 R, None when neither moves.
pub fn striking_side(
    sk: &Skeleton,
    plan: Option<&MirrorPlan>,
    root: Ref,
    pose_a: &Pose,
    pose_b: &Pose,
) -> Option<usize> {
    let plan = plan?;
    let (hl, hr) = (plan.hands[0]?, plan.hands[1]?);
    let (a, b) = (skeleton_space_matrices(sk, pose_a, root), skeleton_space_matrices(sk, pose_b, root));
    let travel = |h: Ref| match (a.get(&h), b.get(&h)) {
        (Some(p), Some(q)) => hypot(&[q.t[0] - p.t[0], q.t[1] - p.t[1], q.t[2] - p.t[2]]),
        _ => 0.0,
    };
    let (l, r) = (travel(hl), travel(hr));
    if !(l.max(r) > 1e-6) {
        return None;
    }
    Some(if r >= l { 1 } else { 0 })
}

fn unturned(rotation: &Mat3) -> bool {
    IDENTITY3.iter().zip(rotation).all(|(a, b)| (*b - *a).abs() < 1e-6)
}

/// The skinned shapes of a NIF whose shape and skin data are unturned, as (skin bones, skin data bones' transforms).
fn skins(nif: &Nif) -> impl Iterator<Item = (&Vec<Ref>, Vec<Option<&crate::nif::Xform>>)> {
    nif.records.iter().filter_map(move |rec| {
        let Body::Shape(shape) = &rec.body else { return None };
        if shape.skin < 0 {
            return None;
        }
        let Body::SkinInstance(skin) = &nif.records.get(shape.skin as usize)?.body else { return None };
        if skin.data < 0 {
            return None;
        }
        let Body::SkinData(data) = &nif.records.get(skin.data as usize)?.body else { return None };
        if !unturned(&data.transform.rotation) || !unturned(&shape.av.rotation) {
            return None;
        }
        Some((
            &skin.bones,
            skin.bones.iter().enumerate().map(|(i, _)| data.bones.get(i).map(|b| &b.transform)).collect(),
        ))
    })
}

/// mirrorBindSources: each skin's binds by skeleton ref (an inverse bind undone), the skeleton file's own skinned
/// shapes first, then each piece's (`pieces`: an unturned skinned piece's bones as (ref, inverse bind)).
pub fn mirror_bind_sources(nif: Option<&Nif>, pieces: &[Vec<(Ref, Affine)>]) -> Vec<HashMap<Ref, Affine>> {
    let mut out = Vec::new();
    if let Some(nif) = nif {
        for (bones, binds) in skins(nif) {
            let m: HashMap<Ref, Affine> = bones
                .iter()
                .zip(binds)
                .filter_map(|(r, t)| {
                    let t = t?;
                    Some((*r, inv(&Affine { a: t.rotation.map(|v| v * t.scale), t: t.translation.map(|v| v as f64) })))
                })
                .collect();
            if !m.is_empty() {
                out.push(m);
            }
        }
    }
    for p in pieces {
        let m: HashMap<Ref, Affine> = p.iter().map(|(r, ib)| (*r, inv(ib))).collect();
        if !m.is_empty() {
            out.push(m);
        }
    }
    out
}

/// The hands' mirror as the skin holds them: the 3x3 of Bind(a)^-1 . S . Bind(b), off the first skin binding both.
fn skin_hand_mirror(nif: &Nif, a: Ref, b: Ref) -> Option<Mat3> {
    nif.records.iter().find_map(|rec| {
        let Body::Shape(shape) = &rec.body else { return None };
        if shape.skin < 0 {
            return None;
        }
        let Body::SkinInstance(skin) = &nif.records.get(shape.skin as usize)?.body else { return None };
        if skin.data < 0 {
            return None;
        }
        let Body::SkinData(data) = &nif.records.get(skin.data as usize)?.body else { return None };
        let ia = skin.bones.iter().position(|r| *r == a)?;
        let ib = skin.bones.iter().position(|r| *r == b)?;
        let (ta, tb) = (&data.bones.get(ia)?.transform, &data.bones.get(ib)?.transform);
        if !unturned(&data.transform.rotation) || !unturned(&shape.av.rotation) {
            return None;
        }
        let inv_bind = |t: &crate::nif::Xform| linear(t.rotation.map(|v| v * t.scale));
        Some(affine_mul(&affine_mul(&inv_bind(ta), &linear(S3)), &inv(&inv_bind(tb))).a)
    })
}

/// The Weapon Bone Left a skeleton without one is given: hung under `parent` (the left hand), with this local.
#[derive(Clone, Debug, PartialEq)]
pub struct WeaponBoneLeft {
    pub parent: Ref,
    pub parent_name: String,
    pub name: String,
    pub local: Local,
}

/// offWeaponBoneAddon: a Weapon Bone Left made by the mirror from the skeleton's own Weapon Bone, hand to hand, in the
/// frame the hands' skin is bound in (`nif`, the skeleton's file) or else the rest's. None where nothing is to be made.
pub fn off_weapon_bone(sk: &Skeleton, root: Ref, nif: Option<&Nif>) -> Option<WeaponBoneLeft> {
    let wb = *sk.by_name.get("weapon bone")?;
    if sk.by_name.contains_key(&counterpart_name("weapon bone")) {
        return None;
    }
    let pr = sk.node(wb)?.parent;
    let pl = *sk.by_name.get(&counterpart_name(&sk.node(pr)?.name))?;
    if pl == pr {
        return None;
    }
    let f = match nif.and_then(|n| skin_hand_mirror(n, pr, pl)) {
        Some(f) => f,
        None => {
            let rest = skeleton_space_matrices(sk, &Pose::new(), root);
            let (rp, rl) = (rest.get(&pr)?, rest.get(&pl)?);
            affine_mul(&affine_mul(&inv(&linear(rp.a)), &linear(S3)), &linear(rl.a)).a
        }
    };
    let e = sk.node(wb)?.rest;
    let local = affine_mul(&affine_mul(&inv(&linear(f)), &affine_of(&e)), &linear(S3));
    Some(WeaponBoneLeft {
        parent: pl,
        parent_name: sk.node(pl)?.name.clone(),
        name: format!("{} Left", sk.node(wb)?.name),
        local: entry_of32(&local),
    })
}
