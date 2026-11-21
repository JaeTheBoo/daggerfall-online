//! The New Era's show heard and felt round the traveller (src/scenes/newEraHost.js): the made sounds' keys, the deep
//! voice's pick, and each frame's cues (rumbles, neighs, whistles, booms, cracks, tears, the voice and the camera's
//! kicks) as they come due. The show's shapes and times are dfo-scene::events::newera's; the sounds' samples are
//! dfo-audio's. Nothing here decides anything.

use dfo_scene::events::newera::{
    at, new_era_shake, Drop, Shard, NEWERA_NEIGHS, NEWERA_PHASES, NEWERA_SCREEN_CRACK_AT, NEWERA_VOICE,
};

/// The made sounds' keys in the audio engine (registerSamples).
pub const NEWERA_SOUND_KEYS: [(&str, &str); 7] = [
    ("rumble", "newera:rumble"),
    ("boom", "newera:boom"),
    ("engine", "newera:engine"),
    ("whistle", "newera:whistle"),
    ("crack", "newera:crack"),
    ("tear", "newera:tear"),
    ("drone", "newera:drone"),
];
/// The engines' bed's name (setBed3d).
pub const NEWERA_ENGINE_BED: &str = "newera:engines";
/// How far out along its way a sky sound is placed (m).
pub const NEWERA_EAR_M: f64 = 50.0;
/// Seconds between the camera's kicks while it shakes.
pub const NEWERA_KICK_S: f64 = 0.2;
/// The seconds into the show the ground and the sky crack aloud.
pub const NEWERA_CRACKS_HEARD: [f64; 5] = [48.0, 50.5, 53.0, 55.5, 58.0];
/// The most tears a second as the shards peel.
pub const NEWERA_TEARS_HZ: f64 = 4.0;
/// Seconds between the ground's grid being laid again under the cracks.
pub const NEWERA_REGROUND_S: f64 = 3.0;
/// The deep voice's pitch and pace (the speech engine's own scales).
pub const NEWERA_SPEECH_PITCH: f64 = 0.0;
pub const NEWERA_SPEECH_RATE: f64 = 0.62;
/// A 3D cue's reach (m).
pub const NEWERA_MAX_DISTANCE: f64 = 2000.0;
/// The game's clips the show borrows: a horse (src/systems/soundClips.js AnimalHorse) and the storm's thunder and roll.
pub const ANIMAL_HORSE: u16 = 99;
pub const STORM_THUNDER: u16 = 349;
pub const STORM_ROLL: u16 = 350;

const DEEP_VOICES: [&str; 12] =
    ["male", "daniel", "david", "fred", "george", "james", "alex", "ralph", "bruce", "arthur", "aaron", "guy"];

/// newEraVoiceOf: of the speech engine's voices (name, language tag), the index of the one in `lang`'s language that
/// reads deepest, else the first in that language, else None.
pub fn new_era_voice_of(voices: &[(&str, &str)], lang: &str) -> Option<usize> {
    let base = if lang.is_empty() { "en" } else { lang }.split('-').next().unwrap_or("").to_lowercase();
    let spoken: Vec<usize> = (0..voices.len())
        .filter(|&i| voices[i].1.split(['-', '_']).next().unwrap_or("").to_lowercase() == base)
        .collect();
    let deep = |i: &&usize| {
        let n = voices[**i].0.to_lowercase();
        DEEP_VOICES.iter().any(|d| n.contains(d))
    };
    spoken.iter().find(deep).or(spoken.first()).copied()
}

/// The speech's loudness: the Sound Volume clamped to 0..1 (a NaN is 0).
pub fn speech_volume(volume: f64) -> f64 {
    if volume.is_nan() {
        0.0
    } else {
        volume.clamp(0.0, 1.0)
    }
}

/// A clip: one of the show's made sounds (its key) or a game sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Clip {
    Made(&'static str),
    Game(u16),
}

/// One thing the show does this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Heard {
    /// A sound at `at` (None: flat, everywhere at once).
    Play { clip: Clip, at: Option<[f64; 3]>, volume: f64, pitch: f64 },
    /// The deep voice says line `line` (0, 1: newera.voice1, newera.voice2).
    Speak { line: usize },
    /// The camera's one shaker kicks this hard.
    Shake { magnitude: f64 },
}

fn unit(v: [f64; 3]) -> [f64; 3] {
    let l = v[0].hypot(v[1]).hypot(v[2]);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    [v[0] / l, v[1] / l, v[2] / l]
}

/// What the show has said so far: its last second, the tears' budget and the shaker's wait.
#[derive(Clone, Debug, PartialEq)]
pub struct NewEraEar {
    pub last_t: Option<f64>,
    pub tears: f64,
    pub kick_in: f64,
}

impl Default for NewEraEar {
    fn default() -> Self {
        NewEraEar { last_t: None, tears: NEWERA_TEARS_HZ, kick_in: 0.0 }
    }
}

impl NewEraEar {
    /// The host's `hear` at second `sec` of the show (`dt` since the last frame, `weight` its fade, `stand` the
    /// listener, `plane_pos` the gunship's way, `rand` 0..1 for the cracks' bearings and the pitches). The caller sets
    /// [`NewEraEar::last_t`] to `sec` after the frame, as the host does.
    #[allow(clippy::too_many_arguments)]
    pub fn hear(
        &mut self,
        dt: f64,
        sec: f64,
        weight: f64,
        stand: [f64; 3],
        plane_pos: [f64; 3],
        drops: &[Drop],
        shards: &[Shard],
        mut rand: impl FnMut() -> f64,
    ) -> Vec<Heard> {
        let last = self.last_t;
        let crossed = |mark: f64| last.is_some_and(|l| l < mark && sec >= mark);
        let near = |d: [f64; 3]| {
            [stand[0] + d[0] * NEWERA_EAR_M, stand[1] + d[1] * NEWERA_EAR_M, stand[2] + d[2] * NEWERA_EAR_M]
        };
        let flat = |key, volume, pitch| Heard::Play { clip: Clip::Made(key), at: None, volume, pitch };
        let mut out = Vec::new();
        let plane_dir = unit(plane_pos);
        if crossed(at::CRACK) {
            out.push(flat("newera:rumble", 1.4 * weight, 0.8));
        }
        for mark in NEWERA_NEIGHS {
            if crossed(mark) {
                let at = Some(near(plane_dir));
                out.push(Heard::Play { clip: Clip::Game(ANIMAL_HORSE), at, volume: 2.0 * weight, pitch: 0.5 });
            }
        }
        for d in drops {
            if crossed(d.drop_at) {
                let at = Some(near(plane_dir));
                out.push(Heard::Play { clip: Clip::Made("newera:whistle"), at, volume: weight, pitch: 1.0 });
            }
            if crossed(d.boom_at) {
                let way = near(unit([d.to[0], 0.15 * d.dist, d.to[1]]));
                out.push(flat("newera:boom", 1.6 * weight, 1.0));
                out.push(Heard::Play {
                    clip: Clip::Game(STORM_THUNDER),
                    at: Some(way),
                    volume: 1.4 * weight,
                    pitch: 0.45,
                });
                out.push(Heard::Play { clip: Clip::Game(STORM_ROLL), at: Some(way), volume: 1.2 * weight, pitch: 0.5 });
            }
        }
        for mark in NEWERA_CRACKS_HEARD {
            if crossed(mark) {
                let around = rand() * 2.0 * std::f64::consts::PI;
                let at = Some(near([around.sin(), -0.3, around.cos()]));
                let pitch = 0.7 + 0.5 * rand();
                out.push(Heard::Play { clip: Clip::Made("newera:crack"), at, volume: 1.2 * weight, pitch });
            }
        }
        if crossed(NEWERA_SCREEN_CRACK_AT) {
            out.push(flat("newera:crack", 1.3 * weight, 1.3));
        }
        self.tears = NEWERA_TEARS_HZ.min(self.tears + dt * NEWERA_TEARS_HZ);
        let peel_s = NEWERA_PHASES.iter().find(|r| r.0 == "peel").map_or(16.0, |r| r.1);
        for s in shards {
            if crossed(at::PEEL + s.start * peel_s) && self.tears >= 1.0 {
                self.tears -= 1.0;
                let pitch = 0.8 + 0.5 * rand();
                out.push(flat("newera:tear", 0.7 * weight, pitch));
            }
        }
        for (line, mark) in NEWERA_VOICE.into_iter().enumerate() {
            if crossed(mark) {
                out.push(flat("newera:drone", 1.3 * weight, 1.0));
                out.push(Heard::Speak { line });
            }
        }
        self.kick_in -= dt;
        if self.kick_in <= 0.0 {
            self.kick_in = NEWERA_KICK_S;
            let magnitude = new_era_shake(sec, drops) * weight;
            if magnitude > 0.3 {
                out.push(Heard::Shake { magnitude });
            }
        }
        out
    }
}

/// The engines' bed's loudness by the gunship's distance (`hum`): full within 1400 m, falling off past it.
pub fn engine_bed_volume(weight: f64, plane_pos: [f64; 3]) -> f64 {
    let away = plane_pos[0].hypot(plane_pos[1]).hypot(plane_pos[2]);
    1.6 * weight * (1400.0 / away).min(1.0)
}

// pkg-worldhosts-passes: the made sounds (src/world/newEraEvent.js "The sounds, made"), registered by the app host.

/// newEraEvent.js NEWERA_RATE
pub const NEWERA_RATE: f64 = 22050.0;

/// newEraEvent.js seededRng (src/systems/wind/wind.js mulberry32).
fn rng(seed: u32) -> impl FnMut() -> f64 {
    let mut m = dfo_audio::made::Mulberry32::new(seed);
    move || m.next_f64()
}
fn tone_at(freq: f64, sec: f64) -> f64 {
    (2.0 * std::f64::consts::PI * freq * sec).sin()
}
/// newEraEvent.js normalise, then into the engine's f32 (a Float32Array).
fn normalise(s: Vec<f64>, peak: f64) -> Vec<f32> {
    let top = s.iter().fold(0.0f64, |t, v| t.max(v.abs()));
    s.into_iter().map(|v| (if top > 0.0 { v * (peak / top) } else { v }) as f32).collect()
}
fn count(sec: f64) -> usize {
    (sec * NEWERA_RATE).round() as usize
}

/// newEraRumbleSamples
pub fn new_era_rumble_samples() -> Vec<f32> {
    let n = count(5.0);
    let mut draw = rng(0x4e01);
    let (mut brown, mut low1, mut low2, mut swell) = (0.0, 0.0, 0.0, 0.5);
    let mut out = vec![0.0; n];
    for (i, o) in out.iter_mut().enumerate() {
        let k = i as f64 / n as f64;
        if i % 512 == 0 {
            swell = swell * 0.7 + draw() * 0.3;
        }
        brown = brown * 0.995 + (draw() - 0.5) * 0.2;
        low1 += 0.02 * (brown - low1);
        low2 += 0.02 * (low1 - low2);
        let env = (k / 0.12).min(1.0) * ((1.0 - k) / 0.3).min(1.0);
        *o = low2 * env * (0.6 + 0.8 * swell);
    }
    normalise(out, 0.9)
}

/// newEraBoomSamples
pub fn new_era_boom_samples() -> Vec<f32> {
    let n = count(6.5);
    let mut draw = rng(0x4e02);
    let (mut low1, mut low2, mut phase) = (0.0, 0.0, 0.0);
    let mut out = vec![0.0; n];
    for (i, o) in out.iter_mut().enumerate() {
        let sec = i as f64 / NEWERA_RATE;
        let noise = draw() - 0.5;
        let cut = 0.02 + 0.23 * (-sec / 0.5).exp();
        low1 += cut * (noise - low1);
        low2 += cut * (low1 - low2);
        let body = low2 * ((-sec / 1.4).exp() + 0.4 * (-sec / 3.5).exp()) * (sec / 0.01).min(1.0);
        let t = (sec / 2.0).min(1.0);
        phase += (55.0 + (28.0 - 55.0) * t) / NEWERA_RATE;
        let thump = (2.0 * std::f64::consts::PI * phase).sin() * (-sec / 1.0).exp() * 0.35;
        let snap = if sec < 0.04 { noise * (1.0 - sec / 0.04) * 0.6 } else { 0.0 };
        *o = body * 4.0 + thump + snap;
    }
    let tail = count(0.4);
    for i in 0..tail {
        out[n - 1 - i] *= i as f64 / tail as f64;
    }
    normalise(out, 0.95)
}

/// newEraEngineSamples
pub fn new_era_engine_samples() -> Vec<f32> {
    let n = count(2.0);
    let out = (0..n)
        .map(|i| {
            let sec = i as f64 / NEWERA_RATE;
            let mut sum = 0.0;
            for freq in [67.5, 68.0, 68.5, 69.0] {
                for h in 1..=8 {
                    sum += tone_at(freq * h as f64, sec) / h as f64;
                }
            }
            sum + 0.12 * tone_at(1150.0, sec)
        })
        .collect();
    normalise(out, 0.8)
}

/// newEraWhistleSamples
pub fn new_era_whistle_samples() -> Vec<f32> {
    let n = count(4.0);
    let mut phase = 0.0f64;
    let out = (0..n)
        .map(|i| {
            let k = i as f64 / n as f64;
            let freq = 1500.0
                * (380.0f64 / 1500.0).powf(k)
                * (1.0 + 0.006 * (2.0 * std::f64::consts::PI * 5.0 * k * 4.0).sin());
            phase += freq / NEWERA_RATE;
            phase -= phase.floor();
            let env = (k / 0.1).min(1.0) * (0.5 + 0.5 * k) * ((1.0 - k) / 0.05).min(1.0);
            (2.0 * std::f64::consts::PI * phase).sin() * env
        })
        .collect();
    normalise(out, 0.6)
}

/// newEraCrackSamples
pub fn new_era_crack_samples() -> Vec<f32> {
    let n = count(1.4);
    let mut draw = rng(0x4e03);
    let (mut snap, mut last, mut low) = (0.0, 0.0, 0.0);
    let out = (0..n)
        .map(|i| {
            let k = i as f64 / n as f64;
            if draw() < 0.004 * (1.0 - k) {
                snap = 0.6 + 0.4 * draw();
            }
            snap *= 0.985;
            let noise = draw() - 0.5;
            let high = noise - last;
            last = noise;
            low += 0.01 * (noise - low);
            high * snap + low * 3.0 * (1.0 - k)
        })
        .collect();
    normalise(out, 0.85)
}

/// newEraTearSamples
pub fn new_era_tear_samples() -> Vec<f32> {
    let n = count(1.2);
    let mut draw = rng(0x4e04);
    let (mut grain, mut low1, mut low2) = (0.0, 0.0, 0.0);
    let out = (0..n)
        .map(|i| {
            let k = i as f64 / n as f64;
            if i % 90 == 0 {
                grain = if draw() < 0.7 { 0.3 + 0.7 * draw() } else { 0.05 };
            }
            let noise = draw() - 0.5;
            low1 += 0.35 * (noise - low1);
            low2 += 0.05 * (noise - low2);
            let env = (std::f64::consts::PI * k).sin().powf(0.6);
            (low1 - low2) * grain * env
        })
        .collect();
    normalise(out, 0.7)
}

/// newEraDroneSamples
pub fn new_era_drone_samples() -> Vec<f32> {
    let n = count(7.0);
    let out = (0..n)
        .map(|i| {
            let (sec, k) = (i as f64 / NEWERA_RATE, i as f64 / n as f64);
            let tone = tone_at(43.0, sec) + 0.5 * tone_at(86.0, sec) + 0.25 * tone_at(129.0, sec);
            tone * (sec / 1.5).min(1.0) * (1.0 - k).powf(1.5)
        })
        .collect();
    normalise(out, 0.8)
}

/// newEraHost.js NEWERA_SOUNDS: each key with what makes it.
pub fn new_era_made_sounds() -> Vec<(&'static str, Vec<f32>)> {
    let make: [fn() -> Vec<f32>; 7] = [
        new_era_rumble_samples,
        new_era_boom_samples,
        new_era_engine_samples,
        new_era_whistle_samples,
        new_era_crack_samples,
        new_era_tear_samples,
        new_era_drone_samples,
    ];
    NEWERA_SOUND_KEYS.iter().zip(make).map(|((_, key), m)| (*key, m())).collect()
}

#[cfg(test)]
mod made_tests {
    use super::*;

    #[test]
    fn the_made_sounds_peak_where_the_js_says() {
        let s = new_era_made_sounds();
        let peaks = [0.9, 0.95, 0.8, 0.6, 0.85, 0.7, 0.8];
        let secs = [5.0, 6.5, 2.0, 4.0, 1.4, 1.2, 7.0];
        for ((k, v), (p, sec)) in s.iter().zip(peaks.iter().zip(secs)) {
            assert!(k.starts_with("newera:"));
            assert_eq!(v.len(), (sec * NEWERA_RATE).round() as usize);
            let top = v.iter().fold(0.0f32, |t, x| t.max(x.abs()));
            assert!((f64::from(top) - p).abs() < 1e-5, "{k} {top}");
        }
    }
}
