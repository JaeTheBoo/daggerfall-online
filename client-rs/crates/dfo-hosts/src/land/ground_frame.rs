//! The ground frame's law (src/scenes/groundFrameHost.js `framePixelAt` and `recordFrame`): which map pixel a scene point of
//! the stream lies on, and what height a record (a save's body, a pile, an anchor) is written as and stood again at.
//! The lift, the ground's moves and the heights come in as functions; their fields are dfo-terrain's.
//!
//! A record's height is kept in DFU's frame without the landforms' lift, so a build with the Landforms row off still
//! reads it. Records written under an older frame law are moved onto today's ground before the lift goes on once.

use dfo_terrain::sampler::{STREAMING_TERRAIN_SCALE, TERRAIN_SIZE};

/// TerrainHelper.defaultTerrainScale: the scale a record without its own stamp was written on.
pub const DEFAULT_TERRAIN_SCALE: f64 = 1.5;
/// The frame laws a record may be stamped with (src/world/terrain/terrainSampler.js GROUND_FRAME_LAW's steps).
pub const LIFT_FRAME_LAW: u32 = 2;
pub const RELIEF_FRAME_LAW: u32 = 3;
pub const TOWN_FRAME_LAW: u32 = 4;
pub const MEET_FRAME_LAW: u32 = 5;
/// How many pixels' lift fields are kept, the longest unasked let go first.
pub const LIFT_FIELDS_KEPT: usize = 32;

/// The stream's frame: the map pixel at the scene's origin and the frame's compensation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub map_origin: [i32; 2],
    pub compensation: [f64; 3],
}

/// framePixelAt: the map pixel under scene point (x, z).
pub fn frame_pixel_at(f: &Frame, x: f64, z: f64) -> [i32; 2] {
    let c = f.compensation;
    [
        f.map_origin[0] + ((x - c[0]) / TERRAIN_SIZE).floor() as i32,
        f.map_origin[1] - ((z - c[2]) / TERRAIN_SIZE).floor() as i32,
    ]
}

/// The functions a record's height is stood over (scene x, z in; world units out). `lift(x, z, before)` is the
/// landforms' lift, `before` the old law's; `height` the streamed ground with the compensation; `bay` whether the
/// point's pixel is the Bay's; the three moves are the ground's under an older record (None where a host has none).
pub struct RecordFrame<'a> {
    pub landform: bool,
    pub compensation_y: f64,
    pub lift: &'a dyn Fn(f64, f64, bool) -> f64,
    pub height: &'a dyn Fn(f64, f64) -> f64,
    pub bay: &'a dyn Fn(f64, f64) -> bool,
    pub moved: Option<&'a dyn Fn(f64, f64) -> f64>,
    pub town_moved: Option<&'a dyn Fn(f64, f64) -> f64>,
    pub meet_moved: Option<&'a dyn Fn(f64, f64) -> f64>,
}

impl RecordFrame<'_> {
    /// groundFrameHeight: a compensation-free height at (x, z), written into DFU's frame (the lift taken off).
    pub fn ground_frame_height(&self, y: f64, x: f64, z: f64) -> f64 {
        if self.landform && y.is_finite() {
            y - (self.lift)(x, z, false)
        } else {
            y
        }
    }

    /// groundFrameNative: the same for a record in native coordinates (a pile, a foe, a guard), turned into the
    /// scene by `local_from_world` (streamingWorld.js localFromWorld).
    pub fn ground_frame_native(
        &self,
        nx: f64,
        nz: f64,
        y: f64,
        local_from_world: impl Fn(f64, f64) -> [f64; 2],
    ) -> f64 {
        if !self.landform {
            return y;
        }
        let [x, z] = local_from_world(nx, nz);
        self.ground_frame_height(y, x, z)
    }

    /// The town's blend's move under a record, 0 where the record already stands nearer today's ground.
    fn town_move(&self, yy: f64, x: f64, z: f64, meet: f64) -> f64 {
        let d = self.town_moved.map_or(0.0, |f| f(x, z));
        let h = if d != 0.0 { (self.height)(x, z) } else { f64::NAN };
        if !h.is_finite() {
            return d;
        }
        let g = h - self.compensation_y - if self.landform { (self.lift)(x, z, false) } else { 0.0 } - meet;
        if (yy - g).abs() < (yy - (g - d)).abs() {
            0.0
        } else {
            d
        }
    }

    /// restandHeight: a record's height `y` at (x, z), written on terrain scale `was` (0 for none) under frame law
    /// `frame` (None for none), stood on today's ground.
    pub fn restand_height(&self, y: f64, x: f64, z: f64, was: f64, frame: Option<u32>) -> f64 {
        let older = |law: u32| frame.is_none_or(|f| f < law);
        let relief = match self.moved {
            Some(m) if y.is_finite() && older(RELIEF_FRAME_LAW) && !(self.bay)(x, z) => m(x, z),
            _ => 0.0,
        };
        let meet = match self.meet_moved {
            Some(m) if y.is_finite() && older(MEET_FRAME_LAW) => m(x, z),
            _ => 0.0,
        };
        let town = |yy: f64| {
            if self.town_moved.is_some() && y.is_finite() && older(TOWN_FRAME_LAW) {
                self.town_move(yy, x, z, meet)
            } else {
                0.0
            }
        };
        if (was <= 0.0 || was == STREAMING_TERRAIN_SCALE) && !self.landform {
            return y + relief + town(y + relief) + meet;
        }
        if !y.is_finite() {
            return y;
        }
        let mut y = y;
        if self.landform && older(LIFT_FRAME_LAW) && !(self.bay)(x, z) {
            y -= (self.lift)(x, z, true);
        }
        y += relief;
        y += town(y);
        y += meet;
        let now = if self.landform { (self.lift)(x, z, false) } else { 0.0 };
        let r = if was > 0.0 { was / STREAMING_TERRAIN_SCALE } else { 1.0 };
        let h = (self.height)(x, z);
        if h.is_finite() {
            return y - (h - self.compensation_y - now) * (r - 1.0) + now;
        }
        y * if was > 0.0 { STREAMING_TERRAIN_SCALE / was } else { 1.0 } + now
    }
}

/// scaleOf: the scale a record was written on, the prefab's where it has no stamp.
pub fn scale_of(stamp: f64) -> f64 {
    if stamp > 0.0 {
        stamp
    } else {
        DEFAULT_TERRAIN_SCALE
    }
}

/// The lift fields' keep: at most LIFT_FIELDS_KEPT entries, a hit moved to the newest, the oldest let go first.
pub struct FieldKeep<K, V> {
    order: Vec<(K, V)>,
}

impl<K: PartialEq, V: Clone> Default for FieldKeep<K, V> {
    fn default() -> Self {
        Self { order: Vec::new() }
    }
}

impl<K: PartialEq, V: Clone> FieldKeep<K, V> {
    /// The field under `key`, made by `make` when not kept.
    pub fn get(&mut self, key: K, make: impl FnOnce() -> V) -> V {
        let v = match self.order.iter().position(|(k, _)| *k == key) {
            Some(i) => self.order.remove(i).1,
            None => {
                if self.order.len() >= LIFT_FIELDS_KEPT {
                    self.order.remove(0);
                }
                make()
            }
        };
        self.order.push((key, v.clone()));
        v
    }

    pub fn len(&self) -> usize {
        self.order.len()
    }

    pub fn is_empty(&self) -> bool {
        self.order.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixel_under_a_point() {
        let f = Frame { map_origin: [1200, 300], compensation: [0.0, 5.0, 0.0] };
        assert_eq!(frame_pixel_at(&f, 10.0, 10.0), [1200, 300]);
        assert_eq!(frame_pixel_at(&f, -1.0, -1.0), [1199, 301]);
        assert_eq!(frame_pixel_at(&f, TERRAIN_SIZE * 2.5, TERRAIN_SIZE), [1202, 299]);
    }

    #[test]
    fn records_stand_again() {
        let lift = |_x: f64, _z: f64, before: bool| if before { 2.0 } else { 10.0 };
        let height = |_x: f64, _z: f64| 105.0;
        let past_bay = |_x: f64, _z: f64| false;
        let rf = RecordFrame {
            landform: true,
            compensation_y: 5.0,
            lift: &lift,
            height: &height,
            bay: &past_bay,
            moved: None,
            town_moved: None,
            meet_moved: None,
        };
        assert_eq!(rf.ground_frame_height(50.0, 0.0, 0.0), 40.0);
        assert!(rf.ground_frame_height(f64::NAN, 0.0, 0.0).is_nan());
        // today's law and scale: the lift goes on once
        assert_eq!(rf.restand_height(40.0, 0.0, 0.0, STREAMING_TERRAIN_SCALE, Some(MEET_FRAME_LAW)), 50.0);
        // the old law past the Bay: the old lift off first
        assert_eq!(rf.restand_height(40.0, 0.0, 0.0, STREAMING_TERRAIN_SCALE, None), 48.0);
        // written at 1.5: y - (105 - 5 - 10) * 0.2 + 10
        assert!((rf.restand_height(40.0, 0.0, 0.0, 1.5, Some(MEET_FRAME_LAW)) - 32.0).abs() < 1e-9);
        // the row off and today's scale: the moves alone
        let moved = |_x: f64, _z: f64| 3.0;
        let off = RecordFrame { landform: false, moved: Some(&moved), ..rf };
        assert_eq!(off.restand_height(40.0, 0.0, 0.0, 0.0, Some(LIFT_FRAME_LAW)), 43.0);
        assert_eq!(off.restand_height(40.0, 0.0, 0.0, 0.0, Some(RELIEF_FRAME_LAW)), 40.0);
        assert_eq!(scale_of(0.0), 1.5);
        assert_eq!(scale_of(1.25), 1.25);
    }

    #[test]
    fn keep_lets_the_oldest_go() {
        let mut k = FieldKeep::default();
        let mut made = 0;
        for i in 0..LIFT_FIELDS_KEPT + 1 {
            k.get(i, || {
                made += 1;
                i
            });
        }
        assert_eq!(k.len(), LIFT_FIELDS_KEPT);
        k.get(1, || panic!("kept"));
        k.get(0, || {
            made += 1;
            0
        });
        assert_eq!(made, LIFT_FIELDS_KEPT + 2);
    }
}
