//! Port of src/world/fissureModel.js: a brass fissure, made on the gate's faces under its own art (fissureArt.js), as
//! the fallen star's crater is. The land keeps its triangles: the scorch and the crack lie draped on the ground, and
//! the quake reads in what stands on it - slabs heaved up along both lips, and the wreckage round it (cogs on their
//! edges, a split pipe, a fallen pillar). Its own frame: x along the crack, z across, y up from the heart.

// The JS turns by 6.28, not by TAU: the rolls' angles keep its number.
#![allow(clippy::approx_constant)]

use crate::fissure::{rec, FISSURE_ARCHIVE};
use crate::makers::js::{cos, hypot, sin, PI};
use crate::mesh::ModelMesh;
use crate::sd::{cross, dot, sub, Faces, Uv, V3};

/// The crack: its length, its widest, and how far it wanders either side of its axis.
pub const FISSURE_LEN: f64 = 13.0;
pub const FISSURE_WIDE: f64 = 1.2;
pub const FISSURE_WANDER: f64 = 0.9;
/// The scorched ground about it: its half-length and half-width, and the drape's lift.
pub const FISSURE_SCORCH: [f64; 2] = [9.0, 6.0];
pub const FISSURE_LIFT: f64 = 0.04;
pub const FISSURE_SLABS: usize = 8;
pub const FISSURE_COGS: usize = 3;
/// The grass none grows on, metres from the heart.
pub const FISSURE_BARE_R: f64 = FISSURE_SCORCH[0] + 1.0;
const COG_TIP: f64 = 1.12;
const COG_THICK: f64 = 0.18;
const PIPE_R: f64 = 0.32;
const PIPE_X0: f64 = -2.4;
const PIPE_X1: f64 = 2.0;
const PILLAR_R: f64 = 0.45;
const PILLAR_X0: f64 = -2.2;
const PILLAR_X1: f64 = 2.0;
const PILLAR_CAP_X: f64 = 2.75;
const PILLAR_CAP_R: f64 = 0.62;
/// How far a body stands clear of a solid piece, metres: a construct and the Colossus.
pub const FISSURE_STAND_CLEAR_FOE: f64 = 0.6;
pub const FISSURE_STAND_CLEAR_COLOSSUS: f64 = 1.0;
const STAND_STEP: f64 = 0.25;
/// The drape's reach (each point the highest ground about it).
const REACH: f64 = 0.5;
/// src/systems/pass/seasonWorld.js SEASON_SALT.
const SEASON_SALT: f64 = 0x5ea50 as f64;

/// A fissure's identity: its night `n`, season stage, area and number `k`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FissureId {
    pub n: f64,
    pub stage: f64,
    pub area: f64,
    pub k: f64,
}

/// src/systems/pass/seasonWorld.js fissureRoll.
pub fn fissure_roll(f: FissureId, j: f64) -> u32 {
    dfo_js::hash32(&[SEASON_SALT, f.n, f.stage, f.area, f.k, j])
}
fn unit(f: FissureId, j: f64) -> f64 {
    f64::from(fissure_roll(f, j)) / 4294967296.0
}

#[allow(clippy::too_many_arguments)]
fn outward(f: &mut Faces, rec: u32, a: V3, b: V3, c: V3, centre: V3, ua: Uv, ub: Uv, uc: Uv) {
    let mid = [
        (a[0] + b[0] + c[0]) / 3.0 - centre[0],
        (a[1] + b[1] + c[1]) / 3.0 - centre[1],
        (a[2] + b[2] + c[2]) / 3.0 - centre[2],
    ];
    if dot(cross(sub(b, a), sub(c, a)), mid) >= 0.0 {
        f.tri(rec, a, b, c, ua, ub, uc);
    } else {
        f.tri(rec, a, c, b, ua, uc, ub);
    }
}
#[allow(clippy::too_many_arguments)]
fn upward(f: &mut Faces, rec: u32, a: V3, b: V3, c: V3, ua: Uv, ub: Uv, uc: Uv) {
    if cross(sub(b, a), sub(c, a))[1] >= 0.0 {
        f.tri(rec, a, b, c, ua, ub, uc);
    } else {
        f.tri(rec, a, c, b, ua, uc, ub);
    }
}
/// A point turned about y by `a` (radians) and moved to (x, z).
fn turn(p: V3, a: f64, x: f64, z: f64) -> V3 {
    [x + p[0] * cos(a) - p[2] * sin(a), p[1], z + p[0] * sin(a) + p[2] * cos(a)]
}
fn js_sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpinePoint {
    pub x: f64,
    pub z: f64,
    pub w: f64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slab {
    pub x: f64,
    pub z: f64,
    pub len: f64,
    pub wid: f64,
    pub lift: f64,
    pub side: f64,
    pub a: f64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cog {
    pub x: f64,
    pub z: f64,
    pub r: f64,
    pub a: f64,
    pub lean: f64,
}
/// The pipe (`gap` its split) or the pillar (`gap` 0).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub x: f64,
    pub z: f64,
    pub a: f64,
    pub gap: f64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct FissureLayout {
    pub spine: Vec<SpinePoint>,
    pub branches: Vec<Vec<SpinePoint>>,
    pub slabs: Vec<Slab>,
    pub cogs: Vec<Cog>,
    pub pipe: Piece,
    pub pillar: Piece,
}

/// `fissureLayout(f)`: where its parts stand, in the fissure's frame, from its own rolls.
pub fn fissure_layout(f: FissureId) -> FissureLayout {
    let u = |j: usize| unit(f, (500 + j) as f64);
    const STEPS: usize = 26;
    let (ph, ph2) = (u(0) * 6.28, u(1) * 6.28);
    let spine: Vec<SpinePoint> = (0..=STEPS)
        .map(|i| {
            let t = i as f64 / STEPS as f64;
            let x = (t - 0.5) * FISSURE_LEN;
            let z = FISSURE_WANDER * (0.6 * sin(t * 5.1 + ph) + 0.4 * sin(t * 11.3 + ph2));
            let w = FISSURE_WIDE * libm::pow(sin(PI * t), 0.6) * (0.7 + 0.3 * u(10 + i));
            SpinePoint { x, z, w }
        })
        .collect();
    let branches = (0..3)
        .map(|b| {
            let at = spine[6 + (u(40 + b) * 14.0).floor() as usize];
            let side = if u(43 + b) < 0.5 { -1.0 } else { 1.0 };
            let a = side * (0.5 + 0.6 * u(46 + b));
            let len = 2.0 + 1.6 * u(49 + b);
            (0..=6)
                .map(|i| {
                    let t = i as f64 / 6.0;
                    let jag = if i > 0 && i < 6 { (u(52 + b * 7 + i) - 0.5) * 0.5 } else { 0.0 };
                    SpinePoint {
                        x: at.x + sin(a) * len * t * 0.5 + jag,
                        z: at.z + side * len * t,
                        w: 0.35 * (1.0 - t) + 0.02,
                    }
                })
                .collect()
        })
        .collect();
    let slabs = (0..FISSURE_SLABS)
        .map(|i| {
            let side = if i % 2 == 1 { 1.0 } else { -1.0 };
            let t = 0.12 + 0.76 * (((i / 2) as f64 + 0.5 * u(60 + i)) / (FISSURE_SLABS / 2) as f64);
            let s = spine[dfo_js::round(t * STEPS as f64) as usize];
            let wid = 0.9 + 0.5 * u(70 + i);
            Slab {
                x: s.x,
                z: s.z + side * (s.w / 2.0 + wid / 2.0 + 0.05),
                len: 1.6 + 1.0 * u(80 + i),
                wid,
                lift: 0.35 + 0.45 * u(90 + i),
                side,
                a: (u(100 + i) - 0.5) * 0.5,
            }
        })
        .collect();
    // the wreckage each in a sector of its own about the heart (an oval, the crack's way longer), never on the crack
    // nor on another piece
    let at = |j: usize, mid: f64, spread: f64, r0: f64, r1: f64| {
        let a = mid + (u(j) - 0.5) * 2.0 * spread;
        let r = r0 + (r1 - r0) * u(j + 1);
        [cos(a) * r * 1.25, sin(a) * r]
    };
    let cog_sectors = [(0.0, 0.2), (PI, 0.2), (-PI / 2.0 + 0.75, 0.22)];
    let cogs = (0..FISSURE_COGS)
        .map(|i| {
            let (mid, spread) = cog_sectors[i];
            let [x, z] = at(120 + i * 2, mid, spread, 6.0, 7.5);
            Cog { x, z, r: 0.5 + 0.6 * u(130 + i), a: u(135 + i) * 6.28, lean: (u(140 + i) - 0.5) * 0.7 }
        })
        .collect();
    let [px, pz] = at(150, -PI / 2.0 - 0.75, 0.22, 5.0, 6.5);
    let [qx, qz] = at(160, PI / 2.0, 0.35, 5.0, 6.5);
    FissureLayout {
        spine,
        branches,
        slabs,
        cogs,
        pipe: Piece { x: px, z: pz, a: (u(152) - 0.5) * 1.0, gap: 0.5 + 0.4 * u(153) },
        pillar: Piece { x: qx, z: qz, a: (u(162) - 0.5) * 1.0, gap: 0.0 },
    }
}

/// `fissureVents(f)`: three vents along the crack, `[x, z]` in the fissure's frame.
pub fn fissure_vents(f: FissureId) -> [[f64; 2]; 3] {
    let spine = fissure_layout(f).spine;
    [0.3, 0.55, 0.8].map(|t: f64| {
        let s = spine[dfo_js::round(t * (spine.len() - 1) as f64) as usize];
        [s.x, s.z]
    })
}

/// A box footprint: half-extents along its own x and z, turned by `a`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolidBox {
    pub x: f64,
    pub z: f64,
    pub a: f64,
    pub hx: f64,
    pub hz: f64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rod {
    pub x0: f64,
    pub z0: f64,
    pub x1: f64,
    pub z1: f64,
    pub r: f64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Solids {
    pub boxes: Vec<SolidBox>,
    pub rods: [Rod; 2],
}

/// `fissureSolids(L)`: the solid pieces' footprints in the fissure's frame.
pub fn fissure_solids(l: &FissureLayout) -> Solids {
    let mut boxes: Vec<SolidBox> =
        l.slabs.iter().map(|s| SolidBox { x: s.x, z: s.z, a: s.a, hx: s.len / 2.0, hz: s.wid / 2.0 }).collect();
    for g in &l.cogs {
        boxes.push(SolidBox {
            x: g.x,
            z: g.z,
            a: g.a,
            hx: COG_THICK / 2.0 + g.r * COG_TIP * sin(g.lean).abs(),
            hz: g.r * COG_TIP,
        });
    }
    let rod = |o: &Piece, x0: f64, x1: f64, r: f64| {
        let (p, q) = (turn([x0, 0.0, 0.0], o.a, o.x, o.z), turn([x1, 0.0, 0.0], o.a, o.x, o.z));
        Rod { x0: p[0], z0: p[2], x1: q[0], z1: q[2], r }
    };
    Solids {
        boxes,
        rods: [
            rod(&l.pipe, PIPE_X0, PIPE_X1, PIPE_R),
            rod(&l.pillar, PILLAR_X0, PILLAR_CAP_X, PILLAR_R.max(PILLAR_CAP_R)),
        ],
    }
}

/// `solidClearance(S, x, z)`: how far (x, z) stands from the nearest solid footprint, metres (0 inside one).
pub fn solid_clearance(s: &Solids, x: f64, z: f64) -> f64 {
    let mut best = f64::INFINITY;
    for b in &s.boxes {
        let (dx, dz, c, sn) = (x - b.x, z - b.z, cos(b.a), sin(b.a));
        let u = (dx * c + dz * sn).abs() - b.hx;
        let v = (-dx * sn + dz * c).abs() - b.hz;
        best = best.min(hypot(&[u.max(0.0), v.max(0.0)]));
    }
    for r in &s.rods {
        let (ex, ez) = (r.x1 - r.x0, r.z1 - r.z0);
        let den = ex * ex + ez * ez;
        let den = if den == 0.0 || den.is_nan() { 1.0 } else { den };
        let t = (((x - r.x0) * ex + (z - r.z0) * ez) / den).clamp(0.0, 1.0);
        best = best.min((hypot(&[x - r.x0 - t * ex, z - r.z0 - t * ez]) - r.r).max(0.0));
    }
    best
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stands {
    pub foes: Vec<[f64; 2]>,
    pub colossus: Option<[f64; 2]>,
}

/// `fissureStands(f, n, { ring, colossus })`: where the camp stands, in the fissure's frame.
pub fn fissure_stands(f: FissureId, n: usize, ring: [f64; 2], colossus: bool) -> Stands {
    let l = fissure_layout(f);
    let s = fissure_solids(&l);
    let mut col: Option<[f64; 2]> = None;
    let ends = [l.spine[l.spine.len() - 1], l.spine[0]];
    let mut d = STAND_STEP;
    while colossus && col.is_none() && d <= ring[1] * 2.0 {
        for e in &ends {
            let x = e.x + js_sign(e.x) * d;
            if solid_clearance(&s, x, e.z) >= FISSURE_STAND_CLEAR_COLOSSUS {
                col = Some([x, e.z]);
                break;
            }
        }
        d += STAND_STEP;
    }
    let free = |x: f64, z: f64| {
        solid_clearance(&s, x, z) >= FISSURE_STAND_CLEAR_FOE
            && col.is_none_or(|c| {
                hypot(&[x - c[0], z - c[1]]) >= FISSURE_STAND_CLEAR_COLOSSUS + FISSURE_STAND_CLEAR_FOE + 1.0
            })
    };
    const ANGLES: usize = 48;
    let mut spots: Vec<(f64, f64, f64)> = Vec::new();
    for k in 0..ANGLES {
        let a = (k as f64 / ANGLES as f64) * 2.0 * PI;
        let mut r = ring[0];
        while r <= ring[1] + 1e-9 {
            if free(cos(a) * r, sin(a) * r) {
                spots.push((a, cos(a) * r, sin(a) * r));
                break;
            }
            r += STAND_STEP;
        }
    }
    let apart = |p: usize, q: usize| {
        let da = spots[p].0 - spots[q].0;
        crate::makers::js::atan2(sin(da), cos(da)).abs()
    };
    let mut picked: Vec<usize> = if spots.is_empty() { vec![] } else { vec![0] };
    while picked.len() < n.min(spots.len()) {
        let (mut best, mut bd) = (None, -1.0);
        for i in 0..spots.len() {
            if picked.contains(&i) {
                continue;
            }
            let d = picked.iter().map(|&p| apart(p, i)).fold(f64::INFINITY, f64::min);
            if d > bd {
                bd = d;
                best = Some(i);
            }
        }
        picked.push(best.expect("a spot is left"));
    }
    let mut foes: Vec<[f64; 2]> = picked.iter().map(|&i| [spots[i].1, spots[i].2]).collect();
    // a ring with no room: the rest past its outer edge, on the angles the room left
    for i in foes.len()..n {
        let (a, r) = ((i as f64 / n as f64) * 2.0 * PI, ring[1] + 4.0);
        foes.push([cos(a) * r, sin(a) * r]);
    }
    foes.truncate(n);
    Stands { foes, colossus: col }
}

/// Which parts `build_fissure_model` makes: `ground` the scorch and the crack, `solid` the slabs and the wreckage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FissureParts {
    pub ground: bool,
    pub solid: bool,
}
impl Default for FissureParts {
    fn default() -> Self {
        Self { ground: true, solid: true }
    }
}

/// A column lying along its own x, sunk into the ground, each end capped (a piece of pipe or the pillar's shaft).
#[allow(clippy::too_many_arguments)]
fn column(
    f: &mut Faces,
    o: &Piece,
    y: f64,
    x0: f64,
    x1: f64,
    radius: f64,
    sides: usize,
    wall: u32,
    cap: u32,
    tilt: f64,
) {
    let ring = |x: f64| -> Vec<V3> {
        (0..sides)
            .map(|j| {
                let a = (j as f64 / sides as f64) * 2.0 * PI;
                [x, sin(a) * radius + x * tilt, cos(a) * radius]
            })
            .collect()
    };
    let place = |p: V3| {
        let q = turn(p, o.a, o.x, o.z);
        [q[0], q[1] + y, q[2]]
    };
    let a: Vec<V3> = ring(x0).into_iter().map(place).collect();
    let b: Vec<V3> = ring(x1).into_iter().map(place).collect();
    let c = place([(x0 + x1) / 2.0, ((x0 + x1) / 2.0) * tilt, 0.0]);
    for j in 0..sides {
        let j1 = (j + 1) % sides;
        let (v0, v1, l) = (j as f64 / sides as f64, (j + 1) as f64 / sides as f64, (x1 - x0) / 2.0);
        outward(f, wall, a[j], a[j1], b[j1], c, [0.0, v0], [0.0, v1], [l, v1]);
        outward(f, wall, a[j], b[j1], b[j], c, [0.0, v0], [l, v1], [l, v0]);
    }
    for (r, x) in [(&a, x0), (&b, x1)] {
        let m = place([x, x * tilt, 0.0]);
        let rim = |j: usize| {
            let t = (j as f64 / sides as f64) * 6.28;
            [0.5 + 0.5 * sin(t), 0.5 + 0.5 * cos(t)]
        };
        for j in 0..sides {
            outward(f, cap, m, r[j], r[(j + 1) % sides], c, [0.5, 0.5], rim(j), rim(j + 1));
        }
    }
}

/// `buildFissureModel(fz, heightAt, parts)`: the fissure's model in its frame. `height_at(x, z)` is the ground over
/// the heart's at a point of the frame (0 where nothing answers). Sub-meshes by the archive's records.
pub fn build_fissure_model(fz: FissureId, height_at: &dyn Fn(f64, f64) -> f64, parts: FissureParts) -> ModelMesh {
    let h = |x: f64, z: f64| {
        let v = height_at(x, z);
        if v.is_finite() {
            v
        } else {
            0.0
        }
    };
    let d = REACH * std::f64::consts::FRAC_1_SQRT_2;
    let ride = |x: f64, z: f64| {
        [
            h(x + REACH, z),
            h(x - REACH, z),
            h(x, z + REACH),
            h(x, z - REACH),
            h(x + d, z + d),
            h(x - d, z + d),
            h(x + d, z - d),
            h(x - d, z - d),
        ]
        .into_iter()
        .fold(h(x, z), f64::max)
    };
    let mut f = Faces::new();
    let l = fissure_layout(fz);
    let u = |j: usize| unit(fz, (700 + j) as f64);
    if parts.ground {
        // the scorch: an irregular oval in rings out from the heart, each point on the highest ground about it
        const RINGS: usize = 7;
        const SEGS: usize = 36;
        let [a_len, b_len] = FISSURE_SCORCH;
        let edge: Vec<f64> = (0..=SEGS).map(|s| 0.78 + 0.22 * u(s % SEGS)).collect();
        let grid: Vec<Vec<(V3, Uv)>> = (0..=RINGS)
            .map(|ri| {
                (0..=SEGS)
                    .map(|si| {
                        let a = (si as f64 / SEGS as f64) * 2.0 * PI;
                        let q = (ri as f64 / RINGS as f64) * if ri == RINGS { edge[si] } else { 1.0 };
                        let (x, z) = (cos(a) * a_len * q, sin(a) * b_len * q);
                        ([x, ride(x, z) + FISSURE_LIFT, z], [x / 4.0, z / 4.0])
                    })
                    .collect()
            })
            .collect();
        for ri in 0..RINGS {
            for si in 0..SEGS {
                let (a, b, c, dd) = (grid[ri][si], grid[ri][si + 1], grid[ri + 1][si + 1], grid[ri + 1][si]);
                if ri > 0 {
                    upward(&mut f, rec::EARTH, a.0, b.0, c.0, a.1, b.1, c.1);
                }
                upward(&mut f, rec::EARTH, a.0, c.0, dd.0, a.1, c.1, dd.1);
            }
        }
        // the crack and its branches: a strip along each spine, a hand over the scorch, v across it
        let strip = |f: &mut Faces, pts: &[SpinePoint], lift: f64| {
            let mut run = 0.0;
            for w in pts.windows(2) {
                let (p, q) = (w[0], w[1]);
                let (dx, dz) = (q.x - p.x, q.z - p.z);
                let len = hypot(&[dx, dz]);
                let len = if len == 0.0 { 1.0 } else { len };
                let (nx, nz) = (-dz / len, dx / len);
                let side = |s: SpinePoint, sgn: f64| {
                    let (x, z) = (s.x + nx * sgn * s.w / 2.0, s.z + nz * sgn * s.w / 2.0);
                    [x, ride(x, z) + lift, z]
                };
                let (a, b, c, dd) = (side(p, -1.0), side(p, 1.0), side(q, 1.0), side(q, -1.0));
                let (u0, u1) = (run / 2.0, (run + len) / 2.0);
                upward(f, rec::CRACK, a, b, c, [u0, 0.0], [u0, 1.0], [u1, 1.0]);
                upward(f, rec::CRACK, a, c, dd, [u0, 0.0], [u1, 1.0], [u1, 0.0]);
                run += len;
            }
        };
        strip(&mut f, &l.spine, FISSURE_LIFT + 0.03);
        for br in &l.branches {
            strip(&mut f, br, FISSURE_LIFT + 0.02);
        }
    }
    if parts.solid {
        // the slabs: the earth heaved up along both lips, its crack-side edge lifted, its outer edge sunk
        for s in &l.slabs {
            let (hw, hl) = (s.wid / 2.0, s.len / 2.0);
            let (inner, outer) = (-s.side * hw, s.side * hw);
            let top: [V3; 4] = [[-hl, inner], [hl, inner], [hl, outer], [-hl, outer]].map(|[cx, cz]| {
                let p = turn([cx, 0.0, cz], s.a, s.x, s.z);
                let lift = if cz == inner { s.lift } else { -0.05 };
                [p[0], ride(p[0], p[2]) + lift, p[2]]
            });
            let bot = top.map(|p| [p[0], h(p[0], p[2]) - 0.6, p[2]]);
            let c = [s.x, (top[0][1] + bot[0][1]) / 2.0, s.z];
            outward(&mut f, rec::SLAB, top[0], top[1], top[2], c, [0.0, 0.0], [1.0, 0.0], [1.0, 0.45]);
            outward(&mut f, rec::SLAB, top[0], top[2], top[3], c, [0.0, 0.0], [1.0, 0.45], [0.0, 0.45]);
            for j in 0..4 {
                let j1 = (j + 1) % 4;
                outward(&mut f, rec::SLAB, top[j], top[j1], bot[j1], c, [0.0, 0.55], [1.0, 0.55], [1.0, 1.0]);
                outward(&mut f, rec::SLAB, top[j], bot[j1], bot[j], c, [0.0, 0.55], [1.0, 1.0], [0.0, 1.0]);
            }
        }
        // the cogs: toothed discs on their edges, a third of each in the earth, leaning
        for g in &l.cogs {
            const TEETH: usize = 16;
            const N: usize = TEETH * 4;
            let (t, r) = (COG_THICK, g.r);
            let sink = h(g.x, g.z) + r * 0.62;
            let axis = [cos(g.a), 0.0, sin(g.a)];
            let outline: Vec<[f64; 2]> = (0..N)
                .map(|i| {
                    let q = i % 4;
                    let a = (i as f64 / N as f64) * 2.0 * PI;
                    let rr = if q == 1 || q == 2 { r * COG_TIP } else { r };
                    [cos(a) * rr, sin(a) * rr]
                })
                .collect();
            // the disc's plane holds the up axis and the horizontal one across `axis`, leaning toward `axis`
            let across = [-axis[2], 0.0, axis[0]];
            let up = [axis[0] * sin(g.lean), cos(g.lean), axis[2] * sin(g.lean)];
            let at = |px: f64, py: f64, side: f64| -> V3 {
                [
                    g.x + across[0] * px + up[0] * py + axis[0] * side,
                    sink + up[1] * py,
                    g.z + across[2] * px + up[2] * py + axis[2] * side,
                ]
            };
            let c = [g.x, sink, g.z];
            let fuv = |p: [f64; 2]| [0.5 + p[0] / (2.3 * r), 0.5 + p[1] / (2.3 * r)];
            for side in [-t / 2.0, t / 2.0] {
                let mid = at(0.0, 0.0, side);
                let face_c = [c[0] - axis[0] * side * 4.0, c[1], c[2] - axis[2] * side * 4.0];
                for i in 0..N {
                    let (p0, p1) = (outline[i], outline[(i + 1) % N]);
                    let (a0, a1) = (at(p0[0], p0[1], side), at(p1[0], p1[1], side));
                    outward(&mut f, rec::GEAR, mid, a0, a1, face_c, [0.5, 0.5], fuv(p0), fuv(p1));
                }
            }
            for i in 0..N {
                let (p0, p1) = (outline[i], outline[(i + 1) % N]);
                let (v0, v1) = (i as f64 / N as f64, (i + 1) as f64 / N as f64);
                let (a0, a1) = (at(p0[0], p0[1], -t / 2.0), at(p1[0], p1[1], -t / 2.0));
                let (b0, b1) = (at(p0[0], p0[1], t / 2.0), at(p1[0], p1[1], t / 2.0));
                outward(&mut f, rec::BRASS, a0, a1, b1, c, [v0, 0.0], [v1, 0.0], [v1, 0.2]);
                outward(&mut f, rec::BRASS, a0, b1, b0, c, [v0, 0.0], [v1, 0.2], [v0, 0.2]);
            }
        }
        // the pipe, split: two lengths a gap apart, the shorter kicked up at its broken end
        let p = l.pipe;
        let py = h(p.x, p.z) + PIPE_R * 0.55;
        column(&mut f, &p, py, PIPE_X0, -p.gap / 2.0, PIPE_R, 10, rec::COPPER, rec::BRASS, 0.0);
        column(&mut f, &p, py, p.gap / 2.0, PIPE_X1, PIPE_R, 10, rec::COPPER, rec::BRASS, 0.12);
        // the pillar: an eight-sided shaft on its side, its capital a block at one end
        let q = l.pillar;
        let qy = h(q.x, q.z) + PILLAR_R * 0.7;
        let (x0, x1, cr) = (PILLAR_X1, PILLAR_CAP_X, PILLAR_CAP_R);
        column(&mut f, &q, qy, PILLAR_X0, PILLAR_X1, PILLAR_R, 8, rec::BRASS, rec::STONE, 0.0);
        let cap: [V3; 8] = [
            [x0, -cr, -cr],
            [x1, -cr, -cr],
            [x1, cr, -cr],
            [x0, cr, -cr],
            [x0, -cr, cr],
            [x1, -cr, cr],
            [x1, cr, cr],
            [x0, cr, cr],
        ]
        .map(|[x, y, z]| {
            let t = turn([x, 0.0, z], q.a, q.x, q.z);
            [t[0], qy + y, t[2]]
        });
        let cc = {
            let t = turn([(x0 + x1) / 2.0, 0.0, 0.0], q.a, q.x, q.z);
            [t[0], qy, t[2]]
        };
        for [a, b, c, d] in [[0, 1, 2, 3], [4, 5, 6, 7], [0, 1, 5, 4], [3, 2, 6, 7], [0, 3, 7, 4], [1, 2, 6, 5]] {
            outward(&mut f, rec::STONE, cap[a], cap[b], cap[c], cc, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0]);
            outward(&mut f, rec::STONE, cap[a], cap[c], cap[d], cc, [0.0, 0.0], [1.0, 1.0], [0.0, 1.0]);
        }
    }
    f.pack_in(FISSURE_ARCHIVE)
}
