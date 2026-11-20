//! The neutral-pose body, ported from src/characters/neutralBody.js: lofted torso, yoke, deltoids, neck, head, arms,
//! mitten hands, legs and box feet, the armour and cloth zones that thicken its own surface, the height compress,
//! the baked rest hand roll, the geometric ambient occlusion and the ramp-snapped key light.

use std::collections::BTreeMap;

use dfo_mw::jsmath::{hypot, hypot3, js_round, v8math};

use super::pieces::{cross_n, key_light, sorted, sq, Face, Group, Rgb, Row};

/// src/characters/neutralBody.js WRIST_JUNCTION_Y: the wrist joint, pre-HSCALE.
pub const WRIST_JUNCTION_Y: f64 = 0.9875;
/// src/characters/neutralBody.js ARM_X: the forearm axis, half-extent.
pub const ARM_X: f64 = 0.235;
/// src/characters/neutralBody.js HAND_REST_ROLL.
pub const HAND_REST_ROLL: f64 = 0.4 * std::f64::consts::PI;
/// src/characters/neutralBody.js NECK_PIVOT_Y, pre-HSCALE.
pub const NECK_PIVOT_Y: f64 = 1.655;
/// src/characters/neutralBody.js BUILD_MIN and BUILD_MAX: a girth outside them is clamped.
pub const BUILD_MIN: f64 = 0.6;
pub const BUILD_MAX: f64 = 1.6;
const HSCALE: f64 = 0.9;
const SEG: usize = 28;
const LEG_X: f64 = 0.082;

/// src/characters/neutralBody.js BUILD_IDENTITY: per-part girth multipliers, all 1 for the human figure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Build {
    pub torso: f64,
    pub shoulder: f64,
    pub arm: f64,
    pub hand: f64,
    pub neck: f64,
    pub skull: f64,
    pub jaw: f64,
    pub leg: f64,
}

impl Default for Build {
    fn default() -> Self {
        Build { torso: 1.0, shoulder: 1.0, arm: 1.0, hand: 1.0, neck: 1.0, skull: 1.0, jaw: 1.0, leg: 1.0 }
    }
}

impl Build {
    fn clamped(self) -> Self {
        let c = |v: f64| if v.is_finite() { v } else { 1.0 }.clamp(BUILD_MIN, BUILD_MAX);
        Build {
            torso: c(self.torso),
            shoulder: c(self.shoulder),
            arm: c(self.arm),
            hand: c(self.hand),
            neck: c(self.neck),
            skull: c(self.skull),
            jaw: c(self.jaw),
            leg: c(self.leg),
        }
    }
}

/// A cloth or armour zone: the faces of `groups` whose centre lies in the height (and depth) band are pushed out by
/// `th` from their limb's axis and take `mat`'s ramp.
#[derive(Clone, Debug, PartialEq)]
pub struct Zone {
    pub groups: Vec<Group>,
    pub y_lo: f64,
    pub y_hi: f64,
    pub th: Option<f64>,
    pub leg: bool,
    pub arm: bool,
    pub z_scale: Option<f64>,
    pub mat: Option<String>,
    pub z_lo: f64,
    pub z_hi: f64,
}

/// buildNeutralBody's opts.
#[derive(Clone, Debug, Default)]
pub struct BodyOpts {
    pub build: Build,
    pub cloth_zones: Vec<Zone>,
    pub armor_zones: Vec<Zone>,
    /// opts.mats: a material's ramp, over `ramps`.
    pub mats: BTreeMap<String, Vec<Rgb>>,
    /// opts.cloth: the ramp of a material no table names.
    pub cloth: Option<Vec<Rgb>>,
}

/// The caller's ramps: `skin` and `boot` always, any material by name.
pub type Ramps = BTreeMap<String, Vec<Rgb>>;

struct Builder {
    faces: Vec<Face>,
    boot: Vec<bool>,
    grp: Group,
}

fn ring(cx: f64, y: f64, cz: f64, rx: f64, rz: f64, i: usize, p: f64) -> [f64; 3] {
    let a = (i as f64 / SEG as f64) * std::f64::consts::PI * 2.0;
    [cx + rx * sq(v8math::cos(a), p), y, cz + rz * sq(v8math::sin(a), p)]
}

fn cat4(a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3]) -> [f64; 12] {
    [a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2], d[0], d[1], d[2]]
}

fn girth(rows: &[Row], k: f64) -> Vec<Row> {
    rows.iter().map(|r| Row { rx: r.rx * k, rz: r.rz * k, ..*r }).collect()
}

impl Builder {
    fn loft(&mut self, rows: &[Row], boot: bool, cx_of: impl Fn(&Row) -> f64, cz_of: impl Fn(&Row) -> f64) {
        let r = sorted(rows);
        for w in r.windows(2) {
            let (a, b) = (&w[0], &w[1]);
            if (a.y - b.y).abs() < 1e-6 {
                continue;
            }
            let (ax, bx, az, bz) = (cx_of(a), cx_of(b), cz_of(a), cz_of(b));
            let (pa, pb) = (a.p.unwrap_or(1.0), b.p.unwrap_or(1.0));
            for i in 0..SEG {
                let p0 = ring(ax, a.y, az, a.rx, a.rz, i, pa);
                let p1 = ring(ax, a.y, az, a.rx, a.rz, i + 1, pa);
                let p2 = ring(bx, b.y, bz, b.rx, b.rz, i + 1, pb);
                let p3 = ring(bx, b.y, bz, b.rx, b.rz, i, pb);
                let mut n = cross_n(p0, p1, p3);
                let (mx, mz) = ((p0[0] + p2[0]) / 2.0 - ax, (p0[2] + p2[2]) / 2.0 - az);
                if n[0] * mx + n[2] * mz < 0.0 {
                    n = n.map(|v| -v);
                }
                self.push(Face::new(cat4(p0, p1, p2, p3), n, self.grp), boot);
            }
        }
    }
    fn loft_own(&mut self, rows: &[Row], boot: bool) {
        self.loft(rows, boot, |r| r.cx.unwrap_or(0.0), |r| r.cz.unwrap_or(0.0));
    }
    fn push(&mut self, f: Face, boot: bool) {
        self.faces.push(f);
        self.boot.push(boot);
    }
    fn quad(&mut self, a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3]) {
        self.push(Face::new(cat4(a, b, c, d), cross_n(a, b, d), self.grp), true);
    }
}

fn r(y: f64, rx: f64, rz: f64) -> Row {
    super::pieces::row(y, rx, rz)
}

/// src/characters/neutralBody.js buildNeutralBody: the face list, colours baked from `ramps` (`skin`, `boot`, materials).
pub fn build_neutral_body(ramps: &Ramps, opts: &BodyOpts) -> Vec<Face> {
    let bd = opts.build.clamped();
    let mut b = Builder { faces: Vec::new(), boot: Vec::new(), grp: Group::Body };
    let zero = |_: &Row| 0.0;

    const TP: f64 = 0.58;
    let torso = [
        r(1.66, 0.205, 0.09).p(TP),
        r(1.57, 0.215, 0.096).p(TP),
        r(1.46, 0.208, 0.098).p(TP),
        r(1.33, 0.182, 0.092).p(TP),
        r(1.19, 0.16, 0.082).p(TP),
        r(1.09, 0.162, 0.084).p(TP),
        r(1.04, 0.168, 0.088).p(TP),
        r(0.99, 0.17, 0.09).p(TP),
    ];
    b.loft_own(&girth(&torso, bd.torso), false);
    let trap = [
        r(1.66, 0.086, 0.058).p(0.5).cx(0.0),
        r(1.64, 0.15, 0.07).p(0.5).cx(0.0),
        r(1.61, 0.215, 0.082).p(0.5).cx(0.0),
    ];
    b.loft_own(&girth(&trap, bd.shoulder), false);
    let delt = [
        r(1.64, 0.07, 0.072).p(0.55),
        r(1.6, 0.09, 0.082).p(0.55),
        r(1.55, 0.082, 0.076).p(0.55),
        r(1.5, 0.066, 0.068).p(0.6),
    ];
    let d = girth(&delt, bd.shoulder);
    b.grp = Group::ArmL;
    b.loft(&d, false, |_| -0.24, zero);
    b.grp = Group::ArmR;
    b.loft(&d, false, |_| 0.24, zero);
    b.grp = Group::Body;
    let neck = [r(1.63, 0.078, 0.078).p(0.8), r(1.68, 0.07, 0.072).p(0.8), r(1.73, 0.072, 0.074).p(0.8)];
    b.loft(&girth(&neck, bd.neck), false, zero, |_| -0.01);
    b.grp = Group::Head;
    let jaw = [r(1.7, 0.052, 0.07).cz(0.01), r(1.74, 0.082, 0.105).cz(0.005)];
    let seam = [r(1.79, 0.102, 0.13).cz(-0.005)];
    let skull = [
        r(1.85, 0.108, 0.14).cz(-0.015),
        r(1.92, 0.1, 0.135).cz(-0.02),
        r(1.98, 0.082, 0.108).cz(-0.018),
        r(2.03, 0.045, 0.058).cz(-0.012),
    ];
    let mut head = girth(&jaw, bd.jaw);
    head.extend(girth(&seam, (bd.jaw + bd.skull) / 2.0));
    head.extend(girth(&skull, bd.skull));
    b.loft(&head, false, zero, |r| r.cz.unwrap_or(f64::NAN));
    b.grp = Group::Body;

    let arm = [
        r(1.61, 0.072, 0.075),
        r(1.5, 0.065, 0.068),
        r(1.42, 0.058, 0.06),
        r(1.35, 0.05, 0.056).cz(-0.006),
        r(1.3, 0.056, 0.062).cz(-0.008),
        r(1.22, 0.056, 0.058),
        r(1.16, 0.05, 0.052),
        r(1.06, 0.044, 0.046),
        r(0.99, 0.036, 0.038),
    ];
    let a = girth(&arm, bd.arm);
    b.grp = Group::ArmL;
    b.loft(&a, false, |_| -ARM_X, zero);
    b.grp = Group::ArmR;
    b.loft(&a, false, |_| ARM_X, zero);
    b.grp = Group::Body;
    let hand = |b: &mut Builder, sign: f64| {
        let cx = sign * ARM_X;
        let mitten = [
            r(0.985, 0.036, 0.038),
            r(0.95, 0.052, 0.03),
            r(0.905, 0.054, 0.03),
            r(0.86, 0.048, 0.026),
            r(0.82, 0.036, 0.02),
        ];
        b.loft(&girth(&mitten, bd.hand), false, |_| cx, zero);
        let thumb = [r(0.955, 0.016, 0.02).cz(0.01), r(0.935, 0.02, 0.024).cz(0.018), r(0.912, 0.014, 0.018).cz(0.014)];
        let tx = cx + sign * 0.052 * bd.hand;
        b.loft(&girth(&thumb, bd.hand), false, |_| tx, |r| r.cz.unwrap_or(f64::NAN));
    };
    b.grp = Group::ArmL;
    hand(&mut b, -1.0);
    b.grp = Group::ArmR;
    hand(&mut b, 1.0);
    b.grp = Group::Body;

    const ANKLE_Y: f64 = 0.1;
    let leg_prof = [
        r(0.1, 0.048, 0.048),
        r(0.22, 0.06, 0.063),
        r(0.34, 0.084, 0.088),
        r(0.44, 0.07, 0.072),
        r(0.5, 0.076, 0.088).cz(0.01),
        r(0.55, 0.072, 0.08),
        r(0.62, 0.086, 0.09),
        r(0.72, 0.096, 0.1),
        r(0.82, 0.112, 0.114),
        r(0.95, 0.12, 0.12),
    ];
    let connect = [r(0.9, 0.12, 0.12).dx(0.0), r(0.96, 0.12, 0.112).dx(0.006), r(1.0, 0.108, 0.1).dx(0.012)];
    let leg = |b: &mut Builder, sign: f64| {
        b.loft(&girth(&leg_prof, bd.leg), false, |_| sign * LEG_X, zero);
        b.loft(&girth(&connect, bd.leg), false, |r| sign * (LEG_X - r.dx), zero);
    };
    b.grp = Group::LegL;
    leg(&mut b, -1.0);
    b.grp = Group::LegR;
    leg(&mut b, 1.0);
    b.grp = Group::Body;

    const ANK: f64 = 0.045;
    let foot = |b: &mut Builder, cx: f64| {
        const SOLE: f64 = 0.005;
        let prof = [
            [-0.062, 0.082, 0.052],
            [-0.025, 0.09, 0.055],
            [0.06, 0.074, 0.058],
            [0.155, 0.056, 0.058],
            [0.235, 0.036, 0.044],
        ];
        for w in prof.windows(2) {
            let ([z0, t0, w0], [z1, t1, w1]) = (w[0], w[1]);
            let (l0, r0, tl0, tr0) = ([cx - w0, SOLE, z0], [cx + w0, SOLE, z0], [cx - w0, t0, z0], [cx + w0, t0, z0]);
            let (l1, r1, tl1, tr1) = ([cx - w1, SOLE, z1], [cx + w1, SOLE, z1], [cx - w1, t1, z1], [cx + w1, t1, z1]);
            b.quad(l0, r0, r1, l1);
            b.quad(tl0, tl1, tr1, tr0);
            b.quad(l0, l1, tl1, tl0);
            b.quad(r0, tr0, tr1, r1);
        }
        let (h, t) = (prof[0], prof[4]);
        b.quad([cx - h[2], SOLE, h[0]], [cx - h[2], h[1], h[0]], [cx + h[2], h[1], h[0]], [cx + h[2], SOLE, h[0]]);
        b.quad([cx - t[2], SOLE, t[0]], [cx + t[2], SOLE, t[0]], [cx + t[2], t[1], t[0]], [cx - t[2], t[1], t[0]]);
        b.loft(&[r(ANKLE_Y, ANK, ANK).cz(0.0), r(0.085, 0.046, 0.05).cz(0.0)], true, |_| cx, zero);
    };
    b.grp = Group::LegL;
    foot(&mut b, -LEG_X);
    b.grp = Group::LegR;
    foot(&mut b, LEG_X);

    let Builder { mut faces, boot, .. } = b;

    let leg_cx = |g: Group| match g {
        Group::LegL => -LEG_X,
        Group::LegR => LEG_X,
        _ => 0.0,
    };
    let arm_cx = |g: Group| match g {
        Group::ArmL => -ARM_X,
        Group::ArmR => ARM_X,
        _ => 0.0,
    };
    let displace = |faces: &mut [Face], z: &Zone, th: f64, z_scale: f64, mat: &str| {
        for f in faces.iter_mut() {
            if !z.groups.contains(&f.g) {
                continue;
            }
            let c = f.centre();
            if c[1] < z.y_lo || c[1] > z.y_hi {
                continue;
            }
            if (z.z_lo != f64::NEG_INFINITY || z.z_hi != f64::INFINITY) && (c[2] < z.z_lo || c[2] > z.z_hi) {
                continue;
            }
            let cx = if z.leg {
                leg_cx(f.g)
            } else if z.arm {
                arm_cx(f.g)
            } else {
                0.0
            };
            for i in 0..4 {
                let (x, zz) = (f.p[i * 3] - cx, f.p[i * 3 + 2]);
                let rr = hypot(&[x, zz]);
                let rr = if rr == 0.0 || rr.is_nan() { 1.0 } else { rr };
                f.p[i * 3] = cx + x + (x / rr) * th;
                f.p[i * 3 + 2] = zz + (zz / rr) * th * z_scale;
            }
            f.mat = Some(mat.to_string());
        }
    };
    for z in &opts.cloth_zones {
        displace(&mut faces, z, z.th.unwrap_or(0.008), 1.0, z.mat.as_deref().unwrap_or("cloth"));
    }
    for z in &opts.armor_zones {
        displace(&mut faces, z, z.th.unwrap_or(0.02), z.z_scale.unwrap_or(1.0), z.mat.as_deref().unwrap_or("steel"));
    }

    for f in faces.iter_mut() {
        for i in 0..4 {
            f.p[i * 3 + 1] *= HSCALE;
        }
    }

    let wy = WRIST_JUNCTION_Y * HSCALE;
    for f in faces.iter_mut() {
        if f.g != Group::ArmL && f.g != Group::ArmR {
            continue;
        }
        if f.centre()[1] >= wy {
            continue;
        }
        let left = f.g == Group::ArmL;
        let px = if left { -ARM_X } else { ARM_X };
        let a = if left { 1.0 } else { -1.0 } * HAND_REST_ROLL;
        let (c, s) = (v8math::cos(a), v8math::sin(a));
        for i in 0..4 {
            let (dx, dz) = (f.p[i * 3] - px, f.p[i * 3 + 2]);
            f.p[i * 3] = px + c * dx + s * dz;
            f.p[i * 3 + 2] = -s * dx + c * dz;
        }
        let (nx, nz) = (f.n[0], f.n[2]);
        f.n[0] = c * nx + s * nz;
        f.n[2] = -s * nx + c * nz;
    }

    // Every pair, in ascending j: the JS bins centroids into AO_R cells and sums the sorted neighbours, which is
    // exactly this walk's order and set (no face past AO_R contributes).
    let cen: Vec<[f64; 3]> = faces.iter().map(Face::centre).collect();
    const AO_R: f64 = 0.11;
    const AO_K: f64 = 0.55;
    let ao: Vec<f64> = (0..faces.len())
        .map(|i| {
            let (c, n) = (cen[i], faces[i].n);
            let mut occ = 0.0;
            for (j, cj) in cen.iter().enumerate() {
                if j == i {
                    continue;
                }
                let (dx, dy, dz) = (cj[0] - c[0], cj[1] - c[1], cj[2] - c[2]);
                if dx.abs() > AO_R || dy.abs() > AO_R || dz.abs() > AO_R {
                    continue;
                }
                let d = hypot3(dx, dy, dz);
                if !(1e-4..=AO_R).contains(&d) {
                    continue;
                }
                let facing = (dx * n[0] + dy * n[1] + dz * n[2]) / d;
                if facing > 0.25 {
                    occ += (1.0 - d / AO_R) * facing;
                }
            }
            (1.0 - (occ * AO_K * 0.12).min(1.0)).max(0.45)
        })
        .collect();
    let skin = &ramps["skin"];
    for (i, f) in faces.iter_mut().enumerate() {
        let it = (key_light(&f.n) * 0.9 + 0.15).max(0.08) * ao[i];
        let ramp: &[Rgb] = match &f.mat {
            Some(m) => opts.mats.get(m).or(ramps.get(m)).or(opts.cloth.as_ref()).unwrap_or(skin),
            None if boot[i] => &ramps["boot"],
            None => skin,
        };
        let iv = it.clamp(0.04, 1.0);
        f.i = iv;
        let last = ramp.len() as f64 - 1.0;
        f.c = ramp[js_round(iv * last).min(last).max(0.0) as usize];
    }
    faces
}
