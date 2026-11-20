//! The shot field's box tests (src/systems/naval/navalShots.js): how near a point or a ball's path comes to a hull
//! box. `createShotField` (the balls' flight, barrels, flotsam and the hits it judges) is not ported here.

use dfo_motor::jsmath::{hypot3, max, min};
use dfo_sea::ballistics::{to_box_local, OrientedBox};

pub const NEAR_MISS_M: f64 = 8.0;
pub const BALL_LIFE: f64 = 9.0;
pub const BALL_STEP_S: f64 = 0.1;
pub const FLOAT_DRIFT: f64 = 0.1;
pub const BARREL_ARM: f64 = 1.6;
pub const FLOTSAM_REACH: f64 = 3.0;

/// `boxGap`: how far a point is from a box (0 inside it).
pub fn box_gap(b: &OrientedBox, p: [f64; 3]) -> f64 {
    let l = to_box_local(b, p);
    let g = |i: usize| max(0.0, l[i].abs() - b.h[i]);
    hypot3(g(0), g(1), g(2))
}

/// `segmentNearBox`: a segment's nearest point to a box over its first `up_to` share, as `(u, gap, point)`. The gap
/// is convex along a line, so a search by thirds finds its least.
pub fn segment_near_box(a: [f64; 3], b: [f64; 3], bx: &OrientedBox, up_to: f64) -> (f64, f64, [f64; 3]) {
    let at = |u: f64| [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u, a[2] + (b[2] - a[2]) * u];
    let (mut lo, mut hi) = (0.0, max(0.0, min(1.0, up_to)));
    for _ in 0..40 {
        let m1 = lo + (hi - lo) / 3.0;
        let m2 = hi - (hi - lo) / 3.0;
        if box_gap(bx, at(m1)) <= box_gap(bx, at(m2)) {
            hi = m2;
        } else {
            lo = m1;
        }
    }
    let u = (lo + hi) / 2.0;
    let point = at(u);
    (u, box_gap(bx, point), point)
}

/// `insideGrown`: whether a point lies inside a box grown by `r` on every axis.
pub fn inside_grown(b: &OrientedBox, p: [f64; 3], r: f64) -> bool {
    let l = to_box_local(b, p);
    (0..3).all(|i| l[i].abs() <= b.h[i] + r)
}
