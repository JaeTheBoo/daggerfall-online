//! The way out on the compass: src/systems/wayOut.js (`trailCells`, `nearestCell`, `stepHitCuts`, `stepKey`,
//! `wayField`, `wayPoint`, `attachCells`, and the reader `createWayOut` as [`WayOut`]).
//!
//! The held map keeps the walked trail, a one-metre grid of `x,y,z` cell keys. The way out is that trail walked
//! backwards: a breadth-first field from the way in over the cells stood in, each walked teleporter an edge from its
//! entrance to its exit. The compass points at the farthest cell along that path, a few cells ahead, that the eye
//! can see. The reader's wall clock (`performance.now`) is passed in to each aim.

use std::collections::HashMap;

use crate::js::{jsmath, number_to_string, string_to_number};

/// The trail's grid, m (src/systems/automap/automap.js `TRAIL_CELL`).
pub const TRAIL_CELL: f64 = 1.0;
/// The prefs key (the `dungeon-way-out` Features row).
pub const WAY_PREF: &str = "dungeonWayOut";
/// How far one step between two cells may climb or drop (m).
pub const WAY_STEP_DY: f64 = 1.0;
/// A place's cell is the nearest trail cell within this (m).
pub const WAY_SNAP_M: f64 = 2.5;
/// How many cells along the path the compass looks for the farthest it can see.
pub const WAY_LOOK_CELLS: usize = 14;
/// Within this of the way in the mark is gone (m).
pub const WAY_HERE_M: f64 = 3.0;
/// While the player stands off the field, it is built again at most this often (s).
pub const WAY_FIELD_S: f64 = 1.0;
/// While the player stands on it and the trail grows, it is built again this often (s).
pub const WAY_REFIELD_S: f64 = 10.0;
/// How many steps one aim asks `step_clear` about.
pub const WAY_STEP_ASKS: f64 = 2000.0;
/// A wall hit this near either end of a step is that cell's own wall (m).
pub const WAY_STEP_END_M: f64 = 0.25;
/// The most one aim spends asking `step_clear`, ms.
pub const WAY_ASK_MS: f64 = 2.0;

/// A trail point: a cell's middle, [x, y, z] m.
pub type Point = [f64; 3];

/// A trail column's key: its cell [x, z] as one number.
pub fn cell_column(x: f64, z: f64) -> f64 {
    (x + 32768.0) * 65536.0 + (z + 32768.0)
}

/// The map key of a column: -0 and 0 are one key, as a JS Map has them.
fn col_key(x: f64, z: f64) -> u64 {
    (cell_column(x, z) + 0.0).to_bits()
}

/// A step between two cells, either way round, as one key.
pub fn step_key(i: f64, j: f64) -> f64 {
    if i < j {
        i * 16_777_216.0 + j
    } else {
        j * 16_777_216.0 + i
    }
}

/// Does a hit `hit` m along a step `len` long stand across it: a wall between the two cells?
pub fn step_hit_cuts(hit: f64, len: f64, end: f64) -> bool {
    hit.is_finite() && hit > end && hit < len - end
}

/// The trail's cells: points at each cell's middle, an index by column, and how many keys have been read.
#[derive(Debug, Clone, Default)]
pub struct TrailCells {
    /// Each cell's middle.
    pub pts: Vec<Point>,
    /// The cell indices on each column (keyed by [`cell_column`]'s bits), in the order they were read.
    pub col: HashMap<u64, Vec<usize>>,
    /// How many trail keys have been read (bad keys count).
    pub read: usize,
}

impl TrailCells {
    /// The cells on column (x, z), in the order they were read.
    pub fn column(&self, x: f64, z: f64) -> &[usize] {
        self.col.get(&col_key(x, z)).map_or(&[], Vec::as_slice)
    }
}

/// `trailCells`: extends `cells` by the trail keys past `cells.read` (a trail only grows, in insertion order). A key
/// whose three parts are not all finite numbers is skipped.
pub fn trail_cells<S: AsRef<str>>(trail: &[S], cells: &mut TrailCells) {
    for key in trail.iter().skip(cells.read) {
        let parts: Vec<f64> = key.as_ref().split(',').map(string_to_number).collect();
        let (Some(&x), Some(&y), Some(&z)) = (parts.first(), parts.get(1), parts.get(2)) else { continue };
        if !x.is_finite() || !y.is_finite() || !z.is_finite() {
            continue;
        }
        let i = cells.pts.len();
        cells.pts.push([(x + 0.5) * TRAIL_CELL, y, (z + 0.5) * TRAIL_CELL]);
        cells.col.entry(col_key(x, z)).or_default().push(i);
    }
    cells.read = trail.len();
}

/// `nearestCell`: the nearest cell to `p` within `snap` m, or -1.
pub fn nearest_cell(cells: &TrailCells, p: Option<Point>, snap: f64) -> i64 {
    let Some(p) = p else { return -1 };
    let cx = (p[0] / TRAIL_CELL).floor();
    let cz = (p[2] / TRAIL_CELL).floor();
    let r = (snap / TRAIL_CELL).ceil();
    // An infinite snap would never end the JS's loop; no cell answers it here.
    if !r.is_finite() {
        return -1;
    }
    let mut best = -1i64;
    let mut best_d = snap;
    let mut dx = -r;
    while dx <= r {
        let mut dz = -r;
        while dz <= r {
            for &i in cells.column(cx + dx, cz + dz) {
                let q = cells.pts[i];
                let d = jsmath::hypot3(q[0] - p[0], q[1] - p[1], q[2] - p[2]);
                if d <= best_d {
                    best_d = d;
                    best = i as i64;
                }
            }
            dz += 1.0;
        }
        dx += 1.0;
    }
    best
}

/// The field: for every cell the next cell toward the way out (-1 where it cannot be walked), and whether that step
/// is a teleporter's jump (1).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WayField {
    /// The next cell toward the way out, or -1.
    pub next: Vec<i64>,
    /// 1 where the step to `next` is a teleporter's jump.
    pub jump: Vec<u8>,
}

impl WayField {
    /// Is cell `i` on the field (it has a way out)?
    pub fn on(&self, i: i64) -> bool {
        i >= 0 && self.next.get(i as usize).is_some_and(|&n| n >= 0)
    }
}

/// A wall test between two cells: true where the step is clear.
pub type Clear<'a> = Option<&'a mut dyn FnMut(usize, usize) -> bool>;

/// `wayField`: a breadth-first walk out from `exit` over the reversed edges. Two cells side by side (the eight round
/// a column, and the column itself) within WAY_STEP_DY of each other's height are a step both ways, unless `clear`
/// says a wall stands across it; a portal [entrance, exit] is a step from its entrance to its exit only.
pub fn way_field(cells: &TrailCells, exit: i64, portals: &[(i64, i64)], mut clear: Clear<'_>) -> WayField {
    let n = cells.pts.len();
    let mut f = WayField { next: vec![-1; n], jump: vec![0; n] };
    if !(exit >= 0 && (exit as usize) < n) {
        return f;
    }
    let mut back: HashMap<usize, Vec<usize>> = HashMap::new();
    for &(a, b) in portals {
        // Out-of-range ends would break the JS's walk; they are left out here.
        if a >= 0 && b >= 0 && a != b && (a as usize) < n && (b as usize) < n {
            back.entry(b as usize).or_default().push(a as usize);
        }
    }
    let exit = exit as usize;
    let mut seen = vec![false; n];
    let mut queue = Vec::with_capacity(n);
    queue.push(exit);
    seen[exit] = true;
    f.next[exit] = exit as i64;
    let mut head = 0;
    while head < queue.len() {
        let i = queue[head];
        head += 1;
        let [px, py, pz] = cells.pts[i];
        let cx = (px / TRAIL_CELL).floor();
        let cz = (pz / TRAIL_CELL).floor();
        for dx in [-1.0, 0.0, 1.0] {
            for dz in [-1.0, 0.0, 1.0] {
                for &j in cells.column(cx + dx, cz + dz) {
                    if seen[j] || (cells.pts[j][1] - py).abs() > WAY_STEP_DY {
                        continue;
                    }
                    if let Some(c) = clear.as_deref_mut() {
                        if !c(i, j) {
                            continue;
                        }
                    }
                    seen[j] = true;
                    f.next[j] = i as i64;
                    queue.push(j);
                }
            }
        }
        if let Some(list) = back.get(&i) {
            for &j in list {
                if seen[j] {
                    continue;
                }
                seen[j] = true;
                f.next[j] = i as i64;
                f.jump[j] = 1;
                queue.push(j);
            }
        }
    }
    f
}

/// `wayPoint`: where the compass points from cell `from`. Along the field toward the way out, the farthest cell within
/// `look` steps that `sees` says the eye can see, never past a teleporter's jump; if nothing ahead is seen, the first
/// step. None when `from` has no way out.
pub fn way_point(
    cells: &TrailCells,
    field: &WayField,
    from: i64,
    sees: &mut dyn FnMut(&Point) -> bool,
    look: usize,
) -> Option<Point> {
    if !field.on(from) {
        return None;
    }
    let mut i = from as usize;
    let mut best = None;
    let mut first = None;
    for _ in 0..look {
        if field.jump.get(i) == Some(&1) {
            first = first.or_else(|| cells.pts.get(i).copied());
            break;
        }
        let j = field.next.get(i).copied().unwrap_or(-1);
        if j < 0 || j as usize == i {
            break;
        }
        let Some(&p) = cells.pts.get(j as usize) else { break };
        first = first.or(Some(p));
        if sees(&p) {
            best = Some(p);
        }
        i = j as usize;
    }
    best.or(first).or_else(|| cells.pts.get(from as usize).copied())
}

/// `attachCells`: the trail's new cells from `from` onto the field, each to the first neighbour already on it (by the
/// field's own step and `clear`'s word), in the order they were stood in. The arrays grow as the JS's typed arrays
/// do (to the larger of the cell count and twice their length).
pub fn attach_cells(cells: &TrailCells, field: &mut WayField, from: usize, mut clear: Clear<'_>) {
    let n = cells.pts.len();
    if field.next.len() < n {
        let cap = n.max(2 * field.next.len());
        field.next.resize(cap, -1);
        field.jump.resize(cap, 0);
    }
    for j in from..n {
        let [px, py, pz] = cells.pts[j];
        let cx = (px / TRAIL_CELL).floor();
        let cz = (pz / TRAIL_CELL).floor();
        let mut to = None;
        'look: for dx in [-1.0, 0.0, 1.0] {
            for dz in [-1.0, 0.0, 1.0] {
                for &i in cells.column(cx + dx, cz + dz) {
                    if i == j || field.next[i] < 0 || (cells.pts[i][1] - py).abs() > WAY_STEP_DY {
                        continue;
                    }
                    if let Some(c) = clear.as_deref_mut() {
                        if !c(i, j) {
                            continue;
                        }
                    }
                    to = Some(i);
                    break 'look;
                }
            }
        }
        if let Some(to) = to {
            field.next[j] = to as i64;
            field.jump[j] = 0;
        }
    }
}

/// A walked teleporter: where its entrance and exit stand (either may be missing).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Portal {
    /// The entrance's position.
    pub entrance: Option<Point>,
    /// The exit's position.
    pub exit: Option<Point>,
}

/// The pacing knobs of `createWayOut`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WayPace {
    /// Off the field, built again at most this often (s).
    pub field_every: f64,
    /// On the field with the trail growing, built again this often (s).
    pub refield_every: f64,
    /// The most steps one aim asks.
    pub step_asks: f64,
    /// The most ms one aim spends asking.
    pub ask_ms: f64,
}

impl Default for WayPace {
    fn default() -> Self {
        Self { field_every: WAY_FIELD_S, refield_every: WAY_REFIELD_S, step_asks: WAY_STEP_ASKS, ask_ms: WAY_ASK_MS }
    }
}

/// `createWayOut`: the host's reader. It keeps the parsed cells, the field and the asked steps between aims.
#[derive(Debug, Clone)]
pub struct WayOut {
    /// The pacing knobs.
    pub pace: WayPace,
    size: i64,
    built_at: f64,
    exit_key: String,
    portal_count: i64,
    covered: usize,
    off_wait: f64,
    walled: bool,
    builds: u64,
    cells: Option<TrailCells>,
    field: Option<WayField>,
    asked: HashMap<u64, bool>,
    pending: Vec<usize>,
    pending_at: usize,
}

impl Default for WayOut {
    fn default() -> Self {
        Self::new(WayPace::default())
    }
}

/// One aim's asks of `step_clear`: a count and a clock.
struct Asks<'a> {
    left: f64,
    until: f64,
    clock: &'a mut dyn FnMut() -> f64,
}

impl Asks<'_> {
    fn spend(&mut self) -> bool {
        let l = self.left;
        self.left -= 1.0;
        l > 0.0 && (self.clock)() < self.until
    }
}

/// One aim's cached, paced step test: the asked steps and the steps left to ask are passed in.
type ClearOf<'a> = dyn FnMut(usize, usize, &mut HashMap<u64, bool>, &mut Vec<usize>) -> bool + 'a;

/// The step tests the host gives: true where no wall stands between two points.
pub type StepClear<'a> = Option<&'a mut dyn FnMut(&Point, &Point) -> bool>;

impl WayOut {
    /// A reader with these knobs.
    pub fn new(pace: WayPace) -> Self {
        Self {
            pace,
            size: -1,
            built_at: f64::NEG_INFINITY,
            exit_key: String::new(),
            portal_count: -1,
            covered: 0,
            off_wait: pace.field_every,
            walled: false,
            builds: 0,
            cells: None,
            field: None,
            asked: HashMap::new(),
            pending: Vec::new(),
            pending_at: 0,
        }
    }

    /// `reset`: forget the cells, the field and the asked steps (the build count stays).
    pub fn reset(&mut self) {
        let builds = self.builds;
        *self = Self { builds, ..Self::new(self.pace) };
    }

    /// How many times the whole field has been built.
    pub fn builds(&self) -> u64 {
        self.builds
    }

    /// `aim`: the compass's [x, z] for the way out, or None at the way in itself (or with no way in or feet).
    /// `clock` is the wall clock in ms.
    #[allow(clippy::too_many_arguments)]
    pub fn aim<S: AsRef<str>>(
        &mut self,
        trail: &[S],
        portals: &[Option<Portal>],
        exit_at: Option<Point>,
        feet: Option<Point>,
        sees: &mut dyn FnMut(&Point) -> bool,
        now_s: f64,
        mut step_clear: StepClear<'_>,
        clock: &mut dyn FnMut() -> f64,
    ) -> Option<[f64; 2]> {
        let (exit_at, feet) = (exit_at?, feet?);
        if jsmath::hypot2(exit_at[0] - feet[0], exit_at[2] - feet[2]) <= WAY_HERE_M
            && (exit_at[1] - feet[1]).abs() <= WAY_STEP_DY * 2.0
        {
            return None;
        }
        let n = trail.len() as i64;
        let ek = format!(
            "{},{},{}",
            number_to_string(exit_at[0]),
            number_to_string(exit_at[1]),
            number_to_string(exit_at[2])
        );
        if self.cells.is_none() || n < self.size || ek != self.exit_key {
            self.reset();
            let mut c = TrailCells::default();
            trail_cells(trail, &mut c);
            self.cells = Some(c);
        } else if n != self.size {
            if let Some(c) = self.cells.as_mut() {
                trail_cells(trail, c);
            }
        }
        let c = self.cells.take().unwrap_or_default();
        let mut asked = std::mem::take(&mut self.asked);
        let mut pending = std::mem::take(&mut self.pending);
        let mut asks = Asks { left: self.pace.step_asks, until: clock() + self.pace.ask_ms, clock };
        let has_step = step_clear.is_some();
        let mut clear_of = |i: usize, j: usize, asked: &mut HashMap<u64, bool>, pending: &mut Vec<usize>| -> bool {
            let Some(sc) = step_clear.as_deref_mut() else { return true };
            let k = step_key(i as f64, j as f64).to_bits();
            if let Some(&known) = asked.get(&k) {
                return known;
            }
            if !asks.spend() {
                pending.extend([i, j]);
                return true;
            }
            let ok = sc(&c.pts[i], &c.pts[j]);
            asked.insert(k, ok);
            ok
        };

        let build =
            |me: &mut Self, clear_of: &mut ClearOf<'_>, asked: &mut HashMap<u64, bool>, pending: &mut Vec<usize>| {
                me.size = n;
                me.built_at = now_s;
                me.exit_key.clone_from(&ek);
                me.portal_count = portals.len() as i64;
                me.walled = false;
                pending.clear();
                me.pending_at = 0;
                me.builds += 1;
                let mut ends = Vec::new();
                for t in portals {
                    let a = nearest_cell(&c, t.and_then(|t| t.entrance), WAY_SNAP_M);
                    let b = nearest_cell(&c, t.and_then(|t| t.exit), WAY_SNAP_M);
                    if a >= 0 && b >= 0 {
                        ends.push((a, b));
                    }
                }
                let exit = nearest_cell(&c, Some(exit_at), WAY_SNAP_M);
                me.field = Some(if has_step {
                    way_field(&c, exit, &ends, Some(&mut |i, j| clear_of(i, j, asked, pending)))
                } else {
                    way_field(&c, exit, &ends, None)
                });
                me.covered = c.pts.len();
            };

        if self.field.is_none() || portals.len() as i64 != self.portal_count {
            build(self, &mut clear_of, &mut asked, &mut pending);
        } else if self.covered < c.pts.len() {
            if let Some(f) = self.field.as_mut() {
                if has_step {
                    attach_cells(&c, f, self.covered, Some(&mut |i, j| clear_of(i, j, &mut asked, &mut pending)));
                } else {
                    attach_cells(&c, f, self.covered, None);
                }
            }
            self.covered = c.pts.len();
        }
        let on_field = |me: &Self, i: i64| me.field.as_ref().is_some_and(|f| f.on(i));
        let mut from = nearest_cell(&c, Some(feet), WAY_SNAP_M);
        let grown = n != self.size;
        if (self.walled && now_s - self.built_at >= self.pace.field_every)
            || (grown && now_s - self.built_at >= self.pace.refield_every)
            || (!on_field(self, from) && now_s - self.built_at >= self.off_wait)
        {
            build(self, &mut clear_of, &mut asked, &mut pending);
            from = nearest_cell(&c, Some(feet), WAY_SNAP_M);
            self.off_wait = if on_field(self, from) {
                self.pace.field_every
            } else {
                self.pace.refield_every.min(self.off_wait * 2.0)
            };
        } else if on_field(self, from) {
            self.off_wait = self.pace.field_every;
        }
        if let (Some(sc), Some(f)) = (step_clear.as_mut(), self.field.as_ref()) {
            while self.pending_at < pending.len() && asks.spend() {
                let (i, j) = (pending[self.pending_at], pending[self.pending_at + 1]);
                self.pending_at += 2;
                let k = step_key(i as f64, j as f64).to_bits();
                if asked.contains_key(&k) {
                    continue;
                }
                let ok = sc(&c.pts[i], &c.pts[j]);
                asked.insert(k, ok);
                if !ok && (f.next.get(j) == Some(&(i as i64)) || f.next.get(i) == Some(&(j as i64))) {
                    self.walled = true;
                }
            }
            if self.pending_at >= pending.len() {
                pending.clear();
                self.pending_at = 0;
            }
        }
        let p = match self.field.as_ref() {
            Some(f) if from >= 0 => way_point(&c, f, from, sees, WAY_LOOK_CELLS),
            _ => None,
        };
        self.cells = Some(c);
        self.asked = asked;
        self.pending = pending;
        Some(p.map_or([exit_at[0], exit_at[2]], |p| [p[0], p[2]]))
    }
}
