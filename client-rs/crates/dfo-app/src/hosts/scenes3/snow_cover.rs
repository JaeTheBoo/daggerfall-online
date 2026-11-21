//! The snow on the ground about the player (src/scenes/snowCoverHost.js `tick`, `frame`): the window of snowlines
//! about the player's pixel moved as they walk, each point read off the snow lane's pack, the shown lines eased toward
//! the pack's, and the frame's snow for a renderer. The window and the ease are dfo-hosts `land::snow_cover`; the pack
//! is dfo-travel `snowpack::SnowpackLattice` and each point's read is dfo-rulesl `snow_read::read_now`.
//!
//! Seams: the lattice needs the climate's history (a `WeatherMap` over the land), which the app does not yet stream, so
//! the caller hands it in [`SnowCoverHost::tick`]; no pass draws the frame's snow, and no streamed pixel is rebuilt on a
//! turn of the lane (`markRebuild`).

use dfo_hosts::land::snow_cover::{SnowCover, SnowFrame, RADIUS, SPACING};
use dfo_rulesl::snow_read::read_now;
use dfo_travel::snowpack::SnowpackLattice;

use super::HostFrame;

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
    /// `tick({ px, py, dt })`: on the snow lane only (the Enhanced skins' weather). `pack` the lattice and its corners'
    /// cap and ash; None leaves the ground bare.
    pub fn tick(&mut self, f: &HostFrame, pack: Option<(&mut SnowpackLattice, CapAsh)>) {
        if !f.enhanced || !f.outside {
            return;
        }
        let Some(w) = f.where_at(f.eye[0], f.eye[2]) else { return };
        let (ci, cj) = SnowCover::index_of(w.px, w.py);
        self.cover.set_centre(ci, cj);
        if let Some((lattice, cap_ash)) = pack {
            // the lattice's event minute (the shared clock), not the minute of the day
            let t = dfo_travel::clock::shared_classic_minutes(f.wall_ms);
            let r = RADIUS as i64;
            let keys: Vec<(i64, i64)> =
                (-r..=r).flat_map(|j| (-r..=r).map(move |i| (ci as i64 + i, cj as i64 + j))).collect();
            keys.iter().for_each(|&(i, j)| {
                lattice.point(i, j, t);
            });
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
