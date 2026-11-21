//! Windfall's look on the enhanced lane (src/scenes/windfallHost.js, src/render/windfallSway.js, the pure picks of
//! src/systems/windfallEffects.js): the eight numbers the flats lean by, the land's anchor that keeps every flat's sway
//! phase across a floating-origin shift, and which leaves blow. The wind itself (strength, gusts, heading) is
//! [`windfall_model`](crate::windfall_model)'s (src/systems/windfall.js); the host hands its frame in as [`WindFrame`].
//!
//! shortcut: the particle emitters and the wind audio (src/systems/windfallEffects.js) are not ported; port them with
//! the particle pass that draws the leaves.

use crate::weather::Weather;

/// src/render/windfallSway.js WINDFALL_ANCHOR_PERIOD: 4096 of the mod's 12 m cells. Every hash repeats over it, so a wrap of
/// the anchor moves no flat.
pub const WINDFALL_ANCHOR_PERIOD: f64 = 49152.0;
/// src/render/windfallSway.js WINDFALL_SCALE_MAX: the most of the mod's per-flat multiplier (0.8 + 0.4 x h2).
pub const WINDFALL_SCALE_MAX: f64 = 1.2;
/// src/render/windfallSway.js WINDFALL_TURNS: the flat's own two hashes' wavenumbers, whole turns over the period (x, z).
pub const WINDFALL_TURNS_OWN: [[f64; 2]; 2] = [[10248.0, 16976.0], [-21357.0, 7588.0]];
pub const WINDFALL_TURNS_SHIVER: [[f64; 2]; 2] = [[18853.0, -8840.0], [6493.0, 24016.0]];

/// The model's frame as windfallUniforms reads it (src/systems/windfall.js tick's answer).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindFrame {
    /// The mod's law stands (its switch on) and the player is outdoors.
    pub on: bool,
    pub outside: bool,
    /// The profile's strength S.
    pub strength: f64,
    pub sway_amplitude: f64,
    pub shiver_amplitude: f64,
    pub sway_phase: f64,
    pub shiver_phase: f64,
    /// The wind's heading on XZ (any length).
    pub direction: [f64; 2],
}

/// src/render/windfallSway.js windfallUniforms: [sway x min(S,2), shiver x sat(S) x min(S,2), sway phase, shiver phase,
/// heading x, heading z, anchor x, anchor z]. No law (off, indoors) is all zero.
pub fn windfall_uniforms(wf: Option<&WindFrame>, anchor: [f64; 2]) -> [f32; 8] {
    let Some(wf) = wf.filter(|w| w.on && w.outside) else {
        return [0.0; 8];
    };
    let s = wf.strength.max(0.0);
    let (cap, sat) = (s.min(2.0), s.min(1.0));
    let [dx, dz] = wf.direction;
    let l = dx.hypot(dz);
    let l = if l == 0.0 { 1.0 } else { l };
    [
        wf.sway_amplitude * cap,
        wf.shiver_amplitude * sat * cap,
        wf.sway_phase,
        wf.shiver_phase,
        dx / l,
        dz / l,
        anchor[0],
        anchor[1],
    ]
    .map(|v| v as f32)
}

/// src/render/windfallSway.js windfallLawOn: the heading is set.
pub fn windfall_law_on(u: &[f32; 8]) -> bool {
    u[4] != 0.0 || u[5] != 0.0
}

/// src/render/windfallSway.js windfallLeanMax: the most the law leans a flat of height `h` at its crown, world units.
pub fn windfall_lean_max(u: &[f32; 8], share: f64, h: f64) -> f64 {
    (f64::from(u[0]).abs() + f64::from(u[1]).abs()) * WINDFALL_SCALE_MAX * share * h
}

/// src/render/windfallSway.js windfallAnchorAfterShift: a scene point's land place is the point plus the anchor, so a shift of
/// the floating origin by `offset` moves the anchor back, kept in 0..WINDFALL_ANCHOR_PERIOD.
pub fn windfall_anchor_after_shift(anchor: [f64; 2], offset: [f64; 3]) -> [f64; 2] {
    let wrap = |v: f64| {
        let r = v % WINDFALL_ANCHOR_PERIOD;
        if r < 0.0 {
            r + WINDFALL_ANCHOR_PERIOD
        } else {
            r
        }
    };
    [wrap(anchor[0] - offset[0]), wrap(anchor[1] - offset[2])]
}

/// src/systems/windfallEffects.js leafAvailability: the canopy a climate (MapsFile index 223..232) has to lose.
pub fn leaf_availability(climate: i32) -> f64 {
    match climate - 223 {
        0 | 9 => 0.9,
        3 => 0.2,
        4 | 8 => 1.0,
        5 => 0.75,
        6 => 0.85,
        7 => 0.8,
        _ => 0.0,
    }
}

/// src/systems/windfallEffects.js leafSeasonMultiplier, by DFU's season (Fall 0, Spring 1, Summer 2, Winter 3).
pub fn leaf_season_multiplier(season: i32) -> f64 {
    match season {
        0 => 1.0,
        1 => 0.6,
        2 => 0.75,
        3 => 0.35,
        _ => 0.0,
    }
}

/// src/systems/windfallEffects.js gustParticleResponse: a smoothstep of the gust past 0.3.
pub fn gust_particle_response(gust: f64) -> f64 {
    let t = ((gust - 0.3) / 0.7).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The leaf material's sheet (src/systems/windfallEffects.js SetSeasonalLeafTexture).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeafSheet {
    /// spring_summer_leaves.png
    SpringSummer,
    /// The fall sheet, worn in the fall and the winter.
    Fall,
}

pub fn leaf_sheet(season: i32) -> LeafSheet {
    if season == 1 || season == 2 {
        LeafSheet::SpringSummer
    } else {
        LeafSheet::Fall
    }
}

/// src/systems/windfallEffects.js WINTER_NATURE: a canopy under snow, which loses no leaves.
pub const WINTER_NATURE: [i32; 4] = [505, 507, 509, 511];

/// src/systems/windfallEffects.js update: leaves blow when the switch is on, it is not snowing, and the climate's nature set
/// (dfo_scene::climate::nature_archive for the season) is not a winter one.
pub fn leaves_on(leaves_enabled: bool, weather: Weather, nature_archive: i32) -> bool {
    leaves_enabled && weather != Weather::Snow && !WINTER_NATURE.contains(&nature_archive)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Expected values from node: src/render/windfallSway.js and src/systems/windfallEffects.js on the JS.
    #[test]
    fn the_eight_numbers() {
        let wf = WindFrame {
            on: true,
            outside: true,
            strength: 1.5,
            sway_amplitude: 0.2,
            shiver_amplitude: 0.05,
            sway_phase: 1.25,
            shiver_phase: 3.5,
            direction: [3.0, 4.0],
        };
        let u = windfall_uniforms(Some(&wf), [100.5, -20.0]);
        assert_eq!(u, [0.3, 0.075, 1.25, 3.5, 0.6, 0.8, 100.5, -20.0]);
        assert!(windfall_law_on(&u));
        assert_eq!(windfall_uniforms(Some(&WindFrame { outside: false, ..wf }), [1.0, 1.0]), [0.0; 8]);
        assert_eq!(windfall_uniforms(None, [1.0, 1.0]), [0.0; 8]);
        assert!((windfall_lean_max(&u, 1.0, 2.0) - (0.375 * 1.2 * 2.0)).abs() < 1e-6);
    }

    #[test]
    fn the_anchor_wraps_back_against_the_shift() {
        assert_eq!(windfall_anchor_after_shift([10.0, 20.0], [-50000.5, 3.0, 49200.0]), [858.5, 49124.0]);
        assert_eq!(windfall_anchor_after_shift([0.0, 0.0], [100.0, 0.0, -100.0]), [49052.0, 100.0]);
    }

    #[test]
    fn the_leaves_by_climate_season_and_gust() {
        let canopy: Vec<f64> = (222..=233).map(leaf_availability).collect();
        assert_eq!(canopy, [0.0, 0.9, 0.0, 0.0, 0.2, 1.0, 0.75, 0.85, 0.8, 1.0, 0.9, 0.0]);
        assert_eq!((0..5).map(leaf_season_multiplier).collect::<Vec<_>>(), [1.0, 0.6, 0.75, 0.35, 0.0]);
        assert_eq!(gust_particle_response(0.3), 0.0);
        assert!((gust_particle_response(0.5) - 0.1982507288629738).abs() < 1e-12);
        assert!((gust_particle_response(0.65) - 0.5).abs() < 1e-12);
        assert_eq!(gust_particle_response(1.2), 1.0);
        assert_eq!((leaf_sheet(2), leaf_sheet(3)), (LeafSheet::SpringSummer, LeafSheet::Fall));
        assert!(leaves_on(true, Weather::Sunny, 504));
        assert!(!leaves_on(true, Weather::Sunny, 505), "a winter set");
        assert!(!leaves_on(true, Weather::Snow, 504));
    }
}
