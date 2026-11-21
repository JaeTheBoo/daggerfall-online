//! Past the Bay a road is drawn as a curve (`src/world/road/roadCurves.js`): each compass byte's quadratics in its
//! pixel's tile frame, their polylines, a point's distance from the road line and a bend's apex. The curved painter
//! (curveField, paintCurvedPaths) is not here: this is the geometry the verge and the walk read.

use crate::arena_roads::DIR_DELTA;
use std::sync::OnceLock;

/// A pixel's tiles a side.
pub const CURVE_DIM: f64 = 128.0;
const MID: f64 = CURVE_DIM / 2.0;
/// How finely a curve is cut into straight runs.
pub const CURVE_STEPS: usize = 32;
/// A road's half width, tiles.
pub const ROAD_HALF: f64 = 1.0;
/// Past a road's paving, its shoulder, tiles.
pub const ROAD_SHOULDER: f64 = 0.9;
/// A track's half width, tiles.
pub const TRACK_HALF: f64 = 0.75;
/// A junction's paving round its centre, tiles.
pub const JUNCTION_R: f64 = 2.5;

/// A quadratic: [ax, ay, cx, cy, bx, by].
pub type Quad = [f64; 6];

/// The curves a byte draws and whether a junction's hub is paved round its centre.
#[derive(Clone, Debug, PartialEq)]
pub struct Curves {
    pub curves: Vec<Quad>,
    pub hub: bool,
}

/// Each bit's edge point, tiles (x east, y north): the edge's middle for a cardinal, the corner for a diagonal.
fn exit(bit: u8) -> Option<[f64; 2]> {
    DIR_DELTA.iter().find(|d| d.0 == bit).map(|&(_, dx, dy)| [MID + MID * dx as f64, MID - MID * dy as f64])
}

fn build(b: u8) -> Curves {
    let ks: Vec<usize> = (0..8).filter(|&k| b & DIR_DELTA[k].0 != 0).collect();
    let mut out = Vec::new();
    let ex = |k: usize| exit(DIR_DELTA[k].0).expect("a compass bit");
    let quad = |out: &mut Vec<Quad>, ka: usize, kb: usize| {
        let (a, c) = (ex(ka), ex(kb));
        out.push([a[0], a[1], MID, MID, c[0], c[1]]);
    };
    let end = |out: &mut Vec<Quad>, ka: usize| {
        let a = ex(ka);
        out.push([a[0], a[1], (a[0] + MID) / 2.0, (a[1] + MID) / 2.0, MID, MID]);
    };
    match ks.len() {
        0 => {}
        1 => end(&mut out, ks[0]),
        2 => quad(&mut out, ks[0], ks[1]),
        _ => {
            let mut paired = [false; 8];
            for i in 0..ks.len() {
                for j in i + 1..ks.len() {
                    let d = ks[i].abs_diff(ks[j]);
                    if d.min(8 - d) >= 3 {
                        quad(&mut out, ks[i], ks[j]);
                        paired[ks[i]] = true;
                        paired[ks[j]] = true;
                    }
                }
            }
            for &k in &ks {
                if !paired[k] {
                    end(&mut out, k);
                }
            }
        }
    }
    Curves { curves: out, hub: ks.len() > 2 }
}

fn table() -> &'static Vec<(Curves, Vec<Vec<f64>>)> {
    static T: OnceLock<Vec<(Curves, Vec<Vec<f64>>)>> = OnceLock::new();
    T.get_or_init(|| {
        (0..=255u8)
            .map(|b| {
                let c = build(b);
                let polys = c.curves.iter().map(curve_polyline).collect();
                (c, polys)
            })
            .collect()
    })
}

/// curvesOf: the curves a byte draws.
pub fn curves_of(bits: u8) -> &'static Curves {
    &table()[bits as usize].0
}

/// curvePolyline: a quadratic's CURVE_STEPS + 1 points as [x0, y0, x1, y1, ...].
pub fn curve_polyline(q: &Quad) -> Vec<f64> {
    let mut p = vec![0.0; 2 * (CURVE_STEPS + 1)];
    for s in 0..=CURVE_STEPS {
        let t = s as f64 / CURVE_STEPS as f64;
        let u = 1.0 - t;
        p[2 * s] = u * u * q[0] + 2.0 * u * t * q[2] + t * t * q[4];
        p[2 * s + 1] = u * u * q[1] + 2.0 * u * t * q[3] + t * t * q[5];
    }
    p
}

/// The distance from (x, y) to the segment (ax, ay)-(bx, by).
fn seg_dist(x: f64, y: f64, ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let (ex, ey) = (bx - ax, by - ay);
    let l = ex * ex + ey * ey;
    let t = if l > 0.0 { ((x - ax) * ex + (y - ay) * ey) / l } else { 0.0 };
    let t = t.clamp(0.0, 1.0);
    let (dx, dy) = (x - ax - t * ex, y - ay - t * ey);
    (dx * dx + dy * dy).sqrt()
}

fn min3(a: f64, b: f64, c: f64) -> f64 {
    a.min(b).min(c)
}
fn max3(a: f64, b: f64, c: f64) -> f64 {
    a.max(b).max(c)
}

/// curveDistance: how far (x, y) stands from a byte's road line, tiles, less the junction's paving where the hub is
/// nearer; infinite for a byte with no curve.
pub fn curve_distance(bits: u8, x: f64, y: f64) -> f64 {
    let (c, polys) = &table()[bits as usize];
    let mut best = f64::INFINITY;
    for (q, p) in c.curves.iter().zip(polys) {
        // a quadratic lies inside the box of its three points: a point farther from that box than the best is passed
        let bx = max3(min3(q[0], q[2], q[4]) - x, 0.0, x - max3(q[0], q[2], q[4]));
        let by = max3(min3(q[1], q[3], q[5]) - y, 0.0, y - max3(q[1], q[3], q[5]));
        if bx * bx + by * by >= best * best {
            continue;
        }
        for s in 0..CURVE_STEPS {
            let d = seg_dist(x, y, p[2 * s], p[2 * s + 1], p[2 * s + 2], p[2 * s + 3]);
            if d < best {
                best = d;
            }
        }
    }
    if c.hub {
        let (dx, dy) = (x - MID, y - MID);
        let d = (dx * dx + dy * dy).sqrt() - (JUNCTION_R - ROAD_HALF);
        if d < best {
            best = d.max(0.0);
        }
    }
    best
}

/// curveApex: the point of a byte's curve halfway between the bit a walk comes in by and the one it leaves by; the
/// centre for a way straight through or a pair the byte draws no curve for.
pub fn curve_apex(bits: u8, in_bit: u8, out_bit: u8) -> [f64; 2] {
    let (Some(a), Some(b)) = (exit(in_bit), exit(out_bit)) else { return [MID, MID] };
    for q in &curves_of(bits).curves {
        let ends = (q[0] == a[0] && q[1] == a[1] && q[4] == b[0] && q[5] == b[1])
            || (q[0] == b[0] && q[1] == b[1] && q[4] == a[0] && q[5] == a[1]);
        if ends && q[2] == MID && q[3] == MID {
            return [0.25 * q[0] + 0.5 * MID + 0.25 * q[4], 0.25 * q[1] + 0.5 * MID + 0.25 * q[5]];
        }
    }
    [MID, MID]
}
