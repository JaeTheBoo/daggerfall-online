//! THE MOLTEN RIM (`src/net/eliteGates/egLaw.js` egMoltenRim): a Court's outer magma and its causeways.

use dfo_events::elite::floor::{eg_bears, eg_by_height};
use dfo_events::elite::shape::{sh_lane, sh_ring, Shape};
use serde_json::Value;

use super::{law_of, list, nan, num, text};
use crate::shared::jsmath;

/// A disc wider than this has a rim (m).
pub const EG_RIM_DISC_M: f64 = 8.0;
/// The rim's magma inside the disc's edge (m).
pub const EG_RIM_IN_M: f64 = 3.0;
/// ...and past it (m).
pub const EG_RIM_OUT_M: f64 = 2.0;
/// A causeway is this much wider than its way (m).
pub const EG_RIM_WAY_PAD_M: f64 = 1.0;
/// A causeway runs this far past the magma either side (m).
pub const EG_RIM_WAY_IN_M: f64 = 0.5;

/// The Molten Rim: its rings, its ways, and (in a hall that judges by height) each one's floor height.
#[derive(Clone, Debug, PartialEq)]
pub struct Rim {
    /// The magma, a ring a disc.
    pub rings: Vec<Shape>,
    /// The causeways.
    pub ways: Vec<Shape>,
    /// The rings' heights and the ways' (only in a hall that judges by height).
    pub ys: Option<(Vec<f64>, Vec<f64>)>,
}

impl Rim {
    /// As the JS answers it.
    pub fn to_json(&self) -> Value {
        let mut o = serde_json::json!({
            "rings": self.rings.iter().map(Shape::to_json).collect::<Vec<_>>(),
            "ways": self.ways.iter().map(Shape::to_json).collect::<Vec<_>>(),
        });
        if let Some((r, w)) = &self.ys {
            o["ys"] = serde_json::json!({ "rings": r, "ways": w });
        }
        o
    }
}

/// `egMoltenRim(spec)`.
pub fn eg_molten_rim(spec: &Value) -> Rim {
    let by_h = eg_by_height(law_of(spec));
    let mut ends: Vec<[f64; 4]> = Vec::new();
    for q in list(spec, "steps") {
        let after = nan(q, "after");
        let hd = num(q, "hd").unwrap_or(0.0);
        if num(q, "road").unwrap_or(0.0) == 0.0 && after > 0.0 && (hd == 0.0 || hd.is_nan()) {
            ends.push([
                nan(q, "x"),
                nan(q, "z") + nan(q, "d") / 2.0 + after,
                nan(q, "w") / 2.0,
                num(q, "ya").unwrap_or(f64::NAN),
            ]);
        }
    }
    for l in list(spec, "lanes") {
        let y = num(l, "y").unwrap_or(0.0);
        ends.push([nan(l, "ax"), nan(l, "az"), nan(l, "hw"), y]);
        ends.push([nan(l, "bx"), nan(l, "bz"), nan(l, "hw"), y]);
    }
    for b in list(spec, "bands") {
        let y = num(b, "y").unwrap_or(0.0);
        ends.push([nan(b, "x"), nan(b, "z0"), nan(b, "halfW"), y]);
        ends.push([nan(b, "x"), nan(b, "z1"), nan(b, "halfW"), y]);
    }
    for q in list(spec, "ramps") {
        ends.push([nan(q, "ax"), nan(q, "az"), nan(q, "hw"), nan(q, "y0")]);
        ends.push([nan(q, "bx"), nan(q, "bz"), nan(q, "hw"), nan(q, "y1")]);
    }
    let (mut rings, mut ways, mut ry, mut wy) = (vec![], vec![], vec![], vec![]);
    for f in list(spec, "fl") {
        let r = nan(f, "r");
        if text(f, "t") != "d" || !(r > EG_RIM_DISC_M) {
            continue;
        }
        let (fx, fz, fy) = (nan(f, "x"), nan(f, "z"), num(f, "y").unwrap_or(0.0));
        let (r0, r1) = (r - EG_RIM_IN_M, r + EG_RIM_OUT_M);
        rings.push(sh_ring(fx, fz, r0, r1));
        ry.push(fy);
        for &[x, z, hw, ey] in &ends {
            let d = jsmath::hypot2(x - fx, z - fz);
            if !(d > 0.0) || d < r0 - EG_RIM_WAY_IN_M || d > r1 + EG_RIM_WAY_IN_M {
                continue;
            }
            if by_h && !eg_bears(fy, ey) {
                continue;
            }
            let (ux, uz) = ((x - fx) / d, (z - fz) / d);
            let (a, b) = (r0 - EG_RIM_WAY_IN_M, r1 + EG_RIM_WAY_IN_M);
            ways.push(sh_lane(fx + ux * a, fz + uz * a, fx + ux * b, fz + uz * b, 2.0 * hw + EG_RIM_WAY_PAD_M));
            wy.push(fy);
        }
    }
    Rim { rings, ways, ys: by_h.then_some((ry, wy)) }
}
