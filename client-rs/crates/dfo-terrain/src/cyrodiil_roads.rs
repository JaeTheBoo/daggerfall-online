//! Port of src/world/road/cyrodiilRoads.js: Cyrodiil's named roads. The table names each road and the cities it joins
//! in order; the Red Ring Road rings the Imperial City along Lake Rumare's shore, and every other road leaves from the
//! ring's point nearest its first city (or from its first city) and runs city to city. A road is cut into legs no
//! longer than [`LEG_MAX`] along a coarse plan of the land, so each leg's two ends lie in one region's grid; the roads'
//! builder routes each leg at full scale.
//!
//! Also here: the router the coarse plan asks (src/world/road/roadNetwork.js `route` and routeInBox, on the land's law
//! alone: no existing roads, no towns, no stops), as the plan calls it.

use crate::arena_roads::DIR_DELTA;
use crate::roadland::{land_for_routes, land_grain, land_step, RouteLand, VOYAGER_DIALS};
use crate::roads::{MAP_H, MAP_W};
use dfo_js::jsmath::hypot2;
use dfo_js::round;

/// A stop of a road: a city of the continent's geography by name, or a point of the course in picture units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stop {
    City(&'static str),
    Picture(f64, f64),
}

/// One road of the table.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NamedRoad {
    pub name: &'static str,
    pub ring: bool,
    pub from_ring: bool,
    pub stops: &'static [Stop],
}

use Stop::{City, Picture};

/// CYRODIIL_ROADS: each road, the cities it joins in order, and whether it leaves from the ring.
pub const CYRODIIL_ROADS: [NamedRoad; 8] = [
    NamedRoad { name: "Red Ring Road", ring: true, from_ring: false, stops: &[] },
    NamedRoad {
        name: "Gold Road",
        ring: false,
        from_ring: true,
        stops: &[City("Skingrad"), City("Kvatch"), City("Anvil")],
    },
    NamedRoad { name: "Black Road", ring: false, from_ring: true, stops: &[City("Chorrol")] },
    NamedRoad { name: "Silver Road", ring: false, from_ring: true, stops: &[City("Bruma")] },
    // to the Silver Road below Bruma: routed after it, it takes its last stretch
    NamedRoad { name: "Orange Road", ring: false, from_ring: false, stops: &[City("Chorrol"), City("Bruma")] },
    NamedRoad { name: "Blue Road", ring: false, from_ring: true, stops: &[City("Cheydinhal")] },
    // the Niben's east bank
    NamedRoad { name: "Yellow Road", ring: false, from_ring: true, stops: &[Picture(191.0, 106.0), City("Leyawiin")] },
    NamedRoad { name: "Green Road", ring: false, from_ring: true, stops: &[City("Bravil"), City("Leyawiin")] },
];
/// The Red Ring Road's points about the city, clockwise from north.
pub const RING_POINTS: usize = 12;
/// How far past the city's half span (pixels) the ring runs at the least.
pub const RING_GAP: i32 = 3;
/// How far past that a ray from the city looks for the lake's shore.
pub const RING_REACH: i32 = 80;
/// How far short of the water the ring runs, pixels.
pub const RING_SHORE_GAP: i32 = 2;
/// A leg's longest reach, pixels (Chebyshev).
pub const LEG_MAX: i32 = 80;
/// The coarse plan's cell, pixels.
pub const COARSE: i32 = 4;
/// How far, pixels, a coarse plan's box reaches past its two ends.
pub const COARSE_MARGIN: i32 = 96;
/// How far, pixels, a stop off the land is moved to the nearest land.
pub const LEG_SNAP_REACH: i32 = 6;

/// A pixel (world pixels: x east, y south; any pixel of Tamriel).
pub type Px = [i32; 2];
/// A leg, its two ends.
pub type Leg = [Px; 2];

/// The capital's ring as the host resolves it: its centre, its half span and its gates, pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct Ring {
    pub centre: Px,
    pub half: i32,
    pub gates: Vec<Px>,
}

/// A road resolved to pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct SpecRoad {
    pub name: &'static str,
    pub from_ring: bool,
    pub ring: bool,
    pub stops: Vec<Px>,
}

/// cyrodiilTrunkSpec's answer: the ring (None with no capital) and the roads that stand.
#[derive(Clone, Debug, PartialEq)]
pub struct TrunkSpec {
    pub ring: Option<Ring>,
    pub roads: Vec<SpecRoad>,
}

/// cyrodiilTrunkSpec: each road's stops as pixels (`city_at` a city's pixel, `picture_at` a picture point's), and the
/// ring. A road one of whose cities does not stand is cut from that city on; None when no road stands.
pub fn cyrodiil_trunk_spec(
    city_at: impl Fn(&str) -> Option<Px>,
    picture_at: impl Fn(f64, f64) -> [f64; 2],
    capital: Option<&Ring>,
) -> Option<TrunkSpec> {
    let mut roads = Vec::new();
    for r in &CYRODIIL_ROADS {
        let mut stops = Vec::new();
        for s in r.stops {
            let at = match *s {
                City(name) => city_at(name),
                Picture(x, y) => {
                    let p = picture_at(x + 0.5, y + 0.5);
                    Some([p[0].floor() as i32, p[1].floor() as i32])
                }
            };
            let Some(at) = at else { break };
            stops.push(at);
        }
        let skip = if r.ring {
            capital.is_none()
        } else {
            (r.from_ring && capital.is_none()) || stops.len() < if r.from_ring { 1 } else { 2 }
        };
        if skip {
            continue;
        }
        roads.push(SpecRoad { name: r.name, from_ring: r.from_ring, ring: r.ring, stops });
    }
    (!roads.is_empty()).then(|| TrunkSpec { ring: capital.cloned(), roads })
}

/// The nearest pixel within LEG_SNAP_REACH (ring by ring, each ring row then column) that `walkable` takes.
fn snap(p: Px, walkable: &dyn Fn(i32, i32) -> bool) -> Option<Px> {
    if walkable(p[0], p[1]) {
        return Some(p);
    }
    for r in 1..=LEG_SNAP_REACH {
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs().max(dy.abs()) == r && walkable(p[0] + dx, p[1] + dy) {
                    return Some([p[0] + dx, p[1] + dy]);
                }
            }
        }
    }
    None
}

/// Rounded half away from nought, so the ring is as round on its south and west as on its north and east.
fn round_out(v: f64) -> i32 {
    (if v < 0.0 { -round(-v) } else { round(v) }) as i32
}

const H3: f64 = 0.8660254037844386;
/// sin and cos of each twelfth of a turn from north, clockwise, written out so every client has the same.
const RING_UNIT: [[f64; 2]; 12] = [
    [0.0, 1.0],
    [0.5, H3],
    [H3, 0.5],
    [1.0, 0.0],
    [H3, -0.5],
    [0.5, -H3],
    [0.0, -1.0],
    [-0.5, -H3],
    [-H3, -0.5],
    [-1.0, 0.0],
    [-H3, 0.5],
    [-0.5, H3],
];

/// ringPoints: the Red Ring Road's points. On each bearing a ray from the span's half and RING_GAP out; where it meets
/// water within RING_REACH, RING_SHORE_GAP short of it; a bearing that meets none takes the radius between its nearest
/// neighbours that do, by their share of the turn; with no water on any bearing, the ray's start. Each point snapped
/// to land (None with no land in reach).
pub fn ring_points(
    ring: &Ring,
    walkable: &dyn Fn(i32, i32) -> bool,
    wet: &dyn Fn(i32, i32) -> bool,
) -> Vec<Option<Px>> {
    let r0 = ring.half + RING_GAP;
    let on = |k: usize, r: i32| {
        let [sx, sy] = RING_UNIT[k * (12 / RING_POINTS)];
        [ring.centre[0] + round_out(sx * f64::from(r)), ring.centre[1] - round_out(sy * f64::from(r))]
    };
    let shores: Vec<i32> = (0..RING_POINTS)
        .map(|k| {
            (r0..=r0 + RING_REACH)
                .find(|&r| {
                    let [x, y] = on(k, r);
                    wet(x, y)
                })
                .map_or(-1, |r| r0.max(r - RING_SHORE_GAP))
        })
        .collect();
    let any = shores.iter().any(|&s| s >= 0);
    (0..RING_POINTS)
        .map(|k| {
            let mut r = shores[k];
            if r < 0 && !any {
                r = r0;
            } else if r < 0 {
                let (mut a, mut da, mut b, mut db) = (k, 0, k, 0);
                loop {
                    a = (a + RING_POINTS - 1) % RING_POINTS;
                    da += 1;
                    if shores[a] >= 0 {
                        break;
                    }
                }
                loop {
                    b = (b + 1) % RING_POINTS;
                    db += 1;
                    if shores[b] >= 0 {
                        break;
                    }
                }
                r = round(f64::from(shores[a] * db + shores[b] * da) / f64::from(da + db)) as i32;
            }
            snap(on(k, r), walkable)
        })
        .collect()
}

fn cheb(a: Px, b: Px) -> i32 {
    (a[0] - b[0]).abs().max((a[1] - b[1]).abs())
}

/// courseLegs: one road's course between two points as legs: one leg where they lie within LEG_MAX; else the coarse
/// plan cut where it has run LEG_MAX * 3 / 4 from the last cut (each cut snapped to land); with no coarse way at all,
/// the straight way cut as often.
pub fn course_legs(a: Px, b: Px, height_at: &dyn Fn(i32, i32) -> f64, walkable: &dyn Fn(i32, i32) -> bool) -> Vec<Leg> {
    if cheb(a, b) <= LEG_MAX {
        return vec![[a, b]];
    }
    let plan = course_plan(a, b, height_at, walkable, COARSE_MARGIN)
        .or_else(|| course_plan(a, b, height_at, walkable, COARSE_MARGIN * 3));
    let mut legs: Vec<Leg> = Vec::new();
    let step = (LEG_MAX * 3) >> 2;
    let cut = |p: Px, legs: &mut Vec<Leg>| {
        let last = legs.last().map_or(a, |l| l[1]);
        if let Some(at) = snap(p, walkable) {
            if cheb(last, at) != 0 {
                legs.push([last, at]);
            }
        }
    };
    if let Some(plan) = plan {
        for &p in plan.iter().take(plan.len().saturating_sub(1)).skip(1) {
            if cheb(legs.last().map_or(a, |l| l[1]), p) >= step {
                cut(p, &mut legs);
            }
        }
    } else {
        let n = (f64::from(cheb(a, b)) / f64::from(step)).ceil() as i32;
        for k in 1..n {
            let lerp = |i: usize| a[i] + round(f64::from((b[i] - a[i]) * k) / f64::from(n)) as i32;
            cut([lerp(0), lerp(1)], &mut legs);
        }
    }
    let last = legs.last().map_or(a, |l| l[1]);
    legs.push([last, b]);
    legs
}

/// JS's store of a number into a Uint8Array.
fn to_u8(v: f64) -> u8 {
    if v.is_finite() {
        v.trunc().rem_euclid(256.0) as u8
    } else {
        0
    }
}

/// The coarse plan between two points over a box `margin` past them: its cells' centres, or None.
fn course_plan(
    a: Px,
    b: Px,
    height_at: &dyn Fn(i32, i32) -> f64,
    walkable: &dyn Fn(i32, i32) -> bool,
    margin: i32,
) -> Option<Vec<Px>> {
    // BAY-OWN: the coarse plan's grid is the road router's own MAP_W x MAP_H array, its cells about the two ends
    let (mw, mh) = (MAP_W as i32, MAP_H as i32);
    let (x0, y0) = (a[0].min(b[0]) - margin, a[1].min(b[1]) - margin);
    let w = mw.min((f64::from(a[0].max(b[0]) + margin - x0) / f64::from(COARSE)).ceil() as i32 + 1);
    let h = mh.min((f64::from(a[1].max(b[1]) + margin - y0) / f64::from(COARSE)).ceil() as i32 + 1);
    let cell_of = |p: Px| [(w - 1).min((p[0] - x0).div_euclid(COARSE)), (h - 1).min((p[1] - y0).div_euclid(COARSE))];
    let mid = |c: Px| [x0 + c[0] * COARSE + (COARSE >> 1), y0 + c[1] * COARSE + (COARSE >> 1)];
    let n = MAP_W * MAP_H;
    let (mut heights, mut water, mut keep) = (vec![0.0f64; n], vec![0u8; n], vec![0u8; n]);
    for v in 0..mh {
        for u in 0..mw {
            let i = (v * mw + u) as usize;
            if u >= w || v >= h {
                water[i] = 1;
                keep[i] = 1;
                continue;
            }
            let [x, y] = mid([u, v]);
            if walkable(x, y) {
                heights[i] = f64::from(to_u8(height_at(x, y)));
            } else {
                water[i] = 1;
            }
        }
    }
    let (from, to) = (cell_of(a), cell_of(b));
    water[(from[1] * mw + from[0]) as usize] = 0;
    water[(to[1] * mw + to[0]) as usize] = 0;
    // the land's law at the cell's scale: a cell's rise over COARSE pixels
    let mut d = VOYAGER_DIALS;
    d.grade_cost /= f64::from(COARSE * COARSE);
    d.smooth_r = 1;
    let grain = |u: i32, v: i32| {
        let [x, y] = mid([u, v]);
        land_grain(f64::from(x), f64::from(y))
    };
    let land = land_for_routes(&heights, &water, Some(&keep), mw, mh, d, Some(&grain), None);
    let is_water = |u: i32, v: i32| {
        let i = (v * mw + u) as usize;
        water[i] == 1 && land.ford[i] == 0
    };
    route(from, to, &land, &is_water).map(|p| p.into_iter().map(mid).collect())
}

/// ROAD_DIALS' road discount and turn cost (src/world/road/roadNetwork.js).
const ROAD_DISCOUNT: f64 = 0.5;
const TURN_COST: f64 = 0.4;

/// roadNetwork.js `route` on the land's law with no existing roads: routeInBox in boxes 12, 40 and 120 pixels past the
/// two ends, the cheaper kept, a wider box asked while the best costs more than `widen_above` times the straight way.
fn route(from: Px, to: Px, terrain: &RouteLand, is_water: &dyn Fn(i32, i32) -> bool) -> Option<Vec<Px>> {
    let mut best: Option<(Vec<Px>, f32)> = None;
    for margin in [12, 40, 120] {
        if let Some((p, g)) = route_in_box(from, to, terrain, is_water, margin) {
            if best.as_ref().is_none_or(|b| g < b.1) {
                best = Some((p, g));
            }
        }
        if let Some(b) = &best {
            let straight = hypot2(f64::from(to[0] - from[0]), f64::from(to[1] - from[1]));
            if f64::from(b.1) <= terrain.d.widen_above * straight {
                return best.map(|b| b.0);
            }
        }
    }
    best.map(|b| b.0)
}

/// roadNetwork.js MinHeap: a binary heap of (key, value), ties as the JS's sift leaves them.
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

/// routeInBox: A* over (cell, heading), each step the land's law plus the turn's price, no corner cut past water.
/// Answers the path and what it cost (the JS's Float32 g).
fn route_in_box(
    from: Px,
    to: Px,
    terrain: &RouteLand,
    is_water: &dyn Fn(i32, i32) -> bool,
    margin: i32,
) -> Option<(Vec<Px>, f32)> {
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
    let mut closed = vec![0u8; cells * 8];
    let turn_of = |a: usize, b: usize| ((a + 8 - b) % 8).min((b + 8 - a) % 8) as f64;
    let h_scale = ROAD_DISCOUNT * 1f64.min(terrain.d.shore_cost);
    let h = |x: i32, y: i32| hypot2(f64::from(x - to[0]), f64::from(y - to[1])) * h_scale;
    let mut open = MinHeap::default();
    let sc = idx(from[0], from[1]);
    for k in 0..8 {
        g[sc * 8 + k] = 0.0;
        open.push(h(from[0], from[1]), sc * 8 + k);
    }
    let goal = idx(to[0], to[1]);
    let mut end: Option<usize> = None;
    while !open.k.is_empty() {
        let cur = open.pop();
        if closed[cur] != 0 {
            continue;
        }
        closed[cur] = 1;
        let (cell, heading) = (cur / 8, cur % 8);
        let cx = x0 + (cell as i32 % bw);
        let cy = y0 + cell as i32 / bw;
        if cell == goal {
            end = Some(cur);
            break;
        }
        let at_start = cell == sc;
        for (k, &(_, dx, dy)) in DIR_DELTA.iter().enumerate() {
            let (nx, ny) = (cx + dx, cy + dy);
            if nx < x0 || nx > x1 || ny < y0 || ny > y1 {
                continue;
            }
            let ni = idx(nx, ny) * 8 + k;
            if closed[ni] != 0 || is_water(nx, ny) {
                continue;
            }
            if dx != 0 && dy != 0 && (is_water(cx + dx, cy) || is_water(cx, cy + dy)) {
                continue;
            }
            let len = if dx != 0 && dy != 0 { std::f64::consts::SQRT_2 } else { 1.0 };
            let mut cost = land_step(terrain, cx, cy, nx, ny, len);
            if !at_start {
                let t = turn_of(heading, k);
                cost += t * t * TURN_COST;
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

/// The ground the legs are planned on: a pixel's small height, whether a road may stand on it, whether it is water.
pub struct TrunkGround<'a> {
    pub height_at: &'a dyn Fn(i32, i32) -> f64,
    pub walkable: &'a dyn Fn(i32, i32) -> bool,
    pub wet: &'a dyn Fn(i32, i32) -> bool,
}

/// planTrunkLegs: every leg of the named roads in the table's order: the Red Ring Road's (point to point round the
/// city, then each gate to its nearest point), then each road's from its ring point (the one nearest its first stop's
/// bearing) or its first city, stop to stop. A stop with no land in reach ends its road there.
pub fn plan_trunk_legs(spec: Option<&TrunkSpec>, ground: &TrunkGround<'_>) -> Vec<Leg> {
    let Some(spec) = spec else { return Vec::new() };
    let (height_at, walkable) = (ground.height_at, ground.walkable);
    let mut legs = Vec::new();
    let ring = spec.ring.as_ref().map(|r| ring_points(r, walkable, ground.wet)).unwrap_or_default();
    let on_ring: Vec<Px> = ring.into_iter().flatten().collect();
    for road in &spec.roads {
        if road.ring {
            if on_ring.len() > 2 {
                for k in 0..on_ring.len() {
                    legs.extend(course_legs(on_ring[k], on_ring[(k + 1) % on_ring.len()], height_at, walkable));
                }
            }
            for &g in spec.ring.as_ref().map_or(&[][..], |r| &r.gates) {
                let near = on_ring.iter().copied().reduce(|m, p| if cheb(m, g) <= cheb(p, g) { m } else { p });
                if let Some(near) = near {
                    legs.extend(course_legs(g, near, height_at, walkable));
                }
            }
            continue;
        }
        let mut course: Vec<Px> = road.stops.iter().map_while(|&s| snap(s, walkable)).collect();
        if road.from_ring && !course.is_empty() {
            if let Some(c) = spec.ring.as_ref().map(|r| r.centre) {
                let s = course[0];
                let (mut best, mut bc) = (None, f64::NEG_INFINITY);
                for &p in &on_ring {
                    let (ax, ay) = (f64::from(p[0] - c[0]), f64::from(p[1] - c[1]));
                    let (bx, by) = (f64::from(s[0] - c[0]), f64::from(s[1] - c[1]));
                    let q = (ax * ax + ay * ay) * (bx * bx + by * by);
                    let q = if q == 0.0 { 1.0 } else { q };
                    let cos = (ax * bx + ay * by) / q.sqrt();
                    if cos > bc {
                        bc = cos;
                        best = Some(p);
                    }
                }
                if let Some(b) = best {
                    course.insert(0, b);
                }
            }
        }
        for k in 0..course.len().saturating_sub(1) {
            legs.extend(course_legs(course[k], course[k + 1], height_at, walkable));
        }
    }
    legs
}
