//! The water's grid for one hull (src/systems/naval/shipLife.js `createWaterGrid`): `path(from, to)`, the points from
//! `from` to `to` through open water with the corners straightened, or none within the node cap; `clear(a, b)`, whether
//! the line between floats her; `open`, `run`, `room` and the expansions the last way cost. A hull's sizes, drafts and
//! the grid's clearance (`gridClearOf`) are dfo-sysb `naval::ship_life`'s; the search, the soundings and the
//! straightening are ported here, sounding the host's water in the JS's own order (a host that keeps what it was asked,
//! as the harbour book does, reads the same questions).

use std::collections::{HashMap, HashSet};

use dfo_motor::jsmath::{cos, hypot2, sin};
use dfo_sysb::naval::ship_life::{grid_clear_of, PATH_NODES, WATER_CELL};

/// A cell sounds each of its eight spokes this often (m) out to its clearance.
pub const SPOKE_STEP_M: f64 = 3.0;
/// The coarse search's cells, this many of the grid's a side.
pub const COARSE_K: i64 = 4;
/// The expansions a whole way may spend, this many times the node cap.
pub const PATH_BUDGET_K: f64 = 3.0;
/// The coarse search's lean toward its goal.
pub const COARSE_GREED: f64 = 1.5;
/// A leg's water abeam (m), past LEG_END_M off either end.
pub const LEG_MARGIN: f64 = 45.0;
pub const LEG_END_M: f64 = 60.0;
/// A leg's water sampled every this many cells.
pub const CLEAR_STEP: f64 = 0.25;

const TAU: f64 = std::f64::consts::PI * 2.0;

/// The host's built ground's lattice (`isWater.tile()`): its tile's size and origin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tile {
    pub size: f64,
    pub x0: f64,
    pub z0: f64,
}

/// The host's water: `Some(true)` water, `Some(false)` land, `None` ground not yet built (it closes a cell for now and
/// is never kept).
pub type IsWater<'a> = &'a dyn Fn(f64, f64, i64) -> Option<bool>;

/// `Math.sign`: zero for zero (and NaN for NaN), where `f64::signum` answers one.
fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}

/// A JS number's truth.
fn truthy(x: f64) -> bool {
    x != 0.0 && !x.is_nan()
}

fn dist2(a: [f64; 2], b: [f64; 2]) -> f64 {
    hypot2(a[0] - b[0], a[1] - b[1])
}

/// Which cells and steps a search walks: the grid's own, or the coarse cells between two of its cells.
#[derive(Clone, Copy)]
enum Over {
    Fine,
    Coarse { s: [i64; 2], g: [i64; 2], cs: [i64; 2], cg: [i64; 2] },
}

/// `createWaterGrid({ isWater, hull, cell, nodeCap })`.
pub struct WaterGrid<'a> {
    is_water: IsWater<'a>,
    tile: Option<&'a dyn Fn() -> Option<Tile>>,
    hull: i64,
    pub cell: f64,
    node_cap: f64,
    rc: f64,
    cache: HashMap<(i64, i64), bool>,
    steps: HashMap<(i64, i64, i64, i64), bool>,
    expansions: f64,
    capped: bool,
}

impl<'a> WaterGrid<'a> {
    /// The grid with the JS's defaults: WATER_CELL cells, PATH_NODES the cap.
    pub fn new(is_water: IsWater<'a>, tile: Option<&'a dyn Fn() -> Option<Tile>>, hull: i64) -> Self {
        Self::with(is_water, tile, hull, WATER_CELL, PATH_NODES)
    }

    /// `tile` the host's lattice where it has one (`isWater.tile`).
    pub fn with(
        is_water: IsWater<'a>,
        tile: Option<&'a dyn Fn() -> Option<Tile>>,
        hull: i64,
        cell: f64,
        node_cap: f64,
    ) -> Self {
        WaterGrid {
            is_water,
            tile,
            hull,
            cell,
            node_cap,
            rc: grid_clear_of(hull, cell),
            cache: HashMap::new(),
            steps: HashMap::new(),
            expansions: 0.0,
            capped: false,
        }
    }

    /// The expansions the last way sought spent.
    pub fn expansions(&self) -> f64 {
        self.expansions
    }

    fn centre(&self, i: i64, k: i64) -> [f64; 2] {
        [(i as f64 + 0.5) * self.cell, (k as f64 + 0.5) * self.cell]
    }

    fn water(&self, x: f64, z: f64) -> bool {
        (self.is_water)(x, z, self.hull) == Some(true)
    }

    /// Whether cell (i, k) is open: water at its centre and along its eight spokes out to the grid's clearance.
    pub fn open(&mut self, i: i64, k: i64) -> bool {
        if let Some(v) = self.cache.get(&(i, k)) {
            return *v;
        }
        let [x, z] = self.centre(i, k);
        let mut sure = true;
        let mut at = |px: f64, pz: f64| {
            let w = (self.is_water)(px, pz, self.hull);
            if w.is_none() {
                sure = false;
            }
            w == Some(true)
        };
        let mut v = at(x, z);
        let rc = self.rc;
        let mut a = 0;
        while v && a < 8 {
            let t = (f64::from(a) / 8.0) * TAU;
            let (sx, sz) = (sin(t), cos(t));
            let mut r = SPOKE_STEP_M.min(rc);
            while v {
                v = at(x + sx * r, z + sz * r);
                if r >= rc {
                    break;
                }
                r = (r + SPOKE_STEP_M).min(rc);
            }
            a += 1;
        }
        if sure {
            self.cache.insert((i, k), v);
        }
        v
    }

    /// Water at `p` and the grid's clearance round it.
    pub fn room(&self, p: [f64; 2]) -> bool {
        if !self.water(p[0], p[1]) {
            return false;
        }
        for a in 0..8 {
            let t = (f64::from(a) / 8.0) * TAU;
            if !self.water(p[0] + sin(t) * self.rc, p[1] + cos(t) * self.rc) {
                return false;
            }
        }
        true
    }

    /// Whether the water holds the line a-b: every tile of the host's lattice it crosses, or every `step` m.
    fn holds(&self, a: [f64; 2], b: [f64; 2], step: f64) -> bool {
        let t = self.tile.and_then(|f| f());
        let t = match t {
            Some(t) if t.size > 0.0 => t,
            _ => {
                let d = dist2(a, b);
                let n = 1f64.max((d / step).ceil());
                let mut q = 0.0;
                while q <= n {
                    let u = q / n;
                    if !self.water(a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u) {
                        return false;
                    }
                    q += 1.0;
                }
                return true;
            }
        };
        let s = t.size;
        let (ax, az, bx, bz) = ((a[0] - t.x0) / s, (a[1] - t.z0) / s, (b[0] - t.x0) / s, (b[1] - t.z0) / s);
        let (dx, dz) = (bx - ax, bz - az);
        let (sx, sz) = (sign(dx), sign(dz));
        let (ex, ez) = (bx.floor(), bz.floor());
        let (mut cx, mut cz) = (ax.floor(), az.floor());
        let tdx = if truthy(sx) { 1.0 / dx.abs() } else { f64::INFINITY };
        let tdz = if truthy(sz) { 1.0 / dz.abs() } else { f64::INFINITY };
        let mut tx = if truthy(sx) { (if sx > 0.0 { cx + 1.0 - ax } else { ax - cx }) * tdx } else { f64::INFINITY };
        let mut tz = if truthy(sz) { (if sz > 0.0 { cz + 1.0 - az } else { az - cz }) * tdz } else { f64::INFINITY };
        let at = |i: f64, k: f64| self.water(t.x0 + (i + 0.5) * s, t.z0 + (k + 0.5) * s);
        if !at(cx, cz) {
            return false;
        }
        let mut left = (ex - cx).abs() + (ez - cz).abs();
        while left > 0.0 {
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

    /// Whether the line a-b floats her: the water along it, and LEG_MARGIN abeam past LEG_END_M off its ends.
    pub fn clear(&self, a: [f64; 2], b: [f64; 2]) -> bool {
        let step = self.cell * CLEAR_STEP;
        if !self.holds(a, b, step) {
            return false;
        }
        let d = dist2(a, b);
        let n = 1f64.max((d / step).ceil());
        let sx = if d > 0.0 { (b[1] - a[1]) / d } else { 0.0 };
        let sz = if d > 0.0 { -(b[0] - a[0]) / d } else { 0.0 };
        let mut s = 0.0;
        while s <= n {
            let t = s / n;
            let x = a[0] + (b[0] - a[0]) * t;
            let z = a[1] + (b[1] - a[1]) * t;
            if t.min(1.0 - t) * d > LEG_END_M
                && !(self.water(x + sx * LEG_MARGIN, z + sz * LEG_MARGIN)
                    && self.water(x - sx * LEG_MARGIN, z - sz * LEG_MARGIN))
            {
                return false;
            }
            s += 1.0;
        }
        true
    }

    fn wet(&self, a: [f64; 2], b: [f64; 2]) -> bool {
        self.holds(a, b, self.cell * 0.25)
    }

    fn step_ok(&mut self, i: i64, k: i64, ni: i64, nk: i64) -> bool {
        if self.tile.is_none() {
            return true;
        }
        let sk = if i < ni || (i == ni && k < nk) { (i, k, ni, nk) } else { (ni, nk, i, k) };
        if let Some(v) = self.steps.get(&sk) {
            return *v;
        }
        let v = self.holds(self.centre(i, k), self.centre(ni, nk), self.cell * 0.25);
        self.steps.insert(sk, v);
        v
    }

    /// How far (m, `max` at most) the water carries her straight from `from` on bearing `a`, by `clear`'s law.
    pub fn run(&self, from: [f64; 2], a: f64, max: f64) -> f64 {
        let (sx, sz) = (sin(a), cos(a));
        let step = self.cell * CLEAR_STEP;
        let mut ok = 0.0;
        let mut d = step;
        while d <= max + 1e-6 {
            let (x, z) = (from[0] + sx * d, from[1] + sz * d);
            if !self.water(x, z) {
                break;
            }
            if d > LEG_END_M
                && !(self.water(x + sz * LEG_MARGIN, z - sx * LEG_MARGIN)
                    && self.water(x - sz * LEG_MARGIN, z + sx * LEG_MARGIN))
            {
                break;
            }
            ok = d;
            d += step;
        }
        ok
    }

    /// The open cell nearest a point, within three rings, that the water joins to it.
    fn nearest_open(&mut self, p: [f64; 2]) -> Option<[i64; 2]> {
        let i0 = (p[0] / self.cell).floor() as i64;
        let k0 = (p[1] / self.cell).floor() as i64;
        let mut best = None;
        let mut best_d = f64::INFINITY;
        let mut r = 0;
        while r <= 3 && best.is_none() {
            for i in i0 - r..=i0 + r {
                for k in k0 - r..=k0 + r {
                    if (i - i0).abs().max((k - k0).abs()) != r || !self.open(i, k) || !self.wet(p, self.centre(i, k)) {
                        continue;
                    }
                    let d = dist2(self.centre(i, k), p);
                    if d < best_d {
                        best_d = d;
                        best = Some([i, k]);
                    }
                }
            }
            r += 1;
        }
        best
    }

    /// The way from `from` to `to` through open water, its corners straightened, or none.
    pub fn path(&mut self, from: [f64; 2], to: [f64; 2]) -> Option<Vec<[f64; 2]>> {
        self.expansions = 0.0;
        if self.clear(from, to) {
            return Some(vec![from, to]);
        }
        let s = self.nearest_open(from)?;
        let g = self.nearest_open(to)?;
        let mut cells = self.search(s, g, Over::Fine, 1.0, 1.0);
        if cells.is_none() && self.capped {
            cells = self.coarse(s, g);
        }
        let cells = cells?;
        let pts: Vec<[f64; 2]> = cells.iter().map(|c| self.centre(c[0], c[1])).collect();
        Some(self.straightened(from, to, &pts))
    }

    fn rep(over: Over, c: [i64; 2]) -> [i64; 2] {
        match over {
            Over::Coarse { s, g, cs, cg } => {
                if c == cs {
                    s
                } else if c == cg {
                    g
                } else {
                    [c[0] * COARSE_K + (COARSE_K >> 1), c[1] * COARSE_K + (COARSE_K >> 1)]
                }
            }
            Over::Fine => c,
        }
    }

    fn is_open(&mut self, over: Over, i: i64, k: i64) -> bool {
        let r = Self::rep(over, [i, k]);
        self.open(r[0], r[1])
    }

    fn step_over(&mut self, over: Over, i: i64, k: i64, ni: i64, nk: i64) -> bool {
        match over {
            Over::Fine => self.step_ok(i, k, ni, nk),
            Over::Coarse { .. } => {
                let a = Self::rep(over, [i, k]);
                let b = Self::rep(over, [ni, nk]);
                let n = 2 * COARSE_K;
                for q in 1..n {
                    let u = q as f64 / n as f64;
                    let ri = dfo_js::round(a[0] as f64 + (b[0] - a[0]) as f64 * u) as i64;
                    let rk = dfo_js::round(a[1] as f64 + (b[1] - a[1]) as f64 * u) as i64;
                    if !self.open(ri, rk) {
                        return false;
                    }
                }
                self.holds(self.centre(a[0], a[1]), self.centre(b[0], b[1]), self.cell * 0.25)
            }
        }
    }

    /// The way over coarse cells, each coarse step found again over the grid's own cells.
    fn coarse(&mut self, s: [i64; 2], g: [i64; 2]) -> Option<Vec<[i64; 2]>> {
        let cs = [s[0].div_euclid(COARSE_K), s[1].div_euclid(COARSE_K)];
        let cg = [g[0].div_euclid(COARSE_K), g[1].div_euclid(COARSE_K)];
        let over = Over::Coarse { s, g, cs, cg };
        let route = self.search(cs, cg, over, COARSE_K as f64, COARSE_GREED)?;
        let mut out = vec![s];
        for c in &route[1..] {
            let leg = self.search(*out.last().unwrap(), Self::rep(over, *c), Over::Fine, 1.0, 1.0)?;
            out.extend_from_slice(&leg[1..]);
        }
        Some(out)
    }

    /// A* from cell `s` to cell `g` (the JS's own binary heap, so ties break as its do).
    fn search(&mut self, s: [i64; 2], g: [i64; 2], over: Over, size: f64, greed: f64) -> Option<Vec<[i64; 2]>> {
        self.capped = false;
        let mut spent = 0.0;
        let gk = (g[0], g[1]);
        let mut cost: HashMap<(i64, i64), f64> = HashMap::from([((s[0], s[1]), 0.0)]);
        let mut prev: HashMap<(i64, i64), (i64, i64)> = HashMap::new();
        let mut shut: HashSet<(i64, i64)> = HashSet::new();
        let gc = self.centre(g[0], g[1]);
        let mut heap: Vec<(f64, i64, i64)> = vec![(dist2(self.centre(s[0], s[1]), gc), s[0], s[1])];
        let push = |heap: &mut Vec<(f64, i64, i64)>, e: (f64, i64, i64)| {
            heap.push(e);
            let mut i = heap.len() - 1;
            while i > 0 {
                let p = (i - 1) >> 1;
                if heap[p].0 <= heap[i].0 {
                    break;
                }
                heap.swap(p, i);
                i = p;
            }
        };
        let pop = |heap: &mut Vec<(f64, i64, i64)>| {
            let top = heap[0];
            let last = heap.pop().unwrap();
            if !heap.is_empty() {
                heap[0] = last;
                let mut i = 0;
                loop {
                    let (l, r) = (i * 2 + 1, i * 2 + 2);
                    let mut m = i;
                    if l < heap.len() && heap[l].0 < heap[m].0 {
                        m = l;
                    }
                    if r < heap.len() && heap[r].0 < heap[m].0 {
                        m = r;
                    }
                    if m == i {
                        break;
                    }
                    heap.swap(m, i);
                    i = m;
                }
            }
            top
        };
        let mut found = false;
        while !heap.is_empty() {
            let (_, i, k) = pop(&mut heap);
            let kk = (i, k);
            if !shut.insert(kk) {
                continue;
            }
            if kk == gk {
                found = true;
                break;
            }
            spent += 1.0;
            if spent > self.node_cap || {
                self.expansions += 1.0;
                self.expansions > self.node_cap * PATH_BUDGET_K
            } {
                self.capped = true;
                return None;
            }
            let c0 = cost[&kk];
            for di in -1..=1i64 {
                for dk in -1..=1i64 {
                    if di == 0 && dk == 0 {
                        continue;
                    }
                    let (ni, nk) = (i + di, k + dk);
                    let nkey = (ni, nk);
                    if shut.contains(&nkey) || (nkey != gk && !self.is_open(over, ni, nk)) {
                        continue;
                    }
                    if di != 0 && dk != 0 && !(self.is_open(over, i + di, k) && self.is_open(over, i, k + dk)) {
                        continue;
                    }
                    if !self.step_over(over, i, k, ni, nk) {
                        continue;
                    }
                    let c = c0 + (if di != 0 && dk != 0 { std::f64::consts::SQRT_2 } else { 1.0 }) * self.cell * size;
                    if c < cost.get(&nkey).copied().unwrap_or(f64::INFINITY) {
                        cost.insert(nkey, c);
                        prev.insert(nkey, kk);
                        push(&mut heap, (c + dist2(self.centre(ni, nk), gc) * size * greed, ni, nk));
                    }
                }
            }
        }
        if !found {
            return None;
        }
        let mut cells = vec![[gk.0, gk.1]];
        let mut at = gk;
        while let Some(p) = prev.get(&at) {
            cells.push([p.0, p.1]);
            at = *p;
        }
        cells.reverse();
        Some(cells)
    }

    /// The way through the cells' centres, from `from` to `to`, its corners straightened.
    fn straightened(&self, from: [f64; 2], to: [f64; 2], cells: &[[f64; 2]]) -> Vec<[f64; 2]> {
        let mut raw = Vec::with_capacity(cells.len() + 2);
        raw.push(from);
        raw.extend_from_slice(cells);
        raw.push(to);
        let last = raw.len() - 1;
        let mut out = vec![raw[0]];
        let mut at = 0;
        while at < last {
            if self.clear(raw[at], raw[last]) {
                out.push(raw[last]);
                break;
            }
            let (mut ok, mut step) = (at + 1, 1);
            while ok + step < last && self.clear(raw[at], raw[ok + step]) {
                ok += step;
                step *= 2;
            }
            let mut hi = (ok + step).min(last);
            if hi > ok && self.clear(raw[at], raw[hi]) {
                ok = hi;
            } else {
                while hi - ok > 1 {
                    let mid = (ok + hi) >> 1;
                    if self.clear(raw[at], raw[mid]) {
                        ok = mid;
                    } else {
                        hi = mid;
                    }
                }
            }
            out.push(raw[ok]);
            at = ok;
        }
        out
    }
}
