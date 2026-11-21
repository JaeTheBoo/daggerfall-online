//! Port of src/render/armoryPass.js: the Aura Armory's pass. Each worn piece is drawn on its part of the body, over
//! whatever body is shown: tubes round a limb or the brow, decals on the chest, cards for embers and motes, placed at a
//! pose's points (`armory_pose.rs`). Added light, depth-tested and never written, fogged, drawn after the opaque world
//! beside the auras; the Insignia Armlet alone covers what is behind it. On a sprite every point is lifted toward the
//! eye (the card law). One pipeline a piece, as the JS builds one program a piece; every rate is whole over the auras'
//! clock. Cosmetic: who wears what is the account service's word; this only draws it.
//!
//! Not ported (named): the Insignia Armlet's crest picture (ui/guild/guildCrestArt.js paintCrest), so the armlet draws
//! its band and glow alone as the JS does where no crest is painted, in its default colours; the travel view's focus
//! and the jungle haze in the fog.

use crate::armory_pose::{pose_at, pose_world, Limbs, Pose};
use crate::aura_ring::aura_clock;
use crate::renderer::{buffer, pipeline, shader, uniform_group, uniform_layout, PipeDesc};

/// A tube's steps round and along; a spur's six sides; the most cards a draw floats; the footfall embers a wearer keeps.
pub const ARMORY_ROUND: u32 = 32;
pub const ARMORY_ALONG: u32 = 6;
pub const ARMORY_SPIKE_ROUND: u32 = 6;
pub const ARMORY_CARDS: u32 = 12;
pub const ARMORY_TRAIL: usize = 8;
/// The card law: how far toward the eye a sprite's piece is lifted (m).
pub const ARMORY_LIFT_M: f64 = 0.035;
/// Past this from the eye a wearer's pieces draw without their embers and motes; past ARMORY_RANGE_M none; at most
/// ARMORY_DRAW_MAX wearers a frame, nearest first.
pub const ARMORY_DETAIL_M: f64 = 25.0;
pub const ARMORY_RANGE_M: f64 = 60.0;
pub const ARMORY_DRAW_MAX: usize = 24;
/// A footfall ember's life (s) and the stride that leaves one (m, at a pose's scale).
pub const ARMORY_EMBER_S: f64 = 2.5;
pub const ARMORY_STRIDE_M: f64 = 0.8;

/// src/net/armoryLaw.js ARMORY_SLOTS and ARMORY_PIECES (key, slot index, code), in the catalogue's order: a piece's
/// index is its pipeline's PIECE.
pub const ARMORY_SLOTS: [&str; 5] = ["head", "torso", "arms", "legs", "weapon"];
pub const ARMORY_PIECES: [(&str, usize, char); 12] = [
    ("burningcrown", 0, 'a'),
    ("emberheart", 1, 'a'),
    ("ashbound", 2, 'a'),
    ("cinderstride", 3, 'a'),
    ("breachbrand", 4, 'a'),
    ("eternalhalo", 0, 'b'),
    ("eternalsigil", 1, 'b'),
    ("eternalarmlets", 2, 'b'),
    ("eternalgreaves", 3, 'b'),
    ("eternaledge", 4, 'b'),
    ("insigniaarmlet", 2, 'c'),
    ("crystalspurs", 2, 'd'),
];
const ARMLET: usize = 10;
const WEAPON: usize = 4;
/// WOLF-KIT: the slots still worn turned beast (torso, arms, legs).
const BEAST_SLOTS: [usize; 3] = [1, 2, 3];

/// armoryKitPieces: a kit's piece (its index) by slot; a kit that is not one reads all empty.
pub fn armory_kit_pieces(kit: &str) -> [Option<usize>; 5] {
    let chars: Vec<char> = kit.chars().collect();
    let at = |slot: usize, c: char| ARMORY_PIECES.iter().position(|p| p.1 == slot && p.2 == c);
    let ok = chars.len() == 5
        && chars.iter().enumerate().all(|(s, &c)| c == '0' || at(s, c).is_some())
        && chars.iter().any(|&c| c != '0');
    let mut out = [None; 5];
    if ok {
        for (s, &c) in chars.iter().enumerate() {
            out[s] = at(s, c);
        }
    }
    out
}

/// The head pieces' measures (ARMORY_HEAD): the crown's brow, band, round, flames and their tip; the halo's lift, round,
/// tilt, motes' orbit, bob and size.
const CROWN: [f64; 5] = [0.015, 0.05, 0.13, 0.27, 0.075];
const HALO: [f64; 6] = [0.05, 0.165, 0.3, 1.12, 0.03, 0.013];
/// ARMORY_ARMLET: at, tall, r, size, off, halo, lift.
const ARMLET_M: [f64; 7] = [crate::armory_pose::ARM_BAND_AT, 0.07, 0.066, 0.058, 0.004, 0.09, 0.03];
/// ARMORY_SPURS: upper arm (true) or forearm, at, len, r, turn, lean.
const SPURS: [(bool, f64, f64, f64, f64, f64); 5] = [
    (true, 0.28, 0.08, 0.018, 0.1, 0.7),
    (true, 0.55, 0.11, 0.022, 0.65, 0.55),
    (true, 0.8, 0.065, 0.015, -0.5, 0.85),
    (false, 0.3, 0.095, 0.019, 0.35, 0.6),
    (false, 0.62, 0.07, 0.016, -0.3, 0.8),
];
const SPUR_ROOT: f64 = 0.045;
/// ARM_HIDDEN_SIN: half an eighth of a turn's sine.
pub fn arm_hidden_sin() -> f64 {
    (std::f64::consts::PI / 8.0).sin()
}

/// A draw's mesh: a tube round a segment, camera-facing cards, a decal on a surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mesh {
    Tube = 0,
    Cards = 1,
    Decal = 2,
}

/// One draw of a piece (armoryDraws' entries).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArmoryDraw {
    pub mesh: Mesh,
    pub part: i32,
    pub a: [f64; 3],
    pub b: [f64; 3],
    pub n: [f64; 3],
    pub u: [f64; 3],
    pub r: [f64; 2],
    pub size: f64,
    pub count: u32,
    pub face: f64,
    pub gain: f64,
    pub spike: bool,
    /// A sprite's arm piece kept where clip.xyz . p + clip.w >= 0.
    pub clip: Option<[f64; 4]>,
}

/// armoryPass.js `armletColours` with no arms: the field's and the ink's greys.
pub const ARMLET_PLAIN: [[f32; 3]; 2] = [[0.9; 3], [0.54; 3]];

/// One wearer as the pass reads it: feet, facing, kit, pose, seed, kindling, a rider's fold, a beast's turn, the
/// smoothed velocity and the footfall embers ([x, y, z, born], born < 0 for none).
#[derive(Clone, Debug, PartialEq)]
pub struct ArmoryWearer {
    pub at: [f64; 3],
    pub yaw: f64,
    pub kit: String,
    pub pose: Pose,
    pub seed: f64,
    pub kindle: f64,
    pub mounted: bool,
    pub torn: bool,
    pub vel: [f64; 3],
    pub trail: [[f64; 4]; ARMORY_TRAIL],
    /// Its own first person: no body piece is drawn.
    pub at_head: bool,
    /// The Insignia Armlet's field and ink (armoryPass.js `armletColours`); None: the plain armlet's.
    pub armlet: Option<[[f32; 3]; 2]>,
}

impl Default for ArmoryWearer {
    fn default() -> ArmoryWearer {
        ArmoryWearer {
            at: [0.0; 3],
            yaw: 0.0,
            kit: String::new(),
            pose: Pose::default(),
            seed: 0.0,
            kindle: 1.0,
            mounted: false,
            torn: false,
            vel: [0.0; 3],
            trail: [[0.0, 0.0, 0.0, -1.0]; ARMORY_TRAIL],
            at_head: false,
            armlet: None,
        }
    }
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: [f64; 3], b: [f64; 3], k: f64) -> [f64; 3] {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}
fn unit(a: [f64; 3]) -> [f64; 3] {
    let l = a[0].hypot(a[1]).hypot(a[2]);
    let l = if l > 0.0 { l } else { 1.0 };
    a.map(|v| v / l)
}
fn mix(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
fn sign_or_1(v: f64) -> f64 {
    if v > 0.0 {
        1.0
    } else if v < 0.0 {
        -1.0
    } else {
        1.0
    }
}
const UP: [f64; 3] = [0.0, 1.0, 0.0];

/// armSide: the side of the pose a body's `left` (or right) arm is - 0 the pose's L points, 1 its R - or None where the
/// picture hides it.
pub fn arm_side(pose: &Pose, fwd: [f64; 3], chest: [f64; 3], eye: [f64; 3], left: bool) -> Option<usize> {
    let own = if left { 0 } else { 1 };
    if !pose.card {
        return Some(own);
    }
    let (ex, ez) = (eye[0] - chest[0], eye[2] - chest[2]);
    let l = ex.hypot(ez);
    let l = if l > 0.0 { l } else { 1.0 };
    let ahead = (ex * fwd[0] + ez * fwd[2]) / l;
    let away = if left { 1.0 } else { -1.0 } * (ex * fwd[2] - ez * fwd[0]) / l;
    let hid = arm_hidden_sin();
    if away > hid && (ahead < 0.0 || (pose.arms_turned && ahead < hid)) {
        return None;
    }
    if pose.arms_turned {
        return Some(own);
    }
    Some(if (ahead > 0.0) == left { 1 } else { 0 })
}

/// armWornSide: armSide's, and on a card none on an arm never read clear of the body while the eye stands to the
/// body's other side.
pub fn arm_worn_side(pose: &Pose, fwd: [f64; 3], chest: [f64; 3], eye: [f64; 3], left: bool) -> Option<usize> {
    let side = arm_side(pose, fwd, chest, eye, left)?;
    let banded = pose.bands.is_some_and(|b| b[side].is_some());
    if !pose.card || pose.arms_turned || banded {
        return Some(side);
    }
    let (x, z) = (eye[0] - chest[0], eye[2] - chest[2]);
    let reach = x.hypot(z);
    let reach = if reach > 0.0 { reach } else { 1.0 };
    let away = if left { 1.0 } else { -1.0 } * (x * fwd[2] - z * fwd[0]) / reach;
    (away <= arm_hidden_sin()).then_some(side)
}

/// armClip: a sprite's arm piece stops at its arm's inner edge - [n, d], kept where n.p + d >= 0; None with the eye on
/// that line.
pub fn arm_clip(
    shoulder: [f64; 3],
    elbow: [f64; 3],
    half: f64,
    chest: [f64; 3],
    right: [f64; 3],
    eye: [f64; 3],
) -> Option<[f64; 4]> {
    let mid = mix(shoulder, elbow, 0.5);
    let way = sign_or_1((chest[0] - mid[0]) * right[0] + (chest[2] - mid[2]) * right[2]);
    let edge = [shoulder[0] + right[0] * way * half, shoulder[1], shoulder[2] + right[2] * way * half];
    let down = sub(elbow, shoulder);
    let te = sub(edge, eye);
    let n = [down[1] * te[2] - down[2] * te[1], down[2] * te[0] - down[0] * te[2], down[0] * te[1] - down[1] * te[0]];
    let len = n[0].hypot(n[1]).hypot(n[2]);
    if len <= 1e-9 || len.is_nan() {
        return None;
    }
    let tm = sub(mid, eye);
    let side = if n[0] * tm[0] + n[1] * tm[1] + n[2] * tm[2] >= 0.0 { 1.0 / len } else { -1.0 / len };
    let n = n.map(|v| v * side);
    Some([n[0], n[1], n[2], -(n[0] * eye[0] + n[1] * eye[1] + n[2] * eye[2])])
}

/// The upper arm as its picture paints it (armoryDraws' upperArm).
struct UpperArm {
    side: usize,
    sh: [f64; 3],
    el: [f64; 3],
    mid: Option<[f64; 3]>,
    sh0: [f64; 3],
    el0: [f64; 3],
    /// A side view's arm laid toward the eye (flank's `back` across the card), None otherwise.
    flank_back: Option<f64>,
    banded: bool,
    k: f64,
    clip: Option<[f64; 4]>,
}

/// armoryDraws: what piece `piece` (its index) draws on wearer `w` this frame, `eye` the camera, `near` whether its
/// embers and motes are drawn, `right` the billboard's right (a sprite's points stand off it).
pub fn armory_draws(
    piece: usize,
    w: &ArmoryWearer,
    eye: [f64; 3],
    near: bool,
    right: Option<[f64; 3]>,
) -> Vec<ArmoryDraw> {
    let pose = &w.pose;
    let s = if pose.scale > 0.0 { pose.scale } else { 1.0 };
    let at = w.at;
    let yaw = if w.yaw.is_finite() { w.yaw } else { 0.0 };
    let card_right = if pose.card { right } else { None };
    let pt = |n: &str| pose_world(pose, n, at, yaw, card_right);
    let fwd = [yaw.sin(), 0.0, yaw.cos()];
    let floor = if pose.card { 0.0 } else { 0.35 };
    let facing = |p: [f64; 3], n: [f64; 3]| {
        let e = unit(sub(eye, p));
        ((n[0] * e[0] + n[1] * e[1] + n[2] * e[2]) * 1.6 + floor).clamp(0.0, 1.0)
    };
    let mut out: Vec<ArmoryDraw> = Vec::new();
    let base = ArmoryDraw {
        mesh: Mesh::Tube,
        part: 0,
        a: [0.0; 3],
        b: [0.0; 3],
        n: fwd,
        u: UP,
        r: [0.0; 2],
        size: 0.0,
        count: 0,
        face: 1.0,
        gain: 1.0,
        spike: false,
        clip: None,
    };
    let tube = |out: &mut Vec<ArmoryDraw>, part: i32, a: [f64; 3], b: [f64; 3], r0: f64, r1: f64| {
        out.push(ArmoryDraw { part, a, b, r: [r0 * s, r1 * s], ..base });
    };
    #[allow(clippy::too_many_arguments)]
    let cards = |out: &mut Vec<ArmoryDraw>,
                 part: i32,
                 count: u32,
                 a: [f64; 3],
                 b: [f64; 3],
                 u: [f64; 3],
                 r: [f64; 2],
                 size: f64,
                 face: f64,
                 gain: f64,
                 always: bool| {
        if near || always {
            out.push(ArmoryDraw { mesh: Mesh::Cards, part, a, b, u, r, size, count, face, gain, ..base });
        }
    };
    let decal = |out: &mut Vec<ArmoryDraw>, part: i32, a: [f64; 3], n: [f64; 3], size: f64, face: f64| {
        out.push(ArmoryDraw { mesh: Mesh::Decal, part, a, b: a, n, size, face, ..base });
    };
    let Some(&(key, slot, _)) = ARMORY_PIECES.get(piece) else { return out };
    if pose.sunk && slot != 0 {
        return out;
    }
    if w.mounted && slot == 3 {
        return out;
    }
    let full = pose.limbs == Limbs::Full;
    let speed = (w.vel[0].hypot(w.vel[2]) / 4.0).min(1.0);
    let head = pt("head");
    let up = unit(sub(head, pt("neck")));
    let chest_z = f64::from(pose.pts[pose_at("chest") + 2]);
    let lr = ["L", "R"];
    let upper_arm = |left: bool, r0: f64| -> Option<UpperArm> {
        let side = arm_worn_side(pose, fwd, pt("chest"), eye, left)?;
        let (sh0, el0) = (pt(&format!("sh{}", lr[side])), pt(&format!("el{}", lr[side])));
        let (mut sh, mut el, mut mid) = (sh0, el0, None);
        let band = right.filter(|_| pose.card).and_then(|_| pose.bands.and_then(|b| b[side]));
        let flank = right.filter(|_| pose.card && pose.arms_turned).and(pose.flank);
        let mut flank_back = None;
        if let (Some(b), Some(rt)) = (band, right) {
            let m = [at[0] + rt[0] * b.dx, at[1] + b.y, at[2] + rt[2] * b.dx];
            let dy = el[1] - sh[1];
            let on = mix(sh, el, (m[1] - sh[1]) / if dy != 0.0 { dy } else { 1.0 });
            let off = [m[0] - on[0], 0.0, m[2] - on[2]];
            sh = add(sh, off, 1.0);
            el = add(el, off, 1.0);
            mid = Some(m);
        } else if let (Some(f), Some(rt)) = (flank, right) {
            let back = if fwd[0] * rt[0] + fwd[2] * rt[2] < 0.0 { f.hi } else { f.lo };
            flank_back = Some(back);
            sh = on_arm(sh0, at, rt, back, eye);
            el = on_arm(el0, at, rt, back, eye);
        }
        let k = band.map_or(1.0, |b| b.w / (2.0 * r0 * s));
        let chest_on = add(pt("chest"), fwd, -chest_z);
        let clip = right.filter(|_| pose.card).and_then(|rt| arm_clip(sh, el, k * r0 * s, chest_on, rt, eye));
        Some(UpperArm { side, sh, el, mid, sh0, el0, flank_back, banded: band.is_some(), k, clip })
    };
    let along = |u: &UpperArm, t: f64| match (u.flank_back, u.banded, right) {
        (Some(back), false, Some(rt)) => on_arm(mix(u.sh0, u.el0, t), at, rt, back, eye),
        _ => mix(u.sh, u.el, t),
    };
    let clipped = |out: &mut Vec<ArmoryDraw>, from: usize, clip: Option<[f64; 4]>| {
        if clip.is_some() {
            out[from..].iter_mut().for_each(|d| d.clip = clip);
        }
    };
    match key {
        "burningcrown" => {
            let [brow_m, band, r_m, flame, tip] = CROWN;
            let brow = add(head, up, brow_m * s);
            let top = add(brow, up, band * s);
            tube(&mut out, 0, brow, top, r_m, 0.133);
            tube(&mut out, 2, add(top, up, -0.005 * s), add(top, up, flame * s), 0.133, tip);
            cards(&mut out, 2, 10, top, top, up, [r_m * s, flame * s], 0.0, 1.0, 1.0, false);
        }
        "eternalhalo" => {
            let [lift, r_m, tilt, ..] = HALO;
            let axis = unit(add(up, fwd, -tilt));
            let c = add(pt("crown"), up, lift * s);
            let r = r_m * s;
            tube(&mut out, 0, add(c, axis, -0.012 * s), add(c, axis, 0.012 * s), r_m, r_m);
            cards(&mut out, 1, 1, add(c, fwd, r), c, axis, [r, 0.0], 0.075 * s, 1.0, 1.0, true);
            cards(&mut out, 2, 8, c, c, axis, [r, 0.0], 0.0, 1.0, 1.0, false);
        }
        "emberheart" | "eternalsigil" => {
            // on a card a depth along the facing is laid on the eye's line through the picture's chest
            let on_card = |z: f64| {
                let painted = add(pt("chest"), fwd, -chest_z);
                let e = unit(sub(eye, painted));
                add(painted, e, z * (fwd[0] * e[0] + fwd[2] * e[2]))
            };
            let chest = if pose.card { on_card(chest_z) } else { pt("chest") };
            let f = facing(chest, fwd);
            let heart = key == "emberheart";
            decal(&mut out, 0, chest, fwd, if heart { 0.14 } else { 0.12 } * s, f);
            cards(&mut out, 1, 1, chest, chest, UP, [0.0; 2], if heart { 0.3 } else { 0.2 } * s, f, 1.0, true);
            if heart {
                cards(&mut out, 2, 8, chest, chest, UP, [0.0; 2], 0.0, f, 1.0, false);
            } else {
                let back = if pose.card {
                    back_on_card(pose, on_card(chest_z - 0.24 * s), fwd, pt("chest"), eye, right, s)
                } else {
                    add(chest, fwd, -(if pose.back > 0.0 { pose.back } else { 0.27 * s }))
                };
                let nb = [-fwd[0], 0.0, -fwd[2]];
                decal(&mut out, 0, back, nb, 0.13 * s, facing(back, nb));
            }
        }
        "ashbound" | "eternalarmlets" => {
            let ash = key == "ashbound";
            for left in [true, false] {
                let from = out.len();
                let Some(u) = upper_arm(left, if ash { 0.06 } else { 0.064 }) else { continue };
                let a = if pose.arm > 0.0 { pose.arm } else { 1.0 };
                let (sh, el, k) = (u.sh, u.el, u.k * a);
                let wa = pt(&format!("wa{}", lr[u.side]));
                if ash {
                    tube(&mut out, 0, sh, el, 0.065 * k, 0.056 * k);
                    if full {
                        tube(&mut out, 0, el, wa, 0.054 * a, 0.046 * a);
                    }
                    let end = if full { wa } else { el };
                    cards(&mut out, 1, 8, sh, end, UP, [0.06 * s * k, 0.0], 0.0, 1.0, 1.0, false);
                } else {
                    // a band's flames rise off it: each tube runs from its lower edge up the arm
                    let d = unit(sub(el, sh));
                    let mid = u.mid.unwrap_or_else(|| along(&u, 0.45));
                    tube(&mut out, 0, add(mid, d, 0.03 * k * s), add(mid, d, -0.08 * k * s), 0.062 * k, 0.066 * k);
                    let (lo, hi) = (add(mid, d, 0.03 * k * s), add(mid, d, -0.03 * k * s));
                    cards(&mut out, 1, 8, lo, hi, d, [0.07 * k * s, 0.0], 0.0, 1.0, speed, false);
                    if full {
                        let dw = unit(sub(wa, el));
                        let cuff = mix(el, wa, 0.82);
                        tube(&mut out, 0, add(cuff, dw, 0.025 * s), add(cuff, dw, -0.06 * s), 0.056 * a, 0.06 * a);
                    }
                }
                clipped(&mut out, from, u.clip);
            }
        }
        "cinderstride" | "eternalgreaves" => {
            let cinder = key == "cinderstride";
            for side in lr {
                // a wolf stands on its toes: its greaves on the long shank from the hock down
                let hock = pt(&format!("ft{side}"));
                let ft = if pose.hock { [hock[0], at[1] + 0.1 * s, hock[2]] } else { add(hock, UP, -0.06 * s) };
                let kn = if pose.hock { hock } else { pt(&format!("kn{side}")) };
                tube(&mut out, 0, ft, kn, 0.088, 0.07);
                let gain = if cinder { 0.4 + 0.6 * speed } else { speed };
                cards(&mut out, if cinder { 2 } else { 1 }, 8, ft, kn, UP, [0.08 * s, 0.0], 0.0, 1.0, gain, false);
            }
            if cinder {
                cards(&mut out, 1, ARMORY_TRAIL as u32, at, at, UP, [0.0; 2], 0.0, 1.0, 1.0, false);
            }
        }
        "crystalspurs" => {
            let chest = pt("chest");
            for left in [true, false] {
                let from = out.len();
                let Some(u) = upper_arm(left, SPUR_ROOT) else { continue };
                let (sh, el) = (u.sh, u.el);
                let wa = pt(&format!("wa{}", lr[u.side]));
                let lat = sub(sh, chest);
                for (k, &(upper, p_at, len, r, turn, lean)) in SPURS.iter().enumerate() {
                    if !upper && !full {
                        continue;
                    }
                    let (a, b) = if upper { (sh, el) } else { (el, wa) };
                    let d = unit(sub(b, a));
                    let on = if upper { along(&u, p_at) } else { mix(a, b, p_at) };
                    let flat = [lat[0], 0.0, lat[2]];
                    let al = flat[0] * d[0] + flat[2] * d[2];
                    let outward = unit(sub(flat, d.map(|v| v * al)));
                    let back = [-fwd[0], 0.0, -fwd[2]];
                    let dir = unit(add(add(outward, back, turn.tan()), d, lean));
                    let root = add(on, dir, SPUR_ROOT * if upper { u.k } else { 1.0 } * s);
                    let part = k as i32;
                    out.push(ArmoryDraw {
                        part,
                        a: root,
                        b: add(root, dir, len * s),
                        r: [r * s, 0.0015 * s],
                        spike: true,
                        ..base
                    });
                }
                clipped(&mut out, from, u.clip);
            }
        }
        "insigniaarmlet" => {
            let [_, tall, r, size, off, halo, _] = ARMLET_M;
            let Some(u) = upper_arm(true, r) else { return out };
            let (sh, el, k) = (u.sh, u.el, u.k);
            let d = unit(sub(el, sh));
            let up = d.map(|v| -v);
            let mid = u.mid.unwrap_or_else(|| along(&u, ARMLET_M[0]));
            tube(&mut out, 0, add(mid, d, tall * k / 2.0 * s), add(mid, d, -tall * k / 2.0 * s), r * k, r * k * 1.04);
            // out from the body: its own left, toward whichever side this shoulder stands, square to the arm
            let lat = sub(sh, pt("chest"));
            let left = [-fwd[2], 0.0, fwd[0]];
            let way = sign_or_1(lat[0] * left[0] + lat[2] * left[2]);
            let side0 = [left[0] * way, 0.0, left[2] * way];
            let al = side0[0] * d[0] + side0[2] * d[2];
            let outward = unit(sub(side0, d.map(|v| v * al)));
            let n = if pose.card { unit(sub(eye, mid)) } else { unit(add(outward, fwd, 0.35)) };
            let on = add(mid, n, r * k * s);
            let f = facing(on, n);
            let glow = ArmoryDraw {
                mesh: Mesh::Decal,
                part: 2,
                a: add(on, n, off / 2.0 * s),
                b: on,
                n,
                u: up,
                size: halo * k * s,
                face: f,
                ..base
            };
            out.push(glow);
            out.push(ArmoryDraw { part: 1, a: add(on, n, off * s), size: size * k * s, ..glow });
            clipped(&mut out, 0, u.clip);
        }
        _ => {} // the weapon's pieces are the weapon glow's, never drawn here
    }
    out
}

/// A side view's arm point laid toward the eye as far as that arm stands (upperArm's onArm).
fn on_arm(p: [f64; 3], at: [f64; 3], right: [f64; 3], back: f64, eye: [f64; 3]) -> [f64; 3] {
    let card = [at[0] + right[0] * back, p[1], at[2] + right[2] * back];
    let e = unit(sub(eye, card));
    add(card, e, (p[0] - at[0]) * e[0] + (p[2] - at[2]) * e[2])
}

/// The Sigil's back on a card: mid-way between the chest's far edge and the near arm's inner edge (backOnCard).
fn back_on_card(
    pose: &Pose,
    point: [f64; 3],
    fwd: [f64; 3],
    chest: [f64; 3],
    eye: [f64; 3],
    right: Option<[f64; 3]>,
    s: f64,
) -> [f64; 3] {
    let worn: Vec<usize> = [true, false].iter().filter_map(|&l| arm_worn_side(pose, fwd, chest, eye, l)).collect();
    let (Some(span), Some(rt), [worn_on]) = (pose.chest_span, right, worn.as_slice()) else { return point };
    let dx = |n: &str| f64::from(pose.dx[pose_at(n) / 3]);
    let chest_dx = dx("chest");
    let lr = ["L", "R"][*worn_on];
    let band = pose.bands.and_then(|b| b[*worn_on]);
    let arm = band.map_or_else(|| (dx(&format!("sh{lr}")) + dx(&format!("el{lr}"))) / 2.0, |b| b.dx);
    let half = band.map_or(0.06 * s, |b| b.w / 2.0);
    let way = sign_or_1(chest_dx - arm);
    let inner = (arm + way * half).clamp(span[0], span[1]);
    let shift = ((if way > 0.0 { span[1] } else { span[0] }) + inner) / 2.0 - chest_dx;
    add(point, rt, shift)
}

/// armoryWearers: the wearers drawn this frame - a kit, within range, nearest first, at most the cap - as indices.
pub fn armory_wearers(list: &[ArmoryWearer], eye: [f64; 3]) -> Vec<(usize, f64)> {
    let mut out: Vec<(usize, f64)> = (list.iter().enumerate())
        .filter(|(_, w)| !w.kit.is_empty())
        .map(|(i, w)| (i, (w.at[0] - eye[0]).hypot(w.at[1] - eye[1]).hypot(w.at[2] - eye[2])))
        .filter(|(_, d)| *d <= ARMORY_RANGE_M)
        .collect();
    out.sort_by(|a, b| a.1.total_cmp(&b.1));
    out.truncate(ARMORY_DRAW_MAX);
    out
}

/// armoryEyeAtHead: whether `eye` stands at the wearer's head (their own first person).
pub fn armory_eye_at_head(w: &ArmoryWearer, eye: [f64; 3]) -> bool {
    let h = pose_world(&w.pose, "head", w.at, if w.yaw.is_finite() { w.yaw } else { 0.0 }, None);
    let s = if w.pose.scale > 0.0 { w.pose.scale } else { 1.0 };
    (h[0] - eye[0]).hypot(h[1] - eye[1]).hypot(h[2] - eye[2]) < 0.45 * s
}

/// A wearer's motion each frame (armoryMotionStep): the velocity smoothed and, every stride walked, an ember at the
/// leading foot. `m` is the wearer's own motion memory (last time, feet, walked, foot).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ArmoryMotion {
    t: Option<f64>,
    at: [f64; 3],
    walked: f64,
    foot: u8,
}

pub fn armory_motion_step(w: &mut ArmoryWearer, m: &mut ArmoryMotion, t: f64, right: Option<[f64; 3]>) {
    let dt = m.t.map_or(0.0, |t0| t - t0);
    if m.t.is_some() && dt > 0.0 && dt < 0.5 {
        let d = sub(w.at, m.at);
        let step = d[0].hypot(d[2]);
        if step < (30.0 * dt).max(0.5) {
            let a = 1.0 - (-dt / 0.15).exp();
            for (v, d) in w.vel.iter_mut().zip(d) {
                *v += (d / dt - *v) * a;
            }
            m.walked += if d[1].abs() < 0.3 { step } else { 0.0 };
            let stride = ARMORY_STRIDE_M * if w.pose.scale > 0.0 { w.pose.scale } else { 1.0 };
            if m.walked >= stride && !w.mounted {
                m.walked -= stride;
                m.foot = 1 - m.foot;
                let yaw = if w.yaw.is_finite() { w.yaw } else { 0.0 };
                let p = pose_world(
                    &w.pose,
                    if m.foot == 1 { "ftR" } else { "ftL" },
                    w.at,
                    yaw,
                    right.filter(|_| w.pose.card),
                );
                let mut slot = 0;
                for i in 1..ARMORY_TRAIL {
                    if w.trail[i][3] < w.trail[slot][3] {
                        slot = i;
                    }
                }
                w.trail[slot] = [p[0], w.at[1], p[2], t];
            }
            if m.walked > 3.0 {
                m.walked = 0.0;
            }
        }
    } else if m.t.is_none() || !(0.0..0.5).contains(&dt) {
        w.vel = [0.0; 3];
        m.walked = 0.0;
    }
    m.t = Some(t);
    m.at = w.at;
}

/// mirroredVp: whether a view-projection mirrors the screen (its linear part's determinant positive).
pub fn mirrored_vp(m: &[f32; 16]) -> bool {
    let det =
        m[0] * (m[5] * m[10] - m[9] * m[6]) - m[4] * (m[1] * m[10] - m[9] * m[2]) + m[8] * (m[1] * m[6] - m[5] * m[2]);
    det > 0.0
}

/// The uniform block a draw binds (20 vec4s): see shaders/armory.wgsl `Armory`.
const BLOCK_FLOATS: usize = 80;

const QUAD_CORNERS: [[f32; 2]; 6] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 0.0], [1.0, 1.0], [0.0, 1.0]];

/// armoryTubeGrid: `round` steps round by `along` along, two triangles a cell, as (round, along) pairs.
pub fn armory_tube_grid(round: u32, along: u32) -> Vec<f32> {
    let mut out = Vec::with_capacity((round * along * 12) as usize);
    for j in 0..along {
        for i in 0..round {
            let (u0, u1) = (i as f32 / round as f32, (i + 1) as f32 / round as f32);
            let (v0, v1) = (j as f32 / along as f32, (j + 1) as f32 / along as f32);
            out.extend_from_slice(&[u0, v0, u1, v0, u1, v1, u0, v0, u1, v1, u0, v1]);
        }
    }
    out
}

/// armoryCards: card k's six corners as (k * 2 + u, v).
pub fn armory_cards(n: u32) -> Vec<f32> {
    (0..n).flat_map(|k| QUAD_CORNERS.iter().flat_map(move |[u, v]| [k as f32 * 2.0 + u, *v])).collect()
}

pub struct ArmoryPass {
    /// One pipeline a piece (None for the weapon's, which the weapon glow draws).
    pipes: Vec<Option<wgpu::RenderPipeline>>,
    layout: wgpu::BindGroupLayout,
    tube: wgpu::Buffer,
    spike: wgpu::Buffer,
    cards: wgpu::Buffer,
    /// This frame's draws: the piece, the mesh's buffer and vertex count, and its group.
    drawn: Vec<(usize, u8, u32, wgpu::BindGroup)>,
    /// The pieces drawn (wearer by piece) last frame.
    pub pieces: usize,
}

impl ArmoryPass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let layout = uniform_layout(device, wgpu::ShaderStages::VERTEX_FRAGMENT);
        let body = [
            include_str!("shaders/eg_common.wgsl"),
            include_str!("shaders/aura_pixel.wgsl"),
            include_str!("shaders/armory.wgsl"),
        ]
        .join("\n");
        let add = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        };
        let over = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
            operation: wgpu::BlendOperation::Add,
        };
        let pipes = (0..ARMORY_PIECES.len())
            .map(|piece| {
                if ARMORY_PIECES[piece].1 == WEAPON {
                    return None;
                }
                let src = body.replace("const PIECE: i32 = 0;", &format!("const PIECE: i32 = {piece};"));
                let module = shader(device, "armory", &src);
                let blend = if piece == ARMLET { over } else { add };
                Some(pipeline(
                    device,
                    format,
                    PipeDesc {
                        label: "armory",
                        module: &module,
                        layouts: &[frame_layout, &layout],
                        buffers: &[Some(wgpu::VertexBufferLayout {
                            array_stride: 8,
                            step_mode: wgpu::VertexStepMode::Vertex,
                            attributes: &wgpu::vertex_attr_array![0 => Float32x2],
                        })],
                        cull: None,
                        depth_write: false,
                        depth_compare: wgpu::CompareFunction::Less,
                        blend: Some(wgpu::BlendState { color: blend, alpha: blend }),
                    },
                ))
            })
            .collect();
        let tube = armory_tube_grid(ARMORY_ROUND, ARMORY_ALONG);
        let spike = armory_tube_grid(ARMORY_SPIKE_ROUND, 1);
        let cards = armory_cards(ARMORY_CARDS);
        ArmoryPass {
            pipes,
            layout,
            tube: buffer(device, bytemuck::cast_slice(&tube), wgpu::BufferUsages::VERTEX),
            spike: buffer(device, bytemuck::cast_slice(&spike), wgpu::BufferUsages::VERTEX),
            cards: buffer(device, bytemuck::cast_slice(&cards), wgpu::BufferUsages::VERTEX),
            drawn: Vec::new(),
            pieces: 0,
        }
    }

    /// This frame's pieces: `list` the wearers (picked here, nearest first), under the frame's `view` and `proj` (the
    /// camera's, mirrored), from `eye`, at `seconds` on any clock.
    pub fn set(
        &mut self,
        device: &wgpu::Device,
        list: &[ArmoryWearer],
        eye: [f64; 3],
        vp: &[f32; 16],
        view: &[f32; 16],
        seconds: f64,
    ) {
        self.drawn.clear();
        self.pieces = 0;
        let mirror = mirrored_vp(vp);
        let k = if mirror { -1.0 } else { 1.0 };
        // ARMORY-MIRROR: the card's right, not the view's first row
        let right = [view[0] * k, view[4] * k, view[8] * k].map(f64::from);
        let cam_up = [view[1], view[5], view[9]];
        let t = aura_clock(seconds);
        let picked = armory_wearers(list, eye);
        let kits: Vec<[Option<usize>; 5]> = picked.iter().map(|&(i, _)| armory_kit_pieces(&list[i].kit)).collect();
        for (piece, &(_, slot, _)) in ARMORY_PIECES.iter().enumerate() {
            if slot == WEAPON {
                continue;
            }
            for (&(i, d), kit) in picked.iter().zip(&kits) {
                let w = &list[i];
                if kit[slot] != Some(piece) {
                    continue;
                }
                let torn = w.torn && (w.pose.card || !BEAST_SLOTS.contains(&slot));
                let kindle =
                    if w.kindle.is_finite() { w.kindle } else { 1.0 }.clamp(0.0, 1.0) * if torn { 0.0 } else { 1.0 };
                if kindle <= 0.0 || w.at_head || armory_eye_at_head(w, eye) {
                    continue;
                }
                let draws = armory_draws(piece, w, eye, d <= ARMORY_DETAIL_M, Some(right));
                if draws.is_empty() {
                    continue;
                }
                let s = if w.pose.scale > 0.0 { w.pose.scale } else { 1.0 };
                let card_lift = if w.pose.card { ARMORY_LIFT_M * s } else { 0.0 };
                let trail = trail_of(w, seconds);
                for dr in &draws {
                    // no crest painted: the armlet's band and its glow
                    // shortcut: the crest's picture (armoryPass.js _crestPaint, the device or logo) is never painted;
                    // upload it per arms once the pass binds a texture.
                    if piece == ARMLET && dr.mesh == Mesh::Decal && dr.part == 1 {
                        continue;
                    }
                    let lift =
                        if piece == ARMLET && dr.mesh == Mesh::Decal { card_lift + ARMLET_M[6] * s } else { card_lift };
                    let f = |v: [f64; 3]| v.map(|x| x as f32);
                    let (a, b, n, u, vel) = (f(dr.a), f(dr.b), f(dr.n), f(dr.u), f(w.vel));
                    let clip = dr.clip.map_or([0.0; 4], |c| c.map(|x| x as f32));
                    let [field, ink] = w.armlet.unwrap_or(ARMLET_PLAIN);
                    let mut block = [0f32; BLOCK_FLOATS];
                    #[rustfmt::skip]
                    let head: [f32; 48] = [
                        a[0], a[1], a[2], w.seed as f32,
                        b[0], b[1], b[2], s as f32,
                        n[0], n[1], n[2], dr.size as f32,
                        u[0], u[1], u[2], dr.gain as f32,
                        vel[0], vel[1], vel[2], dr.face as f32,
                        dr.r[0] as f32, dr.r[1] as f32, t, kindle as f32,
                        dr.mesh as i32 as f32, dr.part as f32, lift as f32, 1.0,
                        clip[0], clip[1], clip[2], clip[3],
                        right[0] as f32, right[1] as f32, right[2] as f32, if mirror { -1.0 } else { 1.0 },
                        cam_up[0], cam_up[1], cam_up[2], 0.0,
                        ink[0], ink[1], ink[2], 0.0,
                        field[0], field[1], field[2], 0.0,
                    ];
                    block[..48].copy_from_slice(&head);
                    block[48..].copy_from_slice(&trail);
                    let (_, group) = uniform_group(device, &self.layout, bytemuck::cast_slice(&block));
                    let (mesh, count) = match dr.mesh {
                        Mesh::Tube if dr.spike => (1, ARMORY_SPIKE_ROUND * 6),
                        Mesh::Tube => (0, ARMORY_ROUND * ARMORY_ALONG * 6),
                        Mesh::Decal => (2, 6),
                        Mesh::Cards => (2, dr.count.min(ARMORY_CARDS) * 6),
                    };
                    self.drawn.push((piece, mesh, count, group));
                }
                self.pieces += 1;
            }
        }
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        for (piece, mesh, count, group) in &self.drawn {
            let Some(p) = &self.pipes[*piece] else { continue };
            pass.set_pipeline(p);
            let buf = [&self.tube, &self.spike, &self.cards][*mesh as usize];
            pass.set_vertex_buffer(0, buf.slice(..));
            pass.set_bind_group(1, group, &[]);
            pass.draw(0..*count, 0..1);
        }
    }
}

/// _trailOf: the footfall embers as the shader reads them, [x, y, z, age 0..1], -1 for none or burned out.
fn trail_of(w: &ArmoryWearer, seconds: f64) -> [f32; 32] {
    let mut out = [-1f32; 32];
    for (i, e) in w.trail.iter().enumerate() {
        let age = if e[3] < 0.0 { -1.0 } else { (seconds - e[3]) / ARMORY_EMBER_S };
        if (0.0..=1.0).contains(&age) {
            out[i * 4..i * 4 + 4].copy_from_slice(&[e[0] as f32, e[1] as f32, e[2] as f32, age as f32]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::armory_pose::pose_at_rest;

    fn rested(kit: &str) -> ArmoryWearer {
        let mut pose = Pose::default();
        pose_at_rest(&mut pose, 1.0, false);
        ArmoryWearer { kit: kit.into(), pose, ..ArmoryWearer::default() }
    }

    #[test]
    fn a_kit_reads_by_slot_and_a_bad_one_reads_empty() {
        assert_eq!(armory_kit_pieces("abaa0"), [Some(0), Some(6), Some(2), Some(3), None]);
        assert_eq!(armory_kit_pieces("00c00")[2], Some(ARMLET));
        assert_eq!(armory_kit_pieces("00000"), [None; 5], "never all empty");
        assert_eq!(armory_kit_pieces("z0000"), [None; 5]);
        assert_eq!(armory_kit_pieces("abc"), [None; 5]);
    }

    #[test]
    fn the_crown_sits_on_the_head_and_its_embers_only_near() {
        let w = rested("a0000");
        let eye = [0.0, 1.6, 3.0];
        let near = armory_draws(0, &w, eye, true, None);
        assert_eq!(near.iter().map(|d| d.mesh).collect::<Vec<_>>(), [Mesh::Tube, Mesh::Tube, Mesh::Cards]);
        let head = pose_world(&w.pose, "head", w.at, 0.0, None);
        let up = unit(sub(head, pose_world(&w.pose, "neck", w.at, 0.0, None)));
        let s = w.pose.scale;
        (0..3)
            .for_each(|k| assert!((near[0].a[k] - head[k] - up[k] * 0.015 * s).abs() < 1e-9, "the band over the brow"));
        assert_eq!(armory_draws(0, &w, eye, false, None).len(), 2, "far: no embers");
    }

    #[test]
    fn bracers_wrap_both_arms_and_greaves_both_legs_but_not_a_riders() {
        let w = rested("00a00");
        let d = armory_draws(2, &w, [0.0, 1.6, 3.0], true, None);
        assert_eq!(d.iter().filter(|d| d.mesh == Mesh::Tube).count(), 4, "upper arm and forearm, each side");
        let mut legs = rested("000b0");
        assert_eq!(armory_draws(8, &legs, [0.0, 1.6, 3.0], true, None).len(), 4);
        legs.mounted = true;
        assert!(armory_draws(8, &legs, [0.0, 1.6, 3.0], true, None).is_empty());
    }

    #[test]
    fn the_sigil_is_on_the_chest_and_the_back() {
        let w = rested("0b000");
        let d = armory_draws(6, &w, [0.0, 1.4, 3.0], true, None);
        let decals: Vec<_> = d.iter().filter(|d| d.mesh == Mesh::Decal).collect();
        assert_eq!(decals.len(), 2);
        assert!(decals[0].a[2] > decals[1].a[2], "the chest before the back");
        assert!(decals[0].face > decals[1].face, "seen from before: the chest faces the eye");
    }

    #[test]
    fn wearers_are_picked_nearest_first_in_range() {
        let mut far = rested("a0000");
        far.at = [0.0, 0.0, 70.0];
        let mut mid = rested("a0000");
        mid.at = [0.0, 0.0, 10.0];
        let list = [far, mid, rested("a0000"), rested("")];
        assert_eq!(armory_wearers(&list, [0.0; 3]).iter().map(|p| p.0).collect::<Vec<_>>(), [2, 1]);
    }

    #[test]
    fn a_walk_leaves_embers_at_each_stride() {
        let mut w = rested("000a0");
        let mut m = ArmoryMotion::default();
        for i in 0..40 {
            w.at = [0.0, 0.0, i as f64 * 0.05];
            armory_motion_step(&mut w, &mut m, i as f64 * 0.025, None);
        }
        assert!(w.vel[2] > 1.5, "{:?}", w.vel);
        assert_eq!(w.trail.iter().filter(|e| e[3] >= 0.0).count(), 2, "1.95 m walked: two strides");
        assert!(trail_of(&w, 1.0).chunks(4).filter(|e| e[3] >= 0.0).count() == 2);
    }

    #[test]
    fn the_shader_validates_for_every_piece() {
        let body = [
            include_str!("shaders/frame.wgsl"),
            include_str!("shaders/fog.wgsl"),
            include_str!("shaders/eg_common.wgsl"),
            include_str!("shaders/aura_pixel.wgsl"),
            include_str!("shaders/armory.wgsl"),
        ]
        .join("\n");
        for piece in 0..ARMORY_PIECES.len() {
            let src = body.replace("const PIECE: i32 = 0;", &format!("const PIECE: i32 = {piece};"));
            let module =
                wgpu::naga::front::wgsl::parse_str(&src).unwrap_or_else(|e| panic!("{}", e.emit_to_string(&src)));
            wgpu::naga::valid::Validator::new(Default::default(), Default::default())
                .validate(&module)
                .unwrap_or_else(|e| panic!("piece {piece}: {e:?}"));
        }
    }
}
