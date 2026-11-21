//! src/world/superDungeon/sdWorksModel.js: the Works, the broken clock's own gears turning far below the islands: the train laid so its
//! gears mesh, one gear's mesh (`lay_gear`, which the islands' gear rims lay too), and the matrix that turns each.

use super::{Faces, Uv, SD_REALM_ORIGIN, V3};
use crate::makers::js::{cos, sin, PI};

/// The Works' record (the realm's archive, src/world/superDungeon/sdHangArt.js): dark brass, its tip band alight.
pub const SD_WORKS_RECORD: u32 = 80;
pub const SD_WORKS_TIP_V: [f64; 2] = [0.02, 0.1];
pub const SD_WORKS_FACE_V: f64 = 0.14;
pub const SD_WORKS_PITCH: f64 = 2.6;

/// worksPitchR: a gear's pitch radius, `teeth` of SD_WORKS_PITCH round it.
pub fn works_pitch_r(teeth: f64) -> f64 {
    (SD_WORKS_PITCH * teeth) / (2.0 * PI)
}

/// A gear's shape (GearShape).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GearShape {
    pub out: f64,
    pub inn: f64,
    pub rim: f64,
    pub h: f64,
    pub hub: f64,
    pub hub_proud: f64,
    pub spokes: u32,
    pub spoke_w: f64,
    pub tip_w: f64,
    pub root_w: f64,
    pub glint: f64,
}

pub const SD_WORKS_TOOTH: GearShape = GearShape {
    out: 1.1,
    inn: 1.3,
    rim: 0.16,
    h: 3.2,
    hub: 0.17,
    hub_proud: 0.3,
    spokes: 6,
    spoke_w: 0.07,
    tip_w: 0.3,
    root_w: 0.52,
    glint: 0.3,
};

/// A gear of the train: its teeth, pitch radius, axle (x, z) and top's height y (the realm's frame), its turn a tick,
/// its first tooth's bearing, whether the phones' tier keeps it, and its place in the dungeon's frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrainGear {
    pub teeth: u32,
    pub r: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub w: f64,
    pub phase: f64,
    pub lite: bool,
    pub at: V3,
}

enum Link {
    Driver(f64, f64),
    Mesh(usize, f64),
    Axle(usize),
}

/// SD_WORKS: the train (layTrain over its four).
pub fn sd_works() -> Vec<TrainGear> {
    let spec = [
        (96, Link::Driver(-42.0, 64.0), -270.0, false),
        (48, Link::Mesh(0, 58.0), -270.0, false),
        (72, Link::Axle(1), -244.0, true),
        (64, Link::Mesh(2, 74.0), -244.0, true),
    ];
    let mut out: Vec<TrainGear> = Vec::new();
    for (teeth, link, y, lite) in spec {
        let r = works_pitch_r(teeth as f64);
        let (x, z, w, phase) = match link {
            Link::Driver(dx, dz) => (dx, dz, (2.0 * PI) / teeth as f64, 0.0),
            Link::Mesh(i, bearing) => {
                let d = out[i];
                let b = (bearing * PI) / 180.0;
                (
                    d.x + cos(b) * (d.r + r),
                    d.z + sin(b) * (d.r + r),
                    (-d.w * d.r) / r,
                    b + PI - (d.r * (d.phase - b) + SD_WORKS_PITCH / 2.0) / r,
                )
            }
            Link::Axle(i) => (out[i].x, out[i].z, out[i].w, 0.0),
        };
        let at = [SD_REALM_ORIGIN[0] + x, SD_REALM_ORIGIN[1] + y, SD_REALM_ORIGIN[2] + z];
        out.push(TrainGear { teeth, r, x, y, z, w, phase, lite, at });
    }
    out
}

/// worksAngle: a gear's bearing after `ticks` of the escapement.
pub fn works_angle(g: &TrainGear, ticks: f64) -> f64 {
    g.phase + g.w * ticks
}

/// SD_HANG_NOW: the moment's slots (ticks, swing, far).
pub const SD_HANG_NOW_TICKS: usize = 0;
pub const SD_HANG_NOW_SWING: usize = 1;
pub const SD_HANG_NOW_FAR: usize = 2;

/// layGear's options (the JS's defaults by `GearOpts::new`).
pub struct GearOpts<'a> {
    pub r: f64,
    pub teeth: u32,
    pub at: &'a dyn Fn(f64, f64, f64) -> V3,
    pub phase: f64,
    pub shape: GearShape,
    pub under: bool,
    pub tip_v: [f64; 2],
    pub uv_m: f64,
    pub face_uv: Option<&'a dyn Fn(f64, f64, f64) -> Uv>,
    pub spokes: bool,
}

impl<'a> GearOpts<'a> {
    pub fn new(r: f64, teeth: u32, at: &'a dyn Fn(f64, f64, f64) -> V3) -> Self {
        Self {
            r,
            teeth,
            at,
            phase: 0.0,
            shape: SD_WORKS_TOOTH,
            under: false,
            tip_v: SD_WORKS_TIP_V,
            uv_m: 2.0,
            face_uv: None,
            spokes: true,
        }
    }
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(u: V3, v: V3) -> V3 {
    [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]
}

/// layGear: one gear laid into `f` on record `rec` in the frame `o.at(u, w, y)`, each face wound out of the gear.
pub fn lay_gear(f: &mut Faces, rec: u32, o: &GearOpts) {
    let s = o.shape;
    let (r, teeth) = (o.r, o.teeth as f64);
    let pitch = (2.0 * PI) / teeth;
    let md = (2.0 * r) / teeth;
    let rt = r + s.out * md;
    let rr = r - s.inn * md;
    let ri = rr - s.rim * r;
    let rh = s.hub * r;
    let (top, bot) = (s.h / 2.0, -s.h / 2.0);
    let (hub_top, hub_bot) = (top * (1.0 + s.hub_proud), bot * (1.0 + s.hub_proud));
    let at = o.at;
    let p = |rad: f64, a: f64, y: f64| at(cos(a) * rad, sin(a) * rad, y);
    let uv = |rad: f64, a: f64| -> Uv {
        match o.face_uv {
            Some(fu) => fu(cos(a) * rad, sin(a) * rad, rt),
            None => [(cos(a) * rad) / o.uv_m, (sin(a) * rad) / o.uv_m],
        }
    };
    let (above, below) = (at(0.0, 0.0, 1e4), at(0.0, 0.0, -1e4));
    #[allow(clippy::too_many_arguments)]
    fn away(f: &mut Faces, rec: u32, a: V3, b: V3, c: V3, d: V3, ua: Uv, ub: Uv, uc: Uv, ud: Uv, from: V3) {
        let n = cross(sub(b, a), sub(c, a));
        let m = sub([(a[0] + c[0]) / 2.0, (a[1] + c[1]) / 2.0, (a[2] + c[2]) / 2.0], from);
        if n[0] * m[0] + n[1] * m[1] + n[2] * m[2] >= 0.0 {
            f.quad(rec, a, b, c, d, ua, ub, uc, ud);
        } else {
            f.quad(rec, d, c, b, a, ud, uc, ub, ua);
        }
    }
    let sides_of = |t: f64, b: f64| -> Vec<(f64, V3)> {
        if o.under {
            vec![(t, below), (b, above)]
        } else {
            vec![(t, below)]
        }
    };
    let sides = sides_of(top, bot);
    let tv = o.tip_v;
    for k in 0..o.teeth {
        let c = o.phase + k as f64 * pitch;
        let (a0, a1) = (c - pitch / 2.0, c + pitch / 2.0);
        let (t0, t1) = (c - (pitch * s.tip_w) / 2.0, c + (pitch * s.tip_w) / 2.0);
        let (q0, q1) = (c - (pitch * s.root_w) / 2.0, c + (pitch * s.root_w) / 2.0);
        let next = q0 + pitch;
        let in_rim = p((ri + rr) / 2.0, c, 0.0);
        let in_tooth = p((rr + rt) / 2.0, c, 0.0);
        for &(y, from) in &sides {
            away(
                f,
                rec,
                p(ri, a0, y),
                p(ri, a1, y),
                p(rr, a1, y),
                p(rr, a0, y),
                uv(ri, a0),
                uv(ri, a1),
                uv(rr, a1),
                uv(rr, a0),
                from,
            );
            let g = 1.0 - s.glint;
            let rg = rr + (rt - rr) * g;
            let (g0, g1) = (q0 + (t0 - q0) * g, q1 + (t1 - q1) * g);
            away(
                f,
                rec,
                p(rr, q0, y),
                p(rr, q1, y),
                p(rg, g1, y),
                p(rg, g0, y),
                uv(rr, q0),
                uv(rr, q1),
                uv(rg, g1),
                uv(rg, g0),
                from,
            );
            away(
                f,
                rec,
                p(rg, g0, y),
                p(rg, g1, y),
                p(rt, t1, y),
                p(rt, t0, y),
                [0.0, tv[0]],
                [1.0, tv[0]],
                [1.0, tv[1]],
                [0.0, tv[1]],
                from,
            );
        }
        away(
            f,
            rec,
            p(rt, t0, bot),
            p(rt, t1, bot),
            p(rt, t1, top),
            p(rt, t0, top),
            [0.0, tv[0]],
            [1.0, tv[0]],
            [1.0, tv[1]],
            [0.0, tv[1]],
            in_tooth,
        );
        away(
            f,
            rec,
            p(rr, q0, bot),
            p(rt, t0, bot),
            p(rt, t0, top),
            p(rr, q0, top),
            [0.0, 0.2],
            [0.1, 0.2],
            [0.1, 0.3],
            [0.0, 0.3],
            in_tooth,
        );
        away(
            f,
            rec,
            p(rr, q1, bot),
            p(rt, t1, bot),
            p(rt, t1, top),
            p(rr, q1, top),
            [0.0, 0.2],
            [0.1, 0.2],
            [0.1, 0.3],
            [0.0, 0.3],
            in_tooth,
        );
        away(
            f,
            rec,
            p(rr, q1, bot),
            p(rr, next, bot),
            p(rr, next, top),
            p(rr, q1, top),
            [0.0, 0.4],
            [0.2, 0.4],
            [0.2, 0.5],
            [0.0, 0.5],
            in_rim,
        );
        away(
            f,
            rec,
            p(ri, a0, bot),
            p(ri, a1, bot),
            p(ri, a1, top),
            p(ri, a0, top),
            [0.0, 0.6],
            [0.2, 0.6],
            [0.2, 0.7],
            [0.0, 0.7],
            p(rr, c, 0.0),
        );
    }
    const H: u32 = 16;
    let mid = at(0.0, 0.0, 0.0);
    for k in 0..H {
        let (a0, a1) = ((k as f64 / H as f64) * 2.0 * PI, ((k as f64 + 1.0) / H as f64) * 2.0 * PI);
        for (y, from) in sides_of(hub_top, hub_bot) {
            let ctr = at(0.0, 0.0, y);
            let (p0, p1) = (p(rh, a0, y), p(rh, a1, y));
            let n = cross(sub(p0, ctr), sub(p1, ctr));
            let m = sub(ctr, from);
            if n[0] * m[0] + n[1] * m[1] + n[2] * m[2] >= 0.0 {
                f.tri(rec, ctr, p0, p1, [0.0, 0.5], uv(rh, a0), uv(rh, a1));
            } else {
                f.tri(rec, ctr, p1, p0, [0.0, 0.5], uv(rh, a1), uv(rh, a0));
            }
        }
        away(
            f,
            rec,
            p(rh, a0, hub_bot),
            p(rh, a1, hub_bot),
            p(rh, a1, hub_top),
            p(rh, a0, hub_top),
            [0.0, 0.8],
            [0.1, 0.8],
            [0.1, 0.9],
            [0.0, 0.9],
            mid,
        );
    }
    if o.spokes {
        for k in 0..s.spokes {
            let a = o.phase + (k as f64 / s.spokes as f64) * 2.0 * PI + pitch / 2.0;
            let hw = s.spoke_w * r;
            let (ca, sa) = (cos(a), sin(a));
            let q = |rad: f64, side: f64, y: f64| at(ca * rad - sa * side, sa * rad + ca * side, y);
            let (ty, by) = (top * 0.7, bot * 0.7);
            let inside = q((rh + ri) / 2.0, 0.0, 0.0);
            for (y, from) in sides_of(ty, by) {
                away(
                    f,
                    rec,
                    q(rh, -hw, y),
                    q(ri, -hw, y),
                    q(ri, hw, y),
                    q(rh, hw, y),
                    [0.0, 0.3],
                    [0.6, 0.3],
                    [0.6, 0.35],
                    [0.0, 0.35],
                    from,
                );
            }
            for sd in [-1.0, 1.0] {
                away(
                    f,
                    rec,
                    q(rh, sd * hw, by),
                    q(ri, sd * hw, by),
                    q(ri, sd * hw, ty),
                    q(rh, sd * hw, ty),
                    [0.0, 0.4],
                    [0.6, 0.4],
                    [0.6, 0.45],
                    [0.0, 0.45],
                    inside,
                );
            }
        }
    }
}

/// buildWorksGear: a gear of the Works in its own frame (axle +y, top face at y 0, first tooth at bearing 0).
pub fn build_works_gear(g: &TrainGear) -> crate::mesh::ModelMesh {
    let mut f = Faces::new();
    let h = SD_WORKS_TOOTH.h / 2.0;
    let at = move |u: f64, w: f64, y: f64| [u, y - h, w];
    let face_uv = |u: f64, w: f64, tip_r: f64| -> Uv {
        [0.5 + u / (2.0 * tip_r), SD_WORKS_FACE_V + (1.0 - SD_WORKS_FACE_V) * (0.5 + w / (2.0 * tip_r))]
    };
    let mut o = GearOpts::new(g.r, g.teeth, &at);
    o.face_uv = Some(&face_uv);
    lay_gear(&mut f, SD_WORKS_RECORD, &o);
    f.pack()
}

/// worksMatrix: gear `g` turned about its axle to its bearing at the moment `now` (column-major, 32-bit).
pub fn works_matrix(g: &TrainGear, now: &[f64]) -> [f32; 16] {
    let a = works_angle(g, now[SD_HANG_NOW_TICKS]);
    let (c, s) = (cos(a), sin(a));
    [c, 0.0, s, 0.0, 0.0, 1.0, 0.0, 0.0, -s, 0.0, c, 0.0, g.at[0], g.at[1], g.at[2], 1.0].map(|v| v as f32)
}
