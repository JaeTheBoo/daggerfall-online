//! The Elite Gates' ground: `src/world/eliteGates/egGround.js`. The law's floors, walls and vaults dressed as the
//! Battlemages' academy, laid into the circle's one mesh where the law's own surfaces stand: a disc's floor cut into
//! regions in its own plane (egDiscFloor), the academy's wall (pilasters, arched windows, cornice), the passages' vaults,
//! the kits' own forms (the Caverns' rock, the Stacks' bookcases, the Forge's hearths, the Ossuary's loculi, the
//! Colonnade, the Thicket), the chambers' arcades, tiers, long walls and chokepoint arches, the end plate's door and the
//! vignettes.
//!
//! The hall's spec (its discs, passages, decos, alcoves) is the law's (net/eliteGates/egLaw.js egCircleSpecs, the other
//! thread's) and comes in as data. Every piece is laid into a [`MeshKit`], one bucket a record: the JS lays the same
//! triangles into gateModel.js `faces()` through the same winding (egGround.js facesKit). A piece (the caller's
//! occluder in egHall.js) is laid through the `piece` callback.

use serde::Deserialize;

use super::kit::{MeshKit, Out, Uv, QUAD_UV, TRI_UV, V3};
use crate::makers::js::{atan2, cos, hypot, round, sin, PI};

const TAU: f64 = PI * 2.0;
/// UV a metre (2 m a repeat).
const S: f64 = 0.5;

/// EG_GROUND_RECORD: the ground's records (egBandArt.js EG_DRESS and egKit.js EG_KIT_RECORD).
pub mod rec {
    pub const FLOOR: u32 = 0;
    pub const METAL: u32 = 1;
    pub const ROOT: u32 = 2;
    pub const ARENA: u32 = 4;
    pub const COBBLE: u32 = 31;
    pub const EDGE: u32 = 32;
    pub const MOLTEN: u32 = 33;
    pub const WALL: u32 = 56;
    pub const SHAFT: u32 = 60;
    pub const MOULDING: u32 = 61;
    pub const VOUSSOIR: u32 = 62;
    pub const INLAY: u32 = 71;
}
use rec as R;

/// A region in the inlay's second zone (its metal tesserae): the inlay's record read as the metal half.
const INLAY_METAL: i64 = 1000 + R::INLAY as i64;
/// The inlay's lines (m): its picture's two zones each span this much in the floor.
const INLAY_LINE: f64 = 2.0;
/// The root's bed of the band's deep stone (rows 70 to 100 of 128): the rock's and the trunks' picture.
const ROCK_BED: [f64; 2] = [70.0 / 128.0, 100.0 / 128.0];
/// sdBrain.js SD_REALM_ORIGIN.
const REALM_ORIGIN: [f64; 3] = [25.6, 0.0, 25.6];
/// egBandArt.js EG_KIT_MAP[shaft].around[0]: the shaft's picture round a column.
const SHAFT_AROUND: f64 = 2.0;

/// EG_MOULD_BAND: the moulding picture's bands (v from the profile's top).
mod mb {
    pub const FILLET: [f64; 2] = [0.0, 0.0625];
    pub const ORNAMENT: [f64; 2] = [0.0625, 0.34375];
    pub const BAND: [f64; 2] = [0.34375, 0.4375];
    pub const COVE: [f64; 2] = [0.4375, 0.75];
    pub const CAPITAL: [f64; 2] = [0.0, 0.4375];
}

const UP: V3 = [0.0, 1.0, 0.0];
const DOWN: V3 = [0.0, -1.0, 0.0];

// ── the hall's data (the law's) ─────────────────────────────────────────────────────────────────────────────────

fn nan() -> f64 {
    f64::NAN
}

/// An alcove of the hall (spec.alcoves).
#[derive(Clone, Debug, Deserialize)]
pub struct Alcove {
    pub x: f64,
    #[serde(default)]
    pub y: Option<f64>,
    pub z: f64,
}

/// A fragment of the hall (spec.frags): only a chamber's is read.
#[derive(Clone, Debug, Deserialize)]
pub struct Frag {
    #[serde(default)]
    pub cls: String,
    #[serde(default = "nan")]
    pub x: f64,
    #[serde(default = "nan")]
    pub z0: f64,
    #[serde(default = "nan")]
    pub z1: f64,
}

/// The hall spec's numbers the ground reads.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct HallSpec {
    pub x0: f64,
    #[serde(default)]
    pub seed: Option<f64>,
    #[serde(default)]
    pub h: Option<f64>,
    #[serde(default)]
    pub law: Option<f64>,
    #[serde(default)]
    pub v: Option<f64>,
    #[serde(default)]
    pub alcoves: Vec<Alcove>,
    #[serde(default)]
    pub frags: Option<Vec<Frag>>,
}

impl HallSpec {
    fn seed(&self) -> f64 {
        self.seed.unwrap_or(0.0)
    }
    fn hh(&self) -> f64 {
        self.h.unwrap_or(0.0)
    }
}

/// A disc (a court, plate, bastion ...): its centre in the hall's frame, height, radius and role.
#[derive(Clone, Debug, Deserialize)]
pub struct Disc {
    pub x: f64,
    pub z: f64,
    #[serde(default)]
    pub y: Option<f64>,
    pub r: f64,
    #[serde(default)]
    pub role: String,
}

/// A deco of the hall (`wall`, `tiers`, `hall`, `arch`).
#[derive(Clone, Debug, Deserialize)]
pub struct Deco {
    pub t: String,
    #[serde(default = "nan")]
    pub x: f64,
    #[serde(default = "nan")]
    pub z: f64,
    #[serde(default)]
    pub y: Option<f64>,
    #[serde(default = "nan")]
    pub r: f64,
    #[serde(default = "nan")]
    pub h: f64,
    #[serde(default = "nan")]
    pub hw: f64,
    #[serde(default = "nan")]
    pub z0: f64,
    #[serde(default = "nan")]
    pub z1: f64,
    #[serde(default = "nan")]
    pub w: f64,
}

/// A passage (spec.caves): along z at x, its floor(s), height and half-width, its kit.
#[derive(Clone, Debug, Deserialize)]
pub struct Passage {
    pub x: f64,
    pub z0: f64,
    pub z1: f64,
    pub y: f64,
    #[serde(default, rename = "yB")]
    pub y_b: Option<f64>,
    pub height: f64,
    #[serde(rename = "halfW")]
    pub half_w: f64,
    #[serde(default)]
    pub kit: Option<String>,
    #[serde(default)]
    pub open: bool,
    #[serde(default)]
    pub tube: bool,
    #[serde(default, rename = "zA")]
    pub z_a: Option<f64>,
    #[serde(default, rename = "zB")]
    pub z_b: Option<f64>,
}

impl Passage {
    fn yb(&self) -> f64 {
        self.y_b.unwrap_or(self.y)
    }
    fn kit(&self) -> &str {
        self.kit.as_deref().unwrap_or("")
    }
}

/// A vignette's footprint and kind.
#[derive(Clone, Debug, Deserialize)]
pub struct Vignette {
    pub t: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

/// egHall.js EG_DOOR's posts: square `post`, `half_w` from the door's middle, `h` tall.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Door {
    pub post: f64,
    #[serde(rename = "halfW")]
    pub half_w: f64,
    pub h: f64,
}

/// egHall.js EG_DOOR.
pub const EG_DOOR: Door = Door { post: 0.5, half_w: 1.6, h: 4.2 };

/// A piece: the caller lays `build` into its kit (egHall.js wraps it as an occluder).
pub type Piece<'a> = dyn FnMut(&mut dyn FnMut(&mut MeshKit)) + 'a;

// ── the small helpers ────────────────────────────────────────────────────────────────────────────────────────────

/// ECMAScript ToInt32 of `Math.round(v)` (the hash's `Math.round(v) | 0`).
fn to_i32(v: f64) -> i32 {
    if !v.is_finite() {
        return 0;
    }
    (v.trunc().rem_euclid(4294967296.0) as u64 as u32) as i32
}

/// `Math.sign` (0 for 0).
fn sign(v: f64) -> f64 {
    if v > 0.0 {
        1.0
    } else if v < 0.0 {
        -1.0
    } else {
        v
    }
}

/// egGroundHash: a seeded hash of integers in [0, 1), the ground's one die.
pub fn eg_ground_hash(n: &[f64]) -> f64 {
    let mut h: i32 = 0x2545f491;
    for &v in n {
        h = (h ^ to_i32(round(v))).wrapping_mul(0x85ebca6bu32 as i32);
        h ^= ((h as u32) >> 13) as i32;
        h = h.wrapping_mul(0xc2b2ae35u32 as i32);
        h ^= ((h as u32) >> 16) as i32;
    }
    (h as u32) as f64 / 4294967296.0
}

/// sdBrain.js realmToDungeon.
pub(crate) fn realm_to_dungeon(x: f64, y: f64, z: f64) -> V3 {
    [REALM_ORIGIN[0] + x, REALM_ORIGIN[1] + y, REALM_ORIGIN[2] + z]
}

/// Hall `spec`'s frame point in the dungeon's.
fn dg(spec: &HallSpec, x: f64, y: f64, z: f64) -> V3 {
    realm_to_dungeon(spec.x0 + x, y, z)
}

fn polar(r: f64, a: f64) -> [f64; 2] {
    [cos(a) * r, sin(a) * r]
}

fn mix(a: V3, b: V3, s: f64, k: f64) -> V3 {
    [a[0] * s + b[0] * k, a[1] * s + b[1] * k, a[2] * s + b[2] * k]
}

fn neg(v: V3) -> V3 {
    [-v[0], -v[1], -v[2]]
}

/// The band's arch and sigil (egKit.js EG_KIT_STYLE's `arch` and `sigil`).
fn style_arch(band: i32) -> &'static str {
    ["round", "pointed", "lancet", "squat"][band.clamp(0, 3) as usize]
}
fn style_sigil(band: i32) -> &'static str {
    ["star", "gem", "crescent", "dagon"][band.clamp(0, 3) as usize]
}

fn js_max(v: &[f64]) -> f64 {
    v.iter().fold(f64::NEG_INFINITY, |m, &x| if x.is_nan() || m.is_nan() { f64::NAN } else { m.max(x) })
}
fn js_min(v: &[f64]) -> f64 {
    v.iter().fold(f64::INFINITY, |m, &x| if x.is_nan() || m.is_nan() { f64::NAN } else { m.min(x) })
}

// ── THE FLOORS ───────────────────────────────────────────────────────────────────────────────────────────────────

/// EG_FLOOR_LOOK.
mod look {
    pub const BORDER_IN: f64 = 1.0;
    pub const BORDER_BAND: f64 = 0.5;
    pub const FRAME_FILLET: f64 = 0.12;
    pub const FRAME_BAND: f64 = 0.45;
    pub const MOSAIC_K: f64 = 0.32;
    pub const MOSAIC_MAX: f64 = 7.0;
    pub const MOSAIC_MIN: f64 = 3.0;
    pub const RIM: usize = 48;
    pub const PLATE: f64 = 3.5;
    pub const MIN_BORDER: f64 = 4.4;
    pub const C_RAYS: usize = 16;
    pub const C_NORTH: f64 = 2.9;
    pub const C_CARDINAL: f64 = 2.0;
    pub const C_DIAGONAL: f64 = 1.25;
    pub const C_VALLEY: f64 = 0.4;
    pub const C_BOSS: f64 = 0.16;
    pub const C_OUT: f64 = 3.05;
}

/// The radius along the ray at `a` where it meets the line through p and q.
fn ray_hit(a: f64, p: [f64; 2], q: [f64; 2]) -> f64 {
    let (ux, uz) = (cos(a), sin(a));
    let (ex, ez) = (q[0] - p[0], q[1] - p[1]);
    let den = ux * ez - uz * ex;
    if den.abs() < 1e-12 {
        hypot(&[p[0], p[1]])
    } else {
        (p[0] * ez - p[1] * ex) / den
    }
}

/// Where the ray at `a` stands among `m` evenly spaced points from `a0`: the point before it and the fraction on.
fn sector_of(a: f64, m: usize, a0: f64) -> (usize, f64) {
    let mf = m as f64;
    let mut s = ((a - a0) / (TAU / mf)) % mf;
    if s < 0.0 {
        s += mf;
    }
    let k = (s + 1e-9).floor();
    ((k as usize) % m, (s - k).max(0.0))
}

/// A star's outline along the ray at `a` and which half of a point the ray is in.
fn star_at(a: f64, m: usize, a0: f64, tip: &dyn Fn(usize) -> f64, rv: f64) -> (f64, i32) {
    let (k, frac) = sector_of(a, m, a0);
    let step = TAU / m as f64;
    let tk = a0 + k as f64 * step;
    let r = if frac < 0.5 {
        ray_hit(a, polar(tip(k), tk), polar(rv, tk + step / 2.0))
    } else {
        ray_hit(a, polar(rv, tk + step / 2.0), polar(tip((k + 1) % m), tk + step))
    };
    (r, if frac < 0.5 { 1 } else { 0 })
}

/// EG_GROUND_SIGILS: sigil `name`'s breakpoints out from the centre for the ray at `a` (and the point's half).
fn sigil_at(name: &str, ri: f64, a: f64) -> (Vec<f64>, i32) {
    match name {
        "gem" => {
            let g = |k: usize| polar(ri, PI / 2.0 + (k as f64 * TAU) / 8.0);
            let t = |k: usize| polar(0.48 * ri, PI / 2.0 + (k as f64 * TAU) / 8.0);
            let m = |k: usize| {
                let (a, b) = (g(k), g(k + 1));
                [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
            };
            let (k, frac) = sector_of(a, 8, PI / 2.0);
            let table = ray_hit(a, t(k), t(k + 1));
            let girdle = ray_hit(a, g(k), g(k + 1));
            let line = if frac < 0.5 { ray_hit(a, t(k), m(k)) } else { ray_hit(a, t(k + 1), m(k)) };
            (vec![0.0, table, js_min(&[girdle, js_max(&[table, line])]), girdle, ri], 0)
        }
        "crescent" => {
            let rc = 0.88 * ri;
            let off = 0.22 * rc;
            let rb = 0.86 * rc;
            let ub = sin(a) * off;
            let t2 = ub + (ub * ub - off * off + rb * rb).sqrt();
            (vec![0.0, js_min(&[t2, rc]), rc, rc + 0.1, ri], 0)
        }
        "dagon" => {
            let (r, half) = star_at(a, 6, PI / 2.0, &|k| (if k % 2 == 1 { 0.6 } else { 1.0 }) * ri, 0.3 * ri);
            (vec![0.0, 0.12 * ri, js_max(&[0.12 * ri, r]), ri], half)
        }
        _ => {
            let (r, half) = star_at(a, 8, PI / 2.0, &|k| (if k % 2 == 1 { 0.7 } else { 1.0 }) * ri, 0.36 * ri);
            (vec![0.0, 0.14 * ri, js_max(&[0.14 * ri, r]), ri], half)
        }
    }
}

/// EG_GROUND_SIGILS: each ring's record (R::ARENA the court's own ground).
fn sigil_rec(name: &str, half: i32) -> Vec<i64> {
    let (inlay, arena) = (R::INLAY as i64, R::ARENA as i64);
    match name {
        "gem" => vec![inlay, INLAY_METAL, inlay, arena],
        "crescent" => vec![arena, inlay, INLAY_METAL, arena],
        "dagon" => vec![inlay, if half != 0 { INLAY_METAL } else { inlay }, arena],
        _ => vec![INLAY_METAL, inlay, arena],
    }
}

/// The arrival plate's compass.
fn compass_at(a: f64) -> (Vec<f64>, i32) {
    use look::*;
    let tip = |k: usize| {
        if k == 0 {
            C_NORTH
        } else if k % 2 == 1 {
            C_DIAGONAL
        } else {
            C_CARDINAL
        }
    };
    let (r, half) = star_at(a, 8, PI / 2.0, &tip, C_VALLEY);
    (vec![0.0, C_BOSS, js_max(&[C_BOSS, r])], half)
}

/// One triangle wound up (+y).
#[allow(clippy::too_many_arguments)]
fn up_tri(f: &mut MeshKit, rec: u32, a: V3, b: V3, c: V3, ua: Uv, ub: Uv, uc: Uv) {
    let ny = (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]);
    if ny >= 0.0 {
        f.tri(rec, a, b, c, Out::Any, [ua, ub, uc]);
    } else {
        f.tri(rec, a, c, b, Out::Any, [ua, uc, ub]);
    }
}

#[derive(Clone)]
struct Ray {
    a: f64,
    b: Vec<f64>,
    half: i32,
}

#[derive(Clone, Copy)]
struct RingV {
    rp: Option<[f64; 2]>,
    xz: [f64; 2],
}

/// An angle brought round to `from` or past it.
fn angle_in(a: f64, from: f64) -> f64 {
    if a < from - 1e-9 {
        a + ((from - 1e-9 - a) / TAU).ceil() * TAU
    } else {
        a
    }
}

type UvOf<'a> = dyn Fn(i64, f64, f64, usize) -> Uv + 'a;

/// A convex polygon laid as a fan about its middle, wound up.
fn fan(f: &mut MeshKit, rec: u32, ring: &[RingV], uv_at: &dyn Fn(&RingV) -> Uv, d: &dyn Fn(&RingV) -> V3) {
    if ring.len() == 3 {
        up_tri(f, rec, d(&ring[0]), d(&ring[1]), d(&ring[2]), uv_at(&ring[0]), uv_at(&ring[1]), uv_at(&ring[2]));
        return;
    }
    let n = ring.len() as f64;
    let c = RingV {
        rp: None,
        xz: [ring.iter().fold(0.0, |s, v| s + v.xz[0]) / n, ring.iter().fold(0.0, |s, v| s + v.xz[1]) / n],
    };
    let (uc, pc) = (uv_at(&c), d(&c));
    for i in 0..ring.len() {
        let (a, b) = (&ring[i], &ring[(i + 1) % ring.len()]);
        up_tri(f, rec, pc, d(a), d(b), uc, uv_at(a), uv_at(b));
    }
}

fn is_inlay(r: i64) -> bool {
    r == R::INLAY as i64 || r == INLAY_METAL
}

/// polarFloor: a floor's top cut into regions between rays, every cell sharing its corners.
#[allow(clippy::too_many_arguments)]
fn polar_floor(
    f: &mut MeshKit,
    cx: f64,
    cz: f64,
    y: f64,
    rays: &[Ray],
    rec_of: &dyn Fn(usize, usize) -> i64,
    uv_of: &UvOf,
    figure: &dyn Fn(usize) -> bool,
) {
    let n = rays.len() - 1;
    let m = rays[0].b.len() - 1;
    let full = (rays[n].a - rays[0].a - TAU).abs() < 1e-9;
    let same = |p: [f64; 2], q: [f64; 2]| {
        (p[0] < 1e-7 && q[0] < 1e-7) || ((p[0] - q[0]).abs() < 1e-7 && (p[1] - q[1]).abs() < 1e-9)
    };
    let recs: Vec<Vec<i64>> = (0..n).map(|i| (0..m).map(|j| rec_of(i, j)).collect()).collect();
    let inlay_at = |i: i64, j: i64| -> bool {
        if j < 0 || j >= m as i64 || !figure(j as usize) {
            return false;
        }
        let ii = if full { (i + n as i64) % n as i64 } else { i };
        ii >= 0 && ii < n as i64 && is_inlay(recs[ii as usize][j as usize])
    };
    let at = |p: [f64; 2]| [cx + cos(p[1]) * p[0], cz + sin(p[1]) * p[0]];
    let crossings = |p: [f64; 2], q: [f64; 2]| -> Vec<[f64; 2]> {
        let (a, b) = if p[0] < q[0] || (p[0] == q[0] && p[1] <= q[1]) { (p, q) } else { (q, p) };
        let (aa, bb) = (at(a), at(b));
        let z0 = aa[1].min(bb[1]);
        let z1 = aa[1].max(bb[1]);
        let mut out = Vec::new();
        let mut k = (z0 / INLAY_LINE).floor() + 1.0;
        while k * INLAY_LINE < z1 - 1e-9 {
            let zk = k * INLAY_LINE;
            let t = (zk - aa[1]) / (bb[1] - aa[1]);
            if zk > z0 + 1e-9 {
                out.push([aa[0] + (bb[0] - aa[0]) * t, zk]);
            }
            k += 1.0;
        }
        let ap = at(p);
        let along = |pp: &[f64; 2]| hypot(&[pp[0] - ap[0], pp[1] - ap[1]]);
        out.sort_by(|u, v| (along(u) - along(v)).partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal));
        out
    };
    for i in 0..n {
        let (ra, rb) = (&rays[i], &rays[i + 1]);
        for (j, &rec) in recs[i].iter().enumerate() {
            if rec < 0 {
                continue;
            }
            let corners = [[ra.b[j], ra.a], [ra.b[j + 1], ra.a], [rb.b[j + 1], rb.a], [rb.b[j], rb.a]];
            let (ii, jj) = (i as i64, j as i64);
            let nb = [inlay_at(ii - 1, jj), inlay_at(ii, jj + 1), inlay_at(ii + 1, jj), inlay_at(ii, jj - 1)];
            let mine = is_inlay(rec) && figure(j);
            let ringed = is_inlay(rec) && !figure(j);
            let mut ring: Vec<RingV> = Vec::new();
            for e in 0..4 {
                let (p, q) = (corners[e], corners[(e + 1) % 4]);
                let fresh = match ring.last() {
                    Some(RingV { rp: Some(lp), .. }) => !same(*lp, p),
                    _ => true,
                };
                if fresh {
                    ring.push(RingV { rp: Some(p), xz: at(p) });
                }
                if (mine || nb[e]) && !same(p, q) {
                    for c in crossings(p, q) {
                        ring.push(RingV { rp: None, xz: c });
                    }
                }
            }
            if ring.len() > 1 {
                if let (Some(f0), Some(fl)) = (ring[0].rp, ring[ring.len() - 1].rp) {
                    if same(f0, fl) {
                        ring.pop();
                    }
                }
            }
            if ring.len() < 3 {
                continue;
            }
            let plain = ring.iter().all(|v| v.rp.is_some());
            let real = if rec == INLAY_METAL { R::INLAY } else { rec as u32 };
            let zone = if rec == INLAY_METAL { 0.5 } else { 0.0 };
            let r0 = ra.b[j].min(rb.b[j]);
            let am = (ra.a + rb.a) / 2.0;
            let (bj, bj1, a_a) = (ra.b[j], ra.b[j + 1], ra.a);
            let uv_at = |v: &RingV, slab: f64| -> Uv {
                if mine {
                    [v.xz[0] * S, zone + (v.xz[1] - slab) / (2.0 * INLAY_LINE)]
                } else if ringed {
                    match v.rp {
                        Some(rp) => [rp[1] * ((bj + bj1) / 2.0) * S, zone + (rp[0] - r0).max(0.0) / (2.0 * INLAY_LINE)],
                        None => [am * r0 * S, zone],
                    }
                } else {
                    match v.rp {
                        Some(rp) => uv_of(rec, rp[0], rp[1], j),
                        None => uv_of(
                            rec,
                            hypot(&[v.xz[0] - cx, v.xz[1] - cz]),
                            angle_in(atan2(v.xz[1] - cz, v.xz[0] - cx), a_a),
                            j,
                        ),
                    }
                }
            };
            let d = |v: &RingV| realm_to_dungeon(v.xz[0], y, v.xz[1]);
            if !mine {
                if plain {
                    let u: Vec<Uv> = ring.iter().map(|v| uv_at(v, 0.0)).collect();
                    up_tri(f, real, d(&ring[0]), d(&ring[1]), d(&ring[2]), u[0], u[1], u[2]);
                    if ring.len() == 4 {
                        up_tri(f, real, d(&ring[0]), d(&ring[2]), d(&ring[3]), u[0], u[2], u[3]);
                    }
                } else {
                    fan(f, real, &ring, &|v| uv_at(v, 0.0), &d);
                }
                continue;
            }
            // an inlay cell: cut into its 2 m slabs
            let zs: Vec<f64> = ring.iter().map(|v| v.xz[1]).collect();
            let k0 = (js_min(&zs) / INLAY_LINE + 1e-9).floor();
            let k1 = (js_max(&zs) / INLAY_LINE - 1e-9).ceil();
            let mut k = k0;
            while k < (k0 + 1.0).max(k1) {
                let lo = k * INLAY_LINE;
                let hi = lo + INLAY_LINE;
                let piece: Vec<RingV> =
                    ring.iter().filter(|v| v.xz[1] >= lo - 1e-9 && v.xz[1] <= hi + 1e-9).copied().collect();
                if piece.len() >= 3 {
                    fan(f, real, &piece, &|v| uv_at(v, lo), &d);
                }
                k += 1.0;
            }
        }
    }
}

/// ringUp: a ring from `n` rays at r0 out to n x `k` at r1, each inner side fanned to the k outer sides over it.
#[allow(clippy::too_many_arguments)]
fn ring_up(f: &mut MeshKit, cx: f64, cz: f64, y: f64, n: usize, k: usize, r0: f64, r1: f64, rec: u32, uv_of: &UvOf) {
    let at = |r: f64, i: usize, m: usize| {
        let a = (i as f64 / m as f64) * TAU;
        (realm_to_dungeon(cx + cos(a) * r, y, cz + sin(a) * r), uv_of(rec as i64, r, a, 0))
    };
    for i in 0..n {
        let (i0, i1) = (at(r0, i, n), at(r0, i + 1, n));
        let mid = k / 2;
        for j in 0..k {
            let o0 = at(r1, i * k + j, n * k);
            let o1 = at(r1, i * k + j + 1, n * k);
            let c = if j < mid {
                Some(i0)
            } else if j > mid {
                Some(i1)
            } else {
                None
            };
            match c {
                Some(c) => up_tri(f, rec, c.0, o0.0, o1.0, c.1, o0.1, o1.1),
                None => {
                    up_tri(f, rec, i0.0, o0.0, o1.0, i0.1, o0.1, o1.1);
                    up_tri(f, rec, i0.0, o1.0, i1.0, i0.1, o1.1, i1.1);
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Plan,
    Ring,
}

type Rings = Vec<(f64, f64, Mode, i64)>;

/// egDiscFloor: disc `d` of hall `spec`, its top cut into regions in its own plane; `rec` its ground, `band` the band
/// whose sigil a court wears.
pub fn eg_disc_floor(f: &mut MeshKit, spec: &HallSpec, d: &Disc, rec: u32, band: i32) {
    use look::*;
    let cx = spec.x0 + d.x;
    let cz = d.z;
    let y = d.y.unwrap_or(0.0);
    let r = d.r;
    let reci = rec as i64;
    let plan = move |rr: f64, a: f64| -> Uv { [(cx + cos(a) * rr) * S, (cz + sin(a) * rr) * S] };
    let uv_rings = |rings: Rings| {
        move |_rc: i64, rr: f64, a: f64, j: usize| -> Uv {
            let (r0, r1, mode) = rings.get(j).map(|q| (q.0, q.1, q.2)).unwrap_or((0.0, r, Mode::Plan));
            if mode == Mode::Ring {
                let um = ((r0 + r1) / 2.0) * S;
                return [a * um, (rr - r0) / (r1 - r0).max(1e-6)];
            }
            plan(rr, a)
        }
    };
    let rays = |n: usize, fun: &dyn Fn(f64) -> (Vec<f64>, i32)| -> Vec<Ray> {
        (0..=n)
            .map(|i| {
                let a = (i as f64 / n as f64) * TAU;
                let (b, half) = fun(a);
                Ray { a, b, half }
            })
            .collect()
    };
    let border_at = r - BORDER_IN - BORDER_BAND;
    let border = (border_at, r - BORDER_IN, Mode::Plan, R::INLAY as i64);
    if d.role == "court" {
        let sigil = style_sigil(band);
        let ri = MOSAIC_MIN.max(MOSAIC_MAX.min(MOSAIC_K * r));
        let frame = [
            (ri, ri + FRAME_FILLET, Mode::Plan, INLAY_METAL),
            (ri + FRAME_FILLET, ri + FRAME_FILLET + FRAME_BAND, Mode::Plan, R::INLAY as i64),
            (ri + FRAME_FILLET + FRAME_BAND, ri + 2.0 * FRAME_FILLET + FRAME_BAND, Mode::Plan, INLAY_METAL),
        ];
        let ro = frame[2].1;
        let span = border_at - ro;
        let n_plates = 1f64.max(round(span / PLATE));
        let w = span / n_plates;
        let mut outer: Rings = frame.to_vec();
        for k in 0..n_plates as usize {
            let kf = k as f64;
            outer.push((ro + kf * w, ro + (kf + 1.0) * w, Mode::Ring, reci));
        }
        outer.push(border);
        outer.push((r - BORDER_IN, r, Mode::Ring, reci));
        let all = rays(RIM, &|a| {
            let (mut b, half) = sigil_at(sigil, ri, a);
            b.extend(outer.iter().map(|q| q.1));
            (b, half)
        });
        let n_sig = all[0].b.len() - 1 - outer.len();
        let mut rings: Rings = (0..n_sig).map(|_| (0.0, ri, Mode::Plan, -1)).collect();
        rings.extend(outer.iter().copied());
        let uv = uv_rings(rings);
        polar_floor(
            f,
            cx,
            cz,
            y,
            &all,
            &|i, j| {
                if j < n_sig {
                    let rr = sigil_rec(sigil, all[i].half)[j];
                    return if rr == R::ARENA as i64 { reci } else { rr };
                }
                outer[j - n_sig].3
            },
            &uv,
            &|j| j < n_sig,
        );
        return;
    }
    let plate = matches!(d.role.as_str(), "arrive" | "end" | "bastion" | "balcony");
    if !plate || r < MIN_BORDER {
        let uv = uv_rings(vec![(0.0, r, Mode::Plan, -1)]);
        polar_floor(f, cx, cz, y, &rays(RIM, &|_| (vec![0.0, r], 0)), &|_, _| reci, &uv, &|_| true);
        return;
    }
    if d.role == "arrive" {
        let (g0, g1) = (r - 1.4, r - 1.2);
        let b1 = g1 + 0.35;
        let inner = rays(C_RAYS, &|a| {
            let (mut b, half) = compass_at(a);
            b.push(C_OUT);
            (b, half)
        });
        let plan_uv = |_rc: i64, rr: f64, a: f64, _j: usize| plan(rr, a);
        polar_floor(
            f,
            cx,
            cz,
            y,
            &inner,
            &|i, j| {
                if j == 0 {
                    INLAY_METAL
                } else if j == 1 {
                    if inner[i].half != 0 {
                        INLAY_METAL
                    } else {
                        R::INLAY as i64
                    }
                } else {
                    reci
                }
            },
            &plan_uv,
            &|_| true,
        );
        ring_up(f, cx, cz, y, C_RAYS, RIM / C_RAYS, C_OUT, g0, rec, &plan_uv);
        let rings: Rings = vec![
            (g0, g1, Mode::Ring, R::EDGE as i64),
            (g1, b1, Mode::Plan, R::INLAY as i64),
            (b1, r, Mode::Plan, reci),
        ];
        let bs: Vec<f64> = std::iter::once(g0).chain(rings.iter().map(|q| q.1)).collect();
        let recs: Vec<i64> = rings.iter().map(|q| q.3).collect();
        let uv = uv_rings(rings);
        polar_floor(f, cx, cz, y, &rays(RIM, &|_| (bs.clone(), 0)), &|_, j| recs[j], &uv, &|_| false);
        return;
    }
    let rings: Rings = vec![(0.0, border_at, Mode::Plan, reci), border, (r - BORDER_IN, r, Mode::Plan, reci)];
    let bs: Vec<f64> = std::iter::once(0.0).chain(rings.iter().map(|q| q.1)).collect();
    let recs: Vec<i64> = rings.iter().map(|q| q.3).collect();
    let uv = uv_rings(rings);
    polar_floor(f, cx, cz, y, &rays(RIM, &|_| (bs.clone(), 0)), &|_, j| recs[j], &uv, &|_| false);
}

// ── ARCHES ──────────────────────────────────────────────────────────────────────────────────────────────────────

/// egArchCurve: `m + 1` points [x, y] from the left springing over the crown to the right, `off` out from the intrados.
pub fn eg_arch_curve(style: &str, hw: f64, off: f64, m: usize) -> Vec<[f64; 2]> {
    let mut out: Vec<[f64; 2]> = Vec::with_capacity(m + 1);
    let mf = m as f64;
    if style == "pointed" || style == "lancet" {
        let rr = (if style == "lancet" { 3.0 } else { 2.0 }) * hw;
        let c = rr - hw;
        let ro = rr + off;
        let crown = (ro * ro - c * c).max(0.0).sqrt();
        let a1 = atan2(crown, -c);
        for k in 0..=m / 2 {
            let a = PI + (a1 - PI) * (k as f64 / (mf / 2.0));
            out.push([if k == m / 2 { 0.0 } else { c + cos(a) * ro }, sin(a) * ro]);
        }
        for k in (0..m / 2).rev() {
            out.push([-out[k][0], out[k][1]]);
        }
    } else if style == "squat" {
        let c = 0.8864 * hw;
        let ro = hypot(&[hw, c]) + off;
        let al = atan2(c, -(ro * ro - c * c).max(0.0).sqrt());
        for k in 0..=m {
            let a = al + (PI - 2.0 * al) * (k as f64 / mf);
            out.push([cos(a) * ro, -c + sin(a) * ro]);
        }
    } else {
        let ro = hw + off;
        for k in 0..=m {
            let a = PI * (1.0 - k as f64 / mf);
            out.push([cos(a) * ro, sin(a) * ro]);
        }
    }
    out
}

/// egGroundArchRise: an arch's crown over its springing.
pub fn eg_ground_arch_rise(style: &str, hw: f64) -> f64 {
    js_max(&eg_arch_curve(style, hw, 0.0, 8).iter().map(|p| p[1]).collect::<Vec<_>>())
}

// ── A WALL'S FRAME ──────────────────────────────────────────────────────────────────────────────────────────────

/// egWallFrame: a wall's plane through (ax, az)-(bx, bz) in the hall's frame, the walk on the side (nx, nz) points to;
/// `at(d, y, t)` the dungeon point `t` along it, `d` out from the plane. `mitre` stretches it (egGround.js mitred).
#[derive(Clone, Copy)]
pub struct Frame {
    x0: f64,
    ax: f64,
    az: f64,
    ux: f64,
    uz: f64,
    nx: f64,
    nz: f64,
    l: f64,
    mitre: Option<(f64, f64, f64)>,
    pub inn: V3,
    pub out: V3,
    pub along: V3,
    pub back: V3,
}

impl Frame {
    #[allow(clippy::too_many_arguments)]
    pub fn new(spec: &HallSpec, ax: f64, az: f64, bx: f64, bz: f64, nx: f64, nz: f64) -> Self {
        let l = match hypot(&[bx - ax, bz - az]) {
            0.0 => 1.0,
            v if v.is_nan() => 1.0,
            v => v,
        };
        let (ux, uz) = ((bx - ax) / l, (bz - az) / l);
        Frame {
            x0: spec.x0,
            ax,
            az,
            ux,
            uz,
            nx,
            nz,
            l,
            mitre: None,
            inn: [nx, 0.0, nz],
            out: [-nx, 0.0, -nz],
            along: [ux, 0.0, uz],
            back: [-ux, 0.0, -uz],
        }
    }

    /// mitred: stretched as it goes out so its ends lie on the ring's radii.
    fn mitred(self, half: f64, ma: f64, mb: f64) -> Self {
        Frame { mitre: Some((libm::tan(half), ma, mb)), ..self }
    }

    pub fn at(&self, d: f64, y: f64, t: f64) -> V3 {
        let t = match self.mitre {
            Some((k, ma, mb)) => t + d * k * ((t / self.l) * mb - (1.0 - t / self.l) * ma),
            None => t,
        };
        realm_to_dungeon(self.x0 + (self.ax + self.ux * t - self.nx * d), y, self.az + self.uz * t - self.nz * d)
    }
}

type C4 = [[f64; 3]; 4];

/// A quad of frame `w`'s corners ([d, y, t] each).
fn fq(kit: &mut MeshKit, w: &Frame, rec: u32, c: C4, out: V3, uv: [Uv; 4]) {
    kit.quad(
        rec,
        w.at(c[0][0], c[0][1], c[0][2]),
        w.at(c[1][0], c[1][1], c[1][2]),
        w.at(c[2][0], c[2][1], c[2][2]),
        w.at(c[3][0], c[3][1], c[3][2]),
        Out::Dir(out),
        uv,
    );
}

fn uv_ty(c: &C4) -> [Uv; 4] {
    c.map(|p| [p[2] * S, p[1] * S])
}
fn uv_dy(c: &C4) -> [Uv; 4] {
    c.map(|p| [p[0] * S, p[1] * S])
}
fn uv_td(c: &C4) -> [Uv; 4] {
    c.map(|p| [p[2] * S, p[0] * S])
}

/// An upright face of the moulding at depth d, t0..t1 by y0..y1, its v down band `b` from its top.
#[allow(clippy::too_many_arguments)]
fn mould_ty(kit: &mut MeshKit, w: &Frame, d: f64, t0: f64, y0: f64, t1: f64, y1: f64, out: V3, b: [f64; 2]) {
    if t1 - t0 > 1e-6 && y1 - y0 > 1e-6 {
        let c = [[d, y0, t0], [d, y0, t1], [d, y1, t1], [d, y1, t0]];
        fq(kit, w, R::MOULDING, c, out, [[t0 * S, b[1]], [t1 * S, b[1]], [t1 * S, b[0]], [t0 * S, b[0]]]);
    }
}

/// A level face of the moulding at y, d0..d1 by t0..t1, its v across band `b`.
#[allow(clippy::too_many_arguments)]
fn mould_dt(kit: &mut MeshKit, w: &Frame, y: f64, d0: f64, t0: f64, d1: f64, t1: f64, out: V3, b: [f64; 2]) {
    if t1 - t0 > 1e-6 && (d1 - d0).abs() > 1e-6 {
        let c = [[d0, y, t0], [d0, y, t1], [d1, y, t1], [d1, y, t0]];
        fq(kit, w, R::MOULDING, c, out, [[t0 * S, b[0]], [t1 * S, b[0]], [t1 * S, b[1]], [t0 * S, b[1]]]);
    }
}

/// An end face of the moulding at t, d0..d1 by y0..y1, its v down band `b`.
#[allow(clippy::too_many_arguments)]
fn mould_dy(kit: &mut MeshKit, w: &Frame, t: f64, d0: f64, y0: f64, d1: f64, y1: f64, out: V3, b: [f64; 2]) {
    if (d1 - d0).abs() > 1e-6 && y1 - y0 > 1e-6 {
        let c = [[d0, y0, t], [d1, y0, t], [d1, y1, t], [d0, y1, t]];
        fq(kit, w, R::MOULDING, c, out, [[d0 * S, b[1]], [d1 * S, b[1]], [d1 * S, b[0]], [d0 * S, b[0]]]);
    }
}

#[allow(clippy::too_many_arguments)]
fn rect_ty(kit: &mut MeshKit, w: &Frame, rec: u32, d: f64, t0: f64, y0: f64, t1: f64, y1: f64, out: V3) {
    if t1 - t0 > 1e-6 && y1 - y0 > 1e-6 {
        let c = [[d, y0, t0], [d, y0, t1], [d, y1, t1], [d, y1, t0]];
        fq(kit, w, rec, c, out, uv_ty(&c));
    }
}

#[allow(clippy::too_many_arguments)]
fn rect_dt(kit: &mut MeshKit, w: &Frame, rec: u32, y: f64, d0: f64, t0: f64, d1: f64, t1: f64, out: V3) {
    if t1 - t0 > 1e-6 && (d1 - d0).abs() > 1e-6 {
        let c = [[d0, y, t0], [d0, y, t1], [d1, y, t1], [d1, y, t0]];
        fq(kit, w, rec, c, out, uv_td(&c));
    }
}

#[allow(clippy::too_many_arguments)]
fn rect_dy(kit: &mut MeshKit, w: &Frame, rec: u32, t: f64, d0: f64, y0: f64, d1: f64, y1: f64, out: V3) {
    if (d1 - d0).abs() > 1e-6 && y1 - y0 > 1e-6 {
        let c = [[d0, y0, t], [d1, y0, t], [d1, y1, t], [d0, y1, t]];
        fq(kit, w, rec, c, out, uv_dy(&c));
    }
}

/// A box of frame w: d0..d1, y0..y1, t0..t1, the faces named.
#[allow(clippy::too_many_arguments)]
fn wbox(kit: &mut MeshKit, w: &Frame, rec: u32, d0: f64, d1: f64, y0: f64, y1: f64, t0: f64, t1: f64, faces: &[&str]) {
    for &k in faces {
        match k {
            "in" => rect_ty(kit, w, rec, d0, t0, y0, t1, y1, w.inn),
            "out" => rect_ty(kit, w, rec, d1, t0, y0, t1, y1, w.out),
            "top" => rect_dt(kit, w, rec, y1, d0, t0, d1, t1, UP),
            "bottom" => rect_dt(kit, w, rec, y0, d0, t0, d1, t1, DOWN),
            "back" => rect_dy(kit, w, rec, t0, d0, y0, d1, y1, w.back),
            "along" => rect_dy(kit, w, rec, t1, d0, y0, d1, y1, w.along),
            _ => {}
        }
    }
}

/// An arched opening: its middle, half-width, sill, springing and curve.
#[derive(Clone)]
struct Hole {
    tc: f64,
    hw: f64,
    sill: f64,
    spring: f64,
    curve: Vec<[f64; 2]>,
}

/// holedFace: a face at depth d over t0..t1, y0..y1, cut by `hole`.
#[allow(clippy::too_many_arguments)]
fn holed_face(
    kit: &mut MeshKit,
    w: &Frame,
    rec: u32,
    d: f64,
    t0: f64,
    t1: f64,
    y0: f64,
    y1: f64,
    out: V3,
    hole: Option<&Hole>,
) {
    let Some(h) = hole else {
        rect_ty(kit, w, rec, d, t0, y0, t1, y1, out);
        return;
    };
    let (hl, hr) = (h.tc - h.hw, h.tc + h.hw);
    for (a, b) in [(t0, hl), (hl, hr), (hr, t1)] {
        rect_ty(kit, w, rec, d, a, y0, b, y0.max(h.sill), out);
    }
    for (a, b) in [(t0, hl), (hr, t1)] {
        rect_ty(kit, w, rec, d, a, y0.max(h.sill), b, h.spring, out);
        rect_ty(kit, w, rec, d, a, h.spring, b, y1, out);
    }
    for i in 0..h.curve.len().saturating_sub(1) {
        let (p, q) = (h.curve[i], h.curve[i + 1]);
        let c = [
            [d, h.spring + p[1], h.tc + p[0]],
            [d, h.spring + q[1], h.tc + q[0]],
            [d, y1, h.tc + q[0]],
            [d, y1, h.tc + p[0]],
        ];
        if y1 - h.spring - p[1].max(q[1]) > -1e-6 {
            fq(kit, w, rec, c, out, uv_ty(&c));
        }
    }
}

/// reveal: the opening's jambs, sill and soffit through frame w from depth d0 to d1, each facing in.
#[allow(clippy::too_many_arguments)]
fn reveal(kit: &mut MeshKit, w: &Frame, rec: u32, d0: f64, d1: f64, h: &Hole, with_sill: bool) {
    rect_dy(kit, w, rec, h.tc - h.hw, d0, h.sill, d1, h.spring, w.along);
    rect_dy(kit, w, rec, h.tc + h.hw, d0, h.sill, d1, h.spring, w.back);
    if with_sill {
        rect_dt(kit, w, rec, h.sill, d0, h.tc - h.hw, d1, h.tc + h.hw, UP);
    }
    let mut s = 0.0;
    for i in 0..h.curve.len().saturating_sub(1) {
        let (p, q) = (h.curve[i], h.curve[i + 1]);
        let len = hypot(&[q[0] - p[0], q[1] - p[1]]);
        let n = [q[1] - p[1], -(q[0] - p[0])];
        let c = [
            [d0, h.spring + p[1], h.tc + p[0]],
            [d0, h.spring + q[1], h.tc + q[0]],
            [d1, h.spring + q[1], h.tc + q[0]],
            [d1, h.spring + p[1], h.tc + p[0]],
        ];
        fq(
            kit,
            w,
            rec,
            c,
            mix(w.along, UP, n[0], n[1]),
            [[s * S, d0 * S], [(s + len) * S, d0 * S], [(s + len) * S, d1 * S], [s * S, d1 * S]],
        );
        s += len;
    }
}

/// voussoirRing: an arch's ring in voussoirs between the curves at off0 and off1, its face at d, its back to dBack.
#[allow(clippy::too_many_arguments)]
fn voussoir_ring(
    kit: &mut MeshKit,
    w: &Frame,
    d: f64,
    d_back: f64,
    tc: f64,
    hw: f64,
    spring: f64,
    style: &str,
    off0: f64,
    off1: f64,
    m: usize,
    out: V3,
    soffit: bool,
) {
    let a = eg_arch_curve(style, hw, off0, m);
    let b = eg_arch_curve(style, hw, off1, m);
    let mut s = 0.0;
    let db = (d_back - d).abs();
    for i in 0..m {
        let len = hypot(&[b[i + 1][0] - b[i][0], b[i + 1][1] - b[i][1]]);
        let c = [
            [d, spring + a[i][1], tc + a[i][0]],
            [d, spring + a[i + 1][1], tc + a[i + 1][0]],
            [d, spring + b[i + 1][1], tc + b[i + 1][0]],
            [d, spring + b[i][1], tc + b[i][0]],
        ];
        fq(
            kit,
            w,
            R::VOUSSOIR,
            c,
            out,
            [[s * S, 0.0], [(s + len) * S, 0.0], [(s + len) * S, (off1 - off0) * S], [s * S, (off1 - off0) * S]],
        );
        let nb = [b[i + 1][1] - b[i][1], -(b[i + 1][0] - b[i][0])];
        let cb = [
            [d, spring + b[i][1], tc + b[i][0]],
            [d, spring + b[i + 1][1], tc + b[i + 1][0]],
            [d_back, spring + b[i + 1][1], tc + b[i + 1][0]],
            [d_back, spring + b[i][1], tc + b[i][0]],
        ];
        let uvb = [[s * S, 0.0], [(s + len) * S, 0.0], [(s + len) * S, db * S], [s * S, db * S]];
        if db > 1e-6 {
            fq(kit, w, R::VOUSSOIR, cb, mix(w.along, UP, -nb[0], -nb[1]), uvb);
        }
        if soffit && db > 1e-6 {
            let na = [a[i + 1][1] - a[i][1], -(a[i + 1][0] - a[i][0])];
            let cs = [
                [d, spring + a[i][1], tc + a[i][0]],
                [d, spring + a[i + 1][1], tc + a[i + 1][0]],
                [d_back, spring + a[i + 1][1], tc + a[i + 1][0]],
                [d_back, spring + a[i][1], tc + a[i][0]],
            ];
            fq(kit, w, R::VOUSSOIR, cs, mix(w.along, UP, na[0], na[1]), uvb);
        }
        s += len;
    }
}

// ── THE ACADEMY'S WALL ──────────────────────────────────────────────────────────────────────────────────────────

/// EG_WALL.
mod wall {
    pub const M: usize = 6;
    pub const PITCH: f64 = 3.0;
    pub const PIL: f64 = 0.7;
    pub const PROUD: f64 = 0.3;
    pub const THICK: f64 = 0.9;
    pub const PLINTH: f64 = 0.5;
    pub const BASE: f64 = 0.3;
    pub const CAP: f64 = 0.45;
    pub const SILL: f64 = 1.2;
    pub const HEAD: f64 = 0.8;
    pub const HW: f64 = 0.65;
    pub const PIER: f64 = 0.45;
    pub const COURSE: f64 = 0.16;
    pub const COURSE_OUT: f64 = 0.14;
    pub const VOLT: f64 = 0.22;
    pub const VOLT_OUT: f64 = 0.08;
    pub const CORNICE_H: f64 = 0.35;
    pub const CORNICE: [[f64; 2]; 6] =
        [[0.3, 0.0], [-0.05, 0.0], [-0.05, 0.12], [-0.24, 0.2], [-0.24, 0.27], [-0.3, 0.35]];
    pub const RESSAUT: f64 = 0.48;
    /// EG_WALL.open: the tallest opening an arch style takes.
    pub fn open(style: &str) -> f64 {
        match style {
            "pointed" => 3.9,
            "lancet" => 4.4,
            "squat" => 2.6,
            _ => 3.4,
        }
    }
}

/// The cornice's faces' bands of the moulding.
const CORNICE_BANDS: [[f64; 2]; 5] = [mb::FILLET, mb::ORNAMENT, mb::COVE, mb::BAND, mb::FILLET];

/// egPilasters: the pilasters' centres of a wall run t0..t1 on a passage's grid.
pub fn eg_pilasters(t0: f64, t1: f64, grid: &[f64]) -> Vec<f64> {
    let hp = wall::PIL / 2.0;
    let mut out = vec![t0 + hp];
    for &g in grid {
        if g - hp >= out[out.len() - 1] + hp + 0.8 && g + hp <= t1 - wall::PIL - 0.8 {
            out.push(g);
        }
    }
    if t1 - hp > out[out.len() - 1] + wall::PIL {
        out.push(t1 - hp);
    }
    out
}

/// bayWindow: a bay's window between ta..tb over floor yb under the wall's top, or None.
fn bay_window(ta: f64, tb: f64, yb: f64, y_top: f64, style: &str, sill: f64, hw_max: f64) -> Option<Hole> {
    let hw = hw_max.min((tb - ta) / 2.0 - wall::PIER);
    let s = yb + sill;
    if hw < 0.3 {
        return None;
    }
    let crown = (y_top - wall::HEAD).min(s + wall::open(style));
    let rise = eg_ground_arch_rise(style, hw);
    let spring = crown - rise;
    if spring - s < 0.6 {
        return None;
    }
    Some(Hole { tc: (ta + tb) / 2.0, hw, sill: s, spring, curve: eg_arch_curve(style, hw, 0.0, wall::M) })
}

/// A kit's own dress in a bay: where the bay's face starts, its window (Some(None) for none), and whether it keeps
/// its sill course.
struct BayOwn {
    from: Option<f64>,
    hole: Option<Option<Hole>>,
    no_course: bool,
}

type BayFn<'a> = dyn Fn(&mut MeshKit, f64, f64, f64) -> Option<BayOwn> + 'a;

struct WallOpts<'a> {
    t0: f64,
    t1: f64,
    y_foot: f64,
    yb_at: &'a dyn Fn(f64) -> f64,
    y_top: f64,
    style: &'a str,
    pil: Vec<f64>,
    vault: bool,
    ends: [Option<[f64; 2]>; 2],
    crown: &'a str,
    bay: Option<&'a BayFn<'a>>,
}

/// academyWall: the academy's wall along frame `w`, each bay a piece.
fn academy_wall(w: &Frame, o: &WallOpts, piece: &mut Piece) {
    use wall::*;
    let ys = o.y_top + CORNICE_H;
    let hp = PIL / 2.0;
    let dd = THICK;
    let top = o.crown == "cornice";
    let y_head = if top { ys } else { o.y_top };
    let y_top = o.y_top;
    let crown_of = |kit: &mut MeshKit, ta: f64, tb: f64, cap_a: bool, cap_b: bool| {
        if top {
            cornice(kit, w, ta, tb, y_top, o.vault, cap_a, cap_b);
        } else {
            coping(kit, w, ta, tb, y_top, o.crown, cap_a, cap_b);
        }
    };
    let pil = &o.pil;
    for k in 0..pil.len() {
        let tp = pil[k];
        let pa = o.t0.max(tp - hp);
        let pb = o.t1.min(tp + hp);
        let ybp = (o.yb_at)(tp) + PLINTH;
        let ta = pb;
        let tb = if k + 1 < pil.len() { pil[k + 1] - hp } else { o.t1 };
        let ybay = (o.yb_at)((ta + tb) / 2.0);
        let yb0 = ybay + PLINTH;
        let first = k == 0;
        let last = k == pil.len() - 1;
        let mut sides: Vec<&str> = Vec::new();
        if !first {
            sides.push("back");
        }
        if !(last && tb - ta < 1e-3) {
            sides.push("along");
        }
        piece(&mut |kit: &mut MeshKit| {
            let flat = (ybp - yb0).abs() < 1e-6 && tb - ta > 1e-3;
            if !flat {
                rect_ty(kit, w, R::WALL, 0.0, pa, o.y_foot, pb, ybp, w.inn);
            }
            mould_ty(kit, w, 0.0, pa, ybp, pb, ybp + BASE, w.inn, mb::BAND);
            fq(
                kit,
                w,
                R::SHAFT,
                [[0.0, ybp + BASE, pa], [0.0, ybp + BASE, pb], [0.0, y_top - CAP, pb], [0.0, y_top - CAP, pa]],
                w.inn,
                [[0.0, (ybp + BASE) * S], [0.5, (ybp + BASE) * S], [0.5, (y_top - CAP) * S], [0.0, (y_top - CAP) * S]],
            );
            mould_ty(kit, w, 0.0, pa, y_top - CAP, pb, y_top, w.inn, mb::CAPITAL);
            for &sd in &sides {
                let back = sd == "back";
                rect_dy(
                    kit,
                    w,
                    R::WALL,
                    if back { pa } else { pb },
                    0.0,
                    ybp,
                    PROUD,
                    y_top,
                    if back { w.back } else { w.along },
                );
            }
            rect_dt(kit, w, R::WALL, o.y_foot, 0.0, pa, dd, pb.max(tb), DOWN);
            if let (true, Some(e)) = (first, o.ends[0]) {
                rect_dy(kit, w, R::WALL, o.t0, 0.0, e[0], dd, e[1], w.back);
            }
            if let (true, Some(e)) = (last, o.ends[1]) {
                rect_dy(kit, w, R::WALL, o.t1, 0.0, e[0], dd, e[1], w.along);
            }
            if top && o.vault {
                mould_ty(kit, w, -RESSAUT, pa, y_top + 0.12, pb, ys, w.inn, mb::ORNAMENT);
                mould_dt(kit, w, y_top + 0.12, -RESSAUT, pa, -0.1, pb, DOWN, mb::FILLET);
                mould_dy(kit, w, pa, -RESSAUT, y_top + 0.12, -0.1, ys, w.back, mb::ORNAMENT);
                mould_dy(kit, w, pb, -RESSAUT, y_top + 0.12, -0.1, ys, w.along, mb::ORNAMENT);
            }
            crown_of(kit, pa, pb.max(tb), first && o.ends[0].is_some(), last && o.ends[1].is_some());
            if tb - ta < 1e-3 {
                rect_ty(kit, w, R::WALL, dd, pa, o.y_foot, pb, y_head, w.out);
                return;
            }
            rect_ty(kit, w, R::WALL, 0.0, if flat { pa } else { ta }, o.y_foot, tb, yb0, w.inn);
            mould_dt(kit, w, yb0, 0.0, ta, PROUD, tb, UP, mb::FILLET);
            let own = o.bay.and_then(|b| b(kit, ta, tb, ybay));
            let hole = match &own {
                Some(BayOwn { hole: Some(h), .. }) => h.clone(),
                _ => bay_window(ta, tb, ybay, y_top, o.style, SILL, HW),
            };
            let from = own.as_ref().and_then(|b| b.from).unwrap_or(yb0);
            holed_face(kit, w, R::WALL, PROUD, ta, tb, from, y_top, w.inn, hole.as_ref());
            holed_face(kit, w, R::WALL, dd, pa, tb, o.y_foot, y_head, w.out, hole.as_ref());
            if let Some(hole) = hole {
                reveal(kit, w, R::WALL, PROUD, dd, &hole, true);
                let cs = hole.sill;
                let cd = PROUD - COURSE_OUT;
                if !own.as_ref().is_some_and(|b| b.no_course) {
                    mould_dt(kit, w, cs, cd, ta, PROUD, tb, UP, mb::FILLET);
                    mould_ty(kit, w, cd, ta, cs - COURSE, tb, cs, w.inn, mb::BAND);
                }
                voussoir_ring(
                    kit,
                    w,
                    PROUD - VOLT_OUT,
                    PROUD - VOLT_OUT,
                    hole.tc,
                    hole.hw,
                    hole.spring,
                    o.style,
                    0.0,
                    VOLT,
                    M,
                    w.inn,
                    false,
                );
                let crown = hole.spring + eg_ground_arch_rise(o.style, hole.hw);
                wbox(
                    kit,
                    w,
                    R::VOUSSOIR,
                    PROUD - VOLT_OUT - 0.06,
                    PROUD,
                    crown - 0.04,
                    crown + VOLT + 0.12,
                    hole.tc - 0.13,
                    hole.tc + 0.13,
                    &["in", "top", "back", "along"],
                );
            }
        });
    }
}

/// coping: a wall's crown where no ceiling of the law stands over it.
#[allow(clippy::too_many_arguments)]
fn coping(kit: &mut MeshKit, w: &Frame, ta: f64, tb: f64, y_top: f64, mode: &str, cap_a: bool, cap_b: bool) {
    let dd = wall::THICK;
    if mode == "flat" {
        rect_dt(kit, w, R::WALL, y_top, 0.0, ta, dd, tb, UP);
        return;
    }
    mould_ty(kit, w, 0.0, ta, y_top, tb, y_top + 0.3, w.inn, mb::CAPITAL);
    mould_ty(kit, w, dd + 0.12, ta, y_top, tb, y_top + 0.3, w.out, mb::CAPITAL);
    mould_dt(kit, w, y_top + 0.3, 0.0, ta, dd + 0.12, tb, UP, mb::FILLET);
    mould_dt(kit, w, y_top, dd, ta, dd + 0.12, tb, DOWN, mb::FILLET);
    if cap_a {
        mould_dy(kit, w, ta, 0.0, y_top, dd + 0.12, y_top + 0.3, w.back, mb::CAPITAL);
    }
    if cap_b {
        mould_dy(kit, w, tb, 0.0, y_top, dd + 0.12, y_top + 0.3, w.along, mb::CAPITAL);
    }
}

/// cornice: the cornice's profile over frame w from ta to tb on the wall's top.
#[allow(clippy::too_many_arguments)]
fn cornice(kit: &mut MeshKit, w: &Frame, ta: f64, tb: f64, y_top: f64, vault: bool, cap_a: bool, cap_b: bool) {
    let p_ = wall::CORNICE;
    let ys = y_top + wall::CORNICE_H;
    for i in 0..p_.len() - 1 {
        let (p, q) = (p_[i], p_[i + 1]);
        let n = [-(q[1] - p[1]), q[0] - p[0]];
        let b = CORNICE_BANDS[i];
        let (v0, v1) = if q[1] > p[1] { (b[1], b[0]) } else { (b[0], b[1]) };
        let c =
            [[p[0], y_top + p[1], ta], [p[0], y_top + p[1], tb], [q[0], y_top + q[1], tb], [q[0], y_top + q[1], ta]];
        fq(
            kit,
            w,
            R::MOULDING,
            c,
            mix(w.out, UP, n[0], n[1]),
            [[ta * S, v0], [tb * S, v0], [tb * S, v1], [ta * S, v1]],
        );
    }
    if !vault {
        mould_dt(kit, w, ys, p_[p_.len() - 1][0], ta, wall::THICK, tb, UP, mb::FILLET);
    }
    for (t, on, dir) in [(ta, cap_a, w.back), (tb, cap_b, w.along)] {
        if !on {
            continue;
        }
        let mut ring: Vec<[f64; 2]> = vec![[0.0, y_top]];
        ring.extend(p_.iter().filter(|p| p[0] < 0.0).map(|p| [p[0], y_top + p[1]]));
        ring.push([0.0, ys]);
        let cv = |pt: [f64; 2]| -> Uv { [pt[0] * S, mb::COVE[0] + (ys - pt[1]) * S] };
        for i in 0..ring.len() - 2 {
            let (a, b, c) = (ring[ring.len() - 1], ring[i], ring[i + 1]);
            kit.tri(
                R::MOULDING,
                w.at(a[0], a[1], t),
                w.at(b[0], b[1], t),
                w.at(c[0], c[1], t),
                Out::Dir(dir),
                [cv(a), cv(b), cv(c)],
            );
        }
    }
}

// ── THE VAULT ───────────────────────────────────────────────────────────────────────────────────────────────────

/// EG_VAULT.
mod vault {
    pub const RIB: f64 = 0.18;
    pub const COFFER: f64 = 0.15;
    pub const BACK: f64 = 1.2;
    pub const M: usize = 6;
}

/// egVaultOpen: which bays of a vault of `n` lie open to the sky.
pub fn eg_vault_open(spec: &HallSpec, q: &Passage, n: usize) -> Vec<usize> {
    if n < 4 {
        return vec![];
    }
    let h = eg_ground_hash(&[spec.seed(), spec.hh(), q.z0 * 100.0, q.x * 100.0]);
    let a = 1 + (h * (n - 2) as f64).floor() as usize;
    let b = 1 + ((a - 1 + ((n - 2) as f64 / 2.0).floor() as usize) % (n - 2));
    if h > 0.4 && n >= 7 && b != a {
        let mut v = vec![a, b];
        v.sort();
        v
    } else {
        vec![a]
    }
}

/// passageVault: the vault over passage `q`, a bay a piece.
fn passage_vault(spec: &HallSpec, q: &Passage, grid: &[f64], style: &str, open: &[usize], piece: &mut Piece) {
    use vault::*;
    let hp = wall::PIL / 2.0;
    let y_top = q.y.max(q.yb()) + q.height;
    let ys = y_top + wall::CORNICE_H;
    let rv = q.half_w + wall::CORNICE[wall::CORNICE.len() - 1][0];
    let p = |pt: [f64; 2], z: f64| dg(spec, q.x + pt[0], ys + pt[1], z);
    let a_ = eg_arch_curve(style, rv, 0.0, M);
    let rb_ = eg_arch_curve(style, rv, -RIB, M);
    let pn = eg_arch_curve(style, rv, COFFER, M);
    let ex = eg_arch_curve(style, rv, BACK, M);
    let inward = |c: &[[f64; 2]], j: usize| [c[j + 1][1] - c[j][1], -(c[j + 1][0] - c[j][0]), 0.0];
    let along = |c: &[[f64; 2]], j: usize| [c[j + 1][0] - c[j][0], c[j + 1][1] - c[j][1], 0.0];
    let arc = |c: &[[f64; 2]]| {
        let mut o = vec![0.0];
        for j in 0..M {
            o.push(o[j] + hypot(&[c[j + 1][0] - c[j][0], c[j + 1][1] - c[j][1]]));
        }
        o
    };
    let (s_a, s_e, s_r) = (arc(&a_), arc(&ex), arc(&rb_));
    let (lo, hi) = (M / 2 - 1, M / 2);
    let hole_in = |k: usize, j: usize| open.contains(&k) && j >= lo && j <= hi;
    let coffer = |j: usize| j == 1 || j == M - 2;
    let strip = |kit: &mut MeshKit, rec: u32, a0: [f64; 2], a1: [f64; 2], z0: f64, z1: f64, out: V3, uv: [Uv; 4]| {
        kit.quad(rec, p(a0, z0), p(a1, z0), p(a1, z1), p(a0, z1), Out::Dir(out), uv);
    };
    #[allow(clippy::too_many_arguments)]
    let across = |kit: &mut MeshKit,
                  a0: [f64; 2],
                  a1: [f64; 2],
                  b1: [f64; 2],
                  b0: [f64; 2],
                  z: f64,
                  out: V3,
                  s0: f64,
                  s1: f64,
                  h0: f64,
                  h1: f64| {
        kit.quad(
            R::VOUSSOIR,
            p(a0, z),
            p(a1, z),
            p(b1, z),
            p(b0, z),
            Out::Dir(out),
            [[s0 * S, 0.0], [s1 * S, 0.0], [s1 * S, h1 * S], [s0 * S, h0 * S]],
        );
    };
    let rib = |kit: &mut MeshKit, k: usize| {
        let z0 = q.z0.max(grid[k] - hp);
        let z1 = q.z1.min(grid[k] + hp);
        for j in 0..M {
            strip(
                kit,
                R::VOUSSOIR,
                rb_[j],
                rb_[j + 1],
                z0,
                z1,
                inward(&rb_, j),
                [
                    [s_r[j] * S, 0.0],
                    [s_r[j + 1] * S, 0.0],
                    [s_r[j + 1] * S, (z1 - z0) * S],
                    [s_r[j] * S, (z1 - z0) * S],
                ],
            );
            let pick = |edge: bool| {
                if edge {
                    &ex
                } else if coffer(j) {
                    &pn
                } else {
                    &a_
                }
            };
            let top0 = pick(k == 0 || hole_in(k - 1, j));
            let top1 = pick(k == grid.len() - 1 || hole_in(k, j));
            let d0 = hypot(&[top0[j][0] - rb_[j][0], top0[j][1] - rb_[j][1]]);
            let d1 = hypot(&[top1[j][0] - rb_[j][0], top1[j][1] - rb_[j][1]]);
            across(kit, rb_[j], rb_[j + 1], top0[j + 1], top0[j], z0, [0.0, 0.0, -1.0], s_r[j], s_r[j + 1], d0, d0);
            across(kit, rb_[j], rb_[j + 1], top1[j + 1], top1[j], z1, [0.0, 0.0, 1.0], s_r[j], s_r[j + 1], d1, d1);
        }
    };
    let roof = |kit: &mut MeshKit, j: usize, z0: f64, z1: f64| {
        if z1 - z0 > 1e-6 {
            strip(
                kit,
                R::WALL,
                ex[j + 1],
                ex[j],
                z0,
                z1,
                neg(inward(&ex, j)),
                [[s_e[j + 1] * S, z0 * S], [s_e[j] * S, z0 * S], [s_e[j] * S, z1 * S], [s_e[j + 1] * S, z1 * S]],
            );
        }
    };
    for k in 0..grid.len() - 1 {
        let za = grid[k] + hp;
        let zb = grid[k + 1] - hp;
        let r0 = if k == 0 { q.z0 } else { grid[k] };
        let r1 = if k + 2 == grid.len() { q.z1 } else { grid[k + 1] };
        piece(&mut |kit: &mut MeshKit| {
            rib(kit, k);
            if k + 2 == grid.len() {
                rib(kit, k + 1);
            }
            for j in 0..M {
                if hole_in(k, j) {
                    roof(kit, j, r0, za);
                    roof(kit, j, zb, r1);
                    continue;
                }
                roof(kit, j, r0, r1);
                let n = inward(&a_, j);
                let t = along(&a_, j);
                let u = |s: f64| (s_a[j] + (s_a[j + 1] - s_a[j]) * s) * S;
                let uvz = |s0: f64, s1: f64| [[za * S, u(s0)], [za * S, u(s1)], [zb * S, u(s1)], [zb * S, u(s0)]];
                if !coffer(j) {
                    strip(kit, R::WALL, a_[j], a_[j + 1], za, zb, n, uvz(0.0, 1.0));
                    continue;
                }
                strip(kit, R::WALL, a_[j], pn[j], za, zb, t, uvz(0.0, 0.1));
                strip(kit, R::WALL, pn[j + 1], a_[j + 1], za, zb, neg(t), uvz(0.9, 1.0));
                strip(kit, R::WALL, pn[j], pn[j + 1], za, zb, n, uvz(0.0, 1.0));
            }
            if open.contains(&k) {
                let uv = [[0.0, za * S], [BACK * S, za * S], [BACK * S, zb * S], [0.0, zb * S]];
                strip(kit, R::WALL, a_[lo], ex[lo], za, zb, along(&a_, lo), uv);
                strip(kit, R::WALL, ex[hi + 1], a_[hi + 1], za, zb, neg(along(&a_, hi)), uv);
            }
        });
    }
}

// ── THE PASSAGES ────────────────────────────────────────────────────────────────────────────────────────────────

/// egPassageGrid: the centres of a passage's ribs and pilasters.
pub fn eg_passage_grid(z0: f64, z1: f64, pitch: f64) -> Vec<f64> {
    let hp = wall::PIL / 2.0;
    let n = 1f64.max(round((z1 - z0) / pitch));
    let step = (z1 - z0) / n;
    let mut out = vec![z0 + hp];
    for k in 0..(n as usize - 1) {
        out.push(z0 + (k as f64 + 1.0) * step);
    }
    out.push(z1 - hp);
    out
}

/// egPassageFloorAt: the floor passage `q` stands on at z.
pub fn eg_passage_floor_at(q: &Passage, z: f64) -> f64 {
    let yb = q.yb();
    let (Some(za), Some(zb)) = (q.z_a, q.z_b) else {
        return q.y;
    };
    if yb == q.y || zb <= za || z <= za {
        return q.y;
    }
    if z >= zb {
        yb
    } else {
        q.y + ((yb - q.y) * (z - za)) / (zb - za)
    }
}

/// A niche's mouth in a passage wall: [za, zb, floor, lid].
pub type Cut = [f64; 4];

/// egPassage: passage `q` of hall `spec` as the academy's. `runs` its walls' runs a side, `cuts` each side's niches,
/// `foot` how far its walls run under its lowest floor.
#[allow(clippy::too_many_arguments)]
pub fn eg_passage(
    spec: &HallSpec,
    q: &Passage,
    runs: &[Vec<[f64; 2]>; 2],
    cuts: &[Vec<Cut>; 2],
    foot: f64,
    band: i32,
    piece: &mut Piece,
) {
    let w = q.half_w;
    let y_lo = q.y.min(q.yb());
    let y_hi = q.y.max(q.yb());
    let y_top = y_hi + q.height;
    let ys = y_top + wall::CORNICE_H;
    let y_foot = y_lo - foot;
    let style = style_arch(band);
    let kit_name = q.kit();
    let grid = eg_passage_grid(q.z0, q.z1, wall::PITCH);
    if q.open {
        colonnade(spec, q, piece);
        return;
    }
    if kit_name == "caverns" || kit_name == "deep" {
        cavern_rock(spec, q, cuts, y_foot, y_top, piece);
        return;
    }
    let vault = !q.tube && kit_name != "gloam";
    let crown = if q.tube {
        "flat"
    } else if vault {
        "cornice"
    } else {
        "coping"
    };
    let head = if vault { ys } else { y_top };
    let crown_of = |kt: &mut MeshKit, wf: &Frame, a: f64, b: f64| {
        if vault {
            cornice(kt, wf, a, b, y_top, true, false, false);
        } else {
            coping(kt, wf, a, b, y_top, crown, false, false);
        }
    };
    let yb_at = |z: f64| eg_passage_floor_at(q, z);
    for s in [-1.0f64, 1.0] {
        let wf = Frame::new(spec, q.x + s * w, 0.0, q.x + s * w, 1.0, -s, 0.0);
        let side = if s < 0.0 { 0 } else { 1 };
        let side_cuts = &cuts[side];
        let end_at = |z: f64| -> Option<[f64; 2]> {
            if (z - q.z0).abs() < 1e-6 || (z - q.z1).abs() < 1e-6 {
                return Some([y_foot, head]);
            }
            side_cuts.iter().find(|g| (g[0] - z).abs() < 1e-6 || (g[1] - z).abs() < 1e-6).map(|c| [y_foot, c[2]])
        };
        let bay = kit_bay(spec, q, wf, band);
        for &[ra, rb] in &runs[side] {
            if rb - ra < wall::PIL * 2.0 + 0.2 {
                piece(&mut |kt: &mut MeshKit| {
                    wbox(kt, &wf, R::WALL, 0.0, wall::THICK, y_foot, head, ra, rb, &["in", "out", "bottom"]);
                    crown_of(kt, &wf, ra, rb);
                });
                continue;
            }
            academy_wall(
                &wf,
                &WallOpts {
                    t0: ra,
                    t1: rb,
                    y_foot,
                    yb_at: &yb_at,
                    y_top,
                    style,
                    pil: eg_pilasters(ra, rb, &grid),
                    vault,
                    ends: [end_at(ra), end_at(rb)],
                    crown,
                    bay: bay.as_deref(),
                },
                piece,
            );
        }
        for &[za, zb, y0, y1] in side_cuts {
            piece(&mut |kt: &mut MeshKit| {
                wbox(kt, &wf, R::WALL, 0.0, wall::THICK, y1, head, za, zb, &["in", "out"]);
                wbox(kt, &wf, R::WALL, 0.0, wall::THICK, y_foot, y0, za, zb, &["in", "out", "bottom"]);
                crown_of(kt, &wf, za, zb);
            });
        }
    }
    if vault {
        passage_vault(spec, q, &grid, style, &eg_vault_open(spec, q, grid.len() - 1), piece);
    }
    if kit_name == "gloam" {
        thicket(spec, q, y_foot, y_top, piece);
    }
}

/// kitBay: a kit's own dress in a bay (the Stacks' bookcase, the Forge's hearth, the Ossuary's loculi), or None.
fn kit_bay<'a>(spec: &'a HallSpec, q: &'a Passage, w: Frame, band: i32) -> Option<Box<BayFn<'a>>> {
    let y_top = q.y.max(q.yb()) + q.height;
    let style = style_arch(band);
    match q.kit() {
        "stacks" => Some(Box::new(move |kit: &mut MeshKit, ta, tb, yb| {
            bookcase(kit, &w, ta, tb, yb, spec);
            Some(BayOwn {
                from: Some(yb + stacks::H),
                hole: Some(bay_window(ta, tb, yb, y_top, style, stacks::H + 0.5, 0.5)),
                no_course: true,
            })
        })),
        "forge" | "ossuary" => {
            let forge = q.kit() == "forge";
            let z0 = q.z0;
            Some(Box::new(move |kit: &mut MeshKit, ta, tb, yb| {
                let odd = (round((ta - z0) / wall::PITCH) % 2.0) == 1.0;
                if !odd {
                    None
                } else if forge {
                    Some(forge_bay(kit, &w, ta, tb, yb, y_top))
                } else {
                    Some(loculi(kit, &w, ta, tb, yb, y_top, style, spec))
                }
            }))
        }
        _ => None,
    }
}

// ── THE KITS' OWN FORMS ─────────────────────────────────────────────────────────────────────────────────────────

/// EG_STACKS.
mod stacks {
    pub const H: f64 = 3.0;
    pub const BACK: f64 = 0.55;
    pub const FRONT: f64 = 0.04;
    pub const BOARD: f64 = 0.06;
    pub const SHELVES: usize = 5;
}

/// bookcase: a bookcase set into a bay of the Fallen Stacks.
fn bookcase(kit: &mut MeshKit, w: &Frame, ta: f64, tb: f64, yb: f64, spec: &HallSpec) {
    use stacks::*;
    let y0 = yb + wall::PLINTH;
    let y1 = yb + H;
    let (f, k) = (FRONT, BOARD);
    rect_ty(kit, w, R::METAL, f, ta, y1 - 0.16, tb, y1, w.inn);
    rect_dt(kit, w, R::METAL, y1 - 0.16, f, ta, BACK, tb, DOWN);
    rect_ty(kit, w, R::METAL, f, ta, y0, ta + k, y1 - 0.16, w.inn);
    rect_ty(kit, w, R::METAL, f, tb - k, y0, tb, y1 - 0.16, w.inn);
    rect_dy(kit, w, R::METAL, ta + k, f, y0, BACK, y1 - 0.16, w.along);
    rect_dy(kit, w, R::METAL, tb - k, f, y0, BACK, y1 - 0.16, w.back);
    rect_ty(kit, w, R::ROOT, BACK, ta + k, y0, tb - k, y1 - 0.16, w.inn);
    rect_dt(kit, w, R::METAL, wall::PROUD, 0.0, ta, f, tb, DOWN);
    let n = SHELVES;
    let gap = (y1 - 0.16 - y0) / n as f64;
    for i in 0..n {
        let fi = i as f64;
        let ys = y0 + fi * gap;
        rect_ty(kit, w, R::METAL, f, ta + k, ys, tb - k, ys + 0.05, w.inn);
        rect_dt(kit, w, R::METAL, ys + 0.05, f, ta + k, BACK, tb - k, UP);
        if i > 0 {
            rect_dt(kit, w, R::METAL, ys, f, ta + k, BACK, tb - k, DOWN);
        }
        let mut t = ta + k + 0.02;
        let mut r = 0usize;
        while t < tb - k - 0.12 && r < 6 {
            let rf = r as f64;
            let hsh = eg_ground_hash(&[spec.seed(), round(ta * 10.0), fi, rf]);
            let len = (tb - k - 0.02 - t).min(0.25 + hsh * 0.55);
            if hsh < 0.16 {
                t += len;
                r += 1;
                continue;
            }
            let hgt = (gap - 0.12).min(0.24 + 0.2 * eg_ground_hash(&[rf, fi, round(tb * 10.0)]));
            let dep = 0.08 + 0.1 * eg_ground_hash(&[fi, rf, 7.0]);
            let rec = if hsh > 0.82 { R::METAL } else { R::ROOT };
            wbox(
                kit,
                w,
                rec,
                f + dep,
                BACK - 0.02,
                ys + 0.05,
                ys + 0.05 + hgt,
                t,
                t + len,
                &["in", "top", "back", "along"],
            );
            t += len + 0.01;
            r += 1;
        }
    }
}

/// EG_FORGE.
mod forge {
    pub const HW: f64 = 0.55;
    pub const SPRING: f64 = 0.75;
    pub const DEEP: f64 = 0.45;
    pub const ZONE: f64 = 2.1;
    pub const PIPE: f64 = 0.09;
    pub const SILL: f64 = 2.5;
}

/// forgeBay: the Forge Gut's hearth bay.
fn forge_bay(kit: &mut MeshKit, w: &Frame, ta: f64, tb: f64, yb: f64, y_top: f64) -> BayOwn {
    use forge::*;
    let y0 = yb + wall::PLINTH;
    let tc = (ta + tb) / 2.0;
    let top = yb + ZONE;
    let hole = Hole { tc, hw: HW, sill: y0, spring: y0 + SPRING, curve: eg_arch_curve("squat", HW, 0.0, 6) };
    holed_face(kit, w, R::WALL, wall::PROUD, ta, tb, y0, top, w.inn, Some(&hole));
    reveal(kit, w, R::WALL, wall::PROUD, wall::PROUD + DEEP, &hole, true);
    let db = wall::PROUD + DEEP;
    rect_ty(kit, w, R::MOLTEN, db, tc - HW, y0, tc + HW, hole.spring, w.inn);
    for i in 0..hole.curve.len() - 1 {
        let (p, q) = (hole.curve[i], hole.curve[i + 1]);
        kit.tri(
            R::MOLTEN,
            w.at(db, hole.spring, tc),
            w.at(db, hole.spring + p[1], tc + p[0]),
            w.at(db, hole.spring + q[1], tc + q[0]),
            Out::Dir(w.inn),
            TRI_UV,
        );
    }
    voussoir_ring(kit, w, wall::PROUD - 0.06, wall::PROUD, tc, HW, hole.spring, "squat", 0.0, 0.2, 6, w.inn, true);
    wbox(kit, w, R::METAL, 0.08, 0.26, y0, y0 + 0.28, tc - 0.18, tc + 0.18, &["in", "top", "back", "along"]);
    wbox(
        kit,
        w,
        R::METAL,
        0.05,
        0.28,
        y0 + 0.28,
        y0 + 0.4,
        tc - 0.32,
        tc + 0.3,
        &["in", "top", "bottom", "back", "along"],
    );
    kit.quad(
        R::METAL,
        w.at(0.08, y0 + 0.4, tc - 0.32),
        w.at(0.25, y0 + 0.4, tc - 0.32),
        w.at(0.2, y0 + 0.36, tc - 0.48),
        w.at(0.12, y0 + 0.36, tc - 0.48),
        Out::Dir(UP),
        QUAD_UV,
    );
    let t = ta + 0.24;
    let ring: Vec<[f64; 2]> =
        (0..6).map(|k| [cos((k as f64 / 6.0) * TAU) * PIPE, sin((k as f64 / 6.0) * TAU) * PIPE]).collect();
    kit.sweep(R::METAL, &ring, &[w.at(0.15, y0, t), w.at(0.15, y_top - wall::CAP, t)], false, 0.5);
    let yy = y_top - 1.4;
    wbox(
        kit,
        w,
        R::METAL,
        0.02,
        wall::PROUD,
        yy,
        yy + 0.08,
        t - 0.13,
        t + 0.13,
        &["in", "top", "bottom", "back", "along"],
    );
    BayOwn { from: Some(top), hole: Some(bay_window(ta, tb, yb, y_top, "squat", SILL, 0.5)), no_course: false }
}

/// EG_LOCULI.
mod locu {
    pub const W: f64 = 0.42;
    pub const H: f64 = 0.34;
    pub const DEEP: f64 = 0.3;
    pub const ZONE: f64 = 0.75;
    pub const SILL: f64 = 1.6;
}

/// loculi: the Ossuary's recesses under a bay's window.
#[allow(clippy::too_many_arguments)]
fn loculi(kit: &mut MeshKit, w: &Frame, ta: f64, tb: f64, yb: f64, y_top: f64, style: &str, spec: &HallSpec) -> BayOwn {
    use locu::*;
    let y0 = yb + wall::PLINTH;
    let y1 = y0 + ZONE;
    let d = wall::PROUD;
    let n = 1f64.max(2f64.min(((tb - ta - 0.2) / (W + 0.22)).floor())) as usize;
    let step = (tb - ta) / n as f64;
    let yh0 = y0 + (ZONE - H) / 2.0;
    let yh1 = yh0 + H;
    let mut edges = vec![ta];
    for i in 0..n {
        let c = ta + step * (i as f64 + 0.5);
        edges.push(c - W / 2.0);
        edges.push(c + W / 2.0);
    }
    edges.push(tb);
    for i in 0..edges.len() - 1 {
        rect_ty(kit, w, R::WALL, d, edges[i], y0, edges[i + 1], yh0, w.inn);
        rect_ty(kit, w, R::WALL, d, edges[i], yh1, edges[i + 1], y1, w.inn);
        if i % 2 == 0 {
            rect_ty(kit, w, R::WALL, d, edges[i], yh0, edges[i + 1], yh1, w.inn);
        }
    }
    for i in 0..n {
        let (a, b) = (edges[1 + 2 * i], edges[2 + 2 * i]);
        let c = (a + b) / 2.0;
        let h = eg_ground_hash(&[spec.seed(), round(c * 10.0), round(yb)]);
        wbox(kit, w, R::ROOT, d, d + DEEP, yh0, yh1, a, b, &["bottom", "top", "back", "along"]);
        rect_ty(kit, w, R::ROOT, d + DEEP, a, yh0, b, yh1, w.inn);
        rect_dt(kit, w, R::ROOT, yh0, d, a, d + DEEP, b, UP);
        if h < 0.85 {
            wbox(
                kit,
                w,
                R::METAL,
                d + 0.06,
                d + 0.22,
                yh0,
                yh0 + 0.15,
                c - 0.08 + (h - 0.5) * 0.1,
                c + 0.08 + (h - 0.5) * 0.1,
                &["in", "top", "back", "along"],
            );
        }
        if h > 0.3 {
            wbox(kit, w, R::METAL, d + 0.12, d + 0.17, yh0, yh0 + 0.04, a + 0.03, b - 0.03, &["in", "top"]);
        }
    }
    BayOwn { from: Some(y1), hole: Some(bay_window(ta, tb, yb, y_top, style, SILL, wall::HW)), no_course: false }
}

fn v_len(v: V3) -> f64 {
    hypot(&v)
}
fn or1(l: f64) -> f64 {
    if l == 0.0 || l.is_nan() {
        1.0
    } else {
        l
    }
}

/// trunk: a tapered trunk along `path`, `radii` at each point, `sides` round, its top closed.
fn trunk(kit: &mut MeshKit, rec: u32, path: &[V3], radii: &[f64], sides: usize) {
    let last_i = path.len() - 1;
    let rings: Vec<Vec<V3>> = path
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let a = path[i.saturating_sub(1)];
            let b = path[(i + 1).min(last_i)];
            let t0 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let tl = or1(v_len(t0));
            let t = [t0[0] / tl, t0[1] / tl, t0[2] / tl];
            let rf = if t[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
            let sx = [t[1] * rf[2] - t[2] * rf[1], t[2] * rf[0] - t[0] * rf[2], t[0] * rf[1] - t[1] * rf[0]];
            let sl = or1(v_len(sx));
            let s = [sx[0] / sl, sx[1] / sl, sx[2] / sl];
            let u = [t[1] * s[2] - t[2] * s[1], t[2] * s[0] - t[0] * s[2], t[0] * s[1] - t[1] * s[0]];
            (0..sides)
                .map(|k| {
                    let an = (k as f64 / sides as f64) * TAU;
                    let c = cos(an) * radii[i];
                    let sn = sin(an) * radii[i];
                    [p[0] + s[0] * c + u[0] * sn, p[1] + s[1] * c + u[1] * sn, p[2] + s[2] * c + u[2] * sn]
                })
                .collect()
        })
        .collect();
    for i in 0..last_i {
        let mid = [
            (path[i][0] + path[i + 1][0]) / 2.0,
            (path[i][1] + path[i + 1][1]) / 2.0,
            (path[i][2] + path[i + 1][2]) / 2.0,
        ];
        for k in 0..sides {
            let k1 = (k + 1) % sides;
            let w = (TAU * radii[i]) / sides as f64;
            let kf = k as f64;
            kit.quad(
                rec,
                rings[i][k],
                rings[i][k1],
                rings[i + 1][k1],
                rings[i + 1][k],
                Out::From(mid),
                [
                    [kf * w * S, ROCK_BED[1]],
                    [(kf + 1.0) * w * S, ROCK_BED[1]],
                    [(kf + 1.0) * w * S, ROCK_BED[0]],
                    [kf * w * S, ROCK_BED[0]],
                ],
            );
        }
    }
    let last = &rings[last_i];
    let tip = path[last_i];
    let pre = path[last_i - 1];
    for k in 0..sides {
        kit.tri(
            rec,
            last[k],
            last[(k + 1) % sides],
            tip,
            Out::Dir([tip[0] - pre[0], tip[1] - pre[1], tip[2] - pre[2]]),
            TRI_UV,
        );
    }
}

/// EG_COLONNADE.
mod colo {
    pub const PITCH: f64 = 4.0;
    pub const AT: f64 = 0.95;
    pub const R: f64 = 0.38;
    pub const H: f64 = 4.6;
    pub const FLUTES: usize = 8;
    pub const STEP: f64 = 0.15;
    pub const WIDTH: f64 = 1.8;
}

/// shaftSides: a column's sides round `ring` from y0 up to each point's own top.
fn shaft_sides(kit: &mut MeshKit, ring: &[[f64; 2]], c: [f64; 2], y0: f64, tops: &[f64], around: f64) {
    let n = ring.len();
    for k in 0..n {
        let (p, q) = (ring[k], ring[(k + 1) % n]);
        let u0 = (k as f64 / n as f64) * around;
        let u1 = ((k as f64 + 1.0) / n as f64) * around;
        let tq = tops[(k + 1) % n];
        kit.quad(
            R::SHAFT,
            [p[0], y0, p[1]],
            [q[0], y0, q[1]],
            [q[0], tq, q[1]],
            [p[0], tops[k], p[1]],
            Out::Dir([p[0] + q[0] - 2.0 * c[0], 0.0, p[1] + q[1] - 2.0 * c[1]]),
            [[u0, y0 * S], [u1, y0 * S], [u1, tq * S], [u0, tops[k] * S]],
        );
    }
}

/// drum: a fallen drum from p0 to p1.
fn drum(kit: &mut MeshKit, p0: V3, p1: V3, r: f64, sides: usize, around: f64) {
    let ax = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    let l = or1(v_len(ax));
    let t = [ax[0] / l, ax[1] / l, ax[2] / l];
    let sx = [t[2], 0.0, -t[0]];
    let sl = or1(hypot(&[sx[0], sx[2]]));
    let sd = [sx[0] / sl, 0.0, sx[2] / sl];
    let up = [t[1] * sd[2] - t[2] * sd[1], t[2] * sd[0] - t[0] * sd[2], t[0] * sd[1] - t[1] * sd[0]];
    let at = |o: V3, k: usize| {
        let a = (k as f64 / sides as f64) * TAU;
        let c = cos(a) * r;
        let si = sin(a) * r;
        [o[0] + sd[0] * c + up[0] * si, o[1] + sd[1] * c + up[1] * si, o[2] + sd[2] * c + up[2] * si]
    };
    let mid = [(p0[0] + p1[0]) / 2.0, (p0[1] + p1[1]) / 2.0, (p0[2] + p1[2]) / 2.0];
    let sf = sides as f64;
    for k in 0..sides {
        let kf = k as f64;
        kit.quad(
            R::SHAFT,
            at(p0, k),
            at(p0, k + 1),
            at(p1, k + 1),
            at(p1, k),
            Out::From(mid),
            [
                [(kf / sf) * around, 0.0],
                [((kf + 1.0) / sf) * around, 0.0],
                [((kf + 1.0) / sf) * around, l * S],
                [(kf / sf) * around, l * S],
            ],
        );
    }
}

/// colonnade: the Broken Colonnade of an open passage.
fn colonnade(spec: &HallSpec, q: &Passage, piece: &mut Piece) {
    use colo::*;
    let y_s = q.y - STEP;
    for s in [-1.0f64, 1.0] {
        let wf = Frame::new(spec, q.x + s * (q.half_w + 0.02), 0.0, q.x + s * (q.half_w + 0.02), 1.0, -s, 0.0);
        let all = ["in", "out", "top", "bottom", "back", "along"];
        piece(&mut |kit: &mut MeshKit| {
            wbox(kit, &wf, R::WALL, 0.0, WIDTH, y_s - 0.9, y_s, q.z0, q.z1, &all);
            wbox(kit, &wf, R::WALL, 0.3, WIDTH + 0.3, y_s - 1.6, y_s - 0.9, q.z0 + 0.3, q.z1 - 0.3, &all);
        });
        let mut z = q.z0 + PITCH / 2.0;
        while z < q.z1 - 0.8 {
            let h = eg_ground_hash(&[spec.seed(), spec.hh(), round(z * 10.0), s]);
            let cx = q.x + s * (q.half_w + AT);
            let base = dg(spec, cx, y_s, z);
            let hgt = if h < 0.35 {
                H
            } else if h < 0.8 {
                1.2 + (h - 0.35) * 5.0
            } else {
                0.45
            };
            let fall = if h >= 0.8 { Some(Fall { s, z, cx, y_s, z1: q.z1 }) } else { None };
            piece(&mut |kit: &mut MeshKit| column(kit, spec, base, hgt, h < 0.35, fall, h));
            z += PITCH;
        }
    }
}

#[derive(Clone, Copy)]
struct Fall {
    s: f64,
    z: f64,
    cx: f64,
    y_s: f64,
    z1: f64,
}

/// column: a fluted column at `base`, whole with its capital or broken (its drums fallen beside it).
#[allow(clippy::too_many_arguments)]
fn column(kit: &mut MeshKit, spec: &HallSpec, base: V3, hgt: f64, capital: bool, fall: Option<Fall>, h: f64) {
    use colo::*;
    let [bx, by, bz] = base;
    let r = R;
    let n = FLUTES * 2;
    kit.cuboid(rec::MOULDING, [bx - 0.5, by, bz - 0.5], [bx + 0.5, by + 0.16, bz + 0.5], &["bottom"], 0.5);
    kit.lathe(rec::MOULDING, &[[0.47, 0.16], [0.47, 0.24], [0.43, 0.3], [r + 0.02, 0.34]], 12, base, 0.0, TAU, 0.5);
    let ring: Vec<[f64; 2]> = (0..n)
        .map(|k| {
            let a = (k as f64 / n as f64) * TAU;
            [bx + cos(a) * r, bz + sin(a) * r]
        })
        .collect();
    let y0 = by + 0.34;
    let y1 = by + hgt;
    let around = SHAFT_AROUND;
    if capital {
        shaft_sides(kit, &ring, [bx, bz], y0, &vec![y1; n], around);
        kit.lathe(rec::MOULDING, &[[r, 0.0], [r + 0.1, 0.14], [r + 0.12, 0.2]], 12, [bx, y1, bz], 0.0, TAU, 0.5);
        kit.cuboid(rec::MOULDING, [bx - 0.52, y1 + 0.2, bz - 0.52], [bx + 0.52, y1 + 0.34, bz + 0.52], &[], 0.5);
        for sz in [-1.0f64, 1.0] {
            let ring8: Vec<[f64; 2]> =
                (0..8).map(|k| [cos((k as f64 / 8.0) * TAU) * 0.13, sin((k as f64 / 8.0) * TAU) * 0.13]).collect();
            kit.sweep(
                rec::MOULDING,
                &ring8,
                &[[bx - 0.5, y1 + 0.1, bz + sz * 0.42], [bx + 0.5, y1 + 0.1, bz + sz * 0.42]],
                false,
                0.5,
            );
            for sx in [-1.0f64, 1.0] {
                let poly: Vec<[f64; 2]> = ring8.iter().map(|p| [bx + sx * 0.5, bz + sz * 0.42 + p[0]]).collect();
                kit.prism(rec::MOULDING, &poly, y1 + 0.1 - 0.001, y1 + 0.1, false, false, 0.5);
            }
        }
        return;
    }
    let tops: Vec<f64> = (0..n).map(|k| y1 + (eg_ground_hash(&[h * 1e6, k as f64]) - 0.6) * 0.35).collect();
    shaft_sides(kit, &ring, [bx, bz], y0, &tops, around);
    let nf = n as f64;
    for k in 0..n {
        let (p, q2) = (ring[k], ring[(k + 1) % n]);
        let kf = k as f64;
        kit.tri(
            rec::SHAFT,
            [p[0], tops[k], p[1]],
            [q2[0], tops[(k + 1) % n], q2[1]],
            [bx, y1 - 0.06, bz],
            Out::Dir(UP),
            [
                [(kf / nf) * around, tops[k] * S],
                [((kf + 1.0) / nf) * around, tops[(k + 1) % n] * S],
                [((kf + 0.5) / nf) * around, (y1 - 0.25) * S],
            ],
        );
    }
    if let Some(Fall { s, z, cx, y_s, z1 }) = fall {
        let mut at = z + 0.7;
        let mut k = 0usize;
        while k < 3 && at + 1.0 < z1 {
            let kf = k as f64;
            let len = 0.75 + 0.3 * eg_ground_hash(&[h * 1e5, kf]);
            let yaw = (eg_ground_hash(&[kf, h * 1e4]) - 0.5) * 0.5;
            let x0 = cx + s * 0.08 * kf;
            let p0 = dg(spec, x0 - (sin(yaw) * len) / 2.0, y_s + r - 0.02, at);
            let p1 = dg(spec, x0 + (sin(yaw) * len) / 2.0, y_s + r - 0.02, at + cos(yaw) * len);
            drum(kit, p0, p1, r - 0.02, 12, around);
            for (pp, dir) in [(p0, -1.0), (p1, 1.0)] {
                let ax = [(p1[0] - p0[0]) * dir, 0.0, (p1[2] - p0[2]) * dir];
                let corner = |j: usize| {
                    let a = (j as f64 / 12.0) * TAU;
                    let (sx, sz) = (cos(yaw), -sin(yaw));
                    [pp[0] + sx * cos(a) * (r - 0.02), pp[1] + sin(a) * (r - 0.02), pp[2] + sz * cos(a) * (r - 0.02)]
                };
                for i in 1..11 {
                    kit.tri(rec::SHAFT, corner(0), corner(i), corner(i + 1), Out::Dir(ax), TRI_UV);
                }
            }
            at += len + 0.15;
            k += 1;
        }
    }
}

/// EG_ROCK.
mod rock {
    pub const CELL: f64 = 1.4;
    pub const ROW: f64 = 1.0;
    pub const AMP: f64 = 0.6;
    pub const FLUSH: f64 = 0.45;
    pub const SHELL: f64 = 0.9;
    pub const BACK: f64 = 0.35;
}

fn round4(v: f64) -> f64 {
    round(v * 1e4) / 1e4
}

fn sort_f(v: &mut [f64]) {
    v.sort_by(|a, b| (a - b).partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal));
}

/// cavernRock: the Oblivion Caverns' rock, the passage's walls and vault as one cave pushed out by noise.
fn cavern_rock(spec: &HallSpec, q: &Passage, cuts: &[Vec<Cut>; 2], y_foot: f64, y_top: f64, piece: &mut Piece) {
    use rock::*;
    let w = q.half_w;
    let seed = (to_i32(spec.seed()) ^ to_i32(spec.hh() * 977.0)) as f64;
    let rows = 2f64.max(((y_top - y_foot) / ROW).ceil());
    let mut hs: Vec<f64> = (0..=rows as usize).map(|i| y_foot + ((y_top - y_foot) * i as f64) / rows).collect();
    for y in [q.y, q.yb()] {
        hs.push(y);
        hs.push(y + FLUSH);
    }
    for c in cuts.iter().flatten() {
        hs.push(c[2]);
        hs.push(c[3]);
    }
    let mut sorted: Vec<f64> =
        hs.iter().map(|&y| round4(y)).filter(|&y| y >= y_foot - 1e-6 && y <= y_top + 1e-6).collect();
    sort_f(&mut sorted);
    let ys: Vec<f64> =
        (0..sorted.len()).filter(|&i| i == 0 || sorted[i] - sorted[i - 1] > 0.05).map(|i| sorted[i]).collect();
    let mut sec: Vec<[f64; 4]> = ys.iter().map(|&y| [-w, y, -1.0, 0.0]).collect();
    for i in 1..10 {
        let a = PI * (1.0 - i as f64 / 10.0);
        sec.push([cos(a) * w, y_top + sin(a) * w, cos(a), sin(a)]);
    }
    for &y in ys.iter().rev() {
        sec.push([w, y, 1.0, 0.0]);
    }
    let l = q.z1 - q.z0;
    let cols = 2f64.max(round(l / CELL));
    let mut zz: Vec<f64> = (0..=cols as usize).map(|k| q.z0 + (l * k as f64) / cols).collect();
    zz.extend(cuts.iter().flatten().flat_map(|c| [c[0], c[1]]));
    let mut z_: Vec<f64> = zz.iter().map(|&z| round4(z)).collect();
    sort_f(&mut z_);
    z_.dedup();
    let noise = |a: f64, b: f64, c: f64| {
        let f = |x: f64, y: f64, s: f64| {
            let (xi, yi) = (x.floor(), y.floor());
            let (xf, yf) = (x - xi, y - yi);
            let sx = xf * xf * (3.0 - 2.0 * xf);
            let sy = yf * yf * (3.0 - 2.0 * yf);
            let hh = |i: f64, j: f64| eg_ground_hash(&[seed, s, xi + i, yi + j]);
            (hh(0.0, 0.0) * (1.0 - sx) + hh(1.0, 0.0) * sx) * (1.0 - sy)
                + (hh(0.0, 1.0) * (1.0 - sx) + hh(1.0, 1.0) * sx) * sy
        };
        0.65 * f(a / 2.2, b / 2.2, c) + 0.35 * f(a / 0.9, b / 0.9, c + 7.0)
    };
    let in_chasm = |z: f64| match (q.z_a, q.z_b) {
        (Some(za), Some(zb)) => z > za + 0.3 && z < zb - 0.3,
        _ => false,
    };
    let side_cuts = |side: f64| &cuts[if side < 0.0 { 0 } else { 1 }];
    let cut = |side: f64, z0: f64, z1: f64, y0: f64, y1: f64| {
        side_cuts(side).iter().any(|c| z0 >= c[0] - 1e-6 && z1 <= c[1] + 1e-6 && y0 >= c[2] - 1e-6 && y1 <= c[3] + 1e-6)
    };
    let on_edge = |side: f64, z: f64, y: f64| {
        side_cuts(side).iter().any(|c| z >= c[0] - 1e-6 && z <= c[1] + 1e-6 && y >= c[2] - 1e-6 && y <= c[3] + 1e-6)
    };
    let push_out = |p: [f64; 4], z: f64, i: usize| -> [f64; 2] {
        let wall_side = if p[3] == 0.0 { sign(p[0]) } else { 0.0 };
        let fy = eg_passage_floor_at(q, z);
        let mut d = AMP * noise(z * 1.0 + i as f64 * 0.37, p[1] + if wall_side > 0.0 { 100.0 } else { 0.0 }, 3.0);
        if wall_side != 0.0 && !in_chasm(z) && p[1] <= fy + FLUSH {
            d = 0.0;
        }
        if wall_side != 0.0 && on_edge(wall_side, z, p[1]) {
            d = 0.0;
        }
        if (z - q.z0).abs() < 1e-6 || (z - q.z1).abs() < 1e-6 {
            d *= 0.4;
        }
        [p[0] + p[2] * d, p[1] + p[3] * d]
    };
    let inner: Vec<Vec<[f64; 2]>> =
        z_.iter().map(|&z| sec.iter().enumerate().map(|(i, &p)| push_out(p, z, i)).collect()).collect();
    let sh_a = [PI, (3.0 * PI) / 4.0, PI / 2.0, PI / 4.0, 0.0];
    let sh = w + SHELL;
    let shell = |z: f64| -> Vec<[f64; 2]> {
        let mut v = vec![[-sh, y_foot]];
        for (i, &a) in sh_a.iter().enumerate() {
            let e = BACK * noise(z, i as f64 * 3.1, 11.0);
            v.push([cos(a) * (sh + e), y_top + sin(a) * (sh + e)]);
        }
        v.push([sh, y_foot]);
        v
    };
    let on_shell = |z: f64, p: [f64; 4]| -> [f64; 2] {
        let s = shell(z);
        if p[3] == 0.0 {
            let top = if p[0] < 0.0 { s[1] } else { s[5] };
            return [top[0], p[1]];
        }
        let a = atan2(p[1] - y_top, p[0]);
        let j = 3f64.min(((PI - a) / (PI / 4.0)).floor());
        let f = (PI - a) / (PI / 4.0) - j;
        let j = j as usize;
        [s[1 + j][0] + (s[2 + j][0] - s[1 + j][0]) * f, s[1 + j][1] + (s[2 + j][1] - s[1 + j][1]) * f]
    };
    let p_ = |xy: [f64; 2], z: f64| dg(spec, q.x + xy[0], xy[1], z);
    let bed = |a: f64, b: f64, z0: f64, z1: f64| [[z0 * S, a], [z1 * S, a], [z1 * S, b], [z0 * S, b]];
    let mut slice = |k0: usize, k1: usize| {
        piece(&mut |kit: &mut MeshKit| {
            for k in k0..k1 {
                let (za, zb) = (z_[k], z_[k + 1]);
                for i in 0..sec.len() - 1 {
                    let side = if sec[i][3] == 0.0 && sec[i + 1][3] == 0.0 { sign(sec[i][0]) } else { 0.0 };
                    if side != 0.0 && cut(side, za, zb, sec[i][1].min(sec[i + 1][1]), sec[i][1].max(sec[i + 1][1])) {
                        continue;
                    }
                    let up = sec[i + 1][1] >= sec[i][1];
                    let (vi, vj) = if up { (ROCK_BED[1], ROCK_BED[0]) } else { (ROCK_BED[0], ROCK_BED[1]) };
                    let ax = if side != 0.0 { [0.0, (sec[i][1] + sec[i + 1][1]) / 2.0] } else { [0.0, y_top] };
                    let (a, b, c, d) = (inner[k][i], inner[k + 1][i], inner[k + 1][i + 1], inner[k][i + 1]);
                    let cm = [(a[0] + c[0]) / 2.0, (a[1] + c[1]) / 2.0];
                    kit.quad(
                        R::ROOT,
                        p_(a, za),
                        p_(b, zb),
                        p_(c, zb),
                        p_(d, za),
                        Out::From(p_([2.0 * cm[0] - ax[0], 2.0 * cm[1] - ax[1]], (za + zb) / 2.0)),
                        bed(vi, vj, za, zb),
                    );
                }
                for i in [0, sec.len() - 1] {
                    let o = [sign(sec[i][0]) * sh, y_foot];
                    kit.quad(
                        R::ROOT,
                        p_(inner[k][i], za),
                        p_(o, za),
                        p_(o, zb),
                        p_(inner[k + 1][i], zb),
                        Out::Dir(DOWN),
                        QUAD_UV,
                    );
                }
            }
            let (z0, z1) = (z_[k0], z_[k1]);
            let (s0, s1) = (shell(z0), shell(z1));
            for i in 0..s0.len() - 1 {
                let wall_side = if i == 0 {
                    -1.0
                } else if i == s0.len() - 2 {
                    1.0
                } else {
                    0.0
                };
                let ax = [0.0, if wall_side != 0.0 { (s0[i][1] + s0[i + 1][1]) / 2.0 } else { y_top }];
                let cuts_here: Vec<Cut> = if wall_side != 0.0 {
                    side_cuts(wall_side).iter().filter(|g| g[1] > z0 + 1e-6 && g[0] < z1 - 1e-6).copied().collect()
                } else {
                    vec![]
                };
                if cuts_here.is_empty() {
                    kit.quad(
                        R::ROOT,
                        p_(s0[i], z0),
                        p_(s1[i], z1),
                        p_(s1[i + 1], z1),
                        p_(s0[i + 1], z0),
                        Out::From(p_(ax, (z0 + z1) / 2.0)),
                        bed(ROCK_BED[0], ROCK_BED[1], z0, z1),
                    );
                    continue;
                }
                let x = wall_side * sh;
                let mut rect = |za: f64, zb: f64, ya: f64, yb: f64| {
                    if zb - za > 1e-6 && yb - ya > 1e-6 {
                        kit.quad(
                            R::ROOT,
                            p_([x, ya], za),
                            p_([x, ya], zb),
                            p_([x, yb], zb),
                            p_([x, yb], za),
                            Out::Dir([wall_side, 0.0, 0.0]),
                            bed(ROCK_BED[1], ROCK_BED[0], za, zb),
                        );
                    }
                };
                let g = cuts_here[0];
                let (c0, c1) = (z0.max(g[0]), z1.min(g[1]));
                rect(z0, z1, y_foot, g[2]);
                rect(z0, z1, g[3], y_top);
                rect(z0, c0, g[2], g[3]);
                rect(c1, z1, g[2], g[3]);
            }
            for k in [k0, k1] {
                if !(k == 0 || k == z_.len() - 1) {
                    continue;
                }
                let z = z_[k];
                let dir = if k == 0 { [0.0, 0.0, -1.0] } else { [0.0, 0.0, 1.0] };
                for i in 0..sec.len() - 1 {
                    kit.quad(
                        R::ROOT,
                        p_(inner[k][i], z),
                        p_(inner[k][i + 1], z),
                        p_(on_shell(z, sec[i + 1]), z),
                        p_(on_shell(z, sec[i]), z),
                        Out::Dir(dir),
                        QUAD_UV,
                    );
                }
            }
        });
    };
    let mut k0 = 0;
    for k in 1..z_.len() {
        if z_[k] - z_[k0] >= 2.9 || k == z_.len() - 1 {
            slice(k0, k);
            k0 = k;
        }
    }
}

/// EG_THICKET.
mod thick {
    pub const PITCH: f64 = 2.5;
    pub const OUT: f64 = 1.25;
    pub const R: f64 = 0.42;
    pub const UNDER: f64 = 4.0;
    pub const OVER: f64 = 9.0;
}

/// thicket: the Gloam Thicket's black-glass trunks outside each wall.
fn thicket(spec: &HallSpec, q: &Passage, y_foot: f64, y_top: f64, piece: &mut Piece) {
    use thick::*;
    for s in [-1.0f64, 1.0] {
        let mut z = q.z0 + PITCH / 2.0;
        while z < q.z1 {
            let h = eg_ground_hash(&[spec.seed(), spec.hh(), round(z * 10.0), s * 3.0]);
            let x = q.x + s * (q.half_w + wall::THICK + OUT * (0.6 + 0.6 * h));
            let top = y_top + OVER * (0.6 + 0.8 * eg_ground_hash(&[h * 1e6, 2.0]));
            let lean = (eg_ground_hash(&[h * 1e6, 3.0]) - 0.5) * 2.4;
            let r0 = R * (0.75 + 0.5 * h);
            let path: Vec<V3> = [0.0, 0.35, 0.7, 1.0]
                .iter()
                .map(|&u| {
                    dg(spec, x + s * lean * u * u, y_foot - UNDER + (top - y_foot + UNDER) * u, z + lean * 0.3 * u * u)
                })
                .collect();
            piece(&mut |kit: &mut MeshKit| trunk(kit, R::ROOT, &path, &[r0, r0 * 0.78, r0 * 0.5, r0 * 0.18], 6));
            z += PITCH;
        }
    }
}

// ── THE CHAMBERS ────────────────────────────────────────────────────────────────────────────────────────────────

/// EG_ARCADE.
mod arcade {
    pub const SIDES: usize = 32;
    pub const PIER: f64 = 0.6;
    pub const THICK: f64 = 1.0;
    pub const BASE: f64 = 0.6;
    pub const SETBACK: f64 = 0.1;
    pub const BLIND: f64 = 0.18;
    pub const ENT: f64 = 0.6;
    pub const PARAPET: f64 = 1.0;
    pub const P_THICK: f64 = 0.5;
    pub const FOOT: f64 = 1.8;
    pub const M: usize = 6;
}

/// Whether the ring's side k of n is one of its two gaps.
fn ring_gap_side(k: usize, n: usize) -> bool {
    sin(((k as f64 + 0.5) / n as f64) * TAU).abs() < 0.2
}

/// egWalkGraph.js EG_RING_DOOR.w and RING_ALCOVE_LAW.
const RING_DOOR_W: f64 = 2.2;
const RING_DOOR_H: f64 = 2.8;
const RING_ALCOVE_LAW: f64 = 10.0;

/// egWalkGraph.js egRingSideWalls: what stands of chamber ring `d`'s side k of n (spans of 0..1 along it).
pub fn eg_ring_side_walls(spec: &HallSpec, d: &Deco, k: usize, n: usize) -> Vec<[f64; 2]> {
    let a0 = (k as f64 / n as f64) * TAU;
    let a1 = ((k as f64 + 1.0) / n as f64) * TAU;
    let mid = (a0 + a1) / 2.0;
    if sin(mid).abs() < 0.2 {
        return vec![];
    }
    let mut walls = vec![[0.0, 1.0]];
    if spec.law.or(spec.v).unwrap_or(0.0) < RING_ALCOVE_LAW {
        return walls;
    }
    let x0 = d.x + sin(a0) * d.r;
    let z0 = d.z + cos(a0) * d.r;
    let vx = d.x + sin(a1) * d.r - x0;
    let vz = d.z + cos(a1) * d.r - z0;
    let l = hypot(&[vx, vz]);
    for a in &spec.alcoves {
        if (a.y.unwrap_or(0.0) - d.y.unwrap_or(0.0)).abs() >= 1.0 || ((a.x - x0) * vz - (a.z - z0) * vx).abs() / l > 2.0
        {
            continue;
        }
        if let Some(frags) = &spec.frags {
            if !frags.iter().any(|f| f.cls == "chamber" && (f.x - d.x).abs() < 0.01 && a.z > f.z0 && a.z < f.z1) {
                continue;
            }
        }
        let t = ((a.x - x0) * vx + (a.z - z0) * vz) / (l * l);
        let h = RING_DOOR_W / 2.0 / l;
        if t + h <= 0.0 || t - h >= 1.0 {
            continue;
        }
        walls = walls
            .iter()
            .flat_map(|&[s0, s1]| [[s0, s1.min(t - h)], [s0.max(t + h), s1]])
            .filter(|w| w[1] - w[0] > 1e-3)
            .collect();
    }
    walls
}

/// egRingArcade: a chamber's ring wall as the academy's arcade, each bay a piece.
pub fn eg_ring_arcade(spec: &HallSpec, d: &Deco, band: i32, piece: &mut Piece) {
    use arcade::*;
    let n = SIDES;
    let y = d.y.unwrap_or(0.0);
    let h = d.h;
    let style = style_arch(band);
    let dd = THICK;
    let yb = y - BASE;
    let y_e = y + h - PARAPET - ENT;
    let y_p = y_e + ENT;
    let y_t = y + h;
    for k in 0..n {
        let walls = eg_ring_side_walls(spec, d, k, n);
        if walls.is_empty() {
            continue;
        }
        let a0 = (k as f64 / n as f64) * TAU;
        let a1 = ((k as f64 + 1.0) / n as f64) * TAU;
        let mid = (a0 + a1) / 2.0;
        let w0 = Frame::new(
            spec,
            d.x + sin(a0) * d.r,
            d.z + cos(a0) * d.r,
            d.x + sin(a1) * d.r,
            d.z + cos(a1) * d.r,
            -sin(mid),
            -cos(mid),
        );
        let g_a = !eg_ring_side_walls(spec, d, (k + n - 1) % n, n).iter().any(|w| w[1] == 1.0);
        let g_b = !eg_ring_side_walls(spec, d, (k + 1) % n, n).iter().any(|w| w[0] == 0.0);
        let w = w0.mitred(PI / n as f64, if g_a { 0.0 } else { 1.0 }, if g_b { 0.0 } else { 1.0 });
        let l = w0.l;
        let pw = PIER;
        if !(walls.len() == 1 && walls[0][0] == 0.0 && walls[0][1] == 1.0) {
            let y_d = y_e.min(y + RING_DOOR_H);
            let mut doors: Vec<[f64; 2]> = Vec::new();
            let mut at = 0.0;
            for &[s0, s1] in &walls {
                if s0 > at {
                    doors.push([at, s0]);
                }
                at = s1;
            }
            if at < 1.0 {
                doors.push([at, 1.0]);
            }
            piece(&mut |kit: &mut MeshKit| {
                for &[s0, s1] in &walls {
                    let (ta, tb) = (s0 * l, s1 * l);
                    rect_ty(kit, &w, R::WALL, 0.0, ta, yb, tb, y_t, w.inn);
                    rect_ty(kit, &w, R::WALL, dd, ta, yb, tb, y_t, w.out);
                    rect_dt(kit, &w, R::WALL, y_t, 0.0, ta, dd, tb, UP);
                    rect_dt(kit, &w, R::WALL, yb, 0.0, ta, dd, tb, DOWN);
                    if s0 > 0.0 {
                        rect_dy(kit, &w, R::WALL, ta, 0.0, yb, dd, y_d, w.back);
                    }
                    if s1 < 1.0 {
                        rect_dy(kit, &w, R::WALL, tb, 0.0, yb, dd, y_d, w.along);
                    }
                }
                for &[s0, s1] in &doors {
                    let (ta, tb) = (s0 * l, s1 * l);
                    rect_ty(kit, &w, R::WALL, 0.0, ta, y_d, tb, y_t, w.inn);
                    rect_ty(kit, &w, R::WALL, dd, ta, y_d, tb, y_t, w.out);
                    rect_dt(kit, &w, R::WALL, y_t, 0.0, ta, dd, tb, UP);
                    rect_dt(kit, &w, R::WALL, y_d, 0.0, ta, dd, tb, DOWN);
                }
            });
            continue;
        }
        let hw = (l - 2.0 * pw) / 2.0;
        let crown = y_e - 0.35;
        let spring = (y + 1.5).max(crown - eg_ground_arch_rise(style, hw));
        let hole = Hole { tc: l / 2.0, hw, sill: y, spring, curve: eg_arch_curve(style, hw, 0.0, M) };
        let open = k % 2 == 0;
        piece(&mut |kit: &mut MeshKit| {
            mould_ty(kit, &w, 0.0, 0.0, y_e, l, y_p, w.inn, mb::CAPITAL);
            rect_ty(kit, &w, R::WALL, 0.0, 0.0, y_p, l, y_t, w.inn);
            mould_dt(kit, &w, y_t, 0.0, 0.0, P_THICK, l, UP, mb::FILLET);
            rect_ty(kit, &w, R::WALL, P_THICK, 0.0, y_p, l, y_t, w.out);
            mould_dt(kit, &w, y_p, P_THICK, 0.0, dd, l, UP, mb::FILLET);
            mould_ty(kit, &w, dd, 0.0, y_e, l, y_p, w.out, mb::CAPITAL);
            rect_dt(kit, &w, R::WALL, yb, 0.0, 0.0, dd, l, DOWN);
            if !open {
                let blind = Hole { sill: y + 0.6, ..hole.clone() };
                let back = BLIND;
                let fd = 0.04;
                holed_face(kit, &w, R::WALL, fd, 0.0, l, yb, y_e, w.inn, Some(&blind));
                rect_dy(kit, &w, R::WALL, 0.0, 0.0, yb, fd, y_e, w.along);
                rect_dy(kit, &w, R::WALL, l, 0.0, yb, fd, y_e, w.back);
                reveal(kit, &w, R::WALL, fd, back, &blind, true);
                rect_ty(kit, &w, R::WALL, back, l / 2.0 - hw, blind.sill, l / 2.0 + hw, spring, w.inn);
                for i in 0..blind.curve.len() - 1 {
                    let (p, q) = (blind.curve[i], blind.curve[i + 1]);
                    kit.tri(
                        R::WALL,
                        w.at(back, spring, l / 2.0),
                        w.at(back, spring + p[1], l / 2.0 + p[0]),
                        w.at(back, spring + q[1], l / 2.0 + q[0]),
                        Out::Dir(w.inn),
                        [
                            [l / 4.0, spring * S],
                            [(l / 2.0 + p[0]) * S, (spring + p[1]) * S],
                            [(l / 2.0 + q[0]) * S, (spring + q[1]) * S],
                        ],
                    );
                }
                voussoir_ring(kit, &w, 0.0, 0.0, l / 2.0, hw, spring, style, 0.0, 0.32, M, w.inn, false);
                rect_ty(kit, &w, R::WALL, dd, 0.0, yb, l, y_e, w.out);
            } else {
                for (ta, tb) in [(0.0, pw), (pw, l - pw), (l - pw, l)] {
                    rect_ty(kit, &w, R::WALL, 0.0, ta, yb, tb, y, w.inn);
                }
                for (ta, tb) in [(0.0, pw), (l - pw, l)] {
                    rect_ty(kit, &w, R::WALL, 0.0, ta, y, tb, y_e, w.inn);
                }
                let sp = Hole { sill: spring, ..hole.clone() };
                holed_face(kit, &w, R::WALL, SETBACK, pw, l - pw, spring, y_e, w.inn, Some(&sp));
                rect_dy(kit, &w, R::WALL, pw, 0.0, spring, SETBACK, y_e, w.along);
                rect_dy(kit, &w, R::WALL, l - pw, 0.0, spring, SETBACK, y_e, w.back);
                voussoir_ring(kit, &w, 0.03, 0.03, l / 2.0, hw, spring, style, 0.0, 0.32, M, w.inn, false);
                let top = spring + eg_ground_arch_rise(style, hw);
                wbox(
                    kit,
                    &w,
                    R::VOUSSOIR,
                    0.0,
                    SETBACK,
                    top - 0.05,
                    y_e.min(top + 0.5),
                    l / 2.0 - 0.18,
                    l / 2.0 + 0.18,
                    &["in", "back", "along"],
                );
                reveal(kit, &w, R::WALL, 0.0, dd, &hole, true);
                holed_face(kit, &w, R::WALL, dd, 0.0, l, yb, y_e, w.out, Some(&hole));
                for (ta, tb) in [(0.08, pw - 0.04), (l - pw + 0.04, l - 0.08)] {
                    wbox(
                        kit,
                        &w0,
                        R::WALL,
                        0.12,
                        dd - 0.12,
                        yb - FOOT,
                        yb,
                        ta,
                        tb,
                        &["in", "out", "bottom", "back", "along"],
                    );
                }
            }
            if g_a {
                rect_dy(kit, &w, R::WALL, 0.0, 0.0, yb, dd, y_e, w.back);
                mould_dy(kit, &w, 0.0, 0.0, y_e, dd, y_p, w.back, mb::CAPITAL);
                rect_dy(kit, &w, R::WALL, 0.0, 0.0, y_p, P_THICK, y_t, w.back);
            }
            if g_b {
                rect_dy(kit, &w, R::WALL, l, 0.0, yb, dd, y_e, w.along);
                mould_dy(kit, &w, l, 0.0, y_e, dd, y_p, w.along, mb::CAPITAL);
                rect_dy(kit, &w, R::WALL, l, 0.0, y_p, P_THICK, y_t, w.along);
            }
        });
    }
}

/// egTierBenches: a pit's tiers, three stone benches stepping up and out from its ring.
pub fn eg_tier_benches(spec: &HallSpec, d: &Deco, piece: &mut Piece) {
    let n = 32;
    let y0 = d.y.unwrap_or(0.0) - 0.5;
    let step = d.h / 6.0;
    let deep = 1.2;
    let foot = 1.6;
    for k in 0..n {
        if ring_gap_side(k, n) {
            continue;
        }
        let a0 = (k as f64 / n as f64) * TAU;
        let a1 = ((k as f64 + 1.0) / n as f64) * TAU;
        let mid = (a0 + a1) / 2.0;
        let p = |r: f64, a: f64, yy: f64| dg(spec, d.x + sin(a) * r, yy, d.z + cos(a) * r);
        let in_w = [-sin(mid), 0.0, -cos(mid)];
        let riser = |kit: &mut MeshKit, rec: u32, r: f64, ya: f64, yb: f64, out: V3| {
            let arc = r * (a1 - a0);
            kit.quad(
                rec,
                p(r, a0, ya),
                p(r, a1, ya),
                p(r, a1, yb),
                p(r, a0, yb),
                Out::Dir(out),
                [[0.0, -ya * S], [arc * S, -ya * S], [arc * S, -yb * S], [0.0, -yb * S]],
            );
        };
        let tread = |kit: &mut MeshKit, rec: u32, ra: f64, rb: f64, yy: f64, out: V3| {
            kit.quad(
                rec,
                p(ra, a0, yy),
                p(ra, a1, yy),
                p(rb, a1, yy),
                p(rb, a0, yy),
                Out::Dir(out),
                [[0.0, 0.0], [ra * (a1 - a0) * S, 0.0], [rb * (a1 - a0) * S, (rb - ra) * S], [0.0, (rb - ra) * S]],
            );
        };
        piece(&mut |kit: &mut MeshKit| {
            riser(kit, R::WALL, d.r, y0 - foot, y0 + step, in_w);
            for s in 1..=3 {
                let sf = s as f64;
                let r0 = d.r + (sf - 1.0) * deep;
                let r1 = d.r + sf * deep;
                let yy = y0 + sf * step;
                if s > 1 {
                    riser(kit, R::WALL, r0, y0 + (sf - 1.0) * step, yy, in_w);
                }
                tread(kit, R::MOULDING, r0, r0 + 0.12, yy, UP);
                tread(kit, R::WALL, r0 + 0.12, r1, yy, UP);
            }
            riser(kit, R::WALL, d.r + 3.0 * deep, y0 - foot, y0 + 3.0 * step, neg(in_w));
            tread(kit, R::WALL, d.r, d.r + 3.0 * deep, y0 - foot, DOWN);
            for (a, g, dir) in [(a0, ring_gap_side((k + n - 1) % n, n), -1.0), (a1, ring_gap_side((k + 1) % n, n), 1.0)]
            {
                if !g {
                    continue;
                }
                let tang = [cos(a) * dir, 0.0, -sin(a) * dir];
                for s in 1..=3 {
                    let sf = s as f64;
                    let ra = d.r + (sf - 1.0) * deep;
                    let rb = d.r + 3.0 * deep;
                    let ya = y0 - foot;
                    let yb2 = y0 + 1f64.max(sf) * step;
                    let lo = if s == 1 { ya } else { y0 + (sf - 1.0) * step };
                    kit.quad(
                        R::WALL,
                        p(ra, a, lo),
                        p(rb, a, lo),
                        p(rb, a, yb2),
                        p(ra, a, yb2),
                        Out::Dir(tang),
                        QUAD_UV,
                    );
                }
            }
        });
    }
}

/// egLongWalls: a chamber's long walls (the Forge Gut's), the academy's wall with a coping.
pub fn eg_long_walls(spec: &HallSpec, d: &Deco, band: i32, piece: &mut Piece) {
    let y = d.y.unwrap_or(0.0);
    let y_top = y + d.h;
    let style = style_arch(band);
    let grid = eg_passage_grid(d.z0, d.z1, (wall::PITCH * 4.0) / 3.0);
    let yb_at = |_: f64| y;
    for s in [-1.0f64, 1.0] {
        let wf = Frame::new(spec, d.x + s * d.hw, 0.0, d.x + s * d.hw, 1.0, -s, 0.0);
        academy_wall(
            &wf,
            &WallOpts {
                t0: d.z0,
                t1: d.z1,
                y_foot: y - 1.6,
                yb_at: &yb_at,
                y_top,
                style,
                pil: eg_pilasters(d.z0, d.z1, &grid),
                vault: false,
                ends: [Some([y - 1.6, y_top]), Some([y - 1.6, y_top])],
                crown: "coping",
                bay: None,
            },
            piece,
        );
    }
}

/// egChokeArch: a chokepoint's arch: its two arms dressed in the collider's boxes, a voussoir arch over the gap.
pub fn eg_choke_arch(spec: &HallSpec, d: &Deco, piece: &mut Piece) {
    let y = d.y.unwrap_or(0.0);
    let top = y + d.h;
    let half = d.w / 2.0;
    for s in [-1.0f64, 1.0] {
        let xa = d.x + s * half;
        let xb = d.x + s * (d.r + 1.0);
        let (x0, x1) = (xa.min(xb), xa.max(xb));
        for f in [-1.0f64, 1.0] {
            let w = Frame::new(spec, x0, d.z + f * 0.4, x1, d.z + f * 0.4, 0.0, f);
            let l = x1 - x0;
            piece(&mut |kit: &mut MeshKit| {
                let n = 1f64.max(round(l / 3.0));
                let step = l / n;
                for i in 0..=n as usize {
                    let fi = i as f64;
                    let t0 = 0f64.max(fi * step - 0.3);
                    let t1 = l.min(fi * step + 0.3);
                    rect_ty(kit, &w, R::WALL, 0.0, t0, y - 0.5, t1, top, w.inn);
                }
                for i in 0..n as usize {
                    let fi = i as f64;
                    let ta = fi * step + 0.3;
                    let tb = (fi + 1.0) * step - 0.3;
                    rect_ty(kit, &w, R::WALL, 0.0, ta, y - 0.5, tb, y + 0.5, w.inn);
                    rect_ty(kit, &w, R::WALL, 0.0, ta, top - 0.6, tb, top, w.inn);
                    rect_ty(kit, &w, R::WALL, 0.12, ta, y + 0.5, tb, top - 0.6, w.inn);
                    rect_dy(kit, &w, R::WALL, ta, 0.0, y + 0.5, 0.12, top - 0.6, w.along);
                    rect_dy(kit, &w, R::WALL, tb, 0.0, y + 0.5, 0.12, top - 0.6, w.back);
                    mould_dt(kit, &w, y + 0.5, 0.0, ta, 0.12, tb, UP, mb::FILLET);
                    mould_dt(kit, &w, top - 0.6, 0.0, ta, 0.12, tb, DOWN, mb::FILLET);
                }
                mould_dt(kit, &w, top, 0.0, 0.0, 0.4, l, UP, mb::FILLET);
            });
        }
        let w_end = Frame::new(spec, xa, d.z - 0.4, xa, d.z + 0.4, -s, 0.0);
        let w_out = Frame::new(spec, xb, d.z - 0.4, xb, d.z + 0.4, s, 0.0);
        piece(&mut |kit: &mut MeshKit| {
            rect_ty(kit, &w_end, R::WALL, 0.0, 0.0, y - 0.5, 0.8, top, w_end.inn);
            rect_ty(kit, &w_out, R::WALL, 0.0, 0.0, y - 0.5, 0.8, top, w_out.inn);
            rect_dt(kit, &w_end, R::WALL, y - 0.5, 0.0, 0.0, (xb - xa).abs(), 0.8, DOWN);
        });
    }
    let sp = top - 1.0;
    let ring = 0.7;
    let ext = eg_arch_curve("round", half, ring, 8);
    let crown = sp + half + ring;
    let attic = crown + 0.6;
    piece(&mut |kit: &mut MeshKit| {
        for f in [-1.0f64, 1.0] {
            let w = Frame::new(spec, d.x - half - ring, d.z + f * 0.4, d.x + half + ring, d.z + f * 0.4, 0.0, f);
            let tc = half + ring;
            voussoir_ring(kit, &w, 0.0, 0.0, tc, half, sp, "round", 0.0, ring, 8, w.inn, false);
            let h = Hole { tc, hw: half + ring, sill: sp, spring: sp, curve: ext.clone() };
            holed_face(kit, &w, R::WALL, 0.0, 0.0, 2.0 * tc, sp, attic, w.inn, Some(&h));
            mould_ty(kit, &w, 0.0, -0.2, attic, 2.0 * tc + 0.2, attic + 0.4, w.inn, mb::CAPITAL);
            wbox(
                kit,
                &w,
                R::VOUSSOIR,
                -0.08,
                0.0,
                crown - ring - 0.05,
                crown + 0.25,
                tc - 0.22,
                tc + 0.22,
                &["in", "top", "back", "along"],
            );
        }
        let wm = Frame::new(spec, d.x - half - ring, d.z - 0.4, d.x + half + ring, d.z - 0.4, 0.0, 1.0);
        let h = Hole { tc: half + ring, hw: half, sill: sp, spring: sp, curve: eg_arch_curve("round", half, 0.0, 8) };
        reveal(kit, &wm, R::VOUSSOIR, -0.8, 0.0, &h, false);
        mould_dt(kit, &wm, attic + 0.4, -0.8, -0.2, 0.0, 2.0 * (half + ring) + 0.2, UP, mb::FILLET);
    });
}

// ── THE DOOR ────────────────────────────────────────────────────────────────────────────────────────────────────

/// EG_DOORWAY.
mod doorway {
    pub const PLINTH: f64 = 0.55;
    pub const BASE: f64 = 0.15;
    pub const INSET: f64 = 0.05;
    pub const CAP: f64 = 0.4;
    pub const KEY: f64 = 0.34;
    pub const ENT: f64 = 0.55;
    pub const PED: f64 = 0.75;
}

/// sigilOutline: the band's sigil on a keystone's face, a polygon about the face's centre.
fn sigil_outline(sigil: &str, r: f64) -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    if sigil == "gem" {
        for k in 0..8 {
            out.push(polar(r, PI / 2.0 + (k as f64 * TAU) / 8.0));
        }
    } else if sigil == "crescent" {
        let (rc, off, rb) = (r, 0.4 * r, 0.82 * r);
        for k in 0..=12 {
            let a = -PI / 4.0 - (k as f64 / 12.0) * 1.5 * PI;
            out.push(polar(rc, a + PI));
        }
        for k in (1..=11).rev() {
            let a = -PI / 4.0 - (k as f64 / 12.0) * 1.5 * PI + PI;
            let u = [cos(a), sin(a)];
            let ub = u[1] * off;
            let t2 = ub + (ub * ub - off * off + rb * rb).max(0.0).sqrt();
            out.push([u[0] * t2.min(rc), u[1] * t2.min(rc)]);
        }
    } else {
        let m = if sigil == "dagon" { 6 } else { 8 };
        for k in 0..2 * m {
            let a = PI / 2.0 + (k as f64 * PI) / m as f64;
            let rr =
                if k % 2 == 1 { 0.38 * r } else { (if sigil == "dagon" && (k / 2) % 2 == 1 { 0.6 } else { 1.0 }) * r };
            out.push(polar(rr, a));
        }
    }
    out
}

/// egDoorway: the end plate's door: two pilasters on plinths, a round arch with a keystone carrying the band's sigil,
/// an entablature and a pediment.
pub fn eg_doorway(spec: &HallSpec, d: &Disc, door: Door, band: i32, piece: &mut Piece) {
    use doorway::*;
    let y = d.y.unwrap_or(f64::NAN);
    let hp = door.post / 2.0;
    let p = |x: f64, yy: f64, z: f64| dg(spec, d.x + x, yy, d.z + z);
    let yc = y + door.h;
    for s in [-1.0f64, 1.0] {
        piece(&mut |kit: &mut MeshKit| {
            let cx = s * door.half_w;
            let mut bx = |rec: u32, w: f64, y0: f64, y1: f64, skip: &[&str]| {
                kit.cuboid(rec, p(cx - w, y0, -w), p(cx + w, y1, w), skip, 0.5);
            };
            bx(R::MOULDING, hp, y, y + PLINTH, &["bottom"]);
            bx(R::MOULDING, hp - 0.02, y + PLINTH, y + PLINTH + BASE, &["bottom", "top"]);
            rect_dt0(kit, &p, cx, hp, hp - 0.02, y + PLINTH);
            kit.cuboid(
                R::SHAFT,
                p(cx - (hp - INSET), y + PLINTH + BASE, -(hp - INSET)),
                p(cx + (hp - INSET), yc - CAP, hp - INSET),
                &["bottom", "top"],
                0.5,
            );
            kit.cuboid(R::MOULDING, p(cx - hp, yc - CAP, -hp), p(cx + hp, yc, hp), &[], 0.5);
        });
    }
    let sigil = style_sigil(band);
    let ri = door.half_w - hp;
    let ro = door.half_w + hp;
    let crown = yc + ro;
    let ent = crown + 0.1;
    piece(&mut |kit: &mut MeshKit| {
        for f in [-1.0f64, 1.0] {
            let w = Frame::new(spec, d.x - ro, d.z + f * hp, d.x + ro, d.z + f * hp, 0.0, f);
            voussoir_ring(kit, &w, 0.0, 0.0, ro, ri, yc, "round", 0.0, ro - ri, 6, w.inn, false);
            let h = Hole { tc: ro, hw: ro, sill: yc, spring: yc, curve: eg_arch_curve("round", ro, 0.0, 6) };
            holed_face(kit, &w, R::WALL, 0.0, 0.0, 2.0 * ro, yc, ent, w.inn, Some(&h));
            wbox(
                kit,
                &w,
                R::VOUSSOIR,
                -0.07,
                0.0,
                yc + ri - 0.06,
                crown + 0.22,
                ro - KEY / 2.0,
                ro + KEY / 2.0,
                &["in", "back", "along"],
            );
            let sc = [ro, (yc + ri - 0.06 + crown + 0.22) / 2.0];
            let outline = sigil_outline(sigil, 0.13);
            for i in 0..outline.len() {
                let (a, b) = (outline[i], outline[(i + 1) % outline.len()]);
                kit.tri(
                    R::METAL,
                    w.at(-0.085, sc[1], sc[0]),
                    w.at(-0.085, sc[1] + a[1], sc[0] + a[0]),
                    w.at(-0.085, sc[1] + b[1], sc[0] + b[0]),
                    Out::Dir(w.inn),
                    TRI_UV,
                );
            }
        }
        let wm = Frame::new(spec, d.x - ro, d.z - hp, d.x + ro, d.z - hp, 0.0, 1.0);
        let h = Hole { tc: ro, hw: ri, sill: yc, spring: yc, curve: eg_arch_curve("round", ri, 0.0, 6) };
        reveal(kit, &wm, R::VOUSSOIR, -2.0 * hp, 0.0, &h, false);
        let e0 = p(-ro - 0.25, ent, -hp - 0.08);
        let e1 = p(ro + 0.25, ent + ENT, hp + 0.08);
        kit.cuboid(R::MOULDING, e0, e1, &[], 0.5);
        let pk = ent + ENT + PED;
        let l = ro + 0.25;
        for f in [-1.0f64, 1.0] {
            kit.tri(
                R::WALL,
                p(-l, ent + ENT, f * (hp + 0.02)),
                p(l, ent + ENT, f * (hp + 0.02)),
                p(0.0, pk, f * (hp + 0.02)),
                Out::Dir([0.0, 0.0, f]),
                TRI_UV,
            );
        }
        for sx in [-1.0f64, 1.0] {
            kit.quad(
                R::MOULDING,
                p(sx * (l + 0.06), ent + ENT - 0.02, -hp - 0.1),
                p(0.0, pk + 0.06, -hp - 0.1),
                p(0.0, pk + 0.06, hp + 0.1),
                p(sx * (l + 0.06), ent + ENT - 0.02, hp + 0.1),
                Out::Dir([sx, 1.4, 0.0]),
                QUAD_UV,
            );
        }
    });
}

/// rectDT0: the ledge a post's base leaves on its plinth.
fn rect_dt0(kit: &mut MeshKit, p: &dyn Fn(f64, f64, f64) -> V3, cx: f64, w0: f64, w1: f64, yy: f64) {
    let quads = [
        [[-w0, -w0], [w0, -w0], [w1, -w1], [-w1, -w1]],
        [[w0, -w0], [w0, w0], [w1, w1], [w1, -w1]],
        [[w0, w0], [-w0, w0], [-w1, w1], [w1, w1]],
        [[-w0, w0], [-w0, -w0], [-w1, -w1], [-w1, w1]],
    ];
    for [a, b, c, e] in quads {
        kit.quad(
            R::MOULDING,
            p(cx + a[0], yy, a[1]),
            p(cx + b[0], yy, b[1]),
            p(cx + c[0], yy, c[1]),
            p(cx + e[0], yy, e[1]),
            Out::Dir(UP),
            QUAD_UV,
        );
    }
}

// ── THE VIGNETTES ───────────────────────────────────────────────────────────────────────────────────────────────

/// egVignette: a vignette at its footprint, inside its collider's box.
pub fn eg_vignette(kit: &mut MeshKit, spec: &HallSpec, v: &Vignette) {
    let p = |x: f64, yy: f64, z: f64| dg(spec, v.x + x, v.y + yy, v.z + z);
    #[allow(clippy::too_many_arguments)]
    fn bx(
        kit: &mut MeshKit,
        p: &dyn Fn(f64, f64, f64) -> V3,
        rec: u32,
        x0: f64,
        y0: f64,
        z0: f64,
        x1: f64,
        y1: f64,
        z1: f64,
        skip: &[&str],
    ) {
        kit.cuboid(rec, p(x0, y0, z0), p(x1, y1, z1), skip, 0.5);
    }
    let rod = |kit: &mut MeshKit, rec: u32, a: V3, b: V3, r: f64| {
        let sides = 6;
        let ring: Vec<[f64; 2]> = (0..sides)
            .map(|k| [cos((k as f64 / sides as f64) * TAU) * r, sin((k as f64 / sides as f64) * TAU) * r])
            .collect();
        kit.sweep(rec, &ring, &[p(a[0], a[1], a[2]), p(b[0], b[1], b[2])], false, 0.5);
    };
    let bt: &[&str] = &["bottom"];
    let lectern = |kit: &mut MeshKit, z: f64, lean: f64| {
        bx(kit, &p, R::METAL, -0.2, 0.0, z - 0.16, 0.2, 0.08, z + 0.16, bt);
        bx(kit, &p, R::WALL, -0.06, 0.08, z - 0.06, 0.06, 0.95, z + 0.06, bt);
        let (yy, w, dz) = (0.95, 0.24, 0.2);
        kit.quad(
            R::METAL,
            p(-w, yy, z - dz),
            p(w, yy, z - dz),
            p(w, yy + 0.22 + lean, z + dz),
            p(-w, yy + 0.22 + lean, z + dz),
            Out::Dir([0.0, 1.0, -0.4]),
            QUAD_UV,
        );
        kit.quad(
            R::METAL,
            p(-w, yy - 0.04, z - dz),
            p(w, yy - 0.04, z - dz),
            p(w, yy + 0.18 + lean, z + dz),
            p(-w, yy + 0.18 + lean, z + dz),
            Out::Dir([0.0, -1.0, 0.4]),
            QUAD_UV,
        );
    };
    match v.t.as_str() {
        "barricade" => {
            lectern(kit, -0.6, 0.0);
            lectern(kit, 0.15, 0.04);
            bx(kit, &p, R::METAL, -0.3, 0.0, 0.55, 0.3, 0.22, 0.95, bt);
            bx(kit, &p, R::WALL, -0.36, 0.05, 0.62, 0.05, 0.17, 0.92, bt);
            kit.quad(
                R::METAL,
                p(-0.36, 0.95, -0.95),
                p(0.36, 0.95, -0.95),
                p(0.36, 1.2, 0.98),
                p(-0.36, 1.2, 0.98),
                Out::Dir(UP),
                QUAD_UV,
            );
            kit.quad(
                R::METAL,
                p(-0.36, 0.9, -0.95),
                p(0.36, 0.9, -0.95),
                p(0.36, 1.15, 0.98),
                p(-0.36, 1.15, 0.98),
                Out::Dir(DOWN),
                QUAD_UV,
            );
        }
        "staves" => {
            for z in [-0.8, 0.8] {
                bx(kit, &p, R::METAL, -0.05, 0.0, z - 0.05, 0.05, 1.2, z + 0.05, bt);
            }
            for yy in [0.3, 0.95] {
                bx(kit, &p, R::METAL, -0.04, yy, -0.8, 0.04, yy + 0.06, 0.8, &[]);
            }
            for k in 0..5 {
                let kf = k as f64;
                let z = -0.6 + kf * 0.3;
                let broken = k % 2 == 1;
                let top = if broken { 0.55 + 0.1 * kf } else { 1.3 };
                rod(kit, R::WALL, [0.25, 0.025, z], [-0.08, top, z + 0.05], 0.025);
                if !broken {
                    bx(kit, &p, R::METAL, -0.14, top - 0.02, z - 0.04, -0.02, top + 0.08, z + 0.1, &[]);
                }
            }
            rod(kit, R::WALL, [0.3, 0.03, -0.9], [-0.3, 0.06, -0.2], 0.025);
        }
        "shrine" => {
            bx(kit, &p, R::WALL, -0.4, 0.0, -0.4, 0.4, 0.2, 0.4, bt);
            bx(kit, &p, R::WALL, -0.32, 0.2, -0.32, 0.32, 0.75, 0.32, bt);
            bx(kit, &p, R::WALL, -0.36, 0.75, -0.36, 0.36, 0.85, 0.36, &[]);
            let c = p(0.0, 0.0, 0.0);
            kit.lathe(R::METAL, &[[0.08, 0.85], [0.22, 0.95], [0.26, 1.08], [0.2, 1.1]], 8, c, 0.0, TAU, 0.5);
            kit.lathe(R::MOLTEN, &[[0.2, 1.1], [0.12, 1.16], [0.0, 1.18]], 8, c, 0.0, TAU, 0.5);
            for sx in [-1.0f64, 1.0] {
                for sz in [-1.0f64, 1.0] {
                    let base = [sx * 0.3, 0.85, sz * 0.3];
                    let tip = p(sx * 0.38, 1.35, sz * 0.38);
                    let out = Out::Dir([sx, 0.2, sz]);
                    kit.tri(
                        R::METAL,
                        p(base[0] - 0.05, base[1], base[2]),
                        p(base[0] + 0.05, base[1], base[2]),
                        tip,
                        out,
                        TRI_UV,
                    );
                    kit.tri(
                        R::METAL,
                        p(base[0], base[1], base[2] - 0.05),
                        p(base[0], base[1], base[2] + 0.05),
                        tip,
                        out,
                        TRI_UV,
                    );
                }
            }
        }
        "shelf" => {
            bx(kit, &p, R::METAL, -0.38, 0.0, -0.98, 0.38, 0.08, 0.98, bt);
            for z in [-0.98, -0.5, 0.0, 0.5, 0.92] {
                bx(kit, &p, R::METAL, -0.38, 0.08, z, 0.38, 0.42, z + 0.06, bt);
            }
            for x in [-0.38, 0.32] {
                bx(kit, &p, R::METAL, x, 0.08, -0.98, x + 0.06, 0.42, 0.98, bt);
            }
            for k in 0..6 {
                let kf = k as f64;
                let z = -0.85 + kf * 0.3;
                let h = eg_ground_hash(&[spec.seed(), round(v.z * 10.0), kf]);
                let rec = if h > 0.7 { R::METAL } else { R::ROOT };
                bx(kit, &p, rec, -0.3 + h * 0.2, 0.08, z, -0.06 + h * 0.2, 0.16 + 0.1 * h, z + 0.18, bt);
            }
        }
        _ => {
            for z in [-0.8, 0.8] {
                bx(kit, &p, R::METAL, -0.18, 0.0, z - 0.08, 0.18, 1.35, z + 0.08, bt);
            }
            for yy in [0.45, 0.85, 1.25] {
                bx(kit, &p, R::METAL, -0.05, yy, -0.75, 0.05, yy + 0.06, 0.75, &[]);
            }
            for k in 0..4 {
                let z = -0.5 + k as f64 * 0.33;
                bx(kit, &p, R::METAL, -0.02, 0.15, z - 0.03, 0.02, 1.3, z + 0.03, &[]);
                if k % 2 == 0 {
                    bx(kit, &p, R::METAL, -0.1, 1.0, z - 0.02, 0.1, 1.06, z + 0.02, &[]);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_is_the_js_hash() {
        // egGroundHash(0) and (1, 2, 3) as V8 gives them.
        assert_eq!(to_i32(4294967297.0), 1);
        assert_eq!(to_i32(-1.0), -1);
        assert!((0.0..1.0).contains(&eg_ground_hash(&[1.0, 2.0, 3.0])));
    }

    #[test]
    fn grid_ends_flush() {
        let g = eg_passage_grid(0.0, 9.0, 3.0);
        assert_eq!(g, vec![0.35, 3.0, 6.0, 8.65]);
    }
}
