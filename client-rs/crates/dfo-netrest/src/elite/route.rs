//! THE ROUTE, the law's one measure of progress through an Elite Breach hall, ported from
//! `src/net/eliteGates/egRoute.js`: a law 9 hall's ways as a graph (`spec.route`), or a law 4-8 hall's course line
//! along +z, and the readers of progress, road, nearest point and bound over it.
//!
//! The JS keeps each compiled route by its object; here [`Compiled::of`] compiles one and the caller keeps it. A spec
//! is the relay's JSON (`serde_json::Value`); a field that is not a JSON number reads as the JS's non-finite.

use serde_json::Value;

use crate::js::{jsmath, to_int32};

/// `EG_ROUTE_KINDS`: a link's kinds.
pub const EG_ROUTE_KINDS: [&str; 6] = ["walk", "stair", "climb", "drop", "span", "bridge"];
/// `EG_ROUTE_ROADS`: the main way, THE FORK's other proven way, a side way.
pub const EG_ROUTE_ROADS: [(&str, u8); 3] = [("main", 0), ("fork", 1), ("side", 2)];
/// `EG_ROUTE_Y_WEIGHT`: a metre of height weighs this many of plan in the nearest point.
pub const EG_ROUTE_Y_WEIGHT: f64 = 4.0;
/// `EG_ROUTE_UNDER_X`: a metre under a way weighs this many times that.
pub const EG_ROUTE_UNDER_X: f64 = 2.0;
/// `EG_ROUTE_BOUND`: law 9's hall bound about its origin (m): x within +-`x`, z from `z0` to `z1`.
pub const EG_ROUTE_BOUND: RouteBound = RouteBound { x: 150.0, z0: -10.0, z1: 158.0 };
/// `EG_LINE_HALF_X`: laws 4-8's strip about the course's line (m).
pub const EG_LINE_HALF_X: f64 = 120.0;
/// A link off the road being measured weighs this many times its length when its path is found.
const OFF_ROAD_X: f64 = 1000.0;

/// A hall's bound in its own frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RouteBound {
    /// Half-width in x.
    pub x: f64,
    /// Nearest z.
    pub z0: f64,
    /// Furthest z.
    pub z1: f64,
}

/// A JSON number, or NaN for anything else (missing, null, a string): what the readers' arithmetic sees.
pub fn num(v: Option<&Value>) -> f64 {
    v.and_then(Value::as_f64).unwrap_or(f64::NAN)
}

/// `fin(v)`: a finite JSON number.
fn fin(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| x.is_finite())
}

/// A link's road as the JS compares it (`l.road ?? 0`): None for a value that is no number.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Road(pub(crate) Option<f64>);

impl Road {
    fn of(v: Option<&Value>) -> Road {
        match v {
            None | Some(Value::Null) => Road(Some(0.0)),
            Some(Value::Number(n)) => Road(n.as_f64()),
            Some(_) => Road(None),
        }
    }
    fn is(self, r: f64) -> bool {
        self.0 == Some(r)
    }
}

/// One link of a route.
#[derive(Debug, Clone)]
pub struct Link {
    /// Its first node.
    pub a: usize,
    /// Its second node.
    pub b: usize,
    /// Its kind (`walk` where none is said).
    pub kind: String,
    pub(crate) road: Road,
    /// Its own walked length where it says a finite one.
    pub len: Option<f64>,
}

/// A route the readers can read: nodes `[x, y, z]`, links, the main node path.
#[derive(Debug, Clone)]
pub struct Route {
    /// The nodes, m in the hall's frame.
    pub nodes: Vec<[f64; 3]>,
    /// The links.
    pub links: Vec<Link>,
    /// The main way's nodes from the arrival plate to the door.
    pub main: Vec<usize>,
}

impl Route {
    /// `readable(R)`: the route a spec carries, None where the JS would not read it.
    pub fn read(r: &Value) -> Option<Route> {
        let o = r.as_object()?;
        let (nodes, links, main) =
            (o.get("nodes")?.as_array()?, o.get("links")?.as_array()?, o.get("main")?.as_array()?);
        if nodes.len() < 2 || links.is_empty() || main.len() < 2 {
            return None;
        }
        let nodes: Vec<[f64; 3]> = nodes
            .iter()
            .map(|p| {
                let p = p.as_array().filter(|p| p.len() >= 3)?;
                Some([fin(p.first())?, fin(p.get(1))?, fin(p.get(2))?])
            })
            .collect::<Option<_>>()?;
        let n = nodes.len();
        let ix = |v: Option<&Value>| -> Option<usize> {
            let x = v?.as_f64()?;
            (x.trunc() == x && x >= 0.0 && x < n as f64).then_some(x as usize)
        };
        let links = links
            .iter()
            .map(|l| {
                let l = l.as_object()?;
                Some(Link {
                    a: ix(l.get("a"))?,
                    b: ix(l.get("b"))?,
                    kind: l.get("kind").and_then(Value::as_str).unwrap_or("walk").to_string(),
                    road: Road::of(l.get("road")),
                    len: fin(l.get("len")),
                })
            })
            .collect::<Option<_>>()?;
        let main = main.iter().map(|m| ix(Some(m))).collect::<Option<_>>()?;
        Some(Route { nodes, links, main })
    }

    /// `lineOf(spec)`: THE COURSE'S LINE of a law 4-8 hall, its origin along +z (1 m where no length is said).
    fn line(spec: &Value) -> Route {
        let l = fin(spec.get("len")).filter(|l| *l > 0.0).unwrap_or(1.0);
        Route {
            nodes: vec![[0.0, 0.0, 0.0], [0.0, 0.0, l]],
            links: vec![Link { a: 0, b: 1, kind: "walk".into(), road: Road(Some(0.0)), len: Some(l) }],
            main: vec![0, 1],
        }
    }

    /// `walked(R, l)`: a link's own `len`, else its length in space.
    fn walked(&self, l: &Link) -> f64 {
        match l.len {
            Some(x) if x >= 0.0 => x,
            _ => {
                let (a, b) = (self.nodes[l.a], self.nodes[l.b]);
                jsmath::hypot3(b[0] - a[0], b[1] - a[1], b[2] - a[2])
            }
        }
    }

    /// `cheapest(R, src, dst, use, cost)`: the cheapest way over the links `use` allows (a Drop a to b only).
    fn cheapest(
        &self,
        src: usize,
        dst: usize,
        use_: impl Fn(&Link) -> bool,
        cost: impl Fn(&Link) -> f64,
    ) -> Option<Path> {
        let n = self.nodes.len();
        let mut d = vec![f64::INFINITY; n];
        let mut via = vec![usize::MAX; n];
        let mut done = vec![false; n];
        d[src] = 0.0;
        loop {
            let mut u = usize::MAX;
            for i in 0..n {
                if !done[i] && d[i] < f64::INFINITY && (u == usize::MAX || d[i] < d[u]) {
                    u = i;
                }
            }
            if u == usize::MAX || u == dst {
                break;
            }
            done[u] = true;
            for (j, l) in self.links.iter().enumerate() {
                if !use_(l) {
                    continue;
                }
                let v = if l.a == u {
                    l.b
                } else if l.b == u && l.kind != "drop" {
                    l.a
                } else {
                    continue;
                };
                if done[v] {
                    continue;
                }
                let nd = d[u] + cost(l);
                if nd < d[v] {
                    d[v] = nd;
                    via[v] = j;
                }
            }
        }
        if !(d[dst] < f64::INFINITY) {
            return None;
        }
        let (mut nodes, mut links) = (vec![dst], Vec::new());
        let mut v = dst;
        while v != src {
            let j = via[v];
            let l = &self.links[j];
            links.insert(0, j);
            v = if l.a == v { l.b } else { l.a };
            nodes.insert(0, v);
        }
        Some(Path { nodes, links })
    }

    /// `pathOf(R, r)`: road `r`'s path from the arrival plate to the door.
    fn path_of(&self, r: f64) -> Option<Path> {
        let (src, dst) = (self.main[0], self.main[self.main.len() - 1]);
        if r == 0.0 {
            let mut links = Vec::new();
            for w in self.main.windows(2) {
                let (u, v) = (w[0], w[1]);
                let (mut best, mut bk) = (usize::MAX, f64::INFINITY);
                for (j, l) in self.links.iter().enumerate() {
                    if !((l.a == u && l.b == v) || (l.b == u && l.a == v && l.kind != "drop")) {
                        continue;
                    }
                    let k = (if l.road.is(0.0) { 0.0 } else { 1e9 }) + self.walked(l);
                    if k < bk {
                        best = j;
                        bk = k;
                    }
                }
                if best == usize::MAX {
                    return self.cheapest(
                        src,
                        dst,
                        |l| !l.road.is(2.0),
                        |l| self.walked(l) * if l.road.is(0.0) { 1.0 } else { OFF_ROAD_X },
                    );
                }
                links.push(best);
            }
            return Some(Path { nodes: self.main.clone(), links });
        }
        self.cheapest(
            src,
            dst,
            |l| l.road.is(0.0) || l.road.is(r),
            |l| self.walked(l) * if l.road.is(r) { 1.0 } else { OFF_ROAD_X },
        )
    }

    /// `progressOf(R, P, cum)`: each node's progress on a road whose path is `p`; NaN for a node no way joins to it.
    fn progress_of(&self, p: &Path, cum: &[f64]) -> Vec<f64> {
        let n = self.nodes.len();
        let mut out = vec![f64::NAN; n];
        let mut on_path = vec![false; self.links.len()];
        let mut place = vec![false; n];
        for &j in &p.links {
            on_path[j] = true;
        }
        for (i, &node) in p.nodes.iter().enumerate() {
            if !place[node] {
                place[node] = true;
                out[node] = cum[i];
            }
        }
        for start in 0..n {
            if !out[start].is_nan() {
                continue;
            }
            let mut d = vec![f64::INFINITY; n];
            let mut done = vec![false; n];
            d[start] = 0.0;
            let (mut lo, mut hi) = (usize::MAX, usize::MAX);
            loop {
                let mut u = usize::MAX;
                for i in 0..n {
                    if !done[i] && d[i] < f64::INFINITY && (u == usize::MAX || d[i] < d[u]) {
                        u = i;
                    }
                }
                if u == usize::MAX {
                    break;
                }
                done[u] = true;
                if place[u] {
                    if lo == usize::MAX || out[u] < out[lo] {
                        lo = u;
                    }
                    if hi == usize::MAX || out[u] > out[hi] {
                        hi = u;
                    }
                    continue;
                }
                for (j, l) in self.links.iter().enumerate() {
                    if on_path[j] {
                        continue;
                    }
                    let v = if l.a == u {
                        l.b
                    } else if l.b == u {
                        l.a
                    } else {
                        continue;
                    };
                    if done[v] {
                        continue;
                    }
                    let nd = d[u] + self.walked(l);
                    if nd < d[v] {
                        d[v] = nd;
                    }
                }
            }
            if lo == usize::MAX {
                continue;
            }
            let (wl, wh) = (d[lo], d[hi]);
            out[start] = if lo == hi || out[lo] == out[hi] || !(wl + wh > 0.0) {
                out[lo]
            } else {
                out[lo] + ((out[hi] - out[lo]) * wl) / (wl + wh)
            };
        }
        out
    }
}

#[derive(Debug, Clone)]
struct Path {
    nodes: Vec<usize>,
    links: Vec<usize>,
}

/// A route compiled for the measure (`compile`): each link's foot and unit way in the measure's space (height times
/// EG_ROUTE_Y_WEIGHT) and in plan, its progress at either end on roads 0 and 1, its way of travel in plan.
#[derive(Debug, Clone)]
pub struct Compiled {
    /// The route read.
    pub route: Route,
    /// 1 for THE COURSE'S LINE of a law 4-8 hall.
    pub line: bool,
    /// Road 0's and road 1's node paths from the arrival plate to the door.
    pub paths: [Vec<usize>; 2],
    /// The links each takes, in order.
    pub ways: [Vec<usize>; 2],
    /// Their walked lengths (m).
    pub len: [f64; 2],
    ok: Vec<bool>,
    road: Vec<u8>,
    open: Vec<u8>,
    ax: Vec<f64>,
    ay: Vec<f64>,
    az: Vec<f64>,
    ux: Vec<f64>,
    uy: Vec<f64>,
    uz: Vec<f64>,
    g: Vec<f64>,
    pux: Vec<f64>,
    puz: Vec<f64>,
    gp: Vec<f64>,
    dir_x: Vec<f64>,
    dir_z: Vec<f64>,
    m: [Vec<f64>; 2],
    k: [Vec<f64>; 2],
    kp: [Vec<f64>; 2],
    cum: [Vec<f64>; 2],
    /// The spec's `x0`, `len` and `fork` the bound and the road pick read.
    x0: f64,
    spec_len: f64,
    fork: Option<[f64; 3]>,
}

/// The last search's answer (`_i`, `_s`, `_d2`, `_plan`).
#[derive(Debug, Clone, Copy)]
struct Near {
    i: Option<usize>,
    s: f64,
    d2: f64,
    plan: bool,
}

impl Compiled {
    /// `compiled(spec)`: law 9's route (`spec.route`) where readable, else the course's line.
    pub fn of(spec: &Value) -> Compiled {
        let obj = spec.is_object();
        let fork =
            spec.get("fork").filter(|f| f.is_object()).map(|f| [num(f.get("z")), num(f.get("lowX")), num(f.get("x"))]);
        let (x0, spec_len) = (num(spec.get("x0")), num(spec.get("len")));
        let mut c = match spec.get("route").filter(|r| r.is_object()).and_then(Route::read) {
            Some(r) => Compiled::compile(r, false),
            None => Compiled::compile(Route::line(if obj { spec } else { &Value::Null }), true),
        };
        (c.x0, c.spec_len, c.fork) = (x0, spec_len, fork);
        c
    }

    fn compile(r: Route, line: bool) -> Compiled {
        let n = r.links.len();
        let z = || vec![0.0; n];
        let w = EG_ROUTE_Y_WEIGHT;
        let (src, dst) = (r.main[0], r.main[r.main.len() - 1]);
        let mut c = Compiled {
            line,
            paths: [Vec::new(), Vec::new()],
            ways: [Vec::new(), Vec::new()],
            len: [0.0; 2],
            ok: vec![false; n],
            road: vec![0; n],
            open: vec![0; n],
            ax: z(),
            ay: z(),
            az: z(),
            ux: z(),
            uy: z(),
            uz: z(),
            g: z(),
            pux: z(),
            puz: z(),
            gp: z(),
            dir_x: z(),
            dir_z: z(),
            m: [Vec::new(), Vec::new()],
            k: [Vec::new(), Vec::new()],
            kp: [Vec::new(), Vec::new()],
            cum: [Vec::new(), Vec::new()],
            x0: f64::NAN,
            spec_len: f64::NAN,
            fork: None,
            route: r,
        };
        let r = &c.route;
        for (i, l) in r.links.iter().enumerate() {
            let (a, b) = (r.nodes[l.a], r.nodes[l.b]);
            let (dx, dy, dz) = (b[0] - a[0], (b[1] - a[1]) * w, b[2] - a[2]);
            let g = jsmath::sqrt(dx * dx + dy * dy + dz * dz);
            let gp = jsmath::sqrt(dx * dx + dz * dz);
            c.ax[i] = a[0];
            c.ay[i] = a[1] * w;
            c.az[i] = a[2];
            if g > 0.0 {
                c.ux[i] = dx / g;
                c.uy[i] = dy / g;
                c.uz[i] = dz / g;
            }
            if gp > 0.0 {
                c.pux[i] = dx / gp;
                c.puz[i] = dz / gp;
            }
            c.g[i] = g;
            c.gp[i] = gp;
            c.road[i] = to_int32(l.road.0.unwrap_or(0.0)).clamp(0, 2) as u8;
            c.open[i] = u8::from(l.a == src || l.a == dst) | (u8::from(l.b == src || l.b == dst) << 1);
        }
        for ri in 0..2 {
            let p = r
                .path_of(ri as f64)
                .or_else(|| r.path_of(0.0))
                .unwrap_or(Path { nodes: vec![src, dst], links: Vec::new() });
            let mut cum = vec![0.0; p.nodes.len()];
            for (i, &j) in p.links.iter().enumerate() {
                cum[i + 1] = cum[i] + r.walked(&r.links[j]);
            }
            let at = r.progress_of(&p, &cum);
            let (mut m, mut k, mut kp) = (vec![0.0; 2 * n], z(), z());
            for (i, l) in r.links.iter().enumerate() {
                m[2 * i] = at[l.a];
                m[2 * i + 1] = at[l.b];
                let dm = at[l.b] - at[l.a];
                k[i] = if c.g[i] > 0.0 { dm / c.g[i] } else { 0.0 };
                kp[i] = if c.gp[i] > 0.0 { dm / c.gp[i] } else { 0.0 };
            }
            c.len[ri] = cum[cum.len() - 1];
            (c.m[ri], c.k[ri], c.kp[ri], c.cum[ri], c.paths[ri], c.ways[ri]) = (m, k, kp, cum, p.nodes, p.links);
        }
        let m0 = &c.m[0];
        for i in 0..n {
            c.ok[i] = !(m0[2 * i].is_nan() || m0[2 * i + 1].is_nan());
            if c.gp[i] > 1e-6 {
                let s = if m0[2 * i + 1] < m0[2 * i] { -1.0 } else { 1.0 };
                c.dir_x[i] = s * c.pux[i];
                c.dir_z[i] = s * c.puz[i];
            }
        }
        for i in 0..n {
            if c.gp[i] > 1e-6 {
                continue;
            }
            let l = &r.links[i];
            let up = if m0[2 * i + 1] >= m0[2 * i] { l.b } else { l.a };
            let down = if up == l.b { l.a } else { l.b };
            let from = |node: usize| {
                r.links.iter().enumerate().position(|(j, q)| j != i && c.gp[j] > 1e-6 && (q.a == node || q.b == node))
            };
            match from(up).or_else(|| from(down)) {
                Some(j) => {
                    c.dir_x[i] = c.dir_x[j];
                    c.dir_z[i] = c.dir_z[j];
                }
                None => c.dir_z[i] = 1.0,
            }
        }
        c
    }

    /// `nearest(C, x, y, z)`: the nearest link to the point (`y` not finite: plan alone) and the reach along it.
    fn nearest(&self, x: f64, y: f64, z: f64) -> Near {
        let plan = !y.is_finite();
        let yy = if plan { 0.0 } else { y * EG_ROUTE_Y_WEIGHT };
        let (mut best, mut bd, mut bs) = (None::<usize>, f64::INFINITY, 0.0);
        for i in 0..self.ok.len() {
            if !self.ok[i] {
                continue;
            }
            let (ax, az) = (self.ax[i], self.az[i]);
            let (s, d2);
            if plan {
                let (g, ux, uz) = (self.gp[i], self.pux[i], self.puz[i]);
                s = (x - ax) * ux + (z - az) * uz;
                let sc = if s < 0.0 {
                    0.0
                } else if s > g {
                    g
                } else {
                    s
                };
                let (ex, ez) = (x - (ax + ux * sc), z - (az + uz * sc));
                d2 = ex * ex + ez * ez;
            } else {
                let (g, ay, ux, uy, uz) = (self.g[i], self.ay[i], self.ux[i], self.uy[i], self.uz[i]);
                s = (x - ax) * ux + (yy - ay) * uy + (z - az) * uz;
                let sc = if s < 0.0 {
                    0.0
                } else if s > g {
                    g
                } else {
                    s
                };
                let (ex, ez) = (x - (ax + ux * sc), z - (az + uz * sc));
                let mut ey = yy - (ay + uy * sc);
                if ey < 0.0 {
                    ey *= EG_ROUTE_UNDER_X;
                }
                d2 = ex * ex + ey * ey + ez * ez;
            }
            let take = match best {
                None => true,
                Some(b) => d2 < bd || (d2 == bd && self.road[i] < self.road[b]),
            };
            if take {
                best = Some(i);
                bd = d2;
                bs = s;
            }
        }
        Near { i: best, s: bs, d2: bd, plan }
    }

    /// `alongLast(C, r)`: the progress on road `r` of a search's point (the road's ends run on).
    fn along_of(&self, q: Near, road: f64) -> f64 {
        let Some(i) = q.i else { return f64::NAN };
        let r = usize::from(road == 1.0);
        let g = if q.plan { self.gp[i] } else { self.g[i] };
        let o = self.open[i];
        let s = if q.s < 0.0 && o & 1 == 0 {
            0.0
        } else if q.s > g && o & 2 == 0 {
            g
        } else {
            q.s
        };
        self.m[r][2 * i] + s * if q.plan { self.kp[r][i] } else { self.k[r][i] }
    }

    /// `egRouteAlongAt(spec, x, y, z, road)`: A POINT'S PROGRESS along a road (m from the arrival plate).
    pub fn along_at(&self, x: f64, y: f64, z: f64, road: f64) -> f64 {
        self.along_of(self.nearest(x, y, z), road)
    }

    /// `egRouteNear(spec, p)`: THE ROUTE'S NEAREST POINT to (x, y, z).
    pub fn near(&self, x: f64, y: f64, z: f64) -> RouteNear {
        let q = self.nearest(x, y, z);
        let along = self.along_of(q, 0.0);
        let Some(i) = q.i else {
            return RouteNear {
                i: -1,
                road: 0,
                kind: String::new(),
                x: f64::NAN,
                y: f64::NAN,
                z: f64::NAN,
                d: f64::NAN,
                along: f64::NAN,
            };
        };
        let l = &self.route.links[i];
        let g = if q.plan { self.gp[i] } else { self.g[i] };
        let sc = if q.s < 0.0 {
            0.0
        } else if q.s > g {
            g
        } else {
            q.s
        };
        let t = if g > 0.0 { sc / g } else { 0.0 };
        let (a, b) = (self.route.nodes[l.a], self.route.nodes[l.b]);
        RouteNear {
            i: i as i64,
            road: self.road[i],
            kind: l.kind.clone(),
            x: a[0] + (b[0] - a[0]) * t,
            y: a[1] + (b[1] - a[1]) * t,
            z: a[2] + (b[2] - a[2]) * t,
            d: jsmath::sqrt(q.d2),
            along,
        }
    }

    /// `egRouteRoadAt(spec, x, y, z)`: THE ROAD A BODY IS ON (law 9: the nearest link's; laws 4-8: THE FORK's pick).
    pub fn road_at(&self, x: f64, y: f64, z: f64) -> u8 {
        if self.line {
            return match self.fork {
                Some([fz, low_x, fx]) if z >= fz && x >= (low_x + fx) / 2.0 => 1,
                _ => 0,
            };
        }
        self.nearest(x, y, z).i.map_or(0, |i| self.road[i])
    }

    /// `egRouteAt(spec, s, road)`: THE POINT `s` m ALONG a road's path (its ends run on); None where the path is one
    /// node (the JS throws).
    pub fn at(&self, s: f64, road: f64) -> Option<[f64; 3]> {
        let r = usize::from(road == 1.0);
        let (p, cum, nodes) = (&self.paths[r], &self.cum[r], &self.route.nodes);
        if p.len() < 2 {
            return None;
        }
        let mut i = 0;
        while i < p.len() - 2 && s > cum[i + 1] {
            i += 1;
        }
        let (a, b) = (nodes[p[i]], nodes[p[i + 1]]);
        let l = cum[i + 1] - cum[i];
        let t = if l > 0.0 { (s - cum[i]) / l } else { 0.0 };
        Some([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t])
    }

    /// `egRouteLen(spec, road)`: a road's walked length from the arrival plate to the door (m).
    pub fn len_of(&self, road: f64) -> f64 {
        self.len[usize::from(road == 1.0)]
    }

    /// `egRouteAhead(spec, p, ahead, side)`: `ahead` m along the nearest link's way of travel and `side` m across, `[x, z]`.
    pub fn ahead(&self, x: f64, y: f64, z: f64, ahead: f64, side: f64) -> [f64; 2] {
        let q = self.nearest(x, y, z);
        let (dx, dz) = q.i.map_or((0.0, 1.0), |i| (self.dir_x[i], self.dir_z[i]));
        [x + side * dz + ahead * dx, z + side * -dx + ahead * dz]
    }

    /// `egRouteInHall(spec, sx, z, pad)`: is the Spire-frame point within the hall's ground, `pad` m about.
    pub fn in_hall(&self, sx: f64, z: f64, pad: f64) -> bool {
        if !self.line {
            let b = EG_ROUTE_BOUND;
            return (sx - self.x0).abs() <= b.x + pad && z >= b.z0 - pad && z <= b.z1 + pad;
        }
        (sx - self.x0).abs() <= EG_LINE_HALF_X + pad && z >= -pad && z <= self.spec_len + pad
    }
}

/// `egRouteNear`'s answer: the link's number (-1 none), its road and kind, the point on it, the distance in the
/// measure's space and the main way's progress there.
#[derive(Debug, Clone, PartialEq)]
pub struct RouteNear {
    /// The link's number, -1 for none.
    pub i: i64,
    /// Its road.
    pub road: u8,
    /// Its kind.
    pub kind: String,
    /// The point, x.
    pub x: f64,
    /// The point, y.
    pub y: f64,
    /// The point, z.
    pub z: f64,
    /// The distance in the measure's space.
    pub d: f64,
    /// The main way's progress there.
    pub along: f64,
}
