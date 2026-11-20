//! A resident's walk from one place to another in a town (`src/systems/livingWorld/townPaths.js`): an A* over the
//! town's navgrid (src/world/city/cityNavigation.js: 1.6 m cells, a building's footprint weight 0), four neighbours as
//! the walkers step, each step's cost by its tile's weight, so a resident keeps to the streets. Only the static
//! weight is read, so a path is the same path on every client.
//!
//! The search keeps its arrays in a [`PathScratch`] the caller owns, one per grid, so a town's walks allocate
//! nothing past the first. The scratch's `g` and `f` are single floats, as the JS's `Float32Array`s: the order
//! cells open in turns on their rounding.

use crate::lw_math::{atan2, hypot2};
use dfo_sheet::js::{max, min};
use std::collections::{HashMap, VecDeque};

/// A navgrid cell's side (m): src/world/city/cityNavigation.js `NAV_CELL` (4096 * 0.025 / 64).
pub const NAV_CELL: f64 = 4096.0 * 0.025 / 64.0;
/// Half a cell (m).
pub const HALF_CELL: f64 = NAV_CELL / 2.0;
/// The most cells one search opens before it gives up.
pub const PATH_MAX_EXPANSIONS: f64 = 120000.0;
/// The most walks waiting to be searched.
pub const PATH_QUEUE_MAX: usize = 96;

/// `stepCost(weight)`: a step's cost by its tile's weight: a road (15) 1, grass (12) 1.3, stone (4) 2.1.
pub fn step_cost(weight: f64) -> f64 {
    1.0 + (15.0 - weight) / 10.0
}

/// A town's navgrid: its size, each cell's static weight, and its bytes when it has them (the weight in the high
/// nibble).
pub trait NavGrid {
    fn width(&self) -> usize;
    fn height(&self) -> usize;
    fn weight_at(&self, gx: i64, gy: i64) -> f64;
    /// The grid's own bytes, `width * height` of them, if it keeps them.
    fn grid(&self) -> Option<&[u8]> {
        None
    }
}

/// A grid's search arrays, shared by every search over it: a stamp per search, so nothing is cleared.
#[derive(Clone, Debug, Default)]
pub struct PathScratch {
    stamp: Vec<i32>,
    g: Vec<f32>,
    from: Vec<i32>,
    closed: Vec<i32>,
    heap: Vec<i32>,
    f: Vec<f32>,
    order: Vec<i32>,
    search: i32,
}

impl PathScratch {
    fn fit(&mut self, n: usize) {
        if self.stamp.len() != n {
            *self = PathScratch {
                stamp: vec![0; n],
                g: vec![0.0; n],
                from: vec![0; n],
                closed: vec![0; n],
                heap: vec![0; n],
                f: vec![0.0; n],
                order: vec![0; n],
                search: 0,
            };
        }
    }
}

/// A search's options: the most cells it opens, and the heuristic's weight (1 the cheapest way).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PathOpts {
    pub max_expansions: f64,
    pub h_weight: f64,
}

impl Default for PathOpts {
    fn default() -> Self {
        PathOpts { max_expansions: PATH_MAX_EXPANSIONS, h_weight: 1.0 }
    }
}

/// A step's answer: the cells found (both ends), no way, or still under way.
#[derive(Clone, Debug, PartialEq)]
pub enum PathStep {
    Found(Vec<[i64; 2]>),
    NoWay,
    Pending,
}

/// `townPathSearch(nav, a, b, opts)`: one search, run in slices. `step(n)` opens at most `n` more cells. Sliced or
/// whole, the same answer. A search another one ran over the scratch since its last step begins again.
#[derive(Clone, Debug)]
pub struct TownPathSearch {
    start: usize,
    goal: usize,
    a: [i64; 2],
    b: [i64; 2],
    opts: PathOpts,
    id: i32,
    size: usize,
    opened: i32,
    expansions: f64,
    answer: Option<PathStep>,
    /// The cells the last step opened.
    pub spent: f64,
}

impl TownPathSearch {
    pub fn new(nav: &dyn NavGrid, scratch: &mut PathScratch, a: [i64; 2], b: [i64; 2], opts: PathOpts) -> Self {
        let (w, h) = (nav.width() as i64, nav.height() as i64);
        let inb = |p: [i64; 2]| p[0] >= 0 && p[1] >= 0 && p[0] < w && p[1] < h;
        let mut s = TownPathSearch {
            start: 0,
            goal: 0,
            a,
            b,
            opts,
            id: 0,
            size: 0,
            opened: 0,
            expansions: 0.0,
            answer: None,
            spent: 0.0,
        };
        if !inb(a) || !inb(b) || !(nav.weight_at(a[0], a[1]) > 0.0) || !(nav.weight_at(b[0], b[1]) > 0.0) {
            s.answer = Some(PathStep::NoWay);
            return s;
        }
        s.start = (a[1] * w + a[0]) as usize;
        s.goal = (b[1] * w + b[0]) as usize;
        if s.start == s.goal {
            s.answer = Some(PathStep::Found(vec![a]));
            return s;
        }
        scratch.fit((w * h) as usize);
        s.begin(scratch);
        s
    }

    fn heuristic(&self, x: i64, y: i64) -> f64 {
        self.opts.h_weight * ((x - self.b[0]).abs() + (y - self.b[1]).abs()) as f64
    }

    fn begin(&mut self, sc: &mut PathScratch) {
        sc.search = sc.search.wrapping_add(1);
        self.id = sc.search;
        self.size = 0;
        self.opened = 0;
        self.expansions = 0.0;
        let st = self.start;
        sc.stamp[st] = self.id;
        sc.g[st] = 0.0;
        sc.from[st] = -1;
        sc.f[st] = self.heuristic(self.a[0], self.a[1]) as f32;
        sc.order[st] = self.opened;
        self.opened += 1;
        sc.heap[self.size] = st as i32;
        self.size += 1;
    }

    /// Opens at most `n` more cells (`f64::INFINITY`: the whole search).
    pub fn step(&mut self, nav: &dyn NavGrid, sc: &mut PathScratch, n: f64) -> PathStep {
        self.spent = 0.0;
        if let Some(a) = &self.answer {
            return a.clone();
        }
        let w = nav.width();
        sc.fit(w * nav.height());
        if sc.search != self.id {
            self.begin(sc);
        }
        let grid = nav.grid().filter(|g| g.len() == w * nav.height());
        let mut budget = n;
        while self.size > 0 {
            // pop: the least f, ties by the order opened
            let cur = sc.heap[0] as usize;
            self.size -= 1;
            let last = sc.heap[self.size] as usize;
            if self.size > 0 {
                let mut k = 0;
                let (lf, lo) = (sc.f[last], sc.order[last]);
                loop {
                    let l = 2 * k + 1;
                    if l >= self.size {
                        break;
                    }
                    let r = l + 1;
                    let mut m = l;
                    let (hr, hl) = (sc.heap[r.min(self.size - 1)] as usize, sc.heap[l] as usize);
                    if r < self.size && (sc.f[hr] < sc.f[hl] || (sc.f[hr] == sc.f[hl] && sc.order[hr] < sc.order[hl])) {
                        m = r;
                    }
                    let mi = sc.heap[m] as usize;
                    if !(sc.f[mi] < lf || (sc.f[mi] == lf && sc.order[mi] < lo)) {
                        break;
                    }
                    sc.heap[k] = mi as i32;
                    k = m;
                }
                sc.heap[k] = last as i32;
            }
            if sc.closed[cur] == self.id {
                continue;
            }
            sc.closed[cur] = self.id;
            if cur == self.goal {
                let mut out = Vec::new();
                let mut i = cur as i32;
                while i != -1 {
                    out.push([i as i64 % w as i64, i as i64 / w as i64]);
                    i = sc.from[i as usize];
                }
                out.reverse();
                let found = PathStep::Found(out);
                self.answer = Some(found.clone());
                return found;
            }
            self.expansions += 1.0;
            if self.expansions > self.opts.max_expansions {
                self.answer = Some(PathStep::NoWay);
                return PathStep::NoWay;
            }
            self.spent += 1.0;
            let (cx, cy) = ((cur % w) as i64, (cur / w) as i64);
            let gc = f64::from(sc.g[cur]);
            // the four neighbours in the walkers' own order: +y, -y, +x, -x
            for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                let (nx, ny) = (cx + dx, cy + dy);
                if nx < 0 || ny < 0 || nx >= w as i64 || ny >= nav.height() as i64 {
                    continue;
                }
                let ni = (ny * w as i64 + nx) as usize;
                let wt = match grid {
                    Some(g) => f64::from(g[ni] >> 4),
                    None => nav.weight_at(nx, ny),
                };
                if !(wt > 0.0) || sc.closed[ni] == self.id {
                    continue;
                }
                let ng = gc + step_cost(wt);
                if sc.stamp[ni] == self.id && ng >= f64::from(sc.g[ni]) {
                    continue;
                }
                sc.stamp[ni] = self.id;
                sc.g[ni] = ng as f32;
                sc.from[ni] = cur as i32;
                sc.f[ni] = (ng + self.heuristic(nx, ny)) as f32;
                sc.order[ni] = self.opened;
                self.opened += 1;
                let fi = sc.f[ni];
                // push: up while less than its parent; the cell pushed is the last opened, so a tie never lifts it
                let mut k = self.size;
                self.size += 1;
                while k > 0 {
                    let p = (k - 1) >> 1;
                    let pi = sc.heap[p];
                    if !(fi < sc.f[pi as usize]) {
                        break;
                    }
                    sc.heap[k] = pi;
                    k = p;
                }
                sc.heap[k] = ni as i32;
            }
            budget -= 1.0;
            if budget <= 0.0 {
                return PathStep::Pending;
            }
        }
        self.answer = Some(PathStep::NoWay);
        PathStep::NoWay
    }
}

/// `findTownPath(nav, a, b, opts)`: the cheapest four-neighbour way from cell `a` to cell `b`, both ends included, or
/// `None` (an end unwalkable, no way, or the search past its cells).
pub fn find_town_path(
    nav: &dyn NavGrid,
    scratch: &mut PathScratch,
    a: [i64; 2],
    b: [i64; 2],
    opts: PathOpts,
) -> Option<Vec<[i64; 2]>> {
    match TownPathSearch::new(nav, scratch, a, b, opts).step(nav, scratch, f64::INFINITY) {
        PathStep::Found(cells) => Some(cells),
        _ => None,
    }
}

/// A walked line: the cell centres where the path turns, both ends kept (location-frame metres), each point's
/// distance along it, and its length.
#[derive(Clone, Debug, PartialEq)]
pub struct PathLine {
    pub pts: Vec<[f64; 2]>,
    pub len: f64,
    pub cum: Vec<f64>,
}

/// `pathLine(cells)`: a path's cells as the walked line.
pub fn path_line(cells: &[[i64; 2]]) -> PathLine {
    let at = |c: [i64; 2]| [c[0] as f64 * NAV_CELL + HALF_CELL, c[1] as f64 * NAV_CELL + HALF_CELL];
    let mut pts = Vec::new();
    for (i, &c) in cells.iter().enumerate() {
        if i == 0 || i == cells.len() - 1 {
            pts.push(at(c));
            continue;
        }
        let (p, n) = (cells[i - 1], cells[i + 1]);
        if c[0] - p[0] != n[0] - c[0] || c[1] - p[1] != n[1] - c[1] {
            pts.push(at(c));
        }
    }
    let mut cum = vec![0.0];
    for i in 1..pts.len() {
        cum.push(cum[i - 1] + hypot2(pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1]));
    }
    let len = if pts.is_empty() { 0.0 } else { cum[cum.len() - 1] };
    PathLine { pts, len, cum }
}

/// `pointOnLine(line, s)`: the point `s` metres along a walked line (clamped to its ends) and the way it faces there
/// (a world yaw: 0 is +z). Answers `(x, z, yaw)`.
pub fn point_on_line(line: &PathLine, s: f64) -> (f64, f64, f64) {
    let (pts, cum) = (&line.pts, &line.cum);
    match pts.len() {
        0 => return (0.0, 0.0, 0.0),
        1 => return (pts[0][0], pts[0][1], 0.0),
        _ => {}
    }
    let d = max(0.0, min(line.len, s));
    let mut i = 1;
    while i < pts.len() - 1 && cum.get(i).is_some_and(|c| *c < d) {
        i += 1;
    }
    let (a, b) = (pts[i - 1], pts[i]);
    let (ci, cp) = (cum.get(i).copied().unwrap_or(f64::NAN), cum.get(i - 1).copied().unwrap_or(f64::NAN));
    let seg = ci - cp;
    let t = if seg > 0.0 { (d - cp) / seg } else { 0.0 };
    (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, atan2(b[0] - a[0], b[1] - a[1]))
}

/// A walk's ends as the book keys them.
type WalkKey = i64;

/// `createPathBook(nav)`: walks asked once and kept by their two ends, searched a slice at a time on the frame's
/// cells. `want` asks for one (a resident on the street waiting on it first) and answers it once searched; `budget`
/// is how many new walks a frame may ask for, `cells` how many cells its searching may open.
#[derive(Clone, Debug)]
pub struct PathBook {
    width: usize,
    max: usize,
    book: HashMap<WalkKey, Option<PathLine>>,
    order: VecDeque<WalkKey>,
    budget: f64,
    cells: f64,
    spent: f64,
    job: Option<(WalkKey, TownPathSearch)>,
    soon: Vec<(WalkKey, [[i64; 2]; 2])>,
    later: Vec<(WalkKey, [[i64; 2]; 2])>,
    scratch: PathScratch,
}

impl PathBook {
    /// A book over `nav`, keeping at most `max` walks (768 in the JS's default), the oldest leaving first.
    pub fn new(nav: &dyn NavGrid, max: usize) -> Self {
        PathBook {
            width: nav.width(),
            max,
            book: HashMap::new(),
            order: VecDeque::new(),
            budget: f64::INFINITY,
            cells: f64::INFINITY,
            spent: 0.0,
            job: None,
            soon: Vec::new(),
            later: Vec::new(),
            scratch: PathScratch::default(),
        }
    }

    fn key_of(&self, a: [i64; 2], b: [i64; 2]) -> WalkKey {
        let w = self.width as i64;
        (a[1] * w + a[0]) * 1048576 + (b[1] * w + b[0])
    }

    /// The next walk waiting, the soon first.
    fn next_asked(&mut self) -> Option<(WalkKey, [[i64; 2]; 2])> {
        for q in [&mut self.soon, &mut self.later] {
            while !q.is_empty() {
                let (key, ends) = q.remove(0);
                if !self.book.contains_key(&key) {
                    return Some((key, ends));
                }
            }
        }
        None
    }

    /// The searching on this frame's cells: the search under way, then the walks waiting, till the cells are spent.
    fn pump(&mut self, nav: &dyn NavGrid) {
        loop {
            if !(self.cells > 0.0) {
                return;
            }
            if self.job.is_none() {
                let Some((key, [a, b])) = self.next_asked() else { return };
                let search = TownPathSearch::new(nav, &mut self.scratch, a, b, PathOpts::default());
                self.job = Some((key, search));
            }
            let Some((key, search)) = self.job.as_mut() else { return };
            let found = search.step(nav, &mut self.scratch, self.cells);
            self.cells -= search.spent;
            self.spent += search.spent;
            let key = *key;
            let line = match found {
                PathStep::Pending => return,
                PathStep::Found(cells) => Some(path_line(&cells)),
                PathStep::NoWay => None,
            };
            self.book.insert(key, line);
            self.order.push_back(key);
            if self.book.len() > self.max {
                if let Some(old) = self.order.pop_front() {
                    self.book.remove(&old);
                }
            }
            self.job = None;
        }
    }

    /// `get(a, b)`: a kept walk: its line, `Some(None)` for no way, `None` not kept.
    pub fn get(&self, a: [i64; 2], b: [i64; 2]) -> Option<Option<&PathLine>> {
        self.book.get(&self.key_of(a, b)).map(Option::as_ref)
    }

    /// `want(a, b, first)`: the walk from cell `a` to `b`: its line, `Some(None)` for no way, `None` while it waits
    /// to be searched (`first`: a resident on the street waits on it, before the rest).
    pub fn want(&mut self, nav: &dyn NavGrid, a: [i64; 2], b: [i64; 2], first: bool) -> Option<Option<&PathLine>> {
        let k = self.key_of(a, b);
        if !self.book.contains_key(&k) {
            if self.job.as_ref().map(|(key, _)| *key) != Some(k) {
                let in_soon = self.soon.iter().any(|(key, _)| *key == k);
                let in_later = self.later.iter().position(|(key, _)| *key == k);
                if !in_soon && in_later.is_none() {
                    if self.budget <= 0.0 || self.soon.len() + self.later.len() >= PATH_QUEUE_MAX {
                        return None;
                    }
                    self.budget -= 1.0;
                    if first { &mut self.soon } else { &mut self.later }.push((k, [a, b]));
                } else if let (true, Some(i)) = (first, in_later) {
                    let walk = self.later.remove(i);
                    self.soon.push(walk);
                }
            }
            self.pump(nav);
        }
        self.book.get(&k).map(Option::as_ref)
    }

    /// `budget(n)`: this frame's new walks asked.
    pub fn set_budget(&mut self, n: f64) {
        self.budget = n;
    }

    /// `cells(n)`: a new frame: the cells its searching may open.
    pub fn set_cells(&mut self, n: f64) {
        self.cells = n;
        self.spent = 0.0;
    }

    /// `run()`: the frame's searching, on what the asking left of its cells.
    pub fn run(&mut self, nav: &dyn NavGrid) {
        self.pump(nav);
    }

    /// The cells this frame's searching opened.
    pub fn spent(&self) -> f64 {
        self.spent
    }

    /// The walks under way and waiting.
    pub fn waiting(&self) -> usize {
        usize::from(self.job.is_some()) + self.soon.len() + self.later.len()
    }

    /// The walks kept.
    pub fn size(&self) -> usize {
        self.book.len()
    }
}
