//! `src/systems/naval/navalDeck.js`: a ship's walkable deck, read off her own colliders - where a body may stand, walk
//! and be put. `build_deck` rasterises a hull's triangles (her own frame) on a cell grid: her floors with headroom and
//! no wall through them, joined cell to cell within the motors' step (or a flight's tread), kept a cell off every edge,
//! her open deck the largest piece. `NavalDeck` answers the deck's questions (`deckOf`): walkable, heightAt, pieceAt,
//! ajarAt, keep (the leash), under (standing aboard), nearest, clamp, land, rail, spots and path (A* across the cells).
//!
//! Bit for bit with the JS: the grid's levels are stored as the JS's Float32Arrays store them (`fround`), and the walk's
//! heap is the JS's own, so ties break the same way. The caller gathers her colliders' triangles (the pool's work) and
//! the live mesh-node matrix (`into_deck`, `out_of_deck`). A bad extent (NaN, infinite) gives an empty deck.
//! [`NavalDeck`] also answers dfo-sea's crew [`Deck`] questions.

// the build walks several per-cell arrays side by side, by the JS's own cell index
#![allow(clippy::needless_range_loop)]

use std::collections::HashMap;

use dfo_motor::jsmath::{ceil, cos, floor, hypot3, max, min, sq};
use dfo_motor::motor::STEP_OFFSET;
use dfo_sea::crew::{Deck, DeckCells, P3};

use crate::js::jsmath::fround;

pub const DECK_CELL: f64 = 0.5;
pub const DECK_HEADROOM: f64 = 1.7;
pub const DECK_STEP: f64 = 0.4;
pub const DECK_INSET: f64 = 1.0;
/// The most a walk climbs cell to cell: the motors' own step.
pub const DECK_JOIN: f64 = STEP_OFFSET;
/// A bench's top over the floor it stands on (m): a deck is kept off her walls and her open side, never off one.
pub const DECK_BENCH: f64 = 0.9;
/// A raised deck's least rise over her main deck (m) and its least size (cells), for the flights the inset keeps.
pub const FLIGHT_OVER: f64 = 1.0;
pub const FLIGHT_CELLS: usize = 24;
/// The most two floors a cell apart may differ and still join over a tread between them.
pub const FLIGHT_JOIN: f64 = 2.0 * DECK_JOIN;
/// How far a cell's floor may stand off her main level and be her main deck's own floor (m): a landing's.
pub const DECK_FLOOR: f64 = DECK_STEP / 2.0;
const LEVEL_BIN: f64 = 0.25;
const WALL_NY: f64 = 0.05;
/// A cell's four side neighbours `[di, dk]`, in the order the walk's own 3 x 3 sweep meets them.
const SIDE_STEPS: [(i64, i64); 4] = [(0, -1), (-1, 0), (1, 0), (0, 1)];

/// `DECK_FLAT`: a face within 30 degrees of level is a floor.
pub fn deck_flat() -> f64 {
    cos((30.0 * std::f64::consts::PI) / 180.0)
}

/// `intoDeck`: a world point into a deck's frame through the inverse of her mesh node's world matrix `m` (column-major,
/// affine). A singular matrix gives the origin.
pub fn into_deck(m: &[f64; 16], p: [f64; 3]) -> [f64; 3] {
    let (a00, a10, a20, a01, a11, a21, a02, a12, a22) = (m[0], m[1], m[2], m[4], m[5], m[6], m[8], m[9], m[10]);
    let c00 = a11 * a22 - a12 * a21;
    let c01 = a12 * a20 - a10 * a22;
    let c02 = a10 * a21 - a11 * a20;
    let det = a00 * c00 + a01 * c01 + a02 * c02;
    let k = if det != 0.0 && !det.is_nan() { 1.0 / det } else { 0.0 };
    let (x, y, z) = (p[0] - m[12], p[1] - m[13], p[2] - m[14]);
    [
        (c00 * x + (a02 * a21 - a01 * a22) * y + (a01 * a12 - a02 * a11) * z) * k,
        (c01 * x + (a00 * a22 - a02 * a20) * y + (a02 * a10 - a00 * a12) * z) * k,
        (c02 * x + (a01 * a20 - a00 * a21) * y + (a00 * a11 - a01 * a10) * z) * k,
    ]
}

/// `outOfDeck`: a deck point out to the world through her mesh node's world matrix `m`.
pub fn out_of_deck(m: &[f64; 16], q: [f64; 3]) -> [f64; 3] {
    let (x, y, z) = (q[0], q[1], q[2]);
    [
        m[0] * x + m[4] * y + m[8] * z + m[12],
        m[1] * x + m[5] * y + m[9] * z + m[13],
        m[2] * x + m[6] * y + m[10] * z + m[14],
    ]
}

/// One collider's triangles in the hull's own frame; `moves` a part that opens and shuts (a door, a hatch's cover):
/// its walls hers as it stands shut, never a floor.
#[derive(Debug, Clone, Copy)]
pub struct DeckMesh<'a> {
    pub positions: &'a [f64],
    pub indices: &'a [u32],
    pub moves: bool,
}

/// The hull's extent in her own frame.
#[derive(Debug, Clone, Copy)]
pub struct Extent {
    pub min_x: f64,
    pub max_x: f64,
    pub min_z: f64,
    pub max_z: f64,
}

/// Levels kept per cell: a cell `j`'s from `at[j]` to `at[j + 1]`.
#[derive(Debug, Clone, PartialEq)]
pub struct CellLevels {
    pub at: Vec<usize>,
    /// Float32-rounded, as the JS keeps them.
    pub y: Vec<f64>,
}

/// Her floors other than her open deck's own a cell, each with its piece (0 her open deck, from 1 her others).
#[derive(Debug, Clone, PartialEq)]
pub struct MoreLevels {
    pub at: Vec<usize>,
    pub y: Vec<f64>,
    pub piece: Vec<i32>,
}

/// A built (or restored) grid, as `deckOf` takes it.
#[derive(Debug, Clone, PartialEq)]
pub struct DeckGrid {
    pub cell: f64,
    pub min_x: f64,
    pub min_z: f64,
    pub nx: usize,
    pub nz: usize,
    /// Her open deck's level a cell (Float32-rounded), NaN off her deck.
    pub y: Vec<f64>,
    pub more: Option<MoreLevels>,
    /// Every floor of hers at any level, looking up.
    pub floors: Option<CellLevels>,
    /// The sides of her open deck's cells a flight's tread joins: bit 1 a cell's +x side, bit 2 its +z.
    pub flights: Option<Vec<u8>>,
    /// The floors her parts that open stand over or in (a shut cover's top, a doorway, the margin either side).
    pub ajar: Option<CellLevels>,
}

fn min3(a: f64, b: f64, c: f64) -> f64 {
    min(min(a, b), c)
}
fn max3(a: f64, b: f64, c: f64) -> f64 {
    max(max(a, b), c)
}
fn near(list: &[f64], y: f64) -> bool {
    list.iter().any(|q| (q - y).abs() < 1e-3)
}

/// The `n` corners of `src` (x, y, z each) cut to where `sign * (p[axis] - v) >= 0`, into `dst`; how many it keeps.
fn cut_to(src: &[f64; 24], n: usize, dst: &mut [f64; 24], axis: usize, v: f64, sign: f64) -> usize {
    let mut m = 0;
    for q in 0..n {
        let p = q * 3;
        let r = if q + 1 < n { p + 3 } else { 0 };
        let dp = sign * (src[p + axis] - v);
        let dr = sign * (src[r + axis] - v);
        if dp >= 0.0 && m + 3 <= 24 {
            dst[m..m + 3].copy_from_slice(&src[p..p + 3]);
            m += 3;
        }
        if ((dp > 0.0 && dr < 0.0) || (dp < 0.0 && dr > 0.0)) && m + 3 <= 24 {
            let t = dp / (dp - dr);
            for a in 0..3 {
                dst[m + a] = src[p + a] + (src[r + a] - src[p + a]) * t;
            }
            m += 3;
        }
    }
    m / 3
}

/// Index range `[lo, hi]` of grid lines a JS loop walks, clamped as the JS clamps; None for an empty walk.
fn span(lo: f64, hi: f64) -> Option<(i64, i64)> {
    if lo.is_nan() || hi.is_nan() || lo > hi {
        return None;
    }
    Some((lo as i64, hi as i64))
}

struct Bake {
    nx: usize,
    nz: usize,
    min_x: f64,
    min_z: f64,
    cell: f64,
    surf: Vec<Vec<f64>>,
    flat: Vec<Vec<f64>>,
    up_flat: Vec<Vec<f64>>,
    walls: Vec<Vec<f64>>,
    leaves: Vec<Vec<f64>>,
    lids: Vec<Vec<f64>>,
    mid_x: Vec<Vec<f64>>,
    mid_z: Vec<Vec<f64>>,
}

impl Bake {
    /// A flat face's height at every grid point `(ox, oz)` cells off each cell's corner within it (`ni` x `nk`).
    #[allow(clippy::too_many_arguments)]
    fn flat_at(&mut self, mid_x: bool, ox: f64, oz: f64, ni: usize, nk: usize, t: &[f64; 9], det: f64) {
        let (ax, ay, az, bx, by, bz, cx, cy, cz) = (t[0], t[1], t[2], t[3], t[4], t[5], t[6], t[7], t[8]);
        let (cell, min_x, min_z, nx) = (self.cell, self.min_x, self.min_z, self.nx);
        let i0 = max(0.0, floor((min3(ax, bx, cx) - min_x) / cell - ox));
        let i1 = min(ni as f64 - 1.0, ceil((max3(ax, bx, cx) - min_x) / cell - ox));
        let k0 = max(0.0, floor((min3(az, bz, cz) - min_z) / cell - oz));
        let k1 = min(nk as f64 - 1.0, ceil((max3(az, bz, cz) - min_z) / cell - oz));
        let (Some((i0, i1)), Some((k0, k1))) = (span(i0, i1), span(k0, k1)) else { return };
        let into = if mid_x { &mut self.mid_x } else { &mut self.mid_z };
        for k in k0..=k1 {
            let z = min_z + (k as f64 + oz) * cell;
            for i in i0..=i1 {
                let x = min_x + (i as f64 + ox) * cell;
                let l1 = ((bz - cz) * (x - cx) + (cx - bx) * (z - cz)) / det;
                let l2 = ((cz - az) * (x - cx) + (ax - cx) * (z - cz)) / det;
                let l3 = 1.0 - l1 - l2;
                if l1 < -1e-9 || l2 < -1e-9 || l3 < -1e-9 {
                    continue;
                }
                into[k as usize * nx + i as usize].push(l1 * ay + l2 * by + l3 * cy);
            }
        }
    }

    /// A near-vertical triangle into `walls` (or `leaves`): each cell it stands over, its own [bottom, top] there.
    fn wall_face(&mut self, leaf: bool, t: &[f64; 9]) {
        let (cell, min_x, min_z, nx, nz) = (self.cell, self.min_x, self.min_z, self.nx, self.nz);
        let mut tt = [0.0; 24];
        tt[..9].copy_from_slice(t);
        let (mut r, mut u, mut c, mut d) = ([0.0; 24], [0.0; 24], [0.0; 24], [0.0; 24]);
        let k0 = max(0.0, floor((min3(t[2], t[5], t[8]) - min_z) / cell));
        let k1 = min(nz as f64 - 1.0, floor((max3(t[2], t[5], t[8]) - min_z) / cell));
        let Some((k0, k1)) = span(k0, k1) else { return };
        let into = if leaf { &mut self.leaves } else { &mut self.walls };
        for k in k0..=k1 {
            let z0 = min_z + k as f64 * cell;
            let z1 = z0 + cell;
            let n0 = cut_to(&tt, 3, &mut r, 2, z0, 1.0);
            let n = cut_to(&r, n0, &mut u, 2, z1, -1.0);
            if n < 1 {
                continue;
            }
            let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
            for q in (0..n * 3).step_by(3) {
                if u[q] < lo {
                    lo = u[q];
                }
                if u[q] > hi {
                    hi = u[q];
                }
            }
            let i0 = max(0.0, floor((lo - min_x) / cell));
            let i1 = min(nx as f64 - 1.0, floor((hi - min_x) / cell));
            let Some((i0, i1)) = span(i0, i1) else { continue };
            for i in i0..=i1 {
                let x0 = min_x + i as f64 * cell;
                let x1 = x0 + cell;
                let m0 = cut_to(&u, n, &mut c, 0, x0, 1.0);
                let m = cut_to(&c, m0, &mut d, 0, x1, -1.0);
                if m < 1 {
                    continue;
                }
                let (mut bottom, mut top) = (f64::INFINITY, f64::NEG_INFINITY);
                for q in (1..m * 3).step_by(3) {
                    if d[q] < bottom {
                        bottom = d[q];
                    }
                    if d[q] > top {
                        top = d[q];
                    }
                }
                into[k as usize * nx + i as usize].extend([bottom, top]);
            }
        }
    }

    /// Whether floor `h1` of cell `j` and floor `h2` of `n`, a side's neighbour of it, join.
    fn linked(&self, j: usize, n: usize, h1: f64, h2: f64) -> bool {
        let d = (h1 - h2).abs();
        if d <= DECK_JOIN {
            return true;
        }
        if !(d <= FLIGHT_JOIN) {
            return false;
        }
        let nx = self.nx;
        let mid = if n == j + 1 && !n.is_multiple_of(nx) {
            Some(&self.mid_x[j])
        } else if j == n + 1 && !j.is_multiple_of(nx) {
            Some(&self.mid_x[n])
        } else if n == j + nx {
            Some(&self.mid_z[j])
        } else if j == n + nx {
            Some(&self.mid_z[n])
        } else {
            None
        };
        mid.is_some_and(|mid| mid.iter().any(|m| (m - h1).abs() <= DECK_JOIN && (m - h2).abs() <= DECK_JOIN))
    }
}

/// Whether a wall of `w` (a cell's walls or leaves) rises more than a tread off floor `y` within a head's height.
fn rises(w: &[f64], y: f64) -> bool {
    w.chunks_exact(2).any(|q| q[1] > y + DECK_STEP && q[0] < y + DECK_HEADROOM)
}

struct Settled {
    live: Vec<u8>,
    piece: Vec<i64>,
    open: i64,
    count: usize,
}

/// The node graph `build_deck` pieces: every floor at her main deck or over it.
struct Nodes<'a> {
    b: &'a Bake,
    at: Vec<usize>,
    lv: Vec<f64>,
    node_cell: Vec<usize>,
}

impl Nodes<'_> {
    fn ik(&self, j: usize) -> (i64, i64) {
        ((j % self.b.nx) as i64, (j / self.b.nx) as i64)
    }
    fn inside(&self, i: i64, k: i64) -> bool {
        i >= 0 && k >= 0 && i < self.b.nx as i64 && k < self.b.nz as i64
    }
    fn cell(&self, i: i64, k: i64) -> usize {
        k as usize * self.b.nx + i as usize
    }
    /// The live node of cell `c` a step from `h`, None for none - or, asked from the side's neighbour `from`, a
    /// flight's tread from it.
    fn joined(&self, c: usize, h: f64, live: &[u8], from: Option<usize>) -> Option<usize> {
        let r = self.at[c]..self.at[c + 1];
        if let Some(a) = r.clone().find(|&a| live[a] != 0 && (self.lv[a] - h).abs() <= DECK_JOIN) {
            return Some(a);
        }
        let from = from?;
        r.into_iter().find(|&a| live[a] != 0 && self.b.linked(from, c, h, self.lv[a]))
    }
    /// Whether cell `c` beside a floor at `h` holds a bench: a plank over her floor between a step and DECK_BENCH.
    fn bench(&self, c: usize, h: f64) -> bool {
        let b = self.b;
        let mut floor = f64::NAN;
        for &q in &b.flat[c] {
            if (q - h).abs() <= DECK_STEP && !((floor - h).abs() <= (q - h).abs()) {
                floor = q;
            }
        }
        if floor.is_nan() {
            return false;
        }
        let mut seat = false;
        for &s in &b.surf[c] {
            if !(s > floor + 1e-3 && s < floor + DECK_HEADROOM) {
                continue;
            }
            if s <= floor + DECK_STEP || s > floor + DECK_BENCH || !b.flat[c].contains(&s) {
                return false;
            }
            seat = true;
        }
        for w in [&b.walls[c], &b.leaves[c]] {
            for q in w.chunks_exact(2) {
                if !(q[1] > floor + DECK_STEP && q[0] < floor + DECK_HEADROOM) {
                    continue;
                }
                if q[0] <= floor + DECK_STEP || q[1] > floor + DECK_BENCH {
                    return false;
                }
                seat = true;
            }
        }
        seat
    }
    /// Her nodes kept `passes` cells off every edge (never a bench's), and pieced.
    fn settle(&self, passes: f64) -> Settled {
        let m = self.lv.len();
        let mut live = vec![1u8; m];
        let mut pass = 0.0;
        while pass < passes {
            let mut edge = Vec::new();
            for a in 0..m {
                if live[a] == 0 {
                    continue;
                }
                let j = self.node_cell[a];
                let (i, k) = self.ik(j);
                let h = self.lv[a];
                let off = |ii: i64, kk: i64| {
                    !self.inside(ii, kk) || {
                        let c = self.cell(ii, kk);
                        self.joined(c, h, &live, Some(j)).is_none() && !self.bench(c, h)
                    }
                };
                if off(i - 1, k) || off(i + 1, k) || off(i, k - 1) || off(i, k + 1) {
                    edge.push(a);
                }
            }
            for a in edge {
                live[a] = 0;
            }
            pass += 1.0;
        }
        self.pieced(live)
    }
    /// Her `live` nodes pieced by the walk's own steps; the largest the `open` one.
    fn pieced(&self, live: Vec<u8>) -> Settled {
        let m = self.lv.len();
        let mut piece = vec![-1i64; m];
        let mut sizes: Vec<usize> = Vec::new();
        for a0 in 0..m {
            if live[a0] == 0 || piece[a0] >= 0 {
                continue;
            }
            let id = sizes.len() as i64;
            let mut queue = vec![a0];
            piece[a0] = id;
            let mut q = 0;
            while q < queue.len() {
                let a = queue[q];
                q += 1;
                let j = self.node_cell[a];
                let (i, k) = self.ik(j);
                let h = self.lv[a];
                for dk in -1..=1 {
                    for di in -1..=1 {
                        if di == 0 && dk == 0 {
                            continue;
                        }
                        let (ii, kk) = (i + di, k + dk);
                        if !self.inside(ii, kk) {
                            continue;
                        }
                        let diag = di != 0 && dk != 0;
                        let Some(b) = self.joined(self.cell(ii, kk), h, &live, (!diag).then_some(j)) else { continue };
                        if piece[b] >= 0 {
                            continue;
                        }
                        if diag
                            && (self.joined(self.cell(ii, k), h, &live, Some(j)).is_none()
                                || self.joined(self.cell(i, kk), h, &live, Some(j)).is_none())
                        {
                            continue;
                        }
                        piece[b] = id;
                        queue.push(b);
                    }
                }
            }
            sizes.push(queue.len());
        }
        let mut open: i64 = -1;
        for (p, &s) in sizes.iter().enumerate() {
            if open < 0 || s > sizes[open as usize] {
                open = p as i64;
            }
        }
        let count = if open < 0 { 0 } else { sizes[open as usize] };
        Settled { live, piece, open, count }
    }
    /// The inset never takes a raised deck's way up: every way to a raised deck it parted is kept a cell wide.
    fn keep_flights(&self, s0: Settled, all: &[u8], main: f64) -> Settled {
        let m = self.lv.len();
        let high = main + FLIGHT_OVER;
        let mut sizes = vec![0usize; m];
        for a in 0..m {
            if s0.live[a] != 0 {
                sizes[s0.piece[a] as usize] += 1;
            }
        }
        let mut raised = vec![false; m];
        let mut from = vec![false; m];
        let mut any = false;
        for a in 0..m {
            if s0.live[a] == 0 {
                continue;
            }
            if s0.piece[a] == s0.open {
                from[a] = true;
            } else if self.lv[a] > high && sizes[s0.piece[a] as usize] >= FLIGHT_CELLS {
                raised[a] = true;
                any = true;
            }
        }
        if !any {
            return s0;
        }
        let mut s = s0;
        loop {
            let beside = |s: &Settled, b: usize, by: usize| {
                let j = self.node_cell[b];
                let (i, k) = self.ik(j);
                [(i - 1, k), (i + 1, k), (i, k - 1), (i, k + 1)].into_iter().any(|(ii, kk)| {
                    self.inside(ii, kk)
                        && self
                            .joined(self.cell(ii, kk), self.lv[b], &s.live, Some(j))
                            .is_some_and(|c| c != by && !from[c] && !raised[c])
                })
            };
            let mut back = vec![-2i64; m];
            let mut queue = Vec::new();
            for a in 0..m {
                if from[a] {
                    back[a] = -1;
                    queue.push(a);
                }
            }
            let mut reached: Option<usize> = None;
            let mut q = 0;
            while q < queue.len() && reached.is_none() {
                let a = queue[q];
                q += 1;
                let j = self.node_cell[a];
                let (i, k) = self.ik(j);
                let h = self.lv[a];
                for (di, dk) in SIDE_STEPS {
                    let (ii, kk) = (i + di, k + dk);
                    if !self.inside(ii, kk) {
                        continue;
                    }
                    let Some(b) = self.joined(self.cell(ii, kk), h, all, Some(j)) else { continue };
                    if back[b] != -2 {
                        continue;
                    }
                    if s.live[b] != 0 {
                        if raised[b] && !from[a] {
                            back[b] = a as i64;
                            reached = Some(b);
                            break;
                        }
                        continue;
                    }
                    if beside(&s, b, a) {
                        continue;
                    }
                    back[b] = a as i64;
                    queue.push(b);
                }
            }
            let Some(reached) = reached else { return s };
            let mut live = s.live.clone();
            let mut a = reached as i64;
            while a >= 0 {
                live[a as usize] = 1;
                a = back[a as usize];
            }
            s = self.pieced(live);
        }
    }
}

/// `buildDeck(meshes, extent, { cell, inset })`: the deck of a hull (defaults DECK_CELL, DECK_INSET).
pub fn build_deck(meshes: &[DeckMesh], extent: Extent, cell: f64, inset: f64) -> NavalDeck {
    let nx = max(1.0, ceil((extent.max_x - extent.min_x) / cell));
    let nz = max(1.0, ceil((extent.max_z - extent.min_z) / cell));
    let bad = |v: f64| !(v.is_finite() && v * 1.0 < 1e8);
    if bad(nx) || bad(nz) || bad(nx * nz) {
        return NavalDeck::new(DeckGrid {
            cell,
            min_x: extent.min_x,
            min_z: extent.min_z,
            nx: 0,
            nz: 0,
            y: Vec::new(),
            more: None,
            floors: None,
            flights: None,
            ajar: None,
        });
    }
    let (nx, nz) = (nx as usize, nz as usize);
    let n_cells = nx * nz;
    let grid = || vec![Vec::<f64>::new(); n_cells];
    let mut b = Bake {
        nx,
        nz,
        min_x: extent.min_x,
        min_z: extent.min_z,
        cell,
        surf: grid(),
        flat: grid(),
        up_flat: grid(),
        walls: grid(),
        leaves: grid(),
        lids: grid(),
        mid_x: grid(),
        mid_z: grid(),
    };
    let (min_x, min_z) = (extent.min_x, extent.min_z);
    let flat_k = deck_flat();
    for m in meshes {
        let p = m.positions;
        let at = |i: u32, o: usize| p.get(i as usize * 3 + o).copied().unwrap_or(f64::NAN);
        for t in m.indices.chunks_exact(3) {
            let tri = [
                at(t[0], 0),
                at(t[0], 1),
                at(t[0], 2),
                at(t[1], 0),
                at(t[1], 1),
                at(t[1], 2),
                at(t[2], 0),
                at(t[2], 1),
                at(t[2], 2),
            ];
            let [ax, ay, az, bx, by, bz, cx, cy, cz] = tri;
            let (ux, uy, uz, vx, vy, vz) = (bx - ax, by - ay, bz - az, cx - ax, cy - ay, cz - az);
            let n_x = uy * vz - uz * vy;
            let n_y = uz * vx - ux * vz;
            let n_z = ux * vy - uy * vx;
            let len = hypot3(n_x, n_y, n_z);
            if !(len > 1e-12) {
                continue;
            }
            if n_y.abs() < WALL_NY * len {
                b.wall_face(m.moves, &tri);
                continue;
            }
            let is_flat = n_y.abs() >= flat_k * len;
            if m.moves && !(is_flat && n_y > 0.0) {
                continue;
            }
            let i0 = max(0.0, floor((min3(ax, bx, cx) - min_x) / cell - 0.5));
            let i1 = min(nx as f64 - 1.0, ceil((max3(ax, bx, cx) - min_x) / cell - 0.5));
            let k0 = max(0.0, floor((min3(az, bz, cz) - min_z) / cell - 0.5));
            let k1 = min(nz as f64 - 1.0, ceil((max3(az, bz, cz) - min_z) / cell - 0.5));
            let det = (bz - cz) * (ax - cx) + (cx - bx) * (az - cz);
            if det.abs() < 1e-12 {
                continue;
            }
            if let (Some((i0, i1)), Some((k0, k1))) = (span(i0, i1), span(k0, k1)) {
                for k in k0..=k1 {
                    let z = min_z + (k as f64 + 0.5) * cell;
                    for i in i0..=i1 {
                        let x = min_x + (i as f64 + 0.5) * cell;
                        let l1 = ((bz - cz) * (x - cx) + (cx - bx) * (z - cz)) / det;
                        let l2 = ((cz - az) * (x - cx) + (ax - cx) * (z - cz)) / det;
                        let l3 = 1.0 - l1 - l2;
                        if l1 < -1e-9 || l2 < -1e-9 || l3 < -1e-9 {
                            continue;
                        }
                        let y = l1 * ay + l2 * by + l3 * cy;
                        let j = k as usize * nx + i as usize;
                        if m.moves {
                            b.lids[j].push(y);
                            continue;
                        }
                        b.surf[j].push(y);
                        if is_flat {
                            b.flat[j].push(y);
                            if n_y > 0.0 {
                                b.up_flat[j].push(y);
                            }
                        }
                    }
                }
            }
            // a tread is a face looking up: her side's midpoints read upward faces alone
            if is_flat && n_y > 0.0 && !m.moves {
                b.flat_at(true, 1.0, 0.5, nx - 1, nz, &tri, det);
                b.flat_at(false, 0.5, 1.0, nx, nz - 1, &tri, det);
            }
        }
    }
    // each cell's candidate floors: headroom clear, no wall rising off it; a floor a leaf alone walls is a doorway's
    let mut doors = grid();
    let cand: Vec<Vec<f64>> = (0..n_cells)
        .map(|j| {
            let mut out: Vec<f64> = Vec::new();
            for &y in &b.flat[j] {
                let clear = !b.surf[j].iter().any(|&o| o > y + 1e-3 && o < y + DECK_HEADROOM);
                if !clear || rises(&b.walls[j], y) {
                    continue;
                }
                if rises(&b.leaves[j], y) {
                    if near(&b.up_flat[j], y) && !near(&doors[j], y) {
                        doors[j].push(y);
                    }
                    continue;
                }
                if !near(&out, y) {
                    out.push(y);
                }
            }
            out.sort_by(|q, r| r.partial_cmp(q).unwrap_or(std::cmp::Ordering::Equal));
            out
        })
        .collect();
    // the main deck: the level most floors stand at (ties to the higher)
    let mut bins: HashMap<i64, usize> = HashMap::new();
    for c in &cand {
        for &y in c {
            *bins.entry(crate::js::round(y / LEVEL_BIN) as i64).or_insert(0) += 1;
        }
    }
    let mut main_bin: Option<i64> = None;
    let mut most = 0;
    for (&bn, &n) in &bins {
        if n > most || (n == most && main_bin.is_some_and(|m| bn > m)) {
            most = n;
            main_bin = Some(bn);
        }
    }
    let empty = |y| DeckGrid { cell, min_x, min_z, nx, nz, y, more: None, floors: None, flights: None, ajar: None };
    let Some(main_bin) = main_bin else { return NavalDeck::new(empty(vec![f64::NAN; n_cells])) };
    let main = main_bin as f64 * LEVEL_BIN;
    // every floor at her main deck or over it a node
    let mut at = vec![0usize; n_cells + 1];
    let mut lv = Vec::new();
    for j in 0..n_cells {
        at[j] = lv.len();
        lv.extend(cand[j].iter().rev().filter(|&&q| q >= main - LEVEL_BIN));
    }
    at[n_cells] = lv.len();
    let mut node_cell = vec![0usize; lv.len()];
    for j in 0..n_cells {
        node_cell[at[j]..at[j + 1]].fill(j);
    }
    let nodes = Nodes { b: &b, at, lv, node_cell };
    let m_nodes = nodes.lv.len();
    // kept off her edges while that leaves her the half of her open deck
    let mut s = nodes.settle(inset);
    if inset > 0.0 {
        let bare = nodes.settle(0.0);
        s = if s.count * 2 < bare.count { bare } else { nodes.keep_flights(s, &bare.live, main) };
    }
    // her open deck the grid's own, its highest floor a cell; every other floor kept beside it with its piece
    let mut y = vec![f64::NAN; n_cells];
    let mut top: Vec<Option<usize>> = vec![None; n_cells];
    for a in 0..m_nodes {
        if s.live[a] != 0 && s.piece[a] == s.open {
            y[nodes.node_cell[a]] = fround(nodes.lv[a]);
            top[nodes.node_cell[a]] = Some(a);
        }
    }
    // her open deck is one walk: a cell no side step joins to her largest walk keeps its floor beside it
    {
        let mut comp = vec![-1i64; n_cells];
        let mut sizes: Vec<usize> = Vec::new();
        for j0 in 0..n_cells {
            if y[j0].is_nan() || comp[j0] >= 0 {
                continue;
            }
            let c = sizes.len() as i64;
            let mut stack = vec![j0];
            let mut n = 0;
            comp[j0] = c;
            while let Some(j) = stack.pop() {
                let i = j % nx;
                n += 1;
                let nbrs = [
                    (i > 0).then(|| j - 1),
                    (i < nx - 1).then(|| j + 1),
                    j.checked_sub(nx),
                    Some(j + nx).filter(|&q| q < n_cells),
                ];
                for bq in nbrs.into_iter().flatten() {
                    if comp[bq] >= 0 || y[bq].is_nan() || !b.linked(j, bq, y[j], y[bq]) {
                        continue;
                    }
                    comp[bq] = c;
                    stack.push(bq);
                }
            }
            sizes.push(n);
        }
        let mut big = 0;
        for c in 1..sizes.len() {
            if sizes[c] > sizes[big] {
                big = c;
            }
        }
        for j in 0..n_cells {
            if comp[j] >= 0 && comp[j] != big as i64 {
                y[j] = f64::NAN;
                top[j] = None;
            }
        }
    }
    let mut more = MoreLevels { at: vec![0; n_cells + 1], y: Vec::new(), piece: Vec::new() };
    let mut ids: Vec<i64> = Vec::new();
    for j in 0..n_cells {
        more.at[j] = more.y.len();
        for a in nodes.at[j]..nodes.at[j + 1] {
            if s.live[a] == 0 || top[j] == Some(a) {
                continue;
            }
            let mut p = 0;
            if s.piece[a] != s.open {
                p = match ids.iter().position(|&q| q == s.piece[a]) {
                    Some(q) => q + 1,
                    None => {
                        ids.push(s.piece[a]);
                        ids.len()
                    }
                } as i32;
            }
            more.y.push(fround(nodes.lv[a]));
            more.piece.push(p);
        }
    }
    more.at[n_cells] = more.y.len();
    // every floor of hers whatever its level, looking up
    let mut floors = CellLevels { at: vec![0; n_cells + 1], y: Vec::new() };
    for j in 0..n_cells {
        floors.at[j] = floors.y.len();
        for &q in &cand[j] {
            if near(&b.up_flat[j], q) {
                floors.y.push(fround(q));
            }
        }
    }
    floors.at[n_cells] = floors.y.len();
    // her parts that open, ajar: their lids, a doorway's floor, and the margin the inset kept off each
    let mut ajar = CellLevels { at: vec![0; n_cells + 1], y: Vec::new() };
    {
        let mut sets: Vec<Vec<f64>> = grid();
        let add = |sets: &mut Vec<Vec<f64>>, j: usize, h: f64| {
            if near(&sets[j], h) {
                return false;
            }
            sets[j].push(h);
            true
        };
        let mut front: Vec<(usize, f64)> = Vec::new();
        for j in 0..n_cells {
            for &h in &b.lids[j] {
                if add(&mut sets, j, h) {
                    front.push((j, h));
                }
            }
            for &h in &doors[j] {
                if h >= main - LEVEL_BIN && add(&mut sets, j, h) {
                    front.push((j, h));
                }
            }
        }
        let mut pass = 0.0;
        while pass < inset && !front.is_empty() {
            let mut next = Vec::new();
            for &(j, h) in &front {
                let (i, k) = nodes.ik(j);
                for dk in -1..=1 {
                    for di in -1..=1 {
                        let (ii, kk) = (i + di, k + dk);
                        if (di == 0 && dk == 0) || !nodes.inside(ii, kk) {
                            continue;
                        }
                        let c = nodes.cell(ii, kk);
                        for a in nodes.at[c]..nodes.at[c + 1] {
                            if s.live[a] == 0 && (nodes.lv[a] - h).abs() <= DECK_JOIN && add(&mut sets, c, nodes.lv[a])
                            {
                                next.push((c, nodes.lv[a]));
                            }
                        }
                    }
                }
            }
            front = next;
            pass += 1.0;
        }
        for j in 0..n_cells {
            ajar.at[j] = ajar.y.len();
            ajar.y.extend(sets[j].iter().map(|&h| fround(h)));
        }
        ajar.at[n_cells] = ajar.y.len();
    }
    // her open deck's flights, for the walk: each side two cells share that only a tread joins
    let mut flights: Option<Vec<u8>> = None;
    for j in 0..n_cells {
        if y[j].is_nan() {
            continue;
        }
        if (j + 1) % nx != 0 && (y[j + 1] - y[j]).abs() > DECK_JOIN && b.linked(j, j + 1, y[j], y[j + 1]) {
            flights.get_or_insert_with(|| vec![0; n_cells])[j] |= 1;
        }
        if j + nx < n_cells && (y[j + nx] - y[j]).abs() > DECK_JOIN && b.linked(j, j + nx, y[j], y[j + nx]) {
            flights.get_or_insert_with(|| vec![0; n_cells])[j] |= 2;
        }
    }
    NavalDeck::new(DeckGrid { more: Some(more), floors: Some(floors), flights, ajar: Some(ajar), ..empty(y) })
}

/// `mainLevel`: her main deck's level, the median of her deck's cells (0 for none).
pub fn main_level(deck: &NavalDeck) -> f64 {
    dfo_sea::crew::main_level(&deck.cells())
}

/// The deck's questions over a grid (`deckOf`).
#[derive(Debug, Clone)]
pub struct NavalDeck {
    pub g: DeckGrid,
    /// How many cells are deck.
    pub count: usize,
    sx: f64,
    sz: f64,
    pieces: f64,
    spots_made: HashMap<(u64, Option<u64>), Vec<P3>>,
}

/// The ring search's question and best answer (`nearestCell`).
struct Ring {
    best: Option<usize>,
    d: f64,
    qx: f64,
    qz: f64,
    piece: f64,
    level: f64,
    band: f64,
    near: bool,
    h: f64,
}

/// The walk's heap, the JS's own (ties break as it breaks them).
#[derive(Default)]
struct Heap {
    f: Vec<f64>,
    j: Vec<usize>,
}

impl Heap {
    fn push(&mut self, f: f64, j: usize) {
        let mut n = self.f.len();
        self.f.push(f);
        self.j.push(j);
        while n > 0 {
            let up = (n - 1) >> 1;
            if self.f[up] <= f {
                break;
            }
            self.f[n] = self.f[up];
            self.j[n] = self.j[up];
            n = up;
        }
        self.f[n] = f;
        self.j[n] = j;
    }
    fn pop(&mut self) -> usize {
        let top = self.j[0];
        let last_f = self.f.pop().unwrap_or(0.0);
        let last_j = self.j.pop().unwrap_or(0);
        let len = self.f.len();
        if len > 0 {
            let mut n = 0;
            loop {
                let l = 2 * n + 1;
                let r = l + 1;
                let (mut m, mut mf) = (n, last_f);
                if l < len && self.f[l] < mf {
                    m = l;
                    mf = self.f[l];
                }
                if r < len && self.f[r] < mf {
                    m = r;
                }
                if m == n {
                    break;
                }
                self.f[n] = self.f[m];
                self.j[n] = self.j[m];
                n = m;
            }
            self.f[n] = last_f;
            self.j[n] = last_j;
        }
        top
    }
}

impl NavalDeck {
    /// `deckOf(g)`: the deck's questions over a built or restored grid.
    pub fn new(g: DeckGrid) -> Self {
        let (mut count, mut sx, mut sz) = (0, 0.0, 0.0);
        for j in 0..g.y.len() {
            if !g.y[j].is_nan() {
                count += 1;
                let c = centre_of(&g, j);
                sx += c[0];
                sz += c[2];
            }
        }
        let mut pieces = 1.0;
        if let Some(m) = &g.more {
            for &p in &m.piece {
                if f64::from(p) >= pieces {
                    pieces = f64::from(p) + 1.0;
                }
            }
        }
        NavalDeck { g, count, sx, sz, pieces, spots_made: HashMap::new() }
    }

    fn y(&self, j: usize) -> f64 {
        self.g.y[j]
    }
    fn cell_of(&self, x: f64, z: f64) -> Option<usize> {
        let g = &self.g;
        let i = floor((x - g.min_x) / g.cell);
        let k = floor((z - g.min_z) / g.cell);
        if i < 0.0 || k < 0.0 || i >= g.nx as f64 || k >= g.nz as f64 || i.is_nan() || k.is_nan() {
            None
        } else {
            Some(k as usize * g.nx + i as usize)
        }
    }
    fn centre(&self, j: usize) -> P3 {
        centre_of(&self.g, j)
    }
    /// Whether a walk steps from cell `j` to `n` beside it: within DECK_JOIN, or over a flight's tread.
    fn steps(&self, j: usize, n: usize) -> bool {
        let d = (self.y(n) - self.y(j)).abs();
        if d <= DECK_JOIN {
            return true;
        }
        let Some(fl) = &self.g.flights else { return false };
        if !(d <= FLIGHT_JOIN) {
            return false;
        }
        let nx = self.g.nx;
        if n == j + 1 {
            !n.is_multiple_of(nx) && fl[j] & 1 != 0
        } else if j == n + 1 {
            !j.is_multiple_of(nx) && fl[n] & 1 != 0
        } else if n == j + nx {
            fl[j] & 2 != 0
        } else if j == n + nx {
            fl[n] & 2 != 0
        } else {
            false
        }
    }
    /// Piece `p`'s floor in cell `j`: her open deck's own (0), else one of `more` - or NaN.
    fn level_of(&self, j: usize, p: f64) -> f64 {
        if p <= 0.0 {
            return self.y(j);
        }
        if let Some(m) = &self.g.more {
            for n in m.at[j]..m.at[j + 1] {
                if f64::from(m.piece[n]) == p {
                    return m.y[n];
                }
            }
        }
        f64::NAN
    }
    /// Of piece `p`'s floors in cell `j` the one nearest `h` (every piece's for a negative or NaN `p`), or NaN.
    fn floor_near(&self, j: usize, p: f64, h: f64) -> f64 {
        let mut best = if p > 0.0 { f64::NAN } else { self.y(j) };
        let mut d = if best.is_nan() { f64::INFINITY } else { (best - h).abs() };
        if let Some(m) = &self.g.more {
            for n in m.at[j]..m.at[j + 1] {
                if p >= 0.0 && f64::from(m.piece[n]) != p {
                    continue;
                }
                let e = (m.y[n] - h).abs();
                if e < d {
                    d = e;
                    best = m.y[n];
                }
            }
        }
        best
    }
    fn visit(&self, r: &mut Ring, i: i64, k: i64) {
        let g = &self.g;
        if i < 0 || k < 0 || i >= g.nx as i64 || k >= g.nz as i64 {
            return;
        }
        let j = k as usize * g.nx + i as usize;
        let h = if r.near {
            self.floor_near(j, r.piece, r.level)
        } else if r.piece != 0.0 && !r.piece.is_nan() {
            self.level_of(j, r.piece)
        } else {
            self.y(j)
        };
        if h.is_nan() || (h - r.level).abs() > r.band {
            return;
        }
        let x0 = g.min_x + i as f64 * g.cell;
        let z0 = g.min_z + k as f64 * g.cell;
        let dx = if r.qx < x0 {
            x0 - r.qx
        } else if r.qx > x0 + g.cell {
            r.qx - x0 - g.cell
        } else {
            0.0
        };
        let dz = if r.qz < z0 {
            z0 - r.qz
        } else if r.qz > z0 + g.cell {
            r.qz - z0 - g.cell
        } else {
            0.0
        };
        let d = dx * dx + dz * dz;
        if d < r.d {
            r.d = d;
            r.best = Some(j);
            r.h = h;
        }
    }
    /// The deck cell whose square lies nearest `(x, z)`: rings out from the point's own cell. Of piece `p`'s cells,
    /// within `band` of `level` when one is asked; `near` reads each cell's floor of the piece nearest the level.
    /// Answers the cell and its floor.
    fn nearest_cell(&self, x: f64, z: f64, p: f64, level: f64, band: f64, near: bool) -> Option<(usize, f64)> {
        if self.count == 0 || p >= self.pieces {
            return None;
        }
        let g = &self.g;
        let mut r = Ring {
            best: None,
            d: f64::INFINITY,
            qx: x,
            qz: z,
            piece: if near || p > 0.0 { p } else { 0.0 },
            level,
            band,
            near,
            h: f64::NAN,
        };
        let ci = min(g.nx as f64 - 1.0, max(0.0, floor((x - g.min_x) / g.cell)));
        let ck = min(g.nz as f64 - 1.0, max(0.0, floor((z - g.min_z) / g.cell)));
        if ci.is_nan() || ck.is_nan() {
            return None;
        }
        let (ci, ck) = (ci as i64, ck as i64);
        let far = (ci).max(g.nx as i64 - 1 - ci).max(ck).max(g.nz as i64 - 1 - ck);
        for rr in 0..=far {
            for k in ck - rr..=ck + rr {
                if k == ck - rr || k == ck + rr {
                    for i in ci - rr..=ci + rr {
                        self.visit(&mut r, i, k);
                    }
                } else {
                    self.visit(&mut r, ci - rr, k);
                    self.visit(&mut r, ci + rr, k);
                }
            }
            if r.best.is_some() && r.d <= sq(rr as f64 * g.cell) {
                break;
            }
        }
        r.best.map(|j| (j, r.h))
    }
    /// `(x, z)` brought into cell `j`'s square, a hair inside it, at piece `piece`'s floor there.
    fn square_of(&self, j: usize, x: f64, z: f64, piece: f64) -> P3 {
        let g = &self.g;
        let (i, k) = ((j % g.nx) as f64, (j / g.nx) as f64);
        let e = g.cell * 1e-3;
        let x0 = g.min_x + i * g.cell;
        let z0 = g.min_z + k * g.cell;
        [
            min(x0 + g.cell - e, max(x0 + e, x)),
            if piece > 0.0 { self.level_of(j, piece) } else { self.y(j) },
            min(z0 + g.cell - e, max(z0 + e, z)),
        ]
    }
    /// Whether the straight line from `p0` to `p1` stays on deck, every cell it crosses (both beside a corner).
    fn line_on_deck(&self, p0: P3, p1: P3) -> bool {
        let g = &self.g;
        let (nx, nz) = (g.nx as i64, g.nz as i64);
        let mut i = floor((p0[0] - g.min_x) / g.cell) as i64;
        let mut k = floor((p0[2] - g.min_z) / g.cell) as i64;
        let i1 = floor((p1[0] - g.min_x) / g.cell) as i64;
        let k1 = floor((p1[2] - g.min_z) / g.cell) as i64;
        if i < 0 || k < 0 || i >= nx || k >= nz || self.y((k * nx + i) as usize).is_nan() {
            return false;
        }
        let dx = p1[0] - p0[0];
        let dz = p1[2] - p0[2];
        let si: i64 = if dx > 0.0 {
            1
        } else if dx < 0.0 {
            -1
        } else {
            0
        };
        let sk: i64 = if dz > 0.0 {
            1
        } else if dz < 0.0 {
            -1
        } else {
            0
        };
        let tdx = if si != 0 { g.cell / dx.abs() } else { f64::INFINITY };
        let tdz = if sk != 0 { g.cell / dz.abs() } else { f64::INFINITY };
        let mut tx = if si != 0 {
            (g.min_x + (if si > 0 { i + 1 } else { i }) as f64 * g.cell - p0[0]) / dx
        } else {
            f64::INFINITY
        };
        let mut tz = if sk != 0 {
            (g.min_z + (if sk > 0 { k + 1 } else { k }) as f64 * g.cell - p0[2]) / dz
        } else {
            f64::INFINITY
        };
        let mut was = (k * nx + i) as usize;
        let on = |was: usize, ii: i64, kk: i64| {
            ii >= 0 && kk >= 0 && ii < nx && kk < nz && {
                let c = (kk * nx + ii) as usize;
                !self.y(c).is_nan() && self.steps(was, c)
            }
        };
        let mut n = (i1 - i).abs() + (k1 - k).abs();
        while (i != i1 || k != k1) && n >= 0 {
            if (tx - tz).abs() < 1e-9 {
                if !on(was, i + si, k) || !on(was, i, k + sk) {
                    return false;
                }
                i += si;
                k += sk;
                tx += tdx;
                tz += tdz;
            } else if tx < tz {
                i += si;
                tx += tdx;
            } else {
                k += sk;
                tz += tdz;
            }
            if !on(was, i, k) {
                return false;
            }
            was = (k * nx + i) as usize;
            n -= 1;
        }
        i == i1 && k == k1
    }

    /// Whether `(x, z)` (her frame) stands on deck.
    pub fn walkable(&self, x: f64, z: f64) -> bool {
        self.cell_of(x, z).is_some_and(|j| !self.y(j).is_nan())
    }
    /// `heightAt(x, z, h, piece)`: her open deck's height (no `h`), else of `piece`'s floors (every piece's for None)
    /// the one nearest `h`; NaN off it.
    pub fn height_at(&self, x: f64, z: f64, h: Option<f64>, piece: Option<f64>) -> f64 {
        let Some(j) = self.cell_of(x, z) else { return f64::NAN };
        let p = piece.map_or(-1.0, |p| max(0.0, p));
        match h {
            Some(h) if self.g.more.is_some() => self.floor_near(j, p, h),
            _ if p > 0.0 => f64::NAN,
            _ => self.y(j),
        }
    }
    /// `pieceAt(x, z, h, band)`: the piece whose floor under `(x, z)` stands nearest `h`, -1 off every floor (or past
    /// `band`; pass infinity for none).
    pub fn piece_at(&self, x: f64, z: f64, h: f64, band: f64) -> i32 {
        let Some(j) = self.cell_of(x, z) else { return -1 };
        let mut best = if self.y(j).is_nan() { -1 } else { 0 };
        let mut d = if best < 0 { f64::INFINITY } else { (self.y(j) - h).abs() };
        if let Some(m) = &self.g.more {
            for n in m.at[j]..m.at[j + 1] {
                let e = (m.y[n] - h).abs();
                if e < d {
                    d = e;
                    best = m.piece[n];
                }
            }
        }
        if d <= band {
            best
        } else {
            -1
        }
    }
    /// `ajarAt`: of the floors her parts that open stand over or in under `(x, z)` the one nearest `h`, or NaN.
    pub fn ajar_at(&self, x: f64, z: f64, h: f64) -> f64 {
        let Some(a) = &self.g.ajar else { return f64::NAN };
        let Some(j) = self.cell_of(x, z) else { return f64::NAN };
        let (mut best, mut d) = (f64::NAN, f64::INFINITY);
        for n in a.at[j]..a.at[j + 1] {
            let e = (a.y[n] - h).abs();
            if e < d {
                d = e;
                best = a.y[n];
            }
        }
        best
    }
    /// `keep`: where the leash puts a body at `(x, z)` that last stood at `reference` on `piece` (-1 on none of hers):
    /// that piece's floor there within FLIGHT_JOIN, else the nearest of its cells with such a floor, else its edge.
    pub fn keep(&self, x: f64, z: f64, reference: f64, piece: f64) -> Option<P3> {
        let p = if piece < 0.0 { -1.0 } else { piece };
        let own = self.cell_of(x, z).map_or(f64::NAN, |c| self.floor_near(c, p, reference));
        if (own - reference).abs() <= FLIGHT_JOIN {
            return Some([x, own, z]);
        }
        if let Some((j, h)) = self.nearest_cell(x, z, p, reference, FLIGHT_JOIN, true) {
            let mut out = self.square_of(j, x, z, 0.0);
            out[1] = h;
            return Some(out);
        }
        self.clamp(x, z, max(0.0, p), f64::NAN)
    }
    /// `under(x, z, h, reach)`: whether a floor of hers (any level, a shut cover's top too) stands under a point -
    /// within `reach`, no more than a step over `h` and no more than a head's room under it.
    pub fn under(&self, x: f64, z: f64, h: f64, reach: f64) -> bool {
        let g = &self.g;
        let r = ceil(reach / g.cell);
        let ci = floor((x - g.min_x) / g.cell);
        let ck = floor((z - g.min_z) / g.cell);
        let lo = h - DECK_HEADROOM;
        let hi = h + DECK_STEP;
        let rr = reach * reach;
        let (Some((k0, k1)), Some((i0, i1))) = (
            span(max(0.0, ck - r), min(g.nz as f64 - 1.0, ck + r)),
            span(max(0.0, ci - r), min(g.nx as f64 - 1.0, ci + r)),
        ) else {
            return false;
        };
        let inb = |v: f64| v >= lo && v <= hi;
        for k in k0..=k1 {
            for i in i0..=i1 {
                let x0 = g.min_x + i as f64 * g.cell;
                let z0 = g.min_z + k as f64 * g.cell;
                let dx = if x < x0 {
                    x0 - x
                } else if x > x0 + g.cell {
                    x - x0 - g.cell
                } else {
                    0.0
                };
                let dz = if z < z0 {
                    z0 - z
                } else if z > z0 + g.cell {
                    z - z0 - g.cell
                } else {
                    0.0
                };
                if dx * dx + dz * dz > rr {
                    continue;
                }
                let j = k as usize * g.nx + i as usize;
                if let Some(a) = &g.ajar {
                    if a.y[a.at[j]..a.at[j + 1]].iter().any(|&v| inb(v)) {
                        return true;
                    }
                }
                if let Some(f) = &g.floors {
                    if f.y[f.at[j]..f.at[j + 1]].iter().any(|&v| inb(v)) {
                        return true;
                    }
                    continue;
                }
                if inb(self.y(j)) {
                    return true;
                }
                if let Some(m) = &g.more {
                    if m.y[m.at[j]..m.at[j + 1]].iter().any(|&v| inb(v)) {
                        return true;
                    }
                }
            }
        }
        false
    }
    /// `nearest(x, z, level)`: the centre of the deck cell nearest `(x, z)` (within DECK_STEP of `level` unless NaN).
    pub fn nearest(&self, x: f64, z: f64, level: f64) -> Option<P3> {
        self.nearest_cell(x, z, 0.0, level, DECK_STEP, false).map(|(j, _)| self.centre(j))
    }
    /// `clamp(x, z, out, piece, level)`: the deck point nearest `(x, z)` of `piece`, a hair inside its cell's square.
    pub fn clamp(&self, x: f64, z: f64, piece: f64, level: f64) -> Option<P3> {
        self.nearest_cell(x, z, piece, level, DECK_STEP, false).map(|(j, _)| self.square_of(j, x, z, piece))
    }
    /// `land(x, z, h)`: where a body put aboard from `(x, h, z)` comes down - where it stands on a floor of hers
    /// already, else across from it on her main deck's own floor.
    pub fn land(&self, x: f64, z: f64, h: f64) -> Option<P3> {
        if self.count == 0 {
            return None;
        }
        let on = self.height_at(x, z, Some(h), None);
        if (on - h).abs() <= DECK_STEP {
            return Some([x, on, z]);
        }
        let g = &self.g;
        let lv = main_level(self);
        let k = floor((z - g.min_z) / g.cell);
        let mut j = None;
        let mut best = f64::INFINITY;
        if k >= 0.0 && k < g.nz as f64 {
            for i in 0..g.nx {
                let c = k as usize * g.nx + i;
                let x0 = g.min_x + i as f64 * g.cell;
                if !((self.y(c) - lv).abs() <= DECK_FLOOR) {
                    continue;
                }
                let dx = if x < x0 {
                    x0 - x
                } else if x > x0 + g.cell {
                    x - x0 - g.cell
                } else {
                    0.0
                };
                if dx < best {
                    best = dx;
                    j = Some(c);
                }
            }
        }
        let j = j.or_else(|| self.nearest_cell(x, z, 0.0, lv, DECK_FLOOR, false).map(|(j, _)| j))?;
        Some(self.square_of(j, x, z, 0.0))
    }
    /// `rail(side, z, out, level)`: her rail's deck point on `side` (+1 starboard) at `z`, never past her centreline.
    /// A NaN `z` answers as the JS does (its outermost x, y and z NaN).
    pub fn rail(&self, side: f64, z: f64, level: f64) -> Option<P3> {
        if self.count == 0 {
            return None;
        }
        let g = &self.g;
        let k0 = min(g.nz as f64 - 1.0, max(0.0, floor((z - g.min_z) / g.cell)));
        for r in 0..g.nz {
            for pass in 0..(if r > 0 { 2 } else { 1 }) {
                let k = if pass > 0 { k0 + r as f64 } else { k0 - r as f64 };
                if k < 0.0 || k >= g.nz as f64 {
                    continue;
                }
                for n in 0..g.nx {
                    let i = if side > 0.0 { g.nx - 1 - n } else { n };
                    let x = g.min_x + (i as f64 + 0.5) * g.cell;
                    if x * side < 0.0 {
                        break;
                    }
                    if k.is_nan() {
                        return Some([x, f64::NAN, f64::NAN]);
                    }
                    let y = self.y(k as usize * g.nx + i);
                    if y.is_nan() || (y - level).abs() > DECK_STEP {
                        continue;
                    }
                    return Some([x, y, g.min_z + (k + 0.5) * g.cell]);
                }
            }
        }
        None
    }
    /// `spots(n, level)`: `n` spots spread across the deck - farthest-point sampling from the cell nearest her middle -
    /// across her cells within DECK_STEP of `level` alone when one is asked. Kept once made.
    pub fn spots(&mut self, n: f64, level: Option<f64>) -> Vec<P3> {
        if self.count == 0 || n <= 0.0 {
            return Vec::new();
        }
        let key = (n.to_bits(), level.map(f64::to_bits));
        if let Some(made) = self.spots_made.get(&key) {
            return made.clone();
        }
        let made = self.make_spots(n, level);
        self.spots_made.insert(key, made.clone());
        made
    }
    fn make_spots(&self, n: f64, level: Option<f64>) -> Vec<P3> {
        let g = &self.g;
        let mut cells = Vec::with_capacity(self.count);
        for j in 0..g.y.len() {
            if !g.y[j].is_nan() && level.is_none_or(|l| (g.y[j] - l).abs() <= DECK_STEP) {
                cells.push(j);
            }
        }
        let m = cells.len();
        if m == 0 {
            return Vec::new();
        }
        let xs: Vec<f64> = cells.iter().map(|&j| g.min_x + ((j % g.nx) as f64 + 0.5) * g.cell).collect();
        let zs: Vec<f64> = cells.iter().map(|&j| g.min_z + ((j / g.nx) as f64 + 0.5) * g.cell).collect();
        let first = if m == self.count {
            match self.nearest(self.sx / self.count as f64, self.sz / self.count as f64, f64::NAN) {
                Some(p) => p,
                None => return Vec::new(),
            }
        } else {
            let (mut cx, mut cz) = (0.0, 0.0);
            for q in 0..m {
                cx += xs[q];
                cz += zs[q];
            }
            cx /= m as f64;
            cz /= m as f64;
            let (mut b, mut bd) = (0, f64::INFINITY);
            for q in 0..m {
                let d = sq(xs[q] - cx) + sq(zs[q] - cz);
                if d < bd {
                    bd = d;
                    b = q;
                }
            }
            self.centre(cells[b])
        };
        let mut out = vec![first];
        let mut far = vec![f64::INFINITY; m];
        while (out.len() as f64) < min(n, m as f64) {
            let last = out[out.len() - 1];
            let (lx, lz) = (last[0], last[2]);
            let (mut best, mut best_d) = (0, -1.0);
            for q in 0..m {
                let dx = xs[q] - lx;
                let dz = zs[q] - lz;
                let d = dx * dx + dz * dz;
                if d < far[q] {
                    far[q] = d;
                }
                if far[q] > best_d {
                    best_d = far[q];
                    best = q;
                }
            }
            if best_d <= 0.0 {
                break;
            }
            out.push(self.centre(cells[best]));
        }
        out
    }
    /// `path(a, b)`: a walk from `a` to `b` (`[x, z]`) - the deck cells' centres cell to cell within DECK_JOIN (or
    /// up a flight), the corners cut where the straight line stays on deck; None when no walk joins them.
    pub fn path(&self, a: [f64; 2], b: [f64; 2]) -> Option<Vec<P3>> {
        let s = self.nearest(a[0], a[1], f64::NAN)?;
        let e = self.nearest(b[0], b[1], f64::NAN)?;
        let js = self.cell_of(s[0], s[2])?;
        let je = self.cell_of(e[0], e[2])?;
        let g = &self.g;
        let n_cells = g.y.len();
        let mut cost = vec![0.0f64; n_cells];
        let mut from: Vec<Option<usize>> = vec![None; n_cells];
        let mut seen = vec![false; n_cells];
        let mut shut = vec![false; n_cells];
        let mut heap = Heap::default();
        let (ex, ez) = (e[0], e[2]);
        let hd = |j: usize| {
            let dx = g.min_x + ((j % g.nx) as f64 + 0.5) * g.cell - ex;
            let dz = g.min_z + ((j / g.nx) as f64 + 0.5) * g.cell - ez;
            (dx * dx + dz * dz).sqrt()
        };
        seen[js] = true;
        heap.push(hd(js), js);
        let (nx, nz) = (g.nx as i64, g.nz as i64);
        while !heap.f.is_empty() {
            let j = heap.pop();
            if shut[j] {
                continue;
            }
            shut[j] = true;
            if j == je {
                break;
            }
            let (i, k) = ((j % g.nx) as i64, (j / g.nx) as i64);
            for dk in -1..=1i64 {
                for di in -1..=1i64 {
                    if di == 0 && dk == 0 {
                        continue;
                    }
                    let (ii, kk) = (i + di, k + dk);
                    if ii < 0 || kk < 0 || ii >= nx || kk >= nz {
                        continue;
                    }
                    let n = (kk * nx + ii) as usize;
                    if shut[n] || self.y(n).is_nan() || !self.steps(j, n) {
                        continue;
                    }
                    if di != 0
                        && dk != 0
                        && !(self.steps(j, (k * nx + ii) as usize) && self.steps(j, (kk * nx + i) as usize))
                    {
                        continue;
                    }
                    let c = cost[j] + (if di != 0 && dk != 0 { std::f64::consts::SQRT_2 } else { 1.0 }) * g.cell;
                    if !seen[n] || c < cost[n] {
                        seen[n] = true;
                        cost[n] = c;
                        from[n] = Some(j);
                        heap.push(c + hd(n), n);
                    }
                }
            }
        }
        if !shut[je] {
            return None;
        }
        let mut cells = Vec::new();
        let mut j = Some(je);
        while let Some(c) = j {
            cells.push(c);
            j = if c == js { None } else { from[c] };
        }
        cells.reverse();
        let mut out = vec![self.centre(cells[0])];
        let mut at = 0;
        while at < cells.len() - 1 {
            let mut next = at + 1;
            let p0 = self.centre(cells[at]);
            let mut q = at + 2;
            while q < cells.len() && self.line_on_deck(p0, self.centre(cells[q])) {
                next = q;
                q += 1;
            }
            out.push(self.centre(cells[next]));
            at = next;
        }
        Some(out)
    }
}

fn centre_of(g: &DeckGrid, j: usize) -> P3 {
    let (i, k) = ((j % g.nx) as f64, (j / g.nx) as f64);
    [g.min_x + (i + 0.5) * g.cell, g.y[j], g.min_z + (k + 0.5) * g.cell]
}

impl Deck for NavalDeck {
    fn count(&self) -> usize {
        self.count
    }
    fn cells(&self) -> DeckCells<'_> {
        DeckCells { cell: self.g.cell, min_z: self.g.min_z, nx: self.g.nx, y: &self.g.y }
    }
    fn walkable(&mut self, x: f64, z: f64) -> bool {
        NavalDeck::walkable(self, x, z)
    }
    fn height_at(&mut self, x: f64, z: f64) -> f64 {
        NavalDeck::height_at(self, x, z, None, None)
    }
    fn nearest(&mut self, x: f64, z: f64, level: f64) -> Option<P3> {
        NavalDeck::nearest(self, x, z, level)
    }
    fn clamp(&mut self, x: f64, z: f64, level: f64) -> Option<P3> {
        NavalDeck::clamp(self, x, z, 0.0, level)
    }
    fn rail(&mut self, side: f64, z: f64, level: f64) -> Option<P3> {
        NavalDeck::rail(self, side, z, level)
    }
    fn spots(&mut self, n: f64, level: Option<f64>) -> Vec<P3> {
        NavalDeck::spots(self, n, level)
    }
    fn path(&mut self, a: [f64; 2], b: [f64; 2]) -> Option<Vec<P3>> {
        NavalDeck::path(self, a, b)
    }
}
