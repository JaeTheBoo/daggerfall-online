//! Heat Haze 1.0.1 (src/systems/heatHaze.js): HeatHazeEligibility and HeatHazeMod's state, the ring's place and
//! scale, the strength's ease and the noise the view is bent by. The host hands it the frame; the haze pass draws what
//! it answers. The enhanced lane's look only.

use dfo_render::sky::NetRandom;

/// Climates (MapsFile climate indices): Desert, Desert2, and Subtropical behind AllowSubtropical.
pub const HAZE_DESERT: i32 = 224;
pub const HAZE_DESERT2: i32 = 225;
pub const HAZE_SUBTROPICAL: i32 = 229;
pub const NOISE_SIZE: usize = 64;
pub const NOISE_LATTICE: usize = 8;
pub const NOISE_SEED: i32 = 1212701233;
pub const CYLINDER_SEGMENTS: u32 = 128;
pub const CYLINDER_HALF_HEIGHT: f64 = 70.0;
pub const LAYER_HEIGHT_OFFSET: f64 = 1.5;
pub const FADE_SECONDS: f64 = 0.8;
pub const TRANSITION_MINUTES: f64 = 30.0;
pub const DAWN_MINUTE: f64 = 360.0;
pub const DUSK_MINUTE: f64 = 1080.0;

/// The weather as the haze reads it: DFU's Sunny 1, Cloudy 0.5, every other 0.
pub fn weather_strength(weather: &str) -> f64 {
    match weather {
        "sunny" => 1.0,
        "cloudy" => 0.5,
        _ => 0.0,
    }
}

/// HeatHazeEligibility.MeetsRules.
pub fn meets_rules(exterior: bool, climate: i32, is_day: bool, weather: &str, allow_subtropical: bool) -> bool {
    let desert =
        climate == HAZE_DESERT || climate == HAZE_DESERT2 || (allow_subtropical && climate == HAZE_SUBTROPICAL);
    exterior && desert && is_day && weather_strength(weather) > 0.0
}

fn smooth_step01(v: f64) -> f64 {
    let t = v.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// HeatHazeEligibility.GetDaylightStrength over the minute of the day.
pub fn daylight_strength(m: f64) -> f64 {
    if m <= DAWN_MINUTE || m >= DUSK_MINUTE {
        return 0.0;
    }
    let rise = smooth_step01((m - DAWN_MINUTE) / TRANSITION_MINUTES);
    let fall = smooth_step01((DUSK_MINUTE - m) / TRANSITION_MINUTES);
    if rise < fall {
        rise
    } else {
        fall
    }
}

/// DaggerfallDateTime.IsDay: 6 <= hour < 18.
pub fn is_day_minute(m: f64) -> bool {
    let h = (m / 60.0).floor();
    (6.0..18.0).contains(&h)
}

/// HeatHazeMod.CreateNoiseTexture: a 64 x 64 value noise over an 8 x 8 lattice in R and G, the lattice from
/// System.Random(1212701233), single precision as the C# runs it. RGBA bytes, row 0 first.
pub fn haze_noise() -> Vec<u8> {
    let (n, l) = (NOISE_SIZE, NOISE_LATTICE);
    let mut random = NetRandom::new(NOISE_SEED);
    let (mut a, mut b) = (vec![0f32; n], vec![0f32; n]);
    for i in 0..n {
        a[i] = random.next_double() as f32;
        b[i] = random.next_double() as f32;
    }
    let smooth = |v: f32| (v * v) * (3.0 - 2.0 * v);
    let lerp = |x: f32, y: f32, t: f32| x + (y - x) * t.clamp(0.0, 1.0);
    let lattice = |vals: &[f32], x0: usize, x1: usize, y0: usize, y1: usize, fx: f32, fy: f32| {
        lerp(lerp(vals[y0 * l + x0], vals[y0 * l + x1], fx), lerp(vals[y1 * l + x0], vals[y1 * l + x1], fx), fy)
    };
    let mut out = vec![0u8; n * n * 4];
    for j in 0..n {
        let num = (j * l) as f32 / n as f32;
        let y0 = num.floor() as usize % l;
        let y1 = (y0 + 1) % l;
        let fy = smooth(num - num.floor());
        for k in 0..n {
            let n3 = (k * l) as f32 / n as f32;
            let x0 = n3.floor() as usize % l;
            let x1 = (x0 + 1) % l;
            let fx = smooth(n3 - n3.floor());
            let o = (j * n + k) * 4;
            out[o] = ((lattice(&a, x0, x1, y0, y1, fx, fy) * 255.0) as f64).round_ties_even() as u8;
            out[o + 1] = ((lattice(&b, x0, x1, y0, y1, fx, fy) * 255.0) as f64).round_ties_even() as u8;
            out[o + 3] = 255;
        }
    }
    out
}

/// HeatHazeMod.LoadSettings, clamped as it clamps them. `Default` is the mod's shipped values.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HazeSettings {
    pub enabled: bool,
    pub allow_subtropical: bool,
    pub intensity: f64,
    pub distance: f64,
    pub ring_height: f64,
    pub noise_scale: f64,
    pub animation_speed: f64,
}

impl Default for HazeSettings {
    fn default() -> Self {
        HazeSettings::clamped(true, false, 1.5, 400.4, 1006.0, 4.5, 4.0)
    }
}

impl HazeSettings {
    /// The mod's keys, clamped (the JS reads each through Number(), so NaN stays NaN).
    pub fn clamped(
        enabled: bool,
        allow_subtropical: bool,
        intensity: f64,
        distance: f64,
        ring_height: f64,
        noise_scale: f64,
        animation_speed: f64,
    ) -> Self {
        let c = |v: f64, lo: f64, hi: f64| if v.is_nan() { v } else { v.clamp(lo, hi) };
        HazeSettings {
            enabled,
            allow_subtropical,
            intensity: c(intensity, 0.0, 3.0),
            distance: c(distance, 50.0, 3000.0),
            ring_height: c(ring_height, 50.0, 1500.0),
            noise_scale: c(noise_scale, 0.25, 6.0),
            animation_speed: c(animation_speed, 0.0, 4.0),
        }
    }
}

/// The settings a frame reads with the switch off (or `?haze=off`): the strength falls to 0 at once.
pub const HAZE_OFF: HazeSettings = HazeSettings {
    enabled: false,
    allow_subtropical: false,
    intensity: 0.0,
    distance: 400.4,
    ring_height: 1006.0,
    noise_scale: 4.5,
    animation_speed: 4.0,
};

/// What the host hands a frame.
#[derive(Clone, Copy, Debug)]
pub struct HazeFrame<'a> {
    /// Unscaled seconds (the strength's ease).
    pub dt: f64,
    /// The frame's game seconds (the shimmer's clock; none while paused).
    pub time: f64,
    pub exterior: bool,
    pub climate: i32,
    pub weather: &'a str,
    pub minute_of_day: f64,
    /// The player's capsule foot, scene space.
    pub foot: [f64; 3],
    pub grounded: bool,
    pub settings: HazeSettings,
}

/// The ring to draw and the strength to draw it at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HazeLook {
    pub visible: bool,
    pub intensity: f64,
    pub center: [f64; 3],
    pub radius: f64,
    pub half_height: f64,
    pub noise_scale: f64,
    pub animation_speed: f64,
    pub seconds: f64,
}

/// src/systems/heatHaze.js createHeatHaze: HeatHazeMod's per-frame state.
#[derive(Clone, Debug, Default)]
pub struct HeatHaze {
    current: f64,
    layer_y: f64,
    layer_known: bool,
    seconds: f64,
}

impl HeatHaze {
    pub fn tick(&mut self, f: &HazeFrame) -> HazeLook {
        self.seconds += f.time.max(0.0);
        if f.grounded || !self.layer_known {
            self.layer_y = f.foot[1] + LAYER_HEIGHT_OFFSET;
            self.layer_known = true;
        }
        let s = f.settings;
        let eligible =
            meets_rules(f.exterior, f.climate, is_day_minute(f.minute_of_day), f.weather, s.allow_subtropical);
        let strength = if eligible { daylight_strength(f.minute_of_day) * weather_strength(f.weather) } else { 0.0 };
        if !s.enabled || !eligible {
            self.current = 0.0;
        } else {
            let target = s.intensity * strength;
            let k = 1.0 - (-f.dt.max(0.0) / FADE_SECONDS).exp();
            self.current += (target - self.current) * k;
            if (self.current - target).abs() < 0.0001 {
                self.current = target;
            }
        }
        HazeLook {
            visible: self.current > 0.0001,
            intensity: self.current,
            center: [f.foot[0], self.layer_y, f.foot[2]],
            radius: s.distance,
            half_height: s.ring_height / 2.0,
            noise_scale: s.noise_scale,
            animation_speed: s.animation_speed,
            seconds: self.seconds,
        }
    }

    /// The floating origin moved the scene: the layer held while airborne keeps its height over the land.
    pub fn offset_origin(&mut self, offset: [f64; 3]) {
        self.layer_y += offset[1];
    }

    /// A frame the host does not tick (inside, underground): the strength is 0 at once.
    pub fn suppress(&mut self) {
        self.current = 0.0;
    }

    /// A new world: the layer is read afresh and the strength starts from nothing.
    pub fn reset(&mut self) {
        self.current = 0.0;
        self.layer_known = false;
    }
}
