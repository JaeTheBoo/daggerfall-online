//! The intro film's timing, ported from `src/ui/intro/introCue.js`: the recording's landmarks (seconds in the decoded
//! score), the credits and narration fades, the title's flight out of the depth, the one camera (keyed shots, then
//! the ascent to the map), the morning's sun and air, and one frame's whole state. The continent's middle and span
//! come from `src/ui/intro/introTamriel.js` as [`Land`].

use std::f64::consts::PI;

pub const CLOUD_REVEAL_TIME: f64 = 11.712;
pub const CREST_TIME: f64 = 230016.0 / 12000.0;
pub const DISTRICTS_TIME: f64 = 320512.0 / 12000.0;
pub const ASCENT_TIME: f64 = 410880.0 / 12000.0;
pub const MAP_TIME: f64 = 546816.0 / 12000.0;
pub const TITLE_IMPACT_TIME: f64 = 592128.0 / 12000.0;
pub const TITLE_ENTER_TIME: f64 = TITLE_IMPACT_TIME - 0.78;
pub const TITLE_READY_TIME: f64 = TITLE_IMPACT_TIME + 1.35;
pub const MENU_FADE_SECONDS: f64 = 1.1;
pub const INTRO_HOLD_TIME: f64 = TITLE_IMPACT_TIME + 2.4;
pub const LANDSCAPE_HOLD_TIME: f64 = TITLE_ENTER_TIME - 0.85;
pub const TITLE_DEPTH: f64 = 5.5;
pub const TITLE_BLUR: f64 = 7.0;
pub const MAP_FOV: f64 = 1.04;
/// `CLOUD_DECK`, metres.
pub const CLOUD_DECK: [f64; 2] = [2600.0, 3700.0];

fn unit(x: f64) -> f64 {
    x.clamp(0.0, 1.0)
}
/// `introEase`: smootherstep over 0..1.
pub fn intro_ease(x: f64) -> f64 {
    let k = unit(x);
    k * k * k * (k * (k * 6.0 - 15.0) + 10.0)
}
fn between(t: f64, a: f64, b: f64) -> f64 {
    intro_ease((t - a) / (b - a))
}
fn lerp(a: f64, b: f64, k: f64) -> f64 {
    a + (b - a) * k
}
fn rad(d: f64) -> f64 {
    (d * PI) / 180.0
}
/// `MAP_PITCH`.
pub fn map_pitch() -> f64 {
    rad(-78.0)
}

/// One fade: up from `start` to `up`, down from `out` to `end`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fade {
    pub key: &'static str,
    /// The English words (the l10n key is `menu.intro.<key>`).
    pub text: &'static str,
    pub start: f64,
    pub up: f64,
    pub out: f64,
    pub end: f64,
}

impl Fade {
    /// `introCreditOpacity` / `introNarrationOpacity`.
    pub fn opacity(&self, time: f64) -> f64 {
        between(time, self.start, self.up) * (1.0 - between(time, self.out, self.end))
    }
}

/// `INTRO_CREDITS`.
pub const INTRO_CREDITS: [Fade; 2] = [
    Fade { key: "interkarma", text: "Built on the work of", start: 1.25, up: 2.25, out: 4.55, end: 5.3 },
    Fade { key: "nexus", text: "With the modding community of", start: 5.65, up: 6.6, out: 8.5, end: 9.3 },
];

/// `INTRO_NARRATION`.
pub const INTRO_NARRATION: [Fade; 5] = [
    Fade {
        key: "narration1",
        text: "Four hundred and five years since Tiber Septim forged the Empire, Tamriel endures.",
        start: 12.25,
        up: 12.95,
        out: 17.65,
        end: 18.4,
    },
    Fade {
        key: "narration2",
        text: "From the White-Gold Tower, the Emperor holds nine provinces as one.",
        start: 20.05,
        up: 20.75,
        out: 25.35,
        end: 26.1,
    },
    Fade {
        key: "narration3",
        text: "But in the west, a murdered king walks the streets of Daggerfall, and the Iliac Bay drifts toward war.",
        start: 27.05,
        up: 27.75,
        out: 33.05,
        end: 33.8,
    },
    Fade {
        key: "narration4",
        text: "Beneath its waters, a power that once broke kingdoms waits for a hand to wake it.",
        start: 35.0,
        up: 35.7,
        out: 40.1,
        end: 40.85,
    },
    Fade {
        key: "narration5",
        text: "Nine provinces. A thousand roads. The story of this age is yours to write.",
        start: 41.6,
        up: 42.3,
        out: 46.85,
        end: 47.6,
    },
];

/// The title's state at a time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Title {
    pub opacity: f64,
    pub y: f64,
    pub scale: f64,
    pub blur: f64,
    pub impact: f64,
}

/// `introTitleAt`: out of the depth at a constant speed (1/z), stopping dead on the beat.
pub fn intro_title_at(time: f64, reduced_motion: bool) -> Title {
    if reduced_motion {
        let opacity = if time < TITLE_IMPACT_TIME { 0.0 } else { 1.0 };
        return Title { opacity, y: 0.0, scale: 1.0, blur: 0.0, impact: 0.0 };
    }
    if time < TITLE_ENTER_TIME {
        return Title { opacity: 0.0, y: 0.0, scale: 1.0 / TITLE_DEPTH, blur: TITLE_BLUR, impact: 0.0 };
    }
    if time < TITLE_IMPACT_TIME {
        let k = unit((time - TITLE_ENTER_TIME) / (TITLE_IMPACT_TIME - TITLE_ENTER_TIME));
        let z = TITLE_DEPTH - (TITLE_DEPTH - 1.0) * k;
        return Title {
            opacity: between(k, 0.0, 0.16),
            y: 0.0,
            scale: 1.0 / z,
            blur: TITLE_BLUR * (z - 1.0) / (TITLE_DEPTH - 1.0),
            impact: 0.0,
        };
    }
    Title { opacity: 1.0, y: 0.0, scale: 1.0, blur: 0.0, impact: (-(time - TITLE_IMPACT_TIME) * 8.0).exp() }
}

type V3 = [f64; 3];

fn at(b: f64, r: f64, y: f64) -> V3 {
    [r * rad(b).sin(), y, -r * rad(b).cos()]
}

/// One keyed shot: time, eye, aim, horizontal field of view.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Key {
    pub t: f64,
    pub eye: V3,
    pub aim: V3,
    pub hfov: f64,
}

/// `INTRO_KEYS`.
pub fn intro_keys() -> [Key; 15] {
    let k = |t, eye, aim, hfov| Key { t, eye, aim, hfov };
    [
        k(0.0, [-3060.0, 34.0, -96.0], [0.0, 430.0, 0.0], 0.98),
        k(4.07, [-2862.0, 24.0, -92.0], [0.0, 520.0, 0.0], 0.98),
        k(8.0, [-2584.0, 17.0, -88.0], [0.0, 560.0, 0.0], 0.96),
        k(CLOUD_REVEAL_TIME, [-2330.0, 19.0, -86.0], [0.0, 600.0, 0.0], 0.95),
        k(12.6, [-2205.0, 36.0, -86.0], [0.0, 660.0, 0.0], 0.96),
        k(14.0, [-1985.0, 112.0, -84.0], [0.0, 760.0, 0.0], 0.98),
        k(16.6, [-1180.0, 420.0, -34.0], [0.0, 980.0, 0.0], 1.02),
        k(CREST_TIME, [-560.0, 1290.0, -170.0], [0.0, 1060.0, 0.0], 1.06),
        k(21.5, at(298.0, 800.0, 1240.0), [0.0, 960.0, 0.0], 1.1),
        k(24.0, at(342.0, 1000.0, 1330.0), [0.0, 620.0, 0.0], 1.12),
        k(DISTRICTS_TIME, at(40.0, 1120.0, 1330.0), [0.0, 300.0, 0.0], 1.12),
        k(29.1, at(64.0, 1180.0, 860.0), [1390.0, 30.0, 0.0], 1.1),
        k(31.3, at(82.0, 1270.0, 330.0), at(96.0, 1850.0, 20.0), 1.08),
        k(33.0, at(88.0, 1720.0, 190.0), at(80.0, 2600.0, 40.0), 1.08),
        k(ASCENT_TIME, at(85.0, 2060.0, 175.0), at(75.0, 2900.0, 60.0), 1.1),
    ]
}

/// A key's field as numbers (eye 3, aim 3, fov 1).
fn field(k: &Key, f: usize) -> Vec<f64> {
    match f {
        1 => k.eye.to_vec(),
        2 => k.aim.to_vec(),
        _ => vec![k.hfov],
    }
}

/// `keyed(time, field)`: non-uniform Catmull-Rom (Hermite with central tangents).
fn keyed(keys: &[Key], time: f64, f: usize) -> Vec<f64> {
    let mut i = 0;
    while i < keys.len() - 2 && time > keys[i + 1].t {
        i += 1;
    }
    let (t0, t1) = (keys[i].t, keys[i + 1].t);
    let h = t1 - t0;
    let s = unit((time - t0) / h);
    let tangent = |k: usize| -> Vec<f64> {
        let (a, b) = (k.saturating_sub(1), (k + 1).min(keys.len() - 1));
        let (pa, pb) = (field(&keys[a], f), field(&keys[b], f));
        let dt = keys[b].t - keys[a].t;
        pa.iter().zip(&pb).map(|(q, p)| (p - q) / dt).collect()
    };
    let h00 = 2.0 * s.powi(3) - 3.0 * s.powi(2) + 1.0;
    let h10 = s.powi(3) - 2.0 * s.powi(2) + s;
    let h01 = -2.0 * s.powi(3) + 3.0 * s.powi(2);
    let h11 = s.powi(3) - s.powi(2);
    let (p0, p1, m0, m1) = (field(&keys[i], f), field(&keys[i + 1], f), tangent(i), tangent(i + 1));
    (0..p0.len()).map(|j| h00 * p0[j] + h10 * h * m0[j] + h01 * p1[j] + h11 * h * m1[j]).collect()
}

/// The continent the last frame holds (`tamrielCentre()`, `tamrielSpan()` from src/ui/intro/introTamriel.js), metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Land {
    pub centre: [f64; 2],
    pub span: [f64; 2],
}

/// `mapDistance(aspect)`.
pub fn map_distance(land: Land, aspect: f64) -> f64 {
    let [w, h] = land.span;
    let half_v = (MAP_FOV / 2.0).tan() / aspect.max(0.45);
    0.93 * ((w * 0.56) / (MAP_FOV / 2.0).tan()).max((h * 0.62) / (half_v * 0.89))
}

fn forward(yaw: f64, pitch: f64) -> V3 {
    [yaw.sin() * pitch.cos(), pitch.sin(), -yaw.cos() * pitch.cos()]
}

fn dir_of(eye: V3, aim: V3) -> V3 {
    let d = [aim[0] - eye[0], aim[1] - eye[1], aim[2] - eye[2]];
    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    [d[0] / l, d[1] / l, d[2] / l]
}

/// The camera at a time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    pub eye: V3,
    pub aim: V3,
    /// The vertical field of view.
    pub fov: f64,
}

fn ascent(keys: &[Key], land: Land, time: f64, aspect: f64) -> (V3, V3, f64) {
    let (t0, t1) = (ASCENT_TIME, LANDSCAPE_HOLD_TIME);
    let u = unit((time - t0) / (t1 - t0));
    let dt = (time - t0).max(0.0);
    let (k, k1) = (keys[keys.len() - 1], keys[keys.len() - 2]);
    let eye0 = k.eye;
    let dir0 = dir_of(eye0, k.aim);
    let yaw0 = dir0[0].atan2(-dir0[2]);
    let pitch0 = dir0[1].asin();
    let d0 = eye0[1] / (-pitch0).sin();
    let d1 = map_distance(land, aspect);
    let ground0 = [eye0[0] + dir0[0] * d0, eye0[1] + dir0[1] * d0, eye0[2] + dir0[2] * d0];
    let v0: Vec<f64> = (0..3).map(|j| (eye0[j] - k1.eye[j]) / (k.t - k1.t)).collect();
    let tau = 1.5;
    let coast = tau * (1.0 - (-dt / tau).exp());
    let climb = intro_ease(u);
    let d = lerp(d0.ln(), d1.ln(), climb).exp();
    let yaw = lerp(yaw0, 0.0, intro_ease(u / 0.62));
    let pitch =
        lerp(pitch0, rad(-64.0), intro_ease(u / 0.5)) + (map_pitch() - rad(-64.0)) * intro_ease((u - 0.4) / 0.6);
    let [cx, cz] = land.centre;
    let to_city = intro_ease(u / 0.42);
    let to_land = intro_ease((climb - 0.55) / 0.42);
    let aim = [
        lerp(lerp(ground0[0], 0.0, to_city), cx, to_land) + v0[0] * coast,
        0.0,
        lerp(lerp(ground0[2], 0.0, to_city), cz, to_land) + v0[2] * coast,
    ];
    let f = forward(yaw, pitch);
    let eye = [aim[0] - f[0] * d, aim[1] - f[1] * d, aim[2] - f[2] * d];
    (eye, aim, lerp(k.hfov, MAP_FOV, intro_ease(u)))
}

/// `introCameraAt(time, aspect, reducedMotion)`.
pub fn intro_camera_at(land: Land, time: f64, aspect: f64, reduced_motion: bool) -> Camera {
    let keys = intro_keys();
    let tt = if reduced_motion { LANDSCAPE_HOLD_TIME } else { time.clamp(0.0, LANDSCAPE_HOLD_TIME) };
    let (eye, aim, hfov) = if tt < ASCENT_TIME {
        let (e, a) = (keyed(&keys, tt, 1), keyed(&keys, tt, 2));
        ([e[0], e[1], e[2]], [a[0], a[1], a[2]], keyed(&keys, tt, 3)[0])
    } else {
        ascent(&keys, land, tt, aspect)
    };
    let fov = 2.0 * ((hfov / 2.0).tan() / aspect.max(0.45)).atan();
    Camera { eye, aim, fov }
}

/// `introSunAt`: (elevation, bearing) in radians.
pub fn intro_sun_at(time: f64) -> (f64, f64) {
    let tt = time.clamp(0.0, LANDSCAPE_HOLD_TIME);
    let rise = unit((tt - CLOUD_REVEAL_TIME) / (ASCENT_TIME - CLOUD_REVEAL_TIME));
    let elevation = rad(-7.0
        + 7.4 * unit(tt / CLOUD_REVEAL_TIME).powf(1.6)
        + 9.5 * (1.0 - (1.0 - rise).powi(2))
        + lerp(0.0, 14.0, intro_ease((tt - ASCENT_TIME) / (LANDSCAPE_HOLD_TIME - ASCENT_TIME))));
    (elevation, rad(lerp(84.0, 96.0, tt / LANDSCAPE_HOLD_TIME)))
}

fn smooth_range(a: f64, b: f64, v: f64) -> f64 {
    let k = unit((v - a) / (b - a));
    k * k * (3.0 - 2.0 * k)
}
fn mix3(a: V3, b: V3, k: f64) -> V3 {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k]
}

/// `introAtmosphereAt`: the air over the film, linear light.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Atmosphere {
    pub sun: V3,
    pub sun_col: V3,
    pub sky_amb: V3,
    pub ground_amb: V3,
    pub night: f64,
    pub mist: f64,
    pub fog_a: f64,
    pub fog_h: f64,
    pub cirrus: f64,
    pub deck: f64,
    pub clouds: f64,
    pub borders: f64,
    pub marker: f64,
    pub warm: f64,
    pub flare: f64,
}

pub fn intro_atmosphere_at(time: f64) -> Atmosphere {
    let tt = time.clamp(0.0, LANDSCAPE_HOLD_TIME);
    let (elevation, bearing) = intro_sun_at(tt);
    let e = elevation.sin();
    let sun = [bearing.sin() * elevation.cos(), e, -bearing.cos() * elevation.cos()];
    let tint = mix3([1.0, 0.36, 0.13], [1.0, 0.82, 0.63], smooth_range(0.0, 0.34, e));
    let lit = 2.35 * smooth_range(-0.03, 0.12, e);
    let day = smooth_range(-0.16, 0.3, e);
    Atmosphere {
        sun,
        sun_col: [tint[0] * lit, tint[1] * lit, tint[2] * lit],
        sky_amb: mix3([0.01, 0.014, 0.032], [0.19, 0.25, 0.35], day),
        ground_amb: mix3([0.004, 0.004, 0.006], [0.08, 0.07, 0.05], day),
        night: 1.0 - between(tt, 9.5, 22.0),
        mist: 0.1 + 0.9 * (1.0 - between(tt, 11.9, 17.5)),
        fog_a: lerp(1.0 / 14000.0, 1.0 / 32000.0, day),
        fog_h: 1700.0,
        cirrus: 0.8,
        deck: 0.55,
        clouds: 0.6 - 0.42 * between(tt, MAP_TIME - 3.5, MAP_TIME + 1.0),
        borders: between(tt, MAP_TIME - 0.6, MAP_TIME + 1.4),
        marker: between(tt, MAP_TIME, MAP_TIME + 1.2),
        warm: 0.8 * between(tt, MAP_TIME - 1.5, MAP_TIME + 2.0),
        flare: (-((tt - CREST_TIME) / 0.45).powi(2)).exp(),
    }
}

/// `introFrameAt`: one frame's whole state (the credits' and narration's opacities in table order).
#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    pub time: f64,
    pub landscape_time: f64,
    pub opening: f64,
    pub cloud: f64,
    pub shade: f64,
    pub labels: f64,
    pub borders: f64,
    pub title: Title,
    pub credits: [f64; 2],
    pub narration: [f64; 5],
    pub ready: bool,
    pub prompt: f64,
}

pub fn intro_frame_at(land: Land, time: f64, reduced_motion: bool) -> Frame {
    let tt = time.max(0.0);
    let held = if reduced_motion { LANDSCAPE_HOLD_TIME } else { tt.min(LANDSCAPE_HOLD_TIME) };
    let eye_y = intro_camera_at(land, held, 16.0 / 9.0, reduced_motion).eye[1];
    let in_deck = between(eye_y, CLOUD_DECK[0] - 500.0, CLOUD_DECK[0] + 300.0)
        * (1.0 - between(eye_y, CLOUD_DECK[1] - 300.0, CLOUD_DECK[1] + 900.0));
    let white_out = between(tt, 10.25, 11.35) * (1.0 - between(tt, CLOUD_REVEAL_TIME, 12.35));
    Frame {
        time: tt,
        landscape_time: held,
        opening: between(tt, 0.0, 1.5),
        cloud: white_out.max(if reduced_motion { 0.0 } else { in_deck * 0.55 }),
        shade: 0.1 + 0.52 * between(tt, LANDSCAPE_HOLD_TIME, TITLE_IMPACT_TIME + 0.25),
        labels: if reduced_motion { 1.0 } else { between(tt, MAP_TIME, MAP_TIME + 1.6) },
        borders: if reduced_motion { 1.0 } else { between(tt, MAP_TIME - 0.6, MAP_TIME + 1.4) },
        title: intro_title_at(tt, reduced_motion),
        credits: INTRO_CREDITS.map(|c| c.opacity(tt)),
        narration: INTRO_NARRATION.map(|c| c.opacity(tt)),
        ready: tt >= TITLE_READY_TIME,
        prompt: between(tt, TITLE_READY_TIME, TITLE_READY_TIME + 0.65),
    }
}
