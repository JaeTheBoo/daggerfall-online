//! The carry (src/characters/bodyMotion/carry.js): how the arms hold what is in them while the body stands, walks,
//! runs and creeps - one row per weapon class, per gait, per arm. A row is anatomical (the shoulder's flexion and
//! abduction, the elbow's bend, the upper arm's twist, the share of the gait's swing it takes); the arm is built from
//! it by forward kinematics off the shoulder on the chest's frame, with the arm's own bone lengths. A weapon hand adds
//! where its blade points and which way its true edge faces; the hand is turned so the Weapon Bone stands that way
//! (body_solve's grip request). The fingers are the clip's. Every row is the right arm's; the left is its mirror.
// NaN must fall through these guards as the JS's `!(a > b)` does.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use super::body_kit::{
    add, apply, clamp01, cross, dot, from_columns, js_max, js_min, len, lerp, lerp3, norm, reflect, rot_axis_angle,
    scale, sub, M3, RAD, V3,
};
use super::body_solve::{grip_request, mul64, ArmCtx, Frames, GripAsk, HandReq, WeaponWays, L, R};
use dfo_mw::climb_rig::{rot_fraction, rot_from_to};
use dfo_mw::fp_tables::weapon_type as wt;
use dfo_mw::jsmath::v8math;
use std::sync::OnceLock;

/// The class a hand's weapon is carried as.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CarryClass {
    Free,
    One,
    Two,
    Wide,
    Spear,
    Dual,
    Fists,
    Clip,
}
impl CarryClass {
    pub const ALL: [CarryClass; 8] =
        [Self::Free, Self::One, Self::Two, Self::Wide, Self::Spear, Self::Dual, Self::Fists, Self::Clip];
    /// The JS's word for it.
    pub fn name(self) -> &'static str {
        ["free", "one", "two", "wide", "spear", "dual", "fists", "clip"][self as usize]
    }
    pub fn from_name(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.name() == s)
    }
}

/// carryClassOf: the class a hand's weapon is carried as (`hands`: "single", "dual" or "fists").
pub fn carry_class_of(mw_type: i32, shown: bool, hands: &str, spell: bool) -> CarryClass {
    use CarryClass::*;
    if spell {
        return Clip;
    }
    if hands == "fists" && shown {
        return Fists;
    }
    if !shown {
        return Free;
    }
    if hands == "dual" {
        return Dual;
    }
    match mw_type {
        wt::HAND_TO_HAND | wt::NONE => Fists,
        wt::SHORT_BLADE_ONE_HAND | wt::LONG_BLADE_ONE_HAND | wt::BLUNT_ONE_HAND | wt::AXE_ONE_HAND => One,
        wt::LONG_BLADE_TWO_HAND | wt::BLUNT_TWO_CLOSE | wt::AXE_TWO_HAND => Two,
        wt::BLUNT_TWO_WIDE => Wide,
        wt::SPEAR_TWO_WIDE => Spear,
        wt::MARKSMAN_BOW | wt::MARKSMAN_CROSSBOW | wt::MARKSMAN_THROWN => Clip,
        _ => Free,
    }
}

/// Where on the haft (arm lengths along the blade from the right hand's grip) the left hand closes.
pub fn two_hand_grip(cls: CarryClass) -> Option<f64> {
    match cls {
        CarryClass::Two => Some(-0.4),
        CarryClass::Wide => Some(0.5),
        CarryClass::Spear => Some(0.55),
        _ => None,
    }
}
/// How far along the haft the left hand may slide to where its arm reaches.
pub fn two_hand_haft(cls: CarryClass) -> Option<[f64; 2]> {
    match cls {
        CarryClass::Two => Some([-0.5, -0.2]),
        CarryClass::Wide => Some([0.15, 1.1]),
        CarryClass::Spear => Some([0.2, 1.0]),
        _ => None,
    }
}

/// An arm row: [flex, abduct, elbow, twist] degrees, the share of the gait's swing, the weapon's ways in the chest
/// frame, the share of the gait's own elbow, and whether the left closes on the haft, mirrors a pair or makes a fist.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Row {
    pub flex: f64,
    pub abduct: f64,
    pub elbow: f64,
    pub twist: f64,
    pub swing: f64,
    pub gait_elbow: f64,
    pub blade: Option<V3>,
    pub edge: Option<V3>,
    pub grip: bool,
    pub mirror: bool,
    pub fist: bool,
}
/// A class's standing feet ([right, forward] per foot, L then R), hip yaw (degrees) and lean.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stand {
    pub feet: [[f64; 2]; 2],
    pub hip_yaw: f64,
    pub lean: f64,
}
/// A class's rows: per gait (idle, walk, run, sneak) the [L, R] arms; its stand, the blade's way between a still row
/// and the run's, and its trunk at a run (degrees).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClassRows {
    pub gaits: [[Row; 2]; 4],
    pub stand: Option<Stand>,
    pub via: Option<V3>,
    pub run_turn: Option<f64>,
    pub run_lean: Option<f64>,
}
pub const IDLE: usize = 0;
pub const WALK: usize = 1;
pub const RUN: usize = 2;
pub const SNEAK: usize = 3;

fn dir(x: f64, y: f64, z: f64) -> V3 {
    norm([x, y, z])
}
fn row(flex: f64, abduct: f64, elbow: f64, twist: f64, swing: f64) -> Row {
    Row { flex, abduct, elbow, twist, swing, ..Row::default() }
}
fn bl(r: Row, blade: V3, edge: V3) -> Row {
    Row { blade: Some(blade), edge: Some(edge), ..r }
}
fn ge(r: Row, k: f64) -> Row {
    Row { gait_elbow: k, ..r }
}
fn fist(r: Row) -> Row {
    Row { fist: true, ..r }
}
fn mirror(r: Row) -> Row {
    Row { mirror: true, ..r }
}
fn grip() -> Row {
    Row { grip: true, ..Row::default() }
}
fn stand(l: [f64; 2], r: [f64; 2], hip_yaw: f64, lean: f64) -> Option<Stand> {
    Some(Stand { feet: [l, r], hip_yaw, lean })
}

/// The table (src/characters/bodyMotion/carry.js CARRY); `Clip` has none of its own and reads `Free`'s.
pub fn carry_rows(cls: CarryClass) -> &'static ClassRows {
    static T: OnceLock<[ClassRows; 7]> = OnceLock::new();
    let t = T.get_or_init(|| {
        let base = |g: [[Row; 2]; 4]| ClassRows { gaits: g, stand: None, via: None, run_turn: None, run_lean: None };
        let free_run = ge(row(8.0, 18.0, 0.0, -4.0, 1.0), 1.0);
        let free_walk = ge(row(2.0, 8.0, 12.0, 6.0, 1.0), 1.0);
        let free_sneak = row(14.0, 16.0, 40.0, 10.0, 0.6);
        let free = base([
            [row(3.0, 7.0, 10.0, 4.0, 0.0), row(3.0, 7.0, 10.0, 4.0, 0.0)],
            [free_walk, free_walk],
            [free_run, free_run],
            [free_sneak, free_sneak],
        ]);
        let one = ClassRows {
            stand: stand([0.0, 0.05], [0.02, -0.03], -6.0, 0.0),
            ..base([
                [
                    row(3.0, 8.0, 12.0, 4.0, 0.0),
                    bl(row(5.0, 21.0, 8.0, -7.0, 0.0), dir(0.26, 0.74, -0.62), dir(-0.26, -0.56, -0.78)),
                ],
                [free_walk, bl(row(5.0, 22.0, 3.0, -1.0, 0.3), dir(0.23, 0.81, -0.53), dir(-0.39, -0.42, -0.82))],
                [free_run, bl(row(8.0, 21.0, 16.0, -4.0, 0.35), dir(0.2, 0.97, -0.14), dir(-0.15, -0.11, -0.98))],
                [free_sneak, bl(row(21.0, 29.0, 54.0, -44.0, 0.2), dir(0.12, 0.98, -0.18), dir(0.8, -0.2, -0.56))],
            ])
        };
        let two = ClassRows {
            stand: stand([-0.02, 0.15], [0.04, -0.09], -16.0, 3.0),
            via: Some(dir(0.0, -0.259, 0.966)),
            run_turn: Some(-32.0),
            run_lean: Some(10.0),
            ..base([
                [grip(), bl(row(36.0, -3.0, 10.0, 52.0, 0.0), dir(-0.34, 0.89, -0.29), dir(-0.41, -0.42, -0.81))],
                [grip(), bl(row(40.0, -7.0, 11.0, 11.0, 0.12), dir(-0.34, 0.94, -0.1), dir(-0.35, -0.22, -0.91))],
                [grip(), bl(row(43.0, 10.0, 0.0, -31.0, 0.0), dir(0.8, -0.23, -0.55), dir(-0.31, 0.62, -0.72))],
                [grip(), bl(row(52.0, -2.0, 11.0, 52.0, 0.1), dir(-0.26, 0.95, 0.17), dir(-0.21, 0.12, -0.97))],
            ])
        };
        let wide_ = ClassRows {
            stand: stand([-0.02, 0.12], [0.04, -0.07], -12.0, 2.0),
            via: Some(dir(-0.259, 0.0, 0.966)),
            ..base([
                [grip(), bl(row(18.0, 10.0, 50.0, 34.0, 0.0), dir(-0.55, 0.42, 0.72), dir(0.0, 1.0, 0.0))],
                [grip(), bl(row(17.0, 12.0, 52.0, -8.0, 0.12), dir(-0.52, 0.42, 0.74), dir(0.26, 0.91, -0.34))],
                [free_run, bl(row(-2.0, 15.0, 33.0, -49.0, 0.2), dir(0.44, -0.85, -0.3), dir(-0.13, 0.27, -0.96))],
                [grip(), bl(row(21.0, 11.0, 57.0, 8.0, 0.1), dir(-0.52, 0.53, 0.67), dir(-0.06, 0.76, -0.65))],
            ])
        };
        let spear = ClassRows {
            stand: stand([-0.02, 0.14], [0.04, -0.08], -14.0, 2.0),
            ..base([
                [grip(), bl(row(11.0, 12.0, 40.0, 55.0, 0.0), dir(-0.33, 0.74, 0.58), dir(0.26, 0.66, -0.7))],
                [grip(), bl(row(3.0, 19.0, 62.0, 25.0, 0.12), dir(-0.54, 0.69, 0.49), dir(0.05, 0.61, -0.79))],
                [free_run, bl(row(-7.0, 17.0, 35.0, -21.0, 0.2), dir(0.05, 0.97, -0.23), dir(-0.09, -0.22, -0.97))],
                [grip(), bl(row(-11.0, 5.0, 67.0, -15.0, 0.1), dir(-0.29, 0.76, 0.59), dir(0.03, 0.62, -0.78))],
            ])
        };
        let pair = |r: Row| [mirror(r), r];
        let dual = ClassRows {
            stand: stand([-0.03, 0.06], [0.03, -0.04], -4.0, 0.0),
            run_lean: Some(7.0),
            via: Some(dir(0.0, 0.259, 0.966)),
            ..base([
                pair(bl(row(8.0, 23.0, 12.0, -34.0, 0.0), dir(0.24, 0.8, -0.55), dir(-0.49, -0.39, -0.78))),
                pair(bl(row(5.0, 24.0, 6.0, 28.0, 0.28), dir(0.31, 0.81, -0.51), dir(-0.38, -0.38, -0.84))),
                pair(ge(bl(row(-42.0, 10.0, 8.0, -60.0, 0.4), dir(0.55, -0.8, 0.3), dir(0.3, -0.14, -0.94)), 0.2)),
                pair(bl(row(20.0, 20.0, 30.0, -44.0, 0.15), dir(0.12, 0.98, -0.18), dir(0.26, -0.2, -0.95))),
            ])
        };
        let fists = ClassRows {
            stand: stand([0.0, 0.16], [0.03, -0.08], -18.0, 4.0),
            ..base([
                [fist(row(48.0, 18.0, 104.0, 10.0, 0.0)), fist(row(34.0, 20.0, 118.0, 12.0, 0.0))],
                [fist(row(48.0, 18.0, 102.0, 10.0, 0.1)), fist(row(34.0, 20.0, 116.0, 12.0, 0.1))],
                [fist(ge(row(14.0, 18.0, 20.0, -4.0, 1.0), 1.0)), fist(ge(row(14.0, 18.0, 20.0, -4.0, 1.0), 1.0))],
                [fist(row(46.0, 18.0, 100.0, 10.0, 0.1)), fist(row(36.0, 20.0, 112.0, 12.0, 0.1))],
            ])
        };
        [free, one, two, wide_, spear, dual, fists]
    });
    &t[if cls == CarryClass::Clip { 0 } else { cls as usize }]
}

/// The gait's four shares, summing to one: (idle, walk, run, sneak).
pub type Shares = [f64; 4];
/// The gait as the carry reads it (src/characters/bodyMotion/gait.js gaitPose): how much it moves, runs and sneaks, and the free arm's swing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GaitRead {
    pub mv: f64,
    pub run: f64,
    pub sneak: f64,
    pub arm: GaitArm,
}
/// The free arm's swing (radians), its phase (0..1), the elbow [back, front], the forward bias and the abduction.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GaitArm {
    pub swing: f64,
    pub phase: f64,
    pub elbow: [f64; 2],
    pub bias: f64,
    pub abduct: f64,
}

/// gaitShares.
pub fn gait_shares(gp: &GaitRead) -> Shares {
    let m = clamp01(gp.mv);
    let sn = clamp01(gp.sneak);
    let rn = clamp01(gp.run);
    let moving = (1.0 - sn) * m;
    [(1.0 - sn) * (1.0 - m), moving * (1.0 - rn), moving * rn, sn]
}

/// rideOf: the share of the stride's counter-turn an arm's row rides (none for a hand that holds a blade).
pub fn ride_of(r: &Row) -> f64 {
    if r.blade.is_some() {
        0.0
    } else {
        clamp01(r.swing)
    }
}

/// A row blended over the gait's shares; `grip` the share of rows whose left hand closes on the haft.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Blended {
    pub row: Row,
    pub grip: f64,
}

/// strideRide: the share of the stride's counter-turn the chest takes under a class's carry.
pub fn stride_ride(cls: CarryClass, shares: &Shares, arm_wl: f64) -> f64 {
    1.0 - clamp01(blend_row(cls, L, shares).grip) * clamp01(arm_wl)
}

fn acos(x: f64) -> f64 {
    x.acos()
}
/// Along the great circle from unit `a` to unit `b`, `t` of the way.
fn slerp_v(a: V3, b: V3, t: f64) -> V3 {
    let th = acos(js_min(1.0, js_max(-1.0, dot(a, b))));
    if th < 1e-6 {
        return a;
    }
    let s = v8math::sin(th);
    norm(add(scale(a, v8math::sin((1.0 - t) * th) / s), scale(b, v8math::sin(t * th) / s)))
}

/// blendRow: a class's arm row for one side at the gait's shares.
pub fn blend_row(cls: CarryClass, side: usize, shares: &Shares) -> Blended {
    let table = carry_rows(cls);
    let mut out = Blended::default();
    let (mut bw, mut aw) = (0.0, 0.0);
    let (mut still, mut still_edge) = ([0.0; 3], [0.0; 3]);
    for (g, &k) in shares.iter().enumerate() {
        if !(k > 0.0) {
            continue;
        }
        let r = &table.gaits[g][side];
        if r.grip {
            out.grip += k;
            continue;
        }
        aw += k;
        let o = &mut out.row;
        o.flex += r.flex * k;
        o.abduct += r.abduct * k;
        o.elbow += r.elbow * k;
        o.twist += r.twist * k;
        o.swing += r.swing * k;
        o.gait_elbow += r.gait_elbow * k;
        if let (Some(b), Some(e)) = (r.blade, r.edge) {
            bw += k;
            if g != RUN {
                for i in 0..3 {
                    still[i] += b[i] * k;
                    still_edge[i] += e[i] * k;
                }
            }
        }
        o.fist |= r.fist;
        o.mirror |= r.mirror;
    }
    if aw > 0.0 && aw < 1.0 {
        let o = &mut out.row;
        for v in [&mut o.flex, &mut o.abduct, &mut o.elbow, &mut o.twist, &mut o.swing, &mut o.gait_elbow] {
            *v /= aw;
        }
    }
    if bw > 0.0 {
        let run_row = &table.gaits[RUN][side];
        let run = if run_row.blade.is_some() && shares[RUN] > 0.0 { shares[RUN] } else { 0.0 };
        let s = run / bw;
        let o = &mut out.row;
        if s <= 0.0 {
            o.blade = Some(norm(still));
            o.edge = Some(norm(still_edge));
        } else if s >= 1.0 {
            o.blade = run_row.blade;
            o.edge = run_row.edge;
        } else {
            let (a0, a1) = (norm(still), run_row.blade.unwrap());
            o.blade = Some(match table.via {
                Some(v) => {
                    let t1 = acos(js_min(1.0, dot(a0, v)));
                    let t2 = acos(js_min(1.0, dot(v, a1)));
                    let u = s * (t1 + t2);
                    if u < t1 {
                        slerp_v(a0, v, if t1 > 0.0 { u / t1 } else { 1.0 })
                    } else {
                        slerp_v(v, a1, if t2 > 0.0 { (u - t1) / t2 } else { 1.0 })
                    }
                }
                None => slerp_v(a0, a1, s),
            });
            o.edge = Some(norm(lerp3(norm(still_edge), run_row.edge.unwrap(), s)));
        }
    }
    out
}

/// The arm built from its angles (armByAngles): the wrist, the elbow, the bones' ways, the hinge and the elbow's pole.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArmBuilt {
    pub wrist: V3,
    pub elbow: V3,
    pub upper: V3,
    pub fore: V3,
    pub hinge: V3,
    pub pole: V3,
}
/// The chest's frame the arms are built on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChestFrame {
    pub right: V3,
    pub fwd: V3,
    pub up: V3,
}

/// armByAngles: the arm for `side` off the shoulder `s` on the frame `f`, the upper arm `a` and the forearm `b` long.
pub fn arm_by_angles(side: usize, s: V3, f: &ChestFrame, a: f64, b: f64, r: &Row) -> ArmBuilt {
    let sgn = if side == R { 1.0 } else { -1.0 };
    let down = scale(f.up, -1.0);
    let rf = rot_axis_angle(f.right, r.flex * RAD);
    let ra = rot_axis_angle(f.fwd, -sgn * r.abduct * RAD);
    let upper = apply(&ra, apply(&rf, down));
    let mut hinge = apply(&ra, apply(&rf, f.right));
    hinge = apply(&rot_axis_angle(scale(upper, -1.0), sgn * r.twist * RAD), hinge);
    let fore = apply(&rot_axis_angle(hinge, js_max(0.0, r.elbow) * RAD), upper);
    let e = add(s, scale(upper, a));
    let w = add(e, scale(fore, b));
    let sw = sub(w, s);
    let ls = len(sw);
    let along = if ls > 1e-9 { scale(sw, dot(sub(e, s), sw) / (ls * ls)) } else { [0.0; 3] };
    let pole = norm(sub(sub(e, s), along));
    ArmBuilt {
        wrist: w,
        elbow: e,
        upper,
        fore,
        hinge,
        pole: if len(pole) > 0.5 { pole } else { norm(scale(f.fwd, -1.0)) },
    }
}

fn free_hand(side: usize, arm: &ArmBuilt, f: &ChestFrame, fist: bool) -> (V3, V3) {
    let sgn = if side == R { 1.0 } else { -1.0 };
    let fingers = norm(add(arm.fore, scale(f.fwd, if fist { 0.15 } else { 0.08 })));
    let inward = scale(f.right, -sgn);
    (fingers, norm(sub(inward, scale(fingers, dot(inward, fingers)))))
}

fn with_swing(side: usize, r: &Row, gp: &GaitRead) -> Row {
    let sgn = if side == R { 1.0 } else { -1.0 };
    let swing = gp.arm.swing * sgn * r.swing;
    let fwd_share = (v8math::cos(2.0 * std::f64::consts::PI * gp.arm.phase) * sgn + 1.0) / 2.0;
    let gait_elbow = lerp(gp.arm.elbow[0], gp.arm.elbow[1], fwd_share);
    let k = clamp01(r.gait_elbow);
    Row {
        flex: r.flex + swing / RAD + (gp.arm.bias / RAD) * r.swing,
        elbow: lerp(r.elbow, gait_elbow, k),
        abduct: lerp(r.abduct, gp.arm.abduct / RAD, k),
        ..*r
    }
}

/// turnAbout: a hand request turned by `m` about the point `s`.
pub fn turn_about(h: &HandReq, s: V3, m: &M3) -> HandReq {
    let pt = |p: V3| add(s, apply(m, sub(p, s)));
    let way = |d: Option<V3>| d.map(|d| apply(m, d));
    HandReq {
        at: h.at.map(pt),
        fingers: way(h.fingers),
        palm: way(h.palm),
        pole: way(h.pole),
        grip: h.grip.map(pt),
        frame: h.frame.map(|f| WeaponWays { blade: apply(m, f.blade), edge: apply(m, f.edge), flat: apply(m, f.flat) }),
        ..*h
    }
}

/// mirrorRequest: a hand request mirrored across the plane through `c` with normal `n` (its grip and frame kept).
pub fn mirror_request(h: &HandReq, c: V3, n: V3) -> HandReq {
    HandReq {
        at: h.at.map(|p| add(c, reflect(sub(p, c), n))),
        fingers: h.fingers.map(|v| reflect(v, n)),
        palm: h.palm.map(|v| reflect(v, n)),
        pole: h.pole.map(|v| reflect(v, n)),
        ..*h
    }
}

/// How far the haft hand may slide (hafHand's `slide`): the left shoulder, the left arm's length, the haft's span.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slide {
    pub shoulder: V3,
    pub reach: f64,
    pub range: [f64; 2],
}

/// hafHand: the left hand on the right's haft, `along` arm lengths up the blade (or the nearest point the arm reaches).
pub fn haf_hand(
    right: &HandReq,
    right_grip: V3,
    ways: &WeaponWays,
    along: f64,
    arm: f64,
    slide: Option<&Slide>,
) -> HandReq {
    let b = norm(ways.blade);
    let n = norm(ways.flat);
    let req = mirror_request(right, right_grip, n);
    let at0 = req.at.unwrap_or([f64::NAN; 3]);
    let mut a = along;
    if let Some(sl) = slide.filter(|_| arm > 0.0) {
        let [lo, hi] = sl.range;
        let rr = sl.reach * 0.98;
        let d = sub(at0, sl.shoulder);
        let bd = dot(b, d);
        let disc = bd * bd - (dot(d, d) - rr * rr);
        let clamp_to = |x: f64| js_min(hi, js_max(lo, x));
        if disc >= 0.0 {
            let x1 = (-bd - disc.sqrt()) / arm;
            let x2 = (-bd + disc.sqrt()) / arm;
            let (in_lo, in_hi) = (js_max(lo, x1), js_min(hi, x2));
            a = if in_lo <= in_hi { js_min(in_hi, js_max(in_lo, along)) } else { clamp_to(-bd / arm) };
        } else {
            a = clamp_to(-bd / arm);
        }
    }
    HandReq { at: Some(add(at0, scale(b, a * arm))), along: Some(a), ..req }
}

/// trunkPush: how far along `fwd` the haft hand's wrist must move to stand `clear` off the trunk's line `a`..`c`.
pub fn trunk_push(at: V3, a: V3, c: V3, fwd: V3, clear: f64) -> f64 {
    let ab = sub(c, a);
    let u = norm(ab);
    let t = js_max(0.0, js_min(1.0, dot(sub(at, a), ab) / dot(ab, ab)));
    let v = sub(at, add(a, scale(ab, t)));
    if len(v) >= clear {
        return 0.0;
    }
    let f = sub(fwd, scale(u, dot(fwd, u)));
    let (ff, vf) = (dot(f, f), dot(v, f));
    if ff < 1e-9 {
        return 0.0;
    }
    js_max(0.0, (-vf + js_max(0.0, vf * vf - ff * (dot(v, v) - clear * clear)).sqrt()) / ff)
}

/// HELD-STEADY: the rig rotation that takes the chest back off the stride's wave, and the share it was laid with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Steady {
    pub turn: M3,
    pub ride: f64,
}

/// The carry's hands this frame: [L, R] climb hand requests (None where the clip keeps the arm) and the right
/// hand's grip.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CarryHands {
    pub hands: [Option<HandReq>; 2],
    pub grip: [Option<V3>; 2],
}

/// carryHands, on the frame the trunk now stands in. `arm_w` how far each arm is the layer's; `shares` the gait's
/// (None: read off `gp`).
pub fn carry_hands(
    cls: CarryClass,
    gp: &GaitRead,
    ctx: &ArmCtx,
    arm_w: [f64; 2],
    shares: Option<Shares>,
    steady: Option<&Steady>,
) -> CarryHands {
    let mut out = CarryHands::default();
    if cls == CarryClass::Clip {
        return out;
    }
    let (body, mats, frames): (_, _, &Frames) = (ctx.body, ctx.mats, ctx.frames);
    let f = ChestFrame { right: frames.right, fwd: frames.fwd, up: frames.up };
    let shares = shares.unwrap_or_else(|| gait_shares(gp));
    let sh = |s: usize| frames.shoulder[s].unwrap_or([f64::NAN; 3]);
    let c = scale(add(sh(L), sh(R)), 0.5);
    let held = |req: Option<HandReq>, s: V3, r: &Row| -> Option<HandReq> {
        let k = match steady {
            Some(st) if st.ride > 1e-6 => clamp01(1.0 - ride_of(r) / st.ride),
            _ => 0.0,
        };
        match (req, steady) {
            (Some(q), Some(st)) if k > 1e-6 => {
                Some(turn_about(&q, s, &if k < 1.0 - 1e-9 { rot_fraction(&st.turn, k) } else { st.turn }))
            }
            _ => req,
        }
    };
    let at = |r: Option<i32>| r.and_then(|r| mats.get(&r)).map(|m| m.t).unwrap_or([0.0; 3]);
    for side in [R, L] {
        if !(arm_w[side] > 0.0) {
            continue;
        }
        let bl = blend_row(cls, side, &shares);
        if bl.grip >= 1.0 - 1e-9 {
            continue;
        }
        let r = with_swing(side, &bl.row, gp);
        let s = sh(side);
        let limb = &body.bones.sides[side];
        let a = len(sub(at(limb.fore), at(limb.upper)));
        let b = len(sub(at(limb.hand), at(limb.fore)));
        if let (Some(rb), Some(re)) = (r.blade, r.edge) {
            if r.mirror && side == L {
                let arm = arm_by_angles(R, add(c, reflect(sub(s, c), f.right)), &f, a, b, &r);
                let ask = GripAsk {
                    wrist: Some(arm.wrist),
                    blade: apply(&frames.chest, rb),
                    edge: apply(&frames.chest, re),
                    pole: Some(arm.pole),
                    w: Some(arm_w[L]),
                    grip: None,
                };
                let req = grip_request(mats, body, R, body.wb, &ask);
                out.hands[L] = held(req.map(|q| mirror_request(&q, c, f.right)), s, &r);
                continue;
            }
        }
        let arm = arm_by_angles(side, s, &f, a, b, &r);
        if let (Some(rb), Some(re), true) = (r.blade, r.edge, side == R) {
            let ask = GripAsk {
                wrist: Some(arm.wrist),
                blade: apply(&frames.chest, rb),
                edge: apply(&frames.chest, re),
                pole: Some(arm.pole),
                w: Some(arm_w[R]),
                grip: None,
            };
            let req = held(grip_request(mats, body, R, body.wb, &ask), s, &r);
            out.hands[R] = req;
            if let Some(q) = req {
                out.grip[R] = q.grip;
            }
            continue;
        }
        let (fingers, palm) = free_hand(side, &arm, &f, r.fist);
        let req = HandReq {
            at: Some(arm.wrist),
            fingers: Some(fingers),
            palm: Some(palm),
            pole: Some(arm.pole),
            w: Some(arm_w[side]),
            ..HandReq::default()
        };
        out.hands[side] = held(Some(req), s, &r);
    }
    let l_row = blend_row(cls, L, &shares);
    if let (true, Some(rq), Some(g), Some(along), Some(range), true) =
        (l_row.grip > 0.0, out.hands[R], out.grip[R], two_hand_grip(cls), two_hand_haft(cls), arm_w[L] > 0.0)
    {
        if let Some(ways) = rq.frame {
            let slide = Slide { shoulder: sh(L), reach: body.arms[L], range };
            let mut haf = haf_hand(&rq, g, &ways, along, body.arm, Some(&slide));
            haf.w = Some(arm_w[L]);
            haf.pole = Some(norm(add(scale(f.right, -0.55), add(scale(f.up, -0.75), scale(f.fwd, 0.45)))));
            let k = clamp01(l_row.grip);
            out.hands[L] = match out.hands[L] {
                Some(l) if k < 1.0 - 1e-9 => blend_hand(Some(&l), Some(&haf), k * k * (3.0 - 2.0 * k)),
                _ => Some(haf),
            };
        }
    }
    out
}

/// blendHand: two hand requests blended `t` of the way from `a` to `b` - the wrist along the line, the hand's frame and
/// the elbow's way along the least rotation between the two. A missing end fades the other by its weight.
pub fn blend_hand(a: Option<&HandReq>, b: Option<&HandReq>, t: f64) -> Option<HandReq> {
    let Some(a) = a else {
        return b.filter(|_| t > 0.0).map(|b| HandReq { w: Some(b.w.unwrap_or(1.0) * t), ..*b });
    };
    let Some(b) = b.filter(|_| t > 0.0) else { return Some(*a) };
    if t >= 1.0 {
        return Some(*b);
    }
    let mut fingers = b.fingers.or(a.fingers);
    let mut palm = b.palm.or(a.palm);
    match (a.fingers, b.fingers, a.palm, b.palm) {
        (Some(af), Some(bf), Some(ap), Some(bp)) => {
            let frame = |f: V3, p: V3| {
                let x = norm(f);
                let z = norm(cross(x, p));
                from_columns(x, cross(z, x), z)
            };
            let ra = frame(af, ap);
            let q = rot_fraction(&mul64(&frame(bf, bp), &transpose_wide(&ra)), t);
            let naf = norm(af);
            fingers = Some(apply(&q, naf));
            palm = Some(apply(&q, norm(sub(ap, scale(naf, dot(ap, naf))))));
        }
        (Some(af), Some(bf), _, _) => {
            fingers = Some(apply(&rot_fraction(&rot_from_to(norm(af), norm(bf)), t), norm(af)));
        }
        _ => {}
    }
    let pole = match (a.pole, b.pole) {
        (Some(ap), Some(bp)) => Some(apply(&rot_fraction(&rot_from_to(norm(ap), norm(bp)), t), norm(ap))),
        _ => b.pole.or(a.pole),
    };
    Some(HandReq {
        at: Some(lerp3(a.at.unwrap_or([f64::NAN; 3]), b.at.unwrap_or([f64::NAN; 3]), t)),
        fingers,
        palm,
        pole,
        w: Some(lerp(a.w.unwrap_or(1.0), b.w.unwrap_or(1.0), t)),
        ..*a
    })
}

fn transpose_wide(m: &[f64; 9]) -> [f64; 9] {
    [m[0], m[3], m[6], m[1], m[4], m[7], m[2], m[5], m[8]]
}
