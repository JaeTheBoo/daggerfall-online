//! The quays the world host stands (src/scenes/quayPool.js): a harbour's quays stand while its mouth is near and come down
//! past a band; their lanterns light the nearest few; a gangway is laid from a ship's rail to the quay; the docks'
//! Overworld mark stands over the first laid quay. The quay's plan and model are dfo-scene's `port::quay`; nothing here
//! is saved or sent.

use dfo_scene::mat::{trs, Mat4};

/// A harbour's quays stand within this of the player (metres, to its mouth), and come down past QUAY_LEAVE_M.
pub const QUAY_STAND_M: f64 = 1600.0;
pub const QUAY_LEAVE_M: f64 = 2000.0;
/// A berth whose ground was not built is laid again after this (seconds).
pub const QUAY_RETRY_S: f64 = 2.0;
/// The lanterns lit: the nearest QUAY_LIGHTS_MAX within QUAY_LIGHT_REACH of the player, each reaching this far.
pub const QUAY_LIGHTS_MAX: usize = 6;
pub const QUAY_LIGHT_REACH: f64 = 120.0;
pub const QUAY_LIGHT_RANGE: f64 = 14.0;
/// The collider's bucket prefix: one bucket a berth.
pub const QUAY_BUCKET: &str = "quay:";
/// How far over the first laid quay's deck the docks' Overworld mark stands (metres).
pub const DOCKS_MARK_LIFT: f64 = 4.0;

const DEG: f64 = 180.0 / std::f64::consts::PI;

/// Whether a harbour's quays stand, its mouth `d` metres off, given whether they stand now (the band).
pub fn quays_stand(d: f64, standing: bool) -> bool {
    d <= if standing { QUAY_LEAVE_M } else { QUAY_STAND_M }
}

/// A berth's collider bucket.
pub fn berth_bucket(key: &str, index: usize) -> String {
    format!("{QUAY_BUCKET}{key}:{index}")
}

/// A berth's quay matrix: where it lies on the sea's top, turned by its frame's angle (radians).
pub fn quay_matrix(berth: [f64; 2], sea_y: f64, theta: f64) -> Mat4 {
    trs([berth[0], sea_y, berth[1]], 0.0, theta * DEG, 0.0, [1.0; 3])
}

/// The gangway's matrix (`gangwayMatrix`): its model (a metre along +z) laid from `foot` to `head`, turned to the way
/// between them, pitched up or down it, stretched to its length.
pub fn gangway_matrix(foot: [f64; 3], head: [f64; 3]) -> Mat4 {
    let (dx, dy, dz) = (head[0] - foot[0], head[1] - foot[1], head[2] - foot[2]);
    let flat = dx.hypot(dz);
    let len = flat.hypot(dy);
    let len = if len == 0.0 { 1.0 } else { len };
    let yaw = dx.atan2(dz);
    let pitch = -dy.atan2(flat);
    trs(foot, pitch * DEG, yaw * DEG, 0.0, [1.0, 1.0, len])
}

/// The lanterns lit (`lights`): of every laid berth's lantern heads, the nearest [`QUAY_LIGHTS_MAX`] within
/// [`QUAY_LIGHT_REACH`] of the feet, nearest first.
pub fn quay_lights(heads: &[[f64; 3]], feet: [f64; 3]) -> Vec<[f64; 3]> {
    let mut near: Vec<(f64, [f64; 3])> = heads
        .iter()
        .map(|l| {
            let (dx, dy, dz) = (l[0] - feet[0], l[1] - feet[1], l[2] - feet[2]);
            ((dx * dx + dy * dy + dz * dz).sqrt(), *l)
        })
        .filter(|(d, _)| *d <= QUAY_LIGHT_REACH)
        .collect();
    dfo_js::sort_by(&mut near, |a, b| a.0 - b.0);
    near.into_iter().take(QUAY_LIGHTS_MAX).map(|(_, l)| l).collect()
}

/// The docks' Overworld mark (`overworldMarks`): over the first laid quay, its key and its place. `deck_up` is
/// src/systems/naval/quays.js QUAY_DECK_UP. The label is src/systems/portPlaces.js's ("<Town> Docks"), the kind "yard docks".
pub fn docks_mark(key: &str, berth: [f64; 2], sea_y: f64, deck_up: f64) -> (String, [f64; 3]) {
    (format!("docks:{key}"), [berth[0], sea_y + deck_up + DOCKS_MARK_LIFT, berth[1]])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gangways_lie_along_their_way() {
        // gangwayMatrix([0, 0, 0], [0, 3, 4]), from Node: pitched up, 5 m long
        let m = gangway_matrix([0.0, 0.0, 0.0], [0.0, 3.0, 4.0]);
        let want: [f32; 16] = [1.0, 0.0, 0.0, 0.0, 0.0, 0.8, -0.6, 0.0, 0.0, 3.0, 4.0, 0.0, 0.0, 0.0, 0.0, 1.0];
        for (a, b) in m.iter().zip(want) {
            assert!((a - b).abs() < 1e-6, "{m:?}");
        }
        assert_eq!(gangway_matrix([1.0, 1.0, 1.0], [1.0, 1.0, 1.0])[10], 1.0);
    }

    #[test]
    fn the_nearest_lanterns_light() {
        let heads: Vec<[f64; 3]> = (0..10).map(|i| [i as f64 * 20.0, 0.0, 0.0]).collect();
        let lit = quay_lights(&heads, [0.0; 3]);
        assert_eq!(lit.len(), 6);
        assert_eq!(lit[0], [0.0; 3]);
        assert_eq!(lit[5], [100.0, 0.0, 0.0]);
        assert!(quay_lights(&heads, [1000.0, 0.0, 0.0]).is_empty());
    }

    #[test]
    fn the_band_and_the_mark() {
        assert!(quays_stand(1800.0, true));
        assert!(!quays_stand(1800.0, false));
        assert_eq!(berth_bucket("p1", 2), "quay:p1:2");
        assert_eq!(docks_mark("p1", [3.0, 4.0], 1.0, 1.5), ("docks:p1".into(), [3.0, 6.5, 4.0]));
    }
}
