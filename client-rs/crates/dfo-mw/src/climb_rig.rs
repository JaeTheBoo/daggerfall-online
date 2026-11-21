//! The Morrowind body on the wall, the skeleton's half, ported from src/combat/climbRig.js: the climb's pose solved by
//! inverse kinematics on whatever skeleton it is handed (the hands on the lip, the feet on the wall, the spine bent, the
//! head turned), and the world's request mapped into the third- and first-person rigs' spaces.
//!
//! It holds no number about any skeleton: every length, rest direction and axis is read off the joints of the frame
//! being posed. Rotations are f32 where the JS keeps them in a Float32Array; vectors and products are f64.
// NaN must fall through these guards as the JS's `!(a > b)` does.
#![allow(clippy::neg_cmp_op_on_partial_ord)]
use crate::affine::{affine_mul, mat33_apply, mat33_mul, Affine, Mat3, IDENTITY3};
use crate::jsmath::{hypot, v8math};
use crate::nif::Ref;
use crate::skin::{Local, Pose, Skeleton};
use std::collections::HashMap;

pub type V3 = [f64; 3];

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
pub(crate) fn len(a: V3) -> f64 {
    hypot(&a)
}
pub(crate) fn norm(a: V3) -> V3 {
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
/// JS `Math.min(1, Math.max(0, t))`: NaN stays NaN.
fn clamp01(t: f64) -> f64 {
    if t.is_nan() {
        t
    } else {
        t.clamp(0.0, 1.0)
    }
}
pub(crate) fn transpose(m: &Mat3) -> Mat3 {
    [m[0], m[3], m[6], m[1], m[4], m[7], m[2], m[5], m[8]]
}
fn apply(m: &Mat3, v: V3) -> V3 {
    mat33_apply(m, v[0], v[1], v[2])
}

/// A matrix's rotation with its uniform scale divided out.
pub fn rotation_part(a: &Mat3) -> Mat3 {
    let s = hypot(&[a[0] as f64, a[3] as f64, a[6] as f64]);
    if !(s > 1e-8) || (s - 1.0).abs() < 1e-7 {
        return *a;
    }
    a.map(|v| (v as f64 / s) as f32)
}

/// Rotation about unit `axis` by `ang` (Rodrigues).
pub fn rot_axis_angle(axis: V3, ang: f64) -> Mat3 {
    let [x, y, z] = axis;
    let (c, s) = (v8math::cos(ang), v8math::sin(ang));
    let k = 1.0 - c;
    [
        c + x * x * k,
        x * y * k - z * s,
        x * z * k + y * s,
        y * x * k + z * s,
        c + y * y * k,
        y * z * k - x * s,
        z * x * k - y * s,
        z * y * k + x * s,
        c + z * z * k,
    ]
    .map(|v| v as f32)
}

/// The least rotation taking unit `a` onto unit `b`.
pub fn rot_from_to(a: V3, b: V3) -> Mat3 {
    let c = dot(a, b);
    if c > 1.0 - 1e-12 {
        return IDENTITY3;
    }
    if c < -1.0 + 1e-9 {
        let mut ax = cross([1.0, 0.0, 0.0], a);
        if len(ax) < 1e-6 {
            ax = cross([0.0, 1.0, 0.0], a);
        }
        return rot_axis_angle(norm(ax), std::f64::consts::PI);
    }
    rot_axis_angle(norm(cross(a, b)), c.clamp(-1.0, 1.0).acos())
}

/// The rotation taking the frame (f0, u0) onto (f1, u1): f exactly, u as near as f allows.
pub fn rot_frames(f0: V3, u0: V3, f1: V3, u1: V3) -> Mat3 {
    let r = rot_from_to(f0, f1);
    let u = apply(&r, u0);
    let p0 = sub(u, scale(f1, dot(u, f1)));
    let p1 = sub(u1, scale(f1, dot(u1, f1)));
    if len(p0) < 1e-9 || len(p1) < 1e-9 {
        return r;
    }
    let (n0, n1) = (norm(p0), norm(p1));
    mat33_mul(&rot_axis_angle(f1, v8math::atan2(dot(cross(n0, n1), f1), dot(n0, n1))), &r)
}

/// A rotation's fraction `t` (0 the identity, 1 the whole of it), about its own axis.
pub fn rot_fraction(m: &Mat3, t: f64) -> Mat3 {
    if t >= 1.0 {
        return *m;
    }
    let f = |i: usize| m[i] as f64;
    let ang = ((f(0) + f(4) + f(8) - 1.0) / 2.0).clamp(-1.0, 1.0).acos();
    if ang < 1e-9 || t <= 0.0 {
        return IDENTITY3;
    }
    let s = 2.0 * v8math::sin(ang);
    let mut axis = [(f(7) - f(5)) / s, (f(2) - f(6)) / s, (f(3) - f(1)) / s];
    if !(len(axis) > 1e-6) {
        // a half turn: the axis off the symmetric part
        let xx = ((f(0) + 1.0) / 2.0).max(0.0).sqrt();
        let yy = ((f(4) + 1.0) / 2.0).max(0.0).sqrt();
        let zz = ((f(8) + 1.0) / 2.0).max(0.0).sqrt();
        axis = if xx >= yy && xx >= zz {
            [xx, f(1) / (2.0 * xx), f(2) / (2.0 * xx)]
        } else if yy >= zz {
            [f(1) / (2.0 * yy), yy, f(5) / (2.0 * yy)]
        } else {
            [f(2) / (2.0 * zz), f(5) / (2.0 * zz), zz]
        };
    }
    rot_axis_angle(norm(axis), ang * t)
}

/// The two-bone solve's answer: the middle joint's point and the end's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reach {
    pub mid: V3,
    pub end: V3,
}

/// The two-bone solve: a root with bones `a` and `b` reaching for `target`, the middle joint bent toward `pole`;
/// never past `max_frac` of the bones' length, never nearer than they fold.
pub fn solve_reach(root: V3, a: f64, b: f64, target: V3, pole: V3, max_frac: f64) -> Reach {
    let d = sub(target, root);
    let mut dist = len(d);
    let dir = if dist > 1e-9 { scale(d, 1.0 / dist) } else { norm(cross(pole, [0.0, 0.0, 1.0])) };
    let most = (a + b) * max_frac;
    let least = (a - b).abs() * 1.001 + 1e-6;
    dist = dist.max(least).min(most);
    let cos_a = ((a * a + dist * dist - b * b) / (2.0 * a * dist)).clamp(-1.0, 1.0);
    let sin_a = (1.0 - cos_a * cos_a).max(0.0).sqrt();
    let mut side = sub(pole, scale(dir, dot(pole, dir)));
    if len(side) < 1e-9 {
        side = cross(dir, if dir[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] });
    }
    side = norm(side);
    Reach { mid: add(root, add(scale(dir, a * cos_a), scale(side, a * sin_a))), end: add(root, scale(dir, dist)) }
}

/// The part-attach family's names for the Bip01 arm bones (src/combat/heldPose.js HELD_BONE_ALIASES), Bip01 name first.
pub const HELD_BONE_ALIASES: [(&str, &str); 8] = [
    ("left clavicle", "bip01 l clavicle"),
    ("left upper arm", "bip01 l upperarm"),
    ("left forearm", "bip01 l forearm"),
    ("left hand", "bip01 l hand"),
    ("right clavicle", "bip01 r clavicle"),
    ("right upper arm", "bip01 r upperarm"),
    ("right forearm", "bip01 r forearm"),
    ("right hand", "bip01 r hand"),
];

/// A Bip01 bone's names, the attach family's after it.
pub(crate) fn named(bip: &str) -> Vec<String> {
    let mut v = vec![bip.to_string()];
    if let Some((attach, _)) = HELD_BONE_ALIASES.iter().find(|(_, b)| *b == bip) {
        v.push(attach.to_string());
    }
    v
}

/// One side's climbing bones (refs, None where the skeleton has none).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct LimbBones {
    pub clavicle: Option<Ref>,
    pub upper: Option<Ref>,
    pub fore: Option<Ref>,
    pub hand: Option<Ref>,
    pub fingers: Vec<Vec<Ref>>,
    pub thumb: Option<Vec<Ref>>,
    pub thigh: Option<Ref>,
    pub calf: Option<Ref>,
    pub foot: Option<Ref>,
    pub toe: Option<Ref>,
}

/// The climb's bones on a skeleton (climbBones): each side's arm and leg, the spine, neck, head, pelvis and root.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ClimbBones {
    /// L, R.
    pub sides: [LimbBones; 2],
    pub spine: Vec<Ref>,
    pub neck: Option<Ref>,
    pub head: Option<Ref>,
    pub pelvis: Option<Ref>,
    pub root: Option<Ref>,
    pub children: HashMap<Ref, Vec<Ref>>,
}

/// `name` ends with `stem` and then digits, for any split of its trailing digits.
fn ends_stem_digits(name: &str, stem: impl Fn(&str) -> bool) -> bool {
    let digits = name.bytes().rev().take_while(u8::is_ascii_digit).count();
    (0..=digits).any(|k| stem(&name[..name.len() - k]))
}
fn is_thumb(n: &str) -> bool {
    ends_stem_digits(n, |s| s.ends_with("finger0") || s.ends_with("thumb"))
}
fn is_finger(n: &str) -> bool {
    ends_stem_digits(n, |s| {
        let b = s.as_bytes();
        (b.len() >= 7 && s[..s.len() - 1].ends_with("finger") && (b'1'..=b'9').contains(&b[b.len() - 1]))
            || ["pointer", "middle", "ring", "pinky", "index"].iter().any(|w| s.ends_with(w))
    })
}

/// Each node's children, in the skeleton's order.
pub(crate) fn children_of(sk: &Skeleton) -> HashMap<Ref, Vec<Ref>> {
    let mut children: HashMap<Ref, Vec<Ref>> = HashMap::new();
    for n in &sk.nodes {
        children.entry(n.parent).or_default().push(n.node);
    }
    children
}

/// climbBones: the skeleton's climbing bones, found by name, case-blind.
pub fn climb_bones(sk: &Skeleton) -> ClimbBones {
    let find = |names: &[String]| names.iter().find_map(|n| sk.by_name.get(n).copied());
    let children = children_of(sk);
    let name_of = |r: Ref| sk.node(r).map(|n| n.name.to_lowercase()).unwrap_or_default();
    let digit = |r: &Ref| {
        let n = name_of(*r);
        is_finger(&n) || is_thumb(&n)
    };
    let chain_from = |r: Ref| {
        let mut out = vec![r];
        let mut at = r;
        loop {
            let kids: Vec<Ref> =
                children.get(&at).map(|k| k.iter().copied().filter(digit).collect()).unwrap_or_default();
            if kids.len() != 1 {
                break;
            }
            at = kids[0];
            out.push(at);
        }
        out
    };
    let side = |s: char| {
        let (word, bip) = if s == 'L' { ("left", "bip01 l") } else { ("right", "bip01 r") };
        let hand = find(&named(&format!("{bip} hand")));
        let digits: Vec<Ref> =
            hand.and_then(|h| children.get(&h)).map(|k| k.iter().copied().filter(digit).collect()).unwrap_or_default();
        LimbBones {
            clavicle: find(&named(&format!("{bip} clavicle"))),
            upper: find(&named(&format!("{bip} upperarm"))),
            fore: find(&named(&format!("{bip} forearm"))),
            hand,
            fingers: digits.iter().filter(|r| !is_thumb(&name_of(**r))).map(|r| chain_from(*r)).collect(),
            thumb: digits.iter().find(|r| is_thumb(&name_of(**r))).map(|r| chain_from(*r)),
            thigh: find(&[format!("{bip} thigh"), format!("{word} upper leg")]),
            calf: find(&[format!("{bip} calf"), format!("{word} knee")]),
            foot: find(&[format!("{bip} foot"), format!("{word} foot")]),
            toe: find(&[format!("{bip} toe0")]),
        }
    };
    let mut root = sk.by_name.get("bip01").copied();
    if root.is_none() {
        root = sk.nodes.iter().find(|n| n.parent < 0 || sk.node(n.parent).is_none()).map(|n| n.node);
    }
    ClimbBones {
        sides: [side('L'), side('R')],
        spine: ["bip01 spine", "bip01 spine1", "bip01 spine2"]
            .iter()
            .filter_map(|n| sk.by_name.get(*n).copied())
            .collect(),
        neck: find(&["bip01 neck".into(), "neck".into()]),
        head: find(&["bip01 head".into(), "head".into()]),
        pelvis: sk.by_name.get("bip01 pelvis").copied(),
        root,
        children,
    }
}

/// The rig-space matrices of `r` and everything under it, recomputed from the pose.
fn refresh(sk: &Skeleton, pose: &Pose, mats: &mut HashMap<Ref, Affine>, children: &HashMap<Ref, Vec<Ref>>, r: Ref) {
    let Some(node) = sk.node(r) else { return };
    let local = pose.get(&r).unwrap_or(&node.rest);
    let la = Affine { a: local.rotation.map(|v| (v as f64 * local.scale) as f32), t: local.translation };
    let m = match mats.get(&node.parent) {
        Some(p) => affine_mul(p, &la),
        None => la,
    };
    mats.insert(r, m);
    for k in children.get(&r).cloned().unwrap_or_default() {
        refresh(sk, pose, mats, children, k);
    }
}

/// A rotation kept a rotation: Gram-Schmidt on the columns, the third rebuilt with the original's handedness.
pub fn orthonormal(m: &Mat3) -> Mat3 {
    let f = |i: usize| m[i] as f64;
    let mut x = [f(0), f(3), f(6)];
    let mut y = [f(1), f(4), f(7)];
    let z_in = [f(2), f(5), f(8)];
    x = norm(x);
    y = norm(sub(y, scale(x, dot(x, y))));
    let mut z = cross(x, y);
    if dot(z, z_in) < 0.0 {
        z = scale(z, -1.0);
    }
    [x[0], y[0], z[0], x[1], y[1], z[1], x[2], y[2], z[2]].map(|v| v as f32)
}

/// The posing state one request works on.
struct Rig<'a> {
    sk: &'a Skeleton,
    pose: &'a mut Pose,
    mats: HashMap<Ref, Affine>,
    bones: &'a ClimbBones,
}

impl Rig<'_> {
    fn at(&self, r: Option<Ref>) -> Option<V3> {
        r.and_then(|r| self.mats.get(&r)).map(|m| m.t)
    }
    fn local(&self, r: Ref) -> Local {
        self.pose.get(&r).copied().unwrap_or(self.sk.node(r).expect("bone").rest)
    }
    /// Turn bone `r` by the rig-space rotation `d` about its own joint, its subtree refreshed.
    fn turn(&mut self, r: Option<Ref>, d: &Mat3) {
        let Some(r) = r else { return };
        let Some(node) = self.sk.node(r) else { return };
        let local = self.local(r);
        let rp = self.mats.get(&node.parent).map_or(IDENTITY3, |p| rotation_part(&p.a));
        let rotation = orthonormal(&mat33_mul(&mat33_mul(&mat33_mul(&transpose(&rp), d), &rp), &local.rotation));
        self.pose.insert(r, Local { rotation, ..local });
        refresh(self.sk, self.pose, &mut self.mats, &self.bones.children, r);
    }
    /// Move bone `r`'s joint by the rig-space vector `dv`.
    fn shift(&mut self, r: Ref, dv: V3) {
        let Some(node) = self.sk.node(r) else { return };
        let local = self.local(r);
        let mut lv = dv;
        if let Some(p) = self.mats.get(&node.parent) {
            let s = hypot(&[p.a[0] as f64, p.a[3] as f64, p.a[6] as f64]);
            let s = if s == 0.0 || s.is_nan() { 1.0 } else { s };
            lv = scale(apply(&transpose(&rotation_part(&p.a)), dv), 1.0 / s);
        }
        let t = local.translation;
        self.pose.insert(r, Local { translation: [t[0] + lv[0], t[1] + lv[1], t[2] + lv[2]], ..local });
        refresh(self.sk, self.pose, &mut self.mats, &self.bones.children, r);
    }
}

/// The hand's frame: its wrist, the way its fingers point and its palm's normal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HandFrame {
    pub wrist: V3,
    pub fingers: V3,
    pub palm: Option<V3>,
}

/// handFrame: the hand's frame as the matrices have it now. `right` for the right hand.
pub fn hand_frame(mats: &HashMap<Ref, Affine>, limb: &LimbBones, right: bool) -> Option<HandFrame> {
    let at = |r: Ref| mats.get(&r).map(|m| m.t);
    let wrist = at(limb.hand?)?;
    let bases: Vec<V3> = limb.fingers.iter().filter_map(|ch| at(ch[0])).collect();
    let mut f = None;
    if !bases.is_empty() {
        let sum = bases.iter().fold([0.0; 3], |s, p| add(s, *p));
        f = Some(norm(sub(scale(sum, 1.0 / bases.len() as f64), wrist)));
    }
    if f.is_none_or(|f| len(f) < 0.5) {
        f = limb.fore.and_then(at).map(|e| norm(sub(wrist, e)));
    }
    let f = f?;
    let mut palm = None;
    if let Some(thumb) = limb.thumb.as_ref().and_then(|t| at(t[0])) {
        let t = sub(thumb, wrist);
        let lateral = sub(t, scale(f, dot(t, f)));
        if len(lateral) > 1e-6 {
            palm = Some(scale(norm(cross(f, norm(lateral))), if right { -1.0 } else { 1.0 }));
        }
    }
    Some(HandFrame { wrist, fingers: f, palm })
}

/// The rest pose's forward (+Y) and up (+Z) in a bone's own frame.
pub fn rest_axes(sk: &Skeleton, r: Ref) -> (V3, V3) {
    let mut chain = Vec::new();
    let mut at = r;
    while at >= 0 {
        let Some(n) = sk.node(at) else { break };
        chain.push(n);
        at = n.parent;
    }
    let mut m = IDENTITY3;
    for n in chain.iter().rev() {
        m = mat33_mul(&m, &n.rest.rotation);
    }
    let rt = transpose(&m);
    (apply(&rt, [0.0, 1.0, 0.0]), apply(&rt, [0.0, 0.0, 1.0]))
}

/// A ray from a point along a unit way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray {
    pub from: V3,
    pub dir: V3,
}

/// A hand's or a foot's request (src/combat/climbRig.js's `hands`/`feet` entries). Every field is optional.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Limb {
    pub at: Option<V3>,
    pub ray: Option<Ray>,
    pub fingers: Option<V3>,
    pub palm: Option<V3>,
    pub toe: Option<V3>,
    pub pole: Option<V3>,
    pub w: Option<f64>,
    pub curl: Option<f64>,
    pub shrug: Option<f64>,
    pub hang: Option<f64>,
    pub release_at_reach: bool,
    pub reach_at: Option<V3>,
}

/// The climb's request in rig space (Morrowind units, Z up, facing +Y).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct ClimbReq {
    pub w: f64,
    pub offset: Option<V3>,
    /// (up, down).
    pub fit: Option<(Option<f64>, Option<f64>)>,
    /// (pitch, roll).
    pub swing: Option<(f64, f64)>,
    pub lean: Option<(f64, f64)>,
    /// L, R.
    pub hands: [Option<Limb>; 2],
    pub feet: [Option<Limb>; 2],
    /// (at, w).
    pub look: Option<(V3, Option<f64>)>,
}

/// What the pose answers: the body's fitted rise and how near each hand came to its hold.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct ClimbOut {
    pub fit: f64,
    pub reach: [Option<f64>; 2],
}

/// A hand asked by a ray holds it at this share of the arm's length from the shoulder.
pub const RAY_REACH: f64 = 0.9;

/// The point on the ray `dist` from `p`, the one ahead; the ray's nearest point where it never comes that near.
pub fn on_ray(p: V3, dist: f64, ray: Ray) -> V3 {
    let o = sub(ray.from, p);
    let b = dot(ray.dir, o);
    let c = dot(o, o) - dist * dist;
    let disc = b * b - c;
    let s = if disc >= 0.0 { -b + disc.sqrt() } else { -b };
    add(ray.from, scale(ray.dir, s.max(0.0)))
}

fn limb_reach(rig: &Rig, limb: &LimbBones) -> f64 {
    let (u, e, h) = (rig.at(limb.upper).unwrap(), rig.at(limb.fore).unwrap(), rig.at(limb.hand).unwrap());
    len(sub(e, u)) + len(sub(h, e))
}

fn pose_arm(rig: &mut Rig, limb: &LimbBones, right: bool, h: &Limb, w: f64) {
    let mut k = clamp01(h.w.unwrap_or(1.0) * w);
    if !(k > 0.0) || limb.upper.is_none() || limb.fore.is_none() || limb.hand.is_none() {
        return;
    }
    if h.at.is_none() && h.ray.is_none() {
        return;
    }
    let mut h = *h;
    if let Some(ray) = h.ray {
        h.at = Some(on_ray(rig.at(limb.upper).unwrap(), limb_reach(rig, limb) * RAY_REACH, ray));
    }
    let hat = h.at.unwrap();
    let (s, e, wr) = (rig.at(limb.upper).unwrap(), rig.at(limb.fore).unwrap(), rig.at(limb.hand).unwrap());
    let (a, b) = (len(sub(e, s)), len(sub(wr, e)));
    if !(a > 1e-6 && b > 1e-6) {
        return;
    }
    if h.release_at_reach {
        let t = clamp01((len(sub(h.reach_at.unwrap_or(hat), s)) / (a + b) - 0.8) / 0.18);
        k *= 1.0 - t * t * (3.0 - 2.0 * t);
        if !(k > 0.0) {
            return;
        }
    }
    let target = lerp3(wr, hat, k);
    let sw = norm(sub(wr, s));
    let clip_elbow = norm(sub(e, add(s, scale(sw, dot(sub(e, s), sw)))));
    let pole = match h.pole {
        Some(p) => norm(lerp3(if len(clip_elbow) > 0.5 { clip_elbow } else { p }, p, k)),
        None => clip_elbow,
    };
    let sol = solve_reach(s, a, b, target, pole, 0.995);
    rig.turn(limb.upper, &rot_from_to(norm(sub(e, s)), norm(sub(sol.mid, s))));
    let (e2, w2) = (rig.at(limb.fore).unwrap(), rig.at(limb.hand).unwrap());
    rig.turn(limb.fore, &rot_from_to(norm(sub(w2, e2)), norm(sub(sol.end, e2))));
    if let Some(hf) = h.fingers {
        if let Some(fr) = hand_frame(&rig.mats, limb, right) {
            let want = norm(lerp3(fr.fingers, hf, k));
            let d = match (fr.palm, h.palm) {
                (Some(fp), Some(hp)) => rot_frames(fr.fingers, fp, want, norm(lerp3(fp, hp, k))),
                _ => rot_from_to(fr.fingers, want),
            };
            rig.turn(limb.hand, &d);
        }
    }
    let curl = h.curl.unwrap_or(0.0) * k;
    if curl > 1e-4 {
        if let Some(palm) = hand_frame(&rig.mats, limb, right).and_then(|f| f.palm) {
            for ch in &limb.fingers {
                curl_chain(rig, ch, palm, curl);
            }
            if let Some(t) = &limb.thumb {
                curl_chain(rig, t, palm, curl * 0.6);
            }
        }
    }
}

/// A digit's joints each turned toward the palm by a share of `curl`.
fn curl_chain(rig: &mut Rig, chain: &[Ref], palm: V3, curl: f64) {
    const SHARES: [f64; 3] = [0.45, 0.35, 0.2];
    for i in 0..chain.len() {
        let Some(p) = rig.at(Some(chain[i])) else { continue };
        let next = chain.get(i + 1).and_then(|r| rig.at(Some(*r)));
        let prev = if i > 0 { rig.at(Some(chain[i - 1])) } else { None };
        let dir = match (next, prev) {
            (Some(n), _) => norm(sub(n, p)),
            (None, Some(q)) => norm(sub(p, q)),
            _ => continue,
        };
        let axis = norm(cross(dir, palm));
        if len(axis) < 0.5 {
            continue;
        }
        rig.turn(Some(chain[i]), &rot_axis_angle(axis, curl * SHARES.get(i).copied().unwrap_or(0.15) * 2.0));
    }
}

fn shrug(rig: &mut Rig, limb: &LimbBones, h: &Limb, w: f64) {
    let k = clamp01(h.w.unwrap_or(1.0) * w) * clamp01(h.shrug.unwrap_or(0.0));
    let Some(hat) = h.at else { return };
    if !(k > 0.0) || limb.clavicle.is_none() || limb.upper.is_none() {
        return;
    }
    if let (Some(c), Some(u)) = (rig.at(limb.clavicle), rig.at(limb.upper)) {
        rig.turn(limb.clavicle, &rot_fraction(&rot_from_to(norm(sub(u, c)), norm(sub(hat, c))), k));
    }
}

fn pose_leg(rig: &mut Rig, limb: &LimbBones, f: &Limb, w: f64) {
    let k = clamp01(f.w.unwrap_or(1.0) * w);
    let Some(fat) = f.at else { return };
    if !(k > 0.0) || limb.thigh.is_none() || limb.calf.is_none() || limb.foot.is_none() {
        return;
    }
    let (hp, kn, an) = (rig.at(limb.thigh).unwrap(), rig.at(limb.calf).unwrap(), rig.at(limb.foot).unwrap());
    let (a, b) = (len(sub(kn, hp)), len(sub(an, kn)));
    if !(a > 1e-6 && b > 1e-6) {
        return;
    }
    let mut goal = fat;
    if let Some(hang) = f.hang.filter(|h| *h > 0.0) {
        let l = (a + b) * hang.min(0.999);
        let dh = hypot(&[goal[0] - hp[0], goal[1] - hp[1]]);
        if dh < l {
            goal = [goal[0], goal[1], hp[2] - (l * l - dh * dh).sqrt()];
        }
    }
    let target = lerp3(an, goal, k);
    let ha = norm(sub(an, hp));
    let clip_knee = norm(sub(kn, add(hp, scale(ha, dot(sub(kn, hp), ha)))));
    let pole = match f.pole {
        Some(p) => norm(lerp3(if len(clip_knee) > 0.5 { clip_knee } else { p }, p, k)),
        None => clip_knee,
    };
    let sol = solve_reach(hp, a, b, target, pole, 0.995);
    rig.turn(limb.thigh, &rot_from_to(norm(sub(kn, hp)), norm(sub(sol.mid, hp))));
    let (k2, a2) = (rig.at(limb.calf).unwrap(), rig.at(limb.foot).unwrap());
    rig.turn(limb.calf, &rot_from_to(norm(sub(a2, k2)), norm(sub(sol.end, k2))));
    if let Some(ft) = f.toe {
        let foot_m = rig.mats[&limb.foot.unwrap()];
        let toe_dir = match rig.at(limb.toe) {
            Some(toe) => norm(sub(toe, foot_m.t)),
            None => norm(apply(&rotation_part(&foot_m.a), rest_axes(rig.sk, limb.foot.unwrap()).0)),
        };
        if len(toe_dir) > 0.5 {
            rig.turn(limb.foot, &rot_from_to(toe_dir, norm(lerp3(toe_dir, ft, k))));
        }
    }
}

/// applyClimbRig: the climb's pose written into `pose` after the clip's. `mats` are the pose's skeleton-space
/// matrices (skin::skeleton_space_matrices). None when nothing was posed.
pub fn apply_climb_rig(
    sk: &Skeleton,
    pose: &mut Pose,
    mats: HashMap<Ref, Affine>,
    bones: &ClimbBones,
    req: &ClimbReq,
) -> Option<ClimbOut> {
    let w = clamp01(req.w);
    if !(w > 0.0) {
        return None;
    }
    let mut rig = Rig { sk, pose, mats, bones };
    let mut out = ClimbOut::default();
    let mut req = *req;
    for (s, limb) in bones.sides.iter().enumerate() {
        if let Some(h) = req.hands[s].as_mut() {
            if let (Some(ray), None) = (h.ray, h.at) {
                if limb.upper.is_some() && limb.fore.is_some() && limb.hand.is_some() {
                    h.at = Some(on_ray(rig.at(limb.upper).unwrap(), limb_reach(&rig, limb) * RAY_REACH, ray));
                    h.ray = None;
                }
            }
        }
    }
    // 1. the body moved
    if let (Some(root), Some(offset)) = (bones.root, req.offset) {
        let off = scale(offset, w);
        if len(off) > 1e-9 {
            rig.shift(root, off);
        }
    }
    // 2. the body swings under the hands about the point between the holds
    if let (Some((pitch, roll)), Some(root_ref)) = (req.swing, bones.root) {
        let holds: Vec<V3> = req.hands.iter().filter_map(|h| h.and_then(|h| h.at)).collect();
        let root = rig.at(Some(root_ref));
        if (pitch != 0.0 || roll != 0.0) && !holds.is_empty() {
            if let Some(root) = root {
                let pivot = scale(holds.iter().fold([0.0; 3], |a, p| add(a, *p)), 1.0 / holds.len() as f64);
                let d =
                    mat33_mul(&rot_axis_angle([1.0, 0.0, 0.0], pitch * w), &rot_axis_angle([0.0, 1.0, 0.0], roll * w));
                rig.turn(Some(root_ref), &d);
                let moved = add(pivot, apply(&d, sub(root, pivot)));
                rig.shift(root_ref, sub(moved, root));
            }
        }
    }
    // 3. the spine bends, its share to each bone
    if let Some((pitch, roll)) = req.lean.filter(|_| !bones.spine.is_empty()) {
        let n = bones.spine.len() as f64;
        for &r in &bones.spine {
            if pitch != 0.0 {
                rig.turn(Some(r), &rot_axis_angle([-1.0, 0.0, 0.0], (pitch * w) / n));
            }
            if roll != 0.0 {
                rig.turn(Some(r), &rot_axis_angle([0.0, 1.0, 0.0], (roll * w) / n));
            }
        }
    }
    // 4. the shoulders drawn up toward the hands
    for (s, limb) in bones.sides.iter().enumerate() {
        if let Some(h) = &req.hands[s] {
            shrug(&mut rig, limb, h, w);
        }
    }
    // 5. the body raised or lowered so the hands reach (the farther hand decides)
    if let (Some(root), Some((up, down))) = (bones.root, req.fit) {
        let mut need: Option<f64> = None;
        for (s, limb) in bones.sides.iter().enumerate() {
            let Some(h) = &req.hands[s] else { continue };
            let Some(hat) = h.at else { continue };
            if !(h.w.unwrap_or(1.0) > 0.0) || limb.upper.is_none() || limb.fore.is_none() || limb.hand.is_none() {
                continue;
            }
            let (sp, e, wr) = (rig.at(limb.upper).unwrap(), rig.at(limb.fore).unwrap(), rig.at(limb.hand).unwrap());
            let reach = (len(sub(e, sp)) + len(sub(wr, e))) * 0.97;
            let dh = hypot(&[hat[0] - sp[0], hat[1] - sp[1]]);
            if dh >= reach {
                continue;
            }
            let rise = hat[2] - (reach * reach - dh * dh).sqrt() - sp[2];
            need = Some(need.map_or(rise, |n| n.max(rise)));
        }
        if let Some(need) = need {
            let up = up.unwrap_or(0.0).max(0.0);
            let down = down.unwrap_or(0.0).max(0.0);
            let dz = up.min((-down).max(need)) * w;
            if dz.abs() > 1e-9 {
                rig.shift(root, [0.0, 0.0, dz]);
                out.fit = dz;
            }
        }
    }
    // 6. the arms and the hands
    for (s, limb) in bones.sides.iter().enumerate() {
        let Some(h) = req.hands[s] else { continue };
        pose_arm(&mut rig, limb, s == 1, &h, w);
        if let (Some(wr), Some(hat)) = (rig.at(limb.hand), h.at) {
            out.reach[s] = Some(len(sub(wr, hat)));
        }
    }
    // 7. the legs and the feet
    for (s, limb) in bones.sides.iter().enumerate() {
        if let Some(f) = req.feet[s] {
            pose_leg(&mut rig, limb, &f, w);
        }
    }
    // 8. the head turns to look, never more than 70 degrees off the chest
    if let (Some((look_at, look_w)), Some(head_ref)) = (req.look, bones.head) {
        let k = clamp01(look_w.unwrap_or(1.0) * w);
        if let Some(head) = rig.mats.get(&head_ref).copied().filter(|_| k > 0.0) {
            let fwd_rest = rest_axes(sk, head_ref).0;
            let fwd = norm(apply(&rotation_part(&head.a), fwd_rest));
            let mut want = norm(sub(look_at, head.t));
            let ang = dot(fwd, want).clamp(-1.0, 1.0).acos();
            let most = (70.0 * std::f64::consts::PI) / 180.0;
            if ang > most {
                want = norm(lerp3(fwd, want, most / ang));
            }
            let d = rot_fraction(&rot_from_to(fwd, want), k);
            if bones.neck.is_some() {
                rig.turn(bones.neck, &rot_fraction(&d, 1.0 / 3.0));
                let head2 = rig.mats[&head_ref];
                let fwd2 = norm(apply(&rotation_part(&head2.a), fwd_rest));
                rig.turn(Some(head_ref), &rot_fraction(&rot_from_to(fwd2, norm(lerp3(fwd2, want, k))), 1.0));
            } else {
                rig.turn(Some(head_ref), &d);
            }
        }
    }
    Some(out)
}

/// The world's request (src/player/climb/climbPose.js, metres; y up) before it is mapped into a rig.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct WorldReq {
    pub w: f64,
    pub offset: Option<V3>,
    pub fit: Option<(Option<f64>, Option<f64>)>,
    pub swing: Option<(f64, f64)>,
    pub lean: Option<(f64, f64)>,
    pub hands: [Option<Limb>; 2],
    pub feet: [Option<Limb>; 2],
    pub look: Option<(V3, Option<f64>)>,
}

/// climbRequestToRig: the world's request in the third-person rig's space. `weight` and `height` are the race's scales.
pub fn climb_request_to_rig(
    wq: &WorldReq,
    feet: V3,
    yaw: f64,
    units_per_metre: f64,
    weight: f64,
    height: f64,
) -> Option<ClimbReq> {
    if !(wq.w > 0.0) {
        return None;
    }
    let u = units_per_metre;
    let r = [v8math::cos(yaw), 0.0, -v8math::sin(yaw)];
    let f = [v8math::sin(yaw), 0.0, v8math::cos(yaw)];
    let vec = |v: V3| {
        [((v[0] * r[0] + v[2] * r[2]) * u) / weight, ((v[0] * f[0] + v[2] * f[2]) * u) / weight, (v[1] * u) / height]
    };
    let pt = |p: V3| vec(sub(p, feet));
    let dir = |v: Option<V3>| v.map(|v| norm(vec(v)));
    let limb_of = |h: &Option<Limb>| {
        let h = (*h)?;
        let at = h.at?;
        if !h.w.is_some_and(|w| w > 0.0) {
            return None;
        }
        Some(Limb {
            at: Some(pt(at)),
            ray: None,
            fingers: dir(h.fingers),
            palm: dir(h.palm),
            toe: dir(h.toe),
            pole: dir(h.pole),
            w: h.w,
            curl: h.curl,
            shrug: h.shrug,
            hang: h.hang,
            release_at_reach: h.release_at_reach,
            reach_at: None,
        })
    };
    Some(ClimbReq {
        w: wq.w,
        offset: wq.offset.map(vec),
        fit: wq
            .fit
            .map(|(up, down)| (Some((up.unwrap_or(0.0) * u) / height), Some((down.unwrap_or(0.0) * u) / height))),
        swing: wq.swing,
        lean: wq.lean,
        hands: [limb_of(&wq.hands[0]), limb_of(&wq.hands[1])],
        feet: [limb_of(&wq.feet[0]), limb_of(&wq.feet[1])],
        look: wq.look.map(|(at, w)| (pt(at), w)),
    })
}

/// The first-person view the hands are matched through (climbRequestToFirstPerson's options).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FirstPersonLens {
    pub eye: V3,
    pub yaw: f64,
    pub pitch: f64,
    pub fov: f64,
    pub lens_fov: f64,
    pub lens_pitch: f64,
    pub rig_eye: V3,
    pub units_per_metre: f64,
}

/// climbRequestToFirstPerson: the hands only, each a ray from the rig's eye through where its hold stands on screen.
pub fn climb_request_to_first_person(wq: &WorldReq, o: &FirstPersonLens) -> Option<ClimbReq> {
    if !(wq.w > 0.0) {
        return None;
    }
    let (cp, sp) = (v8math::cos(o.pitch), v8math::sin(o.pitch));
    let (cy, sy) = (v8math::cos(o.yaw), v8math::sin(o.yaw));
    let fw = [sy * cp, sp, cy * cp];
    let rw = [cy, 0.0, -sy];
    let uw = [-sy * sp, cp, -cy * sp];
    let k = (o.lens_fov / 2.0).tan() / (o.fov / 2.0).tan();
    let (cl, sl) = (v8math::cos(o.lens_pitch), v8math::sin(o.lens_pitch));
    let (rr, ff, upv) = ([1.0, 0.0, 0.0], [0.0, cl, sl], [0.0, -sl, cl]);
    let lens_vec = |v: V3, ratio: f64| {
        let (x, y, z) = (dot(v, rw) * ratio, dot(v, uw) * ratio, dot(v, fw));
        add(add(scale(rr, x), scale(upv, y)), scale(ff, z))
    };
    let limb_of = |h: &Option<Limb>| {
        let h = (*h)?;
        let at = h.at?;
        let hw = h.w.filter(|w| *w > 0.0)?;
        let d = sub(at, o.eye);
        let ahead = dot(d, fw);
        if ahead <= 0.05 {
            return None;
        }
        let approach = if h.release_at_reach { clamp01((ahead - 0.05) / 0.2) } else { 1.0 };
        let grip = approach * approach * (3.0 - 2.0 * approach);
        let release = h.release_at_reach && o.units_per_metre > 0.0;
        Some(Limb {
            at: None,
            ray: Some(Ray { from: o.rig_eye, dir: norm(lens_vec(d, k)) }),
            fingers: h.fingers.map(|v| norm(lens_vec(v, k))),
            palm: h.palm.map(|v| norm(lens_vec(v, k))),
            toe: None,
            pole: h.pole.map(|v| norm(lens_vec(v, k))),
            w: Some(hw * grip),
            curl: h.curl,
            shrug: Some(0.0),
            hang: None,
            release_at_reach: release,
            reach_at: release.then(|| add(o.rig_eye, scale(lens_vec(d, 1.0), o.units_per_metre))),
        })
    };
    let hands = [limb_of(&wq.hands[0]), limb_of(&wq.hands[1])];
    if hands[0].is_none() && hands[1].is_none() {
        return None;
    }
    Some(ClimbReq { w: wq.w, hands, ..Default::default() })
}
