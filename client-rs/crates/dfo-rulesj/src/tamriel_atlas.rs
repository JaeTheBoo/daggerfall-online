//! The places past the Bay over a pixel rectangle (src/world/tamrielAtlas.js): the roll asked a tile (ATLAS_TILE
//! pixels square) at a time and its tiles kept, the oldest read let go past ATLAS_TILES_KEPT, every tile dropped when
//! the stamp moves. atlasStamp's parts are the land's, the fit's, the Arena places' and the capitals' versions: the
//! caller hands the stamp in.

use dfo_travel::world::in_bay;
use indexmap::IndexMap;

/// A tile's side, Bay pixels.
pub const ATLAS_TILE: i64 = 32;
/// How many tiles are kept.
pub const ATLAS_TILES_KEPT: usize = 2048;

/// A place on a pixel: where, its MAPS.BSA location type, its name.
#[derive(Clone, Debug, PartialEq)]
pub struct AtlasPlace {
    pub x: i64,
    pub y: i64,
    pub kind: i64,
    pub name: String,
}

/// createTamrielAtlas: the roll `place_at(x, y)` (never asked of a Bay pixel) and its kept tiles.
pub struct TamrielAtlas<P, S> {
    place_at: P,
    tiles: IndexMap<(i64, i64), Vec<AtlasPlace>>,
    kept: Option<S>,
}

impl<P: FnMut(i64, i64) -> Option<(i64, String)>, S: PartialEq + Clone> TamrielAtlas<P, S> {
    pub fn new(place_at: P) -> Self {
        Self { place_at, tiles: IndexMap::new(), kept: None }
    }

    fn roll_tile(&mut self, tx: i64, ty: i64) -> Vec<AtlasPlace> {
        let mut out = Vec::new();
        for y in ty * ATLAS_TILE..(ty + 1) * ATLAS_TILE {
            for x in tx * ATLAS_TILE..(tx + 1) * ATLAS_TILE {
                if in_bay(x as f64, y as f64) {
                    continue;
                }
                if let Some((kind, name)) = (self.place_at)(x, y) {
                    out.push(AtlasPlace { x, y, kind, name });
                }
            }
        }
        out
    }

    /// placesIn: the places on x0 <= x < x1, y0 <= y < y1, tile by tile (rows, then columns), under `stamp`.
    pub fn places_in(&mut self, x0: i64, y0: i64, x1: i64, y1: i64, stamp: &S) -> Vec<AtlasPlace> {
        if self.kept.as_ref() != Some(stamp) {
            self.tiles.clear();
            self.kept = Some(stamp.clone());
        }
        let mut out = Vec::new();
        if x1 <= x0 || y1 <= y0 {
            return out;
        }
        let mut had = Vec::new();
        for ty in y0.div_euclid(ATLAS_TILE)..=(y1 - 1).div_euclid(ATLAS_TILE) {
            for tx in x0.div_euclid(ATLAS_TILE)..=(x1 - 1).div_euclid(ATLAS_TILE) {
                if !self.tiles.contains_key(&(tx, ty)) {
                    let t = self.roll_tile(tx, ty);
                    self.tiles.insert((tx, ty), t);
                }
                had.push((tx, ty));
            }
        }
        for k in had {
            // read again: to the back of the line
            let tile = self.tiles.shift_remove(&k).unwrap_or_default();
            out.extend(tile.iter().filter(|p| p.x >= x0 && p.x < x1 && p.y >= y0 && p.y < y1).cloned());
            self.tiles.insert(k, tile);
        }
        while self.tiles.len() > ATLAS_TILES_KEPT {
            self.tiles.shift_remove_index(0);
        }
        out
    }

    /// tilesKept.
    pub fn tiles_kept(&self) -> usize {
        self.tiles.len()
    }
}
