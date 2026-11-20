//! The ways past the Bay (`src/systems/livingWorld/beyondWays.js`): the road a town's travellers walk to another town
//! past the Iliac Bay, on the roads past the Bay and the land's own ground.
//!
//! The Travel Options planner (systems/travel/travelRoute.js `planRoute`, another group's) walks a table. Past the
//! Bay a pair of towns is planned on a window of the world's grid about its two ends, the window's origin the
//! table's (0, 0). The Bay's own pixels are water to a pair past the Bay, so its way never walks onto the Bay; a pair
//! across the Bay's edge reads them as the Bay's own ground. A pair asks a narrow window first and a wide one only
//! when a way outside the narrow one could still beat it.
//!
//! The ground is read a tile at a time, a few tiles a frame; a pair whose tiles are not all read waits. Everything
//! the module reads comes through [`BeyondGround`], which the host implements.

use crate::lw_ways::WayPlan;
use dfo_sheet::js::to_int32;
use std::collections::HashMap;

/// The Bay's own map is 1000 x 500 pixels (formats/woodsFile.js `MAP_WIDTH`, `MAP_HEIGHT`).
pub const BAY_W: i64 = 1000;
pub const BAY_H: i64 = 500;
/// The ground is read a tile this many pixels a side at a time.
pub const BEYOND_TILE: i64 = 64;
/// The most tiles read in one frame.
pub const BEYOND_TILES_PER_FRAME: f64 = 1.0;
/// The narrow window's reach past the two ends (pixels), and the planner's rungs asked in it.
pub const BEYOND_NEAR_PX: i64 = 21;
pub const BEYOND_NEAR_MARGINS: &[f64] = &[6.0, 20.0];
/// The wide window's reach and rungs.
pub const BEYOND_FAR_PX: i64 = 61;
pub const BEYOND_FAR_MARGINS: &[f64] = &[6.0, 20.0, 60.0];
/// A road step's cost (travelRoute.js `ROUTE_COST.road`).
pub const ROUTE_COST_ROAD: f64 = 1.0;

/// `inBay(x, y)`: whether a world pixel is the Bay's own.
pub fn in_bay(x: i64, y: i64) -> bool {
    x >= 0 && y >= 0 && x < BAY_W && y < BAY_H
}

/// The layers of the roads past the Bay a tile reads (world/arenaRoads.js `layerByte`'s kinds).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayerKind {
    Roads,
    Tracks,
    /// The crossings' joins over the Bay's own roads.
    Join,
}

/// The planner's table: a window's roads, tracks and water, a byte a pixel, and the rungs it asks.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanTable<'a> {
    pub roads: Vec<u8>,
    pub tracks: Vec<u8>,
    pub water: Vec<u8>,
    pub width: i64,
    pub height: i64,
    pub margins: &'a [f64],
}

impl PlanTable<'_> {
    /// Off the window, or water.
    pub fn is_water(&self, x: i64, y: i64) -> bool {
        x < 0
            || y < 0
            || x >= self.width
            || y >= self.height
            || self.water.get((y * self.width + x) as usize) == Some(&1)
    }
}

/// What the ways past the Bay read: the host's.
pub trait BeyondGround {
    /// `layerByte(layer(), kind, x, y)`: the roads past the Bay at a world pixel (0 with no layer laid).
    fn layer_byte(&self, kind: LayerKind, x: i64, y: i64) -> f64;
    /// Whether a pixel past the Bay is dry ground.
    fn dry(&self, x: i64, y: i64) -> bool;
    /// The Bay's drawn network for a pair across the edge: its identity, `None` while it is unbuilt.
    fn bay(&self) -> Option<u64>;
    /// The Bay's own road and track bytes at index `y * 1000 + x`, and its water, for a pair across the edge.
    fn bay_road(&self, k: usize) -> f64;
    fn bay_track(&self, k: usize) -> f64;
    fn bay_water(&self, x: i64, y: i64) -> bool;
    /// Whether the land past the Bay on `x0 <= x < x1, y0 <= y < y1` is laid whole.
    fn landed_in(&self, _x0: i64, _y0: i64, _x1: i64, _y1: i64) -> bool {
        true
    }
    /// The Travel Options planner on a table: pixels in the table's frame, `None` for no way.
    fn plan(&mut self, a: [i64; 2], b: [i64; 2], table: &PlanTable) -> Option<WayPlan>;
}

/// One tile of ground: its roads, tracks and water, `BEYOND_TILE` squared bytes each.
#[derive(Clone, Debug)]
struct Tile {
    roads: Vec<u8>,
    tracks: Vec<u8>,
    water: Vec<u8>,
}

/// A JS number stored into a `Uint8Array`.
fn byte(v: f64) -> u8 {
    to_int32(v) as u8
}

/// `createBeyondWays(deps)`: the ground past the Bay kept a tile at a time, and the pairs planned on it.
#[derive(Clone, Debug)]
pub struct BeyondWays {
    tiles: HashMap<(i64, i64), Tile>,
    edge_tiles: HashMap<(i64, i64), Tile>,
    edge_net: Option<u64>,
    budget: f64,
    tiles_per_frame: f64,
}

impl Default for BeyondWays {
    fn default() -> Self {
        BeyondWays::new(BEYOND_TILES_PER_FRAME)
    }
}

impl BeyondWays {
    pub fn new(tiles_per_frame: f64) -> Self {
        BeyondWays {
            tiles: HashMap::new(),
            edge_tiles: HashMap::new(),
            edge_net: None,
            budget: tiles_per_frame,
            tiles_per_frame,
        }
    }

    /// Whether tile (tx, ty) holds a pixel of the Bay.
    fn holds_bay(tx: i64, ty: i64) -> bool {
        let t = BEYOND_TILE;
        tx * t < BAY_W && (tx + 1) * t > 0 && ty * t < BAY_H && (ty + 1) * t > 0
    }

    /// Whether a tile is read now if the frame's budget allows: `false` while it waits.
    fn tile_ready(&mut self, g: &dyn BeyondGround, tx: i64, ty: i64, cross: bool) -> bool {
        let edge = cross && Self::holds_bay(tx, ty);
        if edge {
            let Some(b) = g.bay() else { return false };
            if Some(b) != self.edge_net {
                self.edge_tiles.clear();
                self.edge_net = Some(b);
            }
        }
        let book = if edge { &mut self.edge_tiles } else { &mut self.tiles };
        if book.contains_key(&(tx, ty)) {
            return true;
        }
        if self.budget <= 0.0 {
            return false;
        }
        self.budget -= 1.0;
        let t = BEYOND_TILE;
        let n = (t * t) as usize;
        let mut tile = Tile { roads: vec![0; n], tracks: vec![0; n], water: vec![0; n] };
        for y in 0..t {
            for x in 0..t {
                let (wx, wy, i) = (tx * t + x, ty * t + y, (y * t + x) as usize);
                if edge && in_bay(wx, wy) {
                    // across the edge: the Bay's own ground, its roads with the crossings' joins
                    let k = (wy * BAY_W + wx) as usize; // BAY-OWN: the Bay's own table, behind in_bay
                    tile.water[i] = u8::from(g.bay_water(wx, wy));
                    tile.roads[i] = (to_int32(g.bay_road(k)) | to_int32(g.layer_byte(LayerKind::Join, wx, wy))) as u8;
                    tile.tracks[i] = byte(g.bay_track(k));
                    continue;
                }
                if in_bay(wx, wy) {
                    tile.water[i] = 1;
                    continue;
                }
                tile.water[i] = u8::from(!g.dry(wx, wy));
                tile.roads[i] = byte(g.layer_byte(LayerKind::Roads, wx, wy));
                tile.tracks[i] = byte(g.layer_byte(LayerKind::Tracks, wx, wy));
            }
        }
        book.insert((tx, ty), tile);
        true
    }

    /// The window x0..x0+w-1, y0..y0+h-1 as the planner's table, or `None` while a tile of it waits.
    fn window_of<'m>(
        &mut self,
        g: &dyn BeyondGround,
        (x0, y0, w, h): (i64, i64, i64, i64),
        cross: bool,
        margins: &'m [f64],
    ) -> Option<PlanTable<'m>> {
        let t = BEYOND_TILE;
        let (tx0, ty0) = (x0.div_euclid(t), y0.div_euclid(t));
        let (tx1, ty1) = ((x0 + w - 1).div_euclid(t), (y0 + h - 1).div_euclid(t));
        for ty in ty0..=ty1 {
            for tx in tx0..=tx1 {
                if !self.tile_ready(g, tx, ty, cross) {
                    return None;
                }
            }
        }
        let n = (w * h) as usize;
        let mut table =
            PlanTable { roads: vec![0; n], tracks: vec![0; n], water: vec![0; n], width: w, height: h, margins };
        for ty in ty0..=ty1 {
            for tx in tx0..=tx1 {
                let book = if cross && Self::holds_bay(tx, ty) { &self.edge_tiles } else { &self.tiles };
                let tile = book.get(&(tx, ty))?;
                let (ax, bx) = (x0.max(tx * t), (x0 + w).min((tx + 1) * t));
                let (ay, by) = (y0.max(ty * t), (y0 + h).min((ty + 1) * t));
                for y in ay..by {
                    let src = ((y - ty * t) * t + (ax - tx * t)) as usize;
                    let dst = ((y - y0) * w + (ax - x0)) as usize;
                    let len = (bx - ax) as usize;
                    table.roads[dst..dst + len].copy_from_slice(&tile.roads[src..src + len]);
                    table.tracks[dst..dst + len].copy_from_slice(&tile.tracks[src..src + len]);
                    table.water[dst..dst + len].copy_from_slice(&tile.water[src..src + len]);
                }
            }
        }
        Some(table)
    }

    /// One ask of the planner on the window `reach` about the two ends: `None` while a tile waits or the land under
    /// the window is still being laid; `Some(None)` for no way.
    fn ask(
        &mut self,
        g: &mut dyn BeyondGround,
        a: [i64; 2],
        b: [i64; 2],
        reach: i64,
        margins: &[f64],
        cross: bool,
    ) -> Option<Option<WayPlan>> {
        let (x0, y0) = (a[0].min(b[0]) - reach, a[1].min(b[1]) - reach);
        let (w, h) = (a[0].max(b[0]) + reach - x0 + 1, a[1].max(b[1]) + reach - y0 + 1);
        if !g.landed_in(x0, y0, x0 + w, y0 + h) {
            return None;
        }
        let table = self.window_of(g, (x0, y0, w, h), cross, margins)?;
        let got = g.plan([a[0] - x0, a[1] - y0], [b[0] - x0, b[1] - y0], &table);
        Some(got.map(|mut p| {
            for px in &mut p.pixels {
                px[0] += x0;
                px[1] += y0;
            }
            p
        }))
    }

    /// `plan(a, b, cross)`: the way from pixel `a` to pixel `b` past the Bay: `Some(plan)`, `Some(None)` for none,
    /// `None` while its ground is read. `cross`: a pair across the Bay's edge.
    pub fn plan(&mut self, g: &mut dyn BeyondGround, a: [i64; 2], b: [i64; 2], cross: bool) -> Option<Option<WayPlan>> {
        let near = self.ask(g, a, b, BEYOND_NEAR_PX, BEYOND_NEAR_MARGINS, cross)?;
        // the planner's own proof: a route costing no more than this is the best there is
        let proof = 2.0 * (BEYOND_NEAR_MARGINS[BEYOND_NEAR_MARGINS.len() - 1] + 1.0) * ROUTE_COST_ROAD;
        if near.as_ref().is_some_and(|p| p.cost.is_some_and(|c| c <= proof)) {
            return Some(near);
        }
        self.ask(g, a, b, BEYOND_FAR_PX, BEYOND_FAR_MARGINS, cross)
    }

    /// `frame(n)`: a new frame: `n` tiles may be read (`None`: the book's own number).
    pub fn frame(&mut self, n: Option<f64>) {
        self.budget = n.unwrap_or(self.tiles_per_frame);
    }

    /// `clear()`: the roads past the Bay laid again: every tile read again.
    pub fn clear(&mut self) {
        self.tiles.clear();
        self.edge_tiles.clear();
    }

    /// `drop(x0, y0, x1, y1)`: a region landed on `x0 <= x < x1, y0 <= y < y1`: every tile with a pixel there read again.
    pub fn drop_region(&mut self, x0: i64, y0: i64, x1: i64, y1: i64) {
        let t = BEYOND_TILE;
        let hit = |&(tx, ty): &(i64, i64)| tx * t < x1 && (tx + 1) * t > x0 && ty * t < y1 && (ty + 1) * t > y0;
        self.tiles.retain(|k, _| !hit(k));
        self.edge_tiles.retain(|k, _| !hit(k));
    }

    /// The tiles read.
    pub fn tiles(&self) -> usize {
        self.tiles.len() + self.edge_tiles.len()
    }
}
