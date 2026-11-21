//! The blood atlas's spatter cells, made at boot from noise (src/combat/blood/bloodArt.js `atlasBuilder`), for the
//! screen's drops (src/ui/bloodScreen.js `spatter` picks a `spatter` cell, `pickCell`). The sheet is built row by row
//! from one mulberry32 stream as the JS builds it, so the pool row is drawn first only to keep the stream in step;
//! the spatter row is the same picture to the byte. The texture holds those two rows.

/// `ATLAS_SIZE`, `ATLAS_CELLS`: the sheet's width and the cells across it.
pub const ATLAS_SIZE: usize = 1024;
pub const ATLAS_CELLS: usize = 8;
/// `BLOOD_BASE`: the tint the screen's drops are drawn under.
pub const BLOOD_BASE: [f64; 3] = [0.47, 0.04, 0.032];
/// `INK_DEPTH`.
const INK_DEPTH: f64 = 0.18;
const NOISE_SIZE: usize = 64;
const TAU: f64 = std::f64::consts::PI * 2.0;
const EDGE_ROUGH: f64 = 0.07;
const ROUGH_REACH: f64 = 0.2;
const INSIDE: f64 = 0.86;
const BORDER: usize = 2;

/// `mulberry32(seed)`.
pub struct Mulberry(u32);

impl Mulberry {
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let mut t = self.0;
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

/// `smin(a, b, k)`.
fn smin(a: f64, b: f64, k: f64) -> f64 {
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    b + (a - b) * h - k * h * (1.0 - h)
}

/// `gaussOf(u1, u2)`.
fn gauss_of(u1: f64, u2: f64) -> f64 {
    (-2.0 * (1.0 - u1).max(1e-6).ln()).sqrt() * (TAU * u2).cos()
}

/// `bloodNoise(rng)`: the lattice as a Float32Array.
struct Noise(Vec<f32>);

impl Noise {
    fn new(rng: &mut Mulberry) -> Noise {
        Noise((0..NOISE_SIZE * NOISE_SIZE).map(|_| (rng.next() * 2.0 - 1.0) as f32).collect())
    }

    fn n(&self, x: f64, y: f64) -> f64 {
        let (ix, iy) = (x.floor(), y.floor());
        let (fx, fy) = (x - ix, y - iy);
        let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
        let m = NOISE_SIZE as i64 - 1;
        let (ix, iy) = (ix as i64, iy as i64);
        let (x0, x1) = ((ix & m) as usize, ((ix + 1) & m) as usize);
        let (y0, y1) = ((iy & m) as usize * NOISE_SIZE, ((iy + 1) & m) as usize * NOISE_SIZE);
        let g = |i: usize| f64::from(self.0[i]);
        let a = g(y0 + x0) + (g(y0 + x1) - g(y0 + x0)) * sx;
        let b = g(y1 + x0) + (g(y1 + x1) - g(y1 + x0)) * sx;
        a + (b - a) * sy
    }

    fn fbm(&self, x: f64, y: f64, octaves: u32) -> f64 {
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

    /// `roughen(noise, ox, oy)`: the warped point and the edge's grain.
    fn rough(&self, ox: f64, oy: f64, x: f64, y: f64) -> (f64, f64, f64) {
        let wx = x + 0.09 * self.fbm(x * 2.1 + ox, y * 2.1 + oy, 2);
        let wy = y + 0.09 * self.fbm(x * 2.1 + oy + 31.7, y * 2.1 + ox - 12.4, 2);
        (wx, wy, EDGE_ROUGH * self.fbm(wx * 4.3 + ox, wy * 4.3 + oy, 3))
    }
}

fn clamp_in(v: f64, r: f64) -> f64 {
    v.min(INSIDE - r).max(-INSIDE + r)
}

/// A tapered run with its bounding circle (`bound`), and a bead past its end for a tendril.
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
    bead: (f64, f64, f64),
}

impl Run {
    fn new(ax: f64, ay: f64, ra: f64, bx: f64, by: f64, rb: f64) -> Run {
        let (cx, cy) = ((ax + bx) / 2.0, (ay + by) / 2.0);
        let br = len(bx - ax, by - ay) / 2.0 + ra.max(rb);
        Run { ax, ay, ra, bx, by, rb, cx, cy, br, bead: (0.0, 0.0, 0.0) }
    }

    /// `taperDist`.
    fn dist(&self, x: f64, y: f64) -> f64 {
        let (dx, dy) = (self.bx - self.ax, self.by - self.ay);
        let l2 = dx * dx + dy * dy;
        let t = if l2 > 0.0 { (((x - self.ax) * dx + (y - self.ay) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
        len(x - (self.ax + dx * t), y - (self.ay + dy * t)) - (self.ra + (self.rb - self.ra) * t)
    }

    /// `meltRun`.
    fn melt(&self, d: f64, x: f64, y: f64, k: f64) -> f64 {
        if len(x - self.cx, y - self.cy) - self.br > d + k {
            d
        } else {
            smin(d, self.dist(x, y), k)
        }
    }
}

/// `fromField(sdf, reach, aa)`: coverage and depth.
fn from_field(sdf: f64, reach: f64, aa: f64) -> (f64, f64) {
    let a = if sdf >= aa { 0.0 } else { 1.0 - smooth(-aa, aa, sdf) };
    let depth = if sdf >= 0.0 { 0.0 } else { (-sdf / reach).min(1.0).powf(0.8) };
    (a, depth)
}

type Field = Box<dyn Fn(&Noise, f64, f64) -> (f64, f64)>;

/// `poolField(rng, noise)`.
fn pool_field(rng: &mut Mulberry) -> Field {
    let (ox, oy) = (rng.next() * 64.0, rng.next() * 64.0);
    let main = ((rng.next() - 0.5) * 0.12, (rng.next() - 0.5) * 0.12, 0.38 + rng.next() * 0.1);
    let lobes: Vec<(f64, f64, f64)> = (0..2 + (rng.next() * 4.0) as usize)
        .map(|_| {
            let (ang, d, r) = (rng.next() * TAU, 0.22 + rng.next() * 0.22, 0.14 + rng.next() * 0.15);
            (clamp_in(main.0 + ang.cos() * d, r), clamp_in(main.1 + ang.sin() * d, r), r)
        })
        .collect();
    let fingers: Vec<Run> = (0..(rng.next() * 3.0) as usize)
        .map(|_| {
            let (ang, from) = (rng.next() * TAU, main.2 * 0.7);
            let to = main.2 + 0.18 + rng.next() * 0.2;
            let ra = 0.07 + rng.next() * 0.04;
            let (bx, by) = (clamp_in(main.0 + ang.cos() * to, 0.03), clamp_in(main.1 + ang.sin() * to, 0.03));
            let rb = 0.015 + rng.next() * 0.02;
            Run::new(main.0 + ang.cos() * from, main.1 + ang.sin() * from, ra, bx, by, rb)
        })
        .collect();
    let side = rng.next() * TAU;
    let sats: Vec<(f64, f64, f64)> = (0..3 + (rng.next() * 8.0) as usize)
        .map(|_| {
            let ang = side + gauss_of(rng.next(), rng.next()) * 0.9;
            let (d, r) = (0.6 + rng.next() * 0.26, 0.015 + rng.next().powi(2) * 0.05);
            (clamp_in(ang.cos() * d, r), clamp_in(ang.sin() * d, r), r)
        })
        .collect();
    Box::new(move |noise, x, y| {
        let body = |wx: f64, wy: f64| {
            let mut d = len(wx - main.0, wy - main.1) - main.2;
            for l in &lobes {
                d = smin(d, len(wx - l.0, wy - l.1) - l.2, 0.12);
            }
            for f in &fingers {
                d = f.melt(d, wx, wy, 0.06);
            }
            d
        };
        let mut d = body(x, y);
        if d < ROUGH_REACH {
            let (wx, wy, edge) = noise.rough(ox, oy, x, y);
            d = body(wx, wy) + edge;
        }
        for s in &sats {
            d = d.min(len(x - s.0, y - s.1) - s.2);
        }
        from_field(d, 0.42, 0.024)
    })
}

/// `spatterField(rng, noise)`.
fn spatter_field(rng: &mut Mulberry) -> Field {
    let (ox, oy) = (rng.next() * 64.0, rng.next() * 64.0);
    let core = ((rng.next() - 0.5) * 0.1, (rng.next() - 0.5) * 0.1, 0.2 + rng.next() * 0.08);
    let blobs: Vec<(f64, f64, f64)> = (0..1 + (rng.next() * 3.0) as usize)
        .map(|_| {
            let (ang, d, r) = (rng.next() * TAU, core.2 * (0.5 + rng.next() * 0.6), core.2 * (0.4 + rng.next() * 0.4));
            (core.0 + ang.cos() * d, core.1 + ang.sin() * d, r)
        })
        .collect();
    let mut aims = vec![rng.next() * TAU];
    if rng.next() < 0.45 {
        let s = if rng.next() < 0.5 { -1.0 } else { 1.0 };
        aims.push(aims[0] + s * (1.2 + rng.next() * 1.6));
    }
    let aim_at = |rng: &mut Mulberry| aims[(rng.next() * aims.len() as f64) as usize % aims.len()];
    let tendrils: Vec<Run> = (0..3 + (rng.next() * 7.0) as usize)
        .map(|_| {
            let ang = aim_at(rng) + gauss_of(rng.next(), rng.next()) * 0.5;
            let l = core.2 + 0.18 + rng.next().powf(0.7) * 0.45;
            let (bx, by) = (clamp_in(core.0 + ang.cos() * l, 0.05), clamp_in(core.1 + ang.sin() * l, 0.05));
            let bead = 0.025 + rng.next() * 0.045;
            let gap = if rng.next() < 0.4 { 0.03 + rng.next() * 0.06 } else { 0.0 };
            let ra = 0.05 + rng.next() * 0.04;
            let rb = 0.008 + rng.next() * 0.012;
            let mut r = Run::new(core.0 + ang.cos() * core.2 * 0.5, core.1 + ang.sin() * core.2 * 0.5, ra, bx, by, rb);
            r.bead =
                (clamp_in(bx + ang.cos() * (bead + gap), bead), clamp_in(by + ang.sin() * (bead + gap), bead), bead);
            r
        })
        .collect();
    let mist: Vec<(f64, f64, f64)> = (0..18 + (rng.next() * 40.0) as usize)
        .map(|_| {
            let ang =
                if rng.next() < 0.8 { aim_at(rng) + gauss_of(rng.next(), rng.next()) * 0.7 } else { rng.next() * TAU };
            let d = core.2 + 0.1 + rng.next().powf(0.6) * 0.6;
            let r = 0.009 + rng.next().powf(2.5) * 0.03;
            (clamp_in(core.0 + ang.cos() * d, r), clamp_in(core.1 + ang.sin() * d, r), r)
        })
        .collect();
    Box::new(move |noise, x, y| {
        let body = |wx: f64, wy: f64| {
            let mut d = len(wx - core.0, wy - core.1) - core.2;
            for b in &blobs {
                d = smin(d, len(wx - b.0, wy - b.1) - b.2, 0.08);
            }
            for t in &tendrils {
                d = t.melt(d, wx, wy, 0.05);
            }
            d
        };
        let mut d = body(x, y);
        if d < ROUGH_REACH {
            let (wx, wy, edge) = noise.rough(ox, oy, x, y);
            d = body(wx, wy) + edge * 0.7;
        }
        for t in &tendrils {
            d = d.min(len(x - t.bead.0, y - t.bead.1) - t.bead.2);
        }
        for m in &mist {
            let (dx, dy) = (x - m.0, y - m.1);
            if dx * dx + dy * dy < 0.01 {
                d = d.min(len(dx, dy) - m.2);
            }
        }
        from_field(d, 0.2, 0.022)
    })
}

/// The pool and spatter rows of the sheet (`atlasBuilder`'s first two rows, seed 0x5eed): RGBA, `ATLAS_SIZE` wide and
/// two cells tall, and the spatter cells' UVs on it.
pub struct BloodAtlas {
    pub rgba: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub spatter: Vec<[f64; 4]>,
}

pub fn build() -> BloodAtlas {
    let mut roll = Mulberry(0x5eed);
    let noise = Noise::new(&mut roll);
    let cell = ATLAS_SIZE / ATLAS_CELLS;
    let (rows, size) = (2, ATLAS_SIZE);
    let height = cell * rows;
    let mut rgba = vec![0u8; size * height * 4];
    let mut spatter = Vec::new();
    for row in 0..rows {
        for col in 0..ATLAS_CELLS {
            let at = if row == 0 { pool_field(&mut roll) } else { spatter_field(&mut roll) };
            let (gx, gy) = (roll.next() * 64.0, roll.next() * 64.0);
            let (x0, y0) = (col * cell, row * cell);
            for py in 0..cell {
                for px in 0..cell {
                    let border = px < BORDER || py < BORDER || px >= cell - BORDER || py >= cell - BORDER;
                    let x = (px as f64 + 0.5) / cell as f64 * 2.0 - 1.0;
                    let y = (py as f64 + 0.5) / cell as f64 * 2.0 - 1.0;
                    let (a, depth) = if border { (0.0, 0.0) } else { at(&noise, x, y) };
                    let g = if border || a <= 0.0 {
                        1.0
                    } else {
                        1.0 + 0.1 * noise.fbm(x * 7.0 + gx, y * 7.0 + gy, 2)
                            + 0.05 * noise.n(x * 23.0 + gy, y * 23.0 + gx)
                    };
                    let o = ((y0 + py) * size + x0 + px) * 4;
                    let thick = (depth * g).clamp(0.0, 1.0);
                    let ink = (255.0 * (1.0 - INK_DEPTH * thick)).round() as u8;
                    rgba[o..o + 3].fill(ink);
                    rgba[o + 3] = (255.0 * a.clamp(0.0, 1.0)).round() as u8;
                }
            }
            if row == 1 {
                let (s, h) = (size as f64, height as f64);
                let (x0, y0, c) = (x0 as f64, y0 as f64, cell as f64);
                spatter.push([(x0 + 1.0) / s, (y0 + 1.0) / h, (x0 + c - 1.0) / s, (y0 + c - 1.0) / h]);
            }
        }
    }
    BloodAtlas { rgba, width: size as u32, height: height as u32, spatter }
}

/// `pickCell(atlas, 'spatter', rng)`: a cell by the roll, mirrored left-for-right on half of them.
pub fn pick_cell(cells: &[[f64; 4]], rng: &mut dyn FnMut() -> f64) -> [f64; 4] {
    let c = cells[((rng() * cells.len() as f64) as usize).min(cells.len() - 1)];
    if rng() < 0.5 {
        [c[2], c[1], c[0], c[3]]
    } else {
        c
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mulberry_is_the_js_stream() {
        // mulberry32(0x5eed)'s first draws, from node
        let mut r = Mulberry(0x5eed);
        let got: Vec<String> = (0..3).map(|_| format!("{:.12}", r.next())).collect();
        assert_eq!(got, JS_FIRST.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    }

    #[test]
    fn the_spatter_row_is_the_js_sheet() {
        let a = build();
        assert_eq!((a.width, a.height, a.spatter.len()), (1024, 256, 8));
        // a few texels of the JS's sheet (buildBloodAtlas), its spatter row at the same places
        for (x, y, want) in JS_TEXELS {
            let o = ((y * 1024 + x) * 4) as usize;
            assert_eq!(&a.rgba[o..o + 4], &want[..], "texel {x},{y}");
        }
        let mut n = [0.9, 0.7].into_iter();
        assert_eq!(pick_cell(&a.spatter, &mut || n.next().unwrap()), a.spatter[7]);
    }

    const JS_FIRST: [&str; 3] = ["0.710032036994", "0.286336648511", "0.951902626548"];
    const JS_TEXELS: [(u32, u32, [u8; 4]); 9] = [
        (64, 192, [209, 209, 209, 255]),
        (70, 190, [209, 209, 209, 255]),
        (192, 192, [217, 217, 217, 255]),
        (320, 200, [241, 241, 241, 255]),
        (600, 180, [250, 250, 250, 216]),
        (900, 210, [255, 255, 255, 0]),
        (450, 160, [255, 255, 255, 0]),
        (64, 64, [209, 209, 209, 255]),
        (130, 140, [255, 255, 255, 0]),
    ];
}
