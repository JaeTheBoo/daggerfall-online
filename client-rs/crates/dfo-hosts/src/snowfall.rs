//! Dynamic Snow's host picks (src/scenes/snowfallHost.js): whether the mod runs, whether snow may lie on a climate's
//! ground, what the frame tells the snowpack (snowing, the player shown), and the map pixels a box of the world
//! touches, across all of Tamriel. The snowpack itself (src/systems/snowfallRuntime.js) is `dfo_terrain::snow`: its
//! runtime, coverage masks, track field and the roads under the snow.
//!
//! shortcut: the snow surface pass (src/render/snowfallSurface.js: uploading and drawing the runtime's meshes and masks)
//! is not ported; port it in dfo-render over `dfo_terrain::snow::runtime::SnowfallRuntime`.

use crate::weather::{weather_flags, Weather};
use dfo_intent::WORLD_PIXEL_SPAN;

/// src/scenes/snowfallHost.js snowfallOn: the mod's switch (General.Enabled), and `?snowfall=off` the kill door.
pub fn snowfall_on(enabled: bool, door: Option<&str>) -> bool {
    enabled && door != Some("off")
}

/// src/scenes/snowfallHost.js tick: no snow lies on a desert's ground (climate type 0, which wears no winter set) nor on a
/// winter set a texture pack draws without snow (src/systems/dfmodTextures.js winterGroundSnowless).
pub fn snowless_ground(climate_type: i32, winter_ground_snowless: bool) -> bool {
    climate_type == 0 || winter_ground_snowless
}

/// What a frame tells the snowpack (src/scenes/snowfallHost.js tick's `frame`), the display half.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SnowFrame {
    /// The mod's switch and its door both on.
    pub enabled: bool,
    /// The player is handed to the snowpack: the switch on and not the travel view, which draws no snow.
    pub player_shown: bool,
    /// WeatherManager.IsSnowing.
    pub snowing: bool,
    /// No snow lies on this climate's ground.
    pub desert: bool,
}

pub fn snow_frame(enabled: bool, overworld: bool, weather: Weather, desert: bool) -> SnowFrame {
    SnowFrame { enabled, player_shown: enabled && !overworld, snowing: weather_flags(weather).snowing, desert }
}

/// The map pixels a box touches, rows north to south.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PixelBox {
    pub x0: i32,
    pub x1: i32,
    pub y0: i32,
    pub y1: i32,
}

/// src/formats/mapsFile.js worldCoordToMapPixel on world units (metres x 40).
fn map_pixel(world_x: i64, world_z: i64) -> (i64, i64) {
    (world_x.div_euclid(32768), 499 - world_z.div_euclid(32768))
}

/// src/scenes/snowfallHost.js snowPixelBox: the map pixels a global box in metres touches, clamped to the world's grid (not the
/// Bay's 1000 x 500, so snow lies deep and banks its roads past the Bay too).
pub fn snow_pixel_box(min_x: f64, min_z: f64, max_x: f64, max_z: f64) -> PixelBox {
    let edge = i64::from(WORLD_PIXEL_SPAN - 1);
    let on_grid = |v: i64| v.clamp(-edge, edge) as i32;
    let units = |m: f64| (m * 40.0).trunc() as i64;
    let a = map_pixel(units(min_x), units(min_z));
    let b = map_pixel(units(max_x), units(max_z));
    PixelBox {
        x0: on_grid(a.0.min(b.0)),
        x1: on_grid(a.0.max(b.0)),
        y0: on_grid(a.1.min(b.1)),
        y1: on_grid(a.1.max(b.1)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_switch_and_the_door() {
        assert!(snowfall_on(true, None));
        assert!(snowfall_on(true, Some("on")));
        assert!(!snowfall_on(true, Some("off")));
        assert!(!snowfall_on(false, None));
        assert!(snowless_ground(0, false));
        assert!(snowless_ground(1, true));
        assert!(!snowless_ground(1, false));
        let f = snow_frame(true, true, Weather::Snow, false);
        assert_eq!((f.player_shown, f.snowing), (false, true), "the travel view draws no snow");
        assert!(!snow_frame(true, false, Weather::Rain, false).snowing);
    }

    // Expected values from node: src/scenes/snowfallHost.js snowPixelBox on the JS.
    #[test]
    fn the_box_on_the_map_reaches_past_the_bay() {
        let b = |a, c, d, e| {
            let p = snow_pixel_box(a, c, d, e);
            [p.x0, p.x1, p.y0, p.y1]
        };
        assert_eq!(b(0.0, 0.0, 819.2, 819.2), [0, 1, 498, 499]);
        assert_eq!(b(-1000.0, -5000.0, 100.0, 200.0), [-2, 0, 499, 506], "west and south of the Bay");
        assert_eq!(b(-300000.0, -400000.0, 300000.0, 400000.0), [-367, 366, 11, 988]);
        assert_eq!(b(1e9, 1e9, 1e9 + 1.0, 1e9 + 1.0), [8191, 8191, -8191, -8191], "the grid's edge");
    }
}
