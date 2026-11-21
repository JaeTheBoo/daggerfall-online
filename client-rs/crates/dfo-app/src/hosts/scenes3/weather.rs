//! The weather map over the land (src/scenes/world.js `climateAt` over the ground's files, src/systems/weatherMap.js),
//! read by the overworld forecast (overworldForecastHost.js `hereAt`) and the snow on the ground (snowCoverHost.js's
//! pack lattice over the map and the air).
//!
//! The map, the air and the lattice borrow the land for the program's life: they are made once, at the first ground,
//! and leaked (the land is the world's own files, the same for every place).

use std::cell::RefCell;
use std::collections::HashMap;

use dfo_travel::air::{Air, AirGround};
use dfo_travel::ow_forecast::{HERE_HOURS, HERE_STEP_MIN};
use dfo_travel::snowpack::SnowpackLattice;
use dfo_travel::weather_field::{field_from_native, Land};
use dfo_travel::weather_map::{Forecast, WeatherMap};

/// The land's climate by world pixel, read through the ground's files and kept.
pub struct LandClimate {
    read: Box<dyn Fn(i32, i32) -> Option<i32>>,
    kept: RefCell<HashMap<(i64, i64), Option<i64>>>,
}

impl LandClimate {
    pub fn new(read: impl Fn(i32, i32) -> Option<i32> + 'static) -> LandClimate {
        LandClimate { read: Box::new(read), kept: RefCell::default() }
    }

    fn at(&self, px: i64, py: i64) -> Option<i64> {
        *self.kept.borrow_mut().entry((px, py)).or_insert_with(|| {
            let ok = |v: i64| i32::try_from(v).ok().filter(|&v| dfo_intent::world_pixel_ok(v));
            (self.read)(ok(px)?, ok(py)?).map(i64::from)
        })
    }
}

impl Land for LandClimate {
    fn climate_at(&self, px: i64, py: i64) -> Option<i64> {
        self.at(px, py)
    }
}

impl AirGround for LandClimate {
    fn climate_at(&self, px: i64, py: i64) -> Option<i64> {
        self.at(px, py)
    }
}

/// Scene point (x, z) as field metres, the scene's origin the corner of pixel `origin` (world.js worldCoords, then
/// fieldFromNative).
pub fn field_of(scene: [f64; 2], origin: (i32, i32)) -> [f64; 2] {
    let (cx, cz) = dfo_terrain::stream::map_pixel_to_world_coords(origin.0, origin.1);
    let r = dfo_terrain::stream::SCENE_MAP_RATIO;
    let (x, z) = field_from_native(scene[0] * r + cx, scene[1] * r + cz);
    [x, z]
}

/// The world's weather: the map, and the snow's lattice over it.
pub struct Weather {
    pub map: &'static WeatherMap<'static>,
    pub lattice: SnowpackLattice<'static>,
}

/// world.js SNOW_LATTICE_SPACING: the pack's points every so many map pixels (the snow cover's own spacing).
const LATTICE_SPACING: i64 = dfo_hosts::land::snow_cover::SPACING as i64;

impl Weather {
    /// The map over the land `read` (a world pixel's climate), and the lattice over the map and its air.
    pub fn new(read: impl Fn(i32, i32) -> Option<i32> + Clone + 'static) -> Weather {
        let land: &'static LandClimate = Box::leak(Box::new(LandClimate::new(read.clone())));
        let map: &'static WeatherMap<'static> = Box::leak(Box::new(WeatherMap::new(land, None)));
        let air: &'static Air = Box::leak(Box::new(Air::new(Some(Box::new(LandClimate::new(read))))));
        Weather { map, lattice: SnowpackLattice::new(map, air, LATTICE_SPACING) }
    }

    /// `hereAt`'s forecast at field point (x, z) and event minute `minute`: the next HERE_HOURS in HERE_STEP_MIN
    /// steps.
    // shortcut: the change is placed at its step, not bisected to the minute (changeAt over weatherSpan).
    pub fn forecast_at(&self, x: f64, z: f64, minute: f64) -> Option<Forecast> {
        let m = minute.floor();
        Some(self.map.forecast_at(x, z, m, HERE_HOURS, HERE_STEP_MIN, None, None, None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_land_reads_each_pixel_once_and_a_pixel_off_the_grid_none() {
        let reads = std::rc::Rc::new(std::cell::Cell::new(0));
        let r = reads.clone();
        let land = LandClimate::new(move |x, _| {
            r.set(r.get() + 1);
            Some(if x > 1000 { 230 } else { 231 })
        });
        // TAMRIEL-WIDE: a pixel past the Bay reads its own climate
        assert_eq!(Land::climate_at(&land, 1210, -40), Some(230));
        assert_eq!(Land::climate_at(&land, 1210, -40), Some(230));
        assert_eq!(AirGround::climate_at(&land, 207, 213), Some(231));
        assert_eq!(reads.get(), 2, "kept");
        assert_eq!(Land::climate_at(&land, 1 << 40, 0), None);
    }

    #[test]
    fn the_map_forecasts_the_next_hours_over_a_temperate_land() {
        let w = Weather::new(|_, _| Some(231));
        let [x, z] = field_of([10.0, 20.0], (1210, -40));
        let fc = w.forecast_at(x, z, 1.0e8).expect("a forecast");
        assert!(!fc.steps.is_empty(), "six hours in steps");
        let line = dfo_travel::ow_forecast::here_line(&fc, HERE_HOURS);
        assert!(!line.is_empty(), "the line reads");
    }
}
