//! `src/systems/travel/seaLegsMend.js` and the way it steers (`src/systems/naval/seaLanes.js` subWay): a sailed leg round the
//! kernel's land. The planner reads one byte a pixel, and the ground the game builds bends a rock's or an isle's land
//! a pixel past its last land byte. Each sailed leg whose line from the leg before crosses the kernel's land gets
//! marks of its own put before it, round that land through its pixels' water - each a `sea` leg aimed at its own
//! point (`at`). A crossing with no way round is left as it was: the hand steers.
//!
//! The kernel's sea test samples the terrain kernel (dfo-terrain's); the planner's water is the travel map's. Both are
//! handed in as closures.

use dfo_motor::jsmath::{ceil, hypot2, max, min};
use dfo_rulesc::systems::travel::paths::MP_WORLD_UNITS;
use dfo_rulesc::systems::travel::sea_mark::sea_leg_window;
use dfo_worldrules::kernel_line::{kernel_line, KernelLine};
use serde_json::{json, Value};

/// `MEND_PAD`: how far past the kernel's land along a leg (native) the way round it begins and ends: a pixel.
pub const MEND_PAD: f64 = MP_WORLD_UNITS;
/// src/systems/seaRaiders.js `NATIVE_PIXEL`.
const NATIVE_PIXEL: f64 = 32768.0;
/// src/systems/naval/seaLanes.js `SUB_CELL`: the way's cells, an eighth of a pixel.
pub const SUB_CELL: f64 = 1.0 / 8.0;
/// src/systems/naval/seaLanes.js `SUB_REACH`: the pixels about the leg the way may stray.
pub const SUB_REACH: f64 = 1.0;
/// The most cells a way searches; past it no way is found (the JS's typed arrays would refuse it).
const SUB_CELLS_MOST: f64 = 50_000_000.0;

/// A native point.
pub type Pt = (f64, f64);
/// The kernel's sea at a native point.
pub type Sea<'a> = &'a dyn Fn(f64, f64) -> bool;

/// `kernelLine(a, b, kernel, true, true) === true`.
fn holds(a: Pt, b: Pt, kernel: Sea) -> bool {
    let mut k = |x: f64, z: f64| kernel(x, z);
    kernel_line(a, b, Some(&mut k), true, true) == KernelLine::Clear
}

/// `subWay(a, b, water, kernel)`: a leg's way through the kernel's sea at an eighth of a pixel - A* over the cells
/// about the leg whose middle is the kernel's sea and the planner's water, each step held by the kernel - then
/// straightened over the kernel. Native points from `a` to `b`, or None.
pub fn sub_way(a: Pt, b: Pt, water: Sea, kernel: Sea) -> Option<Vec<Pt>> {
    let s = NATIVE_PIXEL * SUB_CELL;
    let pad = NATIVE_PIXEL * SUB_REACH;
    let x0 = min(a.0, b.0) - pad;
    let z0 = min(a.1, b.1) - pad;
    let wf = ceil(((a.0 - b.0).abs() + 2.0 * pad) / s);
    let hf = ceil(((a.1 - b.1).abs() + 2.0 * pad) / s);
    if !(wf >= 1.0 && hf >= 1.0 && wf * hf <= SUB_CELLS_MOST) {
        return None;
    }
    let (w, h) = (wf as i64, hf as i64);
    let mid = |i: i64, k: i64| (x0 + (i as f64 + 0.5) * s, z0 + (k as f64 + 0.5) * s);
    let cell_of = |p: Pt| {
        let c = |v: f64, n: i64| min((n - 1) as f64, max(0.0, ((v) / s).floor())) as i64;
        (c(p.0 - x0, w), c(p.1 - z0, h))
    };
    let size = (w * h) as usize;
    let mut ok = vec![0i8; size];
    let mut open = |i: i64, k: i64| {
        if i < 0 || k < 0 || i >= w || k >= h {
            return false;
        }
        let q = (k * w + i) as usize;
        if ok[q] == 0 {
            let m = mid(i, k);
            ok[q] = if water(m.0, m.1) && kernel(m.0, m.1) { 1 } else { -1 };
        }
        ok[q] == 1
    };
    let (si, sk) = cell_of(a);
    let (gi, gk) = cell_of(b);
    let mut g = vec![f64::INFINITY; size];
    let mut came = vec![-1i64; size];
    let mut shut = vec![false; size];
    let mut heap: Vec<(f64, i64, i64)> = vec![(0.0, si, sk)];
    g[(sk * w + si) as usize] = 0.0;
    let mut found = false;
    while !heap.is_empty() {
        let (_, i, k) = pop(&mut heap);
        let q = (k * w + i) as usize;
        if shut[q] {
            continue;
        }
        shut[q] = true;
        if i == gi && k == gk {
            found = true;
            break;
        }
        for dk in -1..=1i64 {
            for di in -1..=1i64 {
                if di == 0 && dk == 0 {
                    continue;
                }
                let (ni, nk) = (i + di, k + dk);
                let goal = ni == gi && nk == gk;
                if !open(ni, nk) && !goal {
                    continue;
                }
                if di != 0 && dk != 0 && !(open(i + di, k) && open(i, k + dk)) {
                    continue;
                }
                let nq = (nk * w + ni) as usize;
                let ng = g[q] + if di != 0 && dk != 0 { std::f64::consts::SQRT_2 } else { 1.0 };
                if ng >= g[nq] {
                    continue;
                }
                let from = if i == si && k == sk { a } else { mid(i, k) };
                let to = if goal { b } else { mid(ni, nk) };
                if !holds(from, to, kernel) {
                    continue;
                }
                g[nq] = ng;
                came[nq] = q as i64;
                push(&mut heap, (ng + hypot2((ni - gi) as f64, (nk - gk) as f64), ni, nk));
            }
        }
    }
    if !found {
        return None;
    }
    let mut cells = vec![];
    let mut q = gk * w + gi;
    while q >= 0 {
        cells.push(mid(q % w, q / w));
        q = came[q as usize];
    }
    cells.reverse();
    let mut pts = vec![a];
    if cells.len() > 2 {
        pts.extend_from_slice(&cells[1..cells.len() - 1]);
    }
    pts.push(b);
    let mut out = vec![pts[0]];
    let mut i = 0;
    while i < pts.len() - 1 {
        let mut j = pts.len() - 1;
        while j > i + 1 && !holds(pts[i], pts[j], kernel) {
            j -= 1;
        }
        out.push(pts[j]);
        i = j;
    }
    if out.windows(2).any(|p| !holds(p[0], p[1], kernel)) {
        return None;
    }
    Some(out)
}

/// The JS's own binary heap (ties fall as it lets them): push sifts up while the parent is greater.
fn push(heap: &mut Vec<(f64, i64, i64)>, n: (f64, i64, i64)) {
    heap.push(n);
    let mut i = heap.len() - 1;
    while i > 0 {
        let p = (i - 1) >> 1;
        if heap[p].0 <= heap[i].0 {
            break;
        }
        heap.swap(p, i);
        i = p;
    }
}

/// Its pop: the last into the top, sifted down to the smaller child.
fn pop(heap: &mut Vec<(f64, i64, i64)>) -> (f64, i64, i64) {
    let top = heap[0];
    let last = heap.pop().unwrap_or(top);
    if !heap.is_empty() {
        heap[0] = last;
        let mut i = 0;
        loop {
            let (l, r) = (2 * i + 1, 2 * i + 2);
            let mut m = i;
            if l < heap.len() && heap[l].0 < heap[m].0 {
                m = l;
            }
            if r < heap.len() && heap[r].0 < heap[m].0 {
                m = r;
            }
            if m == i {
                break;
            }
            heap.swap(m, i);
            i = m;
        }
    }
    top
}

fn num(v: Option<&Value>) -> f64 {
    v.and_then(Value::as_f64).unwrap_or(f64::NAN)
}

fn pt_of(v: &Value) -> Pt {
    (num(v.get("x")), num(v.get("z")))
}

/// `aimOf(leg)`: a leg's aim in native units, its own point, else its window's middle.
fn aim_of(leg: &Value) -> Pt {
    match leg.get("at").filter(|v| dfo_rulesc::js::truthy(Some(v))) {
        Some(at) => pt_of(at),
        None => {
            let w = sea_leg_window(num(leg.get("x")), num(leg.get("y")));
            (w.0 + MP_WORLD_UNITS / 2.0, w.1 + MP_WORLD_UNITS / 2.0)
        }
    }
}

/// `pixelOf(p)`: the map pixel a native point stands in.
fn pixel_of(p: Pt) -> (f64, f64) {
    ((p.0 / MP_WORLD_UNITS).floor(), 499.0 - (p.1 / MP_WORLD_UNITS).floor())
}

/// `roundLand(a, b, kernel, water)`: the points round the kernel's land between `a` and `b` (neither end), or none:
/// the line holds, or there is no way round.
fn round_land(a: Pt, b: Pt, kernel: Sea, water: Sea) -> Vec<Pt> {
    let mut k = |x: f64, z: f64| kernel(x, z);
    let KernelLine::Blocked { x: ox, z: oz } = kernel_line(a, b, Some(&mut k), true, true) else { return vec![] };
    let back = kernel_line(b, a, Some(&mut k), true, true);
    let l = hypot2(b.0 - a.0, b.1 - a.1);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    let (ux, uz) = ((b.0 - a.0) / l, (b.1 - a.1) / l);
    let at = |p: Pt| (p.0 - a.0) * ux + (p.1 - a.1) * uz;
    let s0 = max(0.0, at((ox, oz)) - MEND_PAD);
    let back = match back {
        KernelLine::Clear => (ox, oz),
        KernelLine::Blocked { x, z } => (x, z),
    };
    let s1 = min(l, at(back) + MEND_PAD);
    let (cut0, cut1) = (s0 > 0.0, s1 < l);
    let p0 = if cut0 { (a.0 + ux * s0, a.1 + uz * s0) } else { a };
    let p1 = if cut1 { (a.0 + ux * s1, a.1 + uz * s1) } else { b };
    if (cut0 && !kernel(p0.0, p0.1)) || (cut1 && !kernel(p1.0, p1.1)) {
        return vec![];
    }
    let Some(way) = sub_way(p0, p1, water, kernel) else { return vec![] };
    let mut out = vec![];
    if cut0 {
        out.push(p0);
    }
    if way.len() > 2 {
        out.extend_from_slice(&way[1..way.len() - 1]);
    }
    if cut1 {
        out.push(p1);
    }
    out
}

/// `mendSeaLegs(legs, start, kernel, waterPx)`: the legs with their sailed crossings of the kernel's land mended.
/// `start` the traveller's native point (the first leg's line is from it when she starts afloat), `kernel` the
/// kernel's sea (None: the legs as they were), `water_px` the planner's water at a map pixel.
pub fn mend_sea_legs(
    legs: &[Value],
    start: Option<Pt>,
    kernel: Option<Sea>,
    water_px: &dyn Fn(f64, f64) -> bool,
) -> Vec<Value> {
    let Some(kernel) = kernel else { return legs.to_vec() };
    let water = |x: f64, z: f64| {
        let p = pixel_of((x, z));
        water_px(p.0, p.1)
    };
    let mut out = vec![];
    let kind = |l: &Value| l.get("kind").and_then(Value::as_str).map(str::to_owned);
    let mut prev = start;
    let mut afloat = legs.first().and_then(kind).as_deref() == Some("sea");
    for leg in legs {
        let k = kind(leg);
        let sea = k.as_deref() == Some("sea");
        if let (true, true, Some(p)) = (sea, afloat, prev) {
            for q in round_land(p, aim_of(leg), kernel, &water) {
                let (x, y) = pixel_of(q);
                out.push(json!({ "x": x, "y": y, "kind": "sea", "at": { "x": q.0, "z": q.1 } }));
            }
        }
        out.push(leg.clone());
        if sea || k.as_deref() == Some("embark") {
            prev = Some(aim_of(leg));
            afloat = true;
        } else {
            prev = leg.get("at").filter(|v| !v.is_null()).map(pt_of);
            afloat = false;
        }
    }
    out
}
