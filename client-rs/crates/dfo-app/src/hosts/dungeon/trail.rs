//! The held map's walked trail (src/systems/automap/automap.js automapTrailTick, trailMark, trailDrop,
//! automapWaySteps): the cells the feet have stood in, filled between samples, and the drops taken as one-way steps.
//! The way out (delve_arc.rs) walks it back to the way in.
//!
//! The record lives for the dungeon shown and is not saved with the map.

use dfo_sysb::sw::way_out::{Portal, TRAIL_CELL};
use std::collections::HashSet;

/// automap.js TRAIL_FILL_M: the longest step filled between two samples on the ground, m.
pub const TRAIL_FILL_M: f64 = 3.0;
/// automap.js TRAIL_FALL_M: a landing this far under its fall's start is a drop, m.
pub const TRAIL_FALL_M: f64 = 1.0;
/// automap.js TRAIL_LAND_FILL_M: the longest landing filled from the last sample stood in, m.
pub const TRAIL_LAND_FILL_M: f64 = 2.0 * TRAIL_FILL_M;
/// automap.js TRAIL_DROPS_MAX: the most drops kept (the oldest go first).
pub const TRAIL_DROPS_MAX: usize = 256;

fn cell_key(x: f64, y: f64, z: f64) -> String {
    let yk = (y * 2.0).round() / 2.0;
    format!("{},{},{}", (x / TRAIL_CELL).floor(), yk, (z / TRAIL_CELL).floor())
}

/// One dungeon's walked trail.
#[derive(Debug, Default)]
pub struct Trail {
    /// The cell keys, in the order stood in.
    pub cells: Vec<String>,
    seen: HashSet<String>,
    last: Option<[f64; 3]>,
    fall: Option<f64>,
    drops: Vec<(String, [f64; 6])>,
}

impl Trail {
    fn mark(&mut self, x: f64, y: f64, z: f64) -> bool {
        let k = cell_key(x, y, z);
        if !self.seen.insert(k.clone()) {
            return false;
        }
        self.cells.push(k);
        true
    }

    fn drop_step(&mut self, from: [f64; 3], to: [f64; 3]) {
        let key = format!("{}>{}", cell_key(from[0], from[1], from[2]), cell_key(to[0], to[1], to[2]));
        if self.drops.iter().any(|(k, _)| *k == key) {
            return;
        }
        self.drops.push((key, [from[0], from[1], from[2], to[0], to[1], to[2]]));
        if self.drops.len() > TRAIL_DROPS_MAX {
            self.drops.remove(0);
        }
    }

    /// automapTrailTick: one sample of the `feet`; `fall_from` the height a fall under way began at (None on the
    /// ground). Answers whether a cell was added.
    pub fn tick(&mut self, feet: [f64; 3], fall_from: Option<f64>) -> bool {
        if let Some(f) = fall_from.filter(|f| f.is_finite()) {
            self.fall = Some(self.fall.map_or(f, |was| was.max(f)));
            return false;
        }
        let last = self.last.replace(feet);
        let fell = self.fall.take();
        let d = last
            .map_or(0.0, |l| ((feet[0] - l[0]).powi(2) + (feet[1] - l[1]).powi(2) + (feet[2] - l[2]).powi(2)).sqrt());
        let drop = fell.is_some_and(|f| f - feet[1] > TRAIL_FALL_M);
        if let (true, Some(l)) = (drop, last) {
            self.drop_step(l, feet);
        }
        let reach = match (fell, drop) {
            (None, _) => TRAIL_FILL_M,
            (Some(_), true) => 0.0,
            (Some(_), false) => TRAIL_LAND_FILL_M,
        };
        let mut added = false;
        if let Some(l) = last.filter(|_| d > TRAIL_CELL && d <= reach) {
            let steps = (d / (TRAIL_CELL / 2.0)).ceil() as usize;
            for s in 1..steps {
                let t = s as f64 / steps as f64;
                let at = |i: usize| l[i] + (feet[i] - l[i]) * t;
                added |= self.mark(at(0), at(1), at(2));
            }
        }
        self.mark(feet[0], feet[1], feet[2]) || added
    }

    /// automapWaySteps: the drops as the way out's one-way steps (no teleporters are kept here).
    pub fn way_steps(&self) -> Vec<Option<Portal>> {
        let p = |d: &[f64; 6]| Portal { entrance: Some([d[0], d[1], d[2]]), exit: Some([d[3], d[4], d[5]]) };
        self.drops.iter().map(|(_, d)| Some(p(d))).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_fills_the_cells_it_crosses_and_a_drop_is_kept_one_way() {
        let mut t = Trail::default();
        assert!(t.tick([0.5, 0.0, 0.5], None));
        assert!(t.tick([2.5, 0.0, 0.5], None));
        assert_eq!(t.cells, ["0,0,0", "1,0,0", "2,0,0"]);
        assert!(!t.tick([2.5, 0.0, 0.5], None), "a cell stood in again adds nothing");
        assert!(!t.tick([2.5, 3.0, 0.5], Some(3.0)), "a sample in the air is not stood in");
        t.tick([2.5, -3.0, 0.5], None);
        let steps = t.way_steps();
        assert_eq!(steps.len(), 1);
        assert_eq!(steps[0].as_ref().unwrap().exit, Some([2.5, -3.0, 0.5]));
    }
}
