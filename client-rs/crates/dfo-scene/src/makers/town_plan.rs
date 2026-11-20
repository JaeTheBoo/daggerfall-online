//! The urban fabric's planner (src/world/urban/townFabric.js `fabricGrid` and `planSteps`): a town's ground read cell by
//! cell off its blocks' town maps, then its plan - its main streets walked from its middle to its ends with their
//! carriageways and pavements, its side streets and alleys, its yards fenced with their gates, its dead ends walled, its
//! walkers kept able to reach every piece of open ground, its woodpiles, and the street laid under its props. The model
//! ([`super::town_fabric`]) reads the plan.
//!
//! The JS's typed arrays are kept where a value is stored and read back: a chamfer field and a maximum are Float32Array
//! (held to f32 here), a walk's cost a Float64Array.
// The JS walks its grids by cell index, reading several of them at once: kept so, line for line.
#![allow(clippy::needless_range_loop)]

use super::town_fabric::{edge_runs, kind as K, Edge, FabricPlan, Prop, NAV_CELL};
use dfo_js::jsmath::hypot;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashMap, HashSet};

/// FABRIC_CELLS: a block's cells a side (its town map's).
pub const FABRIC_CELLS: i64 = 64;
/// src/world/urban/townFabric.js FABRIC: the plan's measures, in cells.
pub mod fabric {
    pub const MAIN_WANT: f64 = 2.5;
    pub const MAIN_COST: f64 = 4.0;
    pub const OFF_ROAD: f64 = 2.0;
    pub const CARRIAGE: f64 = 2.5;
    pub const KERB: i64 = 1;
    pub const PAVE: f64 = 1.0;
    pub const PAVE_LEAST: i64 = 4;
    pub const SIDE: f64 = 2.0;
    pub const REACH: i64 = 2;
    pub const YARD: [usize; 2] = [12, 1400];
    pub const YARD_TOUCH: usize = 6;
    pub const GATE: usize = 2;
    pub const DEAD_LEAST: usize = 4;
    pub const DEAD_EVERY: u32 = 2;
    pub const DEAD_DRESS: i64 = 2;
    pub const DEAD_MOUTH: usize = 4;
    pub const PILE_YARD: usize = 40;
    pub const PILE_CLEAR: f64 = 2.0;
    pub const PILE_GATE: i64 = 3;
}
/// src/world/city/cityNavigation.js WATER_RECORDS_ENHANCED: the ground records that are water.
pub const WATER_RECORDS: [u8; 19] = [0, 5, 6, 7, 8, 20, 21, 22, 23, 30, 31, 32, 33, 34, 35, 36, 48, 49, 50];
/// src/ui/town/townQuarters.js SHOWALL_SET: the town map's furniture bytes.
pub const FURNITURE: [u8; 5] = [25, 117, 224, 250, 251];
/// src/world/road/roadEdge.js ROAD_RECORDS: Daggerfall's road tiles.
pub const ROAD_RECORDS: [u8; 3] = [46, 47, 55];
/// FOOT_FACED.flags: the misc models whose face is at the flags' height (no flags round them).
pub const FOOT_FACED_FLAGS: [u32; 13] =
    [41214, 43011, 43012, 43013, 43014, 43019, 43020, 43021, 43022, 43300, 43301, 43303, 43306];
/// The four steps on the grid: 0 east, 1 west, 2 north, 3 south.
const STEPS: [[i64; 2]; 4] = [[1, 0], [-1, 0], [0, 1], [0, -1]];

/// isPortCell: a port block's name - a cell no fabric is laid on.
pub fn is_port_cell(name: &str) -> bool {
    let u = name.to_ascii_uppercase();
    u.len() >= 4 && u.starts_with("TES") && matches!(u.as_bytes()[3], b'A' | b'G' | b'L' | b'W')
}

/// A misc model's or a flat's place on its block (the block's metres, x east, z north), a model's id and its foot
/// plate's rectangle `[x0, z0, x1, z1]` where it has one.
#[derive(Clone, Debug, PartialEq)]
pub struct FabricRecord {
    pub x: f64,
    pub z: f64,
    pub id: Option<u32>,
    pub plate: Option<[f64; 4]>,
}

/// A block as the fabric reads it (fabricBlockOf's): its town map (64 x 64, rows from the north), its ground tiles'
/// records (`ground[tx * 16 + ty]`, ty from the north: GroundTiles[x][y]) and its misc models' and flats' places.
#[derive(Clone, Debug, PartialEq)]
pub struct FabricBlock {
    pub automap: Vec<u8>,
    pub ground: Vec<u8>,
    pub records: Vec<FabricRecord>,
}

/// fabricGrid's answer: the town's ground cell by cell (row-major from the south-west, x east, z north).
#[derive(Clone, Debug, PartialEq)]
pub struct FabricGrid {
    pub w: i64,
    pub h: i64,
    pub ww: i64,
    pub hh: i64,
    pub town: Vec<u8>,
    pub built: Vec<u8>,
    pub house: Vec<u8>,
    pub prop: Vec<u8>,
    pub flagless: Vec<u8>,
    pub grass: Vec<u8>,
    pub road: Vec<u8>,
}

/// A cell test of the grid's cells (x east, z north).
pub type CellTest<'a> = Option<&'a dyn Fn(i64, i64) -> bool>;

/// fabricGrid: `w` x `h` blocks, `block_at(bx, by)` each block's (none for a left-out cell, a wall's carrier, a
/// capital's own); `on_ground` whether a cell stands on the town's ground, `on_road` whether the terrain painted a road
/// over it (none: every cell of its blocks the town's, its ground its blocks').
pub fn fabric_grid<'b>(
    w: i64,
    h: i64,
    block_at: impl Fn(i64, i64) -> Option<&'b FabricBlock>,
    on_ground: CellTest,
    on_road: CellTest,
) -> FabricGrid {
    let c = FABRIC_CELLS;
    let (ww, hh) = (w * c, h * c);
    let n = (ww * hh) as usize;
    let z = || vec![0u8; n];
    let mut g =
        FabricGrid { w, h, ww, hh, town: z(), built: z(), house: z(), prop: z(), flagless: z(), grass: z(), road: z() };
    let mut bare = z();
    for by in 0..h {
        for bx in 0..w {
            let Some(b) = block_at(bx, by) else { continue };
            for ay in 0..c {
                for ax in 0..c {
                    let i = ((by * c + (c - 1 - ay)) * ww + bx * c + ax) as usize;
                    let (cx, cz) = (i as i64 % ww, i as i64 / ww);
                    g.town[i] = u8::from(on_ground.is_none_or(|f| f(cx, cz)));
                    let a = b.automap.get((ay * c + ax) as usize).copied().unwrap_or(0);
                    let rec = b.ground.get(((ax >> 2) * 16 + (ay >> 2)) as usize).copied().unwrap_or(1) & 0x3f;
                    let water = WATER_RECORDS.contains(&rec);
                    if a != 0 {
                        g.built[i] = 1;
                        if (1..=23).contains(&a) {
                            g.house[i] = 1;
                        } else if FURNITURE.contains(&a) && !water {
                            g.prop[i] = 1;
                        }
                        continue;
                    }
                    if water {
                        g.built[i] = 1;
                    } else if on_road.is_some_and(|f| f(cx, cz)) {
                        g.road[i] = 1;
                    } else if rec == 2 {
                        g.grass[i] = 1;
                    } else if ROAD_RECORDS.contains(&rec) {
                        g.road[i] = 1;
                    }
                }
            }
            for r in &b.records {
                let (ci, cj) = ((r.x / NAV_CELL).floor() as i64, (r.z / NAV_CELL).floor() as i64);
                for dj in -1..=1 {
                    for di in -1..=1 {
                        let (x, zz) = (ci + di, cj + dj);
                        if x < 0 || zz < 0 || x >= c || zz >= c {
                            continue;
                        }
                        let i = ((by * c + zz) * ww + bx * c + x) as usize;
                        if g.built[i] == 0 {
                            g.prop[i] = 1;
                        }
                        g.built[i] = 1;
                        if r.id.is_some_and(|id| FOOT_FACED_FLAGS.contains(&id)) {
                            g.flagless[i] = 1;
                        }
                    }
                }
                let Some(p) = r.plate else { continue };
                let cell = |v: f64| (v / NAV_CELL).floor() as i64;
                for zz in 0.max(cell(p[1]))..=(c - 1).min(cell(p[3])) {
                    for x in 0.max(cell(p[0]))..=(c - 1).min(cell(p[2])) {
                        bare[((by * c + zz) * ww + bx * c + x) as usize] = 1;
                    }
                }
            }
        }
    }
    for (p, b) in g.prop.iter_mut().zip(&bare) {
        if *b != 0 {
            *p = 0;
        }
    }
    g
}

/// chamferField: a 3-4 chamfer distance to the nearest marked cell, in cells (f32 as the JS stores it; Infinity where
/// none is marked).
pub fn chamfer_field(from: &[u8], w: i64, h: i64) -> Vec<f32> {
    let mut d: Vec<f32> = from.iter().map(|&v| if v != 0 { 0.0 } else { f32::INFINITY }).collect();
    let relax = |d: &mut Vec<f32>, i: usize, j: usize, c: f32| {
        // the JS adds in f64 and compares with the stored f32
        let v = d[j] as f64 + c as f64;
        if v < d[i] as f64 {
            d[i] = v as f32;
        }
    };
    let (wu, hu) = (w as usize, h as usize);
    for y in 0..hu {
        for x in 0..wu {
            let i = y * wu + x;
            if x > 0 {
                relax(&mut d, i, i - 1, 3.0);
            }
            if y > 0 {
                relax(&mut d, i, i - wu, 3.0);
                if x > 0 {
                    relax(&mut d, i, i - wu - 1, 4.0);
                }
                if x < wu - 1 {
                    relax(&mut d, i, i - wu + 1, 4.0);
                }
            }
        }
    }
    for y in (0..hu).rev() {
        for x in (0..wu).rev() {
            let i = y * wu + x;
            if x < wu - 1 {
                relax(&mut d, i, i + 1, 3.0);
            }
            if y < hu - 1 {
                relax(&mut d, i, i + wu, 3.0);
                if x < wu - 1 {
                    relax(&mut d, i, i + wu + 1, 4.0);
                }
                if x > 0 {
                    relax(&mut d, i, i + wu - 1, 4.0);
                }
            }
        }
    }
    for v in &mut d {
        *v = (*v as f64 / 3.0) as f32;
    }
    d
}

/// maxNear: the most of `v` within `r` cells of each cell (a square), as f32.
pub fn max_near(v: &[f32], w: i64, h: i64, r: i64) -> Vec<f32> {
    let (wu, hu) = (w as usize, h as usize);
    let mut a = vec![0f32; wu * hu];
    let mut out = vec![0f32; wu * hu];
    for z in 0..h {
        for x in 0..w {
            let mut m = f32::NEG_INFINITY;
            for k in 0.max(x - r)..=(w - 1).min(x + r) {
                m = m.max(v[(z * w + k) as usize]);
            }
            a[(z * w + x) as usize] = m;
        }
    }
    for z in 0..h {
        for x in 0..w {
            let mut m = f32::NEG_INFINITY;
            for k in 0.max(z - r)..=(h - 1).min(z + r) {
                m = m.max(a[(k * w + x) as usize]);
            }
            out[(z * w + x) as usize] = m;
        }
    }
    out
}
fn max_near_u8(v: &[u8], w: i64, h: i64, r: i64) -> Vec<f32> {
    max_near(&v.iter().map(|&x| x as f32).collect::<Vec<_>>(), w, h, r)
}

/// A cost the heap orders (finite, so a total order).
#[derive(Clone, Copy, PartialEq)]
struct Cost(f64);
impl Eq for Cost {}
impl Ord for Cost {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        self.0.total_cmp(&o.0)
    }
}
impl PartialOrd for Cost {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}

/// walkFrom: Dijkstra over the open cells, four ways, a tie to the lower cell; each cell's cost and where from.
fn walk_from(g: &FabricGrid, open: &[u8], clear: &[f32], start: usize) -> (Vec<f64>, Vec<i64>) {
    let n = (g.ww * g.hh) as usize;
    let mut cost = vec![f64::INFINITY; n];
    let mut from = vec![-1i64; n];
    let mut q = BinaryHeap::new();
    cost[start] = 0.0;
    q.push(Reverse((Cost(0.0), start)));
    while let Some(Reverse((Cost(c), i))) = q.pop() {
        if c > cost[i] {
            continue;
        }
        let (x, y) = (i as i64 % g.ww, i as i64 / g.ww);
        for [dx, dy] in STEPS {
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || ny < 0 || nx >= g.ww || ny >= g.hh {
                continue;
            }
            let j = (ny * g.ww + nx) as usize;
            if open[j] == 0 {
                continue;
            }
            let nc = c
                + 1.0
                + if g.road[j] != 0 { 0.0 } else { fabric::OFF_ROAD }
                + fabric::MAIN_COST * (fabric::MAIN_WANT - clear[j] as f64).max(0.0);
            if nc < cost[j] {
                cost[j] = nc;
                from[j] = i as i64;
                q.push(Reverse((Cost(nc), j)));
            }
        }
    }
    (cost, from)
}

/// nearestOpen: the open cell nearest a point (cells, x east, z north) whose clearance is `least` or more; the nearest
/// open one at all where none is; -1 with no open cell.
pub fn nearest_open(ww: i64, open: &[u8], clear: &[f32], x: f64, z: f64, least: f64) -> i64 {
    let (mut best, mut bd, mut any, mut ad) = (-1i64, f64::INFINITY, -1i64, f64::INFINITY);
    for (i, &o) in open.iter().enumerate() {
        if o == 0 {
            continue;
        }
        let (cx, cz) = ((i as i64 % ww) as f64, (i as i64 / ww) as f64);
        let d = (cx + 0.5 - x).powi(2) + (cz + 0.5 - z).powi(2);
        if clear[i] as f64 >= least && d < bd {
            bd = d;
            best = i as i64;
        }
        if d < ad {
            ad = d;
            any = i as i64;
        }
    }
    if best >= 0 {
        best
    } else {
        any
    }
}

/// hashOf: the plan's own dice.
fn hash_of(seed: u32, v: &[i64]) -> u32 {
    let mut h = seed ^ 0x9e3779b9;
    for &x in v {
        h = (h ^ x as i32 as u32).wrapping_mul(0x85ebca6b);
        h ^= h >> 13;
        h = h.wrapping_mul(0xc2b2ae35);
        h ^= h >> 16;
    }
    h
}

/// labelPieces: connected pieces (four ways) of the marked cells - each cell's piece (-1 none), numbered in the grid's
/// order of their first cells - and each piece's size.
pub fn label_pieces(w: i64, h: i64, mask: &[u8]) -> (Vec<i64>, Vec<usize>) {
    let n = (w * h) as usize;
    let wu = w as usize;
    let mut id = vec![-1i64; n];
    let mut stack = Vec::new();
    let mut sizes = Vec::new();
    for s in 0..n {
        if mask[s] == 0 || id[s] >= 0 {
            continue;
        }
        let k = sizes.len() as i64;
        let mut size = 0;
        stack.push(s);
        id[s] = k;
        while let Some(i) = stack.pop() {
            let x = i % wu;
            size += 1;
            let mut go = |j: usize| {
                if mask[j] != 0 && id[j] < 0 {
                    id[j] = k;
                    stack.push(j);
                }
            };
            if x > 0 {
                go(i - 1);
            }
            if x < wu - 1 {
                go(i + 1);
            }
            if i >= wu {
                go(i - wu);
            }
            if i + wu < n {
                go(i + wu);
            }
        }
        sizes.push(size);
    }
    (id, sizes)
}
/// Connected pieces of the cells `in_set` holds, each its cells in the grid's order.
fn pieces(w: i64, h: i64, in_set: impl Fn(usize) -> bool) -> (Vec<i64>, Vec<Vec<usize>>) {
    let n = (w * h) as usize;
    let mask: Vec<u8> = (0..n).map(|i| u8::from(in_set(i))).collect();
    let (id, sizes) = label_pieces(w, h, &mask);
    let mut list: Vec<Vec<usize>> = sizes.iter().map(|_| Vec::new()).collect();
    for (i, &k) in id.iter().enumerate() {
        if k >= 0 {
            list[k as usize].push(i);
        }
    }
    (id, list)
}
/// A cell's four neighbours as the JS lists them (west, east, south, north; -1 or past the grid for none).
fn four(ww: i64, i: usize) -> [i64; 4] {
    let (i, x) = (i as i64, i as i64 % ww);
    [if x > 0 { i - 1 } else { -1 }, if x < ww - 1 { i + 1 } else { -1 }, i - ww, i + ww]
}

/// paveWalks: two pavements meeting at a corner alone are joined there; a pavement shorter than PAVE_LEAST is the
/// street's own surface; a piece of carriageway no walk runs down and as short is the pavement's where it meets it.
/// In place over `kind`, on the cells `may` allows (all where none).
pub fn pave_walks(ww: i64, hh: i64, kind: &mut [u8], walk: Option<&[u8]>, may: Option<&dyn Fn(usize) -> bool>) {
    let can = |i: usize| may.is_none_or(|f| f(i));
    let reach = |kind: &[u8], cells: &[usize], k: u8| {
        let (mut x0, mut x1, mut z0, mut z1, mut meets) = (i64::MAX, i64::MIN, i64::MAX, i64::MIN, false);
        for &i in cells {
            let (x, z) = (i as i64 % ww, i as i64 / ww);
            x0 = x0.min(x);
            x1 = x1.max(x);
            z0 = z0.min(z);
            z1 = z1.max(z);
            if four(ww, i).iter().any(|&j| j >= 0 && (j as usize) < kind.len() && kind[j as usize] == k) {
                meets = true;
            }
        }
        ((x1 - x0).max(z1 - z0) + 1 >= fabric::PAVE_LEAST, meets)
    };
    let mut joined = true;
    while joined {
        joined = false;
        for z in 0..hh - 1 {
            for x in 0..ww - 1 {
                let a = (z * ww + x) as usize;
                let (b, c) = (a + 1, a + ww as usize);
                let d = c + 1;
                let p = |i: usize| kind[i] == K::PAVE;
                let between = if p(a) && p(d) && !p(b) && !p(c) {
                    [b, c]
                } else if p(b) && p(c) && !p(a) && !p(d) {
                    [a, d]
                } else {
                    continue;
                };
                let fill = between
                    .iter()
                    .find(|&&i| can(i) && kind[i] == K::MAIN)
                    .or_else(|| between.iter().find(|&&i| can(i) && kind[i] == K::OPEN));
                let Some(&f) = fill else { continue };
                kind[f] = K::PAVE;
                joined = true;
            }
        }
    }
    for cells in pieces(ww, hh, |i| kind[i] == K::PAVE).1 {
        let (long, meets) = reach(kind, &cells, K::MAIN);
        if long {
            continue;
        }
        for i in cells {
            if can(i) {
                kind[i] = if meets { K::MAIN } else { K::OPEN };
            }
        }
    }
    let Some(walk) = walk else { return };
    for cells in pieces(ww, hh, |i| kind[i] == K::MAIN).1 {
        if cells.iter().any(|&i| walk[i] != 0) {
            continue;
        }
        let (long, meets) = reach(kind, &cells, K::PAVE);
        if long {
            continue;
        }
        for i in cells {
            if can(i) {
                kind[i] = if meets { K::PAVE } else { K::OPEN };
            }
        }
    }
}

/// edgeGroups: edges as groups of touching ones (inner cells the same or side by side), in the order of their first
/// edges.
fn edge_groups(ww: i64, edges: &[Edge]) -> Vec<Vec<Edge>> {
    let mut by_cell: HashMap<i64, Vec<Edge>> = HashMap::new();
    for e in edges {
        by_cell.entry(e.inner).or_default().push(*e);
    }
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for e in edges {
        if seen.contains(&e.inner) {
            continue;
        }
        let (mut group, mut cells) = (Vec::new(), vec![e.inner]);
        seen.insert(e.inner);
        let mut q = 0;
        while q < cells.len() {
            let c = cells[q];
            group.extend(by_cell[&c].iter().copied());
            for j in four(ww, c as usize) {
                if j >= 0 && by_cell.contains_key(&j) && seen.insert(j) {
                    cells.push(j);
                }
            }
            q += 1;
        }
        out.push(group);
    }
    out
}
/// alleyDepth: an alley's cells' steps from the cells its open mouths leave from (0 for a cell none reaches).
fn alley_depth(ww: i64, hh: i64, cells: &[usize], id: &[i64], k: i64, mouths: &[Edge]) -> BTreeMap<usize, i64> {
    let mut depth: HashMap<usize, i64> = HashMap::new();
    let mut q = Vec::new();
    for e in mouths {
        let i = e.inner as usize;
        if let std::collections::hash_map::Entry::Vacant(v) = depth.entry(i) {
            v.insert(0);
            q.push(i);
        }
    }
    let mut h = 0;
    while h < q.len() {
        let i = q[h];
        let (x, z) = (i as i64 % ww, i as i64 / ww);
        for [dx, dz] in STEPS {
            let (nx, nz) = (x + dx, z + dz);
            if nx < 0 || nz < 0 || nx >= ww || nz >= hh {
                continue;
            }
            let j = (nz * ww + nx) as usize;
            if id[j] == k && !depth.contains_key(&j) {
                depth.insert(j, depth[&i] + 1);
                q.push(j);
            }
        }
        h += 1;
    }
    for &i in cells {
        depth.entry(i).or_insert(0);
    }
    depth.into_iter().collect()
}

/// reachOf: the open ground's pieces after a shut, and which are their own pieces' greatest (`own` 1: its streets').
pub fn reach_of(ww: i64, hh: i64, open: &[u8], shut: &[u8], before: &[i64]) -> (Vec<i64>, Vec<u8>) {
    let walk: Vec<u8> = open.iter().zip(shut).map(|(&o, &s)| u8::from(o != 0 && s == 0)).collect();
    let (after, sizes) = label_pieces(ww, hh, &walk);
    let mut owner = vec![-1i64; sizes.len()];
    for (i, &a) in after.iter().enumerate() {
        if a >= 0 && owner[a as usize] < 0 {
            owner[a as usize] = before[i];
        }
    }
    let mut best: HashMap<i64, usize> = HashMap::new();
    for (a, &size) in sizes.iter().enumerate() {
        let b = owner[a];
        match best.get(&b) {
            Some(&cur) if size <= sizes[cur] => {}
            _ => {
                best.insert(b, a);
            }
        }
    }
    let mut own = vec![0u8; sizes.len()];
    for &a in best.values() {
        own[a] = 1;
    }
    (after, own)
}
/// cutOff: the cells a plan cuts off, in the grid's order.
pub fn cut_off(ww: i64, hh: i64, open: &[u8], shut: &[u8], before: &[i64]) -> Vec<usize> {
    let (after, own) = reach_of(ww, hh, open, shut, before);
    (0..after.len()).filter(|&i| after[i] >= 0 && own[after[i] as usize] == 0).collect()
}

/// A kind's face under a prop: a street's (main, pave, side) or none (0).
fn face_of(k: u8) -> u8 {
    if k == K::MAIN || k == K::PAVE || k == K::SIDE {
        k
    } else {
        0
    }
}
/// UNDER_ORDER: a tie among a prop's neighbours' faces.
const UNDER_ORDER: [u8; 4] = [K::MAIN, K::SIDE, K::PAVE, 0];

/// propGround: the street under a prop - each prop cell takes the surface of the nearest ground outside them (the most
/// common face one step nearer, a tie by UNDER_ORDER), then the street's lines through it and its laws over them.
pub fn prop_ground(g: &FabricGrid, kind: &[u8], walk: Option<&[u8]>, near_house: Option<&[f32]>) -> Vec<u8> {
    let (ww, hh) = (g.ww, g.hh);
    let n = (ww * hh) as usize;
    let mut under = vec![0u8; n];
    let mut depth = vec![-1i64; n];
    let is_prop = |i: usize| kind[i] == K::BUILT && g.prop[i] == 1;
    let near = |i: usize| four(ww, i).into_iter().filter(|&j| j >= 0 && (j as usize) < n).map(|j| j as usize);
    let pick = |faces: &[u8]| {
        let (mut best, mut most) = (0u8, 0usize);
        for f in UNDER_ORDER {
            let c = faces.iter().filter(|&&x| x == f).count();
            if c > most {
                best = f;
                most = c;
            }
        }
        best
    };
    let mut layer = Vec::new();
    for i in 0..n {
        if !is_prop(i) {
            continue;
        }
        let faces: Vec<u8> = near(i).filter(|&j| kind[j] != K::BUILT).map(|j| face_of(kind[j])).collect();
        if !faces.is_empty() {
            depth[i] = 1;
            under[i] = pick(&faces);
            layer.push(i);
        }
    }
    let mut d = 2;
    while !layer.is_empty() {
        let mut next = Vec::new();
        for &i in &layer {
            for j in near(i) {
                if is_prop(j) && depth[j] < 0 {
                    depth[j] = d;
                    next.push(j);
                }
            }
        }
        for &j in &next {
            let faces: Vec<u8> = near(j).filter(|&k| depth[k] == d - 1).map(|k| under[k]).collect();
            under[j] = pick(&faces);
        }
        layer = next;
        d += 1;
    }
    prop_lines(ww, hh, kind, &mut under, &is_prop);
    let nh;
    let near_house = match near_house {
        Some(v) => v,
        None => {
            nh = chamfer_field(&g.house, ww, hh);
            &nh
        }
    };
    prop_laws(g, kind, &mut under, &is_prop, walk, near_house);
    under
}

/// propLines: from each prop cell along its row and its column to the first cell past the props either way: where both
/// ends are one face, the street runs on through it (the shorter line where row and column disagree).
fn prop_lines(ww: i64, hh: i64, kind: &[u8], under: &mut [u8], is_prop: &dyn Fn(usize) -> bool) {
    let mut out = under.to_vec();
    let end = |i: usize, dx: i64, dz: i64| -> Option<(u8, i64)> {
        let (mut x, mut z, mut d) = (i as i64 % ww, i as i64 / ww, 0);
        loop {
            x += dx;
            z += dz;
            d += 1;
            if x < 0 || z < 0 || x >= ww || z >= hh {
                return None;
            }
            let j = (z * ww + x) as usize;
            if is_prop(j) {
                continue;
            }
            return if kind[j] == K::BUILT || kind[j] == K::OFF { None } else { Some((face_of(kind[j]), d)) };
        }
    };
    let line = |i: usize, dx: i64, dz: i64| match (end(i, dx, dz), end(i, -dx, -dz)) {
        (Some(a), Some(b)) if a.0 == b.0 => Some((a.0, a.1 + b.1)),
        _ => None,
    };
    for (i, o) in out.iter_mut().enumerate() {
        if !is_prop(i) {
            continue;
        }
        let (row, col) = (line(i, 1, 0), line(i, 0, 1));
        let mut pick = row.or(col);
        if let (Some(r), Some(c)) = (row, col) {
            if r.0 != c.0 {
                pick = if r.1 == c.1 {
                    None
                } else if r.1 < c.1 {
                    row
                } else {
                    col
                };
            }
        }
        if let Some(p) = pick {
            *o = p.0;
        }
    }
    under.copy_from_slice(&out);
}

/// propLaws: the setts keep their kerb, the pavement's ring, paveWalks on the prop cells alone, and a slab meeting no
/// setts is the ground round it.
fn prop_laws(
    g: &FabricGrid,
    kind: &[u8],
    under: &mut [u8],
    is_prop: &dyn Fn(usize) -> bool,
    walk: Option<&[u8]>,
    near_house: &[f32],
) {
    let (ww, hh) = (g.ww, g.hh);
    let n = (ww * hh) as usize;
    let flagless = |i: usize| g.flagless[i] != 0;
    for i in 0..n {
        if is_prop(i) && flagless(i) && under[i] == K::PAVE {
            under[i] = K::MAIN;
        }
    }
    let may = |i: usize| is_prop(i) && !flagless(i);
    let mut eff: Vec<u8> = (0..n)
        .map(|i| {
            if is_prop(i) {
                if under[i] != 0 {
                    under[i]
                } else {
                    K::OPEN
                }
            } else {
                kind[i]
            }
        })
        .collect();
    let other_mask: Vec<u8> =
        eff.iter().map(|&k| u8::from(k != 0 && k != K::MAIN && k != K::PAVE && k != K::BUILT)).collect();
    let other = max_near_u8(&other_mask, ww, hh, fabric::KERB);
    for i in 0..n {
        if may(i) && eff[i] == K::MAIN && (other[i] != 0.0 || near_house[i] as f64 <= fabric::PAVE) {
            eff[i] = K::PAVE;
        }
    }
    let ring = max_near_u8(&eff.iter().map(|&k| u8::from(k == K::MAIN)).collect::<Vec<_>>(), ww, hh, fabric::KERB);
    for i in 0..n {
        if may(i) && eff[i] != K::MAIN && eff[i] != K::PAVE && ring[i] != 0.0 {
            eff[i] = K::PAVE;
        }
    }
    pave_walks(ww, hh, &mut eff, walk, Some(&may));
    for i in 0..n {
        if !is_prop(i) {
            continue;
        }
        if eff[i] != K::OPEN {
            under[i] = eff[i];
            continue;
        }
        let sides: Vec<usize> = four(ww, i)
            .into_iter()
            .filter(|&j| j >= 0 && (j as usize) < n && eff[j as usize] != K::BUILT && eff[j as usize] != K::OFF)
            .map(|j| j as usize)
            .collect();
        let cob = sides.iter().filter(|&&j| eff[j] == K::SIDE).count();
        let bare = sides.iter().filter(|&&j| eff[j] != K::SIDE && eff[j] != K::MAIN && eff[j] != K::PAVE).count();
        under[i] = if cob > 0 && cob >= bare { K::SIDE } else { 0 };
    }
}

/// planSteps' options: the main streets' ends and the town's middle (cells, x east, z north; the grid's middle where
/// none), whether it has main streets at all, its dice (its map id), and whether an alley's end onto the cells past its
/// blocks is walled.
#[derive(Clone, Debug)]
pub struct PlanOpts {
    pub ends: Vec<[f64; 2]>,
    pub centre: Option<[f64; 2]>,
    pub seed: u32,
    pub mains: bool,
    pub out_walls: bool,
}
impl Default for PlanOpts {
    fn default() -> Self {
        PlanOpts { ends: Vec::new(), centre: None, seed: 0, mains: true, out_walls: true }
    }
}

/// The plan's counts (planSteps' `counts`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlanCounts {
    pub main: usize,
    pub pave: usize,
    pub side: usize,
    pub alley: usize,
    pub yard: usize,
    pub yards: usize,
    pub fences: usize,
    pub gates: usize,
    pub walls: usize,
    pub dead: usize,
    pub props: usize,
    pub shut: usize,
}

/// A town's whole plan: the model's part ([`FabricPlan`]) and the rest planSteps answers - each dead end's dressed
/// cells, the cells no walker treads, each main street's walk (from its end to the middle), its ends and middle.
#[derive(Clone, Debug, Default)]
pub struct TownPlan {
    pub plan: FabricPlan,
    pub dead: Vec<Vec<usize>>,
    pub shut: Vec<u8>,
    pub paths: Vec<Vec<usize>>,
    pub ends: Vec<usize>,
    pub centre: i64,
    pub counts: PlanCounts,
}

struct Yard {
    cells: Vec<usize>,
    fence: Vec<Edge>,
    gates: Vec<Edge>,
}
fn edge(inner: usize, outer: i64, dir: usize) -> Edge {
    Edge { inner: inner as i64, outer, dir }
}

/// planSteps (fabricPlan): the town's plan.
pub fn plan_town(g: &FabricGrid, o: &PlanOpts) -> TownPlan {
    let (ww, hh) = (g.ww, g.hh);
    let n = (ww * hh) as usize;
    let open: Vec<u8> = (0..n).map(|i| u8::from(g.town[i] != 0 && g.built[i] == 0)).collect();
    let clear = chamfer_field(&g.built, ww, hh);
    let near_house = chamfer_field(&g.house, ww, hh);
    let mut kind: Vec<u8> = (0..n)
        .map(|i| {
            if g.town[i] == 0 {
                K::OFF
            } else if g.built[i] != 0 {
                K::BUILT
            } else {
                K::OPEN
            }
        })
        .collect();

    // ---- the main streets
    let mut paths: Vec<Vec<usize>> = Vec::new();
    let mut end_cells: Vec<usize> = Vec::new();
    let mut centre_cell = -1i64;
    let mut on_walk: Option<Vec<u8>> = None;
    if o.mains && open.iter().any(|&v| v != 0) {
        let [cx, cz] = o.centre.unwrap_or([ww as f64 / 2.0, hh as f64 / 2.0]);
        centre_cell = nearest_open(ww, &open, &clear, cx, cz, fabric::MAIN_WANT);
        let (cost, from) = walk_from(g, &open, &clear, centre_cell as usize);
        for &[ex, ez] in &o.ends {
            let e = nearest_open(ww, &open, &clear, ex, ez, fabric::SIDE);
            if e < 0 || !cost[e as usize].is_finite() || end_cells.contains(&(e as usize)) {
                continue;
            }
            end_cells.push(e as usize);
            let mut path = Vec::new();
            let mut i = e;
            while i >= 0 {
                path.push(i as usize);
                i = from[i as usize];
            }
            paths.push(path);
        }
        let mut from_walk = vec![f32::INFINITY; n];
        let r = fabric::CARRIAGE.ceil() as i64;
        for path in &paths {
            for &p in path {
                let (px, pz) = (p as i64 % ww, p as i64 / ww);
                for dz in -r..=r {
                    for dx in -r..=r {
                        let (x, z) = (px + dx, pz + dz);
                        let d = hypot(&[dx as f64, dz as f64]);
                        if d > fabric::CARRIAGE || x < 0 || z < 0 || x >= ww || z >= hh {
                            continue;
                        }
                        let i = (z * ww + x) as usize;
                        if open[i] != 0 && d < from_walk[i] as f64 {
                            from_walk[i] = d as f32;
                        }
                    }
                }
            }
        }
        let mut walk = vec![0u8; n];
        for path in &paths {
            for &p in path {
                walk[p] = 1;
            }
        }
        let near_mask: Vec<u8> = from_walk.iter().map(|&d| u8::from(d as f64 <= fabric::CARRIAGE)).collect();
        let (near_id, _) = label_pieces(ww, hh, &near_mask);
        let reached: HashSet<i64> = (0..n).filter(|&i| walk[i] != 0 && near_id[i] >= 0).map(|i| near_id[i]).collect();
        let carriageway: Vec<u8> = near_id.iter().map(|k| u8::from(*k >= 0 && reached.contains(k))).collect();
        let round = max_near_u8(&carriageway, ww, hh, fabric::KERB);
        for i in 0..n {
            if open[i] != 0 && round[i] != 0.0 {
                kind[i] = if carriageway[i] != 0 && near_house[i] as f64 > fabric::PAVE { K::MAIN } else { K::PAVE };
            }
        }
        pave_walks(ww, hh, &mut kind, Some(&walk), None);
        on_walk = Some(walk);
    }

    // ---- the side streets, the alleys and the yards
    let wide = max_near(&clear, ww, hh, fabric::REACH);
    for i in 0..n {
        if kind[i] == K::OPEN && (g.road[i] != 0 || (g.grass[i] == 0 && (wide[i] as f64) < fabric::SIDE)) {
            kind[i] = if g.road[i] != 0 { K::SIDE } else { K::ALLEY };
        }
    }
    let mut yards: Vec<Yard> = Vec::new();
    for cells in pieces(ww, hh, |i| kind[i] == K::OPEN && g.grass[i] != 0).1 {
        if cells.len() < fabric::YARD[0] || cells.len() > fabric::YARD[1] {
            continue;
        }
        let mut touch = 0;
        for &i in &cells {
            let (x, y) = (i as i64 % ww, i as i64 / ww);
            for [dx, dy] in STEPS {
                let (nx, ny) = (x + dx, y + dy);
                if nx >= 0 && ny >= 0 && nx < ww && ny < hh && g.house[(ny * ww + nx) as usize] != 0 {
                    touch += 1;
                }
            }
        }
        if touch < fabric::YARD_TOUCH {
            continue;
        }
        for &i in &cells {
            kind[i] = K::YARD;
        }
        yards.push(Yard { cells, fence: Vec::new(), gates: Vec::new() });
    }
    let is_way = |k: u8| k == K::MAIN || k == K::PAVE || k == K::SIDE || k == K::ALLEY;
    for y in &mut yards {
        for &i in &y.cells {
            let (x, z) = (i as i64 % ww, i as i64 / ww);
            for (dir, [dx, dz]) in STEPS.iter().enumerate() {
                let (nx, nz) = (x + dx, z + dz);
                let out = nx < 0 || nz < 0 || nx >= ww || nz >= hh;
                let j = if out { -1 } else { nz * ww + nx };
                if out || {
                    let k = kind[j as usize];
                    k == K::OFF || is_way(k) || k == K::OPEN
                } {
                    y.fence.push(edge(i, j, dir));
                }
            }
        }
        let street = |e: &Edge| {
            e.outer >= 0 && {
                let k = kind[e.outer as usize];
                k == K::MAIN || k == K::PAVE || k == K::SIDE
            }
        };
        let walked = |e: &Edge| e.outer >= 0 && kind[e.outer as usize] != K::OFF;
        let score =
            |run: &[Edge]| run.iter().filter(|e| street(e)).count() * 1024 + run.iter().filter(|e| walked(e)).count();
        let mut best: Option<Vec<Edge>> = None;
        for run in edge_runs(ww, &y.fence) {
            if run.len() < fabric::GATE || !run.iter().any(walked) {
                continue;
            }
            if best.as_ref().is_none_or(|b| score(&run) > score(b)) {
                best = Some(run);
            }
        }
        if let Some(best) = best {
            let st: Vec<Edge> = best.iter().copied().filter(street).collect();
            let toward = if st.is_empty() { best.iter().copied().filter(walked).collect() } else { st };
            let mid = toward[toward.len() / 2];
            let at = best.iter().position(|e| *e == mid).expect("the middle is in its run") as i64;
            let from = (at - (fabric::GATE / 2) as i64).min((best.len() - fabric::GATE) as i64).max(0) as usize;
            y.gates.extend_from_slice(&best[from..from + fabric::GATE]);
        }
    }

    // ---- the dead ends
    struct Wall {
        alley: i64,
        edges: Vec<Edge>,
    }
    struct Dead {
        alley: i64,
        walled: bool,
        cells: Vec<usize>,
    }
    let mut walls: Vec<Wall> = Vec::new();
    let mut dead: Vec<Dead> = Vec::new();
    let (alley_id, alleys) = pieces(ww, hh, |i| kind[i] == K::ALLEY);
    let is_street = |k: u8| k == K::MAIN || k == K::PAVE || k == K::SIDE || k == K::OPEN;
    for (k, cells) in alleys.iter().enumerate() {
        if cells.len() < fabric::DEAD_LEAST {
            continue;
        }
        let (mut mouths, mut outs) = (Vec::new(), Vec::new());
        for &i in cells {
            let (x, z) = (i as i64 % ww, i as i64 / ww);
            for (dir, [dx, dz]) in STEPS.iter().enumerate() {
                let (nx, nz) = (x + dx, z + dz);
                let out = nx < 0 || nz < 0 || nx >= ww || nz >= hh;
                let j = if out { -1 } else { nz * ww + nx };
                if out || kind[j as usize] == K::OFF {
                    outs.push(edge(i, j, dir));
                } else if is_street(kind[j as usize]) {
                    mouths.push(edge(i, j, dir));
                }
            }
        }
        let mouth_runs = edge_groups(ww, &mouths);
        if mouth_runs.is_empty() {
            continue;
        }
        // None: no wall; Some(None) its outs; Some(Some(m)) its mouth run m
        let mut closed: Option<Option<usize>> = None;
        let out_runs = edge_groups(ww, &outs);
        if o.out_walls && out_runs.len() == 1 && out_runs[0].len() <= fabric::DEAD_MOUTH {
            closed = Some(None);
        } else if outs.is_empty()
            && mouth_runs.len() >= 2
            && cells.len() >= fabric::DEAD_LEAST
            && hash_of(o.seed, &[k as i64, cells.len() as i64]).is_multiple_of(fabric::DEAD_EVERY)
        {
            let (cx, cz) = if centre_cell >= 0 {
                ((centre_cell % ww) as f64, (centre_cell / ww) as f64)
            } else {
                (ww as f64 / 2.0, hh as f64 / 2.0)
            };
            let far = |run: &[Edge]| {
                run.iter()
                    .map(|e| ((e.inner % ww) as f64 - cx).powi(2) + ((e.inner / ww) as f64 - cz).powi(2))
                    .fold(f64::NEG_INFINITY, f64::max)
            };
            let mut pick = 0;
            for m in 1..mouth_runs.len() {
                let (a, b) = (far(&mouth_runs[m]), far(&mouth_runs[pick]));
                if a > b || (a == b && mouth_runs[m][0].inner < mouth_runs[pick][0].inner) {
                    pick = m;
                }
            }
            closed = Some(Some(pick));
        }
        if let Some(c) = closed {
            let edges = match c {
                None => outs.clone(),
                Some(m) => mouth_runs[m].clone(),
            };
            walls.push(Wall { alley: k as i64, edges });
        }
        if closed.is_some() || mouth_runs.len() == 1 {
            let open_mouths: Vec<Edge> = mouth_runs
                .iter()
                .enumerate()
                .filter(|(m, _)| closed != Some(Some(*m)))
                .flat_map(|(_, r)| r.iter().copied())
                .collect();
            let depth = alley_depth(ww, hh, cells, &alley_id, k as i64, &open_mouths);
            let most = depth.values().copied().max().unwrap_or(0);
            if most >= fabric::DEAD_DRESS + 2 {
                dead.push(Dead {
                    alley: k as i64,
                    walled: closed.is_some(),
                    cells: depth.iter().filter(|(_, &d)| d > most - fabric::DEAD_DRESS).map(|(&i, _)| i).collect(),
                });
            }
        }
    }

    // ---- the walkers
    let mut shut = vec![0u8; n];
    let shut_all = |shut: &mut Vec<u8>, yards: &[Yard], walls: &[Wall]| {
        shut.fill(0);
        for y in yards {
            for e in &y.fence {
                if !y.gates.contains(e) {
                    shut[e.inner as usize] = 1;
                }
            }
        }
        for wl in walls {
            for e in &wl.edges {
                shut[e.inner as usize] = 1;
            }
        }
    };
    shut_all(&mut shut, &yards, &walls);
    let before = label_pieces(ww, hh, &open).0;
    let neighbours = |c: usize| {
        let (ci, x) = (c as i64, c as i64 % ww);
        let mut out = Vec::with_capacity(4);
        if x > 0 {
            out.push(c - 1);
        }
        if x < ww - 1 {
            out.push(c + 1);
        }
        if ci >= ww {
            out.push(c - ww as usize);
        }
        if ci + ww < n as i64 {
            out.push(c + ww as usize);
        }
        out
    };
    let mut guard = 0;
    // the JS's bound is asked each pass, as walls come down
    while guard <= 2 * (yards.len() + walls.len()) + 2 {
        guard += 1;
        let (after, own) = reach_of(ww, hh, &open, &shut, &before);
        let stray = |a: i64| a >= 0 && own[a as usize] == 0;
        let mut joined: HashSet<i64> = HashSet::new();
        let mut moved = false;
        let joins = |c: usize, joined: &HashSet<i64>| -> Vec<i64> {
            let ids: Vec<i64> = neighbours(c).into_iter().map(|j| after[j]).collect();
            if ids.iter().any(|&a| a >= 0 && own[a as usize] == 1) {
                ids.into_iter().filter(|&a| stray(a) && !joined.contains(&a)).collect()
            } else {
                Vec::new()
            }
        };
        for y in &mut yards {
            for fi in 0..y.fence.len() {
                let e = y.fence[fi];
                if y.gates.contains(&e) {
                    continue;
                }
                let ids = joins(e.inner as usize, &joined);
                if ids.is_empty() {
                    continue;
                }
                y.gates.push(e);
                moved = true;
                joined.extend(ids);
            }
        }
        for k in (0..walls.len()).rev() {
            let ids: Vec<i64> = walls[k].edges.iter().flat_map(|e| joins(e.inner as usize, &joined)).collect();
            if ids.is_empty() {
                continue;
            }
            walls.remove(k);
            moved = true;
            joined.extend(ids);
        }
        if !moved {
            for c in 0..n {
                if shut[c] == 0 || !neighbours(c).into_iter().any(|j| stray(after[j])) {
                    continue;
                }
                for y in &mut yards {
                    for fi in 0..y.fence.len() {
                        let e = y.fence[fi];
                        if e.inner == c as i64 && !y.gates.contains(&e) {
                            y.gates.push(e);
                            moved = true;
                        }
                    }
                }
                for k in (0..walls.len()).rev() {
                    if walls[k].edges.iter().any(|e| e.inner == c as i64) {
                        walls.remove(k);
                        moved = true;
                    }
                }
            }
        }
        if !moved {
            break;
        }
        shut_all(&mut shut, &yards, &walls);
    }
    let (mut fences, mut gates) = (Vec::new(), Vec::new());
    for y in &yards {
        for e in &y.fence {
            if y.gates.contains(e) {
                gates.push(*e);
            } else {
                fences.push(*e);
            }
        }
    }
    // ---- the yards' woodpiles
    let mut props = Vec::new();
    let walkable = |j: i64| j >= 0 && (j as usize) < n && open[j as usize] == 1 && shut[j as usize] == 0;
    for (k, y) in yards.iter().enumerate() {
        if y.cells.len() < fabric::PILE_YARD {
            continue;
        }
        let gate_cells: Vec<i64> = y.gates.iter().map(|e| e.inner).collect();
        let mut spots = Vec::new();
        for e in &y.fence {
            let c = e.inner;
            if shut[c as usize] == 0
                || (near_house[c as usize] as f64) < fabric::PILE_CLEAR
                || gate_cells.iter().any(|&q| (q % ww - c % ww).abs() + (q / ww - c / ww).abs() < fabric::PILE_GATE)
            {
                continue;
            }
            let [dx, dz] = STEPS[e.dir];
            let (x, z) = (c % ww, c / ww);
            let at = |ix: i64, iz: i64| if ix < 0 || iz < 0 || ix >= ww || iz >= hh { -1 } else { iz * ww + ix };
            if ![at(x - dx, z - dz), at(x - dx + dz, z - dz + dx), at(x - dx - dz, z - dz - dx)]
                .into_iter()
                .all(walkable)
            {
                continue;
            }
            spots.push(Prop { cell: c, dir: e.dir });
        }
        if spots.is_empty() {
            continue;
        }
        props.push(spots[(hash_of(o.seed, &[k as i64, 7]) as usize) % spots.len()]);
    }
    let mut counts = PlanCounts {
        yards: yards.len(),
        fences: fences.len(),
        gates: gates.len(),
        walls: walls.iter().map(|wl| wl.edges.len()).sum(),
        props: props.len(),
        ..PlanCounts::default()
    };
    for i in 0..n {
        match kind[i] {
            K::MAIN => counts.main += 1,
            K::PAVE => counts.pave += 1,
            K::SIDE => counts.side += 1,
            K::ALLEY => counts.alley += 1,
            K::YARD => counts.yard += 1,
            _ => {}
        }
        if shut[i] != 0 {
            counts.shut += 1;
        }
    }
    let dead_ends: Vec<Vec<usize>> =
        dead.into_iter().filter(|d| !d.walled || walls.iter().any(|wl| wl.alley == d.alley)).map(|d| d.cells).collect();
    counts.dead = dead_ends.len();
    let under = prop_ground(g, &kind, on_walk.as_deref(), Some(&near_house));
    TownPlan {
        plan: FabricPlan {
            w: ww,
            h: hh,
            kind,
            under,
            fences,
            gates,
            walls: walls.into_iter().flat_map(|wl| wl.edges).collect(),
            props,
        },
        dead: dead_ends,
        shut,
        paths,
        ends: end_cells,
        centre: centre_cell,
        counts,
    }
}
