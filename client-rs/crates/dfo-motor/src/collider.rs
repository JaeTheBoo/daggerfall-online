//! The collision world the motor moves through: a port of `src/player/collider.js` for the paths the player motor
//! reaches, on the game server and on the client: static buckets, the movers stood again each frame (`movers.rs`), the
//! ground height function (`terrain.rs`) and the buckets that ride a pose (a deck, a wagon: `add_mesh_posed`).
//!
//! Every query keeps the JS's order: buckets by the order they were added, a bucket's triangles by its 2 m grid cells
//! and their insertion order, each triangle tested once per bucket walk. A sphere's pushes are applied one triangle at
//! a time, so that order is part of the answer.

use crate::jsmath::{floor, hypot2, hypot3, max, min, sq, sqrt};
use crate::motor::{CAPSULE_RADIUS, RIDE_HEIGHT, SLOPE_LIMIT_DEG, STEP_OFFSET};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

const CELL: f64 = 2.0;
const FINE_CELLS_MAX: f64 = 64.0;
const SUBSTEPS_MAX: f64 = 256.0;
const SUBSTEP_LEN: f64 = CAPSULE_RADIUS * 0.75;
/// The resolve's contact skin (collider.js SKIN).
pub const SKIN: f64 = 0.02;
const BOX_SKIN: f64 = 1e-3;
const RAY_Y_SLACK: f64 = 1e-3;
const SPHERE_Y_SLACK: f64 = 1e-3;
const BROAD_CELL: f64 = 8.0;
const BROAD_SPAN_MAX: f64 = 64.0;
const BROAD_QUERY_MAX: f64 = 256.0;
const BROAD_PAD: f64 = 1.0;
const BROAD_COARSE_CELL: f64 = 256.0;
const BROAD_COARSE_SPAN_MAX: f64 = 64.0;
const WIDE_LEAF: usize = 4;
const WIDE_BINS: usize = 16;
const WIDE_MARGIN: f64 = CELL;
const BEAD_OVERLAP: f64 = 0.95;
const STAND_INSET: f64 = 2.0 * SKIN;
const STAND_SPREAD: f64 = CAPSULE_RADIUS / 2.0;
const STAND_ACROSS: [f64; 3] = [0.0, 1.0, -1.0];
const UP: [f64; 3] = [0.0, 1.0, 0.0];

/// cos(70 degrees), as collider.js works it out: a face this upright or more is ground.
fn ground_ny() -> f64 {
    crate::jsmath::cos((SLOPE_LIMIT_DEG * std::f64::consts::PI) / 180.0)
}

/// `cellKey(gx, gz)`, or None where JS's key would be NaN and find no cell.
fn cell_key(gx: f64, gz: f64) -> Option<i64> {
    if !(gx.is_finite() && gz.is_finite()) {
        return None;
    }
    // Wrapping: coordinates past ~8.8e12 m must not panic; they only ever hold empty space.
    Some(
        (gx as i64)
            .wrapping_add(0x100000)
            .wrapping_mul(0x200000)
            .wrapping_add((gz as i64).wrapping_add(0x100000)),
    )
}

/// A triangle's corners.
pub type Tri = [[f64; 3]; 3];

/// What `raycast` answers: the distance (Infinity for none) and the bucket hit.
#[derive(Clone, Copy, Debug)]
pub struct RayHit {
    pub dist: f64,
    pub bucket: Option<usize>,
    /// The triangle hit, within `bucket` (`hit_normal` turns it to a normal).
    pub tri: Option<usize>,
    /// The turn the hit bucket stood at when the ray met it (column-major; None for none).
    pub turn: Option<[f64; 9]>,
}

/// The posed movers' boxes: the pose count they were made at, their union, and each one's [x0, x1, z0, z1].
type PoseBoxes = (Option<u64>, [f64; 4], HashMap<usize, [f64; 4]>);

/// A bucket's translation provider: where its own frame stands in the world now.
pub type Translation = Box<dyn Fn() -> [f64; 3]>;
/// A bucket's turn provider: a column-major orthonormal 3x3 (world = R b + t), or None for no turn now.
pub type Rotation = Box<dyn Fn() -> Option<[f64; 9]>>;

/// What `move` answers (collider.js `out`), less the fields no motor path reads (`groundY`, `sides`).
#[derive(Clone, Copy, Debug, Default)]
pub struct MoveOut {
    pub grounded: bool,
    pub hit_ceiling: bool,
    pub pushed_down: bool,
    pub ground_key: Option<usize>,
    pub refused: bool,
}

/// Feet a move writes back: a `Float32Array` (the motor's `pos`) rounds each write to a single, a plain array does not.
pub trait Feet {
    fn get(&self, i: usize) -> f64;
    fn set(&mut self, i: usize, v: f64);
}

impl Feet for [f64; 3] {
    fn get(&self, i: usize) -> f64 {
        self[i]
    }
    fn set(&mut self, i: usize, v: f64) {
        self[i] = v;
    }
}

impl Feet for [f32; 3] {
    fn get(&self, i: usize) -> f64 {
        self[i] as f64
    }
    fn set(&mut self, i: usize, v: f64) {
        self[i] = v as f32;
    }
}

struct WideTree {
    order: Vec<usize>,
    bx: Vec<f64>,
    left: Vec<i64>,
    start: Vec<usize>,
    count: Vec<usize>,
}

struct Bucket {
    key: String,
    tris: Vec<Tri>,
    /// A wide triangle's box (wideBox's tri[3], tri[4]); None for the rest.
    tri_box: Vec<Option<([f64; 3], [f64; 3])>>,
    y_lo: Vec<f64>,
    y_hi: Vec<f64>,
    sight: Option<Vec<bool>>,
    grid: HashMap<i64, Vec<usize>>,
    wide: Vec<usize>,
    wide_tree: RefCell<Option<WideTree>>,
    min: [f64; 3],
    max: [f64; 3],
    marks: RefCell<Vec<u64>>,
    /// Which addMesh call laid each triangle (collider.js `part`), and how many calls have.
    part: Vec<usize>,
    parts: usize,
    /// Whether the bucket stands: a removed one keeps its slot, so a bucket index names its key for good.
    live: bool,
    /// Its translation and turn providers (collider.js `t`, `r`); None for a bucket that stands still.
    t_fn: Option<Translation>,
    r_fn: Option<Rotation>,
    /// A mover whose host calls `poses_moved` after moving it: its world box is kept between those calls.
    posed: bool,
}

/// How a bucket is filed in the broad phase: fine or coarse cell ranges, always walked, a mover asked by its box where
/// it stands now, or a posed mover asked by the box kept since its host last moved it.
#[derive(Clone, Copy)]
enum Filed {
    Mover,
    Posed,
    None,
    Cells {
        size: f64,
        x0: f64,
        x1: f64,
        z0: f64,
        z1: f64,
    },
    Always,
}

/// The static collision world.
pub struct Collider {
    buckets: Vec<Bucket>,
    /// The live buckets in the walk's order (collider.js's Map order: a bucket stood again goes to the end).
    order: Vec<usize>,
    filed: RefCell<Option<Vec<Filed>>>,
    stamp: Cell<u64>,
    walk: Cell<f64>,
    walk_refused: Cell<bool>,
    no_step: Cell<bool>,
    on_ground: Cell<bool>,
    keep_floor: Cell<bool>,
    /// collider.js `_poseCount`, moved by `poses_moved`.
    pose_count: Cell<u64>,
    /// The posed movers' boxes ([x0, x1, z0, z1] a bucket) and their union, and the pose count they were made at
    /// (None: to be made at the next query).
    pose_boxes: RefCell<PoseBoxes>,
    /// Whether collider.js's filing (`_broad`) would be dropped now, its posed boxes made again when it is rebuilt.
    broad_dropped: Cell<bool>,
    /// `heightAt` / `surfaceAt`; None is the game server's ground, -Infinity everywhere.
    pub(crate) ground: Option<Box<dyn crate::terrain::HeightSource>>,
}

impl Default for Collider {
    fn default() -> Self {
        Self::new()
    }
}

fn sphere_touches_box(lx: f64, ly: f64, lz: f64, r: f64, mn: &[f64; 3], mx: &[f64; 3]) -> bool {
    lx + r >= mn[0] - BOX_SKIN
        && lx - r <= mx[0] + BOX_SKIN
        && ly + r >= mn[1] - BOX_SKIN
        && ly - r <= mx[1] + BOX_SKIN
        && lz + r >= mn[2] - BOX_SKIN
        && lz - r <= mx[2] + BOX_SKIN
}

fn tri_near(b: &Bucket, ti: usize, lx: f64, ly: f64, lz: f64, r: f64) -> bool {
    match &b.tri_box[ti] {
        None => true,
        Some((mn, mx)) => sphere_touches_box(lx, ly, lz, r, mn, mx),
    }
}

fn min3(a: f64, b: f64, c: f64) -> f64 {
    min(min(a, b), c)
}

fn max3(a: f64, b: f64, c: f64) -> f64 {
    max(max(a, b), c)
}

fn segment_hits_box(o: [f64; 3], dir: &[f64; 3], mn: &[f64; 3], mx: &[f64; 3], limit: f64) -> bool {
    if !(limit >= 0.0) {
        return false;
    }
    let (mut t_min, mut t_max) = (0.0, limit);
    for k in 0..3 {
        let lo = mn[k] - BOX_SKIN;
        let hi = mx[k] + BOX_SKIN;
        if !(hi >= lo) {
            return false;
        }
        let d = dir[k];
        let ok = o[k];
        if d == 0.0 {
            if ok < lo || ok > hi {
                return false;
            }
            continue;
        }
        let inv = 1.0 / d;
        let mut t1 = (lo - ok) * inv;
        let mut t2 = (hi - ok) * inv;
        if t1 > t2 {
            std::mem::swap(&mut t1, &mut t2);
        }
        if t1 > t_min {
            t_min = t1;
        }
        if t2 < t_max {
            t_max = t2;
        }
        if t_min > t_max {
            return false;
        }
    }
    true
}

/// collider.js closestPointOnTriangle.
fn closest_point_on_triangle(px: f64, py: f64, pz: f64, t: &Tri) -> [f64; 3] {
    let (a, b, c) = (&t[0], &t[1], &t[2]);
    let (abx, aby, abz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
    let (acx, acy, acz) = (c[0] - a[0], c[1] - a[1], c[2] - a[2]);
    let (apx, apy, apz) = (px - a[0], py - a[1], pz - a[2]);
    let d1 = abx * apx + aby * apy + abz * apz;
    let d2 = acx * apx + acy * apy + acz * apz;
    if d1 <= 0.0 && d2 <= 0.0 {
        return *a;
    }
    let (bpx, bpy, bpz) = (px - b[0], py - b[1], pz - b[2]);
    let d3 = abx * bpx + aby * bpy + abz * bpz;
    let d4 = acx * bpx + acy * bpy + acz * bpz;
    if d3 >= 0.0 && d4 <= d3 {
        return *b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return [a[0] + abx * v, a[1] + aby * v, a[2] + abz * v];
    }
    let (cpx, cpy, cpz) = (px - c[0], py - c[1], pz - c[2]);
    let d5 = abx * cpx + aby * cpy + abz * cpz;
    let d6 = acx * cpx + acy * cpy + acz * cpz;
    if d6 >= 0.0 && d5 <= d6 {
        return *c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        return [a[0] + acx * w, a[1] + acy * w, a[2] + acz * w];
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        let w = (d4 - d3) / (d4 - d3 + (d5 - d6));
        return [
            b[0] + (c[0] - b[0]) * w,
            b[1] + (c[1] - b[1]) * w,
            b[2] + (c[2] - b[2]) * w,
        ];
    }
    let denom = 1.0 / (va + vb + vc);
    let v = vb * denom;
    let w = vc * denom;
    [
        a[0] + abx * v + acx * w,
        a[1] + aby * v + acy * w,
        a[2] + abz * v + acz * w,
    ]
}

fn face_ny(t: &Tri) -> f64 {
    let (a, b, c) = (&t[0], &t[1], &t[2]);
    let (ux, uy, uz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
    let (vx, vy, vz) = (c[0] - a[0], c[1] - a[1], c[2] - a[2]);
    let nx = uy * vz - uz * vy;
    let ny = uz * vx - ux * vz;
    let nz = ux * vy - uy * vx;
    let l = sqrt(nx * nx + ny * ny + nz * nz);
    if l > 0.0 {
        ny.abs() / l
    } else {
        0.0
    }
}

/// collider.js rayTriangle: Moller-Trumbore, a hit past 1e-4 only.
fn ray_triangle(ox: f64, oy: f64, oz: f64, d: &[f64; 3], t: &Tri) -> Option<f64> {
    let (a, b, c) = (&t[0], &t[1], &t[2]);
    let (e1x, e1y, e1z) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
    let (e2x, e2y, e2z) = (c[0] - a[0], c[1] - a[1], c[2] - a[2]);
    let px = d[1] * e2z - d[2] * e2y;
    let py = d[2] * e2x - d[0] * e2z;
    let pz = d[0] * e2y - d[1] * e2x;
    let det = e1x * px + e1y * py + e1z * pz;
    if det.abs() < 1e-9 {
        return None;
    }
    let inv = 1.0 / det;
    let (tx, ty, tz) = (ox - a[0], oy - a[1], oz - a[2]);
    let u = (tx * px + ty * py + tz * pz) * inv;
    if u < 0.0 || u > 1.0 {
        return None;
    }
    let qx = ty * e1z - tz * e1y;
    let qy = tz * e1x - tx * e1z;
    let qz = tx * e1y - ty * e1x;
    let v = (d[0] * qx + d[1] * qy + d[2] * qz) * inv;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = (e2x * qx + e2y * qy + e2z * qz) * inv;
    if t > 1e-4 {
        Some(t)
    } else {
        None
    }
}

/// collider.js faceNyTurned: faceNy of a turned bucket's triangle, its normal as the turn stands it in the world.
fn face_ny_turned(t: &Tri, r: &[f64; 9]) -> f64 {
    let (a, b, c) = (&t[0], &t[1], &t[2]);
    let (ux, uy, uz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
    let (vx, vy, vz) = (c[0] - a[0], c[1] - a[1], c[2] - a[2]);
    let nx = uy * vz - uz * vy;
    let ny = uz * vx - ux * vz;
    let nz = ux * vy - uy * vx;
    let l = sqrt(nx * nx + ny * ny + nz * nz);
    if l > 0.0 {
        (r[1] * nx + r[4] * ny + r[7] * nz).abs() / l
    } else {
        0.0
    }
}

/// collider.js intoBucket: a world point in a turned bucket's own frame (local = R^T (p - t)).
fn into_bucket(x: f64, y: f64, z: f64, t: &[f64; 3], r: &[f64; 9]) -> [f64; 3] {
    let (px, py, pz) = (x - t[0], y - t[1], z - t[2]);
    [
        r[0] * px + r[1] * py + r[2] * pz,
        r[3] * px + r[4] * py + r[5] * pz,
        r[6] * px + r[7] * py + r[8] * pz,
    ]
}

/// collider.js MOVER_TURN_EPS: how far a turn may stray from a rotation's own, over a box's own coordinates.
const MOVER_TURN_EPS: f64 = 1e-4;

/// collider.js moverBox: a mover's world box where it stands now, [x0, x1, z0, z1], grown by the skins and the turn's
/// stray; unbounded where its own box is not finite.
fn mover_box(b: &Bucket) -> [f64; 4] {
    let (mn, mx) = (&b.min, &b.max);
    let big = max(
        max(
            max(max(max(mn[0].abs(), mn[1].abs()), mn[2].abs()), mx[0].abs()),
            mx[1].abs(),
        ),
        mx[2].abs(),
    );
    if !(big < f64::INFINITY) {
        return [
            f64::NEG_INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::INFINITY,
        ];
    }
    let e = 2.0 * (2.0 * BOX_SKIN + MOVER_TURN_EPS * big);
    let t = b.t();
    match b.r() {
        Some(r) => {
            let (cx, cy, cz) = (
                (mn[0] + mx[0]) / 2.0,
                (mn[1] + mx[1]) / 2.0,
                (mn[2] + mx[2]) / 2.0,
            );
            let (hx, hy, hz) = (
                (mx[0] - mn[0]) / 2.0,
                (mx[1] - mn[1]) / 2.0,
                (mx[2] - mn[2]) / 2.0,
            );
            let wx = t[0] + r[0] * cx + r[3] * cy + r[6] * cz;
            let ex = r[0].abs() * hx + r[3].abs() * hy + r[6].abs() * hz + e;
            let wz = t[2] + r[2] * cx + r[5] * cy + r[8] * cz;
            let ez = r[2].abs() * hx + r[5].abs() * hy + r[8].abs() * hz + e;
            [wx - ex, wx + ex, wz - ez, wz + ez]
        }
        None => [
            mn[0] + t[0] - e,
            mx[0] + t[0] + e,
            mn[2] + t[2] - e,
            mx[2] + t[2] + e,
        ],
    }
}

/// Whether a world box [x0, x1, z0, z1] misses the query's; a NaN anywhere misses nothing.
fn box_misses(w: &[f64; 4], x0: f64, x1: f64, z0: f64, z1: f64) -> bool {
    w[1] < x0 || w[0] > x1 || w[3] < z0 || w[2] > z1
}

impl Bucket {
    /// Its translation now (zero for a bucket that stands still).
    fn t(&self) -> [f64; 3] {
        self.t_fn.as_ref().map_or([0.0; 3], |f| f())
    }

    /// Its turn now, if it turns.
    fn r(&self) -> Option<[f64; 9]> {
        self.r_fn.as_ref().and_then(|f| f())
    }

    /// Whether it moves with a pose (collider.js `moves`).
    fn moves(&self) -> bool {
        self.t_fn.is_some() || self.r_fn.is_some()
    }

    fn wide_tree(&self) -> std::cell::Ref<'_, WideTree> {
        if self
            .wide_tree
            .borrow()
            .as_ref()
            .is_none_or(|t| t.order.len() != self.wide.len())
        {
            *self.wide_tree.borrow_mut() = Some(self.build_wide_tree());
        }
        std::cell::Ref::map(self.wide_tree.borrow(), |t| t.as_ref().expect("built"))
    }

    /// collider.js wideTree: a binned-SAH tree over the wide triangles' boxes.
    fn build_wide_tree(&self) -> WideTree {
        let n = self.wide.len();
        let mut order = self.wide.clone();
        let mut tb = vec![0.0f64; n * 6];
        let mut cen = vec![0.0f64; n * 3];
        for k in 0..n {
            let (mn, mx) = self.tri_box[order[k]].expect("wide triangle has a box");
            for q in 0..3 {
                tb[k * 6 + q] = mn[q];
                tb[k * 6 + 3 + q] = mx[q];
                cen[k * 3 + q] = (mn[q] + mx[q]) / 2.0;
            }
        }
        let cap = std::cmp::max(1, 2 * n);
        let mut bx = vec![0.0f64; cap * 6];
        let mut left = vec![0i64; cap];
        let mut start = vec![0usize; cap];
        let mut count = vec![0usize; cap];
        let mut bin_n;
        let mut bin_b = [0.0f64; WIDE_BINS * 6];
        let mut right_a = [0.0f64; WIDE_BINS];
        let area = |b: &[f64; 6]| {
            let dx = b[3] - b[0];
            let dy = b[4] - b[1];
            let dz = b[5] - b[2];
            dx * dy + dy * dz + dz * dx
        };
        let mut nodes = 1usize;
        let mut stack: Vec<usize> = vec![0, n, 0];
        while let Some(node) = stack.pop() {
            let (Some(hi), Some(lo)) = (stack.pop(), stack.pop()) else {
                break;
            };
            let o = node * 6;
            bx[o] = f64::INFINITY;
            bx[o + 1] = f64::INFINITY;
            bx[o + 2] = f64::INFINITY;
            bx[o + 3] = f64::NEG_INFINITY;
            bx[o + 4] = f64::NEG_INFINITY;
            bx[o + 5] = f64::NEG_INFINITY;
            let mut c0 = [f64::INFINITY; 3];
            let mut c1 = [f64::NEG_INFINITY; 3];
            for k in lo..hi {
                for q in 0..3 {
                    if tb[k * 6 + q] < bx[o + q] {
                        bx[o + q] = tb[k * 6 + q];
                    }
                    if tb[k * 6 + 3 + q] > bx[o + 3 + q] {
                        bx[o + 3 + q] = tb[k * 6 + 3 + q];
                    }
                    let c = cen[k * 3 + q];
                    if c < c0[q] {
                        c0[q] = c;
                    }
                    if c > c1[q] {
                        c1[q] = c;
                    }
                }
            }
            if hi - lo <= WIDE_LEAF {
                left[node] = -1;
                start[node] = lo;
                count[node] = hi - lo;
                continue;
            }
            let bin_of = |c: f64, c0: f64, ext: f64| -> usize {
                let f = floor(((c - c0) / ext) * WIDE_BINS as f64);
                min((WIDE_BINS - 1) as f64, f) as usize
            };
            let (mut best_cost, mut best_ax, mut best_bin) = (f64::INFINITY, -1i64, 0usize);
            for ax in 0..3 {
                let ext = c1[ax] - c0[ax];
                if !(ext > 0.0) {
                    continue;
                }
                bin_n = [0; WIDE_BINS];
                for i in 0..WIDE_BINS {
                    for q in 0..3 {
                        bin_b[i * 6 + q] = f64::INFINITY;
                        bin_b[i * 6 + 3 + q] = f64::NEG_INFINITY;
                    }
                }
                for k in lo..hi {
                    let bi = bin_of(cen[k * 3 + ax], c0[ax], ext);
                    bin_n[bi] += 1;
                    for q in 0..3 {
                        if tb[k * 6 + q] < bin_b[bi * 6 + q] {
                            bin_b[bi * 6 + q] = tb[k * 6 + q];
                        }
                        if tb[k * 6 + 3 + q] > bin_b[bi * 6 + 3 + q] {
                            bin_b[bi * 6 + 3 + q] = tb[k * 6 + 3 + q];
                        }
                    }
                }
                let mut acc = [
                    f64::INFINITY,
                    f64::INFINITY,
                    f64::INFINITY,
                    f64::NEG_INFINITY,
                    f64::NEG_INFINITY,
                    f64::NEG_INFINITY,
                ];
                let grow = |acc: &mut [f64; 6], i: usize, bin_b: &[f64; WIDE_BINS * 6]| {
                    for q in 0..3 {
                        if bin_b[i * 6 + q] < acc[q] {
                            acc[q] = bin_b[i * 6 + q];
                        }
                        if bin_b[i * 6 + 3 + q] > acc[q + 3] {
                            acc[q + 3] = bin_b[i * 6 + 3 + q];
                        }
                    }
                };
                let mut nr = 0usize;
                for i in (1..WIDE_BINS).rev() {
                    if bin_n[i] != 0 {
                        grow(&mut acc, i, &bin_b);
                    }
                    nr += bin_n[i];
                    right_a[i] = if nr != 0 { area(&acc) * nr as f64 } else { 0.0 };
                }
                acc = [
                    f64::INFINITY,
                    f64::INFINITY,
                    f64::INFINITY,
                    f64::NEG_INFINITY,
                    f64::NEG_INFINITY,
                    f64::NEG_INFINITY,
                ];
                let mut nl = 0usize;
                for i in 0..WIDE_BINS - 1 {
                    if bin_n[i] != 0 {
                        grow(&mut acc, i, &bin_b);
                    }
                    nl += bin_n[i];
                    if nl == 0 || nl == hi - lo {
                        continue;
                    }
                    let cost = area(&acc) * nl as f64 + right_a[i + 1];
                    if cost < best_cost {
                        best_cost = cost;
                        best_ax = ax as i64;
                        best_bin = i;
                    }
                }
            }
            let mut mid;
            if best_ax < 0 {
                mid = (lo + hi) >> 1;
            } else {
                let ax = best_ax as usize;
                let ext = c1[ax] - c0[ax];
                let (mut i, mut j) = (lo as i64, hi as i64 - 1);
                while i <= j {
                    let bi = bin_of(cen[i as usize * 3 + ax], c0[ax], ext);
                    if bi <= best_bin {
                        i += 1;
                    } else {
                        let (iu, ju) = (i as usize, j as usize);
                        order.swap(iu, ju);
                        for q in 0..6 {
                            tb.swap(iu * 6 + q, ju * 6 + q);
                        }
                        for q in 0..3 {
                            cen.swap(iu * 3 + q, ju * 3 + q);
                        }
                        j -= 1;
                    }
                }
                mid = i as usize;
                if mid == lo || mid == hi {
                    mid = (lo + hi) >> 1;
                }
            }
            let l = nodes;
            nodes += 2;
            left[node] = l as i64;
            stack.extend_from_slice(&[lo, mid, l, mid, hi, l + 1]);
        }
        WideTree {
            order,
            bx,
            left,
            start,
            count,
        }
    }

    /// collider.js wideNear: the wide triangles whose boxes come within r of the point.
    fn wide_near(&self, lx: f64, ly: f64, lz: f64, r: f64) -> Vec<usize> {
        let t = self.wide_tree();
        let b = &t.bx;
        let mut out = Vec::new();
        let mut stack = vec![0usize];
        while let Some(node) = stack.pop() {
            let o = node * 6;
            if lx + r < b[o] - BOX_SKIN
                || lx - r > b[o + 3] + BOX_SKIN
                || ly + r < b[o + 1] - BOX_SKIN
                || ly - r > b[o + 4] + BOX_SKIN
                || lz + r < b[o + 2] - BOX_SKIN
                || lz - r > b[o + 5] + BOX_SKIN
            {
                continue;
            }
            let l = t.left[node];
            if l < 0 {
                out.extend_from_slice(&t.order[t.start[node]..t.start[node] + t.count[node]]);
                continue;
            }
            stack.push(l as usize);
            stack.push(l as usize + 1);
        }
        out
    }

    /// collider.js wideOnRay: the wide triangles whose boxes the segment meets.
    fn wide_on_ray(&self, o: [f64; 3], dir: &[f64; 3], reach: f64) -> Vec<usize> {
        let t = self.wide_tree();
        let b = &t.bx;
        let mut out = Vec::new();
        let mut stack = vec![0usize];
        while let Some(node) = stack.pop() {
            let ob = node * 6;
            let (mut t_min, mut t_max, mut miss) = (0.0, reach, false);
            for k in 0..3 {
                if miss {
                    break;
                }
                let lo = b[ob + k] - BOX_SKIN;
                let hi = b[ob + 3 + k] + BOX_SKIN;
                let d = dir[k];
                let ok = o[k];
                if d == 0.0 {
                    if ok < lo || ok > hi {
                        miss = true;
                    }
                    continue;
                }
                let mut t0 = (lo - ok) / d;
                let mut t1 = (hi - ok) / d;
                if t0 > t1 {
                    std::mem::swap(&mut t0, &mut t1);
                }
                if t0 > t_min {
                    t_min = t0;
                }
                if t1 < t_max {
                    t_max = t1;
                }
                if t_min > t_max {
                    miss = true;
                }
            }
            if miss {
                continue;
            }
            let l = t.left[node];
            if l < 0 {
                out.extend_from_slice(&t.order[t.start[node]..t.start[node] + t.count[node]]);
                continue;
            }
            stack.push(l as usize);
            stack.push(l as usize + 1);
        }
        out
    }

    /// collider.js nearCells: the 3x3 grid cells round the point, then the wide triangles near it.
    fn near_cells(&self, lx: f64, lz: f64) -> Vec<&[usize]> {
        let gx = floor(lx / CELL);
        let gz = floor(lz / CELL);
        let mut out: Vec<&[usize]> = Vec::with_capacity(10);
        for ox in -1..=1 {
            for oz in -1..=1 {
                if let Some(cell) =
                    cell_key(gx + ox as f64, gz + oz as f64).and_then(|k| self.grid.get(&k))
                {
                    out.push(cell);
                }
            }
        }
        out
    }
}

impl Collider {
    /// An empty world. Its ground under all meshes is -Infinity, as the game server's (`new Collider(() => -Infinity)`);
    /// `Collider::with_ground` stands it on a height source.
    pub fn new() -> Self {
        Collider {
            buckets: Vec::new(),
            order: Vec::new(),
            filed: RefCell::new(None),
            stamp: Cell::new(0),
            walk: Cell::new(0.0),
            walk_refused: Cell::new(false),
            no_step: Cell::new(false),
            on_ground: Cell::new(false),
            keep_floor: Cell::new(false),
            pose_count: Cell::new(0),
            pose_boxes: RefCell::new((None, [0.0; 4], HashMap::new())),
            broad_dropped: Cell::new(true),
            ground: None,
        }
    }

    /// A bucket's key, by the index a query answers.
    pub fn key(&self, bucket: usize) -> &str {
        &self.buckets[bucket].key
    }

    /// The index of the bucket standing under `key`, if one does.
    pub fn bucket_of(&self, key: &str) -> Option<usize> {
        self.buckets.iter().position(|b| b.live && b.key == key)
    }

    /// collider.js removeBucket: the bucket under `key` taken down (its slot kept for the key, out of the walk).
    pub fn remove_bucket(&mut self, key: &str) {
        let Some(bi) = self.bucket_of(key) else {
            return;
        };
        let b = &mut self.buckets[bi];
        b.tris.clear();
        b.tri_box.clear();
        b.y_lo.clear();
        b.y_hi.clear();
        b.sight = None;
        b.grid.clear();
        b.wide.clear();
        *b.wide_tree.borrow_mut() = None;
        b.min = [f64::INFINITY; 3];
        b.max = [f64::NEG_INFINITY; 3];
        b.marks.borrow_mut().clear();
        b.part.clear();
        b.parts = 0;
        b.live = false;
        b.t_fn = None;
        b.r_fn = None;
        b.posed = false;
        self.order.retain(|&o| o != bi);
        *self.filed.borrow_mut() = None;
        self.broad_dropped.set(true);
    }

    /// collider.js restand: the bucket taken down and, for a matrix, laid again at the walk's end.
    pub fn restand(
        &mut self,
        key: &str,
        positions: &[f64],
        indices: &[usize],
        m: Option<&[f64; 16]>,
    ) {
        // collider.js keeps its filing (and the posed boxes in it) when a still bucket filed in the fine cells, or in
        // none, is stood again; any other takes the plain path, which drops it
        let kept = !self.broad_dropped.get()
            && self.bucket_of(key).is_some_and(|bi| {
                let b = &self.buckets[bi];
                !b.moves()
                    && matches!(
                        Self::file_of(b),
                        Filed::None
                            | Filed::Cells {
                                size: BROAD_CELL,
                                ..
                            }
                    )
            });
        self.remove_bucket(key);
        if kept {
            self.broad_dropped.set(false);
        }
        if let Some(m) = m {
            self.add_mesh(key, positions, indices, m, None);
        }
    }

    /// collider.js posesMoved: the posed movers may stand elsewhere now; their boxes are made again at the next query.
    pub fn poses_moved(&self) {
        self.pose_count.set(self.pose_count.get() + 1);
    }

    /// collider.js bucketPose: where a bucket that moves with a pose stands now, or None (no such bucket, or one that
    /// stands still or is stood again instead).
    pub fn bucket_pose(&self, bucket: usize) -> Option<crate::parkour::Pose> {
        let b = self.buckets.get(bucket)?;
        if !b.live || !b.moves() {
            return None;
        }
        Some(crate::parkour::Pose { t: b.t(), r: b.r() })
    }

    /// collider.js bounds: the box every bucket's triangles stand in, or None for a collider with none.
    pub fn bounds(&self) -> Option<([f64; 3], [f64; 3])> {
        let mut mn = [f64::INFINITY; 3];
        let mut mx = [f64::NEG_INFINITY; 3];
        for &bi in &self.order {
            let b = &self.buckets[bi];
            if !(b.min[0] <= b.max[0]) {
                continue;
            }
            let w = Self::world_box_of(b);
            for k in 0..3 {
                let (lo, hi) = (w[k], w[k + 3]);
                if lo < mn[k] {
                    mn[k] = lo;
                }
                if hi > mx[k] {
                    mx[k] = hi;
                }
            }
        }
        if mn[0] <= mx[0] {
            Some((mn, mx))
        } else {
            None
        }
    }

    /// collider.js worldBoxOf: a bucket's world box as it stands, [min xyz, max xyz] (a turned one's as turnedBox
    /// bounds it).
    fn world_box_of(b: &Bucket) -> [f64; 6] {
        let t = b.t();
        let mut out = [0.0; 6];
        if let Some(r) = b.r() {
            for i in 0..3 {
                let (mut c, mut e) = (t[i], 0.0);
                for j in 0..3 {
                    let rr = r[j * 3 + i];
                    c += rr * ((b.min[j] + b.max[j]) / 2.0);
                    e += rr.abs() * ((b.max[j] - b.min[j]) / 2.0);
                }
                out[i] = c - e;
                out[i + 3] = c + e;
            }
            return out;
        }
        for k in 0..3 {
            out[k] = b.min[k] + t[k];
            out[k + 3] = b.max[k] + t[k];
        }
        out
    }

    /// collider.js capsuleContact (no `beneath`): the nearest point of the buckets (`only` one, or all) within `reach`
    /// of the capsule's surface, or None.
    pub fn capsule_contact(
        &self,
        feet: [f64; 3],
        height: f64,
        reach: f64,
        only: Option<usize>,
    ) -> Option<[f64; 3]> {
        let axis = max(0.0, height - 2.0 * CAPSULE_RADIUS);
        let middles = max(
            0.0,
            crate::jsmath::ceil(axis / (2.0 * CAPSULE_RADIUS * BEAD_OVERLAP)) - 1.0,
        );
        let n = middles + 2.0;
        let lim = CAPSULE_RADIUS + reach;
        let lim2 = lim * lim;
        let mut best = f64::INFINITY;
        let mut out = [0.0; 3];
        let g = lim + 2.0 * BOX_SKIN;
        for bi in self.near(feet[0] - g, feet[0] + g, feet[2] - g, feet[2] + g, None) {
            if only.is_some_and(|o| o != bi) {
                continue;
            }
            let bucket = &self.buckets[bi];
            let t = bucket.t();
            let rr = bucket.r();
            let mut lx = feet[0] - t[0];
            let mut lz = feet[2] - t[2];
            let mut i = 0.0;
            while i < n {
                let mut ly = feet[1] + CAPSULE_RADIUS + (axis * i) / (n - 1.0) - t[1];
                if let Some(r) = &rr {
                    [lx, ly, lz] = into_bucket(
                        feet[0],
                        feet[1] + CAPSULE_RADIUS + (axis * i) / (n - 1.0),
                        feet[2],
                        &t,
                        r,
                    );
                }
                i += 1.0;
                if !sphere_touches_box(lx, ly, lz, lim, &bucket.min, &bucket.max) {
                    continue;
                }
                let stamp = self.marks_stamp(bucket);
                let mut marks = bucket.marks.borrow_mut();
                let y_reach = lim + SPHERE_Y_SLACK;
                let wide = if bucket.wide.is_empty() {
                    Vec::new()
                } else {
                    bucket.wide_near(lx, ly, lz, lim + WIDE_MARGIN)
                };
                let mut lists = bucket.near_cells(lx, lz);
                if !bucket.wide.is_empty() {
                    lists.push(&wide);
                }
                for cell in lists {
                    for &ti in cell {
                        if marks[ti] == stamp {
                            continue;
                        }
                        marks[ti] = stamp;
                        if bucket.sight.as_ref().is_some_and(|s| s[ti]) {
                            continue;
                        }
                        if bucket.y_hi[ti] < ly - y_reach || bucket.y_lo[ti] > ly + y_reach {
                            continue;
                        }
                        let tri = &bucket.tris[ti];
                        if !tri_near(bucket, ti, lx, ly, lz, lim) {
                            continue;
                        }
                        let tp = closest_point_on_triangle(lx, ly, lz, tri);
                        let dx = lx - tp[0];
                        let dy = ly - tp[1];
                        let dz = lz - tp[2];
                        let d2 = dx * dx + dy * dy + dz * dz;
                        if !(d2 <= lim2 && d2 < best) {
                            continue;
                        }
                        best = d2;
                        out = match &rr {
                            Some(r) => [
                                r[0] * tp[0] + r[3] * tp[1] + r[6] * tp[2] + t[0],
                                r[1] * tp[0] + r[4] * tp[1] + r[7] * tp[2] + t[1],
                                r[2] * tp[0] + r[5] * tp[1] + r[8] * tp[2] + t[2],
                            ],
                            None => [tp[0] + t[0], tp[1] + t[1], tp[2] + t[2]],
                        };
                    }
                }
            }
        }
        if best < f64::INFINITY {
            Some(out)
        } else {
            None
        }
    }

    /// collider.js insideSolid: whether the point is inside a closed part of any bucket (an odd count of faces over it).
    pub fn inside_solid(&self, p: [f64; 3]) -> bool {
        const CROSSING_SAME: f64 = 1e-4;
        for &bi in &self.order {
            let b = &self.buckets[bi];
            if b.r_fn.is_some() || !(b.min[0] <= b.max[0]) {
                continue;
            }
            let t = b.t();
            let (lx, ly, lz) = (p[0] - t[0], p[1] - t[1], p[2] - t[2]);
            if lx < b.min[0] || lx > b.max[0] || lz < b.min[2] || lz > b.max[2] || ly > b.max[1] {
                continue;
            }
            let mut crossings: Vec<(usize, Vec<f64>)> = Vec::new();
            let mut cross = |ti: usize| {
                if b.y_hi[ti] < ly || b.sight.as_ref().is_some_and(|s| s[ti]) {
                    return;
                }
                let Some(h) = ray_triangle(lx, ly, lz, &UP, &b.tris[ti]) else {
                    return;
                };
                let part = b.part[ti];
                match crossings.iter_mut().find(|(p, _)| *p == part) {
                    Some((_, list)) => list.push(h),
                    None => crossings.push((part, vec![h])),
                }
            };
            if let Some(cell) =
                cell_key(floor(lx / CELL), floor(lz / CELL)).and_then(|k| b.grid.get(&k))
            {
                for &ti in cell {
                    cross(ti);
                }
            }
            if !b.wide.is_empty() {
                for ti in b.wide_on_ray([lx, ly, lz], &UP, b.max[1] - ly + 1.0) {
                    cross(ti);
                }
            }
            for (_, mut hits) in crossings {
                hits.sort_by(|a, b| a.total_cmp(b));
                let (mut n, mut last) = (0u32, f64::NEG_INFINITY);
                for x in hits {
                    if x - last > CROSSING_SAME {
                        n += 1;
                    }
                    last = x;
                }
                if n & 1 == 1 {
                    return true;
                }
            }
        }
        false
    }

    /// collider.js addMesh for a static bucket: `positions` (x, y, z a vertex), `indices` (three a triangle) and a
    /// column-major 4x4 `matrix`. A mesh added to an existing key joins that bucket.
    pub fn add_mesh(
        &mut self,
        key: &str,
        positions: &[f64],
        indices: &[usize],
        m: &[f64; 16],
        sight: Option<&[bool]>,
    ) {
        self.add_mesh_posed(key, positions, indices, m, sight, None, None, false);
    }

    /// collider.js addMesh with its mover's providers: `translation` and `rotation` where the bucket rides a pose (world
    /// = R b + t, asked at every query), and `posed` for one whose host calls `poses_moved` after each move. A mesh added
    /// to a standing bucket joins it and leaves its providers as they were.
    #[allow(clippy::too_many_arguments)]
    pub fn add_mesh_posed(
        &mut self,
        key: &str,
        positions: &[f64],
        indices: &[usize],
        m: &[f64; 16],
        sight: Option<&[bool]>,
        translation: Option<Translation>,
        rotation: Option<Rotation>,
        posed: bool,
    ) {
        let bi = match self.buckets.iter().position(|b| b.key == key) {
            Some(i) => i,
            None => {
                self.buckets.push(Bucket {
                    key: key.to_string(),
                    tris: Vec::new(),
                    tri_box: Vec::new(),
                    y_lo: Vec::new(),
                    y_hi: Vec::new(),
                    sight: None,
                    grid: HashMap::new(),
                    wide: Vec::new(),
                    wide_tree: RefCell::new(None),
                    min: [f64::INFINITY; 3],
                    max: [f64::NEG_INFINITY; 3],
                    marks: RefCell::new(Vec::new()),
                    part: Vec::new(),
                    parts: 0,
                    live: false,
                    t_fn: None,
                    r_fn: None,
                    posed: false,
                });
                self.buckets.len() - 1
            }
        };
        *self.filed.borrow_mut() = None;
        if !self.buckets[bi].live {
            let b = &mut self.buckets[bi];
            b.live = true;
            b.posed = posed && (translation.is_some() || rotation.is_some());
            b.t_fn = translation;
            b.r_fn = rotation;
            self.order.push(bi);
        }
        if self.buckets[bi].posed && !self.broad_dropped.get() {
            // collider.js filePosed: a new or grown posed bucket's box is made again at the next query
            self.pose_boxes.borrow_mut().0 = None;
        }
        let bucket = &mut self.buckets[bi];
        let part = bucket.parts;
        bucket.parts += 1;
        let tx = |i: usize| -> [f64; 3] {
            // A bad index reads NaN as JS reads undefined, rather than panicking.
            let at = |k: usize| positions.get(k).copied().unwrap_or(f64::NAN);
            let (x, y, z) = (at(i * 3), at(i * 3 + 1), at(i * 3 + 2));
            [
                m[0] * x + m[4] * y + m[8] * z + m[12],
                m[1] * x + m[5] * y + m[9] * z + m[13],
                m[2] * x + m[6] * y + m[10] * z + m[14],
            ]
        };
        if sight.is_some() && bucket.sight.is_none() {
            bucket.sight = Some(vec![false; bucket.tris.len()]);
        }
        let mirrored = m[0] * (m[5] * m[10] - m[6] * m[9]) - m[4] * (m[1] * m[10] - m[2] * m[9])
            + m[8] * (m[1] * m[6] - m[2] * m[5])
            < 0.0;
        for i in (0..indices.len() / 3 * 3).step_by(3) {
            let a = tx(indices[i]);
            let b = tx(indices[if mirrored { i + 2 } else { i + 1 }]);
            let c = tx(indices[if mirrored { i + 1 } else { i + 2 }]);
            let idx = bucket.tris.len();
            bucket.tris.push([a, b, c]);
            bucket.part.push(part);
            bucket.tri_box.push(None);
            if let Some(s) = bucket.sight.as_mut() {
                s.push(sight.is_some_and(|v| v.get(i / 3).copied().unwrap_or(false)));
            }
            bucket.y_lo.push(min3(a[1], b[1], c[1]));
            bucket.y_hi.push(max3(a[1], b[1], c[1]));
            for v in [&a, &b, &c] {
                for k in 0..3 {
                    if v[k] < bucket.min[k] {
                        bucket.min[k] = v[k];
                    }
                    if v[k] > bucket.max[k] {
                        bucket.max[k] = v[k];
                    }
                }
            }
            let min_x = floor(min3(a[0], b[0], c[0]) / CELL);
            let max_x = floor(max3(a[0], b[0], c[0]) / CELL);
            let min_z = floor(min3(a[2], b[2], c[2]) / CELL);
            let max_z = floor(max3(a[2], b[2], c[2]) / CELL);
            if (max_x - min_x + 1.0) * (max_z - min_z + 1.0) > FINE_CELLS_MAX {
                let mn = [
                    min3(a[0], b[0], c[0]),
                    min3(a[1], b[1], c[1]),
                    min3(a[2], b[2], c[2]),
                ];
                let mx = [
                    max3(a[0], b[0], c[0]),
                    max3(a[1], b[1], c[1]),
                    max3(a[2], b[2], c[2]),
                ];
                bucket.tri_box[idx] = Some((mn, mx));
                if (mn[0] + mn[1] + mn[2] + mx[0] + mx[1] + mx[2]).is_finite() {
                    bucket.wide.push(idx);
                }
                continue;
            }
            let mut gx = min_x;
            while gx <= max_x {
                let mut gz = min_z;
                while gz <= max_z {
                    if let Some(k) = cell_key(gx, gz) {
                        bucket.grid.entry(k).or_default().push(idx);
                    }
                    gz += 1.0;
                }
                gx += 1.0;
            }
        }
    }

    fn marks_stamp(&self, b: &Bucket) -> u64 {
        let mut m = b.marks.borrow_mut();
        if m.len() < b.tris.len() {
            m.resize(b.tris.len(), 0);
        }
        // u64 never wraps in a session's life, so a mark left by an old walk can never equal a new stamp
        let s = self.stamp.get() + 1;
        self.stamp.set(s);
        s
    }

    /// The broad phase's filing of every bucket, as buildBroad files it.
    fn filing(&self) -> std::cell::Ref<'_, Vec<Filed>> {
        if self.filed.borrow().is_none() {
            let filed = self.buckets.iter().map(Self::file_of).collect();
            *self.filed.borrow_mut() = Some(filed);
        }
        std::cell::Ref::map(self.filed.borrow(), |f| f.as_ref().expect("filed"))
    }

    /// collider.js fileBucket for one bucket. A mover that rides a floating frame unturned is filed there by its place
    /// in the JS; here it is asked by its box where it stands, which answers the same buckets to the narrow phase.
    fn file_of(b: &Bucket) -> Filed {
        if b.moves() {
            return if b.posed { Filed::Posed } else { Filed::Mover };
        }
        let (mn, mx) = (&b.min, &b.max);
        if !(mn[0] <= mx[0] && mn[1] <= mx[1] && mn[2] <= mx[2]) {
            return Filed::None;
        }
        for (size, span) in [
            (BROAD_CELL, BROAD_SPAN_MAX),
            (BROAD_COARSE_CELL, BROAD_COARSE_SPAN_MAX),
        ] {
            let x0 = floor((mn[0] + 0.0 - BOX_SKIN) / size);
            let x1 = floor((mx[0] + 0.0 + BOX_SKIN) / size);
            let z0 = floor((mn[2] + 0.0 - BOX_SKIN) / size);
            let z1 = floor((mx[2] + 0.0 + BOX_SKIN) / size);
            if (x1 - x0 + 1.0) * (z1 - z0 + 1.0) <= span {
                return Filed::Cells {
                    size,
                    x0,
                    x1,
                    z0,
                    z1,
                };
            }
        }
        Filed::Always
    }

    /// collider.js posedBoxes, when the pose count moved since they were made (or the filing was made again).
    fn posed_boxes(&self, filed: &[Filed]) {
        let mut pb = self.pose_boxes.borrow_mut();
        let seen = self.pose_count.get();
        if pb.0 == Some(seen) {
            return;
        }
        let mut u = [
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
        ];
        pb.2.clear();
        for &bi in &self.order {
            if !matches!(filed[bi], Filed::Posed) {
                continue;
            }
            let w = mover_box(&self.buckets[bi]);
            u[0] = min(u[0], w[0]);
            u[1] = max(u[1], w[1]);
            u[2] = min(u[2], w[2]);
            u[3] = max(u[3], w[3]);
            pb.2.insert(bi, w);
        }
        pb.0 = Some(seen);
        pb.1 = u;
    }

    /// collider.js _near: the buckets that may hold anything in the XZ box, in the order they were added, after
    /// `after` (the walk's last bucket when a sphere's walk restarts).
    fn near(&self, x0: f64, x1: f64, z0: f64, z1: f64, after: Option<usize>) -> Vec<usize> {
        let filed = self.filing();
        if self.broad_dropped.get() {
            // collider.js builds its filing here, its posed boxes to be made afresh
            self.broad_dropped.set(false);
            self.pose_boxes.borrow_mut().0 = None;
        }
        let first = after.map_or(0, |a| {
            self.order.iter().position(|&b| b == a).map_or(0, |p| p + 1)
        });
        let cx0 = floor(x0 / BROAD_CELL);
        let cx1 = floor(x1 / BROAD_CELL);
        let cz0 = floor(z0 / BROAD_CELL);
        let cz1 = floor(z1 / BROAD_CELL);
        if !((cx1 - cx0 + 1.0) * (cz1 - cz0 + 1.0) <= BROAD_QUERY_MAX) {
            return self.order[first.min(self.order.len())..].to_vec();
        }
        let kx0 = floor(x0 / BROAD_COARSE_CELL);
        let kx1 = floor(x1 / BROAD_COARSE_CELL);
        let kz0 = floor(z0 / BROAD_COARSE_CELL);
        let kz1 = floor(z1 / BROAD_COARSE_CELL);
        let posed_on = self.order.iter().any(|&i| matches!(filed[i], Filed::Posed));
        if posed_on {
            self.posed_boxes(&filed);
        }
        let pb = self.pose_boxes.borrow();
        let union_meets = posed_on && !box_misses(&pb.1, x0, x1, z0, z1);
        self.order[first.min(self.order.len())..]
            .iter()
            .copied()
            .filter(|&i| match filed[i] {
                Filed::None => false,
                Filed::Always => true,
                Filed::Mover => !box_misses(&mover_box(&self.buckets[i]), x0, x1, z0, z1),
                Filed::Posed => {
                    union_meets && pb.2.get(&i).is_some_and(|w| !box_misses(w, x0, x1, z0, z1))
                }
                Filed::Cells {
                    size,
                    x0: bx0,
                    x1: bx1,
                    z0: bz0,
                    z1: bz1,
                } => {
                    let (qx0, qx1, qz0, qz1) = if size == BROAD_CELL {
                        (cx0, cx1, cz0, cz1)
                    } else {
                        (kx0, kx1, kz0, kz1)
                    };
                    bx0 <= qx1 && qx0 <= bx1 && bz0 <= qz1 && qz0 <= bz1
                }
            })
            .collect()
    }

    /// collider.js raycast: the distance to the nearest face along `dir` within `max_dist`, Infinity for none.
    /// `bodies` leaves out the faces a sight-only mesh marked (BODY_RAY).
    pub fn raycast(&self, origin: [f64; 3], dir: [f64; 3], max_dist: f64, bodies: bool) -> f64 {
        self.raycast_hit(origin, dir, max_dist, bodies).dist
    }

    /// collider.js raycastHit, less the normal (`raycast_normal` answers it).
    pub fn raycast_hit(
        &self,
        origin: [f64; 3],
        dir: [f64; 3],
        max_dist: f64,
        bodies: bool,
    ) -> RayHit {
        self.ray_walk(origin, dir, max_dist, bodies)
    }

    /// collider.js raycastHit with its normal: the hit triangle's unit normal turned to face the ray, None on a miss.
    pub fn raycast_normal(
        &self,
        origin: [f64; 3],
        dir: [f64; 3],
        max_dist: f64,
        bodies: bool,
    ) -> (RayHit, Option<[f64; 3]>) {
        let hit = self.raycast_hit(origin, dir, max_dist, bodies);
        let normal = self.hit_normal(&hit, dir);
        (hit, normal)
    }

    /// collider.js penetrationAt: how far the resolve pushes a capsule of `height` standing at `feet` (a copy).
    pub fn penetration_at(&self, feet: [f64; 3], height: f64) -> f64 {
        let mut probe = feet;
        let mut out = MoveOut::default();
        self.resolve_capsule(&mut probe, &mut out, height, f64::INFINITY, false);
        hypot3(probe[0] - feet[0], probe[1] - feet[1], probe[2] - feet[2])
    }

    /// collider.js sphereOverlaps: whether any face a body meets lies within `radius` of `center`.
    pub fn sphere_overlaps(&self, center: [f64; 3], radius: f64) -> bool {
        let r2 = radius * radius;
        let g = radius + 2.0 * BOX_SKIN;
        for bi in self.near(
            center[0] - g,
            center[0] + g,
            center[2] - g,
            center[2] + g,
            None,
        ) {
            let bucket = &self.buckets[bi];
            let t = bucket.t();
            let [lx, ly, lz] = match bucket.r() {
                Some(r) => into_bucket(center[0], center[1], center[2], &t, &r),
                None => [center[0] - t[0], center[1] - t[1], center[2] - t[2]],
            };
            if !sphere_touches_box(lx, ly, lz, radius, &bucket.min, &bucket.max) {
                continue;
            }
            let stamp = self.marks_stamp(bucket);
            let mut marks = bucket.marks.borrow_mut();
            let y_reach = radius + SPHERE_Y_SLACK;
            let wide = if bucket.wide.is_empty() {
                Vec::new()
            } else {
                bucket.wide_near(lx, ly, lz, radius + WIDE_MARGIN)
            };
            let mut lists = bucket.near_cells(lx, lz);
            if !bucket.wide.is_empty() {
                lists.push(&wide);
            }
            for cell in lists {
                for &ti in cell {
                    if marks[ti] == stamp {
                        continue;
                    }
                    marks[ti] = stamp;
                    if bucket.sight.as_ref().is_some_and(|s| s[ti]) {
                        continue;
                    }
                    if bucket.y_hi[ti] < ly - y_reach || bucket.y_lo[ti] > ly + y_reach {
                        continue;
                    }
                    if !tri_near(bucket, ti, lx, ly, lz, radius) {
                        continue;
                    }
                    let tp = closest_point_on_triangle(lx, ly, lz, &bucket.tris[ti]);
                    let (dx, dy, dz) = (lx - tp[0], ly - tp[1], lz - tp[2]);
                    if dx * dx + dy * dy + dz * dz < r2 {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// The ray walk under raycastHit.
    fn ray_walk(&self, origin: [f64; 3], dir: [f64; 3], max_dist: f64, bodies: bool) -> RayHit {
        let mut best = f64::INFINITY;
        let mut best_key = None;
        let mut best_tri = None;
        let mut best_r = None;
        let dir_w = dir;
        let ex = origin[0] + dir[0] * max_dist;
        let ez = origin[2] + dir[2] * max_dist;
        let near = self.near(
            min(origin[0], ex) - BOX_SKIN,
            max(origin[0], ex) + BOX_SKIN,
            min(origin[2], ez) - BOX_SKIN,
            max(origin[2], ez) + BOX_SKIN,
            None,
        );
        for bi in near {
            let bucket = &self.buckets[bi];
            let t = bucket.t();
            let rr = bucket.r();
            let (o, dir) = match &rr {
                Some(r) => (
                    into_bucket(origin[0], origin[1], origin[2], &t, r),
                    into_bucket(dir_w[0], dir_w[1], dir_w[2], &[0.0; 3], r),
                ),
                None => (
                    [origin[0] - t[0], origin[1] - t[1], origin[2] - t[2]],
                    dir_w,
                ),
            };
            let (ox, oy, oz) = (o[0], o[1], o[2]);
            if !segment_hits_box(o, &dir, &bucket.min, &bucket.max, min(max_dist, best)) {
                continue;
            }
            let mut cx = floor(ox / CELL);
            let mut cz = floor(oz / CELL);
            let step_x = if dir[0] > 0.0 { 1.0 } else { -1.0 };
            let step_z = if dir[2] > 0.0 { 1.0 } else { -1.0 };
            let inv_x = if dir[0] != 0.0 {
                1.0 / dir[0]
            } else {
                f64::INFINITY
            };
            let inv_z = if dir[2] != 0.0 {
                1.0 / dir[2]
            } else {
                f64::INFINITY
            };
            let mut t_max_x = if dir[0] != 0.0 {
                ((cx + if step_x > 0.0 { 1.0 } else { 0.0 }) * CELL - ox) * inv_x
            } else {
                f64::INFINITY
            };
            let mut t_max_z = if dir[2] != 0.0 {
                ((cz + if step_z > 0.0 { 1.0 } else { 0.0 }) * CELL - oz) * inv_z
            } else {
                f64::INFINITY
            };
            let t_delta_x = (CELL * inv_x).abs();
            let t_delta_z = (CELL * inv_z).abs();
            let stamp = self.marks_stamp(bucket);
            let mut marks = bucket.marks.borrow_mut();
            let dy = dir[1];
            let passed = if bodies { bucket.sight.as_ref() } else { None };
            let mut walked = 0.0;
            while walked <= min(max_dist, best) {
                if let Some(cell) = cell_key(cx, cz).and_then(|k| bucket.grid.get(&k)) {
                    let t_out = min(min(min(t_max_x, t_max_z), max_dist), best);
                    let y0 = oy + dy * walked;
                    let y1 = oy + dy * t_out;
                    let r_lo = (if y0 < y1 { y0 } else { y1 }) - RAY_Y_SLACK;
                    let r_hi = (if y0 < y1 { y1 } else { y0 }) + RAY_Y_SLACK;
                    for &ti in cell {
                        if marks[ti] == stamp {
                            continue;
                        }
                        if bucket.y_hi[ti] < r_lo || bucket.y_lo[ti] > r_hi {
                            continue;
                        }
                        marks[ti] = stamp;
                        if passed.is_some_and(|p| p[ti]) {
                            continue;
                        }
                        if let Some(hit) = ray_triangle(ox, oy, oz, &dir, &bucket.tris[ti]) {
                            if hit < best && hit <= max_dist {
                                best = hit;
                                best_key = Some(bi);
                                best_tri = Some(ti);
                                best_r = rr;
                            }
                        }
                    }
                }
                if t_max_x < t_max_z {
                    walked = t_max_x;
                    t_max_x += t_delta_x;
                    cx += step_x;
                } else {
                    walked = t_max_z;
                    t_max_z += t_delta_z;
                    cz += step_z;
                }
            }
            drop(marks);
            if !bucket.wide.is_empty() {
                for ti in bucket.wide_on_ray(o, &dir, min(max_dist, best)) {
                    if passed.is_some_and(|p| p[ti]) {
                        continue;
                    }
                    if let Some(hit) = ray_triangle(ox, oy, oz, &dir, &bucket.tris[ti]) {
                        if hit < best && hit <= max_dist {
                            best = hit;
                            best_key = Some(bi);
                            best_tri = Some(ti);
                            best_r = rr;
                        }
                    }
                }
            }
        }
        RayHit {
            dist: best,
            bucket: best_key,
            tri: best_tri,
            turn: best_r,
        }
    }

    /// collider.js raycastHit's `normal`: the hit triangle's unit normal, turned to face the ray along `dir`.
    pub fn hit_normal(&self, hit: &RayHit, dir: [f64; 3]) -> Option<[f64; 3]> {
        let [a, b, c] = *self.buckets.get(hit.bucket?)?.tris.get(hit.tri?)?;
        let mut nx = (b[1] - a[1]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[1] - a[1]);
        let mut ny = (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]);
        let mut nz = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        if let Some(r) = &hit.turn {
            // a mover's face, turned as it stood
            let wx = r[0] * nx + r[3] * ny + r[6] * nz;
            let wy = r[1] * nx + r[4] * ny + r[7] * nz;
            let wz = r[2] * nx + r[5] * ny + r[8] * nz;
            nx = wx;
            ny = wy;
            nz = wz;
        }
        let h = crate::jsmath::hypot3(nx, ny, nz);
        // `|| 1`: a zero (or NaN) length divides by one
        let l = if h == 0.0 || h.is_nan() { 1.0 } else { h };
        nx /= l;
        ny /= l;
        nz /= l;
        if nx * dir[0] + ny * dir[1] + nz * dir[2] > 0.0 {
            nx = -nx;
            ny = -ny;
            nz = -nz;
        }
        Some([nx, ny, nz])
    }

    /// collider.js capsuleCast: rays from nine spokes round each of `samples` points on p1..p2.
    pub fn capsule_cast(
        &self,
        p1: [f64; 3],
        p2: [f64; 3],
        radius: f64,
        dir: [f64; 3],
        max_dist: f64,
        samples: usize,
    ) -> RayHit {
        const SPOKES: [f64; 18] = [
            0.0, 0.0, 1.0, 0.0, -1.0, 0.0, 0.0, 1.0, 0.0, -1.0, 1.0, 1.0, 1.0, -1.0, -1.0, 1.0,
            -1.0, -1.0,
        ];
        let (ax, ay, az) = (p2[0] - p1[0], p2[1] - p1[1], p2[2] - p1[2]);
        let (mut ux, mut uy, mut uz) = (-dir[2], 0.0, dir[0]);
        let mut ul = hypot3(ux, uy, uz);
        if ul < 1e-6 {
            ux = 1.0;
            uy = 0.0;
            uz = 0.0;
            ul = 1.0;
        }
        ux /= ul;
        uy /= ul;
        uz /= ul;
        let vx = dir[1] * uz - dir[2] * uy;
        let vy = dir[2] * ux - dir[0] * uz;
        let vz = dir[0] * uy - dir[1] * ux;
        let reach = max_dist + radius;
        let mut best = f64::INFINITY;
        let mut best_key = None;
        let n = if ax == 0.0 && ay == 0.0 && az == 0.0 {
            1
        } else {
            std::cmp::max(1, samples)
        };
        for i in 0..n {
            let t = if n == 1 {
                0.0
            } else {
                i as f64 / (n - 1) as f64
            };
            let (bx, by, bz) = (p1[0] + ax * t, p1[1] + ay * t, p1[2] + az * t);
            let h = radius * std::f64::consts::FRAC_1_SQRT_2;
            for sp in 0..9 {
                let (su, sv) = (SPOKES[sp * 2], SPOKES[sp * 2 + 1]);
                let k = if sp >= 5 { h } else { radius };
                let o = [
                    bx + (su * ux + sv * vx) * k,
                    by + (su * uy + sv * vy) * k,
                    bz + (su * uz + sv * vz) * k,
                ];
                let hit = self.raycast_hit(o, dir, min(reach, best), false);
                if hit.dist < best {
                    best = hit.dist;
                    best_key = hit.bucket;
                }
            }
        }
        RayHit {
            dist: if best.is_finite() {
                max(0.0, best - radius)
            } else {
                f64::INFINITY
            },
            bucket: best_key,
            tri: None,
            turn: None,
        }
    }

    /// collider.js sphereCast.
    pub fn sphere_cast(
        &self,
        origin: [f64; 3],
        radius: f64,
        dir: [f64; 3],
        max_dist: f64,
    ) -> RayHit {
        self.capsule_cast(origin, origin, radius, dir, max_dist, 1)
    }

    /// collider.js _resolveSphere: pushes `center` out of every face within the radius, one face at a time.
    #[allow(clippy::too_many_arguments)]
    fn resolve_sphere(
        &self,
        center: &mut [f64; 3],
        radius: f64,
        out: &mut MoveOut,
        stand_ceil: f64,
        one_way: OneWay,
        mid_body: bool,
    ) {
        let gn = ground_ny();
        let mut grounded = false;
        let mut ceiling = false;
        let mut pushed_down = false;
        let mut ground_key: Option<usize> = None;
        let (mut lift_y, mut lift_x, mut lift_z, mut into_x, mut into_z) =
            (f64::NEG_INFINITY, 0.0, 0.0, 0.0, 0.0);
        let (c0x, c0y, c0z) = (center[0], center[1], center[2]);
        let reach = radius + SKIN;
        let g = reach + BROAD_PAD + 2.0 * BOX_SKIN;
        let (mut gx, mut gz) = (center[0], center[2]);
        let mut walked: Option<usize> = None;
        let mut near = self.near(gx - g, gx + g, gz - g, gz + g, None);
        let mut bi: i64 = 0;
        loop {
            if (center[0] - gx).abs() > BROAD_PAD || (center[2] - gz).abs() > BROAD_PAD {
                gx = center[0];
                gz = center[2];
                near = self.near(gx - g, gx + g, gz - g, gz + g, walked);
                bi = 0;
                continue;
            }
            if bi as usize >= near.len() {
                break;
            }
            let bidx = near[bi as usize];
            bi += 1;
            let bucket = &self.buckets[bidx];
            walked = Some(bidx);
            let t = bucket.t();
            let rr = bucket.r();
            let [bx, by, bz] = match &rr {
                Some(r) => into_bucket(center[0], center[1], center[2], &t, r),
                None => [center[0] - t[0], center[1] - t[1], center[2] - t[2]],
            };
            if !sphere_touches_box(bx, by, bz, radius + SKIN, &bucket.min, &bucket.max) {
                continue;
            }
            let stamp = self.marks_stamp(bucket);
            let mut marks = bucket.marks.borrow_mut();
            let y_reach = reach + SPHERE_Y_SLACK;
            let wide = if bucket.wide.is_empty() {
                Vec::new()
            } else {
                bucket.wide_near(bx, by, bz, radius + SKIN + WIDE_MARGIN)
            };
            let mut lists = bucket.near_cells(bx, bz);
            if !bucket.wide.is_empty() {
                lists.push(&wide);
            }
            for cell in lists {
                for &ti in cell {
                    if marks[ti] == stamp {
                        continue;
                    }
                    marks[ti] = stamp;
                    if bucket.sight.as_ref().is_some_and(|s| s[ti]) {
                        continue;
                    }
                    let [lx, ly, lz] = match &rr {
                        Some(r) => into_bucket(center[0], center[1], center[2], &t, r),
                        None => [center[0] - t[0], center[1] - t[1], center[2] - t[2]],
                    };
                    if bucket.y_hi[ti] < ly - y_reach || bucket.y_lo[ti] > ly + y_reach {
                        continue;
                    }
                    let tri = &bucket.tris[ti];
                    if !tri_near(bucket, ti, lx, ly, lz, radius + SKIN) {
                        continue;
                    }
                    let tp = closest_point_on_triangle(lx, ly, lz, tri);
                    let mut dx = lx - tp[0];
                    let mut dy = ly - tp[1];
                    let mut dz = lz - tp[2];
                    if let Some(r) = &rr {
                        let wx = r[0] * dx + r[3] * dy + r[6] * dz;
                        let wy = r[1] * dx + r[4] * dy + r[7] * dz;
                        let wz = r[2] * dx + r[5] * dy + r[8] * dz;
                        dx = wx;
                        dy = wy;
                        dz = wz;
                    }
                    let d2 = dx * dx + dy * dy + dz * dz;
                    let contact_r = radius + SKIN;
                    if d2 >= contact_r * contact_r || d2 == 0.0 {
                        continue;
                    }
                    let d = sqrt(d2);
                    let wall_above = (dy > 0.0 && center[1] - dy > stand_ceil)
                        || (mid_body && dy > 0.0 && dy / d >= gn);
                    let floor_above = !matches!(one_way, OneWay::Off)
                        && d < radius
                        && !wall_above
                        && dy / d <= -gn
                        && (match one_way {
                            OneWay::On => true,
                            OneWay::Below(v) => {
                                (if rr.is_some() {
                                    center[1] - dy
                                } else {
                                    t[1] + (ly - dy)
                                }) < center[1] + v
                            }
                            OneWay::Off => false,
                        })
                        && (match &rr {
                            Some(r) => face_ny_turned(tri, r),
                            None => face_ny(tri),
                        }) >= gn;
                    let unstood = floor_above && self.walk.get() != 0.0 && self.walk_refused.get();
                    if floor_above && !unstood {
                        let dh2 = dx * dx + dz * dz;
                        let cy = if rr.is_some() {
                            center[1] - dy
                        } else {
                            t[1] + (ly - dy)
                        };
                        center[1] = cy + sqrt(max(0.0, radius * radius - dh2));
                        grounded = true;
                        if ground_key.is_none() || bucket.key != "dungeon" {
                            ground_key = Some(bidx);
                        }
                        if self.walk.get() != 0.0 {
                            lift_y = cy;
                            lift_x = center[0] - dx;
                            lift_z = center[2] - dz;
                            into_x = -dx;
                            into_z = -dz;
                        }
                        continue;
                    }
                    if d < radius {
                        if wall_above || unstood {
                            let dh = sqrt(dx * dx + dz * dz);
                            if dh > 1e-6 {
                                let push_h = (radius - d) / dh;
                                center[0] += dx * push_h;
                                center[2] += dz * push_h;
                            } else {
                                let push = (radius - d) / d;
                                center[1] += dy * push;
                            }
                        } else {
                            let push = (radius - d) / d;
                            center[0] += dx * push;
                            center[1] += dy * push;
                            center[2] += dz * push;
                        }
                    }
                    let ny = dy / d;
                    let touching = d < radius;
                    if ny >= gn && !wall_above {
                        grounded = true;
                        if ground_key.is_none() || bucket.key != "dungeon" {
                            ground_key = Some(bidx);
                        }
                    }
                    if touching && ny <= -0.5 {
                        ceiling = true;
                    }
                    if touching && ny <= -gn {
                        pushed_down = true;
                    }
                }
            }
        }
        if lift_y > f64::NEG_INFINITY
            && !self.stands_on(lift_x, lift_z, into_x, into_z, center[1], radius)
        {
            center[0] = c0x;
            center[1] = c0y;
            center[2] = c0z;
            self.walk_refused.set(true);
            self.resolve_sphere(center, radius, out, stand_ceil, one_way, mid_body);
            self.walk_refused.set(false);
            return;
        }
        out.grounded = out.grounded || grounded;
        out.hit_ceiling = out.hit_ceiling || ceiling;
        out.pushed_down = out.pushed_down || pushed_down;
        if let Some(k) = ground_key {
            if out.ground_key.is_none() || self.buckets[k].key != "dungeon" {
                out.ground_key = Some(k);
            }
        }
    }

    /// collider.js _resolveCapsule: the capsule's beads resolved bottom to top, up to three rounds.
    pub(crate) fn resolve_capsule<F: Feet>(
        &self,
        feet: &mut F,
        out: &mut MoveOut,
        height: f64,
        stand_ceil: f64,
        straddle: bool,
    ) {
        let entry_y = feet.get(1);
        let axis = max(0.0, height - 2.0 * CAPSULE_RADIUS);
        let mut low = [feet.get(0), feet.get(1) + CAPSULE_RADIUS, feet.get(2)];
        let mut high = [
            feet.get(0),
            feet.get(1) + CAPSULE_RADIUS + axis,
            feet.get(2),
        ];
        let span = 2.0 * CAPSULE_RADIUS * BEAD_OVERLAP;
        let middles = max(0.0, crate::jsmath::ceil(axis / span) - 1.0) as usize;
        let mut mid = vec![[0.0f64; 3]; middles];
        let tall = height > RIDE_HEIGHT || self.keep_floor.get();
        let low_one_way = if straddle {
            OneWay::Below(axis)
        } else {
            OneWay::On
        };
        let mut low_floor = f64::NEG_INFINITY;
        for _iter in 0..3 {
            let (sx, sy, sz) = (low[0], low[1], low[2]);
            if tall {
                let mut lo = MoveOut::default();
                self.resolve_sphere(
                    &mut low,
                    CAPSULE_RADIUS,
                    &mut lo,
                    stand_ceil,
                    low_one_way,
                    false,
                );
                if lo.grounded {
                    low_floor = low[1];
                }
                out.grounded = out.grounded || lo.grounded;
                out.hit_ceiling = out.hit_ceiling || lo.hit_ceiling;
                out.pushed_down = out.pushed_down || lo.pushed_down;
                if let Some(k) = lo.ground_key {
                    if out.ground_key.is_none() || self.buckets[k].key != "dungeon" {
                        out.ground_key = Some(k);
                    }
                }
            } else {
                self.resolve_sphere(
                    &mut low,
                    CAPSULE_RADIUS,
                    out,
                    stand_ceil,
                    low_one_way,
                    false,
                );
            }
            for (i, m2) in mid.iter_mut().enumerate() {
                m2[0] = low[0];
                m2[2] = low[2];
                m2[1] = low[1] + (axis * (i + 1) as f64) / (middles + 1) as f64;
                self.resolve_sphere(m2, CAPSULE_RADIUS, out, stand_ceil, OneWay::Off, true);
                low[0] = m2[0];
                low[2] = m2[2];
                low[1] = m2[1] - (axis * (i + 1) as f64) / (middles + 1) as f64;
            }
            high[0] = low[0];
            high[2] = low[2];
            high[1] = low[1] + axis;
            let high_one_way = if axis == 0.0 {
                low_one_way
            } else {
                OneWay::Off
            };
            self.resolve_sphere(
                &mut high,
                CAPSULE_RADIUS,
                out,
                stand_ceil,
                high_one_way,
                axis != 0.0,
            );
            low[0] = high[0];
            low[2] = high[2];
            low[1] = high[1] - axis;
            if low[0] == sx && low[1] == sy && low[2] == sz {
                break;
            }
        }
        feet.set(0, low[0]);
        feet.set(1, low[1] - CAPSULE_RADIUS);
        let floor_feet = if tall && out.hit_ceiling {
            low_floor - CAPSULE_RADIUS
        } else {
            f64::NEG_INFINITY
        };
        if feet.get(1) < floor_feet {
            feet.set(1, floor_feet);
        }
        feet.set(2, low[2]);
        if out.hit_ceiling && feet.get(1) > entry_y {
            let mut probe_out = MoveOut::default();
            for i in 1..=middles + 1 {
                let y = feet.get(1) + CAPSULE_RADIUS + (axis * i as f64) / (middles + 1) as f64;
                let mut probe = [feet.get(0), y, feet.get(2)];
                self.resolve_sphere(
                    &mut probe,
                    CAPSULE_RADIUS,
                    &mut probe_out,
                    f64::INFINITY,
                    OneWay::Off,
                    false,
                );
                if probe[1] < y - 1e-4 {
                    feet.set(1, max(entry_y, floor_feet));
                    break;
                }
            }
        }
        if feet.get(1) - entry_y > SKIN
            && self
                .raycast(
                    [
                        feet.get(0),
                        entry_y + CAPSULE_RADIUS + axis - SKIN,
                        feet.get(2),
                    ],
                    UP,
                    feet.get(1) - entry_y + SKIN,
                    true,
                )
                .is_finite()
        {
            out.refused = true;
            feet.set(1, max(entry_y, floor_feet));
        }
    }

    /// collider.js move with its last three flags: `keep_floor`, `no_step` (no step ladder) and `on_ground`.
    #[allow(clippy::too_many_arguments)]
    pub fn move_feet_with<F: Feet>(
        &self,
        feet: &mut F,
        d: [f64; 3],
        height: f64,
        snap: bool,
        keep_floor: bool,
        no_step: bool,
        on_ground: bool,
    ) -> MoveOut {
        let was = (
            self.keep_floor.get(),
            self.no_step.get(),
            self.on_ground.get(),
            self.walk.get(),
        );
        self.keep_floor.set(keep_floor);
        self.no_step.set(no_step);
        self.on_ground.set(on_ground);
        let r = self.move_inner(feet, d[0], d[1], d[2], height, snap);
        self.keep_floor.set(was.0);
        self.no_step.set(was.1);
        self.on_ground.set(was.2);
        self.walk.set(was.3);
        r
    }

    /// collider.js move: the capsule of `height` moved by (dx, dy, dz) from `feet`, which it writes back. `snap` lets a
    /// walk keep to a floor up to a step below.
    pub fn move_feet<F: Feet>(
        &self,
        feet: &mut F,
        dx: f64,
        dy: f64,
        dz: f64,
        height: f64,
        snap: bool,
    ) -> MoveOut {
        let was = (
            self.keep_floor.get(),
            self.no_step.get(),
            self.on_ground.get(),
            self.walk.get(),
        );
        self.keep_floor.set(false);
        self.no_step.set(false);
        self.on_ground.set(false);
        let r = self.move_inner(feet, dx, dy, dz, height, snap);
        self.keep_floor.set(was.0);
        self.no_step.set(was.1);
        self.on_ground.set(was.2);
        self.walk.set(was.3);
        r
    }

    fn move_inner<F: Feet>(
        &self,
        feet: &mut F,
        dx: f64,
        dy: f64,
        dz: f64,
        height: f64,
        snap: bool,
    ) -> MoveOut {
        let max_comp = max(max(dx.abs(), dy.abs()), dz.abs());
        if max_comp > SUBSTEP_LEN {
            let n = min(SUBSTEPS_MAX, crate::jsmath::ceil(max_comp / SUBSTEP_LEN));
            let mut out = MoveOut::default();
            let mut i = 0.0;
            while i < n {
                let r = self.move_step(feet, dx / n, dy / n, dz / n, height, snap);
                out.grounded = r.grounded;
                out.ground_key = r.ground_key;
                out.hit_ceiling = out.hit_ceiling || r.hit_ceiling;
                i += 1.0;
            }
            return out;
        }
        self.move_step(feet, dx, dy, dz, height, snap)
    }

    /// collider.js _standsOn: whether a walk's new floor has room for the body above it.
    fn stands_on(&self, x: f64, z: f64, ix: f64, iz: f64, cy: f64, r: f64) -> bool {
        let reach = self.walk.get() - r;
        if !(reach > 0.0) {
            return true;
        }
        let l = hypot2(ix, iz);
        let ux = if l > 1e-9 { ix / l } else { 0.0 };
        let uz = if l > 1e-9 { iz / l } else { 0.0 };
        for k in STAND_ACROSS {
            let o = [
                x + ux * STAND_INSET - uz * k * STAND_SPREAD,
                cy,
                z + uz * STAND_INSET + ux * k * STAND_SPREAD,
            ];
            if self.raycast(o, UP, reach, true).is_finite() {
                return false;
            }
        }
        true
    }

    /// collider.js _moveStep: the sideways pass (with the step ladder), the vertical pass, the landing search and
    /// the floor snap.
    fn move_step<F: Feet>(
        &self,
        feet: &mut F,
        dx: f64,
        dy: f64,
        dz: f64,
        height: f64,
        snap: bool,
    ) -> MoveOut {
        let mut out = MoveOut::default();
        let before_x = feet.get(0);
        let before_z = feet.get(2);
        let entry_y = feet.get(1);
        let stand_ceil = entry_y + STEP_OFFSET;
        feet.set(0, feet.get(0) + dx);
        feet.set(2, feet.get(2) + dz);
        let mut h_out = MoveOut::default();
        self.walk.set(if dy == 0.0 || self.on_ground.get() {
            height
        } else {
            0.0
        });
        self.resolve_capsule(feet, &mut h_out, height, f64::INFINITY, true);
        if h_out.refused {
            feet.set(0, before_x);
            feet.set(2, before_z);
        }
        let moved_sq = sq(feet.get(0) - before_x) + sq(feet.get(2) - before_z);
        let wanted_sq = dx * dx + dz * dz;
        if !self.no_step.get() && dy <= 0.0 && wanted_sq > 1e-8 && moved_sq < wanted_sq * 0.25 {
            let mut prev_resolved_y = feet.get(1);
            for lift in [0.125, 0.25, 0.375, STEP_OFFSET] {
                let mut raised = [before_x, feet.get(1) + lift, before_z];
                let mut start_out = MoveOut::default();
                self.resolve_capsule(&mut raised, &mut start_out, height, stand_ceil, false);
                if raised[1] <= prev_resolved_y + 1e-4 {
                    break;
                }
                if start_out.refused {
                    break;
                }
                prev_resolved_y = raised[1];
                let mut retry = [before_x + dx, raised[1], before_z + dz];
                let mut retry_out = MoveOut::default();
                self.resolve_capsule(&mut retry, &mut retry_out, height, stand_ceil, false);
                let retry_sq = sq(retry[0] - before_x) + sq(retry[2] - before_z);
                if retry_sq < wanted_sq * 0.25 || retry_out.pushed_down {
                    continue;
                }
                if retry[1] > stand_ceil + 1e-4 {
                    continue;
                }
                let mut landed = None;
                let mut y = retry[1];
                loop {
                    let probe_y = max(y, entry_y);
                    let mut probe = [retry[0], probe_y, retry[2]];
                    let mut probe_out = MoveOut::default();
                    self.resolve_capsule(&mut probe, &mut probe_out, height, stand_ceil, false);
                    let slid_sq = sq(probe[0] - retry[0]) + sq(probe[2] - retry[2]);
                    if probe_out.grounded
                        && !probe_out.pushed_down
                        && slid_sq < 1e-8
                        && probe[1] <= stand_ceil + 1e-4
                        && probe[1] >= entry_y - 1e-4
                    {
                        landed = Some(probe);
                        break;
                    }
                    if probe_y <= entry_y {
                        break;
                    }
                    y -= STEP_OFFSET / 8.0;
                }
                let Some(landed) = landed else { continue };
                feet.set(0, landed[0]);
                feet.set(1, landed[1]);
                feet.set(2, landed[2]);
                break;
            }
        }
        let (vx0, vy0, vz0) = (feet.get(0), feet.get(1), feet.get(2));
        feet.set(1, feet.get(1) + dy);
        self.resolve_capsule(feet, &mut out, height, f64::INFINITY, dy > 0.0);
        if dy < 0.0 && out.grounded && (sq(feet.get(0) - vx0) + sq(feet.get(2) - vz0)) > 1e-12 {
            let (mut lo, mut hi) = (0.0, -dy);
            for _ in 0..10 {
                let mid = (lo + hi) / 2.0;
                let mut probe = [vx0, vy0 - mid, vz0];
                let mut p_out = MoveOut::default();
                self.resolve_capsule(&mut probe, &mut p_out, height, f64::INFINITY, false);
                if sq(probe[0] - vx0) + sq(probe[1] - (vy0 - mid)) + sq(probe[2] - vz0) < 1e-12 {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let mut stop = [vx0, vy0 - lo, vz0];
            let mut s_out = MoveOut::default();
            self.resolve_capsule(&mut stop, &mut s_out, height, f64::INFINITY, false);
            if s_out.grounded {
                feet.set(0, stop[0]);
                feet.set(1, stop[1]);
                feet.set(2, stop[2]);
                out.grounded = true;
                out.hit_ceiling = s_out.hit_ceiling;
                out.pushed_down = s_out.pushed_down;
                out.ground_key = s_out.ground_key;
            }
        }
        if snap && dy <= 0.0 && !out.grounded {
            let mut y = feet.get(1) - STEP_OFFSET / 8.0;
            while y >= feet.get(1) - STEP_OFFSET - 1e-9 {
                let mut probe = [feet.get(0), y, feet.get(2)];
                let mut probe_out = MoveOut::default();
                self.resolve_capsule(&mut probe, &mut probe_out, height, f64::INFINITY, false);
                let slid_sq = sq(probe[0] - feet.get(0)) + sq(probe[2] - feet.get(2));
                if probe_out.grounded
                    && !probe_out.pushed_down
                    && slid_sq <= sq(STEP_OFFSET / 8.0)
                    && probe[1] > feet.get(1) - STEP_OFFSET + 1e-4
                    && probe[1] <= feet.get(1) + 1e-4
                {
                    let mut settle = [probe[0], probe[1] - SKIN, probe[2]];
                    let mut settle_out = MoveOut::default();
                    self.resolve_capsule(
                        &mut settle,
                        &mut settle_out,
                        height,
                        f64::INFINITY,
                        false,
                    );
                    let settled = settle_out.grounded
                        && !settle_out.pushed_down
                        && settle[1] <= probe[1] + 1e-6
                        && sq(settle[0] - probe[0]) + sq(settle[2] - probe[2])
                            <= sq(STEP_OFFSET / 8.0);
                    let land = if settled { settle } else { probe };
                    feet.set(0, land[0]);
                    feet.set(1, land[1]);
                    feet.set(2, land[2]);
                    out.grounded = true;
                    out.ground_key = if settled {
                        settle_out.ground_key
                    } else {
                        probe_out.ground_key
                    };
                    break;
                }
                y -= STEP_OFFSET / 8.0;
            }
        }
        self.terrain_floor(feet, &mut out, before_x, before_z, dy, height, snap);
        out
    }
}

/// `oneWayFloor`: false (off), true (on), or a number (on below the centre plus that much).
#[derive(Clone, Copy)]
enum OneWay {
    Off,
    On,
    Below(f64),
}
