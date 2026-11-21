//! The snow on the ground about the player (src/scenes/snowCoverHost.js `tick`, `frame`): the window of snowlines
//! about the player's pixel moved as they walk, each point read off the snow lane's pack, the shown lines eased toward
//! the pack's, and the frame's snow for a renderer. The window and the ease are dfo-hosts `land::snow_cover`; the pack
//! is dfo-travel `snowpack::SnowpackLattice` and each point's read is dfo-rulesl `snow_read::read_now`.
//!
//! Seams: the caller hands the lattice in [`SnowCoverHost::tick`] (scenes3 `snow_feed`); no pass draws the frame's
//! snow, and no streamed pixel is rebuilt on a turn of the lane (`markRebuild`).

use dfo_hosts::land::snow_cover::{SnowCover, SnowFrame, RADIUS, SPACING};
use dfo_rulesl::snow_read::read_now;
use dfo_travel::snowpack::SnowpackLattice;

use std::time::{Duration, Instant};

use super::HostFrame;

/// The time a frame may spend making new lattice points (snowCoverHost.js's frame budget).
const POINT_BUDGET: Duration = Duration::from_millis(3);

/// A lattice corner's cap line and ash share (dfo-terrain `snowcap::cap_line_at`, `ash_share_at`; `CAP_NONE` and 0 off
/// the landforms' ground), by its map pixel.
pub type CapAsh<'a> = &'a dyn Fn(i32, i32) -> (f64, f64);

/// The world map's height in pixels (world.js MAP_H, dfo-assets woods::MAP_HEIGHT): the field's z runs north from it.
const MAP_HEIGHT: f64 = dfo_assets::woods::MAP_HEIGHT as f64;

pub struct SnowCoverHost {
    pub cover: SnowCover,
    /// The shown lines moved this tick (the JS's `gen`).
    pub gen: u64,
}

impl Default for SnowCoverHost {
    fn default() -> Self {
        SnowCoverHost { cover: SnowCover::new(MAP_HEIGHT), gen: 0 }
    }
}

impl SnowCoverHost {
    /// `tick({ px, py, dt })`: on the snow lane only (the Enhanced skins' weather). `pack` the lattice, its corners'
    /// cap and ash and the world's event minute (`now()`); None leaves the ground bare.
    pub fn tick(&mut self, f: &HostFrame, pack: Option<(&mut SnowpackLattice, CapAsh, f64)>) {
        if !f.enhanced || !f.outside {
            return;
        }
        let Some(w) = f.where_at(f.eye[0], f.eye[2]) else { return };
        let (ci, cj) = SnowCover::index_of(w.px, w.py);
        self.cover.set_centre(ci, cj);
        if let Some((lattice, cap_ash, t)) = pack {
            let keys = window_made(lattice, (ci, cj), t, Instant::now() + POINT_BUDGET);
            lattice.advance(&keys, t);
            for (i, j) in keys {
                let (cap, ash) = cap_ash(i as i32 * SPACING, j as i32 * SPACING);
                let (target, build) = read_now(lattice.point(i, j, t), t, cap, ash);
                self.cover.read(i as i32, j as i32, target.map(f64::from), build.map(f64::from), cap);
            }
        }
        if self.cover.ease(f.dt) {
            self.gen += 1;
        }
    }

    /// `frame()`: the window's shown lines for the renderer, None before the window is read.
    pub fn frame(&self) -> Option<SnowFrame> {
        self.cover.frame()
    }
}

/// The window's lattice points about (ci, cj) made so far. SNOW-BUDGET: a point's first read catches up its year of
/// history, so new ones are made only until `until` (at least one a call) and the rest wait for a later frame.
pub fn window_made(lattice: &mut SnowpackLattice, (ci, cj): (i32, i32), t: f64, until: Instant) -> Vec<(i64, i64)> {
    let r = RADIUS as i64;
    let mut first = true;
    (-r..=r)
        .flat_map(|j| (-r..=r).map(move |i| (ci as i64 + i, cj as i64 + j)))
        .filter(|&(i, j)| {
            if lattice.points.contains_key(&(i, j)) {
                return true;
            }
            if !std::mem::take(&mut first) && Instant::now() >= until {
                return false;
            }
            lattice.point(i, j, t);
            true
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_eases_toward_the_pack() {
        let mut h = SnowCoverHost::default();
        h.cover.set_centre(1000, 150);
        h.cover.read(1000, 150, [0.0; 3], [0.0; 3], 0.0);
        h.cover.read(1000, 150, [300.0; 3], [300.0; 3], 0.0);
        assert!(h.cover.ease(0.1));
        let shown = h.cover.lines(1000, 150).unwrap().shown[0];
        assert!(shown > 0.0 && shown < 300.0, "walks, never jumps: {shown}");
    }
}
