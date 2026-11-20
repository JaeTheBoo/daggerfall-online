//! src/world/superDungeon/sdLook.js: the Hour's look in one place: its palette ramps (sRGB, dark to light), its lights (linear rgb), the
//! escapement every hand ticks on, and the hand that runs a countdown to twelve.

use super::pixel_kit::Rgb;

/// SD_RAMP: every material's steps.
pub struct Ramps {
    pub void: [Rgb; 5],
    pub basalt: [Rgb; 5],
    pub cobble: [Rgb; 5],
    pub brass: [Rgb; 6],
    pub verdigris: [Rgb; 5],
    pub bronze: [Rgb; 5],
    pub silver: [Rgb; 5],
    pub pale: [Rgb; 5],
    pub earth: [Rgb; 5],
    pub bay_sky: [Rgb; 5],
}

pub const SD_RAMP: Ramps = Ramps {
    void: [[5, 4, 3], [12, 9, 6], [24, 17, 10], [51, 38, 18], [92, 60, 24]],
    basalt: [[14, 12, 12], [22, 20, 19], [34, 30, 28], [50, 45, 41], [70, 63, 56]],
    cobble: [[30, 27, 25], [52, 48, 44], [74, 68, 60], [98, 90, 78], [124, 114, 98]],
    brass: [[48, 30, 12], [88, 58, 22], [140, 98, 40], [196, 146, 64], [228, 184, 100], [246, 206, 120]],
    verdigris: [[22, 34, 28], [36, 56, 46], [58, 88, 70], [88, 124, 98], [120, 156, 128]],
    bronze: [[24, 17, 10], [40, 28, 16], [62, 44, 24], [86, 62, 34], [112, 84, 48]],
    silver: [[40, 42, 46], [64, 68, 74], [106, 112, 120], [160, 166, 176], [214, 220, 228]],
    pale: [[78, 75, 70], [100, 96, 90], [120, 116, 108], [150, 146, 138], [182, 178, 170]],
    earth: [[18, 12, 8], [32, 22, 14], [50, 36, 22], [70, 52, 32], [92, 70, 44]],
    bay_sky: [[14, 20, 44], [90, 60, 110], [210, 120, 60], [92, 140, 210], [150, 190, 235]],
};

/// SD_LIGHT: the five lights and the moment (linear rgb).
pub struct Lights {
    pub gold: [f64; 3],
    pub mantella: [f64; 3],
    pub ember: [f64; 3],
    pub moon: [f64; 3],
    pub red: [f64; 3],
    pub moment: [f64; 3],
}

pub const SD_LIGHT: Lights = Lights {
    gold: [1.0, 0.78, 0.4],
    mantella: [0.45, 1.0, 0.6],
    ember: [1.0, 96.0 / 255.0, 40.0 / 255.0],
    moon: [0.85, 0.9, 1.0],
    red: [1.0, 0.32, 0.26],
    moment: [1.0, 0.92, 0.62],
};

/// The escapement's ease, seconds.
pub const SD_TICK_EASE_S: f64 = 0.25;

/// src/world/superDungeon/sdLook.js sdTick: the machine's seconds at clock time `t`, eased over the first SD_TICK_EASE_S of each.
pub fn sd_tick(t: f64) -> f64 {
    let s = t.floor();
    let e = ((t - s) / SD_TICK_EASE_S).min(1.0);
    s + e * e * (3.0 - 2.0 * e)
}

/// src/world/superDungeon/sdLook.js handToTwelve: how far round a countdown's hand stands, 1 at the start, 0 at twelve.
pub fn hand_to_twelve(remaining: f64, total: f64) -> f64 {
    if total > 0.0 {
        (remaining / total).clamp(0.0, 1.0)
    } else {
        0.0
    }
}
