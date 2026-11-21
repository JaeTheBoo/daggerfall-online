//! src/scenes/naval/worldLanes.js: the world's packet lanes past the Bay and across its edge - the world's lane water,
//! the picture's open sea, a roadstead's mooring cell, a lane's way past the Bay at the picture's scale (an A* over the
//! picture's sea, straightened where the sea holds the line and every leg asked again of the world's lane water), the
//! Bay's mouths and its seaward water, the crossing lanes and their ways, and whether a player is near a lane.
//!
//! Also the two way helpers of src/systems/naval/seaLanes.js these walk (`holdsLine`, `straighten`), which dfo-sysb's
//! `naval::sea_lanes` left out; the rest of that file is dfo-sysb's (`roadstead_of`, `lane_network`).
//! src/world/worldWide/worldLanes.js (the world's lanes of map ids) is here too as [`world_lane_map_id`]; its
//! `worldLaneOf` and `worldLanePixel` are dfo-scenerules `scenes::top::dungeon_identity`.
//!
//! Left to the host: `createWorldLanes` (the book that keeps the lanes and their ways, made again when the ports or
//! the picture move; its Bay lanes walk seaLanes.js `laneWay`, not ported) and `bayLanePorts` (the map directory's
//! read). `rumareSeaPixel` (src/world/rumareWaters.js) and the kernel's sea (src/world/water/kernelSea.js
//! `createKernelSea`) come in as closures.

use std::cell::RefCell;
use std::collections::HashMap;

use dfo_motor::jsmath::{ceil, floor, hypot2, max, min};
use dfo_sysb::naval::sea_lanes::{roadstead_of, LanePort};
use dfo_terrain::tamriel_land::{picture_lakes, Fit, LandLaw, Trace};
use dfo_worldrules::kernel_line::{kernel_line, KernelLine};

/// Native units a map pixel (src/systems/seaRaiders.js NATIVE_PIXEL).
pub const NATIVE_PIXEL: f64 = 32768.0;
const M_PER_NATIVE: f64 = 819.2 / NATIVE_PIXEL;
/// The Bay map's size (BAY_W, BAY_H). BAY-OWN: the Bay's own data.
pub const BAY_W: i64 = 1000;
pub const BAY_H: i64 = 500;
pub const BEYOND_LANE_MAX_PX: f64 = 400.0;
pub const BEYOND_LANE_PATH_PX: f64 = 800.0;
pub const BEYOND_LONE_PX: f64 = 1600.0;
pub const LONE_TRIES: usize = 6;
pub const LANE_NEAR_PX: f64 = 4.0;
pub const MOOR_REACH: i64 = 2;
pub const CROSS_BAY_PATH_PX: f64 = 400.0;
pub const MOUTH_RUN_PX: i64 = 16;
pub const CROSS_LANE_PATH_PX: f64 = CROSS_BAY_PATH_PX + MOUTH_RUN_PX as f64 + BEYOND_LANE_PATH_PX;
/// src/systems/naval/seaLanes.js LANE_PATH_PX: a Bay lane's longest way.
pub const LANE_PATH_PX: f64 = 60.0;
/// src/systems/naval/seaLanes.js LANE_NEIGHBOURS.
pub const LANE_NEIGHBOURS: usize = 2;

/// A native point: x east, z north.
pub type Native = (f64, f64);
/// A pixel test.
pub type PixelTest<'a> = &'a dyn Fn(i64, i64) -> bool;
/// A native-point test.
pub type NativeTest<'a> = &'a dyn Fn(f64, f64) -> bool;

/// src/world/tamriel/tamrielFrame.js inBay. BAY-OWN: inBay itself.
pub fn in_bay(x: i64, y: i64) -> bool {
    x >= 0 && y >= 0 && x < BAY_W && y < BAY_H
}

/// src/world/worldWide/worldGrid.js inWorldGrid on whole pixels.
fn in_world_grid(x: i64, y: i64) -> bool {
    x.abs() < 8192 && y.abs() < 8192
}

fn in_ether(x: i64, y: i64) -> bool {
    i32::try_from(x).is_ok_and(|x| i32::try_from(y).is_ok_and(|y| dfo_terrain::ether::in_ether(x, y)))
}

/// src/world/terrain/terrainSampler.js squareCornersAll: a square's four corner bytes (a byte its square's south-east).
pub fn square_corners_all(byte_is: &dyn Fn(i64, i64) -> bool, x: i64, y: i64) -> bool {
    byte_is(x - 1, y - 1) && byte_is(x, y - 1) && byte_is(x - 1, y) && byte_is(x, y)
}

/// `worldLaneWater`'s `open`: the Bay's own lane water on the Bay; past it, where the land past the Bay stands, on the
/// world's grid outside the Eltheric Ocean's box, the Imperial City's lake or a square whose four corners are the
/// Ocean climate's water. `sea_byte(x, y)` is `water && climate === Ocean`, `rumare` rumareSeaPixel.
pub fn world_lane_open(
    x: i64,
    y: i64,
    bay_open: PixelTest,
    sea_byte: PixelTest,
    rumare: PixelTest,
    beyond: bool,
) -> bool {
    if in_bay(x, y) {
        return bay_open(x, y);
    }
    let sea = |px: i64, py: i64| sea_byte(px, py) || rumare(px, py);
    beyond && in_world_grid(x, y) && !in_ether(x, y) && (rumare(x, y) || square_corners_all(&sea, x, y))
}

/// `openNative`: a native point's pixel, floored (z north, the map's rows south).
pub fn open_native(open: PixelTest, x: f64, z: f64) -> bool {
    open(floor(x / NATIVE_PIXEL) as i64, 499 - floor(z / NATIVE_PIXEL) as i64)
}

/// `bayLaneWater`: a Bay pixel whose square is sea at its four corners (`sea_byte` water and the Ocean's climate).
pub fn bay_lane_water(sea_byte: PixelTest, x: i64, y: i64) -> bool {
    in_bay(x, y) && square_corners_all(sea_byte, x, y)
}

/// `onWorldSea`: the Bay's map or the Eltheric Ocean's box, and past them the world's grid where the land past the
/// Bay stands.
pub fn on_world_sea(x: i64, y: i64, beyond: bool) -> bool {
    in_bay(x, y) || in_ether(x, y) || (beyond && in_world_grid(x, y))
}

/// `beyondPathPx`: the longest a lane's way past the Bay runs - BEYOND_LANE_PATH_PX, twice a canal harbour's reach
/// at either end, or a lone port's lane its own `path`.
pub fn beyond_path_px(reach_a: Option<f64>, reach_b: Option<f64>, path: Option<f64>) -> f64 {
    max(max(BEYOND_LANE_PATH_PX, 2.0 * max(reach_a.unwrap_or(0.0), reach_b.unwrap_or(0.0))), path.unwrap_or(0.0))
}

/// The picture as the lanes read it: the trace's size, the fit, and the open sea.
pub struct Picture<'a> {
    pub w: i64,
    pub h: i64,
    pub fit: Fit,
    pub sea: &'a dyn Fn(i64, i64) -> bool,
}

impl Picture<'_> {
    pub fn bay_rect(&self) -> (f64, f64, f64, f64) {
        let (x0, y0) = self.fit.bay_to_picture(0.0, 0.0);
        let (x1, y1) = self.fit.bay_to_picture(BAY_W as f64, BAY_H as f64);
        (x0, y0, x1, y1)
    }

    /// A picture point's native point.
    pub fn native(&self, p: (f64, f64)) -> Native {
        let (mx, my) = self.fit.picture_to_bay(p.0, p.1);
        (mx * NATIVE_PIXEL, (500.0 - my) * NATIVE_PIXEL)
    }
}

/// `pictureSeaMask`: a picture cell of the trace's water its border joins (the lakes left out) that no part of the
/// Bay's rectangle covers, by the land's smooth law at the cell's centre; each cell's answer kept.
pub struct SeaMask {
    w: i64,
    h: i64,
    law: LandLaw,
    lakes: Vec<u8>,
    bay: (f64, f64, f64, f64),
    kept: RefCell<Vec<u8>>,
}

impl SeaMask {
    pub fn new(trace: &Trace, fit: &Fit) -> Self {
        let (x0, y0) = fit.bay_to_picture(0.0, 0.0);
        let (x1, y1) = fit.bay_to_picture(BAY_W as f64, BAY_H as f64);
        SeaMask {
            w: trace.w as i64,
            h: trace.h as i64,
            law: LandLaw::new(trace),
            lakes: picture_lakes(trace),
            bay: (x0, y0, x1, y1),
            kept: RefCell::new(vec![0; trace.w * trace.h]),
        }
    }

    pub fn is_sea(&self, x: i64, y: i64) -> bool {
        if !(x >= 0 && y >= 0 && x < self.w && y < self.h) {
            return false;
        }
        let k = (y * self.w + x) as usize;
        let mut kept = self.kept.borrow_mut();
        if kept[k] == 0 {
            let (bx0, by0, bx1, by1) = self.bay;
            let (xf, yf) = (x as f64, y as f64);
            let at = self.law.label_at(xf + 0.5, yf + 0.5) == 0
                && self.lakes[k] == 0
                && !(xf + 1.0 > bx0 && xf < bx1 && yf + 1.0 > by0 && yf < by1);
            kept[k] = if at { 1 } else { 2 };
        }
        kept[k] == 1
    }
}

/// `moorCell`: the picture cell a roadstead moors off - its own when that is open sea; else the open-sea cell within
/// MOOR_REACH whose centre lies nearest it and is reached straight (`holds`); ties to the first in rows.
pub fn moor_cell(
    px: f64,
    py: f64,
    sea: &dyn Fn(i64, i64) -> bool,
    native: &dyn Fn((f64, f64)) -> Native,
    holds: &mut dyn FnMut(Native, Native) -> bool,
) -> Option<(i64, i64)> {
    let (cx, cy) = (floor(px) as i64, floor(py) as i64);
    if sea(cx, cy) {
        return Some((cx, cy));
    }
    let mut near = Vec::new();
    for dy in -MOOR_REACH..=MOOR_REACH {
        for dx in -MOOR_REACH..=MOOR_REACH {
            if sea(cx + dx, cy + dy) {
                near.push((hypot2((cx + dx) as f64 + 0.5 - px, (cy + dy) as f64 + 0.5 - py), cx + dx, cy + dy));
            }
        }
    }
    near.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let at = native((px, py));
    near.into_iter().find(|&(_, x, y)| holds(at, native((x as f64 + 0.5, y as f64 + 0.5)))).map(|(_, x, y)| (x, y))
}

/// A native point's map pixel point (x east, y south).
fn px_of(p: Native) -> (f64, f64) {
    (p.0 / NATIVE_PIXEL, 500.0 - p.1 / NATIVE_PIXEL)
}

/// `nearWay`: whether `here` (map pixels) lies within `pad` of a way's legs.
pub fn near_way(pts: &[Native], here: (f64, f64), pad: f64) -> bool {
    pts.windows(2).any(|w| {
        let (a, b) = (px_of(w[0]), px_of(w[1]));
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l2 = dx * dx + dy * dy;
        let t = if l2 != 0.0 { max(0.0, min(1.0, ((here.0 - a.0) * dx + (here.1 - a.1) * dy) / l2)) } else { 0.0 };
        hypot2(a.0 + t * dx - here.0, a.1 + t * dy - here.1) <= pad
    })
}

/// src/systems/naval/seaLanes.js `holdsLine`: whether the line between two native points holds to the water - every
/// map pixel it crosses between its ends' own (a grid walk; through a corner both pixels beside it).
pub fn holds_line(a: Native, b: Native, water_native: NativeTest) -> bool {
    let p = NATIVE_PIXEL;
    let (dx, dz) = (b.0 - a.0, b.1 - a.1);
    let sign = |v: f64| {
        if v > 0.0 {
            1.0
        } else if v < 0.0 {
            -1.0
        } else {
            0.0
        }
    };
    let (sx, sz) = (sign(dx), sign(dz));
    let (mut cx, mut cz) = (floor(a.0 / p), floor(a.1 / p));
    let (ex, ez) = (floor(b.0 / p), floor(b.1 / p));
    let tdx = if sx != 0.0 { p / dx.abs() } else { f64::INFINITY };
    let tdz = if sz != 0.0 { p / dz.abs() } else { f64::INFINITY };
    let mut tx =
        if sx != 0.0 { (if sx > 0.0 { (cx + 1.0) * p - a.0 } else { a.0 - cx * p }) / dx.abs() } else { f64::INFINITY };
    let mut tz =
        if sz != 0.0 { (if sz > 0.0 { (cz + 1.0) * p - a.1 } else { a.1 - cz * p }) / dz.abs() } else { f64::INFINITY };
    let at = |i: f64, k: f64| (i == ex && k == ez) || water_native((i + 0.5) * p, (k + 0.5) * p);
    let mut left = (ex - cx).abs() + (ez - cz).abs();
    while left > 0.0 && (cx != ex || cz != ez) {
        if (tx - tz).abs() < 1e-9 {
            if !at(cx + sx, cz) || !at(cx, cz + sz) {
                return false;
            }
            cx += sx;
            cz += sz;
            tx += tdx;
            tz += tdz;
            left -= 1.0;
        } else if tx < tz {
            cx += sx;
            tx += tdx;
        } else {
            cz += sz;
            tz += tdz;
        }
        if !at(cx, cz) {
            return false;
        }
        left -= 1.0;
    }
    true
}

/// kernelLine(a, b, kernel, true, true) === true.
fn kernel_holds(a: Native, b: Native, kernel: Option<NativeTest>) -> bool {
    match kernel {
        None => true,
        Some(k) => {
            let mut s = |x: f64, z: f64| k(x, z);
            kernel_line(a, b, Some(&mut s), true, true) == KernelLine::Clear
        }
    }
}

/// A map pixel's centre in native units (src/world/worldWide/worldGrid.js nativeOfPixel's corner plus half).
fn centre_of(x: i64, y: i64) -> Native {
    (x as f64 * NATIVE_PIXEL + NATIVE_PIXEL / 2.0, (499 - y) as f64 * NATIVE_PIXEL + NATIVE_PIXEL / 2.0)
}

/// src/systems/naval/seaLanes.js `straighten`: a pixel way straightened - from each point on to the farthest the
/// water holds a line to; a leg the kernel's sea refuses straightened again over its own stretch, galloped out and
/// halved back, the kernel asked of every reach. Native points.
pub fn straighten(pixels: &[(i64, i64)], water_native: NativeTest, kernel: Option<NativeTest>) -> Vec<Native> {
    let pts: Vec<Native> = pixels.iter().map(|&(x, y)| centre_of(x, y)).collect();
    if pts.len() <= 2 {
        return pts;
    }
    let wet = |i: usize, j: usize| holds_line(pts[i], pts[j], water_native);
    let sea = |i: usize, j: usize| kernel_holds(pts[i], pts[j], kernel);
    let mut coarse = vec![0];
    let mut i = 0;
    let hi = pts.len() - 1;
    while i < hi {
        let mut j = hi;
        while j > i + 1 && !wet(i, j) {
            j -= 1;
        }
        coarse.push(j);
        i = j;
    }
    let mut out = vec![0];
    for q in 1..coarse.len() {
        let (i, j) = (coarse[q - 1], coarse[q]);
        if kernel.is_none() || j == i + 1 || sea(i, j) {
            out.push(j);
            continue;
        }
        let ok = |a: usize, b: usize| wet(a, b) && sea(a, b);
        let mut k = i;
        while k < j {
            let (mut good, mut step) = (k + 1, 1);
            if ok(k, j) {
                good = j;
            } else {
                while good + step < j && ok(k, good + step) {
                    good += step;
                    step *= 2;
                }
                let mut bad = (good + step).min(j);
                while bad - good > 1 {
                    let mid = (good + bad) >> 1;
                    if ok(k, mid) {
                        good = mid;
                    } else {
                        bad = mid;
                    }
                }
            }
            out.push(good);
            k = good;
        }
    }
    out.into_iter().map(|i| pts[i]).collect()
}

/// The JS's open list: a binary heap on f, `[f, x, y]`, sifted exactly as the JS sifts (ties pop in its order).
struct Heap(Vec<[f64; 3]>);

impl Heap {
    fn push(&mut self, n: [f64; 3]) {
        let h = &mut self.0;
        h.push(n);
        let mut i = h.len() - 1;
        while i > 0 {
            let p = (i - 1) >> 1;
            if h[p][0] <= h[i][0] {
                break;
            }
            h.swap(p, i);
            i = p;
        }
    }

    fn pop(&mut self) -> Option<[f64; 3]> {
        let h = &mut self.0;
        let last = h.pop()?;
        if h.is_empty() {
            return Some(last);
        }
        let top = std::mem::replace(&mut h[0], last);
        let mut i = 0;
        loop {
            let (l, r) = (2 * i + 1, 2 * i + 2);
            let mut m = i;
            if l < h.len() && h[l][0] < h[m][0] {
                m = l;
            }
            if r < h.len() && h[r][0] < h[m][0] {
                m = r;
            }
            if m == i {
                break;
            }
            h.swap(m, i);
            i = m;
        }
        Some(top)
    }
}

/// A way: native points, roadstead to roadstead, and its length in metres.
#[derive(Debug, Clone, PartialEq)]
pub struct Way {
    pub pts: Vec<Native>,
    pub len: f64,
}

fn way_len(pts: &[Native]) -> f64 {
    let mut len = 0.0;
    for i in 1..pts.len() {
        len += hypot2(pts[i].0 - pts[i - 1].0, pts[i].1 - pts[i - 1].1) * M_PER_NATIVE;
    }
    len
}

/// The search's answer: its way and its chain's cost (map pixels).
pub struct Search {
    pub way: Way,
    pub chain_px: f64,
}

/// `beyondSearch`: a lane's way past the Bay at the picture's scale under the cap `max_px` (map pixels), from
/// roadstead `a` to `b` (Bay pixels); `chain_only` the search alone. None: a roadstead with no cell to moor off, or
/// no way under the cap.
pub fn beyond_search(
    pic: &Picture,
    a: (i64, i64),
    b: (i64, i64),
    open_native: NativeTest,
    kernel: Option<NativeTest>,
    max_px: f64,
    chain_only: bool,
) -> Option<Search> {
    let (w, h) = (pic.w, pic.h);
    let sea = pic.sea;
    let (ax, ay) = pic.fit.bay_to_picture(a.0 as f64 + 0.5, a.1 as f64 + 0.5);
    let (bx, by) = pic.fit.bay_to_picture(b.0 as f64 + 0.5, b.1 as f64 + 0.5);
    let native = |p: (f64, f64)| pic.native(p);
    let holds_native = |p: Native, q: Native| holds_line(p, q, open_native) && kernel_holds(p, q, kernel);
    let from = moor_cell(ax, ay, sea, &native, &mut |p, q| holds_native(p, q))?;
    let to = moor_cell(bx, by, sea, &native, &mut |p, q| holds_native(p, q))?;
    let ppu = pic.fit.ppu;
    let max_g = max_px / ppu;
    let key = |x: i64, y: i64| (y * w + x) as usize;
    let n = (w * h) as usize;
    let mut g = vec![f64::INFINITY; n];
    let mut came = vec![-1i64; n];
    let mut shut = vec![false; n];
    let h_est = |x: i64, y: i64| hypot2((x - to.0) as f64, (y - to.1) as f64);
    let mut heap = Heap(vec![[h_est(from.0, from.1), from.0 as f64, from.1 as f64]]);
    g[key(from.0, from.1)] = 0.0;
    let mut held: HashMap<usize, bool> = HashMap::new();
    let mut corner_holds = |k: usize, x: i64, y: i64, dx: i64, dy: i64| {
        let c = k * 8 + ((dy + 1) * 2 + (dx + 1) / 2) as usize;
        *held.entry(c).or_insert_with(|| {
            holds_line(
                native((x as f64 + 0.5, y as f64 + 0.5)),
                native(((x + dx) as f64 + 0.5, (y + dy) as f64 + 0.5)),
                open_native,
            )
        })
    };
    let mut found = false;
    while let Some([_, xf, yf]) = heap.pop() {
        let (x, y) = (xf as i64, yf as i64);
        let k = key(x, y);
        if shut[k] {
            continue;
        }
        shut[k] = true;
        if (x, y) == to {
            found = true;
            break;
        }
        for dy in -1..=1 {
            for dx in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let (nx, ny) = (x + dx, y + dy);
                if !sea(nx, ny)
                    || (dx != 0 && dy != 0 && (!sea(x + dx, y) || !sea(x, y + dy)) && !corner_holds(k, x, y, dx, dy))
                {
                    continue;
                }
                let ng = g[k] + if dx != 0 && dy != 0 { std::f64::consts::SQRT_2 } else { 1.0 };
                let nk = key(nx, ny);
                if ng >= g[nk] || ng > max_g {
                    continue;
                }
                g[nk] = ng;
                came[nk] = k as i64;
                heap.push([ng + h_est(nx, ny), nx as f64, ny as f64]);
            }
        }
    }
    if !found {
        return None;
    }
    let chain_px = g[key(to.0, to.1)] * ppu;
    if chain_only {
        return Some(Search { way: Way { pts: Vec::new(), len: 0.0 }, chain_px });
    }
    let mut cells = Vec::new();
    let mut k = key(to.0, to.1) as i64;
    while k >= 0 {
        cells.push(((k % w) as f64 + 0.5, (k / w) as f64 + 0.5));
        k = came[k as usize];
    }
    cells.reverse();
    let own_a = from == (floor(ax) as i64, floor(ay) as i64);
    let own_b = to == (floor(bx) as i64, floor(by) as i64);
    let mid: Vec<(f64, f64)> = if cells.len() > 1 {
        let mut m = Vec::new();
        if !own_a {
            m.push(cells[0]);
        }
        m.extend_from_slice(&cells[1..cells.len() - 1]);
        if !own_b {
            m.push(cells[cells.len() - 1]);
        }
        m
    } else if own_a && own_b {
        Vec::new()
    } else {
        cells
    };
    let mut chain = vec![(ax, ay)];
    chain.extend(mid);
    chain.push((bx, by));
    let holds_pic = |p: (f64, f64), q: (f64, f64)| {
        let n = max(1.0, ceil(hypot2(q.0 - p.0, q.1 - p.1) * 4.0)) as i64;
        (1..n).all(|i| {
            let i = i as f64;
            let nf = n as f64;
            sea(floor(p.0 + ((q.0 - p.0) * i) / nf) as i64, floor(p.1 + ((q.1 - p.1) * i) / nf) as i64)
        })
    };
    let mut pts = vec![native(chain[0])];
    let mut i = 0;
    while i < chain.len() - 1 {
        let mut j = chain.len() - 1;
        while j > i + 1 && !holds_pic(chain[i], chain[j]) {
            j -= 1;
        }
        let (pa, pb) = (native(chain[i]), native(chain[j]));
        if j == i + 1 || holds_native(pa, pb) {
            pts.push(pb);
        } else {
            for c in &chain[i + 1..=j] {
                pts.push(native(*c));
            }
        }
        i = j;
    }
    let len = way_len(&pts);
    Some(Search { way: Way { pts, len }, chain_px })
}

/// `beyondLaneWay`: the way of a lane past the Bay under its cap (`beyond_path_px`).
pub fn beyond_lane_way(
    pic: &Picture,
    a: (i64, i64),
    b: (i64, i64),
    cap_px: f64,
    open_native: NativeTest,
    kernel: Option<NativeTest>,
) -> Option<Way> {
    beyond_search(pic, a, b, open_native, kernel, cap_px, false).map(|s| s.way)
}

/// `beyondFarPath`: the length (map pixels, rounded up) of a lane past the Bay's search over the picture's whole sea.
pub fn beyond_far_path(
    pic: &Picture,
    a: (i64, i64),
    b: (i64, i64),
    open_native: NativeTest,
    kernel: Option<NativeTest>,
) -> Option<f64> {
    beyond_search(pic, a, b, open_native, kernel, f64::INFINITY, true).map(|s| ceil(s.chain_px))
}

/// `beyondReaches`: whether a lane past the Bay has a way under its cap.
pub fn beyond_reaches(
    pic: &Picture,
    a: (i64, i64),
    b: (i64, i64),
    cap_px: f64,
    open_native: NativeTest,
    kernel: Option<NativeTest>,
) -> bool {
    beyond_search(pic, a, b, open_native, kernel, cap_px, true).is_some()
}

/// A mouth of the Bay: the edge pixel, the pixel out, and the run's pixels after the edge's to it.
#[derive(Debug, Clone, PartialEq)]
pub struct Mouth {
    pub at: (i64, i64),
    pub out: (i64, i64),
    pub run: Vec<(i64, i64)>,
}

/// `bayMouths`: each pixel of the Bay's lane water on its map's edge whose run straight out is the world's lane water
/// up to the first pixel whose picture cell the Bay's rectangle does not cover, that cell the picture's open sea -
/// within MOUTH_RUN_PX. The edges in turn (north, south, west, east).
pub fn bay_mouths(pic: &Picture, bay_open: PixelTest, open: PixelTest) -> Vec<Mouth> {
    let (bx0, by0, bx1, by1) = pic.bay_rect();
    type Edge<'a> = (i64, &'a dyn Fn(i64) -> (i64, i64), (i64, i64));
    let edges: [Edge; 4] = [
        (BAY_W, &|u| (u, 0), (0, -1)),
        (BAY_W, &|u| (u, BAY_H - 1), (0, 1)),
        (BAY_H, &|u| (0, u), (-1, 0)),
        (BAY_H, &|u| (BAY_W - 1, u), (1, 0)),
    ];
    let mut out = Vec::new();
    for (len, at, o) in edges {
        for u in 0..len {
            let (x, y) = at(u);
            if !bay_open(x, y) {
                continue;
            }
            let mut run = Vec::new();
            for k in 1..=MOUTH_RUN_PX {
                let (px, py) = (x + o.0 * k, y + o.1 * k);
                if !open(px, py) {
                    break;
                }
                run.push((px, py));
                let (cxf, cyf) = pic.fit.bay_to_picture(px as f64 + 0.5, py as f64 + 0.5);
                let (cx, cy) = (floor(cxf), floor(cyf));
                if cx + 1.0 > bx0 && cx < bx1 && cy + 1.0 > by0 && cy < by1 {
                    continue;
                }
                if (pic.sea)(cx as i64, cy as i64) {
                    out.push(Mouth { at: (x, y), out: (px, py), run: run.clone() });
                }
                break;
            }
        }
    }
    out
}

/// `baySeaward`: every pixel of the Bay's lane water a boat sails to from a mouth (eight neighbours, no corner cut
/// past land), one byte a Bay pixel.
pub fn bay_seaward(bay_open: PixelTest, mouths: &[Mouth]) -> Vec<u8> {
    let w = BAY_W;
    let mut seen = vec![0u8; (BAY_W * BAY_H) as usize];
    let mut queue = Vec::new();
    for m in mouths {
        let k = (m.at.1 * w + m.at.0) as usize;
        if seen[k] == 0 {
            seen[k] = 1;
            queue.push(k);
        }
    }
    let mut head = 0;
    while head < queue.len() {
        let k = queue[head] as i64;
        head += 1;
        let (x, y) = (k % w, k / w);
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (nx, ny) = (x + dx, y + dy);
                if (dx == 0 && dy == 0) || !in_bay(nx, ny) {
                    continue;
                }
                let nk = (ny * w + nx) as usize;
                if seen[nk] != 0
                    || !bay_open(nx, ny)
                    || (dx != 0 && dy != 0 && (!bay_open(x + dx, y) || !bay_open(x, y + dy)))
                {
                    continue;
                }
                seen[nk] = 1;
                queue.push(nk);
            }
        }
    }
    seen
}

/// A crossing lane: its key and its two ports (with their roadsteads), the Bay's first.
#[derive(Debug, Clone, PartialEq)]
pub struct CrossLane {
    pub key: String,
    pub a: LanePort,
    pub b: LanePort,
}

fn js_id(v: f64) -> String {
    dfo_js::num_str(v)
}

/// `crossLanes`: each port past the Bay with a roadstead on the world's lane water to its LANE_NEIGHBOURS nearest of
/// the Bay's ports whose roadstead is seaward, within `max_px` between roadsteads, the nearer first (then the lower
/// id); each pair once.
pub fn cross_lanes(
    far: &[LanePort],
    bay: &[LanePort],
    open: PixelTest,
    bay_open: PixelTest,
    seaward: &[u8],
    max_px: f64,
) -> Vec<CrossLane> {
    let by_id = |p: &&LanePort, q: &&LanePort| p.id.partial_cmp(&q.id).unwrap_or(std::cmp::Ordering::Equal);
    let mut ours: Vec<&LanePort> = bay.iter().collect();
    ours.sort_by(by_id);
    let ours: Vec<LanePort> = ours
        .into_iter()
        .filter_map(|p| {
            let road = roadstead_of(p.px, p.py, bay_open, false)?;
            (seaward[(road.1 * BAY_W + road.0) as usize] != 0).then(|| LanePort { road: Some(road), ..p.clone() })
        })
        .collect();
    let mut fars: Vec<&LanePort> = far.iter().collect();
    fars.sort_by(by_id);
    let mut pairs: Vec<CrossLane> = Vec::new();
    for f in fars {
        let Some(road) = roadstead_of(f.px, f.py, open, true) else { continue };
        let p = LanePort { road: Some(road), ..f.clone() };
        let mut near: Vec<(&LanePort, f64)> = ours
            .iter()
            .map(|q| {
                let r = q.road.unwrap();
                (q, hypot2((r.0 - road.0) as f64, (r.1 - road.1) as f64))
            })
            .filter(|x| x.1 <= max_px)
            .collect();
        near.sort_by(|x, y| {
            let d = x.1 - y.1;
            let d = if d != 0.0 { d } else { x.0.id - y.0.id };
            d.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
        });
        for (q, _) in near.into_iter().take(LANE_NEIGHBOURS) {
            let key = format!("{}-{}", js_id(q.id), js_id(p.id));
            if !pairs.iter().any(|l| l.key == key) {
                pairs.push(CrossLane { key, a: q.clone(), b: p.clone() });
            }
        }
    }
    pairs
}

/// `crossLaneWay`: the first leg an A* over the Bay's lane water from the Bay's roadstead `from` to the first mouth
/// it reaches, leaning to the far roadstead `to`, no longer than CROSS_BAY_PATH_PX, straightened with the mouth's run;
/// the second `beyondLaneWay`'s from the mouth's pixel out to the far roadstead (its own cap BEYOND_LANE_PATH_PX, or a
/// canal harbour's `cap_px`).
#[allow(clippy::too_many_arguments)]
pub fn cross_lane_way(
    pic: &Picture,
    from: (i64, i64),
    to: (i64, i64),
    cap_px: f64,
    bay_open: PixelTest,
    open_native: NativeTest,
    mouths: &[Mouth],
    kernel: Option<NativeTest>,
) -> Option<Way> {
    if mouths.is_empty() || !in_bay(from.0, from.1) || !bay_open(from.0, from.1) {
        return None;
    }
    let w = BAY_W;
    let mut at: HashMap<i64, &Mouth> = HashMap::new();
    for m in mouths {
        at.insert(m.at.1 * w + m.at.0, m);
    }
    let n = (BAY_W * BAY_H) as usize;
    let mut g = vec![f64::INFINITY; n];
    let mut came = vec![-1i64; n];
    let mut shut = vec![false; n];
    let h_est = |x: i64, y: i64| hypot2((x - to.0) as f64, (y - to.1) as f64);
    let mut heap = Heap(vec![[h_est(from.0, from.1), from.0 as f64, from.1 as f64]]);
    g[(from.1 * w + from.0) as usize] = 0.0;
    let mut mouth = None;
    while let Some([_, xf, yf]) = heap.pop() {
        let (x, y) = (xf as i64, yf as i64);
        let k = y * w + x;
        if shut[k as usize] {
            continue;
        }
        shut[k as usize] = true;
        mouth = at.get(&k).copied();
        if mouth.is_some() {
            break;
        }
        for dy in -1..=1 {
            for dx in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let (nx, ny) = (x + dx, y + dy);
                if !in_bay(nx, ny)
                    || !bay_open(nx, ny)
                    || (dx != 0 && dy != 0 && (!bay_open(x + dx, y) || !bay_open(x, y + dy)))
                {
                    continue;
                }
                let ng = g[k as usize] + if dx != 0 && dy != 0 { std::f64::consts::SQRT_2 } else { 1.0 };
                let nk = (ny * w + nx) as usize;
                if ng >= g[nk] || ng > CROSS_BAY_PATH_PX {
                    continue;
                }
                g[nk] = ng;
                came[nk] = k;
                heap.push([ng + h_est(nx, ny), nx as f64, ny as f64]);
            }
        }
    }
    let mouth = mouth?;
    let sailed = beyond_lane_way(pic, mouth.out, to, cap_px, open_native, kernel)?;
    let mut cells = Vec::new();
    let mut k = mouth.at.1 * w + mouth.at.0;
    while k >= 0 {
        cells.push((k % w, k / w));
        k = came[k as usize];
    }
    cells.reverse();
    cells.extend_from_slice(&mouth.run);
    let mut pts = straighten(&cells, open_native, kernel);
    pts.extend_from_slice(&sailed.pts[1..]);
    let len = way_len(&pts);
    Some(Way { pts, len })
}

/// What `near` reads of a lane.
pub struct NearLane<'a> {
    pub a_road: (i64, i64),
    pub b_road: (i64, i64),
    /// The lane's first port's map pixel (a Bay lane's port is on the Bay).
    pub a_px: (i64, i64),
    pub cross: bool,
    /// A long lane past the Bay: its way, if it has one.
    pub long_way: Option<Option<&'a [Native]>>,
    /// `beyondPathPx(lane)`.
    pub path_px: f64,
}

/// `near(lane, here, pad)`: whether a player at map pixel `here` may have a packet of the lane in reach - on the Bay
/// within half the longest Bay way of a port; across the edge within the ellipse of CROSS_LANE_PATH_PX; a long lane
/// past the Bay within `pad` of its way; else the ellipse its roadsteads bound for its cap.
pub fn lane_near(l: &NearLane, here: (f64, f64), pad: f64) -> bool {
    let da = hypot2(l.a_road.0 as f64 - here.0, l.a_road.1 as f64 - here.1);
    let db = hypot2(l.b_road.0 as f64 - here.0, l.b_road.1 as f64 - here.1);
    if l.cross {
        return da + db <= CROSS_LANE_PATH_PX + 2.0 * pad;
    }
    if in_bay(l.a_px.0, l.a_px.1) {
        return min(da, db) <= LANE_PATH_PX / 2.0 + pad;
    }
    if let Some(way) = l.long_way {
        return way.is_some_and(|pts| near_way(pts, here, pad));
    }
    da + db <= l.path_px + 2.0 * pad
}

/// src/world/worldWide/worldLanes.js `worldLaneMapId`: a world pixel's map id in a lane (SPAWN_WORLD_LANE 0x380 or
/// ABYSS_WORLD_LANE 0x600) - the lane plus the key's top bits in the high 12, a flag, the key's low 19. None (the JS
/// throws) for a lane that is none or a pixel off the world's grid.
pub fn world_lane_map_id(lane: u32, px: f64, py: f64) -> Option<u32> {
    if lane != 0x380 && lane != 0x600 {
        return None;
    }
    let whole = |v: f64| v.is_finite() && v == v.trunc();
    if !(whole(px) && whole(py) && px.abs() < 8192.0 && py.abs() < 8192.0) {
        return None;
    }
    let key = dfo_intent::world_pixel_key(px as i32, py as i32);
    Some(((lane + (key >> 19)) << 20) | 0x80000 | (key & 0x7ffff))
}

/// `isWorldLaneMapId`.
pub fn is_world_lane_map_id(id: f64) -> bool {
    dfo_scenerules::scenes::top::dungeon_identity::world_lane_of(id).is_some()
}
