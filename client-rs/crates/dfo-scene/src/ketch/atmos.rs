//! `src/world/ketch/ketchAtmos.js` and `src/world/ketch/ketchShip.js`'s look numbers: the ketch's light by the hour. Night, day and
//! the two turns (dawn and dusk, each blended in over its own hours), below decks and in the cabin: the ambient and the
//! three-way ambient (sky, equator, ground), the sun's colour, share and direction, the night's key light, the fog,
//! the lamps' strength, the grade and the classic look's scales.
//!
//! The world clock (src/world/worldClock.js dayFraction, daylightScale) is the hosts' (dfo-hosts clock.rs): it comes in as a
//! `Clock`. The ship's location and block records (ketchShipLocation, ketchShipBlock) are the dungeon loader's, not
//! drawing, and are not here.

use crate::makers::js::PI;
use crate::makers::js::{cos, sin};

/// KT_AIR_FOG and KT_BELOW_FOG: density and colour (exponential fog).
pub const KT_AIR_FOG_DENSITY: f64 = 0.0016;
pub const KT_AIR_FOG_COLOR: [f64; 3] = [0.62, 0.7, 0.8];
pub const KT_BELOW_FOG_DENSITY: f64 = 0.012;
pub const KT_BELOW_FOG_COLOR: [f64; 3] = [0.16, 0.12, 0.08];
/// KT_LIGHT: the noon ambient, the sun's colour and its share.
pub const KT_LIGHT_NOON: [f64; 3] = [0.52, 0.54, 0.58];
pub const KT_LIGHT_SUN: [f64; 3] = [1.0, 0.95, 0.84];
pub const KT_LIGHT_SUN_SCALE: f64 = 0.8;

/// A grade: the eye's adaptation key and its most, bloom, vignette and contrast.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Grade {
    pub adapt_key: f64,
    pub adapt_max: f64,
    pub bloom: f64,
    pub vignette: f64,
    pub contrast: f64,
}
const fn grade(adapt_key: f64, adapt_max: f64, bloom: f64, vignette: f64, contrast: f64) -> Grade {
    Grade { adapt_key, adapt_max, bloom, vignette, contrast }
}
impl Grade {
    fn mix(a: Grade, b: Grade, k: f64) -> Grade {
        grade(
            mix(a.adapt_key, b.adapt_key, k),
            mix(a.adapt_max, b.adapt_max, k),
            mix(a.bloom, b.bloom, k),
            mix(a.vignette, b.vignette, k),
            mix(a.contrast, b.contrast, k),
        )
    }
}

/// A row of KT_HOURS (a field a row has not is zero).
#[derive(Clone, Copy, Debug)]
pub struct Hour {
    pub from: f64,
    pub to: f64,
    pub ambient: [f64; 3],
    pub sun: [f64; 3],
    pub key: [f64; 3],
    pub ground: [f64; 3],
    pub share: f64,
    pub fog: [f64; 3],
    pub density: f64,
    pub lamps: f64,
    pub grade: Grade,
    /// The classic look's light and lamps scales.
    pub classic: [f64; 2],
}
const Z3: [f64; 3] = [0.0; 3];
const ROW: Hour = Hour {
    from: 0.0,
    to: 0.0,
    ambient: Z3,
    sun: Z3,
    key: Z3,
    ground: Z3,
    share: 0.0,
    fog: Z3,
    density: 0.0,
    lamps: 0.0,
    grade: grade(0.0, 0.0, 0.0, 0.0, 0.0),
    classic: [0.0, 0.0],
};

/// KT_HOURS.
pub const DAWN: Hour = Hour {
    from: 5.0,
    to: 7.0,
    ambient: [0.36, 0.33, 0.36],
    sun: [1.0, 0.72, 0.5],
    share: 0.6,
    fog: [0.66, 0.52, 0.5],
    density: 0.002,
    lamps: 2.0,
    grade: grade(0.18, 1.6, 0.6, 0.24, 1.04),
    classic: [1.9, 1.9],
    ..ROW
};
pub const DAY: Hour = Hour {
    ambient: KT_LIGHT_NOON,
    sun: KT_LIGHT_SUN,
    share: KT_LIGHT_SUN_SCALE,
    fog: KT_AIR_FOG_COLOR,
    density: KT_AIR_FOG_DENSITY,
    lamps: 0.6,
    grade: grade(0.16, 1.5, 0.7, 0.26, 1.06),
    classic: [0.85, 1.0],
    ..ROW
};
pub const DUSK: Hour = Hour {
    from: 17.0,
    to: 19.5,
    ambient: [0.34, 0.28, 0.26],
    sun: [1.0, 0.62, 0.36],
    share: 0.7,
    fog: [0.62, 0.42, 0.36],
    density: 0.0022,
    lamps: 2.0,
    grade: grade(0.17, 1.7, 0.65, 0.26, 1.05),
    classic: [1.9, 1.9],
    ..ROW
};
pub const NIGHT: Hour = Hour {
    ambient: [0.25, 0.27, 0.34],
    key: [0.18, 0.2, 0.28],
    share: 0.0,
    fog: [0.05, 0.07, 0.12],
    density: 0.0016,
    lamps: 1.6,
    grade: grade(0.16, 2.0, 0.7, 0.3, 1.06),
    classic: [1.1, 1.1],
    ..ROW
};
pub const BELOW: Hour = Hour {
    ambient: [0.26, 0.21, 0.16],
    ground: [0.3, 0.21, 0.12],
    share: 0.0,
    fog: KT_BELOW_FOG_COLOR,
    density: KT_BELOW_FOG_DENSITY,
    lamps: 1.5,
    grade: grade(0.14, 1.5, 0.75, 0.34, 1.08),
    classic: [1.6, 1.6],
    ..ROW
};
/// The cabin's: its ambient scale, its lamps, grade and classic scales.
pub const CABIN_AMBIENT_K: f64 = 0.7;
pub const CABIN_LAMPS: f64 = 2.0;
pub const CABIN_GRADE: Grade = grade(0.15, 1.6, 0.7, 0.3, 1.06);
pub const CABIN_CLASSIC: [f64; 2] = [1.2, 3.8];

/// How much of noon's daylight is a whole day's.
pub const KT_DAY_FULL: f64 = 0.4;
/// KT_TRI: the equator's share of the ambient, the ground's bounce of the sun and key.
pub const KT_TRI_EQUATOR: f64 = 0.8;
pub const KT_TRI_BOUNCE: f64 = 0.35;
/// KT_SUN_LOW: the sun whole over `high` degrees, gold to `low`, red under it; its light rises over `rise`.
pub const SUN_HIGH: f64 = 12.0;
pub const SUN_LOW: f64 = 3.0;
pub const SUN_GOLD: [f64; 3] = [1.0, 0.72, 0.42];
pub const SUN_RED: [f64; 3] = [0.95, 0.5, 0.3];
pub const SUN_RISE: f64 = 6.0;

/// Where the light stands: on deck, below decks, or in the cabin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    Deck,
    Below,
    Cabin,
}

/// The world clock the light reads (src/world/worldClock.js): the day's fraction at a minute (0 at dawn, 1 at dusk) and the
/// daylight's scale.
pub trait Clock {
    fn day_fraction(&self, minute: f64) -> f64;
    fn daylight_scale(&self, minute: f64) -> f64;
}

fn smooth(k: f64) -> f64 {
    let x = k.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
/// Whole at either end (a + (b - a) * k misses b by a rounding).
fn mix(a: f64, b: f64, k: f64) -> f64 {
    a * (1.0 - k) + b * k
}
fn lerp3(a: [f64; 3], b: [f64; 3], k: f64) -> [f64; 3] {
    [mix(a[0], b[0], k), mix(a[1], b[1], k), mix(a[2], b[2], k)]
}

/// ketchSunColor: the sun's colour at elevation `elev` (degrees).
pub fn ketch_sun_color(elev: f64) -> [f64; 3] {
    let day = DAY.sun;
    if elev >= SUN_HIGH {
        return day;
    }
    let (a, b) = if elev >= SUN_LOW { (SUN_GOLD, day) } else { (SUN_RED, SUN_GOLD) };
    let k = if elev >= SUN_LOW {
        smooth((elev - SUN_LOW) / (SUN_HIGH - SUN_LOW))
    } else {
        smooth(f64::max(0.0, elev) / SUN_LOW)
    };
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k]
}

/// ketchSunAt: the direction toward the sun at `minute` and its elevation in degrees (0 out of the day).
pub fn ketch_sun_at(clock: &impl Clock, minute: f64) -> ([f64; 3], f64) {
    let t = clock.day_fraction(minute);
    let x = PI * t.clamp(0.0, 1.0);
    let elev = if (0.0..=1.0).contains(&t) { (f64::min(x, PI - x) * 180.0) / PI } else { 0.0 };
    ([cos(x), sin(x), 0.0], elev)
}

/// ketchHourWeights: the day's weight, the turn's weight and which turn (dawn before noon, dusk after).
pub fn ketch_hour_weights(clock: &impl Clock, minute: f64) -> (f64, f64, bool) {
    let noon = clock.daylight_scale(720.0);
    let h = (((minute / 60.0) % 24.0) + 24.0) % 24.0;
    let day = if noon > 0.0 { smooth(clock.daylight_scale(minute) / noon / KT_DAY_FULL) } else { 0.0 };
    let r = if h < 12.0 { DAWN } else { DUSK };
    let (mid, half) = ((r.from + r.to) / 2.0, (r.to - r.from) / 2.0);
    (day, f64::max(0.0, 1.0 - (h - mid).abs() / half), h < 12.0)
}

/// ketchLightRecord: the frame's light.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KetchLight {
    pub ambient: [f64; 3],
    pub tri_sky: [f64; 3],
    pub tri_equator: [f64; 3],
    pub tri_ground: [f64; 3],
    pub sun_color: [f64; 3],
    pub sun_scale: f64,
    pub sun_dir: [f64; 3],
    pub key_scale: f64,
    pub key_color: [f64; 3],
    pub fog_density: f64,
    pub fog_color: [f64; 3],
    pub lamps: f64,
    pub grade: Grade,
    pub classic: [f64; 2],
}

/// ketchHourLight: the light at `minute` in `zone`.
pub fn ketch_hour_light(clock: &impl Clock, minute: f64, zone: Zone) -> KetchLight {
    let (dir, elev) = ketch_sun_at(clock, minute);
    let mut out = KetchLight { sun_dir: dir, ..KetchLight::default() };
    if zone == Zone::Below {
        let b = BELOW;
        out.ambient = b.ambient;
        out.fog_color = b.fog;
        out.tri_ground = b.ground;
        out.fog_density = b.density;
        out.lamps = b.lamps;
        out.sun_dir = [0.0, 1.0, 0.0];
        out.grade = b.grade;
        out.classic = b.classic;
    } else {
        let (wd, ww, dawn) = ketch_hour_weights(clock, minute);
        let (t, n, d) = (if dawn { DAWN } else { DUSK }, NIGHT, DAY);
        out.ambient = lerp3(lerp3(n.ambient, d.ambient, wd), t.ambient, ww);
        out.fog_color = lerp3(lerp3(n.fog, d.fog, wd), t.fog, ww);
        out.fog_density = mix(mix(n.density, d.density, wd), t.density, ww);
        out.lamps = mix(mix(n.lamps, d.lamps, wd), t.lamps, ww);
        out.grade = Grade::mix(Grade::mix(n.grade, d.grade, wd), t.grade, ww);
        for i in 0..2 {
            out.classic[i] = mix(mix(n.classic[i], d.classic[i], wd), t.classic[i], ww);
        }
        out.sun_color = lerp3(ketch_sun_color(elev), t.sun, ww);
        let up = smooth(elev / SUN_RISE);
        let share = d.share * wd;
        out.sun_scale = mix(share, t.share * up, ww) * up;
        out.key_scale = (1.0 - up) * (1.0 - ww);
        for i in 0..3 {
            out.key_color[i] = n.key[i];
            out.tri_ground[i] = (out.sun_color[i] * out.sun_scale + n.key[i] * out.key_scale) * KT_TRI_BOUNCE;
        }
        if zone == Zone::Cabin {
            for a in out.ambient.iter_mut() {
                *a *= CABIN_AMBIENT_K;
            }
            out.lamps = CABIN_LAMPS;
            out.grade = CABIN_GRADE;
            out.classic = CABIN_CLASSIC;
        }
    }
    for i in 0..3 {
        out.tri_sky[i] = out.ambient[i];
        out.tri_equator[i] = out.ambient[i] * KT_TRI_EQUATOR;
    }
    out
}
