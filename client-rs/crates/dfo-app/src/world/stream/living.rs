//! The living world's towns from the stream (src/scenes/pixelBuild.js's walkers' grid and `new LivingTown(nav, ...)`):
//! each built Bay pixel with a populated town on it hands the living world (crate::hosts::living) its street grid
//! (src/world/city/cityNavigation.js CityNavigation, ported here), its record, its buildings and its location frame's
//! origin; a pixel let go drops its town.
//!
//! Departures, named: the buildings are each block's own building records (src/world/buildingSummaries.js merges the
//! location's named buildings over them first); no doors (the JS reads the built town's door matrices); the grid is
//! not carved round walls, yards, the monument or a capital's works (townWalls.js, carveYards, carveLefay,
//! carveCapitalWalks); the classic lane's water records. Past the Bay the town is the world host's place on the pixel
//! (crate::places::living_row_past_the_bay), its region, area and port the world registry's (worldPlaces.js
//! placeOfRow); its own blocks (dfo_scene::own) are not in BLOCKS.BSA, so their cells stay unwalked.
//! shortcut: dfo_scene::own blocks' nav cells and buildings are not read; upgrade when OwnBake keeps their automap,
//! ground tiles and building records.

use std::collections::HashMap;
use std::path::PathBuf;

use dfo_assets::blocks::BlocksFile;
use dfo_assets::maps::{longitude_latitude_to_map_pixel, Location, MapsFile};
use dfo_intent::world_pixel_key;
use dfo_society::lw_census::{LwBuilding, LwTown};
use dfo_society::lw_town_paths::NavGrid;
use dfo_society::talk::make_building_key;
use dfo_terrain::location::tile_origin;
use dfo_terrain::{in_bay, TERRAIN_SIZE};

use super::{BuiltPixel, PixelHost};
use crate::hosts::living::TownBuilt;

/// cityNavigation.js NAV_CELLS_PER_BLOCK.
pub const NAV_CELLS_PER_BLOCK: usize = 64;
/// src/scenes/shared.js POPULATED_LOCATION_TYPES: the location types whose streets have walkers.
const POPULATED_LOCATION_TYPES: [u8; 7] = [0, 1, 2, 3, 5, 6, 8];
/// One ground tile (metres).
const TILE: f64 = TERRAIN_SIZE / 128.0;

/// cityNavigation.js tileWeight, the classic lane: a ground record's walking weight (0 never walked).
pub fn tile_weight(tile: u8) -> u8 {
    match tile {
        0 | 5 | 6 | 20 | 21 | 30 | 31 => 0,
        3 => 4,
        1 => 6,
        2 => 12,
        46 | 47 | 55 => 15,
        _ => 7,
    }
}

/// CityNavigation: the town's walking grid, a weight in each cell's high nibble.
pub struct CityNav {
    pub width: usize,
    pub height: usize,
    pub grid: Vec<u8>,
}

impl CityNav {
    pub fn new(blocks_w: usize, blocks_h: usize) -> CityNav {
        let (width, height) = (blocks_w * NAV_CELLS_PER_BLOCK, blocks_h * NAV_CELLS_PER_BLOCK);
        CityNav { width, height, grid: vec![0; width * height] }
    }

    /// setBlockData: a covered automap cell stays 0; the rest weigh their ground tile (`tile(tx, ty)`, the block's
    /// own 16 x 16 grid), the block's rows flipped onto the world's.
    pub fn set_block(&mut self, bx: usize, by: usize, auto_map: &[u8], tile: impl Fn(usize, usize) -> u8) {
        let n = NAV_CELLS_PER_BLOCK;
        for y in 0..n {
            let row = by * n + (n - 1 - y);
            for x in 0..n {
                if auto_map.get(y * n + x).is_none_or(|&c| c != 0) {
                    continue;
                }
                self.grid[row * self.width + bx * n + x] = tile_weight(tile(x >> 2, y >> 2) & 0x3f) << 4;
            }
        }
    }
}

impl NavGrid for CityNav {
    fn width(&self) -> usize {
        self.width
    }
    fn height(&self) -> usize {
        self.height
    }
    fn weight_at(&self, x: i64, y: i64) -> f64 {
        if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
            f64::from(self.grid[y as usize * self.width + x as usize] >> 4)
        } else {
            0.0
        }
    }
}

/// What the living world is told: a town stood on a built pixel, or a pixel's town dropped.
pub enum TownEvent {
    Built(Box<TownBuilt>),
    Dropped(i64),
}

/// The files the feed reads, once.
struct Files {
    maps: [Vec<u8>; 3],
    blocks: Vec<u8>,
    /// BAY-OWN: the Bay's towns by their world pixel key: (region, location).
    towns: HashMap<u32, (usize, usize)>,
    /// The land trace past the Bay (its provinces), loaded at the first town past the Bay; None if it would not load.
    trace: Option<Option<crate::world::tamriel_trace::TamrielTrace>>,
}

/// The stream's host that hands the living world its towns.
#[derive(Default)]
pub struct LivingFeed {
    arena2: Option<PathBuf>,
    /// None until the first town pixel asks; Some(None) when the files would not read (said once).
    files: Option<Option<Files>>,
    events: Vec<TownEvent>,
    /// The pixels a town was handed for.
    held: std::collections::HashSet<u32>,
}

impl LivingFeed {
    pub fn new(arena2: Option<PathBuf>) -> LivingFeed {
        LivingFeed { arena2, ..LivingFeed::default() }
    }

    /// A new place: every town handed is dropped (its pixels go without a word).
    pub fn new_place(&mut self) {
        let held = std::mem::take(&mut self.held);
        self.events.extend(held.into_iter().map(|k| TownEvent::Dropped(k as i64)));
    }

    /// The towns stood and dropped since the last call, in order.
    pub fn take(&mut self) -> Vec<TownEvent> {
        std::mem::take(&mut self.events)
    }

    fn files(&mut self) -> Option<&Files> {
        let arena2 = self.arena2.clone();
        self.files
            .get_or_insert_with(|| {
                let read = || -> Result<Files, String> {
                    let a = arena2.as_deref().ok_or("no ARENA2")?;
                    let maps = crate::places::maps_bytes(a)?;
                    let blocks = dfo_scene::build::read_arena2(a, "BLOCKS.BSA")?;
                    let [m, c, p] = &maps;
                    let file = MapsFile::new(m, c, p).map_err(|e| e.0)?;
                    let mut towns = HashMap::new();
                    for r in 0..file.region_count() {
                        let Ok(reg) = file.region(r) else { continue };
                        for (l, e) in reg.map_table.iter().enumerate() {
                            let (x, y) = longitude_latitude_to_map_pixel(e.longitude as i32, e.latitude as i32);
                            if POPULATED_LOCATION_TYPES.contains(&(e.location_type as u8)) {
                                towns.insert(world_pixel_key(x, y), (r, l));
                            }
                        }
                    }
                    Ok(Files { maps, blocks, towns, trace: None })
                };
                read().map_err(|e| eprintln!("dfo-app: the living world stands no towns ({e})")).ok()
            })
            .as_ref()
    }

    /// The town on pixel `key` with its pixel's corner at `corner`, None where no populated town stands: a Bay pixel's
    /// MAPS.BSA row, a pixel past it the world host's place (TAMRIEL-WIDE; livingIndex.js townAt reads both off the
    /// world's registry).
    fn town(&mut self, key: u32, corner: [f32; 2]) -> Option<TownBuilt> {
        let arena2 = self.arena2.clone();
        self.files()?;
        let Some(Some(f)) = self.files.as_mut() else { return None };
        let (x, y) = dfo_travel::world::world_pixel_of_key(key as i64);
        if !in_bay(x as i32, y as i32) && f.trace.is_none() {
            let t = arena2.as_deref().map(crate::world::tamriel_trace::TamrielTrace::load);
            f.trace = Some(t.and_then(|r| r.map_err(|e| eprintln!("dfo-app: no provinces past the Bay ({e})")).ok()));
        }
        let [m, c, p] = &f.maps;
        let maps = MapsFile::new(m, c, p).ok()?;
        let blocks = BlocksFile::new(&f.blocks).ok()?;
        if !in_bay(x as i32, y as i32) {
            let trace = f.trace.as_ref().and_then(|t| t.as_ref());
            let row = crate::places::living_row_past_the_bay(&maps, &blocks, trace, x as i32, y as i32)
                .map_err(|e| eprintln!("dfo-app: no town past the Bay at ({x}, {y}) ({e})"))
                .ok()??;
            // pixelBuild.js `populated`: shared.js POPULATED_LOCATION_TYPES, past the Bay too.
            if !POPULATED_LOCATION_TYPES.contains(&(row.loc.map_table_data.location_type as u8)) {
                return None;
            }
            return Some(town_built(key, corner, &row.loc, &blocks, (row.region, row.area, row.port)));
        }
        // BAY-OWN: the Bay's MAPS.BSA rows; bayPlaces.js: its area its region, its port Travel Options' list.
        let &(r, l) = f.towns.get(&key)?;
        let loc = maps.location_in(&maps.region(r).ok()?, r, l).ok()?;
        let port = dfo_rulesc::systems::travel::ports::has_port(Some(f64::from(loc.map_table_data.map_id as u32)));
        let region = loc.region_index as i64;
        Some(town_built(key, corner, &loc, &blocks, (region, region, port)))
    }
}

/// pixelBuild.js's walkers' grid and the town's record for location `loc` on pixel `key` at `corner`.
/// `(region, area, port)` the registry's (livingIndex.js townOf); `people` the climate's under it (the host's peopleAt).
fn town_built(key: u32, corner: [f32; 2], loc: &Location, blocks: &BlocksFile, at: (i64, i64, bool)) -> TownBuilt {
    let e = &loc.exterior.exterior_data;
    let (w, h) = (e.width as usize, e.height as usize);
    let mut nav = CityNav::new(w, h);
    let mut buildings = Vec::new();
    for by in 0..h {
        for bx in 0..w {
            let Some(rmb) = e.block_names.get(by * w + bx).and_then(|n| blocks.block_by_name(n).ok()) else {
                continue;
            };
            let Some(rmb) = rmb.rmb_block else { continue };
            let fh = &rmb.fld_header;
            let tiles = &fh.ground_data.ground_tiles;
            nav.set_block(bx, by, &fh.auto_map_data, |tx, ty| {
                tiles.get(tx).and_then(|c| c.get(ty)).map_or(0, |t| t.texture_record)
            });
            for (i, b) in fh.building_data_list.iter().enumerate() {
                buildings.push(LwBuilding {
                    key: make_building_key(bx as i32, by as i32, i as i32) as f64,
                    kind: b.building_type as f64,
                    quality: Some(b.quality as f64),
                    faction_id: Some(b.faction_id as f64),
                });
            }
        }
    }
    let (px, py) = dfo_travel::world::world_pixel_of_key(key as i64);
    let mt = &loc.map_table_data;
    let town = LwTown {
        map_id: mt.map_id as u32 as f64,
        name: Some(loc.name.clone()),
        px: Some(px as f64),
        py: Some(py as f64),
        kind: Some(mt.location_type as f64),
        region: Some(at.0 as f64),
        area: Some(at.1 as f64),
        people: Some(f64::from(loc.climate.people)),
        blocks: (w * h) as f64,
        port: at.2,
    };
    let (ox, oy) = tile_origin(loc);
    TownBuilt {
        key: key as i64,
        grid: Box::new(nav),
        town,
        buildings,
        doors: Vec::new(),
        town_name: Some(loc.name.clone()),
        region_name: Some(loc.region_name.clone()),
        origin: [corner[0] as f64 + ox as f64 * TILE, corner[1] as f64 + oy as f64 * TILE],
    }
}

impl PixelHost for LivingFeed {
    fn built(&mut self, b: &BuiltPixel) {
        // A pixel built again stands its town afresh (the living world drops the old one first).
        if let Some(t) = self.town(b.key, b.corner) {
            self.held.insert(b.key);
            self.events.push(TownEvent::Built(Box::new(t)));
        }
    }
    fn unbuilt(&mut self, key: u32) {
        if self.held.remove(&key) {
            self.events.push(TownEvent::Dropped(key as i64));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grid_weighs_the_ground_and_flips_the_block_rows() {
        let mut nav = CityNav::new(2, 1);
        let mut auto = vec![0u8; 64 * 64];
        auto[0] = 7; // the block's first cell is covered
        nav.set_block(1, 0, &auto, |tx, _| if tx == 0 { 2 } else { 46 });
        // RMB row 0 is the world's top row (63); its first cell covered, the next grass.
        assert_eq!(nav.weight_at(64, 63), 0.0);
        assert_eq!(nav.weight_at(65, 63), 12.0);
        assert_eq!(nav.weight_at(64 + 8, 0), 15.0, "a road");
        assert_eq!(nav.weight_at(0, 0), 0.0, "a block not set stays unwalked");
        assert_eq!(nav.weight_at(-1, 0), 0.0);
        assert_eq!(tile_weight(5), 0, "water is never walked");
    }

    #[test]
    fn a_bay_town_and_a_town_past_the_bay_each_hand_their_town() {
        let Some(a) = dfo_assets::arena2_path() else { return };
        let mut f = LivingFeed::new(Some(a));
        // A Bay town (BAY-OWN: its MAPS.BSA row).
        let bay = f
            .files()
            .and_then(|fs| {
                fs.towns.keys().copied().find(|&k| dfo_travel::world::in_bay(world_pixel_of(k).0, world_pixel_of(k).1))
            })
            .expect("the Bay has towns");
        f.built(&BuiltPixel { key: bay, corner: [100.0, 200.0], pit: None });
        // TAMRIEL-WIDE: Solitude's slice past the Bay, with the places bake; a pixel past the Bay with no town hands none.
        let past = world_pixel_key(1569, -430);
        let baked = dfo_scene::places::default_path().exists();
        f.built(&BuiltPixel { key: past, corner: [0.0; 2], pit: None });
        f.built(&BuiltPixel { key: world_pixel_key(-30, 600), corner: [0.0; 2], pit: None });
        f.unbuilt(bay);
        f.unbuilt(past);
        let ev = f.take();
        let TownEvent::Built(t) = &ev[0] else { panic!("the Bay town first") };
        assert_eq!(t.key, bay as i64);
        assert!(t.town.region.unwrap() >= 0.0 && t.town.region.unwrap() < 62.0);
        assert_eq!(t.town.area, t.town.region, "a Bay town's area is its region");
        assert!(t.town.people.is_some());
        assert!(t.grid.width() >= 64 && t.origin[0] >= 100.0 && t.origin[1] >= 200.0);
        if !baked {
            eprintln!("skipped past the Bay: no places bake (node conformance/run-all.mjs)");
            assert_eq!(ev.len(), 2);
            return;
        }
        assert_eq!(ev.len(), 4, "two towns stood, two dropped");
        let TownEvent::Built(p) = &ev[1] else { panic!("the town past the Bay next") };
        assert_eq!(p.key, past as i64);
        assert_eq!((p.town.px, p.town.py), (Some(1569.0), Some(-430.0)));
        // TAMRIEL-WIDE: Skyrim's region (62..70) and an area of its district past the Bay's.
        let region = p.town.region.unwrap();
        assert!((62.0..=70.0).contains(&region), "region {region}");
        assert!(p.town.area.unwrap() >= 62.0, "area {:?}", p.town.area);
        assert_eq!(p.town.name.as_deref(), Some("Solitude"));
        assert!(p.town.people.is_some());
        assert_eq!(p.town.map_id as u32, dfo_rulesg::past_bay_rows::capital_place_id(1.0, 0.0));
        assert!(p.grid.width() >= 64 && p.town.blocks >= 1.0);
        let walked = (0..p.grid.height() as i64)
            .flat_map(|y| (0..p.grid.width() as i64).map(move |x| (x, y)))
            .filter(|&(x, y)| p.grid.weight_at(x, y) > 0.0)
            .count();
        assert!(walked > 0, "its streets are walked");
        assert!(!p.buildings.is_empty(), "its buildings are read");
        assert!(matches!(ev[2], TownEvent::Dropped(k) if k == bay as i64));
        assert!(matches!(ev[3], TownEvent::Dropped(k) if k == past as i64));
    }

    fn world_pixel_of(k: u32) -> (f64, f64) {
        let (x, y) = dfo_travel::world::world_pixel_of_key(k as i64);
        (x as f64, y as f64)
    }
}
