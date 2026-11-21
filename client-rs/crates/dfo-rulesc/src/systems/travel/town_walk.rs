//! src/systems/travel/townWalk.js: a journey through a town walks its streets. From where the traveller stands to the street cell
//! nearest its point, or (its point outside the town) to the town's edge nearest it through the open gates; the way's
//! turns string-pulled to straight runs the grid can see along.
//!
//! Pure: a navgrid in (`dfo_society::lw_town_paths::NavGrid`), cells out. The JS keeps a grid's piece labels and edge
//! pieces on the grid (a WeakMap); here the caller keeps what [`components_of`] and [`edge_pieces`] answer.
//!
//! Left out: the sliced runners (`componentsSteps`, `townWayCellsSteps`, `searchSteps`, the IC-STUTTER frame budget).
//! They give the same answer as the whole calls; the host decides how much of a frame a search gets.
//!
//! Full paths of the JS this module ports: `src/systems/travel/townWalk.js`.

use std::collections::BTreeSet;

use dfo_society::lw_town_paths::{NavGrid, PathOpts, PathScratch, PathStep, TownPathSearch};

use crate::js::jsmath::hypot2;

/// The fastest a journey runs while it walks a town's streets (the clock's rate).
pub const TOWN_PACE_MAX: f64 = 5.0;
/// The fastest a journey runs in the Imperial City's streets.
pub const IMPERIAL_PACE_MAX: f64 = 60.0;
/// How far round a cell that is no street the nearest street cell is looked for, cells.
pub const TOWN_SNAP_CELLS: i64 = 8;
/// How many edge streets of the traveller's piece are tried as the way out, nearest first.
pub const TOWN_EXIT_TRIES: usize = 6;
/// The search's heuristic weight.
pub const TOWN_WAY_H_WEIGHT: f64 = 1.5;
/// How far a gate's covered footprint is searched across for the streets either side of it, cells.
pub const GATE_REACH_CELLS: i64 = 24;
/// How far a string-pulled run keeps from every covered cell, cells.
pub const TOWN_WAY_MARGIN: f64 = 0.3;
/// The cells a journey's search opens between two steps (the sliced runner's budget).
pub const WAY_CELLS_A_STEP: f64 = 4096.0;
/// The cells a flood labels between two steps (the sliced runner's budget).
pub const PIECES_CELLS_A_STEP: f64 = 16384.0;

/// A cell, `[x, y]`.
pub type Cell = [i64; 2];

fn inb(nav: &dyn NavGrid, x: i64, y: i64) -> bool {
    x >= 0 && y >= 0 && x < nav.width() as i64 && y < nav.height() as i64
}

fn open(nav: &dyn NavGrid, x: i64, y: i64) -> bool {
    inb(nav, x, y) && nav.weight_at(x, y) > 0.0
}

/// `snapCell`: the nearest street cell to `cell` (itself when it is one) within `radius` cells, ring by ring; `ok`
/// narrows which streets count.
pub fn snap_cell(nav: &dyn NavGrid, cell: Cell, radius: i64, ok: Option<&dyn Fn(i64, i64) -> bool>) -> Option<Cell> {
    let [cx, cy] = cell;
    let take = |x: i64, y: i64| open(nav, x, y) && ok.is_none_or(|f| f(x, y));
    if take(cx, cy) {
        return Some([cx, cy]);
    }
    for r in 1..=radius {
        let mut best = None;
        let mut bd = i64::MAX;
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs().max(dy.abs()) != r || !take(cx + dx, cy + dy) {
                    continue;
                }
                let d = dx * dx + dy * dy;
                if d < bd {
                    bd = d;
                    best = Some([cx + dx, cy + dy]);
                }
            }
        }
        if best.is_some() {
            return best;
        }
    }
    None
}

/// `exitCells`: the town's edge cells that are streets, nearest `toward` first, at most `max`; `ok` narrows them.
pub fn exit_cells(nav: &dyn NavGrid, toward: [f64; 2], max: usize, ok: Option<&dyn Fn(i64, i64) -> bool>) -> Vec<Cell> {
    let (w, h) = (nav.width() as i64, nav.height() as i64);
    let mut out: Vec<(i64, i64, f64)> = Vec::new();
    let mut add = |x: i64, y: i64| {
        if open(nav, x, y) && ok.is_none_or(|f| f(x, y)) {
            let (a, b) = (x as f64 - toward[0], y as f64 - toward[1]);
            out.push((x, y, a * a + b * b));
        }
    };
    for x in 0..w {
        add(x, 0);
        if h > 1 {
            add(x, h - 1);
        }
    }
    for y in 1..h - 1 {
        add(0, y);
        if w > 1 {
            add(w - 1, y);
        }
    }
    // a stable sort on (distance, y, x): JS's comparator, NaN distances keeping their place as 0 does
    dfo_js::sort_by(&mut out, |a, b| {
        ({
            let d = a.2 - b.2;
            let d = if d.is_nan() { 0.0 } else { d };
            d.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal).then(a.1.cmp(&b.1)).then(a.0.cmp(&b.0))
        }) as i8 as f64
    });
    out.into_iter().take(max).map(|(x, y, _)| [x, y]).collect()
}

/// The distance from the segment a-b to the covered cell (cx, cy)'s square.
fn square_gap(a: Cell, b: Cell, cx: f64, cy: f64) -> f64 {
    let (ax, ay, bx, by) = (a[0] as f64, a[1] as f64, b[0] as f64, b[1] as f64);
    let (dx, dy) = (bx - ax, by - ay);
    let l2 = dx * dx + dy * dy;
    let to_seg = |px: f64, py: f64| {
        let u = if l2 > 0.0 { (((px - ax) * dx + (py - ay) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
        hypot2(px - (ax + dx * u), py - (ay + dy * u))
    };
    let to_sq = |px: f64, py: f64| hypot2(((px - cx).abs() - 0.5).max(0.0), ((py - cy).abs() - 0.5).max(0.0));
    [
        to_seg(cx - 0.5, cy - 0.5),
        to_seg(cx + 0.5, cy - 0.5),
        to_seg(cx - 0.5, cy + 0.5),
        to_seg(cx + 0.5, cy + 0.5),
        to_sq(ax, ay),
        to_sq(bx, by),
    ]
    .into_iter()
    .fold(f64::INFINITY, f64::min)
}

/// `clearLine`: whether every cell the straight line from `a` to `b` passes through is a street (its whole
/// supercover), and no covered cell beside it is nearer than `margin` cells.
pub fn clear_line(nav: &dyn NavGrid, a: Cell, b: Cell, margin: f64) -> bool {
    let (mut x, mut y) = (a[0], a[1]);
    let (dx, dy) = ((b[0] - x).abs(), (b[1] - y).abs());
    let (sx, sy) = ((b[0] - x).signum(), (b[1] - y).signum());
    if !open(nav, x, y) {
        return false;
    }
    let mut walked = if margin > 0.0 { Some(vec![[x, y]]) } else { None };
    let mut e = dx - dy;
    let mut n = dx + dy;
    while n > 0 {
        let e2 = 2 * e;
        if e2 > -dy && e2 < dx {
            if !open(nav, x + sx, y) || !open(nav, x, y + sy) {
                return false;
            }
            x += sx;
            y += sy;
            e += dx - dy;
            n -= 1;
        } else if e2 > -dy {
            x += sx;
            e -= dy;
        } else {
            y += sy;
            e += dx;
        }
        if !open(nav, x, y) {
            return false;
        }
        if let Some(w) = walked.as_mut() {
            w.push([x, y]);
        }
        n -= 1;
    }
    if let Some(w) = walked {
        for [wx, wy] in w {
            for oy in -1..=1 {
                for ox in -1..=1 {
                    let (cx, cy) = (wx + ox, wy + oy);
                    if !open(nav, cx, cy) && square_gap(a, b, cx as f64, cy as f64) < margin {
                        return false;
                    }
                }
            }
        }
    }
    true
}

/// `simplifyWay`: a four-neighbour path string-pulled, both ends kept.
pub fn simplify_way(nav: &dyn NavGrid, cells: &[Cell], margin: f64) -> Vec<Cell> {
    if cells.len() <= 2 {
        return cells.to_vec();
    }
    let mut out = vec![cells[0]];
    let mut i = 0;
    while i < cells.len() - 1 {
        let mut j = cells.len() - 1;
        while j > i + 1 && !clear_line(nav, cells[i], cells[j], margin) {
            j -= 1;
        }
        out.push(cells[j]);
        i = j;
    }
    out
}

/// `componentsOf`: each street cell labelled with its piece (four neighbours), 0 for none; row-major.
pub fn components_of(nav: &dyn NavGrid) -> Vec<i32> {
    let (w, h) = (nav.width(), nav.height());
    let mut label = vec![0i32; w * h];
    let mut stack: Vec<usize> = Vec::new();
    let mut next = 0;
    for i in 0..w * h {
        if label[i] != 0 || !open(nav, (i % w) as i64, (i / w) as i64) {
            continue;
        }
        next += 1;
        stack.push(i);
        label[i] = next;
        while let Some(c) = stack.pop() {
            let (x, y) = (c % w, c / w);
            let (xi, yi) = (x as i64, y as i64);
            if x + 1 < w && label[c + 1] == 0 && open(nav, xi + 1, yi) {
                label[c + 1] = next;
                stack.push(c + 1);
            }
            if x > 0 && label[c - 1] == 0 && open(nav, xi - 1, yi) {
                label[c - 1] = next;
                stack.push(c - 1);
            }
            if y + 1 < h && label[c + w] == 0 && open(nav, xi, yi + 1) {
                label[c + w] = next;
                stack.push(c + w);
            }
            if y > 0 && label[c - w] == 0 && open(nav, xi, yi - 1) {
                label[c - w] = next;
                stack.push(c - w);
            }
        }
    }
    label
}

/// `edgePieces`: the pieces that reach the grid's edge, and how many pieces it has.
#[derive(Clone, Debug, PartialEq)]
pub struct EdgePieces {
    pub edge: BTreeSet<i32>,
    pub all: i32,
}

/// `edgePieces(nav)` read off the grid's labels ([`components_of`]).
pub fn edge_pieces(width: usize, height: usize, label: &[i32]) -> EdgePieces {
    let mut edge = BTreeSet::new();
    let at = |i: usize| label.get(i).copied().unwrap_or(0);
    if width > 0 && height > 0 {
        for x in 0..width {
            for i in [x, (height - 1) * width + x] {
                if at(i) != 0 {
                    edge.insert(at(i));
                }
            }
        }
        for y in 0..height {
            for i in [y * width, y * width + width - 1] {
                if at(i) != 0 {
                    edge.insert(at(i));
                }
            }
        }
    }
    let all = label.iter().copied().fold(0, i32::max);
    EdgePieces { edge, all }
}

/// `gatePassage`: from the gate's cell, the axis along which the covered cells end in a street on both sides within
/// `reach` (the shorter where both do), and the covered cells between. `None` where none does.
pub fn gate_passage(nav: &dyn NavGrid, gate: Cell, reach: i64) -> Option<Vec<Cell>> {
    let mut best: Option<(i64, Vec<Cell>)> = None;
    for [dx, dy] in [[1i64, 0i64], [0, 1]] {
        let end = |s: i64| {
            for k in 0..=reach {
                let (x, y) = (gate[0] + dx * s * k, gate[1] + dy * s * k);
                if !inb(nav, x, y) {
                    return None;
                }
                if open(nav, x, y) {
                    return Some(k);
                }
            }
            None
        };
        let (Some(a), Some(b)) = (end(1), end(-1)) else { continue };
        if a == 0 && b == 0 {
            continue;
        }
        if best.as_ref().is_some_and(|(span, _)| a + b >= *span) {
            continue;
        }
        let cells = (-b + 1..a).map(|k| [gate[0] + dx * k, gate[1] + dy * k]).collect();
        best = Some((a + b, cells));
    }
    best.map(|(_, c)| c)
}

/// The journey's grid: a town's with passages carved through it (the weight in the high nibble).
#[derive(Clone, Debug, PartialEq)]
pub struct CarvedNav {
    pub width: usize,
    pub height: usize,
    pub grid: Vec<u8>,
}

impl NavGrid for CarvedNav {
    fn width(&self) -> usize {
        self.width
    }
    fn height(&self) -> usize {
        self.height
    }
    fn weight_at(&self, x: i64, y: i64) -> f64 {
        if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
            f64::from(self.grid[y as usize * self.width + x as usize] >> 4)
        } else {
            0.0
        }
    }
    fn grid(&self) -> Option<&[u8]> {
        Some(&self.grid)
    }
}

/// `carveNav`: the town's grid with each passage's cells made a street of the road's weight (15), the walkers'
/// occupancy flags dropped. `None` when there is nothing to carve: the journey's grid is the town's own.
pub fn carve_nav(nav: &dyn NavGrid, passages: &[Vec<Cell>]) -> Option<CarvedNav> {
    if passages.iter().all(Vec::is_empty) {
        return None;
    }
    let (w, h) = (nav.width(), nav.height());
    let mut grid = match nav.grid() {
        Some(g) if g.len() == w * h => g.to_vec(),
        _ => {
            let mut g = vec![0u8; w * h];
            for y in 0..h {
                for x in 0..w {
                    let wt = crate::js::to_int32(nav.weight_at(x as i64, y as i64)) & 15;
                    g[y * w + x] = (wt << 4) as u8;
                }
            }
            g
        }
    };
    for [x, y] in passages.iter().flatten() {
        if inb(nav, *x, *y) {
            grid[*y as usize * w + *x as usize] = 15 << 4;
        }
    }
    for b in grid.iter_mut() {
        *b &= 0xf0;
    }
    Some(CarvedNav { width: w, height: h, grid })
}

/// The street cell of piece `id` nearest `to` (of any piece when `id` is 0).
fn nearest_in(width: usize, label: &[i32], id: i32, to: [f64; 2]) -> Option<Cell> {
    let mut best = None;
    let mut bd = f64::INFINITY;
    for (i, &l) in label.iter().enumerate() {
        if if id != 0 { l != id } else { l == 0 } {
            continue;
        }
        let (x, y) = ((i % width) as f64, (i / width) as f64);
        let d = (x - to[0]) * (x - to[0]) + (y - to[1]) * (y - to[1]);
        if d < bd {
            bd = d;
            best = Some([x as i64, y as i64]);
        }
    }
    best
}

/// `townWayCells`'s answer: the string-pulled cells, whether the point lies in the grid, and whether the way ends
/// at it (or out of the town).
#[derive(Clone, Debug, PartialEq)]
pub struct TownWay {
    pub cells: Vec<Cell>,
    pub inside: bool,
    pub reached: bool,
}

fn search(nav: &dyn NavGrid, sc: &mut PathScratch, a: Cell, b: Cell, opts: PathOpts) -> Option<Vec<Cell>> {
    match TownPathSearch::new(nav, sc, a, b, opts).step(nav, sc, f64::INFINITY) {
        PathStep::Found(c) => Some(c),
        _ => None,
    }
}

/// `townWayCells(nav, from, to, { maxExpansions, hWeight })`: the way through the town; `label` is the grid's
/// [`components_of`], `opts` defaults to the whole grid's cells and [`TOWN_WAY_H_WEIGHT`].
pub fn town_way_cells(
    nav: &dyn NavGrid,
    scratch: &mut PathScratch,
    label: &[i32],
    from: Cell,
    to: Cell,
    opts: Option<PathOpts>,
) -> Option<TownWay> {
    let w = nav.width();
    let opts = opts.unwrap_or(PathOpts { max_expansions: (w * nav.height()) as f64, h_weight: TOWN_WAY_H_WEIGHT });
    let a = snap_cell(nav, from, TOWN_SNAP_CELLS, None)?;
    let id = label.get(a[1] as usize * w + a[0] as usize).copied().unwrap_or(0);
    let mine = |x: i64, y: i64| label.get(y as usize * w + x as usize).copied() == Some(id);
    let tof = [to[0] as f64, to[1] as f64];
    if inb(nav, to[0], to[1]) {
        let b = snap_cell(nav, to, TOWN_SNAP_CELLS, Some(&mine)).or_else(|| nearest_in(w, label, id, tof));
        let path = b.and_then(|b| search(nav, scratch, a, b, opts))?;
        let own = snap_cell(nav, to, TOWN_SNAP_CELLS, None).or_else(|| nearest_in(w, label, 0, tof));
        let reached = own.is_some_and(|o| mine(o[0], o[1]));
        return Some(TownWay { cells: simplify_way(nav, &path, TOWN_WAY_MARGIN), inside: true, reached });
    }
    for exit in exit_cells(nav, tof, TOWN_EXIT_TRIES, Some(&mine)) {
        if let Some(path) = search(nav, scratch, a, exit, opts) {
            return Some(TownWay { cells: simplify_way(nav, &path, TOWN_WAY_MARGIN), inside: false, reached: true });
        }
    }
    None
}
