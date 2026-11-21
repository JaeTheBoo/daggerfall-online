//! The ground's frame stood in the client (src/scenes/groundFrameHost.js createGroundFrame, its law dfo-hosts
//! `land::ground_frame`): which map pixel the eye stands on, read each frame off the ground the place stands on.
//! The client's scene has the ground's origin pixel's corner at its origin and no compensation (junction.rs reads it
//! so too). The snow (exterior/snowfall.rs) reads a scene point's pixel through [`GroundFrame::pixel_at`].
//!
//! The records' law (recordFrame) is dfo-hosts', checked against the JS by its fixture; the client stands an
//! online anchor's height with it (online/legacy_feet.rs). shortcut: no landforms lift and no ground moves are fed
//! (the client writes no save, pile or camp record); feed them when a record writer lands.

use dfo_hosts::land::ground_frame::{frame_pixel_at, Frame};

use crate::hosts::exterior::HostFrame;

/// The frame's reading this frame.
#[derive(Debug, Default, PartialEq)]
pub struct GroundFrame {
    /// The stream's frame while the place stands on a ground.
    pub frame: Option<Frame>,
    /// The map pixel under the eye (framePixelAt), on a ground.
    pub pixel: Option<[i32; 2]>,
}

impl GroundFrame {
    pub fn step(&mut self, f: &HostFrame) {
        self.frame = f.loaded.and_then(|l| l.ground.as_ref()).map(|g| {
            let (x, y) = g.origin();
            Frame { map_origin: [x, y], compensation: [0.0; 3] }
        });
        self.pixel = self.pixel_at(f.eye[0], f.eye[2]);
    }

    /// The map pixel under scene point (x, z) (framePixelAt over this frame), on a ground. Every host that turns a
    /// scene point into a pixel reads it here.
    pub fn pixel_at(&self, x: f64, z: f64) -> Option<[i32; 2]> {
        self.frame.map(|fr| frame_pixel_at(&fr, x, z))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_ground_no_pixel_and_the_law_reads_the_origins_corner() {
        let mut g = GroundFrame::default();
        let view = dfo_intent::WorldView::default();
        let store = crate::store::Store::default();
        let f = crate::hosts::interior::tests::frame(&view, &store, [10.0, 1.7, 10.0]);
        g.step(&f);
        assert_eq!(g, GroundFrame::default());
        let fr = Frame { map_origin: [100, 200], compensation: [0.0; 3] };
        let size = dfo_terrain::TERRAIN_SIZE;
        assert_eq!(frame_pixel_at(&fr, size + 1.0, size + 1.0), [101, 199], "east and north of the corner");
    }
}
