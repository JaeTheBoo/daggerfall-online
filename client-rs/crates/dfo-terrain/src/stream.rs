//! The streaming grid of map pixels about the player: src/world/streamingWorld.js StreamingWorldState (DFU's
//! StreamingWorld: the load list nearest first, the floating origin's recentre on a pixel crossing) and the world
//! host's ring classes (src/scenes/world.js strideFor: the near ring at stride 1, the far ring at LOD_STRIDE).
//!
//! The continent's frame and any other boxes (the Eltheric Ocean's) are boxes in the Bay's own pixels; without them the
//! stream is the Bay's map alone.

use crate::sampler::TERRAIN_SIZE;

/// DFU's default terrain distance (StreamingWorld.cs): pixels each way about the player's.
pub const TERRAIN_DISTANCE: i32 = 3;
/// The far ring's grid stride (33 x 33 and its skirt).
pub const LOD_STRIDE: usize = 4;
/// The Chebyshev distance where the far ring starts.
pub const LOD_NEAR: i32 = 3;
/// The scene's vertical recentre threshold, m.
const VERTICAL_THRESHOLD: f64 = 500.0;
/// MapsFile world units a map pixel.
const NATIVE_PIXEL: f64 = 32768.0;
/// World units a scene metre (1 / GLOBAL_SCALE).
pub const SCENE_MAP_RATIO: f64 = 40.0;

/// A box of map pixels, `x0..x0 + w` by `y0..y0 + h` (fractions allowed, as tamrielFrameInBay gives them).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub x0: f64,
    pub y0: f64,
    pub w: f64,
    pub h: f64,
}

/// worldCoordToMapPixel: floored, so a negative coordinate names its own pixel past the Bay.
pub fn world_coord_to_map_pixel(world_x: f64, world_z: f64) -> (i32, i32) {
    ((world_x / NATIVE_PIXEL).floor() as i32, 499 - (world_z / NATIVE_PIXEL).floor() as i32)
}

/// mapPixelToWorldCoords: a pixel's corner in world units.
pub fn map_pixel_to_world_coords(px: i32, py: i32) -> (f64, f64) {
    (px as f64 * NATIVE_PIXEL, (499 - py) as f64 * NATIVE_PIXEL)
}

/// What one frame's step asks of the scene.
#[derive(Debug, Clone, PartialEq)]
pub struct StreamStep {
    /// The scene's shift (applied to the player too), or None when nothing recentred.
    pub offset: Option<[f64; 3]>,
    /// Pixels to build, nearest first.
    pub load: Vec<(i32, i32)>,
    /// Pixels out of range, to drop.
    pub unload: Vec<(i32, i32)>,
    pub pixel_changed: bool,
    pub current: (i32, i32),
}

/// StreamingWorldState: the pixels held about the player and the floating origin.
pub struct StreamState {
    pub terrain_distance: i32,
    /// The continent's box past the Bay (None: the Bay's map alone).
    pub frame: Option<Frame>,
    /// Other boxes the world streams over (StreamingWorldState.frames: the Eltheric Ocean's).
    pub frames: Vec<Frame>,
    pub map_origin: (i32, i32),
    pub compensation: [f64; 3],
    pub current: (i32, i32),
    /// Built or building, in the order they were listed.
    pub loaded: Vec<(i32, i32)>,
}

impl StreamState {
    pub fn new(terrain_distance: i32, frame: Option<Frame>) -> Self {
        StreamState {
            terrain_distance,
            frame,
            frames: Vec::new(),
            map_origin: (0, 0),
            compensation: [0.0; 3],
            current: (0, 0),
            loaded: Vec::new(),
        }
    }

    /// streams: on the Bay's map, or inside the frame.
    pub fn streams(&self, px: i32, py: i32) -> bool {
        // BAY-OWN: DFU's own map bounds (onMap)
        if (0..1000).contains(&px) && (0..500).contains(&py) {
            return true;
        }
        let (x, y) = (px as f64, py as f64);
        let inside = |f: &Frame| x >= f.x0 && x < f.x0 + f.w && y >= f.y0 && y < f.y0 + f.h;
        self.frame.as_ref().is_some_and(inside) || self.frames.iter().any(inside)
    }

    pub fn in_range(&self, px: i32, py: i32) -> bool {
        self.streams(px, py)
            && (px - self.current.0).abs() <= self.terrain_distance
            && (py - self.current.1).abs() <= self.terrain_distance
    }

    /// strideFor: the ring class a pixel is built at, by its Chebyshev distance from the player's.
    pub fn stride_for(&self, px: i32, py: i32) -> usize {
        if (px - self.current.0).abs().max((py - self.current.1).abs()) >= LOD_NEAR {
            LOD_STRIDE
        } else {
            1
        }
    }

    /// Start streaming on a pixel: the compensation's x and z zeroed (its y survives), every pixel asked afresh.
    pub fn init(&mut self, px: i32, py: i32) -> Vec<(i32, i32)> {
        self.map_origin = (px, py);
        self.compensation = [0.0, self.compensation[1], 0.0];
        self.current = (px, py);
        self.loaded.clear();
        self.load_list()
    }

    /// pixelTranslation: where a pixel's corner stands in the scene.
    pub fn pixel_translation(&self, px: i32, py: i32) -> [f64; 3] {
        [
            (px - self.map_origin.0) as f64 * TERRAIN_SIZE + self.compensation[0],
            self.compensation[1],
            -(py - self.map_origin.1) as f64 * TERRAIN_SIZE + self.compensation[2],
        ]
    }

    /// worldCoords: a scene position in native world units.
    pub fn world_coords(&self, scene: [f64; 3]) -> (f64, f64) {
        let (cx, cz) = map_pixel_to_world_coords(self.map_origin.0, self.map_origin.1);
        (
            cx + (scene[0] - self.compensation[0]) * SCENE_MAP_RATIO,
            cz + (scene[2] - self.compensation[2]) * SCENE_MAP_RATIO,
        )
    }

    /// Drops a pixel from the held set (after the scene destroys it).
    pub fn release(&mut self, px: i32, py: i32) {
        self.loaded.retain(|&p| p != (px, py));
    }

    fn load_list(&mut self) -> Vec<(i32, i32)> {
        let d = self.terrain_distance;
        let (cx, cy) = self.current;
        let mut list = Vec::new();
        for py in cy - d..=cy + d {
            for px in cx - d..=cx + d {
                if self.streams(px, py) && !self.loaded.contains(&(px, py)) {
                    list.push((px, py));
                }
            }
        }
        // nearestFirstFrom: Chebyshev ring, then Euclid within it; a stable sort keeps row order for ties
        list.sort_by_key(|&(x, y)| {
            let (dx, dy) = ((x - cx) as i64, (y - cy) as i64);
            (dx.abs().max(dy.abs()), dx * dx + dy * dy)
        });
        self.loaded.extend(&list);
        list
    }

    /// update: the per-frame step at the camera's scene position.
    pub fn update(&mut self, cam: [f64; 3]) -> StreamStep {
        let mut offset = [0.0; 3];
        let mut moved = false;
        if cam[1] < -VERTICAL_THRESHOLD || cam[1] > VERTICAL_THRESHOLD {
            offset[1] = -cam[1];
            moved = true;
        }
        let (wx, wz) = self.world_coords(cam);
        let pixel = world_coord_to_map_pixel(wx, wz);
        let pixel_changed = pixel != self.current;
        if pixel_changed {
            offset[0] = -(pixel.0 - self.current.0) as f64 * TERRAIN_SIZE;
            offset[2] = (pixel.1 - self.current.1) as f64 * TERRAIN_SIZE;
            moved = true;
            self.current = pixel;
        }
        if moved {
            for (c, o) in self.compensation.iter_mut().zip(offset) {
                *c += o;
            }
        }
        let (mut load, mut unload) = (Vec::new(), Vec::new());
        if pixel_changed {
            load = self.load_list();
            unload = self.loaded.iter().copied().filter(|&(x, y)| !self.in_range(x, y)).collect();
        }
        StreamStep { offset: moved.then_some(offset), load, unload, pixel_changed, current: self.current }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bay_alone_without_a_frame() {
        let mut s = StreamState::new(TERRAIN_DISTANCE, None);
        let list = s.init(0, 250);
        assert_eq!(list.len(), 4 * 7);
        assert_eq!(list[0], (0, 250));
        assert!(list.iter().all(|&(x, _)| x >= 0));
    }

    #[test]
    fn nearest_first_and_rings() {
        let frame = Frame { x0: -589.0, y0: -883.5, w: 4960.0, h: 3100.0 };
        let mut s = StreamState::new(TERRAIN_DISTANCE, Some(frame));
        let list = s.init(-2, 250);
        assert_eq!(list.len(), 49);
        assert_eq!(&list[..5], &[(-2, 250), (-2, 249), (-3, 250), (-1, 250), (-2, 251)]);
        assert_eq!((s.stride_for(-2, 250), s.stride_for(0, 252), s.stride_for(1, 250)), (1, 1, LOD_STRIDE));
        // another box streams too
        let mut s = StreamState::new(1, None);
        s.frames.push(Frame { x0: -10.0, y0: 0.0, w: 5.0, h: 500.0 });
        assert!(s.streams(-6, 250) && !s.streams(-5, 250) && !s.streams(-11, 250));
    }

    #[test]
    fn a_crossing_recentres_and_moves_the_grid() {
        let mut s = StreamState::new(TERRAIN_DISTANCE, None);
        s.init(500, 250);
        let step = s.update([TERRAIN_SIZE * 1.5, 0.0, 0.0]);
        assert!(step.pixel_changed);
        assert_eq!(step.current, (501, 250));
        assert_eq!(step.offset, Some([-TERRAIN_SIZE, 0.0, 0.0]));
        assert_eq!(step.load.len(), 7);
        assert!(step.load.iter().all(|&(x, _)| x == 504));
        assert!(step.unload.iter().all(|&(x, _)| x == 497));
        // the scene shifted back: the same spot is now inside the new pixel's frame
        assert_eq!(s.pixel_translation(501, 250), [0.0, 0.0, 0.0]);
    }
}
