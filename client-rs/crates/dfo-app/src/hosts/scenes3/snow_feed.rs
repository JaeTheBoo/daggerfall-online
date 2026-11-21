//! The snow lane's inputs (src/scenes/world.js `climateAt` and the air it hands systems/weather/airGround.js, and
//! snowCoverHost.js `capOf` / `ashOf`): the world's climate at a map pixel, Tamriel-wide, read by the pack's weather
//! history (dfo-travel `WeatherMap`), its air and the summits' cap (dfo-terrain `snowcap`).
//!
//! Seams: the air reads the climates only (lawAirGround's heights and heat are not handed), and the landforms' zones and
//! Red Mountain's lift are not in the app, so a corner's cap is its climates' line and no ash bares it.

use std::path::Path;

use dfo_assets::pak::PakFile;
use dfo_hosts::land::snow_cover::SPACING;
use dfo_terrain::continent::Continent;
use dfo_terrain::in_bay;
use dfo_terrain::snowcap::{ash_share_at, cap_line_at, CapLand};
use dfo_travel::air::{Air, AirGround};
use dfo_travel::clock::SkyLaw;
use dfo_travel::snowpack::SnowpackLattice;
use dfo_travel::weather_field::Land;
use dfo_travel::weather_map::WeatherMap;

/// groundClimateIndex over the whole map: CLIMATE.PAK on the Bay, the continent's bake past it.
pub struct WorldClimate {
    pak: PakFile,
    continent: Continent,
}

impl WorldClimate {
    pub fn load(arena2: &Path) -> Result<Self, String> {
        let bytes = dfo_scene::build::read_arena2(arena2, "CLIMATE.PAK")?;
        let pak = PakFile::new(&bytes).map_err(|e| e.0)?;
        Ok(WorldClimate { pak, continent: Continent::load_default()? })
    }

    /// The climate index at map pixel (px, py).
    pub fn at(&self, px: i32, py: i32) -> i32 {
        if in_bay(px, py) {
            // BAY-OWN: CLIMATE.PAK is the Bay's own grid (MapsFile climate_index, +1 X to meet the heightmap)
            self.pak.value(px + 1, py)
        } else {
            self.continent.climate(px, py)
        }
    }
}

impl Land for WorldClimate {
    fn climate_at(&self, px: i64, py: i64) -> Option<i64> {
        Some(i64::from(self.at(px as i32, py as i32)))
    }
}

impl CapLand for WorldClimate {
    fn zone(&self, _px: i32, _py: i32) -> Option<(&str, i32)> {
        None
    }
    fn red_mountain_lift(&self, _px: i32, _py: i32) -> f64 {
        0.0
    }
}

/// The air's ground: the climates alone.
struct AirClimate(&'static WorldClimate);

impl AirGround for AirClimate {
    fn climate_at(&self, px: i64, py: i64) -> Option<i64> {
        self.0.climate_at(px, py)
    }
}

/// The lattice the snow host reads, over the world's climates and the shared sky's calendar.
pub struct SnowFeed {
    pub lattice: SnowpackLattice<'static>,
    climate: &'static WorldClimate,
}

impl SnowFeed {
    /// The feed over the game's data at `arena2`. The climate, its weather map and its air are made once and kept for
    /// the program's life (the lattice borrows them).
    pub fn load(arena2: &Path) -> Result<Self, String> {
        let climate: &'static WorldClimate = Box::leak(Box::new(WorldClimate::load(arena2)?));
        let map: &'static WeatherMap<'static> = Box::leak(Box::new(WeatherMap::new(climate, Some(SkyLaw::default()))));
        let air: &'static Air = Box::leak(Box::new(Air::new(Some(Box::new(AirClimate(climate))))));
        Ok(SnowFeed { lattice: SnowpackLattice::new(map, air, i64::from(SPACING)), climate })
    }

    /// A lattice corner's cap line and ash share (`capOf`, `ashOf`).
    pub fn cap_ash(climate: &WorldClimate, cx: i32, cy: i32) -> (f64, f64) {
        (cap_line_at(cx, cy, &|x, y| climate.at(x, y), climate), ash_share_at(cx, cy, climate))
    }

    /// The lattice and the cap reader, apart, for the snow host's tick.
    pub fn parts(&mut self) -> (&mut SnowpackLattice<'static>, &'static WorldClimate) {
        (&mut self.lattice, self.climate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_terrain::snowcap::CAP_NONE;

    /// Skips without the game's data or the continent bake.
    fn feed() -> Option<SnowFeed> {
        let a = dfo_assets::arena2_path()?;
        SnowFeed::load(&a).map_err(|e| eprintln!("snow feed: {e}, skipped")).ok()
    }

    #[test]
    fn the_climate_reads_past_the_bay_and_the_cap_is_its_lines() {
        let Some(mut f) = feed() else { return };
        let (_, climate) = f.parts();
        // Daggerfall's pixel and one in Skyrim, past the Bay
        assert!(climate.at(207, 213) > 0);
        assert!(climate.at(2600, 150) > 0);
        let (cap, ash) = SnowFeed::cap_ash(climate, 2600, 150);
        assert!(cap > 0.0 && cap <= CAP_NONE);
        assert_eq!(ash, 0.0);
    }

    #[test]
    fn a_winter_window_reads_the_pack() {
        let Some(mut f) = feed() else { return };
        let (lattice, climate) = f.parts();
        // a winter's minute on the shared clock, over Skyrim's mountains past the Bay
        let t = dfo_travel::clock::shared_classic_minutes(1.9e12);
        let (ci, cj) = lattice.index_of(2600.0, 150.0);
        let keys: Vec<(i64, i64)> = (-1..=1).flat_map(|j| (-1..=1).map(move |i| (ci + i, cj + j))).collect();
        let started = std::time::Instant::now();
        keys.iter().for_each(|&(i, j)| {
            lattice.point(i, j, t);
        });
        lattice.advance(&keys, t);
        eprintln!("snow feed: 9 points in {:?}", started.elapsed());
        let (cap, ash) = SnowFeed::cap_ash(climate, (ci * 2) as i32, (cj * 2) as i32);
        let (target, _) = dfo_rulesl::snow_read::read_now(lattice.point(ci, cj, t), t, cap, ash);
        assert!(target.iter().all(|v| v.is_finite()), "a line read: {target:?}");
    }

    #[test]
    fn a_frame_past_its_budget_makes_one_new_point() {
        let Some(mut f) = feed() else { return };
        let t = dfo_travel::clock::shared_classic_minutes(1.9e12);
        let gone = std::time::Instant::now();
        let w = super::super::snow_cover::window_made(&mut f.lattice, (1300, 75), t, gone);
        assert_eq!(w.len(), 1);
        let w = super::super::snow_cover::window_made(&mut f.lattice, (1300, 75), t, gone);
        assert_eq!(w.len(), 2, "the made one kept, one more made");
    }
}
