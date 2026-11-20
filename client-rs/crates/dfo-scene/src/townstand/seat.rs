//! A block's drawn hills as a seat (townStandIns.js blockHillSeat, seatNatureFlat) and the pads a block lays under what
//! its author stood on them (blockHillPatch, hillPad): a flat top just under a model's base over its footprint, and a
//! bank falling until it is under what the block draws, leaving every other model's vertices and every door's approach
//! in the open.

use super::{hill_plan_uv, rmbrp_hill_model, GRASS};
use crate::makers::js::{atan2, cos, hypot, sin, PI};
use crate::makers::meshkit::{MeshBuilder, Model, Tex, Uv, V3};
use crate::mesh::ModelDoor;
use crate::rdb::Placed;
use std::cell::RefCell;
use std::collections::HashMap;

/// How far a model stood on a hill may hang over what is drawn under its footprint, in metres.
pub const HILL_SEAT_TOLERANCE: f64 = 0.15;
/// A model whose base is under this stands on the block's plane.
pub const HILL_SEAT_PLANE: f64 = 0.5;
/// A model more than this over every drawn top under its footprint was hung there by its author.
pub const HILL_SEAT_STAND: f64 = 1.0;
/// The pad's top under the model's base.
pub const HILL_PATCH_SINK: f64 = HILL_SEAT_TOLERANCE / 3.0;
const HILL_PATCH_MARGIN: f64 = 0.25;
const HILL_PATCH_SLOPE: f64 = 1.0;
const HILL_PATCH_TOE: f64 = 0.25;
const HILL_PATCH_STEP: f64 = 0.25;
const HILL_PATCH_GRID: f64 = 1.0;
const HILL_PATCH_RAY: f64 = 1.0;
const HILL_PATCH_FAN: f64 = PI / 6.0;
const HILL_PATCH_STEEPEST: f64 = 8.0;
const HILL_PATCH_ROUNDS: usize = 8;
/// curatedPlacements.js DOOR_APPROACH_M: a door's approach, metres.
pub const DOOR_APPROACH_M: f64 = 4.0;
const CELL: f64 = 2.0;

/// The mesh drawn for a hill id: the town stand-ins' own by default.
pub type Drawn<'m> = &'m dyn Fn(u32) -> Option<&'m Model>;

/// What a host draws for a placement: its positions and its door records.
pub struct PlacedMesh<'a> {
    pub positions: &'a [f32],
    pub doors: &'a [ModelDoor],
}

fn tr(m: &[f32; 16], x: f64, y: f64, z: f64) -> V3 {
    let m = |i: usize| m[i] as f64;
    [
        m(0) * x + m(4) * y + m(8) * z + m(12),
        m(1) * x + m(5) * y + m(9) * z + m(13),
        m(2) * x + m(6) * y + m(10) * z + m(14),
    ]
}

/// The top of the hills a block draws: each triangle in the block's frame with its box, filed by a 2 m grid on ask.
pub struct HillSeat {
    /// Per triangle: a, b, c (xyz each), then minX, maxX, minZ, maxZ.
    tris: Vec<[f64; 13]>,
    cells: RefCell<Option<Grid>>,
}

struct Grid {
    gx: f64,
    gz: f64,
    nz: i64,
    cells: Vec<Vec<usize>>,
}

fn tri_row(a: V3, b: V3, c: V3) -> [f64; 13] {
    [
        a[0],
        a[1],
        a[2],
        b[0],
        b[1],
        b[2],
        c[0],
        c[1],
        c[2],
        a[0].min(b[0]).min(c[0]),
        a[0].max(b[0]).max(c[0]),
        a[2].min(b[2]).min(c[2]),
        a[2].max(b[2]).max(c[2]),
    ]
}

/// blockHillSeat: the block's drawn hills, laid by their matrices; None when it draws none of ours.
pub fn block_hill_seat(models: &[Placed], drawn: Drawn) -> Option<HillSeat> {
    let mut tris = Vec::new();
    for placed in models {
        let Some(mesh) = drawn(placed.model_id) else { continue };
        let p = &mesh.positions;
        let w: Vec<V3> = p.chunks_exact(3).map(|q| tr(&placed.matrix, q[0] as f64, q[1] as f64, q[2] as f64)).collect();
        for t in mesh.indices.chunks_exact(3) {
            tris.push(tri_row(w[t[0] as usize], w[t[1] as usize], w[t[2] as usize]));
        }
    }
    (!tris.is_empty()).then(|| HillSeat { tris, cells: RefCell::new(None) })
}

/// The town stand-ins' hills, as `block_hill_seat` reads them by default.
pub fn drawn_hill_stand_in(id: u32) -> Option<&'static Model> {
    rmbrp_hill_model(id)
}

impl HillSeat {
    fn file(&self) -> Grid {
        let (mut gx, mut gz, mut x1, mut z1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for t in &self.tris {
            gx = gx.min(t[9]);
            x1 = x1.max(t[10]);
            gz = gz.min(t[11]);
            z1 = z1.max(t[12]);
        }
        let nz = ((z1 - gz) / CELL).floor() as i64 + 1;
        let nx = ((x1 - gx) / CELL).floor() as i64 + 1;
        let mut cells = vec![Vec::new(); (nx * nz) as usize];
        for (k, t) in self.tris.iter().enumerate() {
            let (i0, i1) = (((t[9] - gx) / CELL).floor() as i64, ((t[10] - gx) / CELL).floor() as i64);
            let (j0, j1) = (((t[11] - gz) / CELL).floor() as i64, ((t[12] - gz) / CELL).floor() as i64);
            for i in i0..=i1 {
                for j in j0..=j1 {
                    cells[(i * nz + j) as usize].push(k);
                }
            }
        }
        Grid { gx, gz, nz, cells }
    }

    /// The highest drawn triangle over (x, z), or None where none is.
    pub fn top_at(&self, x: f64, z: f64) -> Option<f64> {
        let mut grid = self.cells.borrow_mut();
        let g = grid.get_or_insert_with(|| self.file());
        let (i, j) = (((x - g.gx) / CELL).floor(), ((z - g.gz) / CELL).floor());
        if !(i >= 0.0 && j >= 0.0 && j < g.nz as f64) {
            return None;
        }
        let at = i as usize * g.nz as usize + j as usize;
        let mut top: Option<f64> = None;
        for &k in g.cells.get(at).map(Vec::as_slice).unwrap_or(&[]) {
            let t = &self.tris[k];
            if x < t[9] || x > t[10] || z < t[11] || z > t[12] {
                continue;
            }
            let (ax, az, bx, bz, cx, cz) = (t[0], t[2], t[3], t[5], t[6], t[8]);
            let d = (bz - cz) * (ax - cx) + (cx - bx) * (az - cz);
            if d.abs() < 1e-12 {
                continue; // a face seen edge-on from above
            }
            let l1 = ((bz - cz) * (x - cx) + (cx - bx) * (z - cz)) / d;
            let l2 = ((cz - az) * (x - cx) + (ax - cx) * (z - cz)) / d;
            let l3 = 1.0 - l1 - l2;
            if l1 < -1e-9 || l2 < -1e-9 || l3 < -1e-9 {
                continue;
            }
            let y = l1 * t[1] + l2 * t[4] + l3 * t[7];
            if top.is_none_or(|v| y > v) {
                top = Some(y);
            }
        }
        top
    }

    /// Lay a mesh drawn in the block's own frame (the pads) under the same top.
    pub fn lay(&mut self, mesh: &Model) {
        let p = |i: u32| {
            let i = i as usize * 3;
            [mesh.positions[i] as f64, mesh.positions[i + 1] as f64, mesh.positions[i + 2] as f64]
        };
        for t in mesh.indices.chunks_exact(3) {
            self.tris.push(tri_row(p(t[0]), p(t[1]), p(t[2])));
        }
        *self.cells.get_mut() = None;
    }

    /// The drawn triangles whose boxes meet x0..x1, z0..z1, seen from above: [ax, az, bx, bz, cx, cz].
    pub fn triangles_in(&self, x0: f64, z0: f64, x1: f64, z1: f64) -> Vec<[f64; 6]> {
        self.tris
            .iter()
            .filter(|t| !(t[10] < x0 || t[9] > x1 || t[12] < z0 || t[11] > z1))
            .map(|t| [t[0], t[2], t[3], t[5], t[6], t[8]])
            .collect()
    }
}

/// seatNatureFlat: a nature flat stands on the higher of the ground and the drawn hills' top.
pub fn seat_nature_flat(seat: Option<&HillSeat>, x: f64, z: f64, ground_y: f64) -> f64 {
    match seat.and_then(|s| s.top_at(x, z)) {
        Some(t) if t > ground_y => t,
        _ => ground_y,
    }
}

type P2 = [f64; 2];

/// The convex hull of points [x, z], counter-clockwise (Andrew's monotone chain).
fn hull_xz(points: &[P2]) -> Vec<P2> {
    let mut p = points.to_vec();
    // a NaN compares equal, as the JS comparator's NaN does, rather than panicking
    let by = |d: f64| d.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal);
    p.sort_by(|a, b| by(a[0] - b[0]).then(by(a[1] - b[1])));
    if p.len() < 3 {
        return p;
    }
    let turn = |o: P2, a: P2, b: P2| (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
    let (mut lower, mut upper): (Vec<P2>, Vec<P2>) = (Vec::new(), Vec::new());
    for &q in &p {
        while lower.len() >= 2 && turn(lower[lower.len() - 2], lower[lower.len() - 1], q) <= 1e-9 {
            lower.pop();
        }
        lower.push(q);
    }
    for &q in p.iter().rev() {
        while upper.len() >= 2 && turn(upper[upper.len() - 2], upper[upper.len() - 1], q) <= 1e-9 {
            upper.pop();
        }
        upper.push(q);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

fn in_hull(h: &[P2], x: f64, z: f64) -> bool {
    (0..h.len()).all(|i| {
        let (a, b) = (h[i], h[(i + 1) % h.len()]);
        (b[0] - a[0]) * (z - a[1]) - (b[1] - a[1]) * (x - a[0]) >= -1e-9
    })
}

/// A placed model's lowest vertex and the hull of its vertices seen from above, in the block's frame.
fn model_footprint(positions: &[f32], m: &[f32; 16]) -> (f64, Vec<P2>) {
    let mut base = f64::INFINITY;
    let mut pts = Vec::with_capacity(positions.len() / 3);
    for q in positions.chunks_exact(3) {
        let w = tr(m, q[0] as f64, q[1] as f64, q[2] as f64);
        base = base.min(w[1]);
        pts.push([w[0], w[2]]);
    }
    (base, hull_xz(&pts))
}

fn bounds(hull: &[P2]) -> [f64; 4] {
    hull.iter().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |b, &[x, z]| {
        [b[0].min(x), b[1].min(z), b[2].max(x), b[3].max(z)]
    })
}

/// Where a footprint's gap is read: its corners, the top's corners inside it, where the top's edges cross its edges,
/// and a grid inside.
fn footprint_samples(seat: &HillSeat, hull: &[P2]) -> Vec<P2> {
    let mut out = hull.to_vec();
    let n = hull.len();
    let [x0, z0, x1, z1] = bounds(hull);
    for t in seat.triangles_in(x0, z0, x1, z1) {
        for v in (0..6).step_by(2) {
            let (px, pz) = (t[v], t[v + 1]);
            let (rx, rz) = (t[(v + 2) % 6] - px, t[(v + 3) % 6] - pz);
            if in_hull(hull, px, pz) {
                out.push([px, pz]);
            }
            for i in 0..n {
                let [ax, az] = hull[i];
                let (sx, sz) = (hull[(i + 1) % n][0] - ax, hull[(i + 1) % n][1] - az);
                let den = rx * sz - rz * sx;
                if den.abs() < 1e-12 {
                    continue; // parallel: its ends are read
                }
                let s = ((ax - px) * sz - (az - pz) * sx) / den;
                let u = ((ax - px) * rz - (az - pz) * rx) / den;
                if (0.0..=1.0).contains(&s) && (0.0..=1.0).contains(&u) {
                    out.push([px + rx * s, pz + rz * s]);
                }
            }
        }
    }
    let mut x = x0 + HILL_PATCH_GRID / 2.0;
    while x < x1 {
        let mut z = z0 + HILL_PATCH_GRID / 2.0;
        while z < z1 {
            if in_hull(hull, x, z) {
                out.push([x, z]);
            }
            z += HILL_PATCH_GRID;
        }
        x += HILL_PATCH_GRID;
    }
    out
}

/// A point of the block's frame in the hill's own texture coordinates (its matrix inverted).
fn hill_uv_at(m: &[f32; 16]) -> impl Fn(V3) -> Uv {
    let m: [f64; 16] = m.map(|v| v as f64);
    let (a, b, c, d, e, f, g, h, i) = (m[0], m[4], m[8], m[1], m[5], m[9], m[2], m[6], m[10]);
    let det = a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g);
    let det = if det == 0.0 || det.is_nan() { 1.0 } else { det };
    move |p: V3| {
        let (x, y, z) = (p[0] - m[12], p[1] - m[13], p[2] - m[14]);
        hill_plan_uv(
            ((e * i - f * h) * x + (c * h - b * i) * y + (b * f - c * e) * z) / det,
            ((d * h - e * g) * x + (b * g - a * h) * y + (a * e - b * d) * z) / det,
        )
    }
}

fn segment_distance(x: f64, z: f64, a: P2, b: P2) -> f64 {
    let (ex, ez) = (b[0] - a[0], b[1] - a[1]);
    let l2 = ex * ex + ez * ez;
    let t = if l2 != 0.0 { (((x - a[0]) * ex + (z - a[1]) * ez) / l2).clamp(0.0, 1.0) } else { 0.0 };
    hypot(&[x - a[0] - ex * t, z - a[1] - ez * t])
}

fn outside_hull(h: &[P2], x: f64, z: f64) -> f64 {
    if in_hull(h, x, z) {
        return 0.0;
    }
    (0..h.len()).map(|i| segment_distance(x, z, h[i], h[(i + 1) % h.len()])).fold(f64::INFINITY, f64::min)
}

/// A door's approach in the block's frame: its foot's middle, the level way out and half its width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Approach {
    pub foot: V3,
    pub out: V3,
    pub half: f64,
}

/// doorApproach: a door record of the mesh under its placement's matrix.
pub fn door_approach(door: &ModelDoor, m: &[f32; 16]) -> Approach {
    let (v0, v2) = (door.vert0, door.vert2);
    let foot_y = v0[1].min(door.vert1[1]).min(v2[1]);
    let (cx, cz) = ((v0[0] + v2[0]) / 2.0, (v0[2] + v2[2]) / 2.0);
    let foot = tr(m, cx, foot_y, cz);
    let tip = tr(m, cx + door.normal[0], foot_y, cz + door.normal[2]);
    let (ox, oz) = (tip[0] - foot[0], tip[2] - foot[2]);
    let l = hypot(&[ox, oz]);
    let l = if l == 0.0 { 1.0 } else { l };
    let (a, b) = (tr(m, v0[0], foot_y, v0[2]), tr(m, v2[0], foot_y, v2[2]));
    Approach { foot, out: [ox / l, 0.0, oz / l], half: hypot(&[b[0] - a[0], b[2] - a[2]]) / 2.0 }
}

/// doorApproachPoints: [x, z, k] at its step and every `step` metres out, at its middle and in from each jamb.
pub fn door_approach_points(a: &Approach, step: f64) -> Vec<[f64; 3]> {
    if step.is_nan() || step <= 0.0 {
        return Vec::new(); // a step of 0 or less never reaches the approach's end
    }
    let side = (a.half - 0.1).max(0.0);
    let mut pts = Vec::new();
    let mut k = 0.0;
    while k <= DOOR_APPROACH_M + 1e-9 {
        let sides: &[f64] = if side != 0.0 { &[-side, 0.0, side] } else { &[0.0] };
        for &s in sides {
            pts.push([a.foot[0] + a.out[0] * k - a.out[2] * s, a.foot[2] + a.out[2] * k + a.out[0] * s, k]);
        }
        k += step;
    }
    pts
}

/// What the block's pads must leave in the open, filed by the metre square: [x, y, z, owner] (-1 a door's approach).
struct Open {
    cells: HashMap<(i64, i64), Vec<[f64; 4]>>,
}

impl Open {
    fn new<'a>(
        seat: &HillSeat,
        models: &[Placed],
        mesh_of: &dyn Fn(&Placed) -> Option<PlacedMesh<'a>>,
        drawn: Drawn,
    ) -> Self {
        let mut cells: HashMap<(i64, i64), Vec<[f64; 4]>> = HashMap::new();
        let mut add = |x: f64, y: f64, z: f64, owner: f64| {
            cells.entry((x.floor() as i64, z.floor() as i64)).or_default().push([x, y, z, owner]);
        };
        for (owner, placed) in models.iter().enumerate() {
            if drawn(placed.model_id).is_some() {
                continue;
            }
            let Some(mesh) = mesh_of(placed).filter(|m| !m.positions.is_empty()) else { continue };
            for q in mesh.positions.chunks_exact(3) {
                let [x, y, z] = tr(&placed.matrix, q[0] as f64, q[1] as f64, q[2] as f64);
                if y > seat.top_at(x, z).unwrap_or(0.0).max(0.0) + HILL_PATCH_SINK {
                    add(x, y, z, owner as f64);
                }
            }
            for door in mesh.doors {
                let a = door_approach(door, &placed.matrix);
                for [x, z, _] in door_approach_points(&a, HILL_PATCH_STEP) {
                    add(x, a.foot[1], z, -1.0);
                }
            }
        }
        Open { cells }
    }

    /// The points over the box x0..x1, z0..z1 but `owner`'s own.
    fn near(&self, x0: f64, z0: f64, x1: f64, z1: f64, owner: f64) -> Vec<[f64; 4]> {
        let mut out = Vec::new();
        for i in x0.floor() as i64..=x1.floor() as i64 {
            for j in z0.floor() as i64..=z1.floor() as i64 {
                for q in self.cells.get(&(i, j)).map(Vec::as_slice).unwrap_or(&[]) {
                    if q[3] != owner && q[0] >= x0 && q[0] <= x1 && q[2] >= z0 && q[2] <= z1 {
                        out.push(*q);
                    }
                }
            }
        }
        out
    }
}

/// mat4.js wrapAngle: an angle into (-pi, pi].
fn wrap_angle(a: f64) -> f64 {
    let mut r = a % (2.0 * PI);
    if r > PI {
        r -= 2.0 * PI;
    }
    if r <= -PI {
        r += 2.0 * PI;
    }
    r
}

struct Ray {
    crest: V3,
    toe: V3,
}

/// hillPad: one model's pad into `mb`, or false when it would bury what is left in the open.
#[allow(clippy::too_many_arguments)]
fn hill_pad(
    mb: &mut MeshBuilder,
    seat: &HillSeat,
    hull: &[P2],
    top: f64,
    tex: Tex,
    uv_of: &dyn Fn(V3) -> Uv,
    open: &Open,
    owner: f64,
) -> bool {
    let [x0, z0, x1, z1] = bounds(hull);
    let mg = HILL_PATCH_MARGIN;
    for q in open.near(x0 - mg, z0 - mg, x1 + mg, z1 + mg, owner) {
        if q[1] - top < HILL_PATCH_SINK - 1e-4 && outside_hull(hull, q[0], q[2]) <= mg {
            return false; // the top would cover what the author left in the open
        }
    }
    let n = hull.len();
    let outward = |i: usize| {
        let ([ax, az], [bx, bz]) = (hull[i], hull[(i + 1) % n]);
        atan2(ax - bx, bz - az)
    };
    let mut rays: Vec<[f64; 3]> = Vec::new();
    for i in 0..n {
        let ([ax, az], [bx, bz]) = (hull[i], hull[(i + 1) % n]);
        let a0 = outward((i + n - 1) % n);
        let a1 = a0 + wrap_angle(outward(i) - a0);
        let fan = 1f64.max(((a1 - a0) / HILL_PATCH_FAN).ceil());
        let mut k = if a1 > a0 { 0.0 } else { fan };
        while k <= fan {
            rays.push([ax, az, a0 + ((a1 - a0) * k) / fan]);
            k += 1.0;
        }
        let along = (hypot(&[bx - ax, bz - az]) / HILL_PATCH_RAY).ceil();
        let mut k = 1.0;
        while k < along {
            rays.push([ax + ((bx - ax) * k) / along, az + ((bz - az) * k) / along, a1]);
            k += 1.0;
        }
    }
    let under = |x: f64, z: f64| seat.top_at(x, z).unwrap_or(0.0).max(0.0);
    let mut slopes = vec![HILL_PATCH_SLOPE; rays.len()];
    let ray_of = |&[px, pz, a]: &[f64; 3], s: f64| {
        let (dx, dz) = (cos(a), sin(a));
        let (cx, cz) = (px + dx * mg, pz + dz * mg);
        let reach = (top + HILL_PATCH_TOE) / s; // this far out the bank is under the plane
        let mut d = HILL_PATCH_STEP;
        while d < reach && top - s * d > under(cx + dx * d, cz + dz * d) - HILL_PATCH_TOE {
            d += HILL_PATCH_STEP;
        }
        let d = d.min(reach);
        Ray { crest: [cx, top, cz], toe: [cx + dx * d, top - s * d, cz + dz * d] }
    };
    let mut ring: Vec<Ray> = rays.iter().zip(&slopes).map(|(r, &s)| ray_of(r, s)).collect();
    // each bank triangle over something left in the open steepens its two rays, until none is
    let mut round = 0;
    loop {
        let mut steeper = false;
        for i in 0..ring.len() {
            let j = (i + 1) % ring.len();
            let (a, b) = (&ring[i], &ring[j]);
            for [p, q, r] in [[a.crest, b.crest, b.toe], [a.crest, b.toe, a.toe]] {
                let (tx0, tx1) = (p[0].min(q[0]).min(r[0]), p[0].max(q[0]).max(r[0]));
                let (tz0, tz1) = (p[2].min(q[2]).min(r[2]), p[2].max(q[2]).max(r[2]));
                let det = (q[2] - r[2]) * (p[0] - r[0]) + (r[0] - q[0]) * (p[2] - r[2]);
                if det.abs() < 1e-12 {
                    continue;
                }
                for [x, y, z, _] in open.near(tx0, tz0, tx1, tz1, owner) {
                    let l1 = ((q[2] - r[2]) * (x - r[0]) + (r[0] - q[0]) * (z - r[2])) / det;
                    let l2 = ((r[2] - p[2]) * (x - r[0]) + (p[0] - r[0]) * (z - r[2])) / det;
                    if l1 < -1e-9 || l2 < -1e-9 || l1 + l2 > 1.0 + 1e-9 {
                        continue;
                    }
                    if l1 * p[1] + l2 * q[1] + (1.0 - l1 - l2) * r[1] <= y - HILL_PATCH_SINK {
                        continue; // the bank passes under it
                    }
                    let d = segment_distance(x, z, [a.crest[0], a.crest[2]], [b.crest[0], b.crest[2]]);
                    let need = ((top - (y - HILL_PATCH_SINK)) / d.max(1e-6)) * 1.01;
                    if d < HILL_PATCH_STEP || need > HILL_PATCH_STEEPEST {
                        return false; // at the crest: the pad would bury it however its bank fell
                    }
                    slopes[i] = slopes[i].max(need);
                    slopes[j] = slopes[j].max(need);
                    steeper = true;
                }
            }
        }
        if !steeper {
            break;
        }
        if round >= HILL_PATCH_ROUNDS {
            return false;
        }
        round += 1;
        ring = rays.iter().zip(&slopes).map(|(r, &s)| ray_of(r, s)).collect();
    }
    let bank = |mb: &mut MeshBuilder, p: V3, q: V3, r: V3| {
        let u = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
        let v = [r[0] - p[0], r[1] - p[1], r[2] - p[2]];
        let c = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        let len = hypot(&c);
        if len < 1e-9 {
            return; // two rays out of one corner at one angle
        }
        let s = if c[1] < 0.0 { -len } else { len };
        mb.tri_uv(tex, p, q, r, [c[0] / s, c[1] / s, c[2] / s], uv_of(p), uv_of(q), uv_of(r));
    };
    let (mut mx, mut mz) = (0.0, 0.0);
    for r in &ring {
        mx += r.crest[0];
        mz += r.crest[2];
    }
    let mid = [mx / ring.len() as f64, top, mz / ring.len() as f64];
    for i in 0..ring.len() {
        let (a, b) = (&ring[i], &ring[(i + 1) % ring.len()]);
        mb.tri_uv(tex, mid, a.crest, b.crest, [0.0, 1.0, 0.0], uv_of(mid), uv_of(a.crest), uv_of(b.crest));
        bank(mb, a.crest, b.crest, b.toe);
        bank(mb, a.crest, b.toe, a.toe);
    }
    true
}

/// blockHillPatch: the pads one block lays under what its author stood on its drawn hills, as one mesh in the block's
/// frame, laid into `seat`; None when the block needs none.
pub fn block_hill_patch<'a>(
    seat: Option<&mut HillSeat>,
    models: &[Placed],
    mesh_of: &dyn Fn(&Placed) -> Option<PlacedMesh<'a>>,
    drawn: Drawn,
) -> Option<Model> {
    let seat = seat?;
    let hills: Vec<(&Placed, &Model)> = models.iter().filter_map(|p| drawn(p.model_id).map(|m| (p, m))).collect();
    let mut hill_seats: Vec<Option<Option<HillSeat>>> = (0..hills.len()).map(|_| None).collect();
    let mut mb = MeshBuilder::new();
    let mut pads = 0;
    let mut open: Option<Open> = None;
    for (owner, placed) in models.iter().enumerate() {
        if drawn(placed.model_id).is_some() {
            continue; // a hill holds itself
        }
        let Some(mesh) = mesh_of(placed).filter(|m| !m.positions.is_empty()) else { continue };
        let (base, hull) = model_footprint(mesh.positions, &placed.matrix);
        if hull.len() < 3 || base < HILL_SEAT_PLANE {
            continue; // on the block's plane
        }
        let (mut mx, mut mz) = (0.0, 0.0);
        for [x, z] in &hull {
            mx += x / hull.len() as f64;
            mz += z / hull.len() as f64;
        }
        if seat.top_at(mx, mz).is_none() {
            continue; // over no drawn hill
        }
        let (mut high, mut gap) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
        for [x, z] in footprint_samples(seat, &hull) {
            let t = seat.top_at(x, z);
            if let Some(t) = t.filter(|&t| t > high) {
                high = t;
            }
            gap = gap.max(base - t.unwrap_or(0.0).max(0.0));
        }
        if base - high > HILL_SEAT_STAND || gap <= HILL_PATCH_SINK {
            continue; // hung over the hill, or held by it already
        }
        let (mut on, mut on_top) = (None, f64::NEG_INFINITY);
        for (k, (hp, _)) in hills.iter().enumerate() {
            let hs = hill_seats[k].get_or_insert_with(|| block_hill_seat(std::slice::from_ref(*hp), drawn));
            if let Some(t) = hs.as_ref().and_then(|s| s.top_at(mx, mz)).filter(|&t| t > on_top) {
                on = Some(k);
                on_top = t;
            }
        }
        let Some(on) = on else { continue };
        let (hp, hm) = hills[on];
        let tex = hm.sub_meshes.first().map_or(GRASS, |s| s.tex);
        let open = open.get_or_insert_with(|| Open::new(seat, models, mesh_of, drawn));
        if hill_pad(&mut mb, seat, &hull, base - HILL_PATCH_SINK, tex, &hill_uv_at(&hp.matrix), open, owner as f64) {
            pads += 1;
        }
    }
    if pads == 0 {
        return None;
    }
    let patch = mb.build();
    seat.lay(&patch);
    Some(patch)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: [f32; 16] = [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.];

    #[test]
    fn a_house_on_a_hill_gets_a_pad() {
        let hill = Placed { model_id: 52758, matrix: ID };
        let mut s = block_hill_seat(std::slice::from_ref(&hill), &drawn_hill_stand_in).expect("a seat");
        let top = s.top_at(0.0, 0.0).expect("the hill's top");
        assert!(top > 1.0);
        assert_eq!(seat_nature_flat(Some(&s), 0.0, 0.0, -1.0), top);
        assert_eq!(seat_nature_flat(None, 0.0, 0.0, -1.0), -1.0);
        let mut house = MeshBuilder::new();
        house.box_([1, 1], [0.0, top + 2.6, 0.0], [5.0, 5.0, 5.0], 1.0);
        let house = house.build();
        let models = vec![hill, Placed { model_id: 1, matrix: ID }];
        let mesh_of = |p: &Placed| (p.model_id == 1).then(|| PlacedMesh { positions: &house.positions, doors: &[] });
        let patch = block_hill_patch(Some(&mut s), &models, &mesh_of, &drawn_hill_stand_in);
        // the house's base hangs 0.1 m over the plateau's top: a pad under it, laid into the seat
        assert!(patch.is_some_and(|p| !p.indices.is_empty()));
        assert!(s.top_at(0.0, 0.0).unwrap() >= top);
    }
}
