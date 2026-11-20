//! THE ROUTE (`src/net/eliteGates/egRoute.js`): a hall's one measure of progress. A spec law 9 hall carries its route
//! (`spec.route`: nodes, links, main); a hall of the laws before has the course's line, one link along +z.

use serde_json::Value;

use super::{num, or};
use crate::shared::jsmath;

/// A metre of height weighs this many of plan in the nearest point.
pub const EG_ROUTE_Y_WEIGHT: f64 = 4.0;
/// A metre under a way weighs this many times that.
pub const EG_ROUTE_UNDER_X: f64 = 2.0;
/// Law 9's hall bound: x within this either side.
pub const EG_ROUTE_BOUND_X: f64 = 150.0;
/// Law 9's hall bound: z from here.
pub const EG_ROUTE_BOUND_Z0: f64 = -10.0;
/// Law 9's hall bound: z to here.
pub const EG_ROUTE_BOUND_Z1: f64 = 158.0;
/// Laws 4-8's strip about the course's line (m).
pub const EG_LINE_HALF_X: f64 = 120.0;
const OFF_ROAD_X: f64 = 1000.0;

/// A link of a route.
#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    /// Its first node.
    pub a: usize,
    /// Its second node.
    pub b: usize,
    /// Its kind ("walk" when the spec says none).
    pub kind: String,
    /// Its kind as the spec says it (`None` when missing).
    pub kind_said: Option<String>,
    /// Its road as said (`l.road ?? 0`).
    pub road: f64,
    /// Its walked length as said (NaN when missing).
    pub len: f64,
    /// The climb it names (`l.climb`), when a whole number.
    pub climb: Option<f64>,
}

/// A route as the spec says it.
#[derive(Clone, Debug, PartialEq)]
pub struct RouteData {
    /// Its nodes, `[x, y, z]`.
    pub nodes: Vec<[f64; 3]>,
    /// Its links.
    pub links: Vec<Link>,
    /// The main way's nodes.
    pub main: Vec<usize>,
}

fn fin(v: f64) -> bool {
    v.is_finite()
}

impl RouteData {
    /// Reads `spec.route` when the route module can read it (its nodes points, its links joining two of them, its main
    /// path two at least).
    pub fn read(r: &Value) -> Option<RouteData> {
        let nodes_v = r.get("nodes")?.as_array()?;
        let links_v = r.get("links")?.as_array()?;
        let main_v = r.get("main")?.as_array()?;
        if nodes_v.len() < 2 || links_v.is_empty() || main_v.len() < 2 {
            return None;
        }
        let mut nodes = Vec::with_capacity(nodes_v.len());
        for p in nodes_v {
            let a = p.as_array()?;
            if a.len() < 3 {
                return None;
            }
            let (x, y, z) = (a[0].as_f64()?, a[1].as_f64()?, a[2].as_f64()?);
            if !fin(x) || !fin(y) || !fin(z) {
                return None;
            }
            nodes.push([x, y, z]);
        }
        let n = nodes.len();
        let ix = |v: Option<&Value>| -> Option<usize> {
            let f = v?.as_f64()?;
            (f.trunc() == f && f >= 0.0 && (f as usize) < n).then_some(f as usize)
        };
        let mut links = Vec::with_capacity(links_v.len());
        for l in links_v {
            if !l.is_object() {
                return None;
            }
            let a = ix(l.get("a"))?;
            let b = ix(l.get("b"))?;
            let kind_said = l.get("kind").and_then(Value::as_str).map(str::to_string);
            links.push(Link {
                a,
                b,
                kind: kind_said.clone().unwrap_or_else(|| "walk".into()),
                kind_said,
                road: num(l, "road").unwrap_or(0.0),
                len: num(l, "len").unwrap_or(f64::NAN),
                climb: num(l, "climb"),
            });
        }
        let mut main = Vec::with_capacity(main_v.len());
        for m in main_v {
            main.push(ix(Some(m))?);
        }
        Some(RouteData { nodes, links, main })
    }

    fn line(spec: Option<&Value>) -> RouteData {
        let len = spec.and_then(|s| num(s, "len")).filter(|l| fin(*l) && *l > 0.0).unwrap_or(1.0);
        RouteData {
            nodes: vec![[0.0, 0.0, 0.0], [0.0, 0.0, len]],
            links: vec![Link {
                a: 0,
                b: 1,
                kind: "walk".into(),
                kind_said: Some("walk".into()),
                road: 0.0,
                len,
                climb: None,
            }],
            main: vec![0, 1],
        }
    }

    fn walked(&self, l: &Link) -> f64 {
        if fin(l.len) && l.len >= 0.0 {
            l.len
        } else {
            let (a, b) = (self.nodes[l.a], self.nodes[l.b]);
            jsmath::hypot3(b[0] - a[0], b[1] - a[1], b[2] - a[2])
        }
    }
}

struct Path {
    nodes: Vec<usize>,
    links: Vec<usize>,
}

fn cheapest(
    r: &RouteData,
    src: usize,
    dst: usize,
    use_: impl Fn(&Link) -> bool,
    cost: impl Fn(&Link) -> f64,
) -> Option<Path> {
    let n = r.nodes.len();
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
        for (j, l) in r.links.iter().enumerate() {
            if !use_(l) {
                continue;
            }
            let v = if l.a == u {
                l.b
            } else if l.b == u && l.kind_said.as_deref() != Some("drop") {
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
    let mut nodes = vec![dst];
    let mut links = Vec::new();
    let mut v = dst;
    while v != src {
        let j = via[v];
        let l = &r.links[j];
        links.insert(0, j);
        v = if l.a == v { l.b } else { l.a };
        nodes.insert(0, v);
    }
    Some(Path { nodes, links })
}

fn path_of(r: &RouteData, road: u8) -> Option<Path> {
    let src = r.main[0];
    let dst = r.main[r.main.len() - 1];
    if road == 0 {
        let mut links = Vec::new();
        for i in 1..r.main.len() {
            let (u, v) = (r.main[i - 1], r.main[i]);
            let mut best = usize::MAX;
            let mut bk = f64::INFINITY;
            for (j, l) in r.links.iter().enumerate() {
                if !((l.a == u && l.b == v) || (l.b == u && l.a == v && l.kind_said.as_deref() != Some("drop"))) {
                    continue;
                }
                let k = (if l.road == 0.0 { 0.0 } else { 1e9 }) + r.walked(l);
                if k < bk {
                    best = j;
                    bk = k;
                }
            }
            if best == usize::MAX {
                return cheapest(
                    r,
                    src,
                    dst,
                    |l| l.road != 2.0,
                    |l| r.walked(l) * if l.road == 0.0 { 1.0 } else { OFF_ROAD_X },
                );
            }
            links.push(best);
        }
        return Some(Path { nodes: r.main.clone(), links });
    }
    let rf = f64::from(road);
    cheapest(
        r,
        src,
        dst,
        |l| l.road == 0.0 || l.road == rf,
        |l| r.walked(l) * if l.road == rf { 1.0 } else { OFF_ROAD_X },
    )
}

fn progress_of(r: &RouteData, p: &Path, cum: &[f64]) -> Vec<f64> {
    let n = r.nodes.len();
    let mut out = vec![f64::NAN; n];
    let mut on_path = vec![false; r.links.len()];
    let mut place = vec![false; n];
    for &j in &p.links {
        on_path[j] = true;
    }
    for (i, &nd) in p.nodes.iter().enumerate() {
        if !place[nd] {
            place[nd] = true;
            out[nd] = cum[i];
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
            for (j, l) in r.links.iter().enumerate() {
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
                let nd = d[u] + r.walked(l);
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

/// A route compiled for the measure (each link's foot and unit way, its progress at either end on roads 0 and 1).
#[derive(Clone, Debug)]
pub struct Route {
    /// The route as said (or the course's line).
    pub data: RouteData,
    /// Whether it is the course's line (a hall of the laws before).
    pub line: bool,
    n: usize,
    ok: Vec<bool>,
    /// Each link's road (0..2).
    pub road: Vec<u8>,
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
    /// Roads 0's and 1's node paths from the arrival plate to the door.
    pub paths: [Vec<usize>; 2],
    /// The links each path takes, in order.
    pub ways: [Vec<usize>; 2],
    /// The two roads' walked lengths.
    pub len: [f64; 2],
}

/// The route's nearest point to a body: the link, the reach along it, the squared distance, whether in plan alone.
#[derive(Clone, Copy, Debug)]
struct Near {
    i: Option<usize>,
    s: f64,
    d2: f64,
    plan: bool,
}

impl Route {
    /// The compiled route of hall `spec`: its own (`spec.route`) where readable, else the course's line.
    pub fn of(spec: &Value) -> Route {
        if let Some(r) = spec.get("route").filter(|r| r.is_object()).and_then(RouteData::read) {
            return Route::compile(r, false);
        }
        Route::compile(RouteData::line(spec.is_object().then_some(spec)), true)
    }

    fn compile(r: RouteData, line: bool) -> Route {
        let n = r.links.len();
        let z = || vec![0.0; n];
        let w = EG_ROUTE_Y_WEIGHT;
        let src = r.main[0];
        let dst = r.main[r.main.len() - 1];
        let mut c = Route {
            data: RouteData { nodes: vec![], links: vec![], main: vec![] },
            line,
            n,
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
            m: [vec![], vec![]],
            k: [vec![], vec![]],
            kp: [vec![], vec![]],
            cum: [vec![], vec![]],
            paths: [vec![], vec![]],
            ways: [vec![], vec![]],
            len: [0.0; 2],
        };
        for (i, l) in r.links.iter().enumerate() {
            let (a, b) = (r.nodes[l.a], r.nodes[l.b]);
            let (dx, dy, dz) = (b[0] - a[0], (b[1] - a[1]) * w, b[2] - a[2]);
            let g = (dx * dx + dy * dy + dz * dz).sqrt();
            let gp = (dx * dx + dz * dz).sqrt();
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
            c.road[i] = crate::shared::js::to_int32(l.road).clamp(0, 2) as u8;
            c.open[i] = (if l.a == src || l.a == dst { 1 } else { 0 }) | (if l.b == src || l.b == dst { 2 } else { 0 });
        }
        for road in 0..2u8 {
            let p =
                path_of(&r, road).or_else(|| path_of(&r, 0)).unwrap_or(Path { nodes: vec![src, dst], links: vec![] });
            let mut cum = vec![0.0; p.nodes.len()];
            for (i, &j) in p.links.iter().enumerate() {
                cum[i + 1] = cum[i] + r.walked(&r.links[j]);
            }
            let at = progress_of(&r, &p, &cum);
            let mut m = vec![0.0; 2 * n];
            let mut k = z();
            let mut kp = z();
            for (i, l) in r.links.iter().enumerate() {
                m[2 * i] = at[l.a];
                m[2 * i + 1] = at[l.b];
                let dm = at[l.b] - at[l.a];
                k[i] = if c.g[i] > 0.0 { dm / c.g[i] } else { 0.0 };
                kp[i] = if c.gp[i] > 0.0 { dm / c.gp[i] } else { 0.0 };
            }
            let ri = road as usize;
            c.m[ri] = m;
            c.k[ri] = k;
            c.kp[ri] = kp;
            c.len[ri] = cum[cum.len() - 1];
            c.cum[ri] = cum;
            c.paths[ri] = p.nodes;
            c.ways[ri] = p.links;
        }
        for i in 0..n {
            let m0 = &c.m[0];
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
            let m0 = &c.m[0];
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
        c.data = r;
        c
    }

    fn nearest(&self, x: f64, y: f64, z: f64) -> Near {
        let plan = !y.is_finite();
        let yy = if plan { 0.0 } else { y * EG_ROUTE_Y_WEIGHT };
        let mut best: Option<usize> = None;
        let (mut bd, mut bs) = (f64::INFINITY, 0.0);
        for i in 0..self.n {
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
            if best.is_none() || d2 < bd || (d2 == bd && best.is_some_and(|b| self.road[i] < self.road[b])) {
                best = Some(i);
                bd = d2;
                bs = s;
            }
        }
        Near { i: best, s: bs, d2: bd, plan }
    }

    fn along_last(&self, nr: &Near, road: f64) -> f64 {
        let r = if road == 1.0 { 1 } else { 0 };
        let Some(i) = nr.i else { return f64::NAN };
        let g = if nr.plan { self.gp[i] } else { self.g[i] };
        let o = self.open[i];
        let s = if nr.s < 0.0 && o & 1 == 0 {
            0.0
        } else if nr.s > g && o & 2 == 0 {
            g
        } else {
            nr.s
        };
        self.m[r][2 * i] + s * if nr.plan { self.kp[r][i] } else { self.k[r][i] }
    }

    /// `egRouteAlongAt`: a point's progress along road `road` (m from the arrival plate; `y` not finite: plan alone).
    pub fn along_at(&self, x: f64, y: f64, z: f64, road: f64) -> f64 {
        let nr = self.nearest(x, y, z);
        self.along_last(&nr, road)
    }

    /// `egRouteNear`: the route's nearest point - `(i, road, kind, [x, y, z], d, along)`; `None` for no link.
    pub fn near(&self, x: f64, y: f64, z: f64) -> Option<(usize, u8, String, [f64; 3], f64, f64)> {
        let nr = self.nearest(x, y, z);
        let along = self.along_last(&nr, 0.0);
        let i = nr.i?;
        let l = &self.data.links[i];
        let g = if nr.plan { self.gp[i] } else { self.g[i] };
        let sc = if nr.s < 0.0 {
            0.0
        } else if nr.s > g {
            g
        } else {
            nr.s
        };
        let t = if g > 0.0 { sc / g } else { 0.0 };
        let (a, b) = (self.data.nodes[l.a], self.data.nodes[l.b]);
        let p = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
        Some((i, self.road[i], l.kind.clone(), p, nr.d2.sqrt(), along))
    }

    /// `egRouteRoadAt` for a routed hall (the line's road pick is `eg_route_road_at`'s).
    fn road_near(&self, x: f64, y: f64, z: f64) -> u8 {
        self.nearest(x, y, z).i.map_or(0, |i| self.road[i])
    }

    /// `egRouteAt`: the point `s` m along road `road`'s path.
    pub fn at(&self, s: f64, road: f64) -> [f64; 3] {
        let r = if road == 1.0 { 1 } else { 0 };
        let (p, cum, nodes) = (&self.paths[r], &self.cum[r], &self.data.nodes);
        let mut i = 0;
        while i + 2 < p.len() && s > cum[i + 1] {
            i += 1;
        }
        let (a, b) = (nodes[p[i]], nodes[p[i + 1]]);
        let l = cum[i + 1] - cum[i];
        let t = if l > 0.0 { (s - cum[i]) / l } else { 0.0 };
        [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
    }

    /// `egRouteAhead`: `ahead` m along the nearest link's way of travel and `side` m across it - `[x, z]`.
    pub fn ahead(&self, x: f64, y: f64, z: f64, ahead: f64, side: f64) -> [f64; 2] {
        let nr = self.nearest(x, y, z);
        let (dx, dz) = nr.i.map_or((0.0, 1.0), |i| (self.dir_x[i], self.dir_z[i]));
        [x + side * dz + ahead * dx, z + side * -dx + ahead * dz]
    }

    /// `egRouteLen`: a road's walked length.
    pub fn len_of(&self, road: f64) -> f64 {
        self.len[if road == 1.0 { 1 } else { 0 }]
    }
}

/// `egRouteAlongAt`.
pub fn eg_route_along_at(spec: &Value, x: f64, y: f64, z: f64, road: f64) -> f64 {
    Route::of(spec).along_at(x, y, z, road)
}

/// `egRouteLen`.
pub fn eg_route_len(spec: &Value, road: f64) -> f64 {
    Route::of(spec).len_of(road)
}

/// `egRouteRoadAt`: the road a body is on (the line's: THE FORK's pick by z and x).
pub fn eg_route_road_at(spec: &Value, x: f64, y: f64, z: f64) -> u8 {
    let c = Route::of(spec);
    if c.line {
        if let Some(f) = spec.get("fork").filter(|f| f.is_object()) {
            let fz = num(f, "z").unwrap_or(f64::NAN);
            let mid = (num(f, "lowX").unwrap_or(f64::NAN) + num(f, "x").unwrap_or(f64::NAN)) / 2.0;
            return u8::from(z >= fz && x >= mid);
        }
        return 0;
    }
    c.road_near(x, y, z)
}

/// `egRouteInHall`: is the spire-frame point (sx, z) within hall `spec`'s ground, `pad` m about.
pub fn eg_route_in_hall(spec: &Value, sx: f64, z: f64, pad: f64) -> bool {
    let x0 = or(spec, "x0", f64::NAN);
    if !Route::of(spec).line {
        return (sx - x0).abs() <= EG_ROUTE_BOUND_X + pad
            && z >= EG_ROUTE_BOUND_Z0 - pad
            && z <= EG_ROUTE_BOUND_Z1 + pad;
    }
    (sx - x0).abs() <= EG_LINE_HALF_X + pad && z >= -pad && z <= or(spec, "len", f64::NAN) + pad
}

/// The route as `egRouteOf` says it: `{ nodes, links, main, paths, ways, len, line }`.
pub fn eg_route_of(spec: &Value) -> Value {
    let c = Route::of(spec);
    let raw = spec.get("route").filter(|_| !c.line);
    serde_json::json!({
        "nodes": raw.and_then(|r| r.get("nodes")).cloned().unwrap_or_else(|| serde_json::json!(c.data.nodes)),
        "links": raw.and_then(|r| r.get("links")).cloned().unwrap_or_else(|| serde_json::json!(c.data.links.iter().map(|l| serde_json::json!({"a": l.a, "b": l.b, "kind": l.kind, "road": l.road, "len": l.len})).collect::<Vec<_>>())),
        "main": raw.and_then(|r| r.get("main")).cloned().unwrap_or_else(|| serde_json::json!(c.data.main)),
        "paths": c.paths,
        "ways": c.ways,
        "len": c.len,
        "line": u8::from(c.line),
    })
}
