//! The compass's gathering marks (`src/ui/nodeMarks.js`): which nodes, animals and fires the compass points at, and
//! how bright each is by its distance. The compass's drawing is the drawing thread's.

use crate::js::jsmath;

/// `FIRE_MARK_REACH`: the farthest a camp fire is marked, in scene units.
pub const FIRE_MARK_REACH: f64 = 120.0;
/// `NODE_MARK_FAR_DIM`: how much a mark dims at the edge of its reach.
pub const NODE_MARK_FAR_DIM: f64 = 0.45;

/// `nodeMarkAlpha(d, reach)`: a mark's opacity, full at the feet and dimmed by `NODE_MARK_FAR_DIM` at its reach.
pub fn node_mark_alpha(d: f64, reach: f64) -> f64 {
    let share = if reach > 0.0 { d / reach } else { 0.0 };
    // Math.max(0, NaN) and Math.min(1, NaN) are NaN in JS
    let clamped = if share.is_nan() { f64::NAN } else { share.clamp(0.0, 1.0) };
    1.0 - NODE_MARK_FAR_DIM * clamped
}

/// A compass point: the place's scene XZ, the mark's kind (a profession, `hunting` or `fire`) and its opacity.
#[derive(Debug, Clone, PartialEq)]
pub struct CompassPoint {
    pub xz: [f64; 2],
    pub mark: String,
    pub a: f64,
}

/// A gathering node's mark: its scene place `at` (x, y, z), its profession, its distance and its reach.
#[derive(Debug, Clone, PartialEq)]
pub struct NodeMark {
    pub at: [f64; 3],
    pub profession: String,
    pub d: f64,
    pub reach: f64,
}

/// `nodeCompassPoints(marks, animals)`: the animals first (full bright), then the marks last to first; None for none.
pub fn node_compass_points(marks: &[NodeMark], animals: &[[f64; 2]]) -> Option<Vec<CompassPoint>> {
    let mut out: Vec<CompassPoint> =
        animals.iter().map(|v| CompassPoint { xz: *v, mark: "hunting".into(), a: 1.0 }).collect();
    out.extend(marks.iter().rev().map(|m| CompassPoint {
        xz: [m.at[0], m.at[2]],
        mark: m.profession.clone(),
        a: node_mark_alpha(m.d, m.reach),
    }));
    (!out.is_empty()).then_some(out)
}

/// `withFireMarks(points, fires, feet, reach)`: each fire within `reach` of the feet (x, y, z) as a `fire` point,
/// ahead of `points`; `points` unchanged where none is near.
pub fn with_fire_marks(
    points: Option<Vec<CompassPoint>>,
    fires: &[[f64; 3]],
    feet: Option<[f64; 3]>,
    reach: f64,
) -> Option<Vec<CompassPoint>> {
    let Some(feet) = feet.filter(|_| !fires.is_empty()) else { return points };
    let mut out: Vec<CompassPoint> = fires
        .iter()
        .filter_map(|f| {
            let d = jsmath::hypot2(f[0] - feet[0], f[2] - feet[2]);
            (d <= reach).then(|| CompassPoint { xz: [f[0], f[2]], mark: "fire".into(), a: node_mark_alpha(d, reach) })
        })
        .collect();
    if out.is_empty() {
        return points;
    }
    out.extend(points.unwrap_or_default());
    Some(out)
}
