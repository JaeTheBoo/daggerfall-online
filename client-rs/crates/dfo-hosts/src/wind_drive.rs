//! The frame's wind in every consumer's units (src/systems/wind/windDrive.js): the sky row's vector read once a
//! frame and answered as the lab's slider, a rate in m/s, a unit heading, the gust and the frame's travel, so the
//! rain, the grass, the wisps, the wind loop and the flats' sway all take the same numbers. Also the gust wave's
//! phase carried across a floating-origin shift and how much a flat batch sways.

use dfo_mw::jsmath::{hypot, v8math::sin};
use std::f64::consts::PI;

/// The lab's metres a second per slider unit.
pub const LAB_WIND_RATE: f64 = 0.16;
/// The lab's slider top.
pub const WIND_SLIDER_MAX: f64 = 200.0;
/// The longest frame the travel integrates over, so a hitch never throws the field.
pub const WIND_STEP_DT_MAX: f64 = 0.05;
/// The gust wave's rate and wavenumber (the grass's and the flats' shaders share the wave).
pub const GUST_RATE: f64 = 1.7;
pub const GUST_K: f64 = 0.35;
/// src/world/flatDistance.js TALL_FLAT_HEIGHT: a flat this tall or more is a tree.
pub const TALL_FLAT_HEIGHT: f64 = 2.5;

/// src/render/labGrass.js labWindSlider: a sunny row lands at the lab's default of 70, storms at the top.
pub fn lab_wind_slider(w: [f64; 2]) -> f64 {
    (hypot(&[w[0], w[1]]) * 6500.0).min(200.0)
}

/// The fixed three-sine gust, for a sky with no envelope of its own.
pub fn legacy_gust(tsec: f64) -> f64 {
    0.72 + 0.20 * sin(tsec * 0.31) + 0.14 * sin(tsec * 0.83 + 1.7) + 0.10 * sin(tsec * 2.10 + 0.4)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindDrive {
    /// The deck is known; under the classic sky every unit is 0.
    pub on: bool,
    pub w: [f64; 2],
    pub dir: [f64; 2],
    pub slider: f64,
    pub strength01: f64,
    pub gust: f64,
    pub wind_v: [f64; 2],
    /// The travel this frame with the gust, metres.
    pub step: [f64; 2],
}

/// The wind with nothing in it, which a consumer whose switch is off winds down through.
pub const WIND_NONE: WindDrive = WindDrive {
    on: false,
    w: [0.0, 0.0],
    dir: [1.0, 0.0],
    slider: 0.0,
    strength01: 0.0,
    gust: 1.0,
    wind_v: [0.0, 0.0],
    step: [0.0, 0.0],
};

/// windDrive(sky, tsec, dt): `cloud_wind` is the sky's cloud-shadow wind (None with no deck, as the classic sky),
/// `gust_at` the sky's own envelope now if it has one.
pub fn wind_drive(cloud_wind: Option<[f64; 2]>, gust_at: Option<f64>, tsec: f64, dt: f64) -> WindDrive {
    let w = cloud_wind.unwrap_or([0.0, 0.0]);
    let mag = hypot(&[w[0], w[1]]);
    let dir = if mag > 1e-6 { [w[0] / mag, w[1] / mag] } else { [1.0, 0.0] };
    let slider = lab_wind_slider(w);
    let gust = gust_at.unwrap_or_else(|| legacy_gust(tsec));
    let rate = slider * LAB_WIND_RATE;
    let wind_v = [dir[0] * rate, dir[1] * rate];
    // Number(dt) || 0 turns NaN into 0.
    let ds = WIND_STEP_DT_MAX.min(if dt.is_nan() { 0.0 } else { dt.max(0.0) });
    WindDrive {
        on: cloud_wind.is_some(),
        w,
        dir,
        slider,
        strength01: (slider / WIND_SLIDER_MAX).min(1.0),
        gust,
        wind_v,
        step: [wind_v[0] * gust * ds, wind_v[1] * gust * ds],
    }
}

/// The gust wave's phase after a shift of the origin by `offset` under `wind_v`, kept in 0..2pi, so the wave
/// stands still under a crossing.
pub fn gust_phase_after_shift(phase: f64, offset: [f64; 3], wind_v: [f64; 2]) -> f64 {
    let l = hypot(&[wind_v[0], wind_v[1]]);
    let (dx, dz) = if l > 1e-4 { (wind_v[0] / l, wind_v[1] / l) } else { (1.0, 0.0) };
    let p = (phase + GUST_K * (offset[0] * dx + offset[2] * dz)) % (2.0 * PI);
    if p < 0.0 {
        p + 2.0 * PI
    } else {
        p
    }
}

/// The clock the wave is handed: the frame's seconds and the phase the crossings carried.
pub fn gust_clock(tsec: f64, phase: f64) -> f64 {
    tsec + phase / GUST_RATE
}

/// How much a flat batch leans: the climate's nature archives (more than one at a climate border) sway, a tree
/// whole and a bush six tenths; every other archive stands still.
pub fn flora_sway_of(archive: i32, nature_archives: &[i32], height: f64) -> f64 {
    if !nature_archives.contains(&archive) {
        return 0.0;
    }
    if height >= TALL_FLAT_HEIGHT {
        1.0
    } else {
        0.6
    }
}

/// The sway's switch: the enhanced skin, the player's `floraSway` pref, and not the page's `?sway=off`.
pub fn flora_sway_on(enhanced: bool, pref: bool, sway_off: bool) -> bool {
    enhanced && pref && !sway_off
}
