//! The land hosts' frame over the streamed ground (src/scenes/world.js's stream frame: tamrielRoadsHost.js `frame`,
//! tamrielSweepsHost.js, landformSitesHost.js `refresh`, townMeetsHost.js `about` and treesHost.js `frame`): each reads
//! the built pixels from the stream's [`LandBook`], and the pixels they ask built again go through the ground's
//! rebuild door.

use std::collections::HashMap;

use dfo_assets::maps::MapsFile;
use dfo_hosts::land::sweeps::{region_lattice_origin, REGION_CORE_H, REGION_CORE_W};
use dfo_hosts::land::town::TownFacts;
use dfo_terrain::location::LocationRect;

use super::town_meets::{Outline, Place};
use super::trees::{tree_frame, TreePixel};
use super::Scenes3Hosts;
use crate::exterior::Ground;
use crate::world::stream::land::LandBook;

/// terrainTiles' outline side: a pixel's tiles.
const OUTLINE: i32 = 128;

/// The Bay's places by pixel, read once off MAPS.BSA (the game's own rows: BAY-OWN, the map id's low 20 bits are
/// its pixel `y * 1000 + x`), and their outlines as read.
#[derive(Default)]
pub struct BayPlaces {
    bytes: Option<Option<[Vec<u8>; 3]>>,
    /// (x, y) -> (region, location index, map id, location type).
    at: HashMap<(i32, i32), (usize, usize, i64, u8)>,
}

impl BayPlaces {
    /// Read MAPS.BSA and index its places, once.
    fn load(&mut self, arena2: Option<&std::path::Path>) {
        if self.bytes.is_some() {
            return;
        }
        self.bytes = Some(arena2.and_then(|a| crate::places::maps_bytes(a).ok()));
        let Some(maps) = self.maps() else { return };
        let mut at = HashMap::new();
        for r in 0..maps.region_count() {
            let Ok(reg) = maps.region(r) else { continue };
            for (i, e) in reg.map_table.iter().enumerate() {
                let id = (e.map_id as u32 & 0xfffff) as i32;
                let row = (r, i, i64::from(e.map_id), e.location_type as u8);
                at.entry((id % 1000, id / 1000)).or_insert(row);
            }
        }
        self.at = at;
    }

    fn maps(&self) -> Option<MapsFile<'_>> {
        let [m, c, p] = self.bytes.as_ref()?.as_ref()?;
        MapsFile::new(m, c, p).ok()
    }
}

/// A location's grid rect as an outline of its pixel's tiles (1 inside).
fn outline_of(rect: LocationRect) -> Outline {
    let mut o = vec![0u8; (OUTLINE * OUTLINE) as usize];
    for y in rect.y_min.max(0)..=rect.y_max.min(OUTLINE - 1) {
        for x in rect.x_min.max(0)..=rect.x_max.min(OUTLINE - 1) {
            o[(y * OUTLINE + x) as usize] = 1;
        }
    }
    o
}

/// What the land frame asked of the ground this frame, for the tests.
#[derive(Debug, Default, PartialEq)]
pub struct LandAsked {
    pub near: Vec<(i32, i32)>,
    pub far: Vec<(i32, i32)>,
}

impl Scenes3Hosts {
    /// The land hosts' frame: `book` the stream's built pixels, `g` the ground (its rebuild door), `eye` the camera.
    pub fn land(&mut self, g: &mut Ground, book: &mut LandBook, eye: [f32; 3]) -> LandAsked {
        let at = g.pixel_at(eye);
        // the weather map over the land, once
        if self.weather.is_none() {
            self.weather = Some(super::weather::Weather::new(g.climate_reader()));
        }
        // the roads past the Bay: its build over the continent's lattice
        if self.roads.build.build == 0 {
            let f = g.lands_frame();
            let o = region_lattice_origin(f.x0, f.y0);
            let (ni, nj) =
                ((f.w / f64::from(REGION_CORE_W)).ceil() as i32, (f.h / f64::from(REGION_CORE_H)).ceil() as i32);
            let regions: Vec<[i32; 2]> = (0..nj).flat_map(|j| (0..ni).map(move |i| [i, j])).collect();
            let b = self.roads.start(o, &regions);
            // shortcut: the app's roads are Basic Roads' net, read whole before any pixel builds, so every region
            // lands at once and nothing built stands under an older layer; a road worker (tamrielRoadsClient.js)
            // lays them a region at a time once ported.
            for r in &regions {
                self.roads.landed(b, *r);
            }
        }
        self.roads.frame(Some(at));
        book.roads_epoch = self.sweeps.roads_epoch;
        let built: Vec<_> = book.posted.values().cloned().collect();
        let held: Vec<[i32; 2]> = book.posted.keys().map(|p| [p.0, p.1]).collect();
        let owed: Vec<[i32; 2]> = g.owed().iter().map(|p| [p.0, p.1]).collect();
        let mut asked = LandAsked::default();
        // the Imperial City's near and far views
        let lod = self.sweeps.capital_lod(&built, [at.0, at.1], |x, y| g.owes((x, y)));
        // shortcut: the landform table (landformSitesBeyond over the places past the Bay) is not handed in: the places
        // stand off a bake read before the first pixel, so it never moves, and dfo-terrain reads no landform table yet.
        let again = self.landform_sites.refresh(None, &held, &owed, |p| g.owes((p[0], p[1])));
        asked.near.extend(lod.near.iter().map(|p| (p[0], p[1])));
        asked.far.extend(lod.far.iter().chain(&again.again).map(|p| (p[0], p[1])));
        // the towns a pixel's ground meets, read as the eye's pixel changes
        if self.meets_at != Some(at) {
            self.meets_at = Some(at);
            self.meets = self.town_meets_about(at);
        }
        // the near trees: the eye's pixel and its eight neighbours framed, past the 5 x 5 let go
        let pixels: Vec<TreePixel> = book
            .posted
            .keys()
            .map(|&(x, y)| TreePixel {
                px: [x, y],
                dist2: f64::from((x - at.0).pow(2) + (y - at.1).pow(2)),
                has_translation: true,
                has_trees: g.pixel_flats((x, y)).is_some_and(|f| !f.is_empty()),
            })
            .collect();
        // Low Poly Trees' Enabled (src/systems/modSettings.js default true); the jungle's door is not stood
        let tf = tree_frame(&pixels, true, false);
        let flats = |p: (i32, i32)| g.pixel_flats(p).map_or_else(Vec::new, |f| f.iter().map(|t| t.2).collect());
        book.trees.frame(&tf.framed, &tf.dropped, flats);
        g.rebuild(&asked.near, &asked.far);
        asked
    }

    /// `about(px, py)`: the Bay towns about pixel `at` whose ground the pixel's meets (the pixel's own is the ground's
    /// stamp, not handed in).
    // shortcut: dfo-terrain's pixel build takes no neighbour outlines, so the meets are kept (`meets`) and not yet
    // shaped into the ground.
    fn town_meets_about(&mut self, at: (i32, i32)) -> Option<Vec<(i32, i32, Outline)>> {
        self.bay_places.load(self.arena2.as_deref());
        let places = &self.bay_places;
        let maps = places.maps()?;
        let place_at = |x: i32, y: i32| {
            let &(_, _, key, t) = places.at.get(&(x, y))?;
            let facts = TownFacts { has_exterior: true, location_type: Some(t), spawned: false, capital: false };
            Some(Place { key, facts })
        };
        let outline = |p: &Place| {
            let &(r, i, _, _) = places.at.values().find(|v| v.2 == p.key)?;
            let reg = maps.region(r).ok()?;
            let loc = maps.location_in(&reg, r, i).ok()?;
            Some(outline_of(crate::exterior::grid_rect(&loc)))
        };
        self.town_meets.about(at.0, at.1, None, place_at, outline)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_outline_is_its_rect_clipped_to_the_pixel() {
        let o = outline_of(LocationRect { x_min: -2, x_max: 1, y_min: 126, y_max: 130 });
        assert_eq!(o.iter().filter(|&&v| v == 1).count(), 2 * 2);
        assert_eq!(o[(127 * OUTLINE + 1) as usize], 1);
    }
}
