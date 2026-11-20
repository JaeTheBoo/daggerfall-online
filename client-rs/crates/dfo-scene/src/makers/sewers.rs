//! src/world/imperialSewers.js: the sewers' mains under the city's roads and the branches under the fabric's streets, as far as
//! their covers in the street (the manholes and grates the fabric's cell models lay).

// The JS's own tests kept as written: `!(a < b)` is true for NaN, `x % n == 0` reads as the JS's.
#![allow(
    clippy::neg_cmp_op_on_partial_ord,
    clippy::manual_is_multiple_of,
    clippy::manual_range_contains,
    clippy::manual_clamp
)]

use super::fabric::fabric_streets_in;
use super::imperial::polar;
use super::imperial_city::m as I;
use super::imperial_city::{hy, imperial_roads, RoadKind, P2};
use std::sync::OnceLock;

pub const MAIN_W: f64 = 2.4;
pub const BRANCH_W: f64 = 1.2;
pub const MANHOLE_EVERY: f64 = 60.0;
pub const BRANCH_MANHOLE: f64 = 40.0;
pub const COVER_R: f64 = 0.6;
pub const GATE_OUT: f64 = 0.4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MainKind {
    Radial,
    Outfall,
    Ring,
    Way,
}

/// A main's run: a radial's bearing `b` or a ring's radius `r`, and its path.
pub struct Main {
    pub kind: MainKind,
    pub b: f64,
    pub r: f64,
    pub path: Vec<P2>,
}

/// imperialSewerMains, in its order. An outfall's path is left empty: no cover lies on one.
pub fn imperial_sewer_mains() -> &'static [Main] {
    static M: OnceLock<Vec<Main>> = OnceLock::new();
    M.get_or_init(|| {
        let roads = imperial_roads();
        let mut out = vec![];
        let mut radials: Vec<_> =
            roads.iter().filter(|r| matches!(r.kind, RoadKind::Avenue | RoadKind::Radial)).collect();
        dfo_js::sort_by(&mut radials, |a, b| a.b - b.b);
        for rd in &radials {
            let head =
                if rd.kind == RoadKind::Avenue { (I::WAY_R0 + I::WAY_R1) / 2.0 } else { I::PALACE_WALL_R + 10.0 };
            out.push(Main {
                kind: MainKind::Radial,
                b: rd.b,
                r: 0.0,
                path: vec![polar(rd.b, head), polar(rd.b, I::CITY_WALL_R)],
            });
            out.push(Main { kind: MainKind::Outfall, b: rd.b, r: 0.0, path: vec![] });
        }
        for ring in roads.iter().filter(|r| matches!(r.kind, RoadKind::Ring | RoadKind::Way)) {
            let meets: Vec<_> = if ring.kind == RoadKind::Way {
                radials.iter().filter(|rd| rd.kind == RoadKind::Avenue).collect()
            } else {
                radials.iter().collect()
            };
            for k in 0..meets.len() {
                let a = meets[k].b;
                let b = if k + 1 < meets.len() { meets[k + 1].b } else { meets[0].b + 360.0 };
                let mid = (a + b) / 2.0;
                for rb in [a, b] {
                    let path = (0..=8).map(|i| polar(mid + ((rb - mid) * i as f64) / 8.0, ring.r)).collect();
                    out.push(Main {
                        kind: if ring.kind == RoadKind::Way { MainKind::Way } else { MainKind::Ring },
                        b: 0.0,
                        r: ring.r,
                        path,
                    });
                }
            }
        }
        out
    })
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CoverKind {
    Manhole,
    Grate,
}

#[derive(Clone, Copy, Debug)]
pub struct Cover {
    pub at: P2,
    pub kind: CoverKind,
}

fn run_before(m: &Main, i: usize) -> f64 {
    let mut s = 0.0;
    for k in 0..i {
        s += hy(m.path[k + 1][0] - m.path[k][0], m.path[k + 1][1] - m.path[k][1]);
    }
    s
}

/// sewerCoversIn: the mains' manholes and grates inside a rectangle.
pub fn sewer_covers_in(x0: f64, z0: f64, x1: f64, z1: f64) -> Vec<Cover> {
    let roads = imperial_roads();
    let width_of = |m: &Main| {
        if m.kind == MainKind::Radial {
            roads.iter().find(|r| matches!(r.kind, RoadKind::Avenue | RoadKind::Radial) && r.b == m.b)
        } else {
            roads.iter().find(|r| matches!(r.kind, RoadKind::Ring | RoadKind::Way) && r.r == m.r)
        }
        .map_or(16.0, |r| r.w)
    };
    let mut out = vec![];
    for m in imperial_sewer_mains() {
        if m.kind == MainKind::Outfall {
            continue;
        }
        let w = width_of(m);
        for i in 0..m.path.len().saturating_sub(1) {
            let a = m.path[i];
            let b = m.path[i + 1];
            let len = hy(b[0] - a[0], b[1] - a[1]);
            if a[0].max(b[0]) < x0 - w || a[0].min(b[0]) > x1 + w || a[1].max(b[1]) < z0 - w || a[1].min(b[1]) > z1 + w
            {
                continue;
            }
            let t = [(b[0] - a[0]) / len, (b[1] - a[1]) / len];
            let n = [-t[1], t[0]];
            let rb = run_before(m, i);
            let mut s = (1e-6 + rb / MANHOLE_EVERY).ceil() * MANHOLE_EVERY - rb;
            while s < len {
                let p = [a[0] + t[0] * s, a[1] + t[1] * s];
                s += MANHOLE_EVERY;
                if p[0] < x0 || p[0] >= x1 || p[1] < z0 || p[1] >= z1 {
                    continue;
                }
                out.push(Cover { at: p, kind: CoverKind::Manhole });
                for side in [1.0, -1.0] {
                    out.push(Cover {
                        at: [p[0] + n[0] * side * (w / 2.0 - GATE_OUT), p[1] + n[1] * side * (w / 2.0 - GATE_OUT)],
                        kind: CoverKind::Grate,
                    });
                }
            }
        }
    }
    out
}

/// sewerBranchesIn's covers: a manhole every BRANCH_MANHOLE along each of a cell's streets.
pub fn sewer_branch_covers(r: i32, c: i32) -> Vec<Cover> {
    let mut covers = vec![];
    for br in fabric_streets_in(r, c) {
        let len = hy(br.b[0] - br.a[0], br.b[1] - br.a[1]);
        let mut s = BRANCH_MANHOLE / 2.0;
        while s < len {
            covers.push(Cover {
                at: [br.a[0] + ((br.b[0] - br.a[0]) * s) / len, br.a[1] + ((br.b[1] - br.a[1]) * s) / len],
                kind: CoverKind::Manhole,
            });
            s += BRANCH_MANHOLE;
        }
    }
    covers
}
