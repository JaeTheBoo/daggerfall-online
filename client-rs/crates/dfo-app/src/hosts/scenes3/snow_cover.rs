//! The snow on the ground about the player (src/scenes/snowCoverHost.js `tick`, `frame`): the window of snowlines
//! about the player's pixel moved as they walk, each point read off the snow lane's pack, the shown lines eased toward
//! the pack's, and the frame's snow for a renderer. The window and the ease are dfo-hosts `land::snow_cover`.
//!
//! Seams: the pack's integration and its reading (`readNow`: dfo-travel `snowpack::SnowpackLattice`, which needs the
//! climate's history the app does not yet stream) come in through [`SnowCoverHost::pack`]; no pass draws the frame's
//! snow, and no streamed pixel is rebuilt on a turn of the lane (`markRebuild`).

use dfo_hosts::land::snow_cover::{SnowCover, SnowFrame, RADIUS};

use super::HostFrame;

/// A lattice point's read: its lines now, at the grid's last step, and its cap.
pub type PackRead = ([f64; 3], [f64; 3], f64);

/// The world map's height in pixels (world.js MAP_H, dfo-assets woods::MAP_HEIGHT): the field's z runs north from it.
const MAP_HEIGHT: f64 = dfo_assets::woods::MAP_HEIGHT as f64;

/// The pack's reader for a lattice point (i, j) at the world's minute.
pub type PackReader = Box<dyn Fn(i32, i32, f64) -> Option<PackRead>>;

pub struct SnowCoverHost {
    pub cover: SnowCover,
    /// The pack's reader for a lattice point (i, j) at the world's minute; None leaves the ground bare.
    pub pack: Option<PackReader>,
    /// The shown lines moved this tick (the JS's `gen`).
    pub gen: u64,
}

impl Default for SnowCoverHost {
    fn default() -> Self {
        SnowCoverHost { cover: SnowCover::new(MAP_HEIGHT), pack: None, gen: 0 }
    }
}

impl SnowCoverHost {
    /// `tick({ px, py, dt })`: on the snow lane only (the Enhanced skins' weather).
    pub fn tick(&mut self, f: &HostFrame) {
        if !f.enhanced || !f.outside {
            return;
        }
        let Some(w) = f.where_at(f.eye[0], f.eye[2]) else { return };
        let (ci, cj) = SnowCover::index_of(w.px, w.py);
        self.cover.set_centre(ci, cj);
        if let Some(read) = &self.pack {
            for i in ci - RADIUS..=ci + RADIUS {
                for j in cj - RADIUS..=cj + RADIUS {
                    if let Some((target, build, cap)) = read(i, j, f.view.minute as f64) {
                        self.cover.read(i, j, target, build, cap);
                    }
                }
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
