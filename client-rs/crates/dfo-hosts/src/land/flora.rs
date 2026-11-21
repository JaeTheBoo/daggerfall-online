//! The flora seated on the ground a pixel draws (src/scenes/floraSeat.js): a far ring draws its ground coarser than
//! the walk ground, and a lake's bed is carved, so a tree, a graht-oak or a landmark standing on the walk ground is
//! raised or sunk by the difference to stand on the drawn one. Lifts are kept per stride and carve by the host.

use dfo_terrain::nature::walk_ground_at;
use dfo_terrain::snow::ground::drawn_ground_at;

fn lift_at(samples: &[f32], x: f64, z: f64, stride: usize, carve: Option<&[f32]>) -> f64 {
    drawn_ground_at(samples, x, z, stride, carve) - walk_ground_at(samples, x, z)
}

/// `ringLifts`: each centre's rise to the drawn ground, for the centres marked as standing on the ground
/// (`standsOnGround`); None where the ring draws the walk ground itself (stride 1, no carve) or nothing moves.
pub fn ring_lifts(
    samples: &[f32],
    centers: &[([f64; 3], bool)],
    stride: usize,
    carve: Option<&[f32]>,
) -> Option<Vec<f32>> {
    if stride == 1 && carve.is_none() {
        return None;
    }
    let mut lift: Option<Vec<f32>> = None;
    for (i, (c, on_ground)) in centers.iter().enumerate() {
        if !on_ground {
            continue;
        }
        let d = lift_at(samples, c[0], c[2], stride, carve);
        if d != 0.0 {
            lift.get_or_insert_with(|| vec![0.0; centers.len()])[i] = d as f32;
        }
    }
    lift
}

/// `packedLifts`: the same for packed sets (`step` floats each, x at 0 and z at 2: graht-oaks, landmarks).
pub fn packed_lifts(
    samples: &[f32],
    packed: &[f32],
    step: usize,
    stride: usize,
    carve: Option<&[f32]>,
) -> Option<Vec<f32>> {
    if stride == 1 && carve.is_none() {
        return None;
    }
    let mut lift: Option<Vec<f32>> = None;
    for (k, i) in (0..packed.len()).step_by(step).enumerate() {
        let d = lift_at(samples, packed[i] as f64, packed[i + 2] as f64, stride, carve);
        if d != 0.0 {
            lift.get_or_insert_with(|| vec![0.0; packed.len() / step])[k] = d as f32;
        }
    }
    lift
}

/// `drawnCentre`: a flat's centre as drawn - raised by its lift, and a felled tree's sunk out of sight (its height and
/// a metre more).
pub fn drawn_centre(c: [f64; 3], lift: Option<f32>, felled: bool, h: f64) -> [f64; 3] {
    let dy = lift.map_or(0.0, |l| l as f64) - if felled { h + 1.0 } else { 0.0 };
    if dy == 0.0 {
        c
    } else {
        [c[0], c[1] + dy, c[2]]
    }
}
