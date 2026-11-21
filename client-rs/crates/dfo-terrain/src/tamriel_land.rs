//! src/world/tamriel/tamrielLand.js: the land past the Bay, from the player's own picture. A [`Trace`] is the land mask
//! and the province mask on the picture's 320 x 200 grid (traced from TMAP00I0.IMG and TAMRIEL2.IMG by the ui); this
//! holds its distance-to-sea field, its SMOOTH law ([`LandLaw`]: every coast and border a smooth curve, read as signed
//! distances between the picture's centres), the picture's enclosed lakes and the FIT that stands the Bay on the picture.
//!
//! The JS keeps the trace and the fit in module state and makes the law's fields a tile at a time; here the caller holds
//! them and the law is made whole at once (the same values). The Waterfront canal (src/world/tamriel/tamrielGeography.js's authored city)
//! and the authored fallback with no trace are not here.

use std::collections::HashMap;

/// The picture's grid.
pub const PICTURE_W: usize = 320;
pub const PICTURE_H: usize = 200;
/// The Bay's own map, WOODS.WLD's.
// BAY-OWN: the Bay's own size, the fit's cells
pub const BAY_W: f64 = 1000.0;
pub const BAY_H: f64 = 500.0;

/// The picker's palette index names the province (9 the Imperial Province).
pub const PROVINCE_OF_ID: [&str; 10] =
    ["", "HighRock", "Hammerfell", "Skyrim", "Morrowind", "Sumurset", "Valenwood", "Elsweyr", "BlackMarsh", "Imperial"];
pub const IMPERIAL_ID: u8 = 9;
/// The label of land that names no province.
pub const NO_PROVINCE: u8 = 10;

/// SMOOTH_LAND: a distance's reach (centres), its clamp, and Chaikin's passes over each contour.
pub const SMOOTH_REACH: usize = 2;
pub const SMOOTH_CLAMP: f32 = 1.0;
pub const SMOOTH_PASSES: usize = 3;
const PAD: usize = SMOOTH_REACH + 2;
const MIXED: u8 = 255;

/// A traced picture: `land` 1 on land, `province` the picker's id, `w * h` each.
#[derive(Clone, Debug)]
pub struct Trace {
    pub w: usize,
    pub h: usize,
    pub land: Vec<u8>,
    pub province: Vec<u8>,
}

/// The fit: the Bay's origin on the continent's grid (Tamriel pixels) and Bay pixels a picture pixel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    pub ox: f64,
    pub oy: f64,
    pub ppu: f64,
}

impl Fit {
    /// src/world/tamriel/tamrielFrame.js bayToPicture.
    pub fn bay_to_picture(&self, x: f64, y: f64) -> (f64, f64) {
        ((x + self.ox) / self.ppu, (y + self.oy) / self.ppu)
    }
    /// src/world/tamriel/tamrielFrame.js pictureToBay.
    pub fn picture_to_bay(&self, px: f64, py: f64) -> (f64, f64) {
        (px * self.ppu - self.ox, py * self.ppu - self.oy)
    }
}

/// seaDistanceField: the chamfer distance (3-4, over 3) from every land pixel to the nearest sea, picture units; 0 at
/// sea (and on land no sea reaches).
pub fn sea_distance_field(land: &[u8], w: usize, h: usize) -> Vec<f32> {
    const BIG: f32 = 1e9;
    let mut d: Vec<f32> = land.iter().map(|&l| if l != 0 { BIG } else { 0.0 }).collect();
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            if d[i] == 0.0 {
                continue;
            }
            let mut b = d[i];
            if x > 0 {
                b = b.min(d[i - 1] + 3.0);
            }
            if y > 0 {
                b = b.min(d[i - w] + 3.0);
                if x > 0 {
                    b = b.min(d[i - w - 1] + 4.0);
                }
                if x < w - 1 {
                    b = b.min(d[i - w + 1] + 4.0);
                }
            }
            d[i] = b;
        }
    }
    for y in (0..h).rev() {
        for x in (0..w).rev() {
            let i = y * w + x;
            if d[i] == 0.0 {
                continue;
            }
            let mut b = d[i];
            if x < w - 1 {
                b = b.min(d[i + 1] + 3.0);
            }
            if y < h - 1 {
                b = b.min(d[i + w] + 3.0);
                if x < w - 1 {
                    b = b.min(d[i + w + 1] + 4.0);
                }
                if x > 0 {
                    b = b.min(d[i + w - 1] + 4.0);
                }
            }
            d[i] = b;
        }
    }
    for v in &mut d {
        *v = if *v >= BIG { 0.0 } else { *v / 3.0 };
    }
    d
}

/// smoothRings: the marching squares' contour over a padded mask, linked into closed rings and cut by Chaikin's rule
/// `passes` times; rings as flat [x, y, ...] in padded centre units.
fn smooth_rings(m: &[u8], w: usize, h: usize, passes: usize) -> Vec<Vec<f64>> {
    let mut at: HashMap<i64, Vec<usize>> = HashMap::new();
    let mut segs: Vec<[i64; 4]> = Vec::new();
    let key = |x2: i64, y2: i64| x2 * 8192 + y2;
    let mut add = |p: [i64; 2], q: [i64; 2]| {
        let n = segs.len();
        segs.push([p[0], p[1], q[0], q[1]]);
        for k in [key(p[0], p[1]), key(q[0], q[1])] {
            at.entry(k).or_default().push(n);
        }
    };
    for y in 0..h - 1 {
        for x in 0..w - 1 {
            let (a, b, c, d) = (m[y * w + x], m[y * w + x + 1], m[(y + 1) * w + x + 1], m[(y + 1) * w + x]);
            let k = a * 8 + b * 4 + c * 2 + d;
            let (x, y) = (x as i64, y as i64);
            // the edges' middles, doubled: top, right, bottom, left
            let (t, r, bo, l) =
                ([2 * x + 1, 2 * y], [2 * x + 2, 2 * y + 1], [2 * x + 1, 2 * y + 2], [2 * x, 2 * y + 1]);
            match k {
                1 | 14 => add(l, bo),
                2 | 13 => add(bo, r),
                3 | 12 => add(l, r),
                4 | 11 => add(t, r),
                6 | 9 => add(t, bo),
                7 | 8 => add(t, l),
                5 => {
                    add(t, r);
                    add(l, bo);
                }
                10 => {
                    add(t, l);
                    add(bo, r);
                }
                _ => {}
            }
        }
    }
    let mut used = vec![false; segs.len()];
    let mut rings = Vec::new();
    for s0 in 0..segs.len() {
        if used[s0] {
            continue;
        }
        let mut ring = Vec::new();
        let (mut cur, mut end) = (s0 as i64, [segs[s0][0], segs[s0][1]]);
        while cur >= 0 && !used[cur as usize] {
            let c = cur as usize;
            used[c] = true;
            ring.push(end[0] as f64 / 2.0);
            ring.push(end[1] as f64 / 2.0);
            let s = segs[c];
            end = if s[0] == end[0] && s[1] == end[1] { [s[2], s[3]] } else { [s[0], s[1]] };
            let list = &at[&key(end[0], end[1])];
            cur = if list[0] == c { list.get(1).map_or(-1, |&v| v as i64) } else { list[0] as i64 };
        }
        let mut pts = ring;
        for _ in 0..passes {
            if pts.len() < 6 {
                break;
            }
            let (len, n) = (pts.len() / 2, pts.len());
            let mut out = Vec::with_capacity(n * 2);
            for q in 0..len {
                let (ax, ay, bx, by) = (pts[2 * q], pts[2 * q + 1], pts[(2 * q + 2) % n], pts[(2 * q + 3) % n]);
                out.extend([
                    ax + (bx - ax) * 0.25,
                    ay + (by - ay) * 0.25,
                    ax + (bx - ax) * 0.75,
                    ay + (by - ay) * 0.75,
                ]);
            }
            pts = out;
        }
        rings.push(pts);
    }
    rings
}

/// THE LAW OF A TRACE: each padded centre's label (0 the sea, else its province's id), the land's signed distance `s`,
/// each label's own (`t[id]`, the sea's the land's negated), and each square's label (MIXED where its centres differ).
pub struct LandLaw {
    pub big_w: usize,
    pub big_h: usize,
    pub w: usize,
    pub h: usize,
    pub label: Vec<u8>,
    pub s: Vec<f32>,
    pub t: Vec<Option<Vec<f32>>>,
    pub uni: Vec<u8>,
}

impl LandLaw {
    /// landLaw, made whole.
    pub fn new(trace: &Trace) -> LandLaw {
        let (w, h) = (trace.w, trace.h);
        let (bw, bh, r, c) = (w + 2 * PAD, h + 2 * PAD, SMOOTH_REACH, SMOOTH_CLAMP);
        let mut label = vec![0u8; bw * bh];
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                if trace.land[i] != 0 {
                    let p = trace.province[i];
                    label[(y + PAD) * bw + x + PAD] = if (1..=9).contains(&p) { p } else { NO_PROVINCE };
                }
            }
        }
        // the centres within the reach of a square of mixed labels
        let mut near = vec![false; bw * bh];
        for y in 0..bh - 1 {
            for x in 0..bw - 1 {
                let l = label[y * bw + x];
                if label[y * bw + x + 1] == l && label[(y + 1) * bw + x] == l && label[(y + 1) * bw + x + 1] == l {
                    continue;
                }
                for qy in y.saturating_sub(r)..=(bh - 1).min(y + 1 + r) {
                    for qx in x.saturating_sub(r)..=(bw - 1).min(x + 1 + r) {
                        near[qy * bw + qx] = true;
                    }
                }
            }
        }
        let field = |is: &dyn Fn(u8) -> bool| -> Vec<f32> {
            let m: Vec<u8> = label.iter().map(|&l| is(l) as u8).collect();
            let mut f: Vec<f32> = m.iter().map(|&v| if v != 0 { c } else { -c }).collect();
            // the outline's segments by every square their box meets
            let mut index: HashMap<usize, Vec<[f64; 4]>> = HashMap::new();
            for ring in smooth_rings(&m, bw, bh, SMOOTH_PASSES) {
                let n = ring.len();
                for q in 0..n / 2 {
                    let (ax, ay, bx, by) = (ring[2 * q], ring[2 * q + 1], ring[(2 * q + 2) % n], ring[(2 * q + 3) % n]);
                    for cy in ay.min(by).floor() as usize..=ay.max(by).floor() as usize {
                        for cx in ax.min(bx).floor() as usize..=ax.max(bx).floor() as usize {
                            index.entry(cy * bw + cx).or_default().push([ax, ay, bx, by]);
                        }
                    }
                }
            }
            // a saddle's two centres off the mask held at the clamp: the strait stays open
            let mut held = vec![false; bw * bh];
            for y in 0..bh - 1 {
                for x in 0..bw - 1 {
                    let i = y * bw + x;
                    let (a, b, cc, d) = (m[i], m[i + 1], m[i + bw + 1], m[i + bw]);
                    if a != cc || b != d || a == b {
                        continue;
                    }
                    if a != 0 {
                        held[i + 1] = true;
                        held[i + bw] = true;
                    } else {
                        held[i] = true;
                        held[i + bw + 1] = true;
                    }
                }
            }
            for y in 0..bh {
                for x in 0..bw {
                    let i = y * bw + x;
                    if !near[i] || held[i] {
                        continue;
                    }
                    let mut d2 = (c * c) as f64;
                    let (fx, fy) = (x as f64, y as f64);
                    for cy in y.saturating_sub(r)..bh.min(y + r) {
                        for cx in x.saturating_sub(r)..bw.min(x + r) {
                            for &[ax, ay, sx, sy] in index.get(&(cy * bw + cx)).into_iter().flatten() {
                                let (vx, vy) = (sx - ax, sy - ay);
                                let l2 = vx * vx + vy * vy;
                                let t = if l2 > 0.0 { ((fx - ax) * vx + (fy - ay) * vy) / l2 } else { 0.0 };
                                let t = t.clamp(0.0, 1.0);
                                let (qx, qy) = (ax + vx * t - fx, ay + vy * t - fy);
                                d2 = d2.min(qx * qx + qy * qy);
                            }
                        }
                    }
                    let d = d2.sqrt() as f32;
                    f[i] = if m[i] != 0 { d } else { -d };
                }
            }
            f
        };
        let s = field(&|l| l != 0);
        let mut t: Vec<Option<Vec<f32>>> = vec![None; NO_PROVINCE as usize + 1];
        t[0] = Some(s.iter().map(|v| -v).collect());
        for id in 1..=NO_PROVINCE {
            if label.contains(&id) {
                t[id as usize] = Some(field(&|l| l == id));
            }
        }
        let mut uni = vec![MIXED; bw * bh];
        for iy in 0..bh - 1 {
            for ix in 0..bw - 1 {
                let l = label[iy * bw + ix];
                if label[iy * bw + ix + 1] == l && label[(iy + 1) * bw + ix] == l && label[(iy + 1) * bw + ix + 1] == l
                {
                    uni[iy * bw + ix] = l;
                }
            }
        }
        LandLaw { big_w: bw, big_h: bh, w, h, label, s, t, uni }
    }

    /// A picture point as a padded square and the fraction into it.
    fn square(&self, px: f64, py: f64) -> (usize, usize, f64, f64) {
        let (x, y) = (px - 0.5 + PAD as f64, py - 0.5 + PAD as f64);
        let (ix, iy) = (x.floor(), y.floor());
        (ix as usize, iy as usize, x - ix, y - iy)
    }

    fn on(&self, px: f64, py: f64) -> bool {
        px >= 0.0 && py >= 0.0 && px < self.w as f64 && py < self.h as f64
    }

    /// landLabelAt: 0 the sea (and off the picture), else the province's id ([`NO_PROVINCE`] for land naming none).
    pub fn label_at(&self, px: f64, py: f64) -> u8 {
        if !self.on(px, py) {
            return 0;
        }
        let (ix, iy, fx, fy) = self.square(px, py);
        let bw = self.big_w;
        let u = self.uni[iy * bw + ix];
        if u != MIXED {
            return u;
        }
        if cubic(&self.s, bw, ix, iy, fx, fy) <= 0.0 {
            return 0;
        }
        let i = iy * bw + ix;
        let ids = [self.label[i], self.label[i + 1], self.label[i + bw], self.label[i + bw + 1]];
        let mut one: i32 = 0;
        for id in ids {
            if id != 0 && id as i32 != one {
                if one != 0 {
                    one = -1;
                    break;
                }
                one = id as i32;
            }
        }
        if one > 0 {
            return one as u8;
        }
        let (mut best, mut bv) = (0u8, f64::NEG_INFINITY);
        for id in ids {
            if id == 0 || id == best {
                continue;
            }
            let v = cubic(self.t[id as usize].as_ref().unwrap(), bw, ix, iy, fx, fy);
            if v > bv || (v == bv && id < best) {
                bv = v;
                best = id;
            }
        }
        best
    }

    /// landSideAt: is a picture point on the land's side of the smooth coast?
    pub fn land_side_at(&self, px: f64, py: f64) -> bool {
        if !self.on(px, py) {
            return false;
        }
        let (ix, iy, fx, fy) = self.square(px, py);
        let u = self.uni[iy * self.big_w + ix];
        if u != MIXED {
            return u != 0;
        }
        cubic(&self.s, self.big_w, ix, iy, fx, fy) > 0.0
    }

    /// provinceLeadAt: does province `p`'s distance stand over province `q`'s at a picture point?
    pub fn province_lead_at(&self, px: f64, py: f64, p: u8, q: u8) -> bool {
        let (ix, iy, fx, fy) = self.square(px, py);
        let field = |id: u8| cubic(self.t[id as usize].as_ref().unwrap(), self.big_w, ix, iy, fx, fy);
        let (vp, vq) = (field(p), field(q));
        vp > vq || (vp == vq && p < q)
    }

    /// coastDepthAt: how far a picture point stands inside the smooth coast, picture units (negative at sea).
    pub fn coast_depth_at(&self, px: f64, py: f64) -> f64 {
        if !self.on(px, py) {
            return -(SMOOTH_CLAMP as f64);
        }
        let (ix, iy, fx, fy) = self.square(px, py);
        cubic(&self.s, self.big_w, ix, iy, fx, fy)
    }

    /// provinceKeyAt on the trace (no canal): the province under a picture point, or None at sea.
    pub fn province_key_at(&self, px: f64, py: f64) -> Option<&'static str> {
        PROVINCE_OF_ID.get(self.label_at(px, py) as usize).copied().filter(|k| !k.is_empty())
    }

    /// provinceKeyBeyondBay: the province a Bay pixel past the Bay stands on (its centre's), None on the Bay or at sea.
    pub fn province_key_beyond_bay(&self, fit: &Fit, px: i32, py: i32) -> Option<&'static str> {
        if crate::in_bay(px, py) {
            return None;
        }
        let (qx, qy) = fit.bay_to_picture(px as f64 + 0.5, py as f64 + 0.5);
        self.province_key_at(qx, qy)
    }
}

/// Catmull-Rom's four weights at t of a span.
fn crw(t: f64) -> [f64; 4] {
    let (t2, t3) = (t * t, t * t * t);
    [(-t3 + 2.0 * t2 - t) / 2.0, (3.0 * t3 - 5.0 * t2 + 2.0) / 2.0, (-3.0 * t3 + 4.0 * t2 + t) / 2.0, (t3 - t2) / 2.0]
}

/// A field read in square (ix, iy) at (fx, fy) into it: Catmull-Rom's cubic over the sixteen centres about it.
fn cubic(f: &[f32], w: usize, ix: usize, iy: usize, fx: f64, fy: f64) -> f64 {
    let (wx, wy) = (crw(fx), crw(fy));
    let mut v = 0.0;
    for (j, wj) in wy.iter().enumerate() {
        let r = (iy - 1 + j) * w + ix - 1;
        let g = |k: usize| f[r + k] as f64;
        v += wj * (wx[0] * g(0) + wx[1] * g(1) + wx[2] * g(2) + wx[3] * g(3));
    }
    v
}

/// coastDistanceAt on a trace's distance field (`dist`, [`sea_distance_field`]): bilinear, picture units.
pub fn coast_distance_at(dist: &[f32], w: usize, h: usize, px: f64, py: f64) -> f64 {
    let (cx, cy) = ((px - 0.5).max(0.0).min((w - 1) as f64), (py - 0.5).max(0.0).min((h - 1) as f64));
    let (x0, y0) = (cx.floor() as usize, cy.floor() as usize);
    let (x1, y1) = ((w - 1).min(x0 + 1), (h - 1).min(y0 + 1));
    let (fx, fy) = (cx - x0 as f64, cy - y0 as f64);
    let d = |x: usize, y: usize| dist[y * w + x] as f64;
    (d(x0, y0) * (1.0 - fx) + d(x1, y0) * fx) * (1.0 - fy) + (d(x0, y1) * (1.0 - fx) + d(x1, y1) * fx) * fy
}

/// pictureLakes: the picture's water no way of water (eight ways round) joins to its border; 1 a lake's.
pub fn picture_lakes(trace: &Trace) -> Vec<u8> {
    let (w, h) = (trace.w, trace.h);
    let mut open = vec![false; w * h];
    let mut stack = Vec::new();
    let reach = |x: usize, y: usize, open: &mut Vec<bool>, stack: &mut Vec<usize>| {
        let i = y * w + x;
        if trace.land[i] == 0 && !open[i] {
            open[i] = true;
            stack.push(i);
        }
    };
    for x in 0..w {
        reach(x, 0, &mut open, &mut stack);
        reach(x, h - 1, &mut open, &mut stack);
    }
    for y in 0..h {
        reach(0, y, &mut open, &mut stack);
        reach(w - 1, y, &mut open, &mut stack);
    }
    while let Some(i) = stack.pop() {
        let (x, y) = ((i % w) as i64, (i / w) as i64);
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (nx, ny) = (x + dx, y + dy);
                if (dx != 0 || dy != 0) && nx >= 0 && ny >= 0 && nx < w as i64 && ny < h as i64 {
                    reach(nx as usize, ny as usize, &mut open, &mut stack);
                }
            }
        }
    }
    (0..w * h).map(|i| (trace.land[i] == 0 && !open[i]) as u8).collect()
}

/// FIT_PPUS: the fit's scales, every quarter from 15 to 21.
pub fn fit_ppus() -> Vec<f64> {
    (0..25).map(|i| 15.0 + i as f64 / 4.0).collect()
}
/// How much the agreement inside the Bay weighs beside the agreement along its edge.
pub const FIT_AREA_WEIGHT: f64 = 0.25;

/// fitBayToPicture's answer: the offset (picture units), the scale, the inside's score of its cells and the seam's of
/// its edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BayFit {
    pub ox: i32,
    pub oy: i32,
    pub ppu: f64,
    pub score: u32,
    pub cells: u32,
    pub seam: u32,
    pub edge: u32,
}

/// fitBayToPicture: where the Bay's land (`bay_land(x, y)`, Bay pixels) agrees best with the picture's - the seam first,
/// the inside at FIT_AREA_WEIGHT - over the scales `ppus` and the offsets `span` each way round `around`.
pub fn fit_bay_to_picture(
    bay_land: impl Fn(i32, i32) -> bool,
    trace: &Trace,
    around: (i32, i32),
    span: i32,
    ppus: &[f64],
) -> Option<BayFit> {
    let (w, land) = (trace.w as i32, &trace.land);
    let px = |x: i32, y: i32| land[(y * w + x) as usize];
    let (mut best, mut best_value) = (None, f64::NEG_INFINITY);
    for &ppu in ppus {
        let (cols, rows) = ((BAY_W / ppu).floor() as i32, (BAY_H / ppu).floor() as i32);
        // four samples a cell, the majority
        let mut mask = vec![0u8; (cols * rows) as usize];
        for j in 0..rows {
            for i in 0..cols {
                let n = [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)]
                    .iter()
                    .filter(|(dx, dy)| {
                        bay_land(((i as f64 + dx) * ppu).floor() as i32, ((j as f64 + dy) * ppu).floor() as i32)
                    })
                    .count();
                mask[(j * cols + i) as usize] = (n >= 2) as u8;
            }
        }
        let m = |i: i32| mask[i as usize];
        let edge = 2 * (cols + rows);
        for oy in around.1 - span..=around.1 + span {
            if oy < 1 || oy + rows + 1 > trace.h as i32 {
                continue;
            }
            for ox in around.0 - span..=around.0 + span {
                if ox < 1 || ox + cols + 1 > w {
                    continue;
                }
                // a cell agrees with the picture's pixel when the pixel is its own value (0 or 1)
                let mut score = 0;
                for j in 0..rows {
                    for i in 0..cols {
                        score += (m(j * cols + i) == px(ox + i, oy + j)) as u32;
                    }
                }
                let mut seam = 0;
                for i in 0..cols {
                    seam += (m(i) == px(ox + i, oy - 1)) as u32;
                    seam += (m((rows - 1) * cols + i) == px(ox + i, oy + rows)) as u32;
                }
                for j in 0..rows {
                    seam += (m(j * cols) == px(ox - 1, oy + j)) as u32;
                    seam += (m(j * cols + cols - 1) == px(ox + cols, oy + j)) as u32;
                }
                let cells = (cols * rows) as u32;
                let value = seam as f64 / edge as f64 + (FIT_AREA_WEIGHT * score as f64) / cells as f64;
                if value > best_value {
                    best_value = value;
                    best = Some(BayFit { ox, oy, ppu, score, cells, seam, edge: edge as u32 });
                }
            }
        }
    }
    best
}
