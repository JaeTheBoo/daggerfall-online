//! src/world/pastBayPlaces.js: the places past the Bay a journey may go to, kept in bins of 64 x 64 map pixels and read
//! back by a pixel rectangle (TAMRIEL-WIDE: any world pixel). The law that names a place's summary is the host's;
//! the thread packing (packPastBayPlaces) is the JS's worker transport.

use std::collections::HashMap;

/// A bin's side in map pixels (src/world/arenaRoads.js ROAD_TILE).
pub const ROAD_TILE: f64 = 64.0;

/// A place past the Bay: its pixel and its kind.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PastBayPlace {
    pub x: f64,
    pub y: f64,
    pub kind: u8,
}

/// src/world/arenaRoads.js roadTileKey.
fn road_tile_key(tx: f64, ty: f64) -> f64 {
    (ty + 4096.0) * 8192.0 + (tx + 4096.0)
}

#[derive(Clone, Debug, Default)]
struct Bin {
    v: u64,
    list: Vec<PastBayPlace>,
}

/// The kept places and the version every reset and add moves.
#[derive(Clone, Debug, Default)]
pub struct PastBayPlaces {
    bins: HashMap<u64, Bin>,
    version: u64,
}

impl PastBayPlaces {
    pub fn new() -> Self {
        Self::default()
    }

    fn key(tx: f64, ty: f64) -> u64 {
        road_tile_key(tx, ty).to_bits()
    }

    /// None: a build starting.
    pub fn reset(&mut self) {
        self.bins.clear();
        self.version += 1;
    }

    /// A region's places, kept.
    pub fn add(&mut self, places: &[PastBayPlace]) {
        self.version += 1;
        for p in places {
            let k = Self::key((p.x / ROAD_TILE).floor(), (p.y / ROAD_TILE).floor());
            let bin = self.bins.entry(k).or_default();
            bin.list.push(*p);
            bin.v = self.version;
        }
    }

    /// Moves on every reset and add.
    pub fn version(&self) -> u64 {
        self.version
    }

    /// The add that last moved a bin (0: it holds none).
    pub fn stamp(&self, tx: f64, ty: f64) -> u64 {
        self.bins.get(&Self::key(tx, ty)).map_or(0, |b| b.v)
    }

    /// The places on the pixels `x0 <= x < x1`, `y0 <= y < y1`, bin by bin from the north-west.
    pub fn places_in(&self, x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<PastBayPlace> {
        let mut out = Vec::new();
        if x1 <= x0 || y1 <= y0 || !(x0.is_finite() && y0.is_finite() && x1.is_finite() && y1.is_finite()) {
            return out;
        }
        let mut ty = (y0 / ROAD_TILE).floor();
        while ty <= ((y1 - 1.0) / ROAD_TILE).floor() {
            let mut tx = (x0 / ROAD_TILE).floor();
            while tx <= ((x1 - 1.0) / ROAD_TILE).floor() {
                if let Some(b) = self.bins.get(&Self::key(tx, ty)) {
                    out.extend(b.list.iter().filter(|p| p.x >= x0 && p.x < x1 && p.y >= y0 && p.y < y1));
                }
                tx += 1.0;
            }
            ty += 1.0;
        }
        out
    }
}
