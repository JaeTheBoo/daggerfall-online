//! The Ghostfence (src/world/tamriel/ghostfence.js): the ring of pylons round Red Mountain and its one gate,
//! Ghostgate, in the south. Where it stands (the pylons, their tangents, the Bay pixels it crosses and those a road may
//! take), the solid's pieces and the curtain's points a run, and what keeps off it (the countryside, lairs, roads,
//! the pixel build's flats). Read by the pixel build (src/scenes/ghostfenceBuild.js), whose drawing side is dfo-hosts
//! `land::ghostfence` and `land::ghostfence_glow`.
//!
//! The JS makes the frame once per volcano frame in module state; here [`GhostfenceFrame::new`] takes the
//! [`RedMountainFrame`] in use and the caller holds it.

use indexmap::{IndexMap, IndexSet};

use dfo_js::round;
use dfo_terrain::sampler::{perlin_noise, TERRAIN_SIZE};
use dfo_terrain::tamriel_land::BAY_H;

use crate::red_mountain::{dir_of, RedMountainFrame};

const SAMPLE_M: f64 = TERRAIN_SIZE / 128.0;

/// GHOSTFENCE_DIALS: the radius from the volcano's centre and its wander (metres; amp, circle radius, seed), the
/// pylons' spacing, Ghostgate's turn (0.75 is south) and how far past the fence the countryside keeps away.
pub const RADIUS: f64 = 14000.0;
pub const WANDER_AMP: f64 = 0.05;
pub const WANDER_RADIUS: f64 = 1.3;
pub const WANDER_SEED: f64 = 41.7;
pub const SPACING: f64 = 48.0;
pub const GATE: f64 = 0.75;
pub const KEEP: f64 = TERRAIN_SIZE;
/// The pylons round the ring: Math.round(2 pi radius / spacing).
pub const GHOSTFENCE_PYLONS: usize = 1833;
/// Ghostgate's half-width along the fence (metres).
pub const GHOSTGATE_HALF: f64 = 17.0;
/// The curtain's points a run, end to end less one.
pub const CURTAIN_STEPS: usize = 8;

/// A Bay pixel (x, y).
pub type Px = (i64, i64);

/// ghostfenceRadius: the fence's distance from the centre (metres) toward the direction (ux, uy).
pub fn ghostfence_radius(ux: f64, uy: f64) -> f64 {
    RADIUS
        * (1.0
            + WANDER_AMP
                * (2.0 * perlin_noise(ux * WANDER_RADIUS + WANDER_SEED, uy * WANDER_RADIUS + WANDER_SEED) - 1.0))
}

/// sampleToPixel: world samples (gx east, gy north) to the Bay pixel holding them.
pub fn sample_to_pixel(gx: f64, gy: f64) -> Px {
    ((gx / 128.0).floor() as i64, (BAY_H + 1.0 - gy / 128.0).floor() as i64)
}

/// THE FENCE'S FRAME (GhostfenceFrame): the centre and the pylons (world samples, x, y pairs), each one's unit tangent
/// (counter-clockwise), Ghostgate's pylon, the pixels the fence crosses (`band`) and those a road may take (`open`),
/// each pixel's pylons and runs, Ghostgate's pixel and the band's box. The sets and maps keep the JS's order.
#[derive(Clone, Debug, PartialEq)]
pub struct GhostfenceFrame {
    pub cx: f64,
    pub cy: f64,
    pub n: usize,
    pub pts: Vec<f64>,
    pub tan: Vec<f64>,
    pub gate: usize,
    pub band: IndexSet<Px>,
    pub open: IndexSet<Px>,
    pub by_pixel: IndexMap<Px, Vec<usize>>,
    pub runs_by: IndexMap<Px, Vec<usize>>,
    pub gate_pixel: Px,
    pub x0: i64,
    pub x1: i64,
    pub y0: i64,
    pub y1: i64,
}

impl GhostfenceFrame {
    /// ghostfenceFrame: the fence for the volcano's frame.
    pub fn new(rm: &RedMountainFrame) -> Self {
        let n = GHOSTFENCE_PYLONS;
        let mut pts = vec![0.0; 2 * n];
        let mut tan = vec![0.0; 2 * n];
        for i in 0..n {
            let [ux, uy] = dir_of(i as f64 / n as f64);
            let r = ghostfence_radius(ux, uy) / SAMPLE_M;
            pts[2 * i] = rm.cx + ux * r;
            pts[2 * i + 1] = rm.cy + uy * r;
        }
        for i in 0..n {
            let (a, b) = ((i + n - 1) % n, (i + 1) % n);
            let tx = pts[2 * b] - pts[2 * a];
            let ty = pts[2 * b + 1] - pts[2 * a + 1];
            let l = (tx * tx + ty * ty).sqrt();
            tan[2 * i] = tx / l;
            tan[2 * i + 1] = ty / l;
        }
        let mut band = IndexSet::new();
        let mut by_pixel: IndexMap<Px, Vec<usize>> = IndexMap::new();
        let (mut x0, mut x1, mut y0, mut y1) = (i64::MAX, i64::MIN, i64::MAX, i64::MIN);
        let mut mark = |p: Px| {
            band.insert(p);
            x0 = x0.min(p.0);
            x1 = x1.max(p.0);
            y0 = y0.min(p.1);
            y1 = y1.max(p.1);
        };
        for i in 0..n {
            let j = (i + 1) % n;
            let (ax, ay) = sample_to_pixel(pts[2 * i], pts[2 * i + 1]);
            let (bx, by) = sample_to_pixel(pts[2 * j], pts[2 * j + 1]);
            mark((ax, ay));
            mark((bx, by));
            if ax != bx && ay != by {
                mark((ax, by));
                mark((bx, ay));
            }
            by_pixel.entry((ax, ay)).or_default().push(i);
        }
        let gate = round(GATE * n as f64) as usize % n;
        let gate_pixel = sample_to_pixel(pts[2 * gate], pts[2 * gate + 1]);
        let mut open = IndexSet::new();
        for dy in -1..=1 {
            for dx in -1..=1 {
                let p = (gate_pixel.0 + dx, gate_pixel.1 + dy);
                if band.contains(&p) {
                    open.insert(p);
                }
            }
        }
        let mut f = GhostfenceFrame {
            cx: rm.cx,
            cy: rm.cy,
            n,
            pts,
            tan,
            gate,
            band,
            open,
            by_pixel,
            runs_by: IndexMap::new(),
            gate_pixel,
            x0,
            x1,
            y0,
            y1,
        };
        // each pixel's runs: those with a piece of the solid (by its middle) or a curtain point in it
        let mut runs_by: IndexMap<Px, Vec<usize>> = IndexMap::new();
        let mut add = |gx: f64, gy: f64, i: usize| {
            let l = runs_by.entry(sample_to_pixel(gx, gy)).or_default();
            if l.last() != Some(&i) {
                l.push(i);
            }
        };
        for i in 0..n {
            let cuts = f.run_cuts(i);
            let mut c = 0;
            while c + 3 < cuts.len() {
                add((cuts[c] + cuts[c + 2]) / 2.0, (cuts[c + 1] + cuts[c + 3]) / 2.0, i);
                c += 2;
            }
            for k in 0..=CURTAIN_STEPS {
                let [x, y] = f.curtain_point(i, k);
                add(x, y, i);
            }
        }
        f.runs_by = runs_by;
        f
    }

    /// insideGhostfence: does the countryside keep off Bay pixel (px, py) (its centre within the fence or within
    /// `KEEP` past it)?
    pub fn inside(&self, px: i64, py: i64) -> bool {
        let reach = (RADIUS * (1.0 + WANDER_AMP) + KEEP) / SAMPLE_M;
        let dx = (px as f64 + 0.5) * 128.0 - self.cx;
        let dy = (BAY_H + 0.5 - py as f64) * 128.0 - self.cy;
        if !(dx < reach && dx > -reach && dy < reach && dy > -reach) {
            return false;
        }
        let d = (dx * dx + dy * dy).sqrt();
        if d == 0.0 {
            return true;
        }
        d * SAMPLE_M < ghostfence_radius(dx / d, dy / d) + KEEP
    }

    /// onGhostfence: does the fence cross Bay pixel (px, py)?
    pub fn on(&self, px: i64, py: i64) -> bool {
        px >= self.x0 && px <= self.x1 && py >= self.y0 && py <= self.y1 && self.band.contains(&(px, py))
    }

    /// ghostfenceShuts: may a body on open ground not step into Bay pixel (px, py) (the fence's line but at Ghostgate)?
    pub fn shuts(&self, px: i64, py: i64) -> bool {
        self.on(px, py) && !self.open.contains(&(px, py))
    }

    /// ghostfenceRoadBlocks: the pixels a road may not take (the band less Ghostgate's), in the band's order.
    pub fn road_blocks(&self) -> Vec<Px> {
        self.band.iter().filter(|p| !self.open.contains(*p)).copied().collect()
    }

    /// ghostfencePylonsIn: the pylons whose foot stands in Bay pixel (px, py).
    pub fn pylons_in(&self, px: i64, py: i64) -> &[usize] {
        self.by_pixel.get(&(px, py)).map_or(&[], Vec::as_slice)
    }

    /// ghostfenceBeside: does the fence's line cross Bay pixel (px, py) or a pixel beside it?
    pub fn beside(&self, px: i64, py: i64) -> bool {
        (-1..=1).any(|dy| (-1..=1).any(|dx| self.on(px + dx, py + dy)))
    }

    /// ghostfencePanel: run `i`'s two ends in world samples, a pylon's foot or where it meets Ghostgate's tower.
    pub fn panel(&self, i: usize) -> [[f64; 2]; 2] {
        let j = (i + 1) % self.n;
        let h = GHOSTGATE_HALF / SAMPLE_M;
        let end = |k: usize, side: f64| {
            if k == self.gate {
                [self.pts[2 * k] + side * self.tan[2 * k] * h, self.pts[2 * k + 1] + side * self.tan[2 * k + 1] * h]
            } else {
                [self.pts[2 * k], self.pts[2 * k + 1]]
            }
        };
        [end(i, 1.0), end(j, -1.0)]
    }

    /// ghostfenceCurtainPoint: run `i`'s curtain point `k` (0..=CURTAIN_STEPS) in world samples.
    pub fn curtain_point(&self, i: usize, k: usize) -> [f64; 2] {
        let [[ax, ay], [bx, by]] = self.panel(i);
        let t = k as f64 / CURTAIN_STEPS as f64;
        [ax + (bx - ax) * t, ay + (by - ay) * t]
    }

    /// ghostfenceRunCuts: the solid's cut points of run `i` (x, y pairs end to end), at every crossing of a pixel's edge
    /// and between them steps of a sample at most, so each piece lies in one pixel.
    pub fn run_cuts(&self, i: usize) -> Vec<f64> {
        let [[ax, ay], [bx, by]] = self.panel(i);
        let (dx, dy) = (bx - ax, by - ay);
        let mut ts = vec![0.0, 1.0];
        for (a, d) in [(ax, dx), (ay, dy)] {
            if d == 0.0 {
                continue;
            }
            let (lo, hi) = if a < a + d { (a, a + d) } else { (a + d, a) };
            let mut k = (lo / 128.0).ceil();
            while k * 128.0 <= hi {
                let t = (k * 128.0 - a) / d;
                if t > 0.0 && t < 1.0 {
                    ts.push(t);
                }
                k += 1.0;
            }
        }
        ts.sort_by(f64::total_cmp);
        let len = (dx * dx + dy * dy).sqrt();
        let mut out = Vec::new();
        for c in 0..ts.len() - 1 {
            let (t0, t1) = (ts[c], ts[c + 1]);
            let m = ((t1 - t0) * len - 1e-9).ceil().max(1.0);
            let mut q = 0.0;
            while q < m {
                let t = t0 + ((t1 - t0) * q) / m;
                out.push(ax + dx * t);
                out.push(ay + dy * t);
                q += 1.0;
            }
        }
        out.push(bx);
        out.push(by);
        out
    }

    /// ghostfenceNear: is world sample (gx, gy) within `m` metres of the fence's line (a run of the 3x3 pixels about
    /// it, or Ghostgate's span between its towers' faces)?
    pub fn near(&self, gx: f64, gy: f64, m: f64) -> bool {
        let (px, py) = sample_to_pixel(gx, gy);
        let r = m / SAMPLE_M;
        let near = |ax: f64, ay: f64, bx: f64, by: f64| {
            let (ex, ey) = (bx - ax, by - ay);
            let l2 = ex * ex + ey * ey;
            let t = if l2 > 0.0 { ((gx - ax) * ex + (gy - ay) * ey) / l2 } else { 0.0 };
            let t = t.clamp(0.0, 1.0);
            let (qx, qy) = (gx - ax - ex * t, gy - ay - ey * t);
            qx * qx + qy * qy < r * r
        };
        for dy in -1..=1 {
            for dx in -1..=1 {
                for &i in self.runs_by.get(&(px + dx, py + dy)).map_or(&[][..], Vec::as_slice) {
                    let [[ax, ay], [bx, by]] = self.panel(i);
                    if near(ax, ay, bx, by) {
                        return true;
                    }
                }
            }
        }
        let g = self.gate;
        let h = GHOSTGATE_HALF / SAMPLE_M;
        let (x, y, tx, ty) = (self.pts[2 * g], self.pts[2 * g + 1], self.tan[2 * g], self.tan[2 * g + 1]);
        near(x - tx * h, y - ty * h, x + tx * h, y + ty * h)
    }
}
