//! The street's light by the clock (src/world/worldClock.js): SunlightManager's daylight curve, the sun's direction, the
//! exterior ambient, the key and indirect lights' scales, the city lights' hours and the sky frame. f64 throughout,
//! as the JS (a minute may carry a fraction); the hosts narrow to f32 where dfo-render takes the numbers.

pub const MINUTES_PER_HOUR: i64 = 60;
pub const MINUTES_PER_DAY: i64 = 1440;
pub const DAWN_HOUR: i64 = 6;
pub const DUSK_HOUR: i64 = 18;
pub const LIGHTS_ON_HOUR: i64 = 17;
pub const LIGHTS_OFF_HOUR: i64 = 8;

pub const SUN_RIG_INTENSITY: f64 = 0.6;
pub const SUN_RIG_COLOR: [f64; 3] = [0.8161765, 0.954361, 1.0];
pub const INDIRECT_LIGHT_COLOR: [f64; 3] = [0.7058824; 3];
pub const INDIRECT_LIGHT_INTENSITY: f64 = 1.0;
pub const INDIRECT_LIGHT_RANGE: f64 = 150.0;
pub const EXTERIOR_NOON_AMBIENT: [f64; 3] = [0.9; 3];
pub const EXTERIOR_NIGHT_AMBIENT: [f64; 3] = [0.25; 3];

/// SunlightRig's LightCurve keys: (time, value, in slope, out slope).
pub const LIGHT_CURVE: [[f64; 4]; 5] = [
    [0.0, 0.0, 0.0, 0.0],
    [0.08, 0.36, 2.8928573, 2.8928573],
    [0.5, 0.9, 0.0, 0.0],
    [0.92, 0.36, -2.8928576, -2.8928576],
    [1.0, 0.0, 0.0, 0.0],
];

/// Unity AnimationCurve.Evaluate: cubic Hermite between keys, clamped at the ends.
pub fn evaluate_curve(keys: &[[f64; 4]], t: f64) -> f64 {
    if t <= keys[0][0] {
        return keys[0][1];
    }
    let last = keys[keys.len() - 1];
    if t >= last[0] {
        return last[1];
    }
    let mut i = 0;
    while t > keys[i + 1][0] {
        i += 1;
    }
    let [t0, v0, _, out_slope] = keys[i];
    let [t1, v1, in_slope, _] = keys[i + 1];
    let dt = t1 - t0;
    let s = (t - t0) / dt;
    let (s2, s3) = (s * s, s * s * s);
    let h00 = 2.0 * s3 - 3.0 * s2 + 1.0;
    let h10 = s3 - 2.0 * s2 + s;
    let h01 = -2.0 * s3 + 3.0 * s2;
    let h11 = s3 - s2;
    h00 * v0 + h10 * dt * out_slope + h01 * v1 + h11 * dt * in_slope
}

/// The JS's `((m % D) + D) % D`: unlike rem_euclid, a minute a hair under 0 wraps to 0, not to D.
fn wrap(minute: f64) -> f64 {
    let d = MINUTES_PER_DAY as f64;
    ((minute % d) + d) % d
}

pub fn hour_of(minute: f64) -> i64 {
    (wrap(minute) / MINUTES_PER_HOUR as f64).floor() as i64
}

pub fn is_night(minute: f64) -> bool {
    let h = hour_of(minute);
    !(DAWN_HOUR..DUSK_HOUR).contains(&h)
}

/// The lanterns' hours, which the town glass shares (DaggerfallDateTime.IsCityLightsOn).
pub fn is_city_lights_on(minute: f64) -> bool {
    let h = hour_of(minute);
    !(LIGHTS_OFF_HOUR..LIGHTS_ON_HOUR).contains(&h)
}

/// SunlightManager's t: (minute - dawn) / day range, unclamped.
pub fn day_fraction(minute: f64) -> f64 {
    let dawn = (DAWN_HOUR * MINUTES_PER_HOUR) as f64;
    let range = (DUSK_HOUR * MINUTES_PER_HOUR) as f64 - dawn;
    (wrap(minute) - dawn) / range
}

/// The light curve at the clamped day fraction: 0 through the night.
pub fn daylight_scale(minute: f64) -> f64 {
    evaluate_curve(&LIGHT_CURVE, day_fraction(minute).clamp(0.0, 1.0))
}

/// The unit vector toward the sun.
pub fn sun_direction(minute: f64) -> [f64; 3] {
    let x = std::f64::consts::PI * day_fraction(minute).clamp(0.0, 1.0);
    [x.cos(), x.sin(), 0.0]
}

/// PlayerAmbientLight's exterior ambient: the night colour toward noon's by the curve times the weather's scale
/// squared (SunlightManager scales its own daylight before the ambient scales it again).
pub fn exterior_ambient(minute: f64, night_ambient_scale: f64, weather_scale: f64) -> [f64; 3] {
    let s = daylight_scale(minute) * weather_scale * weather_scale;
    std::array::from_fn(|i| {
        let night = EXTERIOR_NIGHT_AMBIENT[i] * night_ambient_scale;
        night + (EXTERIOR_NOON_AMBIENT[i] - night) * s
    })
}

/// The key light's scale: the rig's intensity times the curve, 0 at night.
pub fn sun_scale(minute: f64) -> f64 {
    if is_night(minute) {
        0.0
    } else {
        SUN_RIG_INTENSITY * daylight_scale(minute)
    }
}

/// The player-following indirect light's scale, off at night.
pub fn indirect_light_scale(minute: f64) -> f64 {
    if is_night(minute) {
        0.0
    } else {
        INDIRECT_LIGHT_INTENSITY * daylight_scale(minute)
    }
}

/// The day sky frame 0..63, or `None` for the night sky.
pub fn sky_frame_for_time(minute: f64) -> Option<i64> {
    if is_night(minute) {
        return None;
    }
    // Math.round: a half rounds up.
    Some(((day_fraction(minute) * 63.0 + 0.5).floor() as i64).clamp(0, 63))
}

/// The town glass's style: night with the lanterns, not with the sun.
pub fn window_style_for_time(minute: f64) -> WindowStyle {
    if is_city_lights_on(minute) {
        WindowStyle::Night
    } else {
        WindowStyle::Day
    }
}

/// viewOutLight: the street's ambient and key scale at a minute under the weather's sun and the cloud's.
pub fn view_out_light(minute: f64, night_scale: f64, weather_sun: f64, sun_factor: f64) -> ([f64; 3], f64) {
    let w = if weather_sun.is_finite() { weather_sun.max(0.0) } else { 1.0 };
    let c = if sun_factor.is_finite() { sun_factor.max(0.0) } else { 1.0 };
    (exterior_ambient(minute, night_scale, w), sun_scale(minute) * w * c)
}

/// MaterialReader's window styles (src/render/windowEmission.js).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowStyle {
    Day,
    Night,
    Fog,
    Custom,
    Disabled,
}

impl WindowStyle {
    /// The glass's emission: colour / 255 times intensity.
    pub fn emission(self) -> [f64; 3] {
        let (c, i): ([f64; 3], f64) = match self {
            WindowStyle::Day => ([89.0, 154.0, 178.0], 0.5),
            WindowStyle::Night => ([255.0, 182.0, 56.0], 0.8),
            WindowStyle::Fog => ([117.0, 117.0, 117.0], 0.5),
            WindowStyle::Custom => ([200.0, 0.0, 200.0], 1.0),
            WindowStyle::Disabled => ([0.0; 3], 0.0),
        };
        c.map(|v| v / 255.0 * i)
    }
}
