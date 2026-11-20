//! The Deadlands' air under the Burning Court's sky (src/scenes/deadlandsAir.js): the wind's and the sea's beds, each
//! brazier's fire, and the events of the sky's clock (the thunder of each strike, the beasts' roars, the sea's plops),
//! played from a stand-in out in their quarter. The clock is the relay's, so every screen hears one moment.
//!
//! [`flash_of_slot`] is src/render/deadlands.js's strike pick, the one answer the sky's flash and the thunder both read.
#![allow(clippy::neg_cmp_op_on_partial_ord)] // the JS's NaN reads: a NaN fails every test

use dfo_audio::cues::{Clip, Cue, Opts3d};
use dfo_scene::gate::deadlands::DEAD_CLOCK_PERIOD;

/// src/render/deadlands.js FLASH_SLOT_S, FLASH_S and FLASH_DIST: a strike's slot, how long it lights, how far off it is.
pub const FLASH_SLOT_S: f64 = 7.5;
pub const FLASH_SLOTS: f64 = DEAD_CLOCK_PERIOD / FLASH_SLOT_S;
pub const FLASH_S: f64 = 0.55;
pub const FLASH_DIST: [f64; 2] = [350.0, 2600.0];
/// src/render/deadlands.js LIFE_BRAZIERS_MAX: the braziers that burn round the court.
pub const LIFE_BRAZIERS_MAX: usize = 6;
/// src/systems/distantStorms.js SPEED_OF_SOUND and THUNDER_SOURCE_M.
pub const SPEED_OF_SOUND: f64 = 343.0;
pub const THUNDER_SOURCE_M: f64 = 13.0;

/// src/systems/ambientEffects.js AMBIENT_SOUNDS.storm's thunder and roll; SoundClips' AmbientMonsterRoar, SplashLarge, Burning
/// and AmbientWindMoanDeep.
pub const CLIP_THUNDER: u32 = 349;
pub const CLIP_ROLL: u32 = 350;
pub const CLIP_ROAR: u32 = 73;
pub const CLIP_SPLASH_LARGE: u32 = 342;
pub const CLIP_BURNING: u32 = 420;
pub const CLIP_WIND_MOAN_DEEP: u32 = 66;

/// A bed: its name on the engine, its clip, its level and pitch.
pub struct Bed {
    pub name: &'static str,
    pub clip: u32,
    pub volume: f64,
    pub pitch: f64,
}
/// AIR_WIND: the moan breathes `BREATH_TURNS` times a period between (1 - depth) and its full gain.
pub const AIR_WIND: Bed = Bed { name: "deadlands:wind", clip: CLIP_WIND_MOAN_DEEP, volume: 0.3, pitch: 0.74 };
pub const WIND_BREATH_TURNS: f64 = 20.0;
pub const WIND_DEPTH: f64 = 0.35;
pub const AIR_SEA: Bed = Bed { name: "deadlands:sea", clip: CLIP_BURNING, volume: 0.26, pitch: 0.42 };
/// AIR_BRAZIER: each brazier's positional bed, with a torch's short linear reach.
pub const AIR_BRAZIER: Bed = Bed { name: "deadlands:brazier:", clip: CLIP_BURNING, volume: 0.6, pitch: 0.9 };
pub const BRAZIER_REF_M: f64 = 1.5;
pub const BRAZIER_MAX_M: f64 = 12.0;
/// The braziers' bed names, "deadlands:brazier:0" and on.
pub const BRAZIER_BEDS: [&str; LIFE_BRAZIERS_MAX] = [
    "deadlands:brazier:0",
    "deadlands:brazier:1",
    "deadlands:brazier:2",
    "deadlands:brazier:3",
    "deadlands:brazier:4",
    "deadlands:brazier:5",
];

/// A strike nearer than this cracks, a further one rolls; the loudness runs nearest to furthest.
pub const THUNDER_CRACK_NEAR_M: f64 = 1100.0;
pub const THUNDER_VOLUME: [f64; 2] = [1.05, 0.5];
pub const THUNDER_PITCH: f64 = 0.86;
pub const ROAR_SLOT_S: f64 = 30.0;
pub const ROAR_CHANCE: f64 = 0.55;
pub const PLOP_SLOT_S: f64 = 4.0;
pub const PLOP_CHANCE: f64 = 0.5;
/// A gap between frames longer than this plays none of what it passed.
pub const AIR_BACKLOG_S: f64 = 2.0;
/// The name the court's far events are played under, let go with the air.
pub const AIR_FAR: &str = "deadlandsAir";

/// A small seeded hash in [0, 1), the JS's Math.imul one with `salt` (each file salts its own).
pub(crate) fn hash01_salted(n: f64, salt: u32) -> f64 {
    let mut x = ((n as i64 as i32) ^ salt as i32).wrapping_mul(0x85eb_ca6bu32 as i32) as u32;
    x ^= x >> 13;
    x = (x as i32).wrapping_mul(0xc2b2_ae35u32 as i32) as u32;
    x ^= x >> 16;
    x as f64 / 4_294_967_296.0
}
fn hash01(n: f64) -> f64 {
    hash01_salted(n, 0x2545_f491)
}

/// src/render/deadlands.js deadClock: the clock wrapped to its period.
pub fn dead_clock(seconds: f64) -> f64 {
    ((seconds % DEAD_CLOCK_PERIOD) + DEAD_CLOCK_PERIOD) % DEAD_CLOCK_PERIOD
}

/// A slot's strike: when it lights (seconds into the period), where on the sky, how far off.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strike {
    pub slot: f64,
    pub at: f64,
    pub az: f64,
    pub elev: f64,
    pub dist: f64,
}

/// src/render/deadlands.js flashOfSlot: slot `n`'s strike (wrapped to the period's slots), or None as about half are.
pub fn flash_of_slot(n: f64) -> Option<Strike> {
    let slot = ((n.floor() % FLASH_SLOTS) + FLASH_SLOTS) % FLASH_SLOTS;
    let h = |k: f64| hash01_salted(k, 0x9e37_79b9);
    if h(slot * 3.0 + 1.0) < 0.45 {
        return None;
    }
    Some(Strike {
        slot,
        at: slot * FLASH_SLOT_S + h(slot * 3.0 + 2.0) * (FLASH_SLOT_S - FLASH_S),
        az: (h(slot * 3.0 + 3.0) * 2.0 - 1.0) * std::f64::consts::PI,
        elev: 0.25 + h(slot * 7.0 + 5.0) * 0.5,
        dist: FLASH_DIST[0] + h(slot * 11.0 + 7.0) * (FLASH_DIST[1] - FLASH_DIST[0]),
    })
}

/// What an event is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AirKind {
    Thunder,
    Roar,
    Plop,
}

/// One event of the air: when (the unwrapped clock), its clip, level and pitch, its quarter and its stand-in's lift.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AirEvent {
    pub t: f64,
    pub kind: AirKind,
    pub clip: u32,
    pub volume: f64,
    pub pitch: f64,
    pub az: f64,
    pub lift: f64,
}

/// The slots of `slot_s` whose event, at most `late` s after its start, could land in (from, to]: [start, index].
fn slots_over(from: f64, to: f64, slot_s: f64, late: f64) -> Vec<[f64; 2]> {
    let n = (DEAD_CLOCK_PERIOD / slot_s).round();
    let lo = ((from - late) / slot_s).floor() as i64;
    let hi = (to / slot_s).floor() as i64;
    (lo..=hi).map(|k| [k as f64 * slot_s, ((k as f64 % n) + n) % n]).collect()
}

/// deadlandsAirEvents: the events in (from, to] on the Deadlands' clock, in time order. Pure.
pub fn deadlands_air_events(from: f64, to: f64) -> Vec<AirEvent> {
    let mut out = Vec::new();
    if !(to > from) || !from.is_finite() || !to.is_finite() {
        return out;
    }
    let pi = std::f64::consts::PI;
    let late_max = FLASH_DIST[1] / SPEED_OF_SOUND + FLASH_SLOT_S;
    for [base, s] in slots_over(from, to, FLASH_SLOT_S, late_max) {
        let Some(f) = flash_of_slot(s) else { continue };
        let t = base + (f.at - s * FLASH_SLOT_S) + f.dist / SPEED_OF_SOUND;
        if !(t > from && t <= to) {
            continue;
        }
        let far = (f.dist - FLASH_DIST[0]) / (FLASH_DIST[1] - FLASH_DIST[0]);
        out.push(AirEvent {
            t,
            kind: AirKind::Thunder,
            clip: if f.dist < THUNDER_CRACK_NEAR_M { CLIP_THUNDER } else { CLIP_ROLL },
            volume: THUNDER_VOLUME[0] + (THUNDER_VOLUME[1] - THUNDER_VOLUME[0]) * far,
            pitch: THUNDER_PITCH,
            az: f.az,
            lift: 6.0,
        });
    }
    for [base, s] in slots_over(from, to, ROAR_SLOT_S, ROAR_SLOT_S) {
        if hash01(s * 5.0 + 1.0) >= ROAR_CHANCE {
            continue;
        }
        let t = base + hash01(s * 5.0 + 2.0) * (ROAR_SLOT_S - 6.0);
        if !(t > from && t <= to) {
            continue;
        }
        out.push(AirEvent {
            t,
            kind: AirKind::Roar,
            clip: CLIP_ROAR,
            volume: 0.3 + hash01(s * 5.0 + 3.0) * 0.3,
            pitch: 0.5 + hash01(s * 5.0 + 4.0) * 0.22,
            az: (hash01(s * 5.0 + 5.0) * 2.0 - 1.0) * pi,
            lift: 2.0,
        });
    }
    for [base, s] in slots_over(from, to, PLOP_SLOT_S, PLOP_SLOT_S) {
        if hash01(s * 7.0 + 11.0) >= PLOP_CHANCE {
            continue;
        }
        let t = base + hash01(s * 7.0 + 12.0) * PLOP_SLOT_S;
        if !(t > from && t <= to) {
            continue;
        }
        out.push(AirEvent {
            t,
            kind: AirKind::Plop,
            clip: CLIP_SPLASH_LARGE,
            volume: 0.1 + hash01(s * 7.0 + 13.0) * 0.16,
            pitch: 0.34 + hash01(s * 7.0 + 14.0) * 0.2,
            az: (hash01(s * 7.0 + 15.0) * 2.0 - 1.0) * pi,
            lift: -8.0,
        });
    }
    dfo_js::sort_by(&mut out, |a, b| a.t - b.t);
    out
}

/// airSourceAt: THUNDER_SOURCE_M out from the ear in quarter `az`, `lift` over it.
pub fn air_source_at(ear: [f64; 3], az: f64, lift: f64) -> [f64; 3] {
    [ear[0] + az.sin() * THUNDER_SOURCE_M, ear[1] + lift, ear[2] - az.cos() * THUNDER_SOURCE_M]
}

/// airWindGain: the wind's gain at `seconds`, breathing whole over the period.
pub fn air_wind_gain(seconds: f64) -> f64 {
    let u = (dead_clock(seconds) / DEAD_CLOCK_PERIOD) * WIND_BREATH_TURNS * 2.0 * std::f64::consts::PI;
    AIR_WIND.volume * (1.0 - WIND_DEPTH * (0.5 - 0.5 * u.sin()))
}

/// createDeadlandsAir's driver: `frame` each frame the court stands under the player, `stop` every other frame. One
/// at a time: the app keeps one and drops it with the court.
#[derive(Default)]
pub struct DeadlandsAir {
    last: Option<f64>,
    on: bool,
    beds: usize,
}

impl DeadlandsAir {
    pub fn on(&self) -> bool {
        self.on
    }

    /// One frame: `seconds` the Deadlands' clock, `ear` the listener in the dungeon's frame, `braziers` the fires.
    pub fn frame(&mut self, seconds: f64, ear: [f64; 3], braziers: &[[f64; 3]]) -> Vec<Cue> {
        let mut out = Vec::new();
        if !seconds.is_finite() {
            return out;
        }
        out.push(Cue::SetBed {
            name: AIR_WIND.name,
            clip: Some(AIR_WIND.clip.to_string()),
            volume: air_wind_gain(seconds),
            pitch: AIR_WIND.pitch,
        });
        out.push(Cue::SetBed {
            name: AIR_SEA.name,
            clip: Some(AIR_SEA.clip.to_string()),
            volume: AIR_SEA.volume,
            pitch: AIR_SEA.pitch,
        });
        let lit: Vec<_> = braziers.iter().filter(|p| p.iter().all(|v| v.is_finite())).take(LIFE_BRAZIERS_MAX).collect();
        for (i, p) in lit.iter().enumerate() {
            out.push(Cue::SetBed3d {
                name: BRAZIER_BEDS[i],
                clip: Some(AIR_BRAZIER.clip.to_string()),
                pos: Some(**p),
                volume: AIR_BRAZIER.volume,
                ref_distance: BRAZIER_REF_M,
                max_distance: BRAZIER_MAX_M,
            });
        }
        for name in &BRAZIER_BEDS[lit.len()..self.beds.max(lit.len())] {
            out.push(Cue::SetBed3d { name, clip: None, pos: None, volume: 0.0, ref_distance: 0.0, max_distance: 0.0 });
        }
        self.beds = lit.len();
        self.on = true;
        if let Some(last) = self.last.filter(|&l| seconds > l && seconds - l <= AIR_BACKLOG_S) {
            for e in deadlands_air_events(last, seconds) {
                out.push(Cue::Play3d {
                    clip: Clip::Index(e.clip),
                    pos: air_source_at(ear, e.az, e.lift),
                    volume: e.volume,
                    opts: Opts3d {
                        ref_distance: Some(THUNDER_SOURCE_M),
                        pitch: Some(e.pitch),
                        far: Some(AIR_FAR),
                        ..Default::default()
                    },
                });
            }
        }
        self.last = Some(seconds);
        out
    }

    /// Silent, nothing left looping, and the far events still sounding let go.
    pub fn stop(&mut self) -> Vec<Cue> {
        self.last = None;
        if !self.on {
            return Vec::new();
        }
        self.on = false;
        let mut out = vec![
            Cue::SetBed { name: AIR_WIND.name, clip: None, volume: 0.0, pitch: 1.0 },
            Cue::SetBed { name: AIR_SEA.name, clip: None, volume: 0.0, pitch: 1.0 },
        ];
        for name in &BRAZIER_BEDS[..self.beds] {
            out.push(Cue::SetBed3d { name, clip: None, pos: None, volume: 0.0, ref_distance: 0.0, max_distance: 0.0 });
        }
        out.push(Cue::FadeFar(AIR_FAR));
        self.beds = 0;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-9, "{a} vs {b}");
    }

    // Pinned from a Node run of src/scenes/deadlandsAir.js.
    #[test]
    fn events_match_the_js() {
        let e = deadlands_air_events(0.0, 60.0);
        assert_eq!(e.len(), 14);
        close(e[0].t, 0.3926715347915888);
        assert_eq!((e[0].kind, e[0].clip), (AirKind::Plop, 342));
        close(e[0].volume, 0.212555590569973);
        close(e[0].az, -3.0570391134011685);
        close(e[1].t, 3.0493797796173796);
        assert_eq!((e[1].kind, e[1].clip), (AirKind::Thunder, 350));
        close(e[1].volume, 0.6539111578837038);
        close(e[2].t, 13.79214465927296);
        assert_eq!(e[2].clip, 349);
        close(e[3].pitch, 0.4561536735482514);
        let w = deadlands_air_events(595.0, 612.0);
        assert_eq!(w.len(), 2);
        close(w[0].t, 600.3926715347916);
        close(w[1].t, 603.0493797796174);
    }

    #[test]
    fn gains_and_sources_match_the_js() {
        close(air_wind_gain(0.0), 0.24749999999999997);
        close(air_wind_gain(123.4), 0.28180458170948025);
        close(air_wind_gain(-7.0), 0.19528760049316557);
        let p = air_source_at([1.0, 2.0, 3.0], 0.7, 6.0);
        close(p[0], 9.374829934089984);
        close(p[1], 8.0);
        close(p[2], -6.94294843469835);
    }

    #[test]
    fn driver_plays_only_a_short_gap_and_stops_clean() {
        let mut a = DeadlandsAir::default();
        let ear = [0.0; 3];
        let first = a.frame(0.0, ear, &[[1.0, 0.0, 1.0], [2.0, 0.0, 2.0]]);
        assert_eq!(first.len(), 4);
        let next = a.frame(4.0, ear, &[[1.0, 0.0, 1.0]]);
        // two beds, one brazier, the other's bed dropped, the plop at 0.39 and thunder at 3.05 out of the gap's window
        assert!(next.iter().any(|c| matches!(c, Cue::SetBed3d { clip: None, .. })));
        // a long gap plays nothing
        let long = a.frame(30.0, ear, &[]);
        assert!(!long.iter().any(|c| matches!(c, Cue::Play3d { .. })));
        let s = a.stop();
        assert_eq!(s.last(), Some(&Cue::FadeFar(AIR_FAR)));
        assert!(a.stop().is_empty());
    }
}
