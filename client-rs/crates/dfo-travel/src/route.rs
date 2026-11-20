//! The road planner (src/systems/travel/travelRoute.js) and the painted curves its legs walk past the Bay
//! (src/systems/travel/roadLine.js, src/world/road/roadCurves.js): A* over the map's pixels, 8-connected, a road step
//! 1, a track 1.6, the open ground 3.5 (x sqrt 2 on a diagonal); with a boat, the crossing's three layers (ashore,
//! afloat, ashore with the boat left). Then the legs a journey walks, the drawn route's points, and the small laws the
//! host asks (the join to a road, the road's share, a dry line, a sea route pulled taut).
//!
//! The roads past the Bay (the installed layer, `pathsBeyond`), its land's pieces (src/systems/travel/landPieces.js), the sea lanes
//! (planSeaLanes, shoreLanes) and the sea legs' kernel mend are not ported: a plan here runs as the JS runs with none of
//! them installed.
#![allow(clippy::neg_cmp_op_on_partial_ord)] // a NaN fails every comparison, as it does in the JS

use std::collections::{HashMap, HashSet};

use serde::Serialize;

use crate::js;
use crate::js::JsMath;
use crate::travel::Pixel;
use crate::world::in_bay;

/// The map's width and height in pixels.
pub const MAP_W: i64 = 1000;
pub const MAP_H: i64 = 500;
/// A pixel's native units.
pub const MP_WORLD_UNITS: f64 = 32768.0;

/// The step costs: road, track, open.
pub const ROUTE_COST_ROAD: f64 = 1.0;
pub const ROUTE_COST_TRACK: f64 = 1.6;
pub const ROUTE_COST_OPEN: f64 = 3.5;
/// A crossing's costs: a step sailed, one into water by land, the launch's or landfall's own.
pub const SEA_COST_SEA: f64 = 1.2;
pub const SEA_COST_COAST: f64 = 1.5;
pub const SEA_COST_SHORE: f64 = 6.0;
/// A byte over this stands over the sea (SCALED_OCEAN_ELEVATION / BASE_HEIGHT_SCALE, floored).
pub const DEEP_BYTE: i64 = 3;
/// The kinds a crossing's steps are.
pub const SEA_KINDS: [&str; 3] = ["sea", "embark", "landfall"];
/// A booked voyage comes ashore only this near its goal.
pub const VOYAGE_LANDFALL_PX: i64 = 3;
pub const TV_MOUNTAIN_CLIMATE: i64 = 226;
pub const TV_STEEP_RISE: i64 = 16;
/// The search's boxes about the two ends, widened in turn.
pub const ROUTE_MARGINS: [i64; 4] = [6, 20, 60, MAP_W];
pub const ROUTE_MAX_EXPANSIONS: f64 = 200000.0;
pub const PLAN_YIELD_CELLS: u64 = 1024;
pub const BEYOND_MAX_EXPANSIONS: f64 = 100000.0;
pub const BEYOND_MARGIN: i64 = 240;
pub const BEYOND_GREED: f64 = 3.0;
pub const BY_ROAD_SEEK: i64 = 96;
pub const ROAD_END_SLACK: i64 = 2;
pub const ROAD_PIECE_CAP: usize = 8192;
/// The Eltheric Ocean's box, map pixels (x0..x1, y0..y1, ends exclusive).
pub const ETHER_BOX: (i64, i64, i64, i64) = (64, 8128, -7680, -2688);

/// The most states one search allocates: past it the box is refused rather than allocated.
pub const MAX_SEARCH_CELLS: usize = 1 << 27;

const ASHORE: usize = 0;
const AFLOAT: usize = 1;
const LEFT: usize = 2;
const SQRT2: f64 = std::f64::consts::SQRT_2;

/// The compass: [bit, dx, dy] N, NE, E, SE, S, SW, W, NW (map y south).
pub const DIR_DELTA: [(u8, i64, i64); 8] =
    [(128, 0, -1), (64, 1, -1), (32, 1, 0), (16, 1, 1), (8, 0, 1), (4, -1, 1), (2, -1, 0), (1, -1, -1)];
const KIND_NAMES: [&str; 3] = ["road", "track", "open"];
const STEP_NAMES: [&str; 6] = ["road", "track", "open", "sea", "embark", "landfall"];
const KIND_COST: [f64; 3] = [ROUTE_COST_ROAD, ROUTE_COST_TRACK, ROUTE_COST_OPEN];

/// The edge back: N<->S, NE<->SW, E<->W, SE<->NW (0 for no edge).
pub fn opposite_bit(bit: u8) -> u8 {
    match bit {
        128 => 8,
        64 => 4,
        32 => 2,
        16 => 1,
        8 => 128,
        4 => 64,
        2 => 32,
        1 => 16,
        _ => 0,
    }
}

/// Whether a pixel is in the Eltheric Ocean's box.
pub fn in_ether(x: i64, y: i64) -> bool {
    x >= ETHER_BOX.0 && x < ETHER_BOX.1 && y >= ETHER_BOX.2 && y < ETHER_BOX.3
}

/// A pixel's key past the Bay's table (src/world/arenaRoads.js beyondKey).
pub fn beyond_key(x: i64, y: i64) -> i64 {
    (y + 32768) * 65536 + (x + 32768)
}

/// beyondKey's inverse.
pub fn beyond_pixel(key: i64) -> (i64, i64) {
    ((key % 65536) - 32768, key.div_euclid(65536) - 32768)
}

/// Whether an open step is refused: never (the mountains are walkable on foot).
pub fn open_step_blocked(_ax: i64, _ay: i64, _bx: i64, _by: i64, _leaving: bool) -> bool {
    false
}

fn byte(a: Option<&[u8]>, i: i64) -> u8 {
    a.and_then(|a| usize::try_from(i).ok().and_then(|i| a.get(i))).copied().unwrap_or(0)
}

fn edge_kind_at(a: i64, b: i64, bit: u8, roads: Option<&[u8]>, tracks: Option<&[u8]>) -> usize {
    let back = opposite_bit(bit);
    if byte(roads, a) & bit != 0 && byte(roads, b) & back != 0 {
        return 0;
    }
    if byte(tracks, a) & bit != 0 && byte(tracks, b) & back != 0 {
        return 1;
    }
    2
}

/// What a step from cell `a` to cell `b` through edge `bit` walks on: "road", "track" or "open".
pub fn edge_kind(a: i64, b: i64, bit: u8, roads: Option<&[u8]>, tracks: Option<&[u8]>) -> &'static str {
    KIND_NAMES[edge_kind_at(a, b, bit, roads, tracks)]
}

/// The planner's grid: its size, its roads and tracks, its water.
#[derive(Clone, Copy)]
pub struct Grid<'a> {
    pub width: i64,
    pub height: i64,
    pub roads: Option<&'a [u8]>,
    pub tracks: Option<&'a [u8]>,
    pub is_water: &'a dyn Fn(i64, i64) -> bool,
}

impl Grid<'_> {
    fn off(&self, x: i64, y: i64) -> bool {
        x < 0 || y < 0 || x >= self.width || y >= self.height
    }
    fn paved_step(&self, ax: i64, ay: i64, bx: i64, by: i64, bit: u8) -> bool {
        if self.roads.is_none() || self.off(ax, ay) || self.off(bx, by) {
            return false;
        }
        edge_kind_at(ay * self.width + ax, by * self.width + bx, bit, self.roads, None) == 0
    }
    fn path_kind(&self, ax: i64, ay: i64, bx: i64, by: i64, bit: u8) -> usize {
        if self.off(ax, ay) || self.off(bx, by) {
            2
        } else {
            edge_kind_at(ay * self.width + ax, by * self.width + bx, bit, self.roads, self.tracks)
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn step_kind(
        &self,
        ax: i64,
        ay: i64,
        bx: i64,
        by: i64,
        bit: u8,
        open_blocked: Option<&dyn Fn(i64, i64, i64, i64, bool) -> bool>,
        goal: u8,
        leaving: bool,
    ) -> i32 {
        let w = self.is_water;
        if goal == 0 && w(bx, by) && !self.paved_step(ax, ay, bx, by, bit) {
            return -1;
        }
        if ax != bx && ay != by && w(bx, ay) && w(ax, by) && !self.paved_step(ax, ay, bx, by, bit) {
            return -1;
        }
        let kind = self.path_kind(ax, ay, bx, by, bit);
        if kind == 2 && goal != 2 && open_blocked.is_some_and(|f| f(ax, ay, bx, by, leaving)) {
            return -1;
        }
        kind as i32
    }
}

/// A binary heap of (priority, value), the open set, ported as the JS orders its ties.
#[derive(Default)]
struct Heap {
    p: Vec<f64>,
    v: Vec<i64>,
}
impl Heap {
    fn len(&self) -> usize {
        self.p.len()
    }
    fn push(&mut self, pri: f64, val: i64) {
        let mut i = self.p.len();
        self.p.push(pri);
        self.v.push(val);
        while i > 0 {
            let j = (i - 1) >> 1;
            if self.p[j] <= pri {
                break;
            }
            self.p[i] = self.p[j];
            self.v[i] = self.v[j];
            i = j;
        }
        self.p[i] = pri;
        self.v[i] = val;
    }
    fn pop(&mut self) -> i64 {
        let top = self.v[0];
        let (Some(lp), Some(lv)) = (self.p.pop(), self.v.pop()) else { return top };
        let n = self.p.len();
        if n > 0 {
            let mut i = 0;
            loop {
                let l = 2 * i + 1;
                let r = l + 1;
                let mut m = i;
                let mut mp = lp;
                if l < n && self.p[l] < mp {
                    m = l;
                    mp = self.p[l];
                }
                if r < n && self.p[r] < mp {
                    m = r;
                }
                if m == i {
                    break;
                }
                self.p[i] = self.p[m];
                self.v[i] = self.v[m];
                i = m;
            }
            self.p[i] = lp;
            self.v[i] = lv;
        }
        top
    }
}

/// A plan: its pixels (both ends included), its cost, and each step's kind.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Plan {
    pub pixels: Vec<Pixel>,
    pub cost: f64,
    pub kinds: Vec<&'static str>,
}

/// A crossing's boat: `start_sea` afloat already, `again` a landfall packs it, `goal_sea` the end is on the water,
/// `voyage` a booked passage.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sea {
    pub start_sea: bool,
    pub again: bool,
    pub goal_sea: bool,
    pub voyage: bool,
}

/// planRoute's options.
#[derive(Clone)]
pub struct PlanOpts<'a> {
    pub grid: Grid<'a>,
    pub margins: Vec<i64>,
    pub max_expansions: f64,
    pub open_blocked: Option<&'a dyn Fn(i64, i64, i64, i64, bool) -> bool>,
    pub goal_exempt: bool,
    pub peak_at: Option<&'a dyn Fn(i64, i64) -> bool>,
    /// No way by land between the two (routeGround's pieces).
    pub apart: Option<&'a dyn Fn(Pixel, Pixel) -> bool>,
    pub sea: Option<Sea>,
    pub end_pad: i64,
    pub cost_law: bool,
}

impl<'a> PlanOpts<'a> {
    /// The defaults over a grid.
    pub fn new(grid: Grid<'a>) -> Self {
        PlanOpts {
            grid,
            margins: ROUTE_MARGINS.to_vec(),
            max_expansions: ROUTE_MAX_EXPANSIONS,
            open_blocked: None,
            goal_exempt: true,
            peak_at: None,
            apart: None,
            sea: None,
            end_pad: 0,
            cost_law: false,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Bounds {
    x0: i64,
    x1: i64,
    y0: i64,
    y1: i64,
}

fn ether_box(ether: bool, b: Bounds) -> Bounds {
    if ether {
        Bounds {
            x0: b.x0.max(ETHER_BOX.0),
            x1: b.x1.min(ETHER_BOX.1 - 1),
            y0: b.y0.max(ETHER_BOX.2),
            y1: b.y1.min(ETHER_BOX.3 - 1),
        }
    } else {
        b
    }
}

/// THE ROUTE from `from` to `to`, both ends included, or `None` when the sea or the search's guard leaves none.
pub fn plan_route(from: Pixel, to: Pixel, o: &PlanOpts) -> Option<Plan> {
    let mut tally = 0u64;
    plan_inner(from, to, o, &mut tally)
}

fn plan_inner(from: Pixel, to: Pixel, o: &PlanOpts, tally: &mut u64) -> Option<Plan> {
    if in_ether(from.x, from.y) != in_ether(to.x, to.y) {
        return None;
    }
    let g = &o.grid;
    let (width, height) = (g.width, g.height);
    let sea = o.sea;
    let ether = in_ether(from.x, from.y);
    if from == to && !sea.is_some_and(|s| s.start_sea != s.goal_sea) {
        return Some(Plan { pixels: vec![from], cost: 0.0, kinds: vec![] });
    }
    let off_table = |p: Pixel| p.x < 0 || p.y < 0 || p.x >= width || p.y >= height;
    let pad_of = |p: Pixel| if off_table(p) { o.end_pad } else { 0 };
    let bounds = Bounds {
        x0: 0.min(from.x - pad_of(from)).min(to.x - pad_of(to)),
        x1: (width - 1).max(from.x + pad_of(from)).max(to.x + pad_of(to)),
        y0: 0.min(from.y - pad_of(from)).min(to.y - pad_of(to)),
        y1: (height - 1).max(from.y + pad_of(from)).max(to.y + pad_of(to)),
    };
    let past = off_table(from) || off_table(to);
    let spent = *tally;
    let has_net = g.roads.is_some() || g.tracks.is_some();
    let ends = if has_net && !o.cost_law { Some(road_ends(from, to, g, tally)) } else { None };
    let end_leg = ends.as_ref().filter(|e| e.strict);
    let end_leg_fn = |ax: i64, ay: i64, bx: i64, by: i64| -> bool {
        let Some(e) = end_leg else { return true };
        let near = |p: Pixel, r: f64| {
            ((ax - p.x).abs().max((ay - p.y).abs()).max((bx - p.x).abs()).max((by - p.y).abs()) as f64) <= r
        };
        near(from, e.f)
            || near(to, e.t)
            || (e.bridges.contains(&beyond_key(ax, ay)) && e.bridges.contains(&beyond_key(bx, by)))
    };
    let reach_of = |margin: i64| {
        let b = if past {
            let lo = |p: Pixel, v: i64| if off_table(p) { v - margin } else { i64::MAX };
            let hi = |p: Pixel, v: i64| if off_table(p) { v + margin } else { i64::MIN };
            Bounds {
                x0: bounds.x0.min(lo(from, from.x)).min(lo(to, to.x)),
                x1: bounds.x1.max(hi(from, from.x)).max(hi(to, to.x)),
                y0: bounds.y0.min(lo(from, from.y)).min(lo(to, to.y)),
                y1: bounds.y1.max(hi(from, from.y)).max(hi(to, to.y)),
            }
        } else {
            bounds
        };
        ether_box(ether, b)
    };
    let h_cost = if past && !has_net && sea.is_none() { ROUTE_COST_OPEN } else { ROUTE_COST_ROAD };
    let search_with = |reach: Bounds, margin: i64, max: f64, h_cost: f64, tally: &mut u64| {
        search(
            from,
            to,
            &Search {
                grid: g,
                bounds: reach,
                margin,
                max_expansions: max,
                open_blocked: o.open_blocked,
                goal_exempt: o.goal_exempt,
                peak_at: o.peak_at,
                sea,
                h_cost,
                end_leg: if end_leg.is_some() { Some(&end_leg_fn) } else { None },
            },
            tally,
        )
    };
    let mut best: Option<Plan> = None;
    let mut boxed: Option<Bounds> = None;
    let mut asked = false;
    for &rung in &o.margins {
        let margin = if past { rung.min(BEYOND_MARGIN) } else { rung };
        let reach = reach_of(margin);
        let key = Bounds {
            x0: reach.x0.max(from.x.min(to.x) - margin),
            x1: reach.x1.min(from.x.max(to.x) + margin),
            y0: reach.y0.max(from.y.min(to.y) - margin),
            y1: reach.y1.min(from.y.max(to.y) + margin),
        };
        if boxed == Some(key) {
            continue;
        }
        if boxed.is_some() && best.is_none() && !asked && sea.is_none() {
            if let Some(apart) = o.apart {
                asked = true;
                if apart(from, to) {
                    return None;
                }
            }
        }
        boxed = Some(key);
        let cap = if key == bounds { f64::INFINITY } else { o.max_expansions };
        let left = if past { cap.js_min(BEYOND_MAX_EXPANSIONS - (*tally - spent) as f64) } else { cap };
        if left <= 0.0 {
            break;
        }
        let r = search_with(reach, margin, left, h_cost, tally);
        if let Some(r) = r {
            if best.as_ref().is_none_or(|b| r.cost <= b.cost) {
                best = Some(r);
            }
        }
        if best.as_ref().is_some_and(|b| b.cost <= (2 * (margin + 1)) as f64 * ROUTE_COST_ROAD) {
            return best;
        }
    }
    if best.is_none() && end_leg.is_some() {
        let mut o2 = o.clone();
        o2.cost_law = true;
        return plan_inner(from, to, &o2, tally);
    }
    if best.is_none() && past && has_net && sea.is_none() {
        let mut o2 = o.clone();
        o2.grid.roads = None;
        o2.grid.tracks = None;
        return plan_inner(from, to, &o2, tally);
    }
    if best.is_none() && past && !has_net && sea.is_none() && (*tally - spent) as f64 >= BEYOND_MAX_EXPANSIONS {
        return search_with(
            reach_of(BEYOND_MARGIN),
            BEYOND_MARGIN,
            BEYOND_MAX_EXPANSIONS,
            BEYOND_GREED * ROUTE_COST_OPEN,
            tally,
        );
    }
    best
}

/// roadEndsSteps' answer: the rings about each end, the gaps' crossings (keys), and whether the plan keeps to the roads.
#[derive(Clone, Debug, PartialEq)]
pub struct RoadEnds {
    pub f: f64,
    pub t: f64,
    pub bridges: HashSet<i64>,
    pub strict: bool,
}

struct Side {
    seen: HashSet<i64>,
    q: Vec<(i64, i64)>,
    head: usize,
    gap: Option<Gap>,
}
struct Gap {
    dist: HashMap<i64, f64>,
    parent: HashMap<i64, i64>,
    open: Heap,
    fed: usize,
}

/// ROAD-FOLLOW: whether the roads join the two ends, each end's own leg, and the gaps crossed over the land.
pub fn road_ends(from: Pixel, to: Pixel, g: &Grid, tally: &mut u64) -> RoadEnds {
    let (width, height) = (g.width, g.height);
    let at = |x: i64, y: i64| -> u8 {
        if x >= 0 && y >= 0 && x < width && y < height {
            byte(g.roads, y * width + x) | byte(g.tracks, y * width + x)
        } else {
            0
        }
    };
    let ring_of = |p: Pixel| -> i64 {
        for r in 0..=BY_ROAD_SEEK {
            for dy in -r..=r {
                let step = if dy.abs() == r { 1 } else { 2 * r };
                let mut dx = -r;
                while dx <= r {
                    if at(p.x + dx, p.y + dy) != 0 {
                        return r;
                    }
                    dx += step.max(1);
                }
            }
        }
        -1
    };
    let leg = |r: i64| -> f64 {
        if r < 0 {
            f64::INFINITY
        } else if r == 0 {
            0.0
        } else {
            (r + ROAD_END_SLACK) as f64
        }
    };
    let (rf, rt) = (ring_of(from), ring_of(to));
    let (f, t) = (leg(rf), leg(rt));
    let mut bridges = HashSet::new();
    if rf < 0 || rt < 0 {
        return RoadEnds { f, t, bridges, strict: false };
    }
    let mut sides: Vec<Side> = [(from, f as i64), (to, t as i64)]
        .iter()
        .map(|&(p, l)| {
            let mut seen = HashSet::new();
            let mut q = Vec::new();
            for y in p.y - l..=p.y + l {
                for x in p.x - l..=p.x + l {
                    if at(x, y) != 0 {
                        seen.insert(beyond_key(x, y));
                        q.push((x, y));
                    }
                }
            }
            Side { seen, q, head: 0, gap: None }
        })
        .collect();
    let mut joined = sides[0].seen.iter().any(|k| sides[1].seen.contains(k));
    while !joined {
        let dry = if sides[0].head == sides[0].q.len() {
            Some(0)
        } else if sides[1].head == sides[1].q.len() {
            Some(1)
        } else {
            None
        };
        if let Some(di) = dry {
            let (lo, hi) = sides.split_at_mut(1);
            let (d, other) = if di == 0 { (&mut lo[0], &hi[0]) } else { (&mut hi[0], &lo[0]) };
            let gp = d.gap.get_or_insert_with(|| Gap {
                dist: HashMap::new(),
                parent: HashMap::new(),
                open: Heap::default(),
                fed: 0,
            });
            for &(x, y) in &d.q[gp.fed..] {
                let k = beyond_key(x, y);
                gp.dist.insert(k, 0.0);
                gp.parent.insert(k, -1);
                gp.open.push(0.0, k);
            }
            gp.fed = d.q.len();
            let mut found = -1;
            while gp.open.len() > 0 && found < 0 {
                let dk = gp.open.p[0];
                let k = gp.open.pop();
                if gp.dist.get(&k).is_none_or(|&v| dk != v) || dk > BY_ROAD_SEEK as f64 {
                    continue;
                }
                let (x, y) = beyond_pixel(k);
                if at(x, y) != 0 && !d.seen.contains(&k) {
                    found = k;
                    break;
                }
                *tally += 1;
                for &(_, dx, dy) in &DIR_DELTA {
                    let (nx, ny) = (x + dx, y + dy);
                    let nk = beyond_key(nx, ny);
                    let diag = dx != 0 && dy != 0;
                    let nd = dk + if diag { SQRT2 } else { 1.0 };
                    let w = g.is_water;
                    if gp.dist.get(&nk).copied().unwrap_or(f64::INFINITY) <= nd
                        || w(nx, ny)
                        || (diag && w(nx, y) && w(x, ny))
                    {
                        continue;
                    }
                    gp.dist.insert(nk, nd);
                    gp.parent.insert(nk, k);
                    gp.open.push(nd, nk);
                }
            }
            if found < 0 {
                return RoadEnds { f, t, bridges, strict: false };
            }
            let mut k = found;
            while k != -1 {
                bridges.insert(k);
                k = gp.parent.get(&k).copied().unwrap_or(-1);
            }
            if other.seen.contains(&found) {
                joined = true;
            }
            d.seen.insert(found);
            d.q.push(beyond_pixel(found));
            continue;
        }
        let (na, nb) = (sides[0].seen.len(), sides[1].seen.len());
        if na >= ROAD_PIECE_CAP && nb >= ROAD_PIECE_CAP {
            break;
        }
        let si = if na >= ROAD_PIECE_CAP || (nb < ROAD_PIECE_CAP && nb < na) { 1 } else { 0 };
        let (lo, hi) = sides.split_at_mut(1);
        let (s, other) = if si == 0 { (&mut lo[0], &hi[0]) } else { (&mut hi[0], &lo[0]) };
        let (x, y) = s.q[s.head];
        s.head += 1;
        *tally += 1;
        for &(bit, dx, dy) in &DIR_DELTA {
            if joined {
                break;
            }
            let (nx, ny) = (x + dx, y + dy);
            let k = beyond_key(nx, ny);
            if s.seen.contains(&k) || g.path_kind(x, y, nx, ny, bit) == 2 {
                continue;
            }
            if other.seen.contains(&k) {
                joined = true;
            }
            s.seen.insert(k);
            s.q.push((nx, ny));
        }
    }
    RoadEnds { f, t, bridges, strict: true }
}

struct Search<'a, 'b> {
    grid: &'b Grid<'a>,
    bounds: Bounds,
    margin: i64,
    max_expansions: f64,
    open_blocked: Option<&'a dyn Fn(i64, i64, i64, i64, bool) -> bool>,
    goal_exempt: bool,
    peak_at: Option<&'a dyn Fn(i64, i64) -> bool>,
    sea: Option<Sea>,
    h_cost: f64,
    end_leg: Option<&'b dyn Fn(i64, i64, i64, i64) -> bool>,
}

fn nearest_dry(p: Pixel, is_water: &dyn Fn(i64, i64) -> bool) -> Option<Pixel> {
    for r in 1..=VOYAGE_LANDFALL_PX {
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs().max(dy.abs()) == r && !is_water(p.x + dx, p.y + dy) {
                    return Some(Pixel { x: p.x + dx, y: p.y + dy });
                }
            }
        }
    }
    None
}

fn search(from: Pixel, to: Pixel, s: &Search, tally: &mut u64) -> Option<Plan> {
    let g = s.grid;
    let is_water = g.is_water;
    let x0 = s.bounds.x0.max(from.x.min(to.x) - s.margin);
    let x1 = s.bounds.x1.min(from.x.max(to.x) + s.margin);
    let y0 = s.bounds.y0.max(from.y.min(to.y) - s.margin);
    let y1 = s.bounds.y1.min(from.y.max(to.y) + s.margin);
    let bw = x1 - x0 + 1;
    let bh = y1 - y0 + 1;
    if bw <= 0 || bh <= 0 {
        return None;
    }
    let local = |x: i64, y: i64| (y - y0) * bw + (x - x0);
    let cells = bw.checked_mul(bh)?;
    let layers = if s.sea.is_some() { 3 } else { 1 };
    let total = usize::try_from(cells.checked_mul(layers)?).ok()?;
    if total > MAX_SEARCH_CELLS {
        return None; // the JS's typed arrays throw (or the page runs out of memory) on such a box
    }
    let mut gs = vec![f64::INFINITY; total];
    let mut came = vec![-1i64; total];
    let mut via = vec![0u8; total];
    let mut closed = vec![false; total];
    let h = |x: i64, y: i64| {
        let dx = (x - to.x).abs() as f64;
        let dy = (y - to.y).abs() as f64;
        (dx.max(dy) + (SQRT2 - 1.0) * dx.min(dy)) * s.h_cost
    };
    let goal = local(to.x, to.y);
    let start_cell = local(from.x, from.y);
    let start_layer = match s.sea {
        None => 0,
        Some(sea) if sea.start_sea => AFLOAT,
        Some(_) => ASHORE,
    };
    let sea_goal = s.sea.is_some_and(|x| x.goal_sea);
    let goal_ok = |layer: usize| match s.sea {
        None => true,
        Some(_) if sea_goal => layer == AFLOAT,
        Some(_) => layer != AFLOAT,
    };
    let goal_isle = s.sea.is_some() && !sea_goal && is_water(to.x, to.y) && nearest_dry(to, is_water).is_none();
    let near_land = |x: i64, y: i64| DIR_DELTA.iter().any(|&(_, dx, dy)| !is_water(x + dx, y + dy));
    let mine: Option<Vec<bool>> = match (s.open_blocked, s.peak_at) {
        (Some(_), Some(peak)) if peak(from.x, from.y) => {
            let mut m = vec![false; usize::try_from(cells).ok()?];
            let mut fill = Vec::new();
            if start_cell >= 0 && start_cell < cells {
                m[start_cell as usize] = true;
                fill.push(start_cell);
            }
            while let Some(c) = fill.pop() {
                let (cx, cy) = (x0 + c % bw, y0 + c / bw);
                for &(_, dx, dy) in &DIR_DELTA {
                    let (nx, ny) = (cx + dx, cy + dy);
                    if nx < x0 || nx > x1 || ny < y0 || ny > y1 {
                        continue;
                    }
                    let n = local(nx, ny);
                    if !m[n as usize] && peak(nx, ny) {
                        m[n as usize] = true;
                        fill.push(n);
                    }
                }
            }
            Some(m)
        }
        _ => None,
    };
    if start_cell < 0 || start_cell >= cells {
        return None;
    }
    let start = start_layer as i64 * cells + start_cell;
    gs[start as usize] = 0.0;
    let mut open = Heap::default();
    open.push(h(from.x, from.y), start);
    let mut expanded = 0f64;
    let mut reached = -1i64;
    while open.len() > 0 {
        let c = open.pop();
        let cu = c as usize;
        if closed[cu] {
            continue;
        }
        closed[cu] = true;
        let layer = (c / cells) as usize;
        let cell = c - layer as i64 * cells;
        if cell == goal && goal_ok(layer) {
            reached = c;
            break;
        }
        *tally += 1;
        expanded += 1.0;
        if expanded > s.max_expansions {
            return None;
        }
        let (cx, cy) = (x0 + cell % bw, y0 + cell / bw);
        let leaving = mine.as_ref().is_some_and(|m| m[cell as usize]);
        for &(bit, dx, dy) in &DIR_DELTA {
            let (nx, ny) = (cx + dx, cy + dy);
            if nx < x0 || nx > x1 || ny < y0 || ny > y1 {
                continue;
            }
            let n = local(nx, ny);
            let diag = if dx != 0 && dy != 0 { SQRT2 } else { 1.0 };
            let wet = s.sea.is_some() && (is_water(nx, ny) || (sea_goal && n == goal));
            let mut nl = layer;
            let kind_ix: u8;
            let step: f64;
            match s.sea {
                Some(sea) if layer == AFLOAT => {
                    if wet && !(goal_isle && n == goal) {
                        if dx != 0 && dy != 0 && !is_water(cx + dx, cy) && !is_water(cx, cy + dy) {
                            continue;
                        }
                        kind_ix = 3;
                        step = diag * if near_land(nx, ny) { SEA_COST_COAST } else { SEA_COST_SEA };
                    } else {
                        if s.peak_at.is_some_and(|p| p(nx, ny)) && !(n == goal && s.goal_exempt) {
                            continue;
                        }
                        if sea.voyage && (nx - to.x).abs().max((ny - to.y).abs()) > VOYAGE_LANDFALL_PX {
                            continue;
                        }
                        nl = if sea.again { ASHORE } else { LEFT };
                        kind_ix = 5;
                        step = diag * ROUTE_COST_OPEN + SEA_COST_SHORE;
                    }
                }
                _ if wet && ((sea_goal && n == goal) || (n != goal && !g.paved_step(cx, cy, nx, ny, bit))) => {
                    if layer != ASHORE {
                        continue;
                    }
                    nl = AFLOAT;
                    kind_ix = 4;
                    step = diag * SEA_COST_SEA + SEA_COST_SHORE;
                }
                _ => {
                    let gk = if n != goal {
                        0
                    } else if s.goal_exempt {
                        2
                    } else {
                        1
                    };
                    let kind = g.step_kind(cx, cy, nx, ny, bit, s.open_blocked, gk, leaving);
                    if kind < 0 || (kind == 2 && s.end_leg.is_some_and(|e| !e(cx, cy, nx, ny))) {
                        continue;
                    }
                    kind_ix = kind as u8;
                    step = diag * KIND_COST[kind as usize];
                }
            }
            let ns = (nl as i64 * cells + n) as usize;
            if closed[ns] {
                continue;
            }
            let ng = gs[cu] + step;
            if ng < gs[ns] {
                gs[ns] = ng;
                came[ns] = c;
                via[ns] = kind_ix;
                open.push(ng + h(nx, ny), ns as i64);
            }
        }
    }
    if reached < 0 {
        return None;
    }
    let mut pixels = Vec::new();
    let mut kinds = Vec::new();
    let mut c = reached;
    while c != -1 {
        let cell = c % cells;
        pixels.push(Pixel { x: x0 + cell % bw, y: y0 + cell / bw });
        if c != start {
            kinds.push(STEP_NAMES[via[c as usize] as usize]);
        }
        c = came[c as usize];
    }
    pixels.reverse();
    kinds.reverse();
    Some(Plan { pixels, cost: gs[reached as usize], kinds })
}

// ---- the legs ----

/// A leg a journey walks: its pixel, its ground, its own point (`at`, native x/z), a town's ring, and the painted
/// road's points it walks past the Bay (`line`).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Leg {
    pub x: i64,
    pub y: i64,
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<NativePt>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub ring: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<Vec<[f64; 2]>>,
}

/// A native point {x, z}.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct NativePt {
    pub x: f64,
    pub z: f64,
}

/// What a ring is asked about: a step [dx, dy] toward a neighbour, or a native point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RingArg {
    Step(i64, i64),
    Point(NativePt),
}

/// The host's town ring: the points a route through pixel (x, y) walks round its town, or `None`.
pub type RingAt<'a> = &'a dyn Fn(i64, i64, RingArg, RingArg) -> Option<Vec<NativePt>>;
/// The roads' bytes past the Bay: (kind "roads"/"tracks", x, y).
pub type RoadBytes<'a> = &'a dyn Fn(&str, i64, i64) -> u8;

/// THE LEGS a journey walks: a straight run of same-direction steps on the same ground folded into its last pixel,
/// a town's ring walked round, and the painted curves past the Bay (`road_bytes`; none installed reads 0).
pub fn route_legs(
    pixels: &[Pixel],
    kinds: &[&str],
    ring_at: Option<RingAt>,
    start: Option<NativePt>,
    end: Option<NativePt>,
    road_bytes: RoadBytes,
) -> Vec<Leg> {
    let mut legs: Vec<Leg> = Vec::new();
    let mut ix: Vec<i64> = Vec::new();
    let n = pixels.len();
    let kind_at = |i: usize| kinds.get(i).copied();
    let step = |i: usize, j: usize| RingArg::Step(pixels[j].x - pixels[i].x, pixels[j].y - pixels[i].y);
    let end_ring = |i: usize, from: Option<RingArg>, to: Option<RingArg>| -> Vec<NativePt> {
        match (ring_at, from, to) {
            (Some(r), Some(a), Some(b)) => r(pixels[i].x, pixels[i].y, a, b).unwrap_or_default(),
            _ => vec![],
        }
    };
    let leg = |p: Pixel, kind: &str, at: Option<NativePt>, ring: bool| Leg {
        x: p.x,
        y: p.y,
        kind: kind.to_string(),
        at,
        ring,
        line: None,
    };
    if n == 0 {
        return legs;
    }
    let ring_start = if n > 1 && !matches!(kind_at(0), Some("sea" | "landfall")) {
        end_ring(0, start.map(RingArg::Point), Some(step(0, 1)))
    } else {
        vec![]
    };
    let ring_end = if n > 1 && !matches!(kind_at(n - 2), Some("sea" | "embark")) {
        end_ring(n - 1, Some(step(n - 1, n - 2)), end.map(RingArg::Point))
    } else {
        vec![]
    };
    if n == 1 {
        let only = end_ring(0, start.map(RingArg::Point), end.map(RingArg::Point));
        if only.is_empty() {
            return legs;
        }
        let mut out: Vec<Leg> = only.iter().map(|&at| leg(pixels[0], "open", Some(at), true)).collect();
        out.push(leg(pixels[0], "open", end, false));
        return out;
    }
    for &at in &ring_start {
        let k = match kind_at(0) {
            Some("embark") | None => "open",
            Some(k) => k,
        };
        legs.push(leg(pixels[0], k, Some(at), true));
    }
    let afloat = |i: usize| matches!(kind_at(i - 1), Some("sea" | "embark"));
    let rings: Vec<Option<Vec<NativePt>>> = (0..n)
        .map(|i| match ring_at {
            Some(r) if i > 0 && i < n - 1 && !afloat(i) => r(
                pixels[i].x,
                pixels[i].y,
                RingArg::Step(pixels[i - 1].x - pixels[i].x, pixels[i - 1].y - pixels[i].y),
                RingArg::Step(pixels[i + 1].x - pixels[i].x, pixels[i + 1].y - pixels[i].y),
            ),
            _ => None,
        })
        .collect();
    for i in 1..n {
        let (dx, dy) = (pixels[i].x - pixels[i - 1].x, pixels[i].y - pixels[i - 1].y);
        let kind = kind_at(i - 1).unwrap_or("open");
        if let Some(pts) = rings[i].as_ref().filter(|p| !p.is_empty()) {
            for &at in pts {
                legs.push(leg(pixels[i], kind, Some(at), true));
            }
            continue;
        }
        if i == n - 1 && !ring_end.is_empty() {
            for &at in &ring_end {
                legs.push(leg(pixels[i], kind, Some(at), true));
            }
            legs.push(leg(pixels[i], kind, end, false));
            continue;
        }
        let same = i + 1 < n && {
            let next = pixels[i + 1];
            !rings[i + 1].as_ref().is_some_and(|r| !r.is_empty())
                && !(i + 1 == n - 1 && !ring_end.is_empty())
                && next.x - pixels[i].x == dx
                && next.y - pixels[i].y == dy
                && kind_at(i).unwrap_or("open") == kind
        };
        if !same {
            while ix.len() < legs.len() {
                ix.push(-1);
            }
            legs.push(leg(pixels[i], kind, None, false));
            ix.push(i as i64);
        }
    }
    while ix.len() < legs.len() {
        ix.push(-1);
    }
    road_line_legs(&mut legs, &ix, pixels, kinds, road_bytes);
    legs
}

// ---- the painted curves past the Bay (src/world/road/roadCurves.js, src/systems/travel/roadLine.js) ----

/// A pixel's tiles a side.
pub const CURVE_DIM: f64 = 128.0;
/// How finely a curve is cut into straight runs.
pub const CURVE_STEPS: usize = 32;
const MID: f64 = CURVE_DIM / 2.0;
const TILE_UNITS: f64 = MP_WORLD_UNITS / CURVE_DIM;

fn exit_of(bit: u8) -> Option<[f64; 2]> {
    DIR_DELTA.iter().find(|d| d.0 == bit).map(|&(_, dx, dy)| [MID + MID * dx as f64, MID - MID * dy as f64])
}

/// The curves a byte draws in its pixel's tile frame: quadratics `[ax, ay, cx, cy, bx, by]`.
pub fn curves_of(bits: u8) -> Vec<[f64; 6]> {
    let ks: Vec<usize> = (0..8).filter(|&k| bits & DIR_DELTA[k].0 != 0).collect();
    let ex = |k: usize| exit_of(DIR_DELTA[k].0).unwrap_or([MID, MID]);
    let quad = |a: usize, c: usize| {
        let (a, c) = (ex(a), ex(c));
        [a[0], a[1], MID, MID, c[0], c[1]]
    };
    let end = |k: usize| {
        let a = ex(k);
        [a[0], a[1], (a[0] + MID) / 2.0, (a[1] + MID) / 2.0, MID, MID]
    };
    let mut out = Vec::new();
    if ks.len() == 1 {
        out.push(end(ks[0]));
    } else if ks.len() == 2 {
        out.push(quad(ks[0], ks[1]));
    } else if ks.len() > 2 {
        let mut paired = [false; 8];
        for i in 0..ks.len() {
            for j in i + 1..ks.len() {
                let d = ks[i].abs_diff(ks[j]);
                if d.min(8 - d) >= 3 {
                    out.push(quad(ks[i], ks[j]));
                    paired[ks[i]] = true;
                    paired[ks[j]] = true;
                }
            }
        }
        for &k in &ks {
            if !paired[k] {
                out.push(end(k));
            }
        }
    }
    out
}

/// A quadratic's CURVE_STEPS + 1 points.
pub fn curve_polyline(q: &[f64; 6]) -> Vec<[f64; 2]> {
    (0..=CURVE_STEPS)
        .map(|s| {
            let t = s as f64 / CURVE_STEPS as f64;
            let u = 1.0 - t;
            [u * u * q[0] + 2.0 * u * t * q[2] + t * t * q[4], u * u * q[1] + 2.0 * u * t * q[3] + t * t * q[5]]
        })
        .collect()
}

/// The curve a byte draws through its pixel from edge `in_bit` to edge `out_bit`, tile frame, or `None`.
pub fn curve_through(bits: u8, in_bit: u8, out_bit: u8) -> Option<Vec<[f64; 2]>> {
    let (a, b) = (exit_of(in_bit)?, exit_of(out_bit)?);
    if in_bit == out_bit {
        return None;
    }
    for q in curves_of(bits) {
        if q[2] != MID || q[3] != MID {
            continue;
        }
        let fwd = q[0] == a[0] && q[1] == a[1] && q[4] == b[0] && q[5] == b[1];
        let back = q[0] == b[0] && q[1] == b[1] && q[4] == a[0] && q[5] == a[1];
        if !fwd && !back {
            continue;
        }
        if q[0] + q[4] == 2.0 * MID && q[1] + q[5] == 2.0 * MID {
            return None;
        }
        let mut pts = curve_polyline(&q);
        if !fwd {
            pts.reverse();
        }
        return Some(pts);
    }
    None
}

/// A point of a pixel's tile frame in native units.
pub fn native_of_tile(px: i64, py: i64, tx: f64, ty: f64) -> [f64; 2] {
    [px as f64 * MP_WORLD_UNITS + tx * TILE_UNITS, (MAP_H - 1 - py) as f64 * MP_WORLD_UNITS + ty * TILE_UNITS]
}

fn step_bit(a: Pixel, b: Pixel) -> u8 {
    DIR_DELTA.iter().find(|d| d.1 == b.x - a.x && d.2 == b.y - a.y).map_or(0, |d| d.0)
}

/// The curve a route walks through its pixel `i` past the Bay, native, or `None`.
pub fn route_curve_at(pixels: &[Pixel], kinds: &[&str], i: usize, byte_at: RoadBytes) -> Option<Vec<[f64; 2]>> {
    if i == 0 || i + 1 >= pixels.len() {
        return None;
    }
    let painted = |k: Option<&&str>| matches!(k.copied(), Some("road" | "track"));
    let (a, b) = (kinds.get(i - 1), kinds.get(i));
    if !painted(a) || !painted(b) {
        return None;
    }
    let (a, b) = (*a?, *b?);
    let p = pixels[i];
    if in_bay(p.x as f64, p.y as f64) {
        return None;
    }
    let (in_bit, out_bit) = (step_bit(p, pixels[i - 1]), step_bit(p, pixels[i + 1]));
    let mut order: Vec<&str> = Vec::new();
    for k in [a, b, if a == "road" { "track" } else { "road" }] {
        if !order.contains(&k) {
            order.push(k);
        }
    }
    for kind in order {
        let bits = byte_at(if kind == "road" { "roads" } else { "tracks" }, p.x, p.y);
        if bits & in_bit != 0 && bits & out_bit != 0 {
            if let Some(tiles) = curve_through(bits, in_bit, out_bit) {
                return Some(tiles.iter().map(|&[tx, ty]| native_of_tile(p.x, p.y, tx, ty)).collect());
            }
        }
    }
    None
}

/// The painted lines the legs walk: each road or track leg whose run turns on a curve takes `line`.
pub fn road_line_legs(legs: &mut [Leg], ix: &[i64], pixels: &[Pixel], kinds: &[&str], byte_at: RoadBytes) {
    let half = CURVE_STEPS / 2;
    let mut behind: Option<Vec<[f64; 2]>> = None;
    for (k, leg) in legs.iter_mut().enumerate() {
        let i = ix.get(k).copied().unwrap_or(-1);
        let plain = i >= 0 && leg.at.is_none() && !leg.ring && (leg.kind == "road" || leg.kind == "track");
        if !plain {
            behind = None;
            continue;
        }
        let curve = route_curve_at(pixels, kinds, i as usize, byte_at);
        if behind.is_some() || curve.is_some() {
            let p = pixels[i as usize];
            let mut line: Vec<[f64; 2]> = behind.as_ref().map(|b| b[1..].to_vec()).unwrap_or_default();
            match &curve {
                Some(c) => line.extend_from_slice(&c[..=half]),
                None => line.push(native_of_tile(p.x, p.y, MID, MID)),
            }
            let kept: Vec<[f64; 2]> = line
                .iter()
                .enumerate()
                .filter(|&(j, q)| j == 0 || q[0] != line[j - 1][0] || q[1] != line[j - 1][1])
                .map(|(_, &q)| q)
                .collect();
            leg.line = Some(kept);
        }
        behind = curve.map(|c| c[half..].to_vec());
    }
}

// ---- the drawn route and the small laws ----

/// Where a traveller off the road joins it: the nearest point of the run a-b to `me`, clamped to the run.
pub fn join_point(me: NativePt, a: NativePt, b: NativePt) -> NativePt {
    let (dx, dz) = (b.x - a.x, b.z - a.z);
    let l = dx * dx + dz * dz;
    if !(l > 0.0) {
        return a;
    }
    let t = 1f64.js_min(((me.x - a.x) * dx + (me.z - a.z) * dz) / l).js_max(0.0);
    NativePt { x: a.x + dx * t, z: a.z + dz * t }
}

/// A drawn route's point, with the painted road's points before it (`via`).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DrawPt {
    pub p: [f64; 2],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub via: Option<Vec<[f64; 2]>>,
}

/// THE DRAWN ROUTE'S POINTS: the traveller, where each leg but the last aims, the last road's leaving point (`via`),
/// then the journey's end. `centre` a leg's pixel middle, native.
pub fn route_draw_points(
    me: NativePt,
    legs: &[Leg],
    end: NativePt,
    centre: &dyn Fn(&Leg) -> [f64; 2],
    via: Option<NativePt>,
) -> Vec<DrawPt> {
    let on_road = |l: Option<&Leg>, p: [f64; 2]| DrawPt {
        p,
        via: l.and_then(|l| l.line.as_ref()).filter(|line| line.len() > 1).map(|line| line[..line.len() - 1].to_vec()),
    };
    let mut out = vec![DrawPt { p: [me.x, me.z], via: None }];
    let n = legs.len();
    for l in legs.iter().take(n.saturating_sub(1)) {
        out.push(match (l.at, &l.line) {
            (Some(at), _) => DrawPt { p: [at.x, at.z], via: None },
            (None, Some(line)) if !line.is_empty() => on_road(Some(l), line[line.len() - 1]),
            (None, _) => on_road(Some(l), centre(l)),
        });
    }
    if let Some(v) = via {
        out.push(DrawPt { p: [v.x, v.z], via: None });
    }
    let last = legs.last();
    let lead = if via.is_some() || last.is_some_and(|l| l.at.is_some()) { None } else { last };
    out.push(on_road(lead, [end.x, end.z]));
    out
}

/// What a stretch of the way still to walk is: a town's street, the rejoin, or a leg (its index).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WayOf {
    Street,
    Join,
    Leg(i64),
}

/// A route as the forecast reads it: a town's street points, the rejoin, how many legs, the leg walked.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RouteView {
    pub street: Option<Vec<NativePt>>,
    pub join: Option<NativePt>,
    pub legs: Option<usize>,
    pub i: Option<i64>,
}

/// THE WAY STILL TO WALK: from `me`, the street's points from run `seg`, the rejoin, then each leg's point from the
/// one walked. `None` with no route or under two points.
pub fn way_still_to_walk(
    me: NativePt,
    route: Option<&RouteView>,
    seg: f64,
    natives: &[DrawPt],
) -> Option<(Vec<[f64; 2]>, Vec<WayOf>)> {
    let route = route?;
    if natives.len() < 2 {
        return None;
    }
    let mut points = vec![[me.x, me.z]];
    let mut of = Vec::new();
    let skip = js::to_int32(seg).max(0) as usize;
    for q in route.street.as_deref().unwrap_or(&[]).iter().skip(skip) {
        points.push([q.x, q.z]);
        of.push(WayOf::Street);
    }
    if let Some(j) = route.join {
        points.push([j.x, j.z]);
        of.push(WayOf::Join);
    }
    let last = route.legs.unwrap_or(1) as i64 - 1;
    let n = natives.len() as i64;
    let mut k = (n - 1).min(route.i.unwrap_or(0).saturating_add(1));
    // JS throws reading a leg before the first.
    if k < 0 {
        return None;
    }
    while k < n {
        let d = &natives[k as usize];
        for q in d.via.iter().flatten().chain(std::iter::once(&d.p)) {
            points.push(*q);
            of.push(WayOf::Leg((k - 1).min(last)));
        }
        k += 1;
    }
    Some((points, of))
}

/// WHERE A ROUTE'S LAST LEG LEAVES ITS ROAD for the journey's end: a place, its leg's pixel middle; a spot, the road's
/// point nearest it. `None` where the last leg walks no road or has none behind it.
pub fn final_road_via(
    legs: &[Leg],
    end: Option<NativePt>,
    mid: &dyn Fn(&Leg) -> NativePt,
    place: bool,
) -> Option<NativePt> {
    let n = legs.len();
    if n < 2 {
        return None;
    }
    let (last, prev) = (&legs[n - 1], &legs[n - 2]);
    let end = end?;
    if last.at.is_some() || last.ring || (last.kind != "road" && last.kind != "track") {
        return None;
    }
    let b = mid(last);
    let a = prev.at.unwrap_or_else(|| mid(prev));
    Some(if place { b } else { join_point(end, a, b) })
}

/// How much of a route is on a road or a track, 0..1.
pub fn road_share(kinds: &[&str]) -> f64 {
    if kinds.is_empty() {
        return 0.0;
    }
    kinds.iter().filter(|k| **k == "road" || **k == "track").count() as f64 / kinds.len() as f64
}

/// No water pixel on the straight line between two pixels.
pub fn dry_line(a: Pixel, b: Pixel, is_water: &dyn Fn(i64, i64) -> bool) -> bool {
    let n = (b.x - a.x).abs().max((b.y - a.y).abs());
    for s in 1..=n {
        let x = js::round(a.x as f64 + ((b.x - a.x) as f64 * s as f64) / n as f64);
        let y = js::round(a.y as f64 + ((b.y - a.y) as f64 * s as f64) / n as f64);
        if is_water(x as i64, y as i64) {
            return false;
        }
    }
    true
}

/// Does a route put to sea.
pub fn crosses_water(kinds: &[&str]) -> bool {
    kinds.iter().any(|k| SEA_KINDS.contains(k))
}

fn line_steps(a: Pixel, b: Pixel, step: &mut dyn FnMut(i64, i64, i64, i64) -> bool) -> bool {
    let (mut x, mut y) = (a.x, a.y);
    let (dx, dy) = ((b.x - a.x).abs(), (b.y - a.y).abs());
    let sx = if a.x < b.x { 1 } else { -1 };
    let sy = if a.y < b.y { 1 } else { -1 };
    let mut err = dx - dy;
    while x != b.x || y != b.y {
        let e2 = 2 * err;
        let (px, py) = (x, y);
        if e2 > -dy {
            err -= dy;
            x += sx;
        }
        if e2 < dx {
            err += dx;
            y += sy;
        }
        if !step(px, py, x, y) {
            return false;
        }
    }
    true
}

/// SEA-TAUT: a sea route's pixels pulled taut over open water (every pixel of a line and all eight about it water),
/// galloped out then bisected. The ends are kept.
pub fn sea_taut(pixels: &[Pixel], is_water: &dyn Fn(i64, i64) -> bool) -> Vec<Pixel> {
    let n = pixels.len();
    if n < 3 {
        return pixels.to_vec();
    }
    let open = |x: i64, y: i64| (-1..=1).all(|dy| (-1..=1).all(|dx| is_water(x + dx, y + dy)));
    let clear = |a: Pixel, b: Pixel| open(a.x, a.y) && line_steps(a, b, &mut |_, _, qx, qy| open(qx, qy));
    let mut keep = vec![pixels[0]];
    let mut i = 0;
    while i < n - 1 {
        let (mut ok, mut bad, mut step) = (i + 1, n, 1);
        while ok < n - 1 {
            let t = (ok + step).min(n - 1);
            if !clear(pixels[i], pixels[t]) {
                bad = t;
                break;
            }
            ok = t;
            step *= 2;
        }
        while bad - ok > 1 {
            let mid = (ok + bad) >> 1;
            if clear(pixels[i], pixels[mid]) {
                ok = mid;
            } else {
                bad = mid;
            }
        }
        keep.push(pixels[ok]);
        i = ok;
    }
    keep
}
