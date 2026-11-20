//! Port of src/render/dynamicSkiesBridge.js: the bridge from the Dynamic Skies mod's state to the port's readers, the
//! world's moonlight (DS1, [`dynamic_moon_state`]) and the volumetric clouds (DS2, [`clouds_under_mod`]).
// shortcut: enhancedSky.js skyState and moonlightTerm are not ported, so the clouds' state here is only the mod's
// overrides of the dome's (sun, moons, horizon) and the moon term's reader takes the moons as they are; port the
// rest with the enhanced dome.

use crate::dynamic_skies::DynamicSkies;

/// enhancedSky.js WEATHER_SKY's `grey`: how far a weather row greys the horizon toward the deck's shade.
pub fn weather_sky_grey(weather: &str) -> Option<f64> {
    Some(match weather {
        "sunny" => 0.0,
        "cloudy" => 0.25,
        "overcast" => 0.75,
        "fog" | "rain" | "ashfall" => 0.85,
        "snow" => 0.8,
        "thunder" => 0.95,
        "sandstorm" => 0.7,
        _ => return None,
    })
}

/// modHorizon: the colour the deck fades into, the mod's fog colour greyed by the row toward the deck's own shade
/// (`grey` 0, sunny, leaves it untouched).
pub fn mod_horizon(mod_color: [f64; 3], shade: Option<[f64; 3]>, grey: f64) -> [f64; 3] {
    let g = grey.clamp(0.0, 1.0);
    match shade {
        Some(s) if g != 0.0 => [0, 1, 2].map(|i| mod_color[i] + (s[i] - mod_color[i]) * g),
        _ => mod_color,
    }
}

/// One moon as moonlightTerm reads it: where it stands, how much it shows, its phase (-1 none) and colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoonView {
    pub dir: [f64; 3],
    pub vis: f64,
    pub phase: i32,
    pub color: [f64; 3],
}

/// dynamicMoonState's answer: night by the port's law, the rig's daylight and the two moons.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoonState {
    pub night: bool,
    pub daylight: f64,
    pub masser: MoonView,
    pub secunda: MoonView,
}

/// dynamicMoonState: the moons from the mod's own state. A moon shows while it is up and not in daylight (the
/// shader's `day`, the sun's height between _NightEndHeight and _NightStartHeight), dimmed by the eased cloud cover.
/// `sun_dir` the mod's last sun, `night` and `daylight` the world clock's (worldClock.js isNight, daylightScale).
pub fn dynamic_moon_state(
    dyn_sky: &DynamicSkies,
    sun_dir: Option<[f64; 3]>,
    night: bool,
    daylight: f64,
    cover: f64,
) -> MoonState {
    let mat = &dyn_sky.mat;
    let sun_y = sun_dir.map_or(0.0, |d| d[1]);
    let (start, end) = (mat.f("_NightStartHeight"), mat.f("_NightEndHeight"));
    let span = start - end;
    let day = if span == 0.0 {
        if sun_y >= start {
            1.0
        } else {
            0.0
        }
    } else {
        ((sun_y - end) / span).clamp(0.0, 1.0)
    };
    let cloud = 1.0 - cover * 0.35;
    let moon = |which: &str, phase: i32, color: &[f64]| {
        let dir = dyn_sky.moon_direction(which);
        MoonView {
            dir,
            vis: if dir[1] > 0.0 { (1.0 - day) * cloud } else { 0.0 },
            phase,
            color: [color[0], color[1], color[2]],
        }
    };
    let phases = dyn_sky.phases;
    MoonState {
        night,
        daylight,
        masser: moon("Moon", phases.map_or(-1, |p| p.0.phase), mat.v("_MoonColor")),
        secunda: moon("Secunda", phases.map_or(-1, |p| p.1.phase), mat.v("_SecundaColor")),
    }
}

/// cloudsStateUnderMod's overrides of the dome's state: the mod's sun, its moons where its orbits put them (the dome's
/// own where none), and the horizon the clouds fade into, the mod's clear colour (the dome's where none) greyed by
/// the row the sky wears (`grey`; the weather's own row where the caller has none).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CloudsUnderMod {
    pub sun_dir: [f64; 3],
    pub masser: Option<MoonView>,
    pub secunda: Option<MoonView>,
    pub horizon: [f64; 3],
}

pub fn clouds_under_mod(
    sun_dir: [f64; 3],
    moons: Option<&MoonState>,
    clear_color: Option<[f64; 3]>,
    base_horizon: [f64; 3],
    base_shade: Option<[f64; 3]>,
    grey: f64,
) -> CloudsUnderMod {
    CloudsUnderMod {
        sun_dir,
        masser: moons.map(|m| m.masser),
        secunda: moons.map(|m| m.secunda),
        horizon: mod_horizon(clear_color.unwrap_or(base_horizon), base_shade, grey),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_horizon_greys_as_the_js() {
        // node: modHorizon([0.9, 0.3, 0.1], [0.4, 0.4, 0.45], WEATHER_SKY.overcast)
        let h = mod_horizon([0.9, 0.3, 0.1], Some([0.4, 0.4, 0.45]), weather_sky_grey("overcast").unwrap());
        assert_eq!(h, [0.525, 0.375, 0.36249999999999993]);
        assert_eq!(mod_horizon([0.9, 0.3, 0.1], Some([0.4, 0.4, 0.45]), 0.0), [0.9, 0.3, 0.1]);
        assert_eq!(mod_horizon([0.9, 0.3, 0.1], None, 0.5), [0.9, 0.3, 0.1]);
        assert_eq!(weather_sky_grey("thunder"), Some(0.95));
    }
}
