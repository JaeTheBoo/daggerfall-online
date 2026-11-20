//! Windfall's WindEnvironmentEffects, ported from `src/systems/windfallEffects.js`: the three wind sounds (a gust's
//! one-shot, a windy day's passages, the canopy's ruffle) and the three particle flows the wind drives (the gust's
//! leaves, the ambient leaves, the winter boughs' snow). The three sources are the engine's; the app tells each
//! source's `playing` before a frame and plays the [`SrcCue`]s it answers. The pure picks are [`crate::windfall`]'s.

use crate::windfall::{gust_particle_response, leaf_availability, leaf_season_multiplier};

/// A clip and its length (s), as the vendored bundle's sounds.json gives it (an f32).
pub type ClipLen = (&'static str, f64);

macro_rules! clips {
    ($($n:literal : $l:literal),* $(,)?) => { [$(($n, $l as f32 as f64)),*] };
}
pub const GUST_CLIPS: [ClipLen; 12] = clips![
    "wind_gust_01": 2.8f32, "wind_gust_02": 3.6f32, "wind_gust_03": 4.4f32, "wind_gust_04": 5.2f32,
    "wind_gust_05": 6.0f32, "wind_gust_06": 3.1f32, "wind_gust_07": 3.9f32, "wind_gust_08": 4.7f32,
    "wind_gust_09": 5.5f32, "wind_gust_10": 6.3f32, "wind_gust_11": 4.1f32, "wind_gust_12": 5.8f32,
];
pub const AMBIENT_CLIPS: [ClipLen; 9] = clips![
    "wind_blowing_01_ultrasoft": 18.0f32, "wind_blowing_02_ultrasoft": 18.0f32, "wind_blowing_03_ultrasoft": 18.0f32,
    "whistling_wind_01_ultrasoft": 13.854558f32, "whistling_wind_02_ultrasoft": 13.854558f32,
    "whistling_wind_03_ultrasoft": 13.854558f32, "open_wind_01_ultrasoft": 14.362381f32,
    "open_wind_02_ultrasoft": 14.362381f32, "open_wind_03_ultrasoft": 14.362381f32,
];
pub const RUFFLE_CLIPS: [ClipLen; 6] = clips![
    "leaf_ruffle_01": 1.4f32, "leaf_ruffle_02": 1.7f32, "leaf_ruffle_03": 2.0f32,
    "leaf_ruffle_04": 1.6f32, "leaf_ruffle_05": 2.2f32, "leaf_ruffle_06": 1.9f32,
];

/// The key a clip registers under on the bus.
pub fn windfall_clip_key(name: &str) -> String {
    format!("windfall:{name}")
}

pub const WINTER_NATURE: [i32; 4] = [505, 507, 509, 511];
const WEATHER_SNOW: i32 = 6;
const SEASON_SPRING: i32 = 1;
const SEASON_SUMMER: i32 = 2;
const SEASON_WINTER: i32 = 3;

fn clamp01(v: f64) -> f64 {
    v.clamp(0.0, 1.0)
}
fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * clamp01(t)
}
fn move_towards(c: f64, t: f64, d: f64) -> f64 {
    if (t - c).abs() <= d {
        t
    } else {
        c + (t - c).signum() * d
    }
}

/// One of the three sources: its live volume and pitch, and whether the engine still plays it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WindSource {
    pub volume: f64,
    pub pitch: f64,
    pub playing: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Src {
    Gust,
    Ambient,
    Ruffle,
}

/// What a source is told: a one-shot of a clip (at the source's volume and pitch then), or stop.
#[derive(Clone, Debug, PartialEq)]
pub enum SrcCue {
    Play { src: Src, clip: &'static str, volume: f64, pitch: f64 },
    Stop(Src),
}

/// A flow the particle pass runs.
#[derive(Clone, Debug, PartialEq)]
pub struct Flow {
    pub position: [f64; 3],
    pub rate: f64,
    pub velocity: [f64; 3],
    pub noise_strength: f64,
    pub clear: bool,
    pub emit: u32,
    pub emit_at: Option<[f64; 3]>,
}

impl Default for Flow {
    fn default() -> Self {
        Self {
            position: [0.0; 3],
            rate: 0.0,
            velocity: [0.0; 3],
            noise_strength: 0.5,
            clear: false,
            emit: 0,
            emit_at: None,
        }
    }
}

/// src/systems/windfall.js windfallSettings().presentation.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Presentation {
    pub audio_enabled: bool,
    pub audio_volume: f64,
    pub regular_wind_volume: f64,
    pub gust_volume: f64,
    pub ruffle_volume: f64,
    pub leaves_enabled: bool,
    pub leaf_amount: f64,
    pub ambient_leaf_amount: f64,
    pub snow_flurries_enabled: bool,
    pub snow_flurry_amount: f64,
}

/// UpdatePresentation's frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WindfallFrame {
    pub has_player: bool,
    pub outside: bool,
    pub weather: i32,
    pub nature_archive: i32,
    pub season: i32,
    pub climate: i32,
    pub windy_day: bool,
    pub storm: bool,
    pub gust: f64,
    pub wind_direction: [f64; 2],
    pub dt: f64,
    pub player_pos: [f64; 3],
}

/// createWindfallEffects. `rand` the host's 0..1 (UnityEngine.Random, which no port can share).
pub struct WindfallEffects {
    pub sources: [WindSource; 3],
    pub flows: [Flow; 3],
    pub leaf_fall_sheet: bool,
    cfg: Presentation,
    last: [i64; 3],
    presentation_time: f64,
    next_ambient_time: f64,
    next_ruffle_time: f64,
    was_gusting: bool,
    suppressed: bool,
    out: Vec<SrcCue>,
}

pub const LEAVES: usize = 0;
pub const AMBIENT_LEAVES: usize = 1;
pub const SNOW: usize = 2;

impl Default for WindfallEffects {
    fn default() -> Self {
        let s = WindSource { volume: 1.0, pitch: 1.0, playing: false };
        Self {
            sources: [s; 3],
            flows: Default::default(),
            leaf_fall_sheet: false,
            cfg: Presentation { regular_wind_volume: 1.0, gust_volume: 1.0, ruffle_volume: 1.0, ..Default::default() },
            last: [-1; 3],
            presentation_time: 0.0,
            next_ambient_time: 0.0,
            next_ruffle_time: 0.0,
            was_gusting: false,
            suppressed: false,
            out: vec![],
        }
    }
}

fn range(lo: f64, hi: f64, r: &mut dyn FnMut() -> f64) -> f64 {
    lo + (hi - lo) * r()
}
fn range_int(lo: i64, hi: i64, r: &mut dyn FnMut() -> f64) -> i64 {
    if hi > lo {
        lo + (hi - lo - 1).min((r() * (hi - lo) as f64).floor() as i64)
    } else {
        lo
    }
}
fn next_non_repeating(count: usize, previous: i64, r: &mut dyn FnMut() -> f64) -> i64 {
    let n = range_int(0, count as i64 - 1, r);
    if n < previous {
        n
    } else {
        n + 1
    }
}

impl WindfallEffects {
    fn stop(&mut self, s: Src) {
        self.sources[s as usize].playing = false;
        self.out.push(SrcCue::Stop(s));
    }
    fn play(&mut self, s: Src, clip: &'static str) {
        let src = &mut self.sources[s as usize];
        src.playing = true;
        self.out.push(SrcCue::Play { src: s, clip, volume: src.volume, pitch: src.pitch });
    }
    fn pick(&mut self, s: Src, len: usize, r: &mut dyn FnMut() -> f64) -> usize {
        let i = if len != 1 { next_non_repeating(len, self.last[s as usize], r) } else { 0 };
        self.last[s as usize] = i;
        i as usize
    }
    fn fade_audio(&mut self, dt: f64) {
        for s in [Src::Gust, Src::Ambient, Src::Ruffle] {
            let src = &mut self.sources[s as usize];
            src.volume = move_towards(src.volume, 0.0, dt.max(0.0) * 0.8);
            if src.volume <= 0.0 && src.playing {
                self.stop(s);
            }
        }
        self.next_ambient_time = 0.0;
        self.next_ruffle_time = 0.0;
        self.was_gusting = false;
    }
    fn stop_audio(&mut self) {
        self.stop(Src::Gust);
        self.stop(Src::Ambient);
        self.stop(Src::Ruffle);
        self.next_ambient_time = 0.0;
        self.next_ruffle_time = 0.0;
        self.was_gusting = false;
    }
    fn play_ambient_wind(&mut self, level: f64, gap: f64, r: &mut dyn FnMut() -> f64) {
        if self.sources[Src::Ambient as usize].playing {
            return;
        }
        let i = self.pick(Src::Ambient, AMBIENT_CLIPS.len(), r);
        let s = &mut self.sources[Src::Ambient as usize];
        s.pitch = range(1.02, 1.08, r);
        s.volume = self.cfg.audio_volume * self.cfg.regular_wind_volume * level;
        let pitch = s.pitch;
        self.play(Src::Ambient, AMBIENT_CLIPS[i].0);
        self.next_ambient_time = self.presentation_time + AMBIENT_CLIPS[i].1 / pitch + gap.max(0.0);
    }
    fn update_ambient(&mut self, windy: bool, storm: bool, r: &mut dyn FnMut() -> f64) {
        if !self.cfg.audio_enabled || !(windy || storm) {
            self.next_ambient_time = 0.0;
            return;
        }
        if !self.sources[Src::Ambient as usize].playing
            && (self.next_ambient_time <= 0.0 || self.presentation_time >= self.next_ambient_time)
        {
            let level = if storm { 0.28 } else { 0.2 };
            let gap = if storm { range(0.0, 0.75, r) } else { range(0.75, 2.5, r) };
            self.play_ambient_wind(level, gap, r);
        }
    }
    fn schedule_ruffle(&mut self, windy: bool, storm: bool, r: &mut dyn FnMut() -> f64) {
        let wait = if storm {
            range(10.0, 24.0, r)
        } else if windy {
            range(16.0, 35.0, r)
        } else {
            range(35.0, 75.0, r)
        };
        self.next_ruffle_time = self.presentation_time + wait;
    }
    fn play_ruffle(&mut self, density: f64, with_gust: bool, gust: f64, r: &mut dyn FnMut() -> f64) {
        if self.sources[Src::Ruffle as usize].playing {
            return;
        }
        let i = self.pick(Src::Ruffle, RUFFLE_CLIPS.len(), r);
        self.sources[Src::Ruffle as usize].pitch = range(0.94, 1.07, r);
        let level = if with_gust { lerp(0.16, 0.26, clamp01(gust)) } else { range(0.09, 0.15, r) };
        self.sources[Src::Ruffle as usize].volume =
            self.cfg.audio_volume * self.cfg.ruffle_volume * level * clamp01(density);
        self.play(Src::Ruffle, RUFFLE_CLIPS[i].0);
    }
    fn update_ruffle(
        &mut self,
        eligible: bool,
        density: f64,
        windy: bool,
        storm: bool,
        gust: f64,
        r: &mut dyn FnMut() -> f64,
    ) {
        let gusting = gust > 0.03;
        if !eligible {
            self.next_ruffle_time = 0.0;
            self.was_gusting = gusting;
            return;
        }
        if self.next_ruffle_time <= 0.0 {
            self.schedule_ruffle(windy, storm, r);
        }
        if gusting && !self.was_gusting {
            self.play_ruffle(density, true, gust, r);
            self.schedule_ruffle(windy, storm, r);
        } else if self.presentation_time >= self.next_ruffle_time {
            if !self.sources[Src::Ruffle as usize].playing {
                self.play_ruffle(density, false, gust, r);
            }
            self.schedule_ruffle(windy, storm, r);
        }
        self.was_gusting = gusting;
    }
    #[allow(clippy::too_many_arguments)]
    fn flow_to(&mut self, f: usize, p: [f64; 3], wind: [f64; 2], rate: f64, horizontal: f64, vertical: f64, gust: f64) {
        let f = &mut self.flows[f];
        f.position = p;
        f.rate = rate.max(0.0);
        f.velocity = [wind[0] * horizontal, vertical, wind[1] * horizontal];
        f.noise_strength = 0.5 + gust * 1.8;
    }
    fn stop_particles(&mut self, clear: bool) {
        let c = clear && !self.suppressed;
        for f in &mut self.flows {
            f.rate = 0.0;
            if c {
                f.clear = true;
            }
        }
        self.suppressed = true;
    }

    /// configure: the presentation's settings.
    pub fn configure(&mut self, p: Presentation) -> Vec<SrcCue> {
        self.cfg = p;
        if !p.audio_enabled {
            self.stop_audio();
        } else {
            if p.regular_wind_volume <= 0.0 {
                self.stop(Src::Ambient);
            }
            if p.gust_volume <= 0.0 {
                self.stop(Src::Gust);
            }
            if p.ruffle_volume <= 0.0 {
                self.stop(Src::Ruffle);
            }
        }
        std::mem::take(&mut self.out)
    }

    /// UpdatePresentation: the sources' cues; the flows are left in `flows`.
    pub fn update(&mut self, f: &WindfallFrame, r: &mut dyn FnMut() -> f64) -> Vec<SrcCue> {
        let dt = f.dt;
        if !f.has_player {
            self.suppress(dt, true);
            return std::mem::take(&mut self.out);
        }
        if !f.outside {
            self.fade_audio(dt);
            self.stop_particles(true);
            return std::mem::take(&mut self.out);
        }
        self.suppressed = false;
        self.presentation_time += dt.max(0.0);
        self.update_ambient(f.windy_day, f.storm, r);
        let [wx, wz] = f.wind_direction;
        let p = f.player_pos;
        let fall = !(f.season == SEASON_SPRING || f.season == SEASON_SUMMER);
        if fall != self.leaf_fall_sheet {
            self.leaf_fall_sheet = fall;
            self.flows[LEAVES].clear = true;
            self.flows[AMBIENT_LEAVES].clear = true;
        }
        let canopy = leaf_availability(f.climate);
        let seasonal = leaf_season_multiplier(f.season);
        let winter_set = WINTER_NATURE.contains(&f.nature_archive);
        let leaves_on = self.cfg.leaves_enabled && f.weather != WEATHER_SNOW && !winter_set;
        let ruffle_on =
            self.cfg.audio_enabled && f.weather != WEATHER_SNOW && !winter_set && canopy > 0.0 && seasonal > 0.0;
        self.update_ruffle(ruffle_on, canopy * seasonal, f.windy_day, f.storm, f.gust, r);
        let response = gust_particle_response(f.gust);
        let c = self.cfg;
        let pick = |s: f64, w: f64, n: f64| {
            if f.storm {
                s
            } else if f.windy_day {
                w
            } else {
                n
            }
        };
        self.flow_to(
            LEAVES,
            [p[0] - wx * 13.0, p[1] + 7.0, p[2] - wz * 13.0],
            f.wind_direction,
            if leaves_on {
                response * canopy * seasonal * if f.storm { 48.0 } else { 32.0 } * c.leaf_amount
            } else {
                0.0
            },
            5.5 + f.gust * 7.0,
            -0.35,
            f.gust,
        );
        let ambient_base = pick(2.6, 1.3, 0.25);
        self.flow_to(
            AMBIENT_LEAVES,
            [p[0] - wx * 4.0, p[1] + 8.0, p[2] - wz * 4.0],
            f.wind_direction,
            if leaves_on { ambient_base * canopy * seasonal * c.ambient_leaf_amount } else { 0.0 },
            pick(3.0, 1.6, 0.55) + f.gust * 1.5,
            -0.65,
            0.15 + f.gust * 0.35,
        );
        let snow_on = c.snow_flurries_enabled && f.season == SEASON_WINTER && winter_set && canopy > 0.0;
        let steady = pick(1.4, 0.8, 0.25);
        let upwind = lerp(4.0, 13.0, response);
        self.flow_to(
            SNOW,
            [p[0] - wx * upwind, p[1] + 7.0, p[2] - wz * upwind],
            f.wind_direction,
            if snow_on {
                (steady + response * if f.storm { 220.0 } else { 160.0 }) * canopy * c.snow_flurry_amount
            } else {
                0.0
            },
            pick(2.8, 1.5, 0.45) + f.gust * 8.5,
            -0.8,
            0.15 + f.gust * 0.85,
        );
        std::mem::take(&mut self.out)
    }

    /// PlayWindEvent: a gust's sound.
    pub fn play_wind_event(&mut self, peak: f64, windy: bool, storm: bool, r: &mut dyn FnMut() -> f64) -> Vec<SrcCue> {
        if self.cfg.audio_enabled && peak > 0.0 {
            if !windy && !storm {
                self.play_ambient_wind(0.14, 0.0, r);
            } else {
                let i = self.pick(Src::Gust, GUST_CLIPS.len(), r);
                let s = &mut self.sources[Src::Gust as usize];
                s.pitch = range(0.96, 1.06, r);
                s.volume = self.cfg.audio_volume
                    * self.cfg.gust_volume
                    * lerp(0.18, if storm { 0.44 } else { 0.4 }, clamp01(peak));
                self.play(Src::Gust, GUST_CLIPS[i].0);
            }
        }
        std::mem::take(&mut self.out)
    }

    /// Suppress: the sources fade; the particles stop (cleared once).
    pub fn suppress(&mut self, dt: f64, clear: bool) {
        self.fade_audio(dt);
        if clear {
            self.stop_particles(true);
        }
    }

    /// TriggerLeafTest: sixty leaves from 8 m upwind and 4 up.
    pub fn trigger_leaf_test(&mut self, p: [f64; 3], dir: [f64; 2]) {
        self.suppressed = false;
        self.flow_to(LEAVES, [p[0] - dir[0] * 8.0, p[1] + 4.0, p[2] - dir[1] * 8.0], dir, 0.0, 8.0, -0.25, 1.0);
        let l = &mut self.flows[LEAVES];
        l.emit_at = Some(l.position);
        l.emit += 60;
    }

    /// The clocks, for the conformance trace.
    pub fn peek(&self) -> (f64, f64, f64, bool, bool, [i64; 3]) {
        (
            self.presentation_time,
            self.next_ambient_time,
            self.next_ruffle_time,
            self.was_gusting,
            self.suppressed,
            self.last,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clip_lengths_are_the_bundles_f32s() {
        assert_eq!(GUST_CLIPS[0].1, 2.799999952316284);
        assert_eq!(AMBIENT_CLIPS[3].1, 13.854557991027832);
    }
}
