//! The blood atlas (src/combat/blood/bloodArt.js `atlasBuilder`, `pickCell`): one seeded sheet of white ink under the
//! blood's tint, one row a kind (pool, spatter, streak, drip, print) and the variants across it. Each texel's alpha is
//! the mark's coverage and its grey how much blood stands there. The screen's drops (bloodScreen.js) draw its spatter
//! cells; the world's marks draw the rest. The same seed draws the same sheet to the byte as the JS.

use dfo_js::round;
use std::f64::consts::{PI, TAU};
use std::sync::OnceLock;

/// `ATLAS_SIZE`: the sheet's width, texels.
pub const ATLAS_SIZE: usize = 1024;
/// `ATLAS_CELLS`: cells across a row.
pub const ATLAS_CELLS: usize = 8;
/// `ATLAS_KINDS`: the kinds, one row each.
pub const ATLAS_KINDS: [&str; 5] = ["pool", "spatter", "streak", "drip", "print"];
/// The sheet's seed (`atlasBuilder`'s default).
pub const ATLAS_SEED: u32 = 0x5eed;
/// `BLOOD_BASE`: fresh blood's colour, the tint the white ink is drawn under.
pub const BLOOD_BASE: [f64; 3] = [0.47, 0.04, 0.032];
/// `NOISE_SIZE`: the noise lattice's side (it wraps).
pub const NOISE_SIZE: usize = 64;
/// `INK_DEPTH`: how much the ink darkens where the blood stands deepest.
pub const INK_DEPTH: f64 = 0.18;
/// `EDGE_ROUGH`: the noise on an edge, in cell units.
const EDGE_ROUGH: f64 = 0.07;
/// `ROUGH_REACH`: how far outside a shape's body the warp and the edge noise reach.
const ROUGH_REACH: f64 = 0.2;
/// `INSIDE`: a primitive stays inside the cell's clear border.
const INSIDE: f64 = 0.86;
/// The clear border each cell keeps, texels.
const BORDER: usize = 2;

/// `mulberry32(seed)`: the seeded stream the sheet is drawn from.
pub fn mulberry32(seed: u32) -> impl FnMut() -> f64 {
    let mut a = seed;
    move || {
        a = a.wrapping_add(0x6d2b_79f5);
        let mut t = a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

fn smooth(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn len(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}

/// `smin`: two distances melted together over `k`.
pub fn smin(a: f64, b: f64, k: f64) -> f64 {
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    b + (a - b) * h - k * h * (1.0 - h)
}

/// `taperDist`: the distance to a run from `(ax, ay)` at half-width `ra` to `(bx, by)` at `rb`.
#[allow(clippy::too_many_arguments)]
pub fn taper_dist(x: f64, y: f64, ax: f64, ay: f64, ra: f64, bx: f64, by: f64, rb: f64) -> f64 {
    let (dx, dy) = (bx - ax, by - ay);
    let len2 = dx * dx + dy * dy;
    let t = if len2 > 0.0 { (((x - ax) * dx + (y - ay) * dy) / len2).clamp(0.0, 1.0) } else { 0.0 };
    len(x - (ax + dx * t), y - (ay + dy * t)) - (ra + (rb - ra) * t)
}

/// `gaussOf(u1, u2)`: a normal deviate from two uniforms.
pub fn gauss_of(u1: f64, u2: f64) -> f64 {
    (-2.0 * (1.0 - u1).max(1e-6).ln()).sqrt() * (TAU * u2).cos()
}

fn clamp_in(v: f64, r: f64) -> f64 {
    v.min(INSIDE - r).max(-INSIDE + r)
}

/// `bloodNoise(rng)`: a seeded value-noise lattice (its samples held as 32-bit floats, as the JS's Float32Array).
pub struct Noise {
    g: Vec<f32>,
}

impl Noise {
    pub fn new(rng: &mut dyn FnMut() -> f64) -> Noise {
        Noise { g: (0..NOISE_SIZE * NOISE_SIZE).map(|_| (rng() * 2.0 - 1.0) as f32).collect() }
    }

    /// `n(x, y)`: smooth noise in about -1..1.
    pub fn n(&self, x: f64, y: f64) -> f64 {
        let m = NOISE_SIZE as i64 - 1;
        let (ix, iy) = (x.floor(), y.floor());
        let (fx, fy) = (x - ix, y - iy);
        let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
        let (ix, iy) = (ix as i64, iy as i64);
        let (x0, x1) = ((ix & m) as usize, ((ix + 1) & m) as usize);
        let (y0, y1) = ((iy & m) as usize * NOISE_SIZE, ((iy + 1) & m) as usize * NOISE_SIZE);
        let g = |i: usize| f64::from(self.g[i]);
        let a = g(y0 + x0) + (g(y0 + x1) - g(y0 + x0)) * sx;
        let b = g(y1 + x0) + (g(y1 + x1) - g(y1 + x0)) * sx;
        a + (b - a) * sy
    }

    /// `fbm(x, y, octaves)`: the noise summed over octaves.
    pub fn fbm(&self, x: f64, y: f64, octaves: u32) -> f64 {
        let (mut sum, mut amp, mut norm, mut f) = (0.0, 1.0, 0.0, 1.0);
        for o in 0..octaves {
            let o = f64::from(o);
            sum += self.n(x * f + o * 17.3, y * f - o * 9.1) * amp;
            norm += amp;
            amp *= 0.5;
            f *= 2.03;
        }
        sum / norm
    }
}

/// `fromField`: coverage from the field's edge, depth from how far inside it.
fn from_field(sdf: f64, reach: f64, aa: f64) -> (f64, f64) {
    let a = if sdf >= aa { 0.0 } else { 1.0 - smooth(-aa, aa, sdf) };
    let depth = if sdf >= 0.0 { 0.0 } else { (-sdf / reach).min(1.0).powf(0.8) };
    (a, depth)
}

/// `roughen`: the edge's grain, a warp and an edge offset.
fn roughen(noise: &Noise, ox: f64, oy: f64) -> impl Fn(f64, f64) -> (f64, f64, f64) + '_ {
    move |x, y| {
        let wx = x + 0.09 * noise.fbm(x * 2.1 + ox, y * 2.1 + oy, 2);
        let wy = y + 0.09 * noise.fbm(x * 2.1 + oy + 31.7, y * 2.1 + ox - 12.4, 2);
        (wx, wy, EDGE_ROUGH * noise.fbm(wx * 4.3 + ox, wy * 4.3 + oy, 3))
    }
}

/// A tapered run with its bounding circle (`bound`).
struct Run {
    ax: f64,
    ay: f64,
    ra: f64,
    bx: f64,
    by: f64,
    rb: f64,
    cx: f64,
    cy: f64,
    br: f64,
}

impl Run {
    fn new(ax: f64, ay: f64, ra: f64, bx: f64, by: f64, rb: f64) -> Run {
        let br = len(bx - ax, by - ay) / 2.0 + ra.max(rb);
        Run { ax, ay, ra, bx, by, rb, cx: (ax + bx) / 2.0, cy: (ay + by) / 2.0, br }
    }

    /// `meltRun`: the run melted into `d` over `k`, skipped when it is far.
    fn melt(&self, d: f64, x: f64, y: f64, k: f64) -> f64 {
        if len(x - self.cx, y - self.cy) - self.br > d + k {
            return d;
        }
        smin(d, taper_dist(x, y, self.ax, self.ay, self.ra, self.bx, self.by, self.rb), k)
    }
}

/// A circle: centre and radius.
#[derive(Clone, Copy)]
struct Disc {
    x: f64,
    y: f64,
    r: f64,
}

type Field<'a> = Box<dyn Fn(f64, f64) -> (f64, f64) + 'a>;
type Rng<'r> = &'r mut dyn FnMut() -> f64;

fn n_of(rng: Rng, base: f64, spread: f64) -> usize {
    (base + (rng() * spread).floor()) as usize
}

fn pool_field<'a>(rng: Rng, noise: &'a Noise) -> Field<'a> {
    let (ox, oy) = (rng() * 64.0, rng() * 64.0);
    let rough = roughen(noise, ox, oy);
    let main = Disc { x: (rng() - 0.5) * 0.12, y: (rng() - 0.5) * 0.12, r: 0.38 + rng() * 0.1 };
    let lobes: Vec<Disc> = (0..n_of(rng, 2.0, 4.0))
        .map(|_| {
            let (ang, d, r) = (rng() * TAU, 0.22 + rng() * 0.22, 0.14 + rng() * 0.15);
            Disc { x: clamp_in(main.x + ang.cos() * d, r), y: clamp_in(main.y + ang.sin() * d, r), r }
        })
        .collect();
    let fingers: Vec<Run> = (0..n_of(rng, 0.0, 3.0))
        .map(|_| {
            let (ang, from) = (rng() * TAU, main.r * 0.7);
            let to = main.r + 0.18 + rng() * 0.2;
            let (ax, ay) = (main.x + ang.cos() * from, main.y + ang.sin() * from);
            let ra = 0.07 + rng() * 0.04;
            let (bx, by) = (clamp_in(main.x + ang.cos() * to, 0.03), clamp_in(main.y + ang.sin() * to, 0.03));
            Run::new(ax, ay, ra, bx, by, 0.015 + rng() * 0.02)
        })
        .collect();
    let side = rng() * TAU;
    let sats: Vec<Disc> = (0..n_of(rng, 3.0, 8.0))
        .map(|_| {
            let ang = side + gauss_of(rng(), rng()) * 0.9;
            let (d, r) = (0.6 + rng() * 0.26, 0.015 + rng().powf(2.0) * 0.05);
            Disc { x: clamp_in(ang.cos() * d, r), y: clamp_in(ang.sin() * d, r), r }
        })
        .collect();
    let body = move |wx: f64, wy: f64| {
        let mut d = len(wx - main.x, wy - main.y) - main.r;
        for l in &lobes {
            d = smin(d, len(wx - l.x, wy - l.y) - l.r, 0.12);
        }
        for f in &fingers {
            d = f.melt(d, wx, wy, 0.06);
        }
        d
    };
    Box::new(move |x, y| {
        let mut d = body(x, y);
        if d < ROUGH_REACH {
            let (wx, wy, edge) = rough(x, y);
            d = body(wx, wy) + edge;
        }
        for s in &sats {
            d = d.min(len(x - s.x, y - s.y) - s.r);
        }
        from_field(d, 0.42, 0.024)
    })
}

/// A spatter's tendril and the bead at its end.
struct Tendril {
    run: Run,
    bead_x: f64,
    bead_y: f64,
    bead: f64,
}

fn spatter_field<'a>(rng: Rng, noise: &'a Noise) -> Field<'a> {
    let (ox, oy) = (rng() * 64.0, rng() * 64.0);
    let rough = roughen(noise, ox, oy);
    let core = Disc { x: (rng() - 0.5) * 0.1, y: (rng() - 0.5) * 0.1, r: 0.2 + rng() * 0.08 };
    let blobs: Vec<Disc> = (0..n_of(rng, 1.0, 3.0))
        .map(|_| {
            let (ang, d, r) = (rng() * TAU, core.r * (0.5 + rng() * 0.6), core.r * (0.4 + rng() * 0.4));
            Disc { x: core.x + ang.cos() * d, y: core.y + ang.sin() * d, r }
        })
        .collect();
    let mut aims = vec![rng() * TAU];
    if rng() < 0.45 {
        let turn = if rng() < 0.5 { -1.0 } else { 1.0 } * (1.2 + rng() * 1.6);
        aims.push(aims[0] + turn);
    }
    let aim_at = |rng: Rng| aims[((rng() * aims.len() as f64).floor() as usize) % aims.len()];
    let tendrils: Vec<Tendril> = (0..n_of(rng, 3.0, 7.0))
        .map(|_| {
            let ang = aim_at(rng) + gauss_of(rng(), rng()) * 0.5;
            let reach = core.r + 0.18 + rng().powf(0.7) * 0.45;
            let (bx, by) = (clamp_in(core.x + ang.cos() * reach, 0.05), clamp_in(core.y + ang.sin() * reach, 0.05));
            let bead = 0.025 + rng() * 0.045;
            let gap = if rng() < 0.4 { 0.03 + rng() * 0.06 } else { 0.0 };
            let (ax, ay) = (core.x + ang.cos() * core.r * 0.5, core.y + ang.sin() * core.r * 0.5);
            let ra = 0.05 + rng() * 0.04;
            let run = Run::new(ax, ay, ra, bx, by, 0.008 + rng() * 0.012);
            let bead_x = clamp_in(bx + ang.cos() * (bead + gap), bead);
            let bead_y = clamp_in(by + ang.sin() * (bead + gap), bead);
            Tendril { run, bead_x, bead_y, bead }
        })
        .collect();
    let mist: Vec<Disc> = (0..n_of(rng, 18.0, 40.0))
        .map(|_| {
            let ang = if rng() < 0.8 { aim_at(rng) + gauss_of(rng(), rng()) * 0.7 } else { rng() * TAU };
            let (d, r) = (core.r + 0.1 + rng().powf(0.6) * 0.6, 0.009 + rng().powf(2.5) * 0.03);
            Disc { x: clamp_in(core.x + ang.cos() * d, r), y: clamp_in(core.y + ang.sin() * d, r), r }
        })
        .collect();
    let body = move |wx: f64, wy: f64, tendrils: &[Tendril]| {
        let mut d = len(wx - core.x, wy - core.y) - core.r;
        for b in &blobs {
            d = smin(d, len(wx - b.x, wy - b.y) - b.r, 0.08);
        }
        for t in tendrils {
            d = t.run.melt(d, wx, wy, 0.05);
        }
        d
    };
    Box::new(move |x, y| {
        let mut d = body(x, y, &tendrils);
        if d < ROUGH_REACH {
            let (wx, wy, edge) = rough(x, y);
            d = body(wx, wy, &tendrils) + edge * 0.7;
        }
        for t in &tendrils {
            d = d.min(len(x - t.bead_x, y - t.bead_y) - t.bead);
        }
        for m in &mist {
            let (dx, dy) = (x - m.x, y - m.y);
            if dx * dx + dy * dy < 0.01 {
                d = d.min(len(dx, dy) - m.r);
            }
        }
        from_field(d, 0.2, 0.022)
    })
}

fn streak_field<'a>(rng: Rng, noise: &'a Noise) -> Field<'a> {
    let (ox, oy) = (rng() * 64.0, rng() * 64.0);
    let rough = roughen(noise, ox, oy);
    let (hx, hr) = (-0.55 + (rng() - 0.5) * 0.08, 0.2 + rng() * 0.07);
    let (end, bend) = (0.5 + rng() * 0.3, (rng() - 0.5) * 0.3);
    let y_at = move |t: f64| bend * t * t;
    const SEG: usize = 5;
    let body: Vec<Run> = (0..SEG)
        .map(|k| {
            let (t0, t1) = (k as f64 / SEG as f64, (k + 1) as f64 / SEG as f64);
            let (x0, x1) = (hx + (end - hx) * t0, hx + (end - hx) * t1);
            Run::new(x0, y_at(t0), hr * 0.8 * (1.0 - t0 * 0.9), x1, y_at(t1), hr * 0.8 * (1.0 - t1 * 0.9))
        })
        .collect();
    let trail: Vec<Disc> = (0..n_of(rng, 1.0, 4.0))
        .map(|k| {
            let k = k as f64;
            let t = 1.08 + k * (0.07 + rng() * 0.06);
            let r = (0.035 * (1.0 - k * 0.2) * (0.6 + rng() * 0.6)).max(0.01);
            let x = clamp_in(hx + (end - hx) * t, r);
            Disc { x, y: clamp_in(y_at(t.min(1.4)) + (rng() - 0.5) * 0.04, r), r }
        })
        .collect();
    let crown: Vec<Disc> = (0..n_of(rng, 2.0, 5.0))
        .map(|_| {
            let ang = PI + gauss_of(rng(), rng()) * 0.8;
            let (d, r) = (hr + 0.03 + rng() * 0.12, 0.012 + rng() * 0.025);
            Disc { x: clamp_in(hx + ang.cos() * d, r), y: clamp_in(ang.sin() * d, r), r }
        })
        .collect();
    let run = move |wx: f64, wy: f64| {
        let mut d = len((wx - hx) * 0.95, wy * 1.08) - hr;
        for b in &body {
            d = b.melt(d, wx, wy, 0.06);
        }
        d
    };
    Box::new(move |x, y| {
        let mut d = run(x, y);
        if d < ROUGH_REACH {
            let (wx, wy, edge) = rough(x, y);
            d = run(wx, wy) + edge * 0.6;
        }
        for t in trail.iter().chain(&crown) {
            d = d.min(len(x - t.x, y - t.y) - t.r);
        }
        from_field(d, 0.19, 0.022)
    })
}

/// `wobble(rng, n, amount)`: `n` samples around the circle, interpolated.
fn wobble(rng: Rng, n: usize, amount: f64) -> impl Fn(f64) -> f64 {
    let tbl: Vec<f64> = (0..n).map(|_| (rng() * 2.0 - 1.0) * amount).collect();
    move |angle| {
        let f = ((angle / TAU) % 1.0 + 1.0) % 1.0 * n as f64;
        let i = f.floor();
        let t = f - i;
        let i = i as usize;
        tbl[i % n] * (1.0 - t) + tbl[(i + 1) % n] * t
    }
}

fn print_field<'a>(rng: Rng) -> Field<'a> {
    let w = wobble(rng, 10, 0.12);
    let (toe_x, heel_x) = (0.32 + rng() * 0.12, -0.5 - rng() * 0.08);
    Box::new(move |x, y| {
        let ang = y.atan2(x);
        let heel = 1.0 - smooth(0.2, 0.28, len((x - heel_x) * 1.1, y * 1.35) * (1.0 + w(ang)));
        let sole = 1.0 - smooth(0.3, 0.38, len((x - toe_x) * 0.75, y * 1.15) * (1.0 + w(ang + 1.0)));
        let waist = if x > heel_x && x < toe_x {
            let mid = ((x - (heel_x + toe_x) / 2.0) / ((toe_x - heel_x) / 2.0)).abs();
            1.0 - smooth(0.16, 0.22, y.abs() * (1.0 + 0.6 * mid))
        } else {
            0.0
        };
        (heel.max(sole).max(waist), 1.0 - smooth(heel_x, toe_x, x))
    })
}

fn drip_field<'a>(rng: Rng) -> Field<'a> {
    let w = wobble(rng, 6, 0.25);
    let bead_x = (rng() * 2.0 - 1.0) * 0.12;
    let bead_r = 0.22 + rng() * 0.14;
    let ran = rng() > 0.32;
    let run_to = if ran { -0.9 + rng() * 0.75 } else { 0.5 };
    let drift = (rng() * 2.0 - 1.0) * 0.22;
    let width = 0.06 + rng() * 0.06;
    let forked = ran && rng() < 0.35;
    let fork_x = (rng() * 2.0 - 1.0) * 0.16;
    let fork_to = run_to * (0.35 + rng() * 0.3);
    let fork_w = width * (0.4 + rng() * 0.25);
    // One run: its alpha at (x, y) and how far down it that point is.
    let trail = move |x: f64, y: f64, from_x: f64, to_y: f64, half_w: f64, wob: bool| {
        if !(y < 0.5 && y > to_y) {
            return (0.0, -1.0);
        }
        let along = (0.5 - y) / (0.5 - to_y);
        let cx = from_x + drift * along * along;
        let half = half_w * (1.0 - 0.6 * along) * (1.0 + if wob { w(along * PI * 2.0) } else { 0.0 }) + 0.015;
        (1.0 - smooth(half - 0.03, half + 0.02, (x - cx).abs()), along)
    };
    let foot_x = bead_x + drift;
    Box::new(move |x, y| {
        let r_bead = len((x - bead_x) * 1.2, (y - 0.5) * 0.9);
        let r_foot = len(x - foot_x, y - run_to);
        let bead = 1.0 - smooth(bead_r, bead_r + 0.1, r_bead);
        let main = trail(x, y, bead_x, run_to, width, true);
        let fork = if forked { trail(x, y, bead_x + fork_x, fork_to, fork_w, false) } else { (0.0, -1.0) };
        let foot = if ran { 1.0 - smooth(0.06, 0.11, r_foot) } else { 0.0 };
        let a = bead.max(main.0).max(fork.0).max(foot);
        let d_bead = 1.0 - smooth(bead_r * 0.2, bead_r + 0.02, r_bead);
        let d_foot = if ran { (1.0 - smooth(0.02, 0.1, r_foot)) * 0.45 } else { 0.0 };
        let d_run = if main.0 > 0.0 {
            1.0 - main.1
        } else if fork.0 > 0.0 {
            (1.0 - fork.1) * 0.85
        } else {
            0.0
        };
        (a, d_bead.max(d_foot).max(d_run).clamp(0.0, 1.0))
    })
}

/// `shapeAt(kind, rng, noise)`: one cell's coverage and depth at a point in cell space (-1..1, y up).
fn shape_at<'a>(kind: &str, rng: Rng, noise: &'a Noise) -> Field<'a> {
    match kind {
        "pool" => pool_field(rng, noise),
        "spatter" => spatter_field(rng, noise),
        "streak" => streak_field(rng, noise),
        "print" => print_field(rng),
        _ => drip_field(rng),
    }
}

/// One cell of the sheet: its kind and its UV rect, inset a texel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AtlasCell {
    pub kind: &'static str,
    pub uv: [f64; 4],
}

/// The sheet: RGBA8, `width` x `height`, top row first.
#[derive(Clone, Debug, PartialEq)]
pub struct BloodAtlas {
    pub colors: Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub cells: Vec<AtlasCell>,
}

/// `buildBloodAtlas({ size, cells, seed })`: the whole sheet, cell by cell in the JS's order.
pub fn build_blood_atlas(size: usize, cells: usize, seed: u32) -> BloodAtlas {
    let mut roll = mulberry32(seed);
    let noise = Noise::new(&mut roll);
    let cell = size / cells;
    let height = cell * ATLAS_KINDS.len();
    let mut colors = vec![0u8; size * height * 4];
    let mut out = Vec::new();
    for (row, kind) in ATLAS_KINDS.iter().enumerate() {
        for col in 0..cells {
            let at = shape_at(kind, &mut roll, &noise);
            let (gx, gy) = (roll() * 64.0, roll() * 64.0);
            let (x0, y0) = (col * cell, row * cell);
            for py in 0..cell {
                for px in 0..cell {
                    let in_border = px < BORDER || py < BORDER || px >= cell - BORDER || py >= cell - BORDER;
                    let x = (px as f64 + 0.5) / cell as f64 * 2.0 - 1.0;
                    let y = (py as f64 + 0.5) / cell as f64 * 2.0 - 1.0;
                    let (a, depth) = if in_border { (0.0, 0.0) } else { at(x, y) };
                    let g = if in_border || a.is_nan() || a <= 0.0 {
                        1.0
                    } else {
                        1.0 + 0.1 * noise.fbm(x * 7.0 + gx, y * 7.0 + gy, 2)
                            + 0.05 * noise.n(x * 23.0 + gy, y * 23.0 + gx)
                    };
                    let o = ((y0 + py) * size + x0 + px) * 4;
                    let thick = (depth * g).clamp(0.0, 1.0);
                    let ink = round(255.0 * (1.0 - INK_DEPTH * thick)) as u8;
                    colors[o..o + 3].fill(ink);
                    colors[o + 3] = round(255.0 * a.clamp(0.0, 1.0)) as u8;
                }
            }
            let (s, h) = (size as f64, height as f64);
            let uv = [(x0 + 1) as f64 / s, (y0 + 1) as f64 / h, (x0 + cell - 1) as f64 / s, (y0 + cell - 1) as f64 / h];
            out.push(AtlasCell { kind, uv });
        }
    }
    BloodAtlas { colors, width: size, height, cells: out }
}

static ATLAS: OnceLock<BloodAtlas> = OnceLock::new();

/// `bloodAtlas()`: the one sheet every user shares, built on its first ask.
pub fn blood_atlas() -> &'static BloodAtlas {
    ATLAS.get_or_init(|| build_blood_atlas(ATLAS_SIZE, ATLAS_CELLS, ATLAS_SEED))
}

/// The shared sheet once built, without building it (`prewarmBloodAtlas` builds it off the frame).
pub fn blood_atlas_if_built() -> Option<&'static BloodAtlas> {
    ATLAS.get()
}

/// `prewarmBloodAtlas`: the shared sheet built on its own thread, once, so the first hit finds it made.
pub fn prewarm_blood_atlas() {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        std::thread::spawn(|| {
            blood_atlas();
        });
    });
}

/// `pickCell(atlas, kind, rng)`: a cell of `kind` by the caller's chance, mirrored across u half the time; the
/// sheet's first cell when it holds none of that kind.
pub fn pick_cell(atlas: &BloodAtlas, kind: &str, rng: &mut dyn FnMut() -> f64) -> Option<[f64; 4]> {
    let of: Vec<&AtlasCell> = atlas.cells.iter().filter(|c| c.kind == kind).collect();
    if of.is_empty() {
        return atlas.cells.first().map(|c| c.uv);
    }
    let c = of[((rng() * of.len() as f64).floor() as usize).min(of.len() - 1)].uv;
    Some(if rng() < 0.5 { [c[2], c[1], c[0], c[3]] } else { c })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stream_is_mulberry32() {
        // mulberry32(1)'s first draws, from Node
        let mut r = mulberry32(1);
        assert_eq!(r(), 0.6270739405881613);
        assert_eq!(r(), 0.002735721180215478);
    }

    #[test]
    fn a_cell_keeps_its_border_clear_and_a_pick_mirrors_half_the_time() {
        let a = build_blood_atlas(64, 2, ATLAS_SEED);
        assert_eq!((a.width, a.height, a.cells.len()), (64, 160, 10));
        assert!(a.colors.chunks(4).take(64 * 2).all(|p| p == [255, 255, 255, 0]), "the top border");
        assert!(a.colors.chunks(4).any(|p| p[3] == 255), "some blood");
        let mut seq = [0.6, 0.7].into_iter();
        let c = pick_cell(&a, "spatter", &mut || seq.next().unwrap()).unwrap();
        assert_eq!(c, a.cells[3].uv);
        let mut seq = [0.1, 0.2].into_iter();
        let m = pick_cell(&a, "spatter", &mut || seq.next().unwrap()).unwrap();
        assert_eq!((m[0], m[2]), (a.cells[2].uv[2], a.cells[2].uv[0]), "mirrored");
    }
}
