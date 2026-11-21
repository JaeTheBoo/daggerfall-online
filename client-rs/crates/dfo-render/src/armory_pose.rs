//! Port of src/render/armoryPose.js: where a body's parts are, for the Aura Armory's pieces. A pose is seventeen points
//! in the body's own frame ([right, up, forward] metres about the feet). A Morrowind rig gives them off its posed bones
//! ([`pose_from_bones`]), an Eye of the Beholder sprite off its figure and its picture's marks ([`sprite_marks`],
//! [`pose_from_figure`]), a body with neither the rest pose ([`pose_at_rest`]). A pose's points are f32, as the JS's
//! Float32Array keeps them.

use dfo_js::round;

/// auraRing.js EOTB_FIGURE: the sets' figure, its metres a pixel and its rows.
pub mod figure {
    pub const MPP: f64 = 0.019;
    pub const SHOULDER: f64 = 86.0;
    pub const NECK: f64 = 91.0;
    pub const HEAD: f64 = 96.0;
    pub const BEAST: f64 = 0.68;
}
/// auraRing.js CLOAK_HEAD_ABOVE, CLOAK_SHOULDER_HALF, CLOAK_SHOULDER_Y, AURA_SADDLE_M.
pub const CLOAK_HEAD_ABOVE: f64 = 0.09;
pub const CLOAK_SHOULDER_HALF: f64 = 0.2;
pub const CLOAK_SHOULDER_Y: f64 = 1.42;
pub const AURA_SADDLE_M: f64 = 0.81;

/// The rig's bones a pose reads, lowercase as the skeleton keeps them; [`pose_from_bones`] takes them in this order.
pub const ARMORY_BONES: [&str; 16] = [
    "bip01 head",
    "bip01 neck",
    "bip01 spine2",
    "bip01 pelvis",
    "bip01 l upperarm",
    "bip01 r upperarm",
    "bip01 l forearm",
    "bip01 r forearm",
    "bip01 l hand",
    "bip01 r hand",
    "bip01 l thigh",
    "bip01 r thigh",
    "bip01 l calf",
    "bip01 r calf",
    "bip01 l foot",
    "bip01 r foot",
];
/// The pose's points, in the order a pose's `pts` holds them (three floats each).
pub const POSE_POINTS: [&str; 17] = [
    "head", "crown", "neck", "chest", "pelvis", "shL", "shR", "elL", "elR", "waL", "waR", "hipL", "hipR", "knL", "knR",
    "ftL", "ftR",
];
/// A point's index in `pts` (times three), by name.
pub fn pose_at(name: &str) -> usize {
    POSE_POINTS.iter().position(|n| *n == name).expect("a pose point") * 3
}
const HEAD: usize = 0;
const CROWN: usize = 3;
const NECK: usize = 6;
const CHEST: usize = 9;
const PELVIS: usize = 12;
const SH: [usize; 2] = [15, 18];
const EL: [usize; 2] = [21, 24];
const WA: [usize; 2] = [27, 30];
const HIP: [usize; 2] = [33, 36];
const KN: [usize; 2] = [39, 42];
const FT: [usize; 2] = [45, 48];

/// How far the crown stands over the head's middle (m).
pub const CROWN_ABOVE: f64 = 0.13;
/// How far the head's middle stands under the top of its picture's head (the sets' pixels).
pub const HEAD_TOP_PX: f64 = 7.0;

/// The rest pose: a standing body 1.8 m tall, arms at the sides, in POSE_POINTS' order.
pub const REST_POINTS: [f64; 51] = [
    0.0,
    1.64,
    0.01,
    0.0,
    1.64 + CROWN_ABOVE,
    0.01,
    0.0,
    1.49,
    0.0,
    0.0,
    1.2,
    0.12,
    0.0,
    0.92,
    0.0,
    -0.21,
    1.4,
    0.0,
    0.21,
    1.4,
    0.0,
    -0.25,
    1.1,
    0.0,
    0.25,
    1.1,
    0.0,
    -0.25,
    0.82,
    0.02,
    0.25,
    0.82,
    0.02,
    -0.09,
    0.9,
    0.0,
    0.09,
    0.9,
    0.0,
    -0.09,
    0.46,
    0.02,
    0.09,
    0.46,
    0.02,
    -0.09,
    0.06,
    0.0,
    0.09,
    0.06,
    0.0,
];

/// How much thicker than a person's a wolf's limbs and chest stand (a turned wearer's pose scale).
pub const ARMORY_BEAST_FIT: f64 = 1.35;
/// The wolf's chest: its face forward of the shoulders, its back behind the face, how far under the spine's bone (m).
pub const ARMORY_BEAST_CHEST_FACE: f64 = 0.08;
pub const ARMORY_BEAST_CHEST_BACK: f64 = 0.55;
pub const ARMORY_BEAST_CHEST_DOWN: f64 = 0.1;
/// The wolf's arms: a band's rings this much wider again round them.
pub const ARMORY_BEAST_ARM: f64 = 1.25;

/// SPRITE_ROWS: a sprite figure's rows over the frame's foot, and how far out from its axis each stands (the sets'
/// pixels); the chest stands `CHEST_FWD` m forward of the axis.
pub mod sprite_rows {
    pub const CHEST: f64 = 78.0;
    pub const PELVIS: f64 = 52.0;
    pub const ELBOW: f64 = 67.0;
    pub const WRIST: f64 = 50.0;
    pub const HIP: f64 = 48.0;
    pub const KNEE: f64 = 29.0;
    pub const ANKLE: f64 = 6.0;
    pub const ELBOW_OUT: f64 = 13.0;
    pub const WRIST_OUT: f64 = 17.0;
    pub const HIP_OUT: f64 = 5.0;
    pub const CHEST_FWD: f64 = 0.1;
}
use sprite_rows as rows_of;

/// ARM_PX: an arm's half-width, how far its outer edge moves in a row, how far out an arm reaches (the sets' pixels).
pub const ARM_PX_HALF: f64 = 3.5;
pub const ARM_PX_STEP: f64 = 3.0;
pub const ARM_PX_REACH: f64 = 34.0;
/// ARM_BAND: where a band is worn on a picture's arm (shares from the shoulder row to the elbow's), its width's
/// bounds (px) and the colour step that ends a never-clear arm (of 255).
pub const ARM_BAND_AT: f64 = 0.36;
pub const ARM_BAND_LAST: f64 = 0.8;
pub const ARM_BAND_MIN: f64 = 4.0;
pub const ARM_BAND_MAX: f64 = 10.0;
pub const ARM_BAND_STEP: f64 = 40.0;

const MARK_HEAD: [f64; 2] = [figure::NECK, figure::HEAD + 6.0];
const MARK_CHEST: [f64; 2] = [rows_of::CHEST - 3.0, rows_of::CHEST + 3.0];
const MARK_PELVIS: [f64; 2] = [rows_of::PELVIS - 4.0, rows_of::PELVIS + 4.0];
const HEAD_MIN_PX: f64 = 5.0;
const BODY_OFF_PX: f64 = 16.0;
const LEG_ROWS: f64 = 30.0;
const LEG_MIN_PX: f64 = 5.0;

/// spriteArmsSeen: whether a view's arms are read from its picture (2, the side view, keeps the sets' rows).
pub fn sprite_arms_seen(view: Option<u8>) -> bool {
    view != Some(2)
}

/// How far up the limbs a pose has a measure: a rig's all of them, a sprite's to the shoulder and the hip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limbs {
    Full,
    Upper,
}

/// A band on a sprite's arm: its height, its offset across the card and its width (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PoseBand {
    pub y: f64,
    pub dx: f64,
    pub w: f64,
}

/// A side view's body edges at the band's row, half an arm in (m across the card).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PoseFlank {
    pub y: f64,
    pub lo: f64,
    pub hi: f64,
}

/// A pose (newPose's fields); `dx` each point's offset along a sprite card's right (m), 0 on a rig.
#[derive(Clone, Debug, PartialEq)]
pub struct Pose {
    pub pts: [f32; 51],
    pub dx: [f32; 17],
    pub card: bool,
    pub limbs: Limbs,
    pub sunk: bool,
    pub scale: f64,
    pub arms_turned: bool,
    /// [left, right] arm bands.
    pub bands: Option<[Option<PoseBand>; 2]>,
    pub flank: Option<PoseFlank>,
    pub chest_span: Option<[f64; 2]>,
    pub back: f64,
    pub arm: f64,
    pub hock: bool,
}

impl Default for Pose {
    /// newPose: the rest pose's points.
    fn default() -> Self {
        Pose {
            pts: REST_POINTS.map(|v| v as f32),
            dx: [0.0; 17],
            card: false,
            limbs: Limbs::Full,
            sunk: false,
            scale: 1.0,
            arms_turned: false,
            bands: None,
            flank: None,
            chest_span: None,
            back: 0.0,
            arm: 1.0,
            hock: false,
        }
    }
}

impl Pose {
    fn set(&mut self, i: usize, v: [f64; 3]) {
        for (p, x) in self.pts[i..i + 3].iter_mut().zip(v) {
            *p = x as f32;
        }
    }
    fn get(&self, i: usize) -> [f64; 3] {
        [0, 1, 2].map(|k| f64::from(self.pts[i + k]))
    }
}

/// The head, chest and pelvis middles across (px off the picture's middle) and the head's top row, read at one scale.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MarkRead {
    pub top: Option<f64>,
    pub head: Option<f64>,
    pub chest: Option<f64>,
    pub pelvis: Option<f64>,
}

/// An arm's band mark: its row (the sets'), its middle across and its width (px).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BandMark {
    pub row: f64,
    pub c: f64,
    pub wd: f64,
}

/// One arm in a picture: shoulder, elbow and wrist columns off the middle, at the sets' `rows`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArmMark {
    pub sh: f64,
    pub el: f64,
    pub wa: f64,
    pub rows: [f64; 3],
    pub band: Option<BandMark>,
}

/// The body's run's two edges about a sets' row (px off the middle).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlankMark {
    pub row: f64,
    pub lo: f64,
    pub hi: f64,
}

/// spriteMarks' answer.
#[derive(Clone, Debug, PartialEq)]
pub struct Marks {
    pub own: MarkRead,
    pub chest_half: Option<f64>,
    /// [left, right].
    pub arms: Option<[ArmMark; 2]>,
    /// knee and ankle, each [left, right] columns off the middle.
    pub legs: Option<([f64; 2], [f64; 2])>,
    pub beast: MarkRead,
    pub art: f64,
    pub flank: Option<FlankMark>,
}

#[derive(Clone, Copy)]
struct Run {
    c: f64,
    wd: f64,
}

/// spriteMarks: where the body stands in a sprite's own picture (`colors` its color32 pixels, bottom-up, `w` by `h`),
/// read off its alpha in the rows each part stands in. `arms` false for a side view; `art` the record's own scale.
/// None where nothing stands.
pub fn sprite_marks(colors: &[u32], w: usize, h: usize, arms: bool, art: f64) -> Option<Marks> {
    if w == 0 || h == 0 || colors.len() < w * h {
        return None;
    }
    let (wi, hi) = (w as i64, h as i64);
    let mid = (w as f64 - 1.0) / 2.0;
    let a = if art > 0.0 { art } else { 1.0 };
    let sc = |n: f64| round(n * a).max(1.0);
    let (leg_rows, leg_min, head_min, body_off) = (sc(LEG_ROWS), sc(LEG_MIN_PX), sc(HEAD_MIN_PX), BODY_OFF_PX * a);
    // a fractional column reads past the JS array (undefined), so it is not solid
    let solid = |x: f64, r: f64| {
        if x.fract() != 0.0 || r.fract() != 0.0 {
            return false;
        }
        let (x, r) = (x as i64, r as i64);
        x >= 0 && x < wi && r >= 0 && r < hi && (colors[(r * wi + x) as usize] >> 24) & 255 > 127
    };
    let runs: Vec<Vec<[f64; 2]>> = (0..h)
        .map(|r| {
            let mut out = Vec::new();
            let mut start = -1i64;
            for x in 0..=wi {
                let on = x < wi && solid(x as f64, r as f64);
                if on && start < 0 {
                    start = x;
                }
                if !on && start >= 0 {
                    out.push([start as f64, (x - 1) as f64]);
                    start = -1;
                }
            }
            out
        })
        .collect();
    let empty: Vec<[f64; 2]> = Vec::new();
    let runs_at = |r: f64| -> &Vec<[f64; 2]> {
        if r < 0.0 || r >= h as f64 || r.fract() != 0.0 {
            &empty
        } else {
            &runs[r as usize]
        }
    };
    let (mut leg_sum, mut leg_w) = (0.0, 0.0);
    for r in 0..(h as i64).min(leg_rows as i64) {
        for &[x0, x1] in runs_at(r as f64) {
            let wd = x1 - x0 + 1.0;
            if wd >= leg_min {
                leg_sum += (x0 + x1) / 2.0 * wd;
                leg_w += wd;
            }
        }
    }
    let axis = if leg_w != 0.0 { leg_sum / leg_w } else { mid };
    let run_at = |r: f64, min_w: f64| -> Option<Run> {
        let mut best: Option<Run> = None;
        for &[x0, x1] in runs_at(r) {
            let (c, wd) = ((x0 + x1) / 2.0, x1 - x0 + 1.0);
            if wd >= min_w && (c - axis).abs() <= body_off && best.is_none_or(|b| (c - axis).abs() < (b.c - axis).abs())
            {
                best = Some(Run { c, wd });
            }
        }
        best
    };
    let across = |rows: [f64; 2], k: f64, min_w: f64| {
        let (mut sum, mut n) = (0.0, 0.0);
        let mut r = round(rows[0] * k);
        while r <= round(rows[1] * k) {
            if let Some(run) = run_at(r, min_w) {
                sum += run.c;
                n += 1.0;
            }
            r += 1.0;
        }
        (n != 0.0).then(|| sum / n - mid)
    };
    let half_of = |rows: [f64; 2], k: f64| {
        let (mut sum, mut n) = (0.0, 0.0);
        let mut r = round(rows[0] * k);
        while r <= round(rows[1] * k) {
            if let Some(run) = run_at(r, 1.0) {
                sum += run.wd / 2.0;
                n += 1.0;
            }
            r += 1.0;
        }
        (n != 0.0).then(|| sum / n)
    };
    let top_of = |k: f64| -> Option<f64> {
        let r0 = round(figure::NECK * k);
        let first = run_at(r0, head_min)?;
        let mut a0 = round(first.c - (first.wd - 1.0) / 2.0);
        let mut b0 = a0 + first.wd - 1.0;
        let (mut top, mut thin) = (r0, 0);
        let mut r = r0 + 1.0;
        while r < h as f64 {
            let mut best: Option<[f64; 2]> = None;
            let mut most = 0.0;
            for &[x0, x1] in runs_at(r) {
                let over = b0.min(x1) - a0.max(x0) + 1.0;
                if over > most {
                    most = over;
                    best = Some([x0, x1]);
                }
            }
            let Some(bst) = best else { break };
            thin = if bst[1] - bst[0] + 1.0 < 3.0 { thin + 1 } else { 0 };
            if thin >= 3 {
                break;
            }
            [a0, b0] = bst;
            if thin == 0 {
                top = r;
            }
            r += 1.0;
        }
        Some(top)
    };
    let arm_of = |s: f64, cx: f64| -> Option<ArmMark> {
        let at0 = [figure::SHOULDER, rows_of::ELBOW, rows_of::WRIST];
        let rows = at0.map(|r| round(r * a));
        let (reach, step, half) = (ARM_PX_REACH * a, ARM_PX_STEP * a, ARM_PX_HALF * a);
        let out = |x: f64| s * (x - cx);
        let c0 = round(cx);
        let mut x = c0;
        if !solid(x, rows[0]) {
            return None;
        }
        while out(x + s) <= reach && (solid(x + s, rows[0]) || solid(x + 2.0 * s, rows[0])) {
            x += s;
        }
        let mut edge: Vec<(f64, f64)> = vec![(rows[0], x)];
        let mut seen = vec![x];
        let mut held: Vec<(f64, [f64; 2])> = Vec::new();
        let (mut e, mut slope) = (x, 0.0);
        let mut r = rows[0] - 1.0;
        while r >= rows[2] {
            let mut near: Option<(f64, f64, [f64; 2])> = None;
            for &[x0, x1] in runs_at(r) {
                let hi = if s > 0.0 { x1 } else { x0 };
                let lo = if s > 0.0 { x0.max(c0) } else { x1.min(c0) };
                if out(hi) < 0.0 || out(hi) > reach {
                    continue;
                }
                let spans = out(lo) <= out(e) && out(e) <= out(hi);
                let d = (hi - e).abs();
                if (spans || d <= step) && near.is_none_or(|n| d < n.1) {
                    near = Some((hi, d, [x0, x1]));
                }
            }
            let Some((nhi, nd, nrun)) = near else { break };
            if nd <= step {
                e = nhi;
                held.push((r, nrun));
                seen.push(e);
                if seen.len() > 7 {
                    seen.remove(0);
                }
                slope = ((e - seen[0]) / (seen.len() as f64 - 1.0).max(1.0)).clamp(-step, step);
            } else {
                e += slope;
            }
            edge.push((r, e));
            r -= 1.0;
        }
        let last = edge.last().map_or(x, |p| p.1);
        let at = |r: f64| edge.iter().find(|p| p.0 == r).map_or(last, |p| p.1) - s * half - mid;
        let held_at = |r: f64| held.iter().find(|p| p.0 == r).map(|p| p.1);
        let mut band = None;
        let from_row = round(rows[0] + (rows[1] - rows[0]) * ARM_BAND_AT);
        let to_row = round(rows[0] + (rows[1] - rows[0]) * ARM_BAND_LAST);
        let mut r = from_row;
        while r >= to_row && band.is_none() {
            if let Some(run) = held_at(r) {
                if out(if s > 0.0 { run[0] } else { run[1] }) > 0.0 && run[1] - run[0] + 1.0 <= ARM_BAND_MAX * a {
                    band = Some(BandMark {
                        row: r / a,
                        c: (run[0] + run[1]) / 2.0 - mid,
                        wd: (ARM_BAND_MIN * a).max(run[1] - run[0] + 1.0),
                    });
                }
            }
            r -= 1.0;
        }
        if band.is_none() {
            let lum = |x: f64, r: f64| {
                let c = colors[(r as i64 * wi + x as i64) as usize];
                f64::from(c & 255) * 0.3 + f64::from((c >> 8) & 255) * 0.59 + f64::from((c >> 16) & 255) * 0.11
            };
            let mut found: Vec<(f64, f64, f64)> = Vec::new();
            let mut r = from_row;
            while r >= to_row {
                if let Some(run) = held_at(r) {
                    let e0 = if s > 0.0 { run[1] } else { run[0] };
                    let (mut best, mut inner) = (0.0, -1.0);
                    let mut k = round(3.0 * a);
                    while k <= round(12.0 * a) {
                        let x = e0 - s * k;
                        if !solid(x, r) || !solid(x - s, r) {
                            break;
                        }
                        let d = (lum(x, r) - lum(x - s, r)).abs();
                        if d > best {
                            best = d;
                            inner = x;
                        }
                        k += 1.0;
                    }
                    if best >= ARM_BAND_STEP {
                        found.push((r, (e0 + inner) / 2.0, (inner - e0).abs() + 1.0));
                    }
                }
                r -= 1.0;
            }
            let mut wds: Vec<f64> = found.iter().map(|f| f.2).collect();
            wds.sort_by(f64::total_cmp);
            if !wds.is_empty() {
                let md = wds[wds.len() >> 1];
                if found.len() as f64 >= (from_row - to_row + 1.0) * 0.6
                    && wds[wds.len() - 1] - wds[0] <= 2.0 * a
                    && md <= ARM_BAND_MAX * a
                {
                    let f = found.iter().find(|g| g.2 == md).unwrap_or(&found[0]);
                    band = Some(BandMark { row: f.0 / a, c: f.1 - mid, wd: (ARM_BAND_MIN * a).max(md) });
                }
            }
        }
        Some(ArmMark { sh: at(rows[0]), el: at(rows[1]), wa: at(rows[2]), rows: at0, band })
    };
    let shaft = |r: f64, x0: f64, x1: f64| {
        [r - sc(12.0), r + sc(12.0)].iter().any(|&q| {
            q >= 0.0 && q < h as f64 && !runs_at(q).iter().any(|&[p, b]| b >= x0 && p <= x1 && b - p + 1.0 >= leg_min)
        })
    };
    let legs_at = |r: f64| -> Option<[f64; 2]> {
        let mut rs: Vec<[f64; 2]> = runs_at(r)
            .iter()
            .copied()
            .filter(|&[x0, x1]| {
                x1 - x0 + 1.0 >= 3.0 && ((x0 + x1) / 2.0 - axis).abs() <= body_off + 8.0 * a && !shaft(r, x0, x1)
            })
            .collect();
        rs.sort_by(|p, q| ((p[0] + p[1]) / 2.0 - axis).abs().total_cmp(&((q[0] + q[1]) / 2.0 - axis).abs()));
        if rs.is_empty() {
            return None;
        }
        if rs.len() > 1 {
            let (p, q) = if rs[1][0] < rs[0][0] { (rs[1], rs[0]) } else { (rs[0], rs[1]) };
            return Some([(p[0] + p[1]) / 2.0 - mid, (q[0] + q[1]) / 2.0 - mid]);
        }
        let [x0, x1] = rs[0];
        let wd = x1 - x0 + 1.0;
        Some(if wd >= 2.0 * leg_min + 2.0 {
            [x0 + wd / 4.0 - 0.5 - mid, x1 - wd / 4.0 + 0.5 - mid]
        } else {
            [(x0 + x1) / 2.0 - mid; 2]
        })
    };
    let flank_at = |row: f64| {
        let (mut lo, mut hi, mut n) = (0.0, 0.0, 0.0);
        let mut r = round((row - 2.0) * a);
        while r <= round((row + 2.0) * a) {
            if let Some(run) = run_at(r, 1.0) {
                lo += run.c - (run.wd - 1.0) / 2.0;
                hi += run.c + (run.wd - 1.0) / 2.0;
                n += 1.0;
            }
            r += 1.0;
        }
        (n != 0.0).then(|| FlankMark { row, lo: lo / n - mid, hi: hi / n - mid })
    };
    let read = |k: f64| MarkRead {
        top: top_of(k),
        head: across(MARK_HEAD, k, head_min),
        chest: across(MARK_CHEST, k, 1.0),
        pelvis: across(MARK_PELVIS, k, 1.0),
    };
    let own = read(a);
    if own.chest.is_none() && own.head.is_none() {
        return None;
    }
    let cx = mid + own.chest.or(own.head).unwrap_or(0.0);
    let (l, r) = if arms { (arm_of(-1.0, cx), arm_of(1.0, cx)) } else { (None, None) };
    let knee = legs_at(round(rows_of::KNEE * a));
    let ankle = legs_at(round(rows_of::ANKLE * a));
    let flank_row = figure::SHOULDER + (rows_of::ELBOW - figure::SHOULDER) * ARM_BAND_AT;
    Some(Marks {
        own,
        chest_half: half_of(MARK_CHEST, a),
        arms: l.zip(r).map(|(l, r)| [l, r]),
        legs: knee.zip(ankle),
        beast: read(figure::BEAST * a),
        art: a,
        flank: if arms { None } else { flank_at(flank_row) },
    })
}

/// poseFromBones: the pose off a rig's bones (each bone's origin [right, up, forward] m about the feet, in
/// ARMORY_BONES' order), written into `out`; false when the head or a shoulder is missing and `out` is left as it
/// was. A missing limb bone is the rest pose's point, moved with its shoulder or hip. `beast` the wolf's fit.
pub fn pose_from_bones(bones: &[Option<[f64; 3]>; 16], out: &mut Pose, beast: bool) -> bool {
    let (Some(h), Some(l), Some(r)) = (bones[0], bones[4], bones[5]) else { return false };
    let n = bones[1];
    let (ux, uy, uz) = n.map_or((0.0, 1.0, 0.0), |n| (h[0] - n[0], h[1] - n[1], h[2] - n[2]));
    let ul = (ux * ux + uy * uy + uz * uz).sqrt();
    let ul = if ul == 0.0 || ul.is_nan() { 1.0 } else { ul };
    out.set(HEAD, [0, 1, 2].map(|k| h[k] + [ux, uy, uz][k] / ul * CLOAK_HEAD_ABOVE));
    let hd = out.get(HEAD);
    out.set(CROWN, [0, 1, 2].map(|k| hd[k] + [ux, uy, uz][k] / ul * CROWN_ABOVE));
    out.set(NECK, n.unwrap_or([(l[0] + r[0]) / 2.0, (l[1] + r[1]) / 2.0 + 0.06, (l[2] + r[2]) / 2.0]));
    out.set(SH[0], l);
    out.set(SH[1], r);
    let spine = bones[2];
    let k = if beast { ARMORY_BEAST_FIT } else { 1.0 };
    let face = if beast { ARMORY_BEAST_CHEST_FACE } else { 0.12 };
    let drop = if beast { ARMORY_BEAST_CHEST_DOWN } else { 0.0 };
    out.set(
        CHEST,
        match spine {
            Some(sp) if beast => [(l[0] + r[0]) / 2.0, sp[1] - drop, (l[2] + r[2]) / 2.0 + face],
            Some(sp) => [sp[0], sp[1] - drop, sp[2] + face],
            None => [(l[0] + r[0]) / 2.0, (l[1] + r[1]) / 2.0 - 0.2, (l[2] + r[2]) / 2.0 + face],
        },
    );
    let hang = |out: &mut Pose, i: usize, v: Option<[f64; 3]>, from: usize, root: [f64; 3]| {
        out.set(i, v.unwrap_or_else(|| [0, 1, 2].map(|k| root[k] + REST_POINTS[i + k] - REST_POINTS[from + k])));
    };
    for side in 0..2 {
        let root = [l, r][side];
        hang(out, EL[side], bones[6 + side], SH[side], root);
        hang(out, WA[side], bones[8 + side], SH[side], root);
    }
    out.set(PELVIS, bones[3].unwrap_or([REST_POINTS[PELVIS], REST_POINTS[PELVIS + 1], REST_POINTS[PELVIS + 2]]));
    let pv = out.get(PELVIS);
    for side in 0..2 {
        hang(out, HIP[side], bones[10 + side], PELVIS, pv);
    }
    for side in 0..2 {
        hang(out, KN[side], bones[12 + side], PELVIS, pv);
    }
    for side in 0..2 {
        hang(out, FT[side], bones[14 + side], PELVIS, pv);
    }
    out.card = false;
    out.limbs = Limbs::Full;
    out.sunk = false;
    out.scale = k;
    out.back = if beast { ARMORY_BEAST_CHEST_BACK } else { 0.0 };
    out.arm = if beast { ARMORY_BEAST_ARM } else { 1.0 };
    out.hock = beast;
    out.dx = [0.0; 17];
    true
}

/// A sprite's figure (eotbBody figure(), peerWalkers figureOf): the frame's foot height, its metres a pixel, whether
/// it is a beast, its picture's marks and its shift across the card (m).
#[derive(Clone, Debug, Default)]
pub struct Figure {
    pub base: f64,
    pub mpp: f64,
    pub beast: bool,
    pub marks: Option<Marks>,
    pub shift: Option<f64>,
}

/// poseFromFigure: the pose off a sprite's figure, written into `out`, or false without one. A card pose: its
/// limbs past the shoulder and the hip stand down (`Limbs::Upper`).
pub fn pose_from_figure(fig: &Figure, out: &mut Pose) -> bool {
    if !fig.base.is_finite() || fig.mpp.is_nan() || fig.mpp <= 0.0 {
        return false;
    }
    let art = fig.marks.as_ref().map_or(1.0, |m| if m.art > 0.0 { m.art } else { 1.0 });
    let kb = if fig.beast { figure::BEAST } else { 1.0 };
    let m = fig.mpp * kb * art;
    let at = |px: f64| fig.base + px * m;
    let x = |px: f64| px * m;
    let half = CLOAK_SHOULDER_HALF * m / figure::MPP;
    let marks = fig.marks.as_ref();
    let mk: Option<MarkRead> = marks.map(|mk| if fig.beast { mk.beast } else { mk.own });
    let extra = if fig.beast { None } else { marks };
    let k = kb * art;
    let head_y = match mk.and_then(|v| v.top).filter(|t| t.is_finite()) {
        Some(top) => fig.base + (top / k - HEAD_TOP_PX) * m,
        None => at(figure::HEAD) + CLOAK_HEAD_ABOVE * m / figure::MPP,
    };
    out.set(HEAD, [0.0, head_y, 0.01]);
    out.set(CROWN, [0.0, f64::from(out.pts[HEAD + 1]) + CROWN_ABOVE * m / figure::MPP, 0.01]);
    out.set(NECK, [0.0, at(figure::NECK), 0.0]);
    out.set(CHEST, [0.0, at(rows_of::CHEST), rows_of::CHEST_FWD * m / figure::MPP]);
    out.set(PELVIS, [0.0, at(rows_of::PELVIS), 0.0]);
    out.set(SH[0], [-half, at(figure::SHOULDER), 0.0]);
    out.set(SH[1], [half, at(figure::SHOULDER), 0.0]);
    out.set(EL[0], [-x(rows_of::ELBOW_OUT), at(rows_of::ELBOW), 0.0]);
    out.set(EL[1], [x(rows_of::ELBOW_OUT), at(rows_of::ELBOW), 0.0]);
    out.set(WA[0], [-x(rows_of::WRIST_OUT), at(rows_of::WRIST), 0.02]);
    out.set(WA[1], [x(rows_of::WRIST_OUT), at(rows_of::WRIST), 0.02]);
    out.set(HIP[0], [-x(rows_of::HIP_OUT), at(rows_of::HIP), 0.0]);
    out.set(HIP[1], [x(rows_of::HIP_OUT), at(rows_of::HIP), 0.0]);
    out.set(KN[0], [-x(rows_of::HIP_OUT) * 1.1, at(rows_of::KNEE), 0.02]);
    out.set(KN[1], [x(rows_of::HIP_OUT) * 1.1, at(rows_of::KNEE), 0.02]);
    out.set(FT[0], [-x(rows_of::HIP_OUT) * 1.1, at(rows_of::ANKLE), -0.02]);
    out.set(FT[1], [x(rows_of::HIP_OUT) * 1.1, at(rows_of::ANKLE), -0.02]);
    let shift = fig.shift.filter(|s| s.is_finite()).unwrap_or(0.0);
    let off = |v: Option<f64>| shift + v.filter(|v| v.is_finite()).map_or(0.0, |v| v * fig.mpp);
    let head = off(mk.and_then(|v| v.head));
    let chest = off(mk.and_then(|v| v.chest.or(v.head)));
    let pelvis = off(mk.and_then(|v| v.pelvis.or(v.chest)));
    for (i, d) in out.dx.iter_mut().enumerate() {
        *d = match i {
            0..=2 => head,
            3 | 5..=10 => chest,
            _ => pelvis,
        } as f32;
    }
    let arms = extra.and_then(|e| e.arms);
    if let Some(arms) = arms {
        for (side, a) in arms.iter().enumerate() {
            out.set(SH[side], [0.0, at(a.rows[0]), 0.0]);
            out.set(EL[side], [0.0, at(a.rows[1]), 0.0]);
            out.set(WA[side], [0.0, at(a.rows[2]), 0.02]);
            out.dx[SH[side] / 3] = off(Some(a.sh)) as f32;
            out.dx[EL[side] / 3] = off(Some(a.el)) as f32;
            out.dx[WA[side] / 3] = off(Some(a.wa)) as f32;
        }
    }
    if let Some((knee, ankle)) = extra.and_then(|e| e.legs) {
        for side in 0..2 {
            out.set(KN[side], [0.0, at(rows_of::KNEE), 0.02]);
            out.set(FT[side], [0.0, at(rows_of::ANKLE), -0.02]);
            out.dx[KN[side] / 3] = off(Some(knee[side])) as f32;
            out.dx[FT[side] / 3] = off(Some(ankle[side])) as f32;
        }
    }
    out.card = true;
    out.limbs = Limbs::Upper;
    out.sunk = at(figure::SHOULDER) < CLOAK_SHOULDER_Y * 0.4;
    out.scale = m / figure::MPP;
    out.back = 0.0;
    out.arm = 1.0;
    out.hock = false;
    out.arms_turned = arms.is_none();
    let band_of = |b: Option<BandMark>| b.map(|b| PoseBand { y: at(b.row), dx: off(Some(b.c)), w: b.wd * fig.mpp });
    out.bands = arms.map(|a| [band_of(a[0].band), band_of(a[1].band)]);
    let arm_half = ARM_PX_HALF * art;
    out.flank = if arms.is_some() { None } else { extra.and_then(|e| e.flank) }.map(|fl| PoseFlank {
        y: at(fl.row),
        lo: off(Some(fl.lo + arm_half)),
        hi: off(Some(fl.hi - arm_half)),
    });
    let chest_half = extra.and_then(|e| e.chest_half);
    out.chest_span = match (mk.and_then(|v| v.chest), chest_half) {
        (Some(c), Some(hf)) => Some([off(Some(c - hf)), off(Some(c + hf))]),
        _ => None,
    };
    true
}

/// poseAtRest: the rest pose written into `out`, pressed down to `crouch` (0.4..1, 1 standing) and lifted onto a
/// saddle for a rider.
pub fn pose_at_rest(out: &mut Pose, crouch: f64, mounted: bool) {
    let k = if crouch.is_finite() { crouch.clamp(0.4, 1.0) } else { 1.0 };
    let lift = if mounted { AURA_SADDLE_M } else { 0.0 };
    for i in (0..REST_POINTS.len()).step_by(3) {
        out.set(i, [REST_POINTS[i], REST_POINTS[i + 1] * k + lift, REST_POINTS[i + 2]]);
    }
    out.card = false;
    out.limbs = Limbs::Full;
    out.sunk = false;
    out.scale = k;
    out.back = 0.0;
    out.arm = 1.0;
    out.hock = false;
    out.dx = [0.0; 17];
}

/// poseWorld: a pose's point in the world, the wearer's feet at `at` facing `yaw` (forward (sin, cos) in x, z) and,
/// on a sprite, its offset along the card's `right`.
pub fn pose_world(pose: &Pose, name: &str, at: [f64; 3], yaw: f64, right: Option<[f64; 3]>) -> [f64; 3] {
    let i = pose_at(name);
    let p = pose.get(i);
    let (c, s) = (yaw.cos(), yaw.sin());
    let d = right.map_or(0.0, |_| f64::from(pose.dx[i / 3]));
    let r = right.unwrap_or([0.0; 3]);
    [
        at[0] + c * p[0] + s * p[2] + if d != 0.0 { r[0] * d } else { 0.0 },
        at[1] + p[1],
        at[2] - s * p[0] + c * p[2] + if d != 0.0 { r[2] * d } else { 0.0 },
    ]
}
