//! The road builder (src/world/road/roadNetwork.js roadNetworkSteps, drained as buildRoadNetwork does): the road graph
//! (each road node's nearest within reach, then a spanning tree), each edge routed by A* over (cell, heading), the named
//! roads' legs, then the tracks' web and their spurs to the nearest path. dfo-terrain's cyrodiil_roads carries a pared
//! copy of the router for the named roads' planning alone (no towns, no merge, no stop); this is the whole builder, the
//! Bay's law (the climb and descent dials) and the land's law past the Bay (`terrain`, dfo-terrain's roadland) both.
//!
//! The JS builds a step at a time (a generator a worker drains or a page steps a budget at a time): the steps are only
//! where it may pause, so the drained answer is the rule and this builds it whole.

use std::collections::{HashMap, HashSet};

use dfo_motor::jsmath::hypot2;
use dfo_terrain::arena_roads::DIR_DELTA;
use dfo_terrain::roadland::{land_step, RouteLand};
use indexmap::IndexMap;

/// The builder's grid (src/formats/woodsFile.js MAP_WIDTH x MAP_HEIGHT).
pub const MAP_W: usize = 1000;
pub const MAP_H: usize = 500;

/// ROAD_TYPES: a city and a hamlet (mapsFile.js LOCATION_TYPES TownCity, TownHamlet).
pub fn is_road_type(t: u32) -> bool {
    t == 0 || t == 1
}
/// TRACK_TYPES: a village, a tavern, a temple, a wealthy home, a cult and a coven.
pub fn is_track_type(t: u32) -> bool {
    matches!(t, 2 | 6 | 5 | 8 | 9 | 13)
}

/// ROAD_DIALS.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoadDials {
    pub neighbours: usize,
    pub road_reach: f64,
    pub track_link: f64,
    pub track_neighbours: usize,
    pub track_reach: f64,
    pub climb_cost: f64,
    pub descent_cost: f64,
    pub high_cost: f64,
    pub high_above: f64,
    pub road_discount: f64,
    pub merge_near: f64,
    pub join_angle: f64,
    pub turn_cost: f64,
}

pub const ROAD_DIALS: RoadDials = RoadDials {
    neighbours: 2,
    road_reach: 70.0,
    track_link: 24.0,
    track_neighbours: 2,
    track_reach: 20.0,
    climb_cost: 80.0,
    descent_cost: 10.0,
    high_cost: 0.08,
    high_above: 40.0,
    road_discount: 0.5,
    merge_near: 3.0,
    join_angle: 3.0,
    turn_cost: 0.4,
};

/// A pixel of the grid.
pub type Px = [i32; 2];

/// A location the builder grades: its pixel, its location type, and (the Bay's) its region and name, which only an
/// unrouted pair's report carries.
#[derive(Clone, Debug, PartialEq)]
pub struct NetLoc {
    pub x: i32,
    pub y: i32,
    pub ty: u32,
    pub region: Option<f64>,
    pub name: Option<String>,
}

/// One end of an unrouted pair (`{ x, y, region, name }`).
#[derive(Clone, Debug, PartialEq)]
pub struct PairEnd {
    pub x: i32,
    pub y: i32,
    pub region: Option<f64>,
    pub name: Option<String>,
}

/// The build's stats. `trunk_legs` and `trunk_path` (x then y) are kept only when trunks were given.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct NetStats {
    pub road_nodes: usize,
    pub track_nodes: usize,
    pub road_edges: usize,
    pub track_edges: usize,
    pub unrouted: usize,
    pub unrouted_pairs: Vec<[PairEnd; 2]>,
    pub islands: usize,
    pub track_links: usize,
    pub trunk_legs: Option<usize>,
    pub trunk_path: Option<Vec<i32>>,
}

/// buildRoadNetwork's answer: the roads' and the tracks' compass bytes over the grid, and the stats.
#[derive(Clone, Debug, PartialEq)]
pub struct Network {
    pub roads: Vec<u8>,
    pub tracks: Vec<u8>,
    pub stats: NetStats,
}

/// buildRoadNetwork's parameters. `owns` (a region's own nodes) None is the Bay's build, every node; `obstacles`
/// pixels no route crosses; `terrain` the land's law past the Bay (None the Bay's climb dials); `trunks` the named
/// roads' legs (None: no leg, and no trunk stats).
pub struct NetIn<'a> {
    pub locations: &'a [NetLoc],
    pub height_at: &'a dyn Fn(i32, i32) -> f64,
    pub is_water: &'a dyn Fn(i32, i32) -> bool,
    pub dials: RoadDials,
    pub owns: Option<&'a dyn Fn(i32, i32) -> bool>,
    pub obstacles: &'a [Px],
    pub terrain: Option<&'a RouteLand>,
    pub trunks: Option<&'a [[Px; 2]]>,
}

fn in_map(x: i32, y: i32) -> bool {
    x >= 0 && (x as usize) < MAP_W && y >= 0 && (y as usize) < MAP_H
}
fn at(x: i32, y: i32) -> usize {
    y as usize * MAP_W + x as usize
}
fn bit_index(bit: u8) -> usize {
    DIR_DELTA.iter().position(|d| d.0 == bit).unwrap_or(0)
}
fn opposite(bit: u8) -> u8 {
    DIR_DELTA[(bit_index(bit) + 4) % 8].0
}

/// wideEnough: may `bit` join the mask `have` with no hairpin or right angle.
pub fn wide_enough(have: u8, bit: u8, join_angle: f64) -> bool {
    if have == 0 || have & bit != 0 {
        return true;
    }
    let bi = bit_index(bit) as i32;
    for (j, d) in DIR_DELTA.iter().enumerate() {
        if have & d.0 == 0 {
            continue;
        }
        let dd = (j as i32 - bi).abs();
        if f64::from(dd.min(8 - dd)) < join_angle {
            return false;
        }
    }
    true
}

/// landComponents: each land pixel's 4-connected component (water 0).
pub fn land_components(is_water: &dyn Fn(i32, i32) -> bool) -> Vec<i32> {
    let n = MAP_W * MAP_H;
    let mut comp = vec![0i32; n];
    let mut stack = Vec::new();
    let mut next = 0;
    for start in 0..n {
        if comp[start] != 0 || is_water((start % MAP_W) as i32, (start / MAP_W) as i32) {
            continue;
        }
        next += 1;
        comp[start] = next;
        stack.push(start);
        while let Some(i) = stack.pop() {
            let (x, y) = ((i % MAP_W) as i32, (i / MAP_W) as i32);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if !in_map(nx, ny) {
                    continue;
                }
                let j = at(nx, ny);
                if comp[j] != 0 || is_water(nx, ny) {
                    continue;
                }
                comp[j] = next;
                stack.push(j);
            }
        }
    }
    comp
}

fn dist(a: Px, b: Px) -> f64 {
    hypot2(f64::from(a[0] - b[0]), f64::from(a[1] - b[1]))
}

/// nearestWithin: each node's `k` nearest others within `reach`, nearest first, ties by index: `(j, dd)`.
pub fn nearest_within(nodes: &[Px], reach: f64, k: usize) -> Vec<Vec<(usize, f64)>> {
    let cell = 1f64.max(reach.ceil());
    let key = |p: Px| ((f64::from(p[0]) / cell).floor() as i64, (f64::from(p[1]) / cell).floor() as i64);
    let mut grid: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    for (j, &n) in nodes.iter().enumerate() {
        grid.entry(key(n)).or_default().push(j);
    }
    nodes
        .iter()
        .enumerate()
        .map(|(i, &a)| {
            let (cx, cy) = key(a);
            let mut out = Vec::new();
            for dy in -1..=1 {
                for dx in -1..=1 {
                    for &j in grid.get(&(cx + dx, cy + dy)).map_or(&[][..], |v| v) {
                        if j == i {
                            continue;
                        }
                        let dd = dist(a, nodes[j]);
                        if dd <= reach {
                            out.push((j, dd));
                        }
                    }
                }
            }
            out.sort_by(|p, q| p.1.total_cmp(&q.1).then(p.0.cmp(&q.0)));
            out.truncate(k);
            out
        })
        .collect()
}

/// primEdges: a minimum spanning tree by Prim's walk from the first node.
pub fn prim_edges(nodes: &[Px]) -> Vec<(usize, usize)> {
    let n = nodes.len();
    if n < 2 {
        return Vec::new();
    }
    let (mut in_tree, mut best, mut from) = (vec![false; n], vec![f64::INFINITY; n], vec![-1i64; n]);
    let mut out = Vec::new();
    let mut cur = 0;
    in_tree[0] = true;
    for _ in 1..n {
        let (mut next, mut bd) = (usize::MAX, f64::INFINITY);
        for j in 0..n {
            if in_tree[j] {
                continue;
            }
            let dd = dist(nodes[cur], nodes[j]);
            if dd < best[j] {
                best[j] = dd;
                from[j] = cur as i64;
            }
            if best[j] < bd {
                bd = best[j];
                next = j;
            }
        }
        in_tree[next] = true;
        out.push((from[next] as usize, next));
        cur = next;
    }
    out
}

/// kruskal: the Bay's spanning tree over every pair, shortest first.
fn kruskal(nodes: &[Px]) -> Vec<(usize, usize)> {
    let mut all = Vec::new();
    for i in 0..nodes.len() {
        for j in i + 1..nodes.len() {
            all.push((dist(nodes[i], nodes[j]), i, j));
        }
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut parent: Vec<usize> = (0..nodes.len()).collect();
    fn find(p: &mut [usize], mut x: usize) -> usize {
        while p[x] != x {
            p[x] = p[p[x]];
            x = p[x];
        }
        x
    }
    let mut out = Vec::new();
    for (_, i, j) in all {
        let (a, b) = (find(&mut parent, i), find(&mut parent, j));
        if a != b {
            parent[a] = b;
            out.push((i, j));
        }
    }
    out
}

/// stamp: each end of a path's step gets the bit toward the other.
pub fn stamp(mask: &mut [u8], path: &[Px]) {
    for w in path.windows(2) {
        let (a, b) = (w[0], w[1]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let step = DIR_DELTA.iter().find(|d| d.1 == dx && d.2 == dy).expect("stamp: non-adjacent step");
        mask[at(a[0], a[1])] |= step.0;
        mask[at(b[0], b[1])] |= opposite(step.0);
    }
}

/// MinHeap: the JS's own heap, so equal keys pop in its order.
#[derive(Default)]
struct MinHeap {
    k: Vec<f64>,
    v: Vec<usize>,
}
impl MinHeap {
    fn push(&mut self, key: f64, val: usize) {
        self.k.push(key);
        self.v.push(val);
        let mut i = self.k.len() - 1;
        while i > 0 {
            let p = (i - 1) >> 1;
            if self.k[p] <= self.k[i] {
                break;
            }
            self.k.swap(p, i);
            self.v.swap(p, i);
            i = p;
        }
    }
    fn pop(&mut self) -> usize {
        let top = self.v[0];
        let (lk, lv) = (self.k.pop().unwrap_or(0.0), self.v.pop().unwrap_or(0));
        if !self.k.is_empty() {
            self.k[0] = lk;
            self.v[0] = lv;
            let mut i = 0;
            loop {
                let (l, r) = (2 * i + 1, 2 * i + 2);
                let mut m = i;
                if l < self.k.len() && self.k[l] < self.k[m] {
                    m = l;
                }
                if r < self.k.len() && self.k[r] < self.k[m] {
                    m = r;
                }
                if m == i {
                    break;
                }
                self.k.swap(m, i);
                self.v.swap(m, i);
                i = m;
            }
        }
        top
    }
}

/// route's options.
#[derive(Clone, Copy)]
pub struct RouteOpts<'a> {
    pub height_at: &'a dyn Fn(i32, i32) -> f64,
    pub is_water: &'a dyn Fn(i32, i32) -> bool,
    pub existing: &'a [u8],
    pub d: RoadDials,
    pub stop_on: Option<&'a [u8]>,
    pub stop_if: Option<&'a dyn Fn(i32, i32, usize) -> bool>,
    pub blocked: Option<&'a [u8]>,
    pub merge_near: f64,
    pub towns: Option<&'a [u8]>,
    pub terrain: Option<&'a RouteLand>,
}

/// route: A* in a box about the ends, widened twice on failure (and, on the land's law, for a dear road), then once
/// more with the through rule given way.
pub fn route(from: Px, to: Px, o: &RouteOpts) -> Option<Vec<Px>> {
    let mut best: Option<(Vec<Px>, f32)> = None;
    for margin in [12, 40, 120] {
        if let Some((p, g)) = route_in_box(from, to, o, margin) {
            if best.as_ref().is_none_or(|b| g < b.1) {
                best = Some((p, g));
            }
        }
        if let Some(b) = &best {
            let dear = o.terrain.is_some_and(|t| {
                o.stop_on.is_none()
                    && f64::from(b.1) > t.d.widen_above * hypot2(f64::from(to[0] - from[0]), f64::from(to[1] - from[1]))
            });
            if !dear {
                return best.map(|b| b.0);
            }
        }
    }
    if let Some(b) = best {
        return Some(b.0);
    }
    if o.merge_near != 0.0 || o.d.join_angle != 0.0 {
        let mut again = *o;
        again.merge_near = 0.0;
        again.d.join_angle = 0.0;
        return route(from, to, &again);
    }
    None
}

/// routeInBox: A* over (cell, heading) in the box, the path and its cost (the JS's Float32 g).
fn route_in_box(from: Px, to: Px, o: &RouteOpts, margin: i32) -> Option<(Vec<Px>, f32)> {
    let (mw, mh) = (MAP_W as i32, MAP_H as i32);
    let x0 = 0.max(from[0].min(to[0]) - margin);
    let x1 = (mw - 1).min(from[0].max(to[0]) + margin);
    let y0 = 0.max(from[1].min(to[1]) - margin);
    let y1 = (mh - 1).min(from[1].max(to[1]) + margin);
    let bw = x1 - x0 + 1;
    let cells = (bw * (y1 - y0 + 1)) as usize;
    let idx = |x: i32, y: i32| ((y - y0) * bw + (x - x0)) as usize;
    let mut g = vec![f32::INFINITY; cells * 8];
    let mut came = vec![-1i64; cells * 8];
    let mut closed = vec![false; cells * 8];
    let turn_of = |a: usize, b: usize| ((a + 8 - b) % 8).min((b + 8 - a) % 8) as f64;
    let d = &o.d;
    let h_scale = d.road_discount * o.terrain.map_or(1.0, |t| 1f64.min(t.d.shore_cost));
    let h = |x: i32, y: i32| hypot2(f64::from(x - to[0]), f64::from(y - to[1])) * h_scale;
    let mut open = MinHeap::default();
    let sc = idx(from[0], from[1]);
    for k in 0..8 {
        g[sc * 8 + k] = 0.0;
        open.push(h(from[0], from[1]), sc * 8 + k);
    }
    let goal = idx(to[0], to[1]);
    let blocked_at = |x: i32, y: i32| o.blocked.is_some_and(|b| b[at(x, y)] != 0) || (o.is_water)(x, y);
    let mut end: Option<usize> = None;
    while !open.k.is_empty() {
        let cur = open.pop();
        if closed[cur] {
            continue;
        }
        closed[cur] = true;
        let (cell, heading) = (cur / 8, cur % 8);
        let cx = x0 + (cell as i32 % bw);
        let cy = y0 + cell as i32 / bw;
        let stop =
            o.stop_on.is_some_and(|s| cell != sc && s[at(cx, cy)] != 0 && o.stop_if.is_none_or(|f| f(cx, cy, heading)));
        if cell == goal || stop {
            end = Some(cur);
            break;
        }
        if o.merge_near != 0.0
            && cell != sc
            && o.existing[at(cx, cy)] != 0
            && hypot2(f64::from(cx - to[0]), f64::from(cy - to[1])) <= o.merge_near
        {
            end = Some(cur);
            break;
        }
        let hc = (o.height_at)(cx, cy);
        let at_start = cell == sc;
        for (k, &(bit, dx, dy)) in DIR_DELTA.iter().enumerate() {
            let (nx, ny) = (cx + dx, cy + dy);
            if nx < x0 || nx > x1 || ny < y0 || ny > y1 {
                continue;
            }
            let ni = idx(nx, ny) * 8 + k;
            if closed[ni] || (o.is_water)(nx, ny) {
                continue;
            }
            if d.join_angle != 0.0 {
                if let Some(towns) = o.towns {
                    if towns[at(nx, ny)] != 0 && !wide_enough(o.existing[at(nx, ny)], opposite(bit), d.join_angle) {
                        continue;
                    }
                    if towns[at(cx, cy)] != 0 && !wide_enough(o.existing[at(cx, cy)], bit, d.join_angle) {
                        continue;
                    }
                }
            }
            if o.blocked.is_some_and(|b| b[at(nx, ny)] != 0) && idx(nx, ny) != goal {
                continue;
            }
            if dx != 0 && dy != 0 && (blocked_at(cx + dx, cy) || blocked_at(cx, cy + dy)) {
                continue;
            }
            let mut cost = if dx != 0 && dy != 0 { std::f64::consts::SQRT_2 } else { 1.0 };
            if let Some(t) = o.terrain {
                cost = land_step(t, cx, cy, nx, ny, cost);
            } else {
                let hn = (o.height_at)(nx, ny);
                let rise = hn - hc;
                cost *= 1.0 + (if rise > 0.0 { rise * d.climb_cost } else { -rise * d.descent_cost }) * 0.01;
                if hn > d.high_above {
                    cost *= 1.0 + (hn - d.high_above) * d.high_cost;
                }
            }
            if o.existing[at(nx, ny)] != 0 {
                cost *= d.road_discount;
            }
            if !at_start {
                let t = turn_of(heading, k);
                cost += t * t * d.turn_cost;
            }
            let ng = f64::from(g[cur]) + cost;
            if ng < f64::from(g[ni]) {
                g[ni] = ng as f32;
                came[ni] = cur as i64;
                open.push(ng + h(nx, ny), ni);
            }
        }
    }
    let end = end?;
    let mut path: Vec<Px> = Vec::new();
    let mut c = end as i64;
    while c >= 0 {
        let cell = c as usize / 8;
        let pt = [x0 + (cell as i32 % bw), y0 + cell as i32 / bw];
        if path.last() != Some(&pt) {
            path.push(pt);
        }
        c = came[c as usize];
    }
    path.reverse();
    Some((path, g[end]))
}

/// nearestPath: the nearest set pixel of `mask` within `reach` of `at`.
fn nearest_path(mask: &[u8], p: Px, reach: f64) -> Option<Px> {
    let r = reach as i32;
    let (mut best, mut bd) = (None, f64::INFINITY);
    for y in 0.max(p[1] - r)..=(MAP_H as i32 - 1).min(p[1] + r) {
        for x in 0.max(p[0] - r)..=(MAP_W as i32 - 1).min(p[0] + r) {
            if mask[at(x, y)] == 0 {
                continue;
            }
            let dd = hypot2(f64::from(x - p[0]), f64::from(y - p[1]));
            if dd <= reach && dd < bd {
                bd = dd;
                best = Some([x, y]);
            }
        }
    }
    best
}

fn first_of(a: Px, b: Px) -> Px {
    if a[1] < b[1] || (a[1] == b[1] && a[0] <= b[0]) {
        a
    } else {
        b
    }
}

/// buildRoadNetwork (roadNetworkSteps drained).
pub fn build_road_network(p: &NetIn) -> Network {
    let d = p.dials;
    let n = MAP_W * MAP_H;
    let mut roads = vec![0u8; n];
    let mut tracks = vec![0u8; n];
    let road_nodes: Vec<&NetLoc> = p.locations.iter().filter(|l| is_road_type(l.ty) && in_map(l.x, l.y)).collect();
    let track_nodes: Vec<&NetLoc> = p.locations.iter().filter(|l| is_track_type(l.ty) && in_map(l.x, l.y)).collect();
    let rp: Vec<Px> = road_nodes.iter().map(|l| [l.x, l.y]).collect();
    let tp: Vec<Px> = track_nodes.iter().map(|l| [l.x, l.y]).collect();
    let mut occupied = vec![0u8; n];
    for l in p.locations {
        if in_map(l.x, l.y) && !is_road_type(l.ty) {
            occupied[at(l.x, l.y)] = 1;
        }
    }
    for o in p.obstacles {
        if in_map(o[0], o[1]) {
            occupied[at(o[0], o[1])] = 1;
        }
    }
    let owned = |q: Px| p.owns.is_none_or(|f| f(q[0], q[1]));
    let component = land_components(p.is_water);
    let same_land = |a: Px, b: Px| component[at(a[0], a[1])] == component[at(b[0], b[1])];
    let mut towns = vec![0u8; n];
    for q in &rp {
        towns[at(q[0], q[1])] = 1;
    }

    let mut edges: IndexMap<(usize, usize), ()> = IndexMap::new();
    let mut add_edge = |i: usize, j: usize| {
        if i != j {
            edges.insert((i.min(j), i.max(j)), ());
        }
    };
    let road_near = nearest_within(&rp, d.road_reach, d.neighbours);
    let mut near = HashSet::new();
    for (i, list) in road_near.iter().enumerate() {
        for &(j, _) in list {
            near.insert((i.min(j), i.max(j)));
            if owned(first_of(rp[i], rp[j])) {
                add_edge(i, j);
            }
        }
    }
    let tree = if p.owns.is_some() { prim_edges(&rp) } else { kruskal(&rp) };
    for (i, j) in tree {
        if !near.contains(&(i.min(j), i.max(j))) && (owned(rp[i]) || owned(rp[j])) {
            add_edge(i, j);
        }
    }
    let mut routed: Vec<(usize, usize)> = edges.keys().copied().collect();
    routed.sort_by(|a, b| dist(rp[a.0], rp[a.1]).total_cmp(&dist(rp[b.0], rp[b.1])));

    let mut stats =
        NetStats { road_nodes: rp.len(), track_nodes: tp.len(), road_edges: routed.len(), ..NetStats::default() };
    if p.trunks.is_some() {
        stats.trunk_legs = Some(0);
        stats.trunk_path = Some(Vec::new());
    }
    let end_of = |l: &NetLoc| PairEnd { x: l.x, y: l.y, region: l.region, name: l.name.clone() };
    let bare = |q: Px| PairEnd { x: q[0], y: q[1], region: None, name: None };
    let miss = |stats: &mut NetStats, a: PairEnd, b: PairEnd| {
        stats.unrouted += 1;
        stats.unrouted_pairs.push([a, b]);
    };
    for &(i, j) in &routed {
        if !same_land(rp[i], rp[j]) {
            stats.islands += 1;
            miss(&mut stats, end_of(road_nodes[i]), end_of(road_nodes[j]));
            continue;
        }
        let o = RouteOpts {
            height_at: p.height_at,
            is_water: p.is_water,
            existing: &roads,
            d,
            stop_on: None,
            stop_if: None,
            blocked: Some(&occupied),
            merge_near: d.merge_near,
            towns: Some(&towns),
            terrain: p.terrain,
        };
        match route(rp[i], rp[j], &o) {
            Some(path) => stamp(&mut roads, &path),
            None => miss(&mut stats, end_of(road_nodes[i]), end_of(road_nodes[j])),
        }
    }
    for &[a, b] in p.trunks.unwrap_or(&[]) {
        if !in_map(a[0], a[1]) || !in_map(b[0], b[1]) || !owned(first_of(a, b)) {
            continue;
        }
        if !same_land(a, b) {
            stats.islands += 1;
            miss(&mut stats, bare(a), bare(b));
            continue;
        }
        let o = RouteOpts {
            height_at: p.height_at,
            is_water: p.is_water,
            existing: &roads,
            d,
            stop_on: None,
            stop_if: None,
            blocked: Some(&occupied),
            merge_near: 0.0,
            towns: Some(&towns),
            terrain: p.terrain,
        };
        match route(a, b, &o) {
            Some(path) => {
                stamp(&mut roads, &path);
                *stats.trunk_legs.get_or_insert(0) += 1;
                let tp = stats.trunk_path.get_or_insert_with(Vec::new);
                for q in &path {
                    tp.extend_from_slice(q);
                }
            }
            None => miss(&mut stats, bare(a), bare(b)),
        }
    }

    let mut paths = roads.clone();
    let mut track_blocked = occupied.clone();
    let mut track_towns = vec![0u8; n];
    for t in &tp {
        track_blocked[at(t[0], t[1])] = 0;
        track_towns[at(t[0], t[1])] = 1;
    }
    let mut links: Vec<(usize, usize, f64)> = Vec::new();
    let track_near = nearest_within(&tp, d.track_link, d.track_neighbours);
    for (i, list) in track_near.iter().enumerate() {
        for &(j, dd) in list {
            if owned(first_of(tp[i], tp[j])) {
                links.push((i.min(j), i.max(j), dd));
            }
        }
    }
    links.sort_by(|a, b| a.2.total_cmp(&b.2));
    let mut seen = HashSet::new();
    for &(i, j, _) in &links {
        if !seen.insert((i, j)) {
            continue;
        }
        let (a, b) = (tp[i], tp[j]);
        let path = {
            let snap = &paths;
            let stop_if = |x: i32, y: i32, h: usize| {
                hypot2(f64::from(x - b[0]), f64::from(y - b[1])) < hypot2(f64::from(x - a[0]), f64::from(y - a[1]))
                    && wide_enough(snap[at(x, y)], DIR_DELTA[(h + 4) % 8].0, d.join_angle)
            };
            let o = RouteOpts {
                height_at: p.height_at,
                is_water: p.is_water,
                existing: snap,
                d,
                stop_on: Some(snap),
                stop_if: Some(&stop_if),
                blocked: Some(&track_blocked),
                merge_near: 0.0,
                towns: Some(&track_towns),
                terrain: p.terrain,
            };
            route(a, b, &o)
        };
        if let Some(path) = path {
            stamp(&mut tracks, &path);
            stamp(&mut paths, &path);
            stats.track_links += 1;
        }
    }
    for (k, &t) in tp.iter().enumerate() {
        if !owned(t) {
            continue;
        }
        let Some(best) = nearest_path(&paths, t, d.track_reach) else { continue };
        if paths[at(t[0], t[1])] != 0 {
            continue;
        }
        let path = {
            let o = RouteOpts {
                height_at: p.height_at,
                is_water: p.is_water,
                existing: &paths,
                d,
                stop_on: Some(&paths),
                stop_if: None,
                blocked: Some(&track_blocked),
                merge_near: 0.0,
                towns: Some(&track_towns),
                terrain: p.terrain,
            };
            route(t, best, &o)
        };
        match path {
            Some(path) => {
                stamp(&mut tracks, &path);
                stamp(&mut paths, &path);
                stats.track_edges += 1;
            }
            None => miss(
                &mut stats,
                end_of(track_nodes[k]),
                PairEnd { x: best[0], y: best[1], region: track_nodes[k].region, name: None },
            ),
        }
    }
    Network { roads, tracks, stats }
}
