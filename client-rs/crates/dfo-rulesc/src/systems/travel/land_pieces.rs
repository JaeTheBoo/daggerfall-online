//! src/systems/travel/landPieces.js: the land's pieces past the Bay, so a plan with no way by land is refused at once instead of
//! spending the planner's whole count of cells. Two laws: the trace's land centres joined to every one within
//! PIECE_REACH (the Bay's rectangle, padded, one piece with all of them), and the exact pieces the roads' regions
//! label as they land, joined across their shared edges.
//!
//! The JS keeps both on module state (made once a trace and fit; reset, added to and cleared by the roads host);
//! here they are [`TracePieces`] and [`ExactPieces`], which the host owns. Also here: `labelLand`, `landLabelOf` and
//! `landRingDry` (src/world/tamrielLandPieces.js), the region's runs the exact law reads; no other crate has them.
//!
//! Full paths of the JS this module ports: `src/systems/travel/landPieces.js`.

use std::collections::{BTreeSet, HashMap, HashSet};

/// How far about the Bay's rectangle (picture units) every centre is the Bay's own piece.
pub const BAY_PAD: f64 = 3.0;
/// Two land centres within this many centres (the longest axis) are one piece.
pub const PIECE_REACH: i64 = 2;

/// The live fit: the Bay's origin on the picture and Bay pixels a picture unit (src/world/tamriel/tamrielFrame.js `tamrielFit`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    pub ox: f64,
    pub oy: f64,
    pub ppu: f64,
}

/// The pieces of the trace's land centres: each centre's root, -1 the sea (`piecesNow`).
#[derive(Clone, Debug, PartialEq)]
pub struct TracePieces {
    pub w: usize,
    pub h: usize,
    pub fit: Fit,
    pub root: Vec<i32>,
}

fn find(root: &mut [i32], mut i: usize) -> usize {
    while root[i] as usize != i {
        root[i] = root[root[i] as usize];
        i = root[i] as usize;
    }
    i
}

impl TracePieces {
    /// `piecesNow()` for a trace (`land` row-major, truthy a land centre) and a fit; `bay_w`, `bay_h` the Bay's map.
    pub fn new(w: usize, h: usize, land: &[u8], fit: Fit, bay_w: f64, bay_h: f64) -> Self {
        let n = w * h;
        let (x0, y0) = (fit.ox / fit.ppu, fit.oy / fit.ppu);
        let (x1, y1) = ((bay_w + fit.ox) / fit.ppu, (bay_h + fit.oy) / fit.ppu);
        let (bx0, bx1) = (x0.floor() - BAY_PAD, x1.ceil() + BAY_PAD);
        let (by0, by1) = (y0.floor() - BAY_PAD, y1.ceil() + BAY_PAD);
        let bay = |cx: f64, cy: f64| cx + 0.5 >= bx0 && cx + 0.5 <= bx1 && cy + 0.5 >= by0 && cy + 0.5 <= by1;
        let mut root = vec![-1i32; n];
        for (i, r) in root.iter_mut().enumerate() {
            if land.get(i).is_some_and(|v| *v != 0) || bay((i % w) as f64, (i / w) as f64) {
                *r = i as i32;
            }
        }
        for cy in 0..h as i64 {
            for cx in 0..w as i64 {
                let a = (cy * w as i64 + cx) as usize;
                if root[a] < 0 {
                    continue;
                }
                for dy in 0..=PIECE_REACH {
                    for dx in -PIECE_REACH..=PIECE_REACH {
                        if dy == 0 && dx <= 0 {
                            continue;
                        }
                        let (bx, by) = (cx + dx, cy + dy);
                        if bx < 0 || bx >= w as i64 || by >= h as i64 {
                            continue;
                        }
                        let b = (by * w as i64 + bx) as usize;
                        if root[b] >= 0 {
                            let (ra, rb) = (find(&mut root, a), find(&mut root, b));
                            if ra != rb {
                                root[ra] = rb as i32;
                            }
                        }
                    }
                }
            }
        }
        for i in 0..n {
            if root[i] >= 0 {
                root[i] = find(&mut root, i) as i32;
            }
        }
        TracePieces { w, h, fit, root }
    }

    /// `piecesAt`: the roots of a Bay-coordinate pixel's square's land centres (the table's own pixels the Bay's).
    fn pieces_at(&self, x: f64, y: f64, width: f64, height: f64) -> BTreeSet<i32> {
        let f = self.fit;
        let on_table = x >= 0.0 && y >= 0.0 && x < width && y < height;
        let px = if on_table {
            [(width / 2.0 + f.ox) / f.ppu, (height / 2.0 + f.oy) / f.ppu]
        } else {
            [(x + 0.5 + f.ox) / f.ppu, (y + 0.5 + f.oy) / f.ppu]
        };
        let (ix, iy) = ((px[0] - 0.5).floor(), (px[1] - 0.5).floor());
        let mut out = BTreeSet::new();
        for (cx, cy) in [(ix, iy), (ix + 1.0, iy), (ix, iy + 1.0), (ix + 1.0, iy + 1.0)] {
            if !(cx >= 0.0 && cy >= 0.0 && cx < self.w as f64 && cy < self.h as f64) {
                continue;
            }
            let r = self.root[cy as usize * self.w + cx as usize];
            if r >= 0 {
                out.insert(r);
            }
        }
        out
    }

    /// `apartPastBay(from, to, width, height)`: both ends stand in known pieces and no piece is shared.
    pub fn apart_past_bay(&self, from: (f64, f64), to: (f64, f64), width: f64, height: f64) -> bool {
        let a = self.pieces_at(from.0, from.1, width, height);
        let b = self.pieces_at(to.0, to.1, width, height);
        !a.is_empty() && !b.is_empty() && a.is_disjoint(&b)
    }
}

/// A core's land as runs (`labelLand`): each row's runs of one label (0 the water), and the ring of pixels just
/// outside its edges (N, S, W, E), 1 where dry.
#[derive(Clone, Debug, PartialEq)]
pub struct LandRuns {
    pub w: usize,
    pub h: usize,
    pub count: usize,
    pub row_start: Vec<u32>,
    pub run_len: Vec<u16>,
    pub run_label: Vec<u32>,
    pub ring: Vec<u8>,
}

/// `labelLand(dryAt, w, h)`: a core's dry pixels labelled by four-neighbour piece, in reading order.
pub fn label_land(dry_at: &dyn Fn(i64, i64) -> bool, w: usize, h: usize) -> LandRuns {
    let mut root = vec![-1i32; w * h];
    for v in 0..h {
        for u in 0..w {
            if dry_at(u as i64, v as i64) {
                root[v * w + u] = (v * w + u) as i32;
            }
        }
    }
    let join = |root: &mut Vec<i32>, i: usize, j: usize| {
        let (a, b) = (find(root, i), find(root, j));
        if a != b {
            root[a.max(b)] = a.min(b) as i32;
        }
    };
    for v in 0..h {
        for u in 0..w {
            let i = v * w + u;
            if root[i] < 0 {
                continue;
            }
            if u + 1 < w && root[i + 1] >= 0 {
                join(&mut root, i, i + 1);
            }
            if v + 1 < h && root[i + w] >= 0 {
                join(&mut root, i, i + w);
            }
        }
    }
    let mut label: HashMap<usize, u32> = HashMap::new();
    let (mut len, mut lab): (Vec<u16>, Vec<u32>) = (Vec::new(), Vec::new());
    let mut row_start = vec![0u32; h + 1];
    for (v, start) in row_start.iter_mut().take(h).enumerate() {
        *start = len.len() as u32;
        let mut cur: i64 = -1;
        for u in 0..w {
            let i = v * w + u;
            let mut l = 0u32;
            if root[i] >= 0 {
                let r = find(&mut root, i);
                let next = label.len() as u32 + 1;
                l = *label.entry(r).or_insert(next);
            }
            match len.last_mut() {
                Some(last) if i64::from(l) == cur && *last < 65535 => *last += 1,
                _ => {
                    len.push(1);
                    lab.push(l);
                    cur = i64::from(l);
                }
            }
        }
    }
    row_start[h] = len.len() as u32;
    let mut ring = vec![0u8; 2 * w + 2 * h];
    for u in 0..w {
        ring[u] = u8::from(dry_at(u as i64, -1));
        ring[w + u] = u8::from(dry_at(u as i64, h as i64));
    }
    for v in 0..h {
        ring[2 * w + v] = u8::from(dry_at(-1, v as i64));
        ring[2 * w + h + v] = u8::from(dry_at(w as i64, v as i64));
    }
    LandRuns { w, h, count: label.len(), row_start, run_len: len, run_label: lab, ring }
}

/// `landLabelOf(land, u, v)`: the label of a core's pixel, 0 the water.
pub fn land_label_of(land: &LandRuns, u: f64, v: f64) -> u32 {
    // a fractional row has no runs in the JS (its rowStart reads undefined)
    if !(u >= 0.0 && v >= 0.0 && u < land.w as f64 && v < land.h as f64) || v.fract() != 0.0 {
        return 0;
    }
    let (u, v) = (u as usize, v as usize);
    let (Some(&k0), Some(&k1)) = (land.row_start.get(v), land.row_start.get(v + 1)) else { return 0 };
    let mut x = 0usize;
    for k in k0 as usize..k1 as usize {
        x += usize::from(land.run_len.get(k).copied().unwrap_or(0));
        if u < x {
            return land.run_label.get(k).copied().unwrap_or(0);
        }
    }
    0
}

/// `landRingDry(land, side, t)`: whether the pixel just outside a core's edge (`'N'`, `'S'`, `'W'`, `'E'`), beside
/// `t` on it, is dry.
pub fn land_ring_dry(land: &LandRuns, side: char, t: usize) -> bool {
    let (w, h) = (land.w, land.h);
    let i = match side {
        'N' => t,
        'S' => w + t,
        'W' => 2 * w + t,
        _ => 2 * w + h + t,
    };
    land.ring.get(i) == Some(&1)
}

/// The roads' lattice: its corner and its size in regions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lattice {
    pub x0: f64,
    pub y0: f64,
    pub cols: i64,
    pub rows: i64,
}

/// A region the build lays: its lattice cell and its core (pixels).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Region {
    pub i: i64,
    pub j: i64,
    pub core: [f64; 4],
}

struct Landed {
    core0: (f64, f64),
    land: LandRuns,
    base: usize,
}

/// The exact pieces of a build (EXACT-PIECES): `resetExactPieces` makes one, `addExactPieces` is [`ExactPieces::add`],
/// `clearExactPieces` drops it.
pub struct ExactPieces {
    lattice: Lattice,
    cw: f64,
    ch: f64,
    want: HashSet<(i64, i64)>,
    regions: HashMap<(i64, i64), Landed>,
    root: Vec<i32>,
    next: usize,
}

const UNKNOWN: usize = 0;

impl ExactPieces {
    /// `resetExactPieces(lattice, regions)`: a build begins, none of its regions landed.
    pub fn reset(lattice: Lattice, regions: &[Region]) -> Self {
        let c = regions.first().map_or([0.0, 0.0, 1.0, 1.0], |r| r.core);
        let mut root = vec![-1i32; 1 << 12];
        root[UNKNOWN] = UNKNOWN as i32;
        ExactPieces {
            lattice,
            cw: c[2] - c[0],
            ch: c[3] - c[1],
            want: regions.iter().map(|r| (r.i, r.j)).collect(),
            regions: HashMap::new(),
            root,
            next: 1,
        }
    }

    fn join(&mut self, a: usize, b: usize) {
        let (ra, rb) = (find(&mut self.root, a), find(&mut self.root, b));
        if ra != rb {
            self.root[ra.max(rb)] = ra.min(rb) as i32;
        }
    }

    fn id(r: &Landed, u: f64, v: f64) -> Option<usize> {
        let l = land_label_of(&r.land, u, v);
        (l != 0).then(|| r.base + l as usize - 1)
    }

    /// `addExactPieces(region, land)`: a region landed with its land's pieces, joined to its landed neighbours' and to
    /// the unknown where the pixel past its edge is dry and no region of the build lies there.
    pub fn add(&mut self, i: i64, j: i64, land: Option<LandRuns>) {
        let Some(land) = land else { return };
        if !self.want.contains(&(i, j)) || self.regions.contains_key(&(i, j)) {
            return;
        }
        let base = self.next;
        self.next += land.count;
        if self.root.len() < self.next {
            let n = self.next.max(self.root.len() * 2);
            self.root.resize(n, -1);
        }
        for k in 0..land.count {
            self.root[base + k] = (base + k) as i32;
        }
        let core0 = (self.lattice.x0 + i as f64 * self.cw, self.lattice.y0 + j as f64 * self.ch);
        self.regions.insert((i, j), Landed { core0, land, base });
        let (w, h) = (self.cw, self.ch);
        let mut joins = Vec::new();
        {
            let me = &self.regions[&(i, j)];
            for (di, dj, side) in [(1i64, 0i64, 'E'), (-1, 0, 'W'), (0, 1, 'S'), (0, -1, 'N')] {
                let k = (i + di, j + dj);
                let in_lattice = k.0 >= 0 && k.1 >= 0 && k.0 < self.lattice.cols && k.1 < self.lattice.rows;
                let them = self.regions.get(&k);
                if in_lattice && self.want.contains(&k) && them.is_none() {
                    continue;
                }
                let n = if di != 0 { h } else { w };
                let mut t = 0.0;
                while t < n {
                    let (u, v) = match (di, dj) {
                        (1, _) => (w - 1.0, t),
                        (-1, _) => (0.0, t),
                        (_, 1) => (t, h - 1.0),
                        _ => (t, 0.0),
                    };
                    if let Some(a) = Self::id(me, u, v) {
                        match them {
                            None => {
                                if land_ring_dry(&me.land, side, t as usize) {
                                    joins.push((a, UNKNOWN));
                                }
                            }
                            Some(them) => {
                                let (p, q) = match (di, dj) {
                                    (1, _) => (0.0, t),
                                    (-1, _) => (w - 1.0, t),
                                    (_, 1) => (t, 0.0),
                                    _ => (t, h - 1.0),
                                };
                                if let Some(b) = Self::id(them, p, q) {
                                    joins.push((a, b));
                                }
                            }
                        }
                    }
                    t += 1.0;
                }
            }
        }
        for (a, b) in joins {
            self.join(a, b);
        }
    }

    /// The piece of one pixel: `None` outside any landed region, `Some(None)` the water.
    fn at(&mut self, px: f64, py: f64) -> Option<Option<usize>> {
        let i = ((px - self.lattice.x0) / self.cw).floor();
        let j = ((py - self.lattice.y0) / self.ch).floor();
        if !(i.is_finite() && j.is_finite()) {
            return None;
        }
        let r = self.regions.get(&(i as i64, j as i64))?;
        let l = land_label_of(&r.land, px - r.core0.0, py - r.core0.1);
        let id = (l != 0).then(|| r.base + l as usize - 1);
        Some(id.map(|id| find(&mut self.root, id)))
    }

    /// `exactAt`: the pieces a pixel's step can stand on (its own where dry, else its dry neighbours').
    fn exact_at(&mut self, x: f64, y: f64) -> Option<BTreeSet<usize>> {
        match self.at(x, y)? {
            Some(own) => Some(BTreeSet::from([own])),
            None => {
                let mut out = BTreeSet::new();
                for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                    if let Some(p) = self.at(x + dx, y + dy)? {
                        out.insert(p);
                    }
                }
                Some(out)
            }
        }
    }

    /// `apartExact(from, to)`: every region of the build landed, and the two ends' pieces share none (neither the
    /// unknown's).
    pub fn apart(&mut self, from: (f64, f64), to: (f64, f64)) -> bool {
        if self.regions.len() < self.want.len() {
            return false;
        }
        let (Some(a), Some(b)) = (self.exact_at(from.0, from.1), self.exact_at(to.0, to.1)) else { return false };
        if a.is_empty() || b.is_empty() {
            return false;
        }
        let unknown = find(&mut self.root, UNKNOWN);
        !a.contains(&unknown) && !b.contains(&unknown) && a.is_disjoint(&b)
    }
}
