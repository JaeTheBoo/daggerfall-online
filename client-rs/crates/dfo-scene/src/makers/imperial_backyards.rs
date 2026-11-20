//! Port of src/world/imperialBackyards.js `fabricBackyard`: a fabric building's yard, the biggest rectangle of its own
//! court behind it within reach of its door, in its record's frame. `fabricRecordOrigin` and `fabricBackyardOf` wait
//! on src/world/imperialFabricBuildings.js (`subRecordFrame`, `fabricCellBuildings`), which is not ported yet.

// `!(x > k)` and the open range tests keep the JS's NaN answers.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use super::fabric::{fabric_cell, ground, in_quad, outward_of, Plot, Quad, WELL_EAVE, WELL_R, WELL_RIDGE};
use super::imperial::IMPERIAL_CELLS;
use super::imperial_city::{point_seg, P2};
use super::imperial_homes::fabric_ground_at;
use super::js::{atan2, cos, sin};
use super::mournhold::BLOCK_M;
use dfo_js::jsmath::hypot;
use std::collections::HashSet;

/// The survey's step and its edges' walk; the gap off the party walls and between two yards; the gap off the house's
/// own back wall; a yard's smallest side; how far from its door a yard reaches; how far before the line of its back
/// wall another building reaches to bound it (metres).
pub mod backyard {
    pub const STEP: f64 = 0.5;
    pub const WALK: f64 = 0.05;
    pub const SIDE: f64 = 0.4;
    pub const BACK: f64 = 0.3;
    pub const MIN: f64 = 2.0;
    pub const REACH: f64 = 36.0;
    pub const FRONT: f64 = 1.0;
}
use backyard::*;

const HALF: f64 = (IMPERIAL_CELLS / 2) as f64;
const B: f64 = BLOCK_M;
/// A well's roof over the ground about it, the ground law's pad past it.
const WELL_ROOF: [f64; 2] = [WELL_R + WELL_EAVE + 0.3, WELL_RIDGE + 0.3];

/// A point's distance to a quad - 0 inside it.
fn gap_to(q: &Quad, x: f64, z: f64) -> f64 {
    if in_quad(q, x, z) {
        return 0.0;
    }
    (0..4).map(|i| point_seg(x, z, q[i], q[(i + 1) % 4])).fold(f64::INFINITY, f64::min)
}
fn min_of(v: impl Iterator<Item = f64>) -> f64 {
    v.fold(f64::INFINITY, f64::min)
}
fn max_of(v: impl Iterator<Item = f64>) -> f64 {
    v.fold(f64::NEG_INFINITY, f64::max)
}

/// A yard: `lot` [x0, z0, x1, z1] on the scene's axes (x east, z north) turned by `turn` radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Backyard {
    pub lot: [f64; 4],
    pub turn: f64,
}

struct Rival {
    q: Quad,
    bx: [f64; 4],
    d: f64,
}

/// `fabricBackyard(b, at)`: the yard of a fabric building on plot `p` whose door is on front `edge`, from `at` (its
/// record's origin or its door, the city's metres). None where it has no court of its own.
pub fn fabric_backyard(p: &Plot, edge: usize, at: P2) -> Option<Backyard> {
    if edge > 3 || (p.out & 15) != 1 << edge {
        return None; // a street front, and one
    }
    let k = (edge + 2) & 3;
    let (a, bq, n) = (p.q[k], p.q[(k + 1) & 3], outward_of(&p.q, k));
    let len = hypot(&[bq[0] - a[0], bq[1] - a[1]]);
    let t = [(bq[0] - a[0]) / len, (bq[1] - a[1]) / len];
    if !(len >= 2.0 * SIDE + MIN) {
        return None;
    }
    let far = 2.0 * REACH + SIDE;
    let mut rivals: Vec<Rival> = Vec::new();
    let mut roofs: Vec<P2> = Vec::new();
    // a plot's key is its identity: the same plot stands in each cell near it
    let mut seen: HashSet<u32> = HashSet::from([p.key]);
    let row = |v: f64| (v / B + HALF).floor() as i32;
    for r in row(at[1] - far)..=row(at[1] + far) {
        for c in row(at[0] - far)..=row(at[0] + far) {
            let l = fabric_cell(r, c);
            for q in &l.near {
                if !seen.insert(q.key) {
                    continue;
                }
                if q.back || !q.q.iter().any(|v| (v[0] - a[0]) * n[0] + (v[1] - a[1]) * n[1] > FRONT) {
                    continue;
                }
                let bx = [
                    min_of(q.q.iter().map(|v| v[0])),
                    min_of(q.q.iter().map(|v| v[1])),
                    max_of(q.q.iter().map(|v| v[0])),
                    max_of(q.q.iter().map(|v| v[1])),
                ];
                let d =
                    hypot(&[(bx[0] - at[0]).max(0.0).max(at[0] - bx[2]), (bx[1] - at[1]).max(0.0).max(at[1] - bx[3])]);
                if d <= far {
                    rivals.push(Rival { q: q.q, bx, d });
                }
            }
            for &w in &l.ground.wells {
                if !roofs.iter().any(|o| o[0] == w[0] && o[1] == w[1]) {
                    roofs.push(w);
                }
            }
        }
    }
    rivals.sort_by(|x, y| x.d.partial_cmp(&y.d).unwrap_or(std::cmp::Ordering::Equal));
    // whether the point `u` along the wall and `v` out from it is its own open court, within reach of its door
    let open = |u: f64, v: f64| {
        let x = a[0] + t[0] * u + n[0] * v;
        let z = a[1] + t[1] * u + n[1] * v;
        let mine = v + SIDE;
        if !(hypot(&[x - at[0], z - at[1]]) <= REACH) {
            return false;
        }
        if roofs.iter().any(|w| (x - w[0]).abs() < WELL_ROOF[0] && (z - w[1]).abs() < WELL_ROOF[1]) {
            return false;
        }
        for o in &rivals {
            let b = o.bx;
            if hypot(&[(b[0] - x).max(0.0).max(x - b[2]), (b[1] - z).max(0.0).max(z - b[3])]) < mine
                && gap_to(&o.q, x, z) < mine
            {
                return false;
            }
        }
        fabric_ground_at(x, z) == ground::COURT
    };
    let cols = ((len - 2.0 * SIDE) / STEP).ceil() as usize + 1;
    let mut us = Vec::with_capacity(cols);
    let mut depth = Vec::with_capacity(cols);
    for m in 0..cols {
        let u = (SIDE + m as f64 * STEP).min(len - SIDE);
        let mut last = 0.0;
        let mut v = BACK;
        while open(u, v) {
            last = v;
            v += STEP;
        }
        us.push(u);
        depth.push(last);
    }
    let mut best: Option<[f64; 3]> = None;
    let mut area = 0.0;
    for i in 0..cols {
        let mut d = f64::INFINITY;
        for j in i..cols {
            d = d.min(depth[j]);
            let w = us[j] - us[i];
            let ar = w * (d - BACK);
            if w >= MIN && d - BACK >= MIN && ar > area {
                area = ar;
                best = Some([us[i], us[j], d]);
            }
        }
    }
    let [mut u0, mut u1, mut v1] = best?;
    let mut v0 = BACK;
    let clear = |a: f64, b: f64, c: f64, d: f64| {
        let m = (hypot(&[c - a, d - b]) / WALK).ceil();
        let mut i = 0.0;
        while i <= m {
            if !open(a + ((c - a) * i) / m, b + ((d - b) * i) / m) {
                return false;
            }
            i += 1.0;
        }
        true
    };
    loop {
        if u1 - u0 < MIN || v1 - v0 < MIN {
            return None;
        }
        if !clear(u0, v1, u1, v1) {
            v1 -= STEP / 2.0;
        } else if !clear(u0, v0, u0, v1) {
            u0 += STEP / 2.0;
        } else if !clear(u1, v0, u1, v1) {
            u1 -= STEP / 2.0;
        } else if !clear(u0, v0, u1, v0) {
            v0 += STEP / 2.0;
        } else {
            break;
        }
    }
    let turn = atan2(-t[1], t[0]);
    let (cs, sn) = (cos(turn), sin(turn));
    let corners = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]].map(|[u, v]| {
        let x = a[0] + t[0] * u + n[0] * v - at[0];
        let z = at[1] - (a[1] + t[1] * u + n[1] * v);
        [x * cs + z * sn, z * cs - x * sn]
    });
    let lot = [
        min_of(corners.iter().map(|c| c[0])),
        min_of(corners.iter().map(|c| c[1])),
        max_of(corners.iter().map(|c| c[0])),
        max_of(corners.iter().map(|c| c[1])),
    ];
    Some(Backyard { lot, turn })
}
