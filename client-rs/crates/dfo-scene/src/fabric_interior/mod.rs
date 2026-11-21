//! A fabric building's own interior (src/world/interior/fabricInterior.js), laid from Daggerfall's own kit
//! (src/world/interior/fabricInteriorKit.js, [`kit`]) to its footprint, its storeys, its kind, its door and its windows.
//!
//! The grid ([`fabric_interior_grid`]) is the kit's 3.2 m cells of the footprint in the door's frame (x along the
//! front, z in from it). The plan ([`fabric_interior_plan`]) cuts each storey into rooms by the building's seed and
//! joins the storeys by Daggerfall's stair, its ladder or a hatch. The record ([`record::fabric_interior_record`]) is
//! RMB's own shape: the kit's walls, floors and posts, the doors, the furniture and the donor's cast stood again.
//! Everything is worked from the grid, the pool, the storeys and the key alone, so every client lays the same rooms.

// The loops index sides and rooms as the JS does; the parallel arrays read side by side with it.
#![allow(clippy::needless_range_loop)]

pub mod kit;
pub mod record;

use std::collections::{HashMap, HashSet};

use crate::dungeon::hash32;
use crate::makers::fabric::{in_quad, Quad};
use crate::makers::js::round;
use crate::mesh::js_hypot;
use crate::GLOBAL_SCALE;
use kit::{measure, pool_kind, pool_sets, KIT_CELL};

pub use record::{fabric_interior_record, fabric_piece_box, FabricObject, FabricRecord};

/// A cell of the grid: (i along the front, j in from it).
pub type Cell = [i32; 2];

pub(crate) const SALT: u32 = 0x1c1e;
/// A cell's sides: each side's outward way (x along the front, z in from it), 0 the front's.
pub const FABRIC_SIDES: [[i32; 2]; 4] = [[0, -1], [1, 0], [0, 1], [-1, 0]];
const SIDE: [[i32; 2]; 4] = FABRIC_SIDES;
/// The turn (yRotation, 2048 a whole turn) that takes side 1 (+x) to side s.
pub const FABRIC_SIDE_TURN: [i32; 4] = [1536, 0, 512, 1024];

pub(crate) fn modi(a: i64, n: i64) -> i64 {
    a.rem_euclid(n)
}

/// fabricTurned: a local (x, z) turned by a right-angle yRotation.
pub fn fabric_turned(turn: f64, x: f64, z: f64) -> [f64; 2] {
    match modi(round(turn / 512.0) as i64, 4) {
        1 => [-z, x],
        2 => [-x, -z],
        3 => [z, -x],
        _ => [x, z],
    }
}

/// The door's cell middle along the front, units from the door's middle.
pub const FABRIC_DOOR_CELL_X: f64 = -measure::EXIT_DOOR_MID;
pub(crate) fn cell_x(i: i32) -> f64 {
    i as f64 * KIT_CELL + FABRIC_DOOR_CELL_X
}
pub(crate) fn cell_z(j: i32) -> f64 {
    j as f64 * KIT_CELL + KIT_CELL / 2.0
}
/// fabricCellMiddle: a cell's middle in the interior's frame (classic units).
pub fn fabric_cell_middle(i: i32, j: i32) -> [f64; 2] {
    [cell_x(i), cell_z(j)]
}
pub(crate) fn at(c: Cell, s: usize) -> Cell {
    [c[0] + SIDE[s][0], c[1] + SIDE[s][1]]
}
/// Sort cells by row, then column (the JS's `a[1] - b[1] || a[0] - b[0]`).
pub(crate) fn by_row(a: &Cell, b: &Cell) -> std::cmp::Ordering {
    (a[1], a[0]).cmp(&(b[1], b[0]))
}

/// FABRIC_INTERIOR_MAX: the most cells a grid holds across either side of the door's cell, and in from the front.
pub const FABRIC_INTERIOR_MAX_ACROSS: i32 = 5;
pub const FABRIC_INTERIOR_MAX_DEEP: i32 = 12;
/// The storeys an interior stands at most.
pub const FABRIC_INTERIOR_STOREYS: i32 = 8;
/// A wall and a post stretched up a hair, so no slit shows between two storeys.
pub const FABRIC_WALL_SCALE: f64 = 130.0 / 126.0;

/// A building's grid: its cells (by row), its blind sides (i, j, side) and its footprint in the interior's frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Grid {
    pub cells: Vec<Cell>,
    pub blind: Vec<[i32; 3]>,
    pub quad: Quad,
}

/// fabricInteriorGrid: `q` the footprint (map metres), `door` its door's middle, `n` its front's outward normal,
/// `party` its party-wall bits.
pub fn fabric_interior_grid(q: &Quad, door: [f64; 2], n: [f64; 2], party: u32) -> Grid {
    let (ax, az) = ([n[1], -n[0]], [-n[0], -n[1]]);
    let quad: Quad = q.map(|p| {
        let (dx, dz) = (p[0] - door[0], p[1] - door[1]);
        [(dx * ax[0] + dz * ax[1]) / GLOBAL_SCALE, (dx * az[0] + dz * az[1]) / GLOBAL_SCALE]
    });
    let min = |f: &dyn Fn(&[f64; 2]) -> f64| quad.iter().map(f).fold(f64::INFINITY, f64::min);
    let max = |f: &dyn Fn(&[f64; 2]) -> f64| quad.iter().map(f).fold(f64::NEG_INFINITY, f64::max);
    let i0 = (-FABRIC_INTERIOR_MAX_ACROSS).max(((min(&|p| p[0]) - FABRIC_DOOR_CELL_X) / KIT_CELL).floor() as i32);
    let i1 = FABRIC_INTERIOR_MAX_ACROSS.min(((max(&|p| p[0]) - FABRIC_DOOR_CELL_X) / KIT_CELL).ceil() as i32);
    let j1 = (FABRIC_INTERIOR_MAX_DEEP - 1).min((max(&|p| p[1]) / KIT_CELL).ceil() as i32);
    let mut inside: HashSet<Cell> = HashSet::from([[0, 0]]);
    for j in 0..=j1 {
        for i in i0..=i1 {
            if in_quad(&quad, cell_x(i), cell_z(j)) {
                inside.insert([i, j]);
            }
        }
    }
    let mut seen: HashSet<Cell> = HashSet::from([[0, 0]]);
    let mut todo = vec![[0, 0]];
    while let Some(c) = todo.pop() {
        for s in 0..4 {
            let nb = at(c, s);
            if inside.contains(&nb) && seen.insert(nb) {
                todo.push(nb);
            }
        }
    }
    let mut cells: Vec<Cell> = seen.iter().copied().collect();
    cells.sort_by(by_row);
    let mut blind = Vec::new();
    for &[i, j] in &cells {
        for s in 0..4 {
            if seen.contains(&[i + SIDE[s][0], j + SIDE[s][1]]) {
                continue;
            }
            let px = cell_x(i) + SIDE[s][0] as f64 * KIT_CELL * 0.75;
            let pz = cell_z(j) + SIDE[s][1] as f64 * KIT_CELL * 0.75;
            let (mut e, mut best) = (0, f64::INFINITY);
            for k in 0..4 {
                let d = seg_dist(quad[k], quad[(k + 1) & 3], px, pz);
                if d < best {
                    best = d;
                    e = k;
                }
            }
            if party & (1 << e) != 0 {
                blind.push([i, j, s as i32]);
            }
        }
    }
    Grid { cells, blind, quad }
}

fn seg_dist(a: [f64; 2], b: [f64; 2], x: f64, z: f64) -> f64 {
    let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
    let l = dx * dx + dz * dz;
    let t = if l != 0.0 { (((x - a[0]) * dx + (z - a[1]) * dz) / l).clamp(0.0, 1.0) } else { 0.0 };
    js_hypot(&[a[0] + dx * t - x, a[1] + dz * t - z])
}

// ---------------------------------------------------------------- the plan

fn front_share(kind: &str) -> f64 {
    match kind {
        "shop" | "guild" => 0.6,
        "tavern" | "library" => 0.7,
        "bank" | "house" => 0.5,
        _ => 0.75,
    }
}
fn room_max(kind: &str) -> [usize; 2] {
    match kind {
        "tavern" => [4, 2],
        "guild" => [6, 4],
        "library" => [6, 6],
        _ => [4, 4],
    }
}
fn front_max(kind: &str) -> usize {
    match kind {
        "shop" | "guild" => 9,
        "tavern" | "library" => 12,
        "bank" | "house" => 6,
        _ => 16,
    }
}
fn roles(kind: &str, upper: bool) -> &'static [&'static str] {
    match (kind, upper) {
        ("shop", false) => &["shop", "store", "bedroom", "store"],
        ("shop", true) => &["living", "bedroom", "store", "bedroom"],
        ("tavern", false) => &["taproom", "kitchen", "cellar", "guestroom"],
        ("tavern", true) => &["guestroom"],
        ("house", false) => &["living", "kitchen", "bedroom", "store", "bedroom"],
        ("house", true) => &["bedroom", "bedroom", "store", "bedroom", "study"],
        ("guild", false) => &["hall", "study", "store", "bedroom"],
        ("guild", true) => &["bedroom", "study", "bedroom"],
        ("bank", false) => &["counting", "vault", "store"],
        ("bank", true) => &["study", "bedroom"],
        ("library", false) => &["library", "library", "study"],
        ("library", true) => &["library", "study"],
        ("temple", false) => &["nave", "study", "store", "bedroom"],
        ("temple", true) => &["study", "bedroom"],
        _ => panic!("no roles for {kind}"),
    }
}
pub(crate) fn counter_kind(kind: &str) -> bool {
    kind == "shop" || kind == "bank"
}
const HOME_ONE_STOREY: [&str; 5] = ["living", "bedroom", "kitchen", "bedroom", "store"];

/// edgeKey: a cell edge, its two cells in row order.
pub type Edge = (Cell, Cell);
pub(crate) fn edge_key(a: Cell, b: Cell) -> Edge {
    if a[1] < b[1] || (a[1] == b[1] && a[0] < b[0]) {
        (a, b)
    } else {
        (b, a)
    }
}

/// The cells of a set in their 4-connected pieces (each sorted by row), in the set's first-seen order.
pub(crate) fn pieces(cells: &[Cell]) -> Vec<Vec<Cell>> {
    let mut order: Vec<Cell> = Vec::new();
    let mut left: HashSet<Cell> = HashSet::new();
    for &c in cells {
        if left.insert(c) {
            order.push(c);
        }
    }
    let mut out = Vec::new();
    let mut next = 0;
    while !left.is_empty() {
        while !left.contains(&order[next]) {
            next += 1;
        }
        let c0 = order[next];
        left.remove(&c0);
        let (mut part, mut todo) = (vec![c0], vec![c0]);
        while let Some(c) = todo.pop() {
            for s in 0..4 {
                let nb = at(c, s);
                if left.remove(&nb) {
                    part.push(nb);
                    todo.push(nb);
                }
            }
        }
        part.sort_by(by_row);
        out.push(part);
    }
    out
}
pub(crate) fn joined(cells: &[Cell]) -> bool {
    !cells.is_empty() && pieces(cells).len() == 1
}

fn min_of(v: impl Iterator<Item = i32>) -> i32 {
    v.min().expect("a non-empty set")
}
fn max_of(v: impl Iterator<Item = i32>) -> i32 {
    v.max().expect("a non-empty set")
}

/// cutRooms: a set of cells cut into rooms of at most `max` cells.
fn cut_rooms(cells: &[Cell], max: usize, rng: &mut dyn FnMut() -> f64, out: &mut Vec<Vec<Cell>>) {
    for part in pieces(cells) {
        let w = max_of(part.iter().map(|c| c[0])) - min_of(part.iter().map(|c| c[0])) + 1;
        let d = max_of(part.iter().map(|c| c[1])) - min_of(part.iter().map(|c| c[1])) + 1;
        if part.len() <= 1 || (part.len() <= max && (part.len() <= 2 || rng() < 0.8)) || (w < 2 && d < 2) {
            out.push(part);
            continue;
        }
        let along_x = if w > d || (w == d && rng() < 0.5) { w >= 2 } else { d < 2 };
        let lo = if along_x { min_of(part.iter().map(|c| c[0])) } else { min_of(part.iter().map(|c| c[1])) };
        let len = if along_x { w } else { d } as f64;
        let cut = lo + 1f64.max((len - 1.0).min(round(len / 2.0 + (rng() - 0.5) * (len / 2.0)))) as i32;
        let coord = |c: &Cell| if along_x { c[0] } else { c[1] };
        let lower: Vec<Cell> = part.iter().copied().filter(|c| coord(c) < cut).collect();
        let upper: Vec<Cell> = part.iter().copied().filter(|c| coord(c) >= cut).collect();
        cut_rooms(&lower, max, rng, out);
        cut_rooms(&upper, max, rng, out);
    }
}

/// A doorway between two rooms: its cells either side and the rooms it joins (from the one it was reached from).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Doorway {
    pub a: Cell,
    pub b: Cell,
    pub from: i32,
    pub to: i32,
}

/// An edge a room shares with a room not yet reached: its key and its two cells.
type SharedEdge = (Edge, Cell, Cell);

/// doorwaysOf: from the first room, each room reached by one doorway on an edge it shares with a reached room.
fn doorways_of(
    rooms: &[Room],
    room_of: &HashMap<Cell, i32>,
    rng: &mut dyn FnMut() -> f64,
    avoid: &HashSet<Cell>,
) -> Vec<(Edge, Doorway)> {
    let mut ways: Vec<(Edge, Doorway)> = Vec::new();
    let mut reached: HashSet<i32> = HashSet::from([0]);
    let mut order: std::collections::VecDeque<i32> = std::collections::VecDeque::from([0]);
    while let Some(r) = order.pop_front() {
        let mut shared: Vec<(i32, Vec<SharedEdge>)> = Vec::new();
        for &c in &rooms[r as usize].cells {
            for s in 0..4 {
                let nb = at(c, s);
                let Some(&o) = room_of.get(&nb) else { continue };
                if o < 0 || o == r || reached.contains(&o) || avoid.contains(&c) || avoid.contains(&nb) {
                    continue;
                }
                match shared.iter_mut().find(|(k, _)| *k == o) {
                    Some((_, l)) => l.push((edge_key(c, nb), c, nb)),
                    None => shared.push((o, vec![(edge_key(c, nb), c, nb)])),
                }
            }
        }
        shared.sort_by_key(|(o, _)| *o);
        for (o, list) in shared {
            let (e, a, b) = list[(rng() * list.len() as f64).floor() as usize];
            match ways.iter_mut().find(|(k, _)| *k == e) {
                Some((_, w)) => *w = Doorway { a, b, from: r, to: o },
                None => ways.push((e, Doorway { a, b, from: r, to: o })),
            }
            reached.insert(o);
            order.push_back(o);
        }
    }
    ways
}

/// A way up from a storey: Daggerfall's stair, its ladder, or a hatch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WayKind {
    Stair,
    Ladder,
    Hatch,
}

/// A way up (the JS's `{ kind, i, j, e }`, `{ kind, i, j, s, top, room }`, `{ kind, i, j, s, t, q }`): the fields a
/// kind has not are nought.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Way {
    pub kind: WayKind,
    pub i: i32,
    pub j: i32,
    /// A stair's foot's way.
    pub e: usize,
    /// A ladder's or a hatch's wall side.
    pub s: usize,
    /// A hatch's other wall side.
    pub t: usize,
    /// A hatch's quarter.
    pub q: [i32; 2],
    /// A ladder's landing cell on the storey over it.
    pub top: Cell,
    /// A ladder's room (its index among the storey's rooms as cut).
    pub room: usize,
}

impl Way {
    fn cell(&self) -> Cell {
        [self.i, self.j]
    }
}

/// fabricArrival: where a climber stands on the storey over a way.
pub fn fabric_arrival(w: &Way) -> Cell {
    match w.kind {
        WayKind::Stair => at([w.i, w.j], (w.e + 2) % 4),
        WayKind::Hatch => [w.i, w.j],
        WayKind::Ladder => w.top,
    }
}

pub(crate) fn pick<T: Copy>(list: &[T], rng: &mut dyn FnMut() -> f64) -> T {
    list[(rng() * list.len() as f64).floor() as usize]
}

/// A room: its cells and its part.
#[derive(Clone, Debug, PartialEq)]
pub struct Room {
    pub cells: Vec<Cell>,
    pub role: &'static str,
}

/// A storey's rooms, their cells' rooms (FOOT and WELL for a stair's), its doorways and its ways.
#[derive(Clone, Debug, PartialEq)]
pub struct Storey {
    pub k: i32,
    pub rooms: Vec<Room>,
    pub room_of: HashMap<Cell, i32>,
    pub doorways: Vec<(Edge, Doorway)>,
    pub up: Option<Way>,
    pub down: Option<Way>,
    /// The street door's (i, j, side), on the ground storey.
    pub exit: Option<[i32; 3]>,
}

impl Storey {
    pub(crate) fn has_doorway(&self, e: Edge) -> bool {
        self.doorways.iter().any(|(k, _)| *k == e)
    }
}

/// The stairwell's own room ids: a stair's foot, its well.
pub const FOOT: i32 = -1;
pub const WELL: i32 = -2;

/// A building's plan.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub key: u32,
    pub pool: String,
    pub kind: &'static str,
    pub set: i32,
    pub cells: Vec<Cell>,
    pub blind: HashSet<[i32; 3]>,
    pub storeys: Vec<Storey>,
    pub want: i32,
}

/// fabricInteriorPlan's spec: the plot's key, the pool, the grid's cells and blind sides, the storeys its walls show.
pub struct PlanSpec<'a> {
    pub key: u32,
    pub pool: &'a str,
    pub cells: &'a [Cell],
    pub blind: &'a [[i32; 3]],
    pub storeys: f64,
}

/// fabricInteriorKind: the kind a pool's building is laid out as.
pub fn fabric_interior_kind(pool: &str) -> &'static str {
    pool_kind(pool).unwrap_or("house")
}

/// fabricInteriorPlan: a building's storeys, rooms, doorways and ways up, from its grid, pool, storeys and key.
pub fn fabric_interior_plan(spec: &PlanSpec) -> Plan {
    let key = spec.key;
    let mut r = crate::makers::paint::rng(hash32(&[SALT, key, 1]));
    let rng: &mut dyn FnMut() -> f64 = &mut r;
    let kind = fabric_interior_kind(spec.pool);
    let set_list = pool_sets(spec.pool).or_else(|| pool_sets(kind)).expect("a pool's sets");
    let set = set_list[(rng() * set_list.len() as f64).floor() as usize];
    let cells = spec.cells;
    let has: HashSet<Cell> = cells.iter().copied().collect();
    let inside = |c: Cell| has.contains(&c);
    let want = (FABRIC_INTERIOR_STOREYS as f64).min(spec.storeys.floor()).max(1.0) as i32;
    let [max_ground, max_up] = room_max(kind);
    let floor_of =
        |off: &[Option<Cell>]| -> Vec<Cell> { cells.iter().copied().filter(|c| !off.contains(&Some(*c))).collect() };
    let mut plan: Vec<Storey> = Vec::new();
    let mut down: Option<Way> = None;
    let mut carry: Option<HashSet<Cell>> = None;
    for k in 0..want {
        let hole = down.filter(|d| d.kind != WayKind::Hatch).map(|d| d.cell());
        let arrive = down.map(|d| fabric_arrival(&d));
        let is_arrival = |c: Cell| arrive == Some(c);
        let usable = |c: Cell| inside(c) && Some(c) != hole && !(k == 0 && c == [0, 0]) && !is_arrival(c);
        let mut up: Option<Way> = None;
        if k + 1 < want {
            let mut stairs: Vec<(Way, i32)> = Vec::new();
            for &c in cells {
                let mut floors_ok: Option<bool> = None;
                for e in 0..4 {
                    let (ee, x) = (at(c, e), at(c, (e + 2) % 4));
                    if !usable(c)
                        || carry.as_ref().is_some_and(|s| s.contains(&c))
                        || !inside(ee)
                        || !inside(x)
                        || Some(ee) == hole
                    {
                        continue;
                    }
                    let ok = *floors_ok
                        .get_or_insert_with(|| joined(&floor_of(&[Some(c), hole])) && joined(&floor_of(&[Some(c)])));
                    if !ok {
                        continue;
                    }
                    let outer = [(e + 1) % 4, (e + 3) % 4].iter().any(|&sd| !inside(at(c, sd)));
                    let street = k == 0 && (c[1] == 0 || ee == [0, 0]);
                    let tier = (if outer { 0 } else { 1 }) + (if street { 2 } else { 0 });
                    let w =
                        Way { kind: WayKind::Stair, i: c[0], j: c[1], e, s: 0, t: 0, q: [0, 0], top: [0, 0], room: 0 };
                    stairs.push((w, tier));
                }
            }
            if !stairs.is_empty() {
                let best = stairs.iter().map(|w| w.1).min().unwrap_or(0);
                let list: Vec<Way> = stairs.iter().filter(|w| w.1 == best).map(|w| w.0).collect();
                up = Some(pick(&list, rng));
            }
        }
        let floor = floor_of(&[hole, up.map(|u| u.cell())]);
        let mut rooms: Vec<Vec<Cell>> = if k == 0 {
            ground_rooms(&floor, kind, max_ground, rng)
        } else if down.is_some_and(|d| d.kind != WayKind::Ladder) {
            let mut cut = Vec::new();
            cut_rooms(&floor, max_up, rng, &mut cut);
            let first = cut.iter().position(|c| c.iter().any(|&q| Some(q) == arrive));
            match first {
                Some(f) => {
                    let mut out = vec![cut[f].clone()];
                    out.extend(cut.iter().enumerate().filter(|(n, _)| *n != f).map(|(_, c)| c.clone()));
                    out
                }
                // The JS reads cut[-1] (undefined) and fails; an empty room stands in.
                None => std::iter::once(Vec::new()).chain(cut).collect(),
            }
        } else {
            let carried = |c: &Cell| carry.as_ref().is_some_and(|s| s.contains(c));
            let kept: Vec<Cell> = floor.iter().copied().filter(carried).collect();
            let rest: Vec<Cell> = floor.iter().copied().filter(|c| !carried(c)).collect();
            let mut out = vec![kept];
            cut_rooms(&rest, max_up, rng, &mut out);
            out
        };
        if up.is_none() && k + 1 < want {
            up = ladder_up(k, &mut rooms, kind, down, hole, &inside, &is_arrival, &floor_of, rng);
        }
        if up.is_none() && k + 1 < want {
            let mut hatches: Vec<Way> = Vec::new();
            for &c in rooms.iter().flatten() {
                for s in 0..4 {
                    for t in [(s + 1) % 4, (s + 3) % 4] {
                        if inside(at(c, s)) || inside(at(c, t)) || (k == 0 && c == [0, 0] && (s == 0 || t == 0)) {
                            continue;
                        }
                        let q = [SIDE[s][0] + SIDE[t][0], SIDE[s][1] + SIDE[t][1]];
                        if down.is_some_and(|d| d.kind == WayKind::Hatch && d.q == q) && is_arrival(c) {
                            continue;
                        }
                        hatches.push(Way {
                            kind: WayKind::Hatch,
                            i: c[0],
                            j: c[1],
                            e: 0,
                            s,
                            t,
                            q,
                            top: [0, 0],
                            room: 0,
                        });
                    }
                }
            }
            if !hatches.is_empty() {
                up = Some(pick(&hatches, rng));
            }
        }
        plan.push(storey_of(k, &rooms, kind, rng, up, down, want == 1));
        let Some(u) = up else { break };
        let held = if u.kind == WayKind::Ladder { Some(rooms[u.room].clone()) } else { None };
        carry = held.map(|held| {
            let d = down.filter(|d| d.kind == WayKind::Ladder);
            let with_hole = d.is_some_and(|d| held.contains(&d.top));
            let mut s: HashSet<Cell> = held.into_iter().collect();
            if let (true, Some(d)) = (with_hole, d) {
                s.insert(d.cell());
            }
            s
        });
        down = up;
    }
    plan[0].exit = Some([0, 0, 0]);
    Plan {
        key,
        pool: spec.pool.to_string(),
        kind,
        set,
        cells: cells.to_vec(),
        blind: spec.blind.iter().copied().collect(),
        storeys: plan,
        want,
    }
}

/// The ladder search: a cell whose hole leaves the floor over it whole, against an outer wall, with a landing beside
/// it; a lone cell's room joins its landing's.
#[allow(clippy::too_many_arguments)]
fn ladder_up(
    k: i32,
    rooms: &mut Vec<Vec<Cell>>,
    kind: &str,
    down: Option<Way>,
    hole: Option<Cell>,
    inside: &dyn Fn(Cell) -> bool,
    is_arrival: &dyn Fn(Cell) -> bool,
    floor_of: &dyn Fn(&[Option<Cell>]) -> Vec<Cell>,
    rng: &mut dyn FnMut() -> f64,
) -> Option<Way> {
    struct Cand {
        i: i32,
        j: i32,
        s: usize,
        tops: Vec<Cell>,
        r: usize,
        tier: i32,
    }
    let room_at = |rooms: &[Vec<Cell>], o: Cell| rooms.iter().position(|room| room.contains(&o));
    let down_ladder = down.filter(|d| d.kind == WayKind::Ladder);
    let hole_room = down_ladder.and_then(|d| room_at(rooms, d.top));
    let counter_cell =
        |room: &[Cell], c: Cell| counter_kind(kind) && c[1] == room.iter().map(|q| q[1]).max().unwrap_or(i32::MIN);
    let mut ladders: Vec<Cand> = Vec::new();
    for (r, room) in rooms.iter().enumerate() {
        let mut over = room.clone();
        if Some(r) == hole_room {
            over.push(down_ladder.map(|d| d.cell()).unwrap_or([0, 0]));
        }
        for &c in room {
            let rest: Vec<Cell> = over.iter().copied().filter(|&o| o != c).collect();
            if !inside(c)
                || (k == 0 && c == [0, 0])
                || (down.is_some_and(|d| d.kind == WayKind::Hatch) && is_arrival(c))
                || !joined(&floor_of(&[Some(c)]))
            {
                continue;
            }
            let beside: Vec<Cell> = (0..4).map(|sd| at(c, sd)).collect();
            let by_hole = hole.is_some_and(|h| beside.contains(&h));
            let tops: Vec<Cell> = if !rest.is_empty() {
                if joined(&rest) {
                    beside.iter().copied().filter(|o| rest.contains(o)).collect()
                } else {
                    Vec::new()
                }
            } else {
                beside
                    .iter()
                    .copied()
                    .filter(|&o| match room_at(rooms, o) {
                        Some(ro) => !(by_hole && Some(ro) == hole_room),
                        None => false,
                    })
                    .collect()
            };
            for sd in 0..4 {
                if !inside(at(c, sd)) && !tops.is_empty() {
                    let tier = (if rest.is_empty() { 2 } else { 0 })
                        + (if k == 0 && r == 0 {
                            if counter_cell(room, c) {
                                2
                            } else {
                                1
                            }
                        } else {
                            0
                        })
                        + (if is_arrival(c) { 4 } else { 0 });
                    ladders.push(Cand { i: c[0], j: c[1], s: sd, tops: tops.clone(), r, tier });
                }
            }
        }
    }
    if ladders.is_empty() {
        return None;
    }
    let best = ladders.iter().map(|w| w.tier).min().unwrap_or(0);
    let list: Vec<&Cand> = ladders.iter().filter(|w| w.tier == best).collect();
    let w = list[(rng() * list.len() as f64).floor() as usize];
    let (i, j, s, r) = (w.i, w.j, w.s, w.r);
    let beside: Vec<Cell> =
        w.tops.iter().copied().filter(|o| (o[0] - i) * SIDE[s][0] + (o[1] - j) * SIDE[s][1] == 0).collect();
    let top = pick(if beside.is_empty() { &w.tops } else { &beside }, rng);
    let mut room = r;
    if rooms[r].len() == 1 && Some(r) != hole_room {
        let t = room_at(rooms, top).expect("a landing's room");
        let mut joined_room = rooms[t].clone();
        joined_room.extend(rooms[r].iter().copied());
        joined_room.sort_by(by_row);
        rooms[t] = joined_room;
        rooms.remove(r);
        room = if t > r { t - 1 } else { t };
    }
    Some(Way { kind: WayKind::Ladder, i, j, e: 0, s, t: 0, q: [0, 0], top, room })
}

/// groundRooms: the front room on the street, a side room now and then, the rest cut into rooms.
fn ground_rooms(floor: &[Cell], kind: &str, max: usize, rng: &mut dyn FnMut() -> f64) -> Vec<Vec<Cell>> {
    let rows = max_of(floor.iter().map(|c| c[1])) + 1;
    let tiny = floor.len() <= 3;
    let jitter = if rng() < 0.5 {
        0
    } else if rng() < 0.5 {
        -1
    } else {
        1
    };
    let mut f = if tiny {
        rows
    } else {
        1.max((rows - i32::from(rows > 1)).min(round(rows as f64 * front_share(kind)) as i32 + jitter))
    };
    if counter_kind(kind) {
        let cols: HashSet<i32> = floor.iter().filter(|c| c[1] < f).map(|c| c[0]).collect();
        if cols.len() == 1 {
            f = rows;
        }
    }
    let zone = pieces(&floor.iter().copied().filter(|c| c[1] < f).collect::<Vec<_>>())
        .into_iter()
        .find(|p| p.contains(&[0, 0]))
        .unwrap_or_else(|| vec![[0, 0]]);
    let zone_set: HashSet<Cell> = zone.iter().copied().collect();
    let mut front = front_of(&zone, front_max(kind), rng);
    let in_front: HashSet<Cell> = front.iter().copied().collect();
    let mut side: Vec<Cell> = zone.iter().copied().filter(|c| !in_front.contains(c)).collect();
    let mut cols: Vec<i32> = Vec::new();
    for c in &front {
        if !cols.contains(&c[0]) {
            cols.push(c[0]);
        }
    }
    cols.sort();
    if !tiny && cols.len() >= 4 && rng() < 0.4 {
        let end = if rng() < 0.5 { cols[0] } else { cols[cols.len() - 1] };
        let kept: Vec<Cell> = front.iter().copied().filter(|c| c[0] != end).collect();
        if end != 0 && joined(&kept) {
            side.extend(front.iter().copied().filter(|c| c[0] == end));
            front = kept;
        }
    }
    let mut out = vec![front];
    cut_rooms(&side, max, rng, &mut out);
    let rest: Vec<Cell> = floor.iter().copied().filter(|c| !zone_set.contains(c)).collect();
    cut_rooms(&rest, max, rng, &mut out);
    out
}

/// frontOf: the front room of a front zone too big for one, the zone's rectangle about the door's cell.
fn front_of(zone: &[Cell], max: usize, rng: &mut dyn FnMut() -> f64) -> Vec<Cell> {
    if zone.len() <= max {
        return zone.to_vec();
    }
    let rows = max_of(zone.iter().map(|c| c[1])) + 1;
    let (lo, hi) = (min_of(zone.iter().map(|c| c[0])), max_of(zone.iter().map(|c| c[0])));
    let (mut best, mut best_score): (Option<Vec<Cell>>, f64) = (None, -1.0);
    for a in lo..=0 {
        for b in 0..=hi {
            for h in 1..=rows {
                let part: Vec<Cell> = zone.iter().copied().filter(|&[i, j]| i >= a && i <= b && j < h).collect();
                if part.len() > max || !part.contains(&[0, 0]) || !joined(&part) {
                    continue;
                }
                let score = (part.len() * 4) as f64 + (if b - a + 1 >= h { 2.0 } else { 0.0 }) + rng();
                if score > best_score {
                    best_score = score;
                    best = Some(part);
                }
            }
        }
    }
    best.unwrap_or_else(|| vec![[0, 0]])
}

/// storeyOf: a storey's rooms and their parts, its special cells and its doorways.
fn storey_of(
    k: i32,
    room_cells: &[Vec<Cell>],
    kind: &'static str,
    rng: &mut dyn FnMut() -> f64,
    up: Option<Way>,
    down: Option<Way>,
    single: bool,
) -> Storey {
    let roles: &[&str] = if kind == "house" && single { &HOME_ONE_STOREY } else { roles(kind, k >= 1) };
    let alone = room_cells.iter().filter(|c| !c.is_empty()).count() == 1;
    let role_of = |n: usize| if n == 0 || roles.len() == 1 { roles[0] } else { roles[1 + (n - 1) % (roles.len() - 1)] };
    let rooms: Vec<Room> = room_cells
        .iter()
        .filter(|c| !c.is_empty())
        .enumerate()
        .map(|(n, cells)| Room {
            cells: cells.clone(),
            role: if alone && kind == "house" && k == 0 { "cottage" } else { role_of(n) },
        })
        .collect();
    let mut room_of: HashMap<Cell, i32> = HashMap::new();
    for (n, r) in rooms.iter().enumerate() {
        for &c in &r.cells {
            room_of.insert(c, n as i32);
        }
    }
    let mut avoid = HashSet::new();
    if let Some(d) = down.filter(|d| d.kind == WayKind::Ladder) {
        match room_of.get(&d.top).copied() {
            Some(v) => room_of.insert(d.cell(), v),
            None => room_of.remove(&d.cell()),
        };
        avoid.insert(d.cell());
    }
    if let Some(d) = down.filter(|d| d.kind == WayKind::Stair) {
        room_of.insert(d.cell(), WELL);
    }
    if let Some(u) = up.filter(|u| u.kind == WayKind::Stair) {
        room_of.insert(u.cell(), FOOT);
    }
    let doorways = doorways_of(&rooms, &room_of, rng, &avoid);
    Storey { k, rooms, room_of, doorways, up, down, exit: None }
}

// ---------------------------------------------------------------- the storey's cells, as the record reads them

pub(crate) fn is_stair(st: &Storey, c: Cell) -> bool {
    st.up.is_some_and(|u| u.kind == WayKind::Stair && u.cell() == c)
        || st.down.is_some_and(|d| d.kind == WayKind::Stair && d.cell() == c)
}
pub(crate) fn open_edges(st: &Storey) -> Vec<(Cell, Cell)> {
    let mut out = Vec::new();
    if let Some(u) = st.up.filter(|u| u.kind == WayKind::Stair) {
        out.push((u.cell(), at(u.cell(), u.e)));
    }
    if let Some(d) = st.down.filter(|d| d.kind == WayKind::Stair) {
        out.push((d.cell(), fabric_arrival(&d)));
    }
    out
}
pub(crate) fn is_open(st: &Storey, a: Cell, b: Cell) -> bool {
    open_edges(st).iter().any(|&(p, q)| (p == a && q == b) || (p == b && q == a))
}
pub(crate) fn hole_of(st: &Storey) -> Option<Cell> {
    st.down.filter(|d| d.kind == WayKind::Ladder).map(|d| d.cell())
}
pub(crate) fn hatch_of(st: &Storey) -> Option<Way> {
    st.down.filter(|d| d.kind == WayKind::Hatch)
}
pub(crate) fn ladder_of(st: &Storey) -> Option<Way> {
    st.up.filter(|u| u.kind == WayKind::Ladder || u.kind == WayKind::Hatch)
}
pub(crate) const QUARTERS: [[i32; 2]; 4] = [[-1, -1], [1, -1], [-1, 1], [1, 1]];
pub(crate) fn quarters_but(q: [i32; 2]) -> impl Iterator<Item = [i32; 2]> {
    QUARTERS.into_iter().filter(move |&a| a != q)
}
/// hatchLanding: where a climber up a hatch lands (its middle's way from the cell's middle).
pub(crate) fn hatch_landing(st: &Storey) -> [i32; 2] {
    let h = hatch_of(st).expect("a hatch from below");
    let up = st.up.filter(|u| u.kind == WayKind::Hatch && u.i == h.i && u.j == h.j).map(|u| u.q);
    [[-h.q[0], -h.q[1]], [-h.q[0], h.q[1]], [h.q[0], -h.q[1]]]
        .into_iter()
        .find(|&a| up.is_none_or(|u| a != u))
        .expect("a landing quarter")
}

/// What a cell's side is on a storey.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SideKind {
    Exit,
    Doorway,
    Window,
    Wall,
}

/// fabricSideOf: what a cell's side is on a storey, or None where it opens on its own room or a stair.
pub fn fabric_side_of(plan: &Plan, st: &Storey, i: i32, j: i32, s: usize) -> Option<SideKind> {
    let (here, nb) = ([i, j], at([i, j], s));
    if is_stair(st, here) || is_open(st, here, nb) {
        return None;
    }
    let (r, o) = (st.room_of.get(&here), st.room_of.get(&nb));
    if o == r {
        return None;
    }
    if st.exit == Some([i, j, s as i32]) {
        return Some(SideKind::Exit);
    }
    if ladder_of(st).is_some_and(|l| l.i == i && l.j == j && l.s == s) {
        return Some(SideKind::Wall);
    }
    if o.is_none() {
        let h = hash32(&[SALT, plan.key, st.k as u32, (i + 64) as u32, (j + 64) as u32, s as u32]);
        return Some(if plan.blind.contains(&[i, j, s as i32]) || h.is_multiple_of(4) {
            SideKind::Wall
        } else {
            SideKind::Window
        });
    }
    Some(if st.has_doorway(edge_key(here, nb)) { SideKind::Doorway } else { SideKind::Wall })
}
