//! A town's gates given roads (`src/world/road/gateRoads.js`): from each gate through the wall, the cheapest way over
//! the pixel's tiles out to the nearest painted road (round every house, never over water or the wall) and in to the
//! town's own paving; the painter's arms on the town's ground outside the wall taken up and the stubs inside joined to
//! the gates' ways. Tile maps are the pixel's 128 x 128 raw bytes, `tile_data` its 129 x 129 corner kinds.

use crate::roadedge::ROAD_RECORDS;
use crate::roads::TRACK_TILES;
use crate::surface::hypot;
use crate::tiles::convert_tile;
use crate::water::water_mask_table;
use std::collections::HashSet;

/// The gate road's dials: how far through the wall a gate reaches, the way's cost cap, a flat's and a paving's cost a
/// tile, and a turn's.
pub const GATE_THROUGH: f64 = 1.5;
pub const GATE_REACH: f64 = 40.0;
pub const GATE_FLAT: f64 = 6.0;
pub const GATE_PAVED: f64 = 0.25;
pub const GATE_TURN: f64 = 0.4;
/// A gate road's blocks: a house's or the wall's tile, never crossed; a model's or a flat's.
pub const BLOCK_HARD: u8 = 1;
pub const BLOCK_SOFT: u8 = 2;
/// src/world/road/roadPainter.js TILE.road.
const ROAD_TILE: u8 = 46;
const NO_CHANGE: u8 = 99;

const D: i32 = 128;
const TD: usize = 129;
const STEPS: [(i32, i32); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];

/// A gate: its opening's middle in the pixel's tiles (x east, y north), its outward normal and its half width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gate {
    pub x: f64,
    pub y: f64,
    pub ox: f64,
    pub oy: f64,
    pub half: Option<f64>,
}

/// A town as the gate roads read it: its gates, each tile's block, the wall's inside and the yard's own walls.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GateTown {
    pub gates: Vec<Gate>,
    pub blocked: Vec<u8>,
    pub inside: Option<Vec<u8>>,
    pub yard: Option<Box<GateTown>>,
}

fn wet(tilemap: &[u8], tile_data: &[u8], i: usize) -> bool {
    let r = tilemap[i];
    if r != 0 {
        static LAW: std::sync::OnceLock<[u8; 256]> = std::sync::OnceLock::new();
        return r == 0xff || LAW.get_or_init(|| water_mask_table(false))[convert_tile(r) as usize] != 0;
    }
    let (x, y) = (i % D as usize, i / D as usize);
    let c = x + y * TD;
    tile_data[c] == 0 || tile_data[c + 1] == 0 || tile_data[c + TD] == 0 || tile_data[c + TD + 1] == 0
}

/// The JS's own binary heap, so ties pop in the same order.
#[derive(Default)]
struct Heap(Vec<(f64, usize)>);
impl Heap {
    fn push(&mut self, c: f64, s: usize) {
        let a = &mut self.0;
        a.push((c, s));
        let mut i = a.len() - 1;
        while i > 0 {
            let p = (i - 1) >> 1;
            if a[p].0 <= a[i].0 {
                break;
            }
            a.swap(p, i);
            i = p;
        }
    }
    fn pop(&mut self) -> Option<(f64, usize)> {
        let a = &mut self.0;
        let last = a.pop()?;
        if a.is_empty() {
            return Some(last);
        }
        let top = std::mem::replace(&mut a[0], last);
        let mut i = 0;
        loop {
            let (l, r) = (2 * i + 1, 2 * i + 2);
            let mut m = i;
            if l < a.len() && a[l].0 < a[m].0 {
                m = l;
            }
            if r < a.len() && a[r].0 < a[m].0 {
                m = r;
            }
            if m == i {
                break;
            }
            a.swap(m, i);
            i = m;
        }
        Some(top)
    }
}

/// gateWay: the cheapest way from tile `from` to the first tile `goal` takes, each step `open`'s cost (infinite: never),
/// a diagonal never cutting a corner past a closed tile, a turn costing GATE_TURN, the whole at most GATE_REACH.
pub fn gate_way(from: usize, open: impl Fn(usize) -> f64, goal: impl Fn(usize) -> bool) -> Option<Vec<usize>> {
    let n = (D * D) as usize * 9;
    let (mut best, mut back) = (vec![f64::INFINITY; n], vec![-1i64; n]);
    let mut q = Heap::default();
    let start = from * 9 + 8;
    best[start] = 0.0;
    q.push(0.0, start);
    while let Some((c, s)) = q.pop() {
        if c > best[s] {
            continue;
        }
        let (i, dir) = (s / 9, s % 9);
        if i != from && goal(i) {
            let mut out = Vec::new();
            let mut k = s as i64;
            while k >= 0 {
                out.push(k as usize / 9);
                k = back[k as usize];
            }
            out.reverse();
            return Some(out);
        }
        let (x, y) = ((i % D as usize) as i32, (i / D as usize) as i32);
        for (d, &(dx, dy)) in STEPS.iter().enumerate() {
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || ny < 0 || nx >= D || ny >= D {
                continue;
            }
            let j = (nx + ny * D) as usize;
            let w = open(j);
            if !passable(w) {
                continue;
            }
            // no corner cut past a house
            if d >= 4 && !(passable(open((nx + y * D) as usize)) && passable(open((x + ny * D) as usize))) {
                continue;
            }
            let step = if d >= 4 { std::f64::consts::SQRT_2 } else { 1.0 };
            let nc = c + step * w + if dir != 8 && dir != d { GATE_TURN } else { 0.0 };
            if nc > GATE_REACH || nc >= best[j * 9 + d] {
                continue;
            }
            best[j * 9 + d] = nc;
            back[j * 9 + d] = s as i64;
            q.push(nc, j * 9 + d);
        }
    }
    None
}

/// A finite cost (NaN is not).
fn passable(w: f64) -> bool {
    w < f64::INFINITY
}

fn is_road_record(t: u8) -> bool {
    ROAD_RECORDS.contains(&(t & 0x3f)) && t != 0xff
}

/// layGateRoads: lay each gate's road in `tilemap` and `paths` (in place); with the town's `inside` and its `ground`,
/// the painter's arms are taken up and their stubs joined first. Answers the gates given a road.
pub fn lay_gate_roads(
    tilemap: &mut [u8],
    paths: &mut [u8],
    tile_data: &[u8],
    town: &GateTown,
    ground: Option<&[u8]>,
) -> u32 {
    let blocked = &town.blocked;
    let tile_at = |x: f64, y: f64| -> Option<usize> {
        (x >= 0.0 && y >= 0.0 && x < D as f64 && y < D as f64).then(|| (x.floor() + y.floor() * D as f64) as usize)
    };
    let cut = match (&town.inside, ground) {
        (Some(inside), Some(ground)) => Some(take_up_arms(tilemap, paths, inside, ground)),
        _ => None,
    };
    // every tile a gate's road lays or keeps, the arms' joins' goal
    let mut ways: Vec<usize> = Vec::new();
    let mut laid = 0;
    for g in &town.gates {
        let len = hypot(&[g.ox, g.oy]);
        let len = if len == 0.0 || len.is_nan() { 1.0 } else { len };
        let (ox, oy, h) = (g.ox / len, g.oy / len, g.half.unwrap_or(0.0) / 2.0);
        let mut passage: Vec<usize> = Vec::new();
        let mut through = |sg: f64, tilemap: &[u8]| -> Option<usize> {
            let (mut from, mut at) = (None, f64::INFINITY);
            for j in [0.0, -h, h] {
                let mut run: Vec<usize> = Vec::new();
                let mut t = 0.0;
                while t <= GATE_THROUGH + 2.0 {
                    let Some(i) = tile_at(g.x + sg * ox * t - oy * j, g.y + sg * oy * t + ox * j) else { break };
                    if wet(tilemap, tile_data, i) {
                        break;
                    }
                    if t >= GATE_THROUGH && blocked[i] != BLOCK_HARD {
                        for &k in &run {
                            if k != i && !passage.contains(&k) {
                                passage.push(k);
                            }
                        }
                        if t < at {
                            from = Some(i);
                            at = t;
                        }
                        break;
                    }
                    if run.last() != Some(&i) {
                        run.push(i);
                    }
                    t += 0.25;
                }
            }
            from
        };
        let outer = through(1.0, tilemap);
        let inner = through(-1.0, tilemap);
        let Some(outer) = outer else { continue };
        let pass: HashSet<usize> = passage.iter().copied().collect();
        let tm: &[u8] = tilemap;
        let away = |i: usize| {
            if pass.contains(&i) || blocked[i] == BLOCK_HARD || wet(tm, tile_data, i) {
                f64::INFINITY
            } else if is_road_record(tm[i]) {
                GATE_PAVED
            } else if blocked[i] == BLOCK_SOFT {
                GATE_FLAT
            } else {
                1.0
            }
        };
        let pths: &[u8] = paths;
        let Some(out) = gate_way(outer, away, |i| pths[i] != 0 && !pass.contains(&i) && !wet(tm, tile_data, i)) else {
            continue;
        };
        let into = inner.and_then(|inner| gate_way(inner, away, |i| is_road_record(tm[i]) && pths[i] == 0));
        let mut beside = Vec::new();
        for k in 1..out.len().saturating_sub(1) {
            if is_road_record(tm[out[k]]) {
                continue;
            }
            let (ax, ay) = ((out[k - 1] % 128) as f64, (out[k - 1] / 128) as f64);
            let (bx, by) = ((out[k] % 128) as f64, (out[k] / 128) as f64);
            if let Some(j) = tile_at(bx + (by - ay), by - (bx - ax)) {
                if away(j) == 1.0 && !is_road_record(tm[j]) {
                    beside.push(j);
                }
            }
        }
        let mut lay: Vec<usize> = passage.clone();
        lay.extend(&out[..out.len() - 1]);
        lay.extend(&beside);
        if let Some(into) = &into {
            lay.extend(&into[..into.len() - 1]);
        }
        for i in lay {
            ways.push(i);
            // a road there already, the town's own paving or the painter's, is kept as it lies
            if is_road_record(tilemap[i]) {
                continue;
            }
            tilemap[i] = ROAD_TILE;
            paths[i] = 1;
        }
        laid += 1;
    }
    if let Some(cut) = cut {
        join_arms(tilemap, paths, tile_data, town, &cut, &ways);
    }
    laid
}

/// yardRoads: the paths as the yard's own walls' gates would lay them, on copies; None with no yard.
pub fn yard_roads(tilemap: &[u8], paths: Option<&[u8]>, tile_data: &[u8], town: &GateTown) -> Option<Vec<u8>> {
    let (yard, paths) = (town.yard.as_ref()?, paths?);
    let mut was = paths.to_vec();
    lay_gate_roads(&mut tilemap.to_vec(), &mut was, tile_data, yard, None);
    Some(was)
}

fn is_arm_tile(tilemap: &[u8], i: usize) -> bool {
    let t = tilemap[i];
    if t == 0xff {
        return false;
    }
    let r = t & 0x3f;
    t == 0
        || ROAD_RECORDS.contains(&r)
        || TRACK_TILES.iter().flatten().flatten().any(|&x| x > 0 && x != NO_CHANGE && x == r)
}

/// takeUpArms: every painter's tile on the town's `ground` outside the wall's inside taken up, with every one inside
/// joined to those by painter's tiles. Answers the tiles cut.
pub fn take_up_arms(tilemap: &mut [u8], paths: &mut [u8], inside: &[u8], ground: &[u8]) -> Vec<u8> {
    let n = (D * D) as usize;
    let mut cut = vec![0u8; n];
    let mut stack = Vec::new();
    for i in 0..n {
        if paths[i] != 0 && ground[i] != 0 && inside[i] == 0 && is_arm_tile(tilemap, i) {
            cut[i] = 1;
            stack.push(i);
        }
    }
    while let Some(i) = stack.pop() {
        let (x, y) = ((i % 128) as i32, (i / 128) as i32);
        for (dx, dy) in STEPS {
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || ny < 0 || nx >= D || ny >= D {
                continue;
            }
            let j = (nx + ny * D) as usize;
            if cut[j] == 0 && paths[j] != 0 && ground[j] != 0 && inside[j] != 0 && is_arm_tile(tilemap, j) {
                cut[j] = 1;
                stack.push(j);
            }
        }
    }
    for i in 0..n {
        if cut[i] != 0 {
            tilemap[i] = 0;
            paths[i] = 0;
        }
    }
    cut
}

/// joinArms: every path tile beside a cut one that no gate's way reaches gets the cheapest way to one.
fn join_arms(tilemap: &mut [u8], paths: &mut [u8], tile_data: &[u8], town: &GateTown, cut: &[u8], ways: &[usize]) {
    let n = (D * D) as usize;
    let road = |tm: &[u8], p: &[u8], i: usize| p[i] != 0 || is_road_record(tm[i]);
    let mut joined = vec![0u8; n];
    let reach = |joined: &mut [u8], tm: &[u8], p: &[u8], from: &[usize]| {
        let mut stack = Vec::new();
        for &i in from {
            if joined[i] == 0 {
                joined[i] = 1;
                stack.push(i);
            }
        }
        while let Some(i) = stack.pop() {
            let (x, y) = ((i % 128) as i32, (i / 128) as i32);
            for (dx, dy) in STEPS {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= D || ny >= D {
                    continue;
                }
                let j = (nx + ny * D) as usize;
                if joined[j] == 0 && road(tm, p, j) {
                    joined[j] = 1;
                    stack.push(j);
                }
            }
        }
    };
    reach(&mut joined, tilemap, paths, ways);
    let goal: HashSet<usize> = ways.iter().copied().collect();
    for i in 0..n {
        if paths[i] == 0 || joined[i] != 0 || cut[i] != 0 {
            continue;
        }
        let (x, y) = ((i % 128) as i32, (i / 128) as i32);
        let beside_cut = STEPS.iter().any(|&(dx, dy)| {
            let (nx, ny) = (x + dx, y + dy);
            nx >= 0 && ny >= 0 && nx < D && ny < D && cut[(nx + ny * D) as usize] != 0
        });
        if !beside_cut {
            continue;
        }
        let tm: &[u8] = tilemap;
        let away = |j: usize| {
            if town.blocked[j] == BLOCK_HARD || wet(tm, tile_data, j) {
                f64::INFINITY
            } else if town.blocked[j] == BLOCK_SOFT {
                GATE_FLAT
            } else {
                1.0
            }
        };
        let Some(way) = gate_way(i, away, |j| goal.contains(&j)) else { continue };
        for &j in &way {
            if !road(tilemap, paths, j) {
                tilemap[j] = ROAD_TILE;
                paths[j] = 1;
            }
        }
        reach(&mut joined, tilemap, paths, &way);
    }
}
