//! The ships a journey's hand steers round (src/systems/naval/seaClearance.js): how far along a look the first hull
//! stands, her way led on, so the hand on a crossing's helm treats a hull as land.
// The JS's own shape: `!(a >= b)` is true for a NaN where `a < b` is not.
#![allow(clippy::neg_cmp_op_on_partial_ord, clippy::manual_range_contains)]

use dfo_motor::jsmath::{hypot2, hypot3, max, min};
use dfo_sea::ballistics::{segment_box_entry, OrientedBox};

/// The water the hand keeps off another ship's side (m).
pub const HULL_CLEAR_M: f64 = 6.0;
/// How far ahead in time (s) a ship under way is looked for, in steps of HULL_LEAD_STEP_S.
pub const HULL_LEAD_S: f64 = 8.0;
pub const HULL_LEAD_STEP_S: f64 = 2.0;
/// A way slower than this (m/s) is a ship lying still.
pub const HULL_LEAD_MIN_MPS: f64 = 0.5;

/// A hull and where its way `v` (flat, m/s) carries it (`ledHulls`): the box, and its copies HULL_LEAD_STEP_S apart
/// out to HULL_LEAD_S while it makes HULL_LEAD_MIN_MPS or more.
pub fn led_hulls(bx: &OrientedBox, v: Option<[f64; 3]>) -> Vec<OrientedBox> {
    let w = v.unwrap_or([0.0; 3]);
    let sp = hypot2(w[0], w[2]);
    if !(sp >= HULL_LEAD_MIN_MPS) {
        return vec![*bx];
    }
    let mut out = vec![*bx];
    let mut t = HULL_LEAD_STEP_S;
    while t <= HULL_LEAD_S + 1e-9 {
        out.push(OrientedBox { c: [bx.c[0] + w[0] * t, bx.c[1], bx.c[2] + w[2] * t], ..*bx });
        t += HULL_LEAD_STEP_S;
    }
    out
}

/// Metres along a flat look from `p` (`dx`, `dz` a unit direction) to the first of `boxes` grown by `clear`, within
/// `far`; Infinity where none stands (`hullAlong`). A look from within a hull's clearance stops at her side, and one
/// leading away from her side does not stop for her.
pub fn hull_along<'a>(
    p: [f64; 3],
    dx: f64,
    dz: f64,
    far: f64,
    boxes: impl IntoIterator<Item = &'a OrientedBox>,
    clear: f64,
) -> f64 {
    let mut best = f64::INFINITY;
    for bx in boxes {
        let r = hypot3(bx.h[0], bx.h[1], bx.h[2]) + clear;
        let (ox, oz) = (bx.c[0] - p[0], bx.c[2] - p[2]);
        let along = max(0.0, min(far, ox * dx + oz * dz));
        if hypot2(ox - dx * along, oz - dz * along) > r {
            continue;
        }
        let a = [p[0], bx.c[1], p[2]];
        let b = [p[0] + dx * far, bx.c[1], p[2] + dz * far];
        let mut hit = segment_box_entry(a, b, bx, clear);
        if matches!(hit, Some((t, _, _)) if t == 0.0) {
            hit = segment_box_entry(a, b, bx, 0.0);
        }
        match hit {
            Some((t, _, _)) if t != 0.0 => best = min(best, t * far),
            _ => {}
        }
    }
    best
}

/// The hulls about her (`createSeaHulls`' `hulls()`): each box with its way, `None` for a hull lying still (my other
/// boats). The host gathers them: the sea's ships afloat, peers' boats, my boats but the one at my helm.
pub type SeaHull = (OrientedBox, Option<[f64; 3]>);

/// `createSeaHulls(...).boxes()`: the hulls as they stand.
pub fn sea_boxes(hulls: &[SeaHull]) -> Vec<OrientedBox> {
    hulls.iter().map(|h| h.0).collect()
}

/// `createSeaHulls(...).along(p, dx, dz, far)`: the hand's look, a hull under way where her way carries her too.
pub fn sea_along(hulls: &[SeaHull], p: [f64; 3], dx: f64, dz: f64, far: f64) -> f64 {
    let all: Vec<OrientedBox> =
        hulls.iter().flat_map(|(b, v)| if v.is_some() { led_hulls(b, *v) } else { vec![*b] }).collect();
    hull_along(p, dx, dz, far, &all, HULL_CLEAR_M)
}

/// `createSeaHulls(...).ahead(p, dx, dz, far)`: the first hull along a look, `(d, way)` with `way` her speed (m/s).
pub fn sea_ahead(hulls: &[SeaHull], p: [f64; 3], dx: f64, dz: f64, far: f64) -> (f64, f64) {
    let (mut d, mut way) = (f64::INFINITY, 0.0);
    for (b, v) in hulls {
        let t = hull_along(p, dx, dz, far, &led_hulls(b, *v), HULL_CLEAR_M);
        if t < d {
            d = t;
            let w = v.unwrap_or([0.0; 3]);
            way = hypot2(w[0], w[2]);
        }
    }
    (d, way)
}
