//! Basic Roads' path data (`src/world/road/pathData.js`): the map pixel's world units, a path's width and the reads of
//! a pixel's path byte. On the Bay's table every byte is the mod's own; past it a road's or a track's byte is the
//! layer past the Bay's (the JS installs that reader globally, here the caller hands the layer in) and a river's or
//! a stream's is none.

use crate::arenaroads::{ArenaLayer, LayerKind};
use crate::roads::{RoadNet, MAP_H, MAP_W};

pub const MP_WORLD_UNITS: f64 = 32768.0;
pub const HALF_MP_WORLD_UNITS: f64 = MP_WORLD_UNITS / 2.0;
/// One terrain tile, native units.
pub const T_SIZE: f64 = MP_WORLD_UNITS / 128.0;
/// A path's width, native units.
pub const P_SIZE: f64 = T_SIZE * 2.0;

/// The four path arrays, in the mod's own index order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathType {
    Roads,
    Tracks,
    Rivers,
    Streams,
}

/// The network a read asks: the Bay's table and, past it, the layer (none reads 0 there).
#[derive(Clone, Copy)]
pub struct Paths<'a> {
    pub net: &'a RoadNet,
    pub past: Option<&'a ArenaLayer>,
}

/// Is a pixel on the mod's table, the Bay's 1000 x 500?
fn on_table(x: i32, y: i32) -> bool {
    // BAY-OWN: the mod's arrays are the Bay's own
    (0..MAP_W as i32).contains(&x) && (0..MAP_H as i32).contains(&y)
}

impl Paths<'_> {
    /// dataPoint: one array's byte at a pixel, 0 off every network.
    pub fn data_point(&self, t: PathType, x: i32, y: i32) -> u8 {
        if !on_table(x, y) {
            let kind = match t {
                PathType::Roads => LayerKind::Roads,
                PathType::Tracks => LayerKind::Tracks,
                _ => return 0,
            };
            return self.past.map_or(0, |l| l.byte(kind, x, y));
        }
        let a = match t {
            PathType::Roads => &self.net.roads,
            PathType::Tracks => &self.net.tracks,
            PathType::Rivers => &self.net.rivers,
            PathType::Streams => &self.net.streams,
        };
        a[y as usize * MAP_W + x as usize]
    }

    /// pathsDataPoint: roads OR tracks.
    pub fn paths_data_point(&self, x: i32, y: i32) -> u8 {
        self.data_point(PathType::Roads, x, y) | self.data_point(PathType::Tracks, x, y)
    }

    /// tablePathsDataPoint: roads OR tracks on the table alone, 0 past it.
    pub fn table_paths_data_point(&self, x: i32, y: i32) -> u8 {
        if on_table(x, y) {
            self.paths_data_point(x, y)
        } else {
            0
        }
    }

    /// roadsDataPoint: roads alone.
    pub fn roads_data_point(&self, x: i32, y: i32) -> u8 {
        self.data_point(PathType::Roads, x, y)
    }
}
