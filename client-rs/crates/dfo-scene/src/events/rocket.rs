//! The Rocket's show (`src/world/rocketEvent.js`): its cycle on the shared clock, the mounds round the eye and their
//! jets, and the horses crossing the sky with their farts' clouds.

use super::m::{self, sin};
use super::{clamp01, lerp, seed_of, seeded_rng, sky_dir, smooth, stage_seed, Weight, V3};
use crate::makers::js::{hypot, PI};

pub const ROCKET_EVENT: &str = "rocket";
pub const ROCKET_FADE_S: f64 = 4.0;

/// One cycle's phases and their real seconds; it wraps while the event stands.
pub const ROCKET_PHASES: [(&str, f64); 5] =
    [("rise", 6.0), ("erupt", 54.0), ("lull", 12.0), ("frenzy", 45.0), ("ebb", 8.0)];
pub const ROCKET_CYCLE_S: f64 = 125.0;
pub const ROCKET_JET_RAMP_S: f64 = 3.0;
pub const ROCKET_SUBSIDE_S: f64 = 6.0;
pub const ROCKET_BROWN_S: f64 = 4.0;
pub const ROCKET_BROWN_W: f64 = 0.3;
pub const ROCKET_FRENZY_RAMP_S: f64 = 2.0;
pub const ROCKET_FRENZY_JET: f64 = 2.6;

pub const ROCKET_MOUND_CELL_M: f64 = 22.0;
pub const ROCKET_MOUND_CHANCE: f64 = 0.42;
pub const ROCKET_MOUND_REACH_M: f64 = 150.0;
pub const ROCKET_MOUND_R_M: [f64; 2] = [1.6, 3.2];
pub const ROCKET_MOUND_H_M: [f64; 2] = [1.2, 2.4];
pub const ROCKET_JET_H_M: [f64; 2] = [10.0, 20.0];
pub const ROCKET_JET_FLIGHT_S: [f64; 2] = [2.2, 3.4];
pub const ROCKET_JET_CHUNKS: u32 = 28;

pub const ROCKET_SKY_R: f64 = 900.0;
pub const ROCKET_HORSE_SWEEP: f64 = 2.6;
pub const ROCKET_HORSE_ELEV_DEG: [f64; 2] = [16.0, 40.0];
/// The great horse: when it sets out, its crossing's seconds, its length.
pub const ROCKET_GREAT: [f64; 3] = [14.0, 16.0, 210.0];
/// Its foals: the first's start, how many, the seconds between, a crossing, a foal's length.
pub const ROCKET_FOALS_AT: f64 = 30.0;
pub const ROCKET_FOALS_N: u32 = 6;
pub const ROCKET_FOALS_EVERY: f64 = 2.2;
pub const ROCKET_FOALS_S: f64 = 12.0;
pub const ROCKET_FOALS_LEN: f64 = 75.0;
/// The frenzy's herd: one this often, crossing in s[0]..s[1] seconds, len[0]..len[1] long.
pub const ROCKET_HERD_EVERY: f64 = 1.1;
pub const ROCKET_HERD_S: [f64; 2] = [8.0, 13.0];
pub const ROCKET_HERD_LEN: [f64; 2] = [60.0, 180.0];
pub const ROCKET_HORSE_GIRTH: f64 = 1.7;
pub const ROCKET_HORSE_LEGS: f64 = 0.6;
pub const ROCKET_PUFF_S: f64 = 3.5;
pub const ROCKET_PUFFS: u32 = 3;
pub const ROCKET_COATS: [V3; 6] = [
    [0.45, 0.27, 0.13],
    [0.66, 0.36, 0.16],
    [0.93, 0.91, 0.87],
    [0.16, 0.13, 0.11],
    [0.88, 0.72, 0.42],
    [0.58, 0.56, 0.54],
];
pub const ROCKET_MANES: [V3; 6] =
    [[0.1, 0.07, 0.05], [0.42, 0.2, 0.08], [0.7, 0.66, 0.6], [0.05, 0.04, 0.04], [0.98, 0.94, 0.8], [0.3, 0.29, 0.28]];
pub const ROCKET_POOP: V3 = [0.36, 0.22, 0.1];
pub const ROCKET_POOP_DARK: V3 = [0.19, 0.11, 0.05];
pub const ROCKET_POOP_SHINE: V3 = [0.66, 0.48, 0.3];
pub const ROCKET_MOUND: V3 = [0.4, 0.28, 0.16];
pub const ROCKET_MOUND_TOP: V3 = [0.29, 0.17, 0.07];
pub const ROCKET_GAS: V3 = [0.66, 0.7, 0.32];
pub const ROCKET_GAS_EDGE: V3 = [0.52, 0.46, 0.24];
pub const ROCKET_FRENZY_ZENITH: V3 = [0.23, 0.13, 0.05];
pub const ROCKET_FRENZY_HORIZON: V3 = [0.56, 0.38, 0.18];
pub const ROCKET_FRENZY_SWIRL: V3 = [0.42, 0.26, 0.1];
pub const ROCKET_WASH: f64 = 0.12;
pub const ROCKET_RAIN_N: u32 = 900;
pub const ROCKET_RAIN_SPAN_M: f64 = 140.0;
pub const ROCKET_RAIN_TOP_M: f64 = 60.0;
pub const ROCKET_RAIN_SPEED: [f64; 2] = [14.0, 22.0];

/// The cues (keys of the lines the text core says) and the second of the cycle each is said.
pub const ROCKET_CUES: [(&str, f64); 7] = [
    ("rise", 0.0),
    ("erupt", 6.0),
    ("great", ROCKET_GREAT[0]),
    ("foals", ROCKET_FOALS_AT),
    ("lull", 60.0),
    ("frenzy", 72.0),
    ("ebb", 117.0),
];

const SEED0: u32 = 0x70c4e7;

/// The event's weight and owed cue (createRocket); its frames are never done.
pub fn create_rocket() -> Weight {
    Weight::new(ROCKET_FADE_S)
}

/// The cycle at a second (rocketPhase).
#[derive(Clone, Debug, PartialEq)]
pub struct Phase {
    pub cycle: f64,
    pub t: f64,
    pub index: usize,
    pub phase: &'static str,
    pub rise: f64,
    pub jet: f64,
    pub frenzy: f64,
}

/// The cycle `since_s` real seconds after the stage, wrapping; a time before it is its first moment.
pub fn rocket_phase(since_s: f64) -> Phase {
    let since = if since_s.is_finite() && since_s > 0.0 { since_s } else { 0.0 };
    let cycle = (since / ROCKET_CYCLE_S).floor();
    let t = since - cycle * ROCKET_CYCLE_S;
    let (mut start, mut index) = (0.0, 0);
    while index < ROCKET_PHASES.len() - 1 && t >= start + ROCKET_PHASES[index].1 {
        start += ROCKET_PHASES[index].1;
        index += 1;
    }
    let (phase, s) = ROCKET_PHASES[index];
    let into = t - start;
    let (mut rise, mut jet, mut frenzy) = (1.0, 0.0, 0.0);
    match phase {
        "rise" => rise = smooth(into / s),
        "erupt" => jet = smooth(into / ROCKET_JET_RAMP_S),
        "lull" => {
            jet = 1.0 - smooth(into / ROCKET_SUBSIDE_S);
            frenzy = ROCKET_BROWN_W * smooth((into - (s - ROCKET_BROWN_S)) / ROCKET_BROWN_S);
        }
        "frenzy" => {
            jet = 1.0;
            frenzy = lerp(ROCKET_BROWN_W, 1.0, smooth(into / ROCKET_FRENZY_RAMP_S));
        }
        _ => {
            rise = 1.0 - smooth(into / s);
            jet = 1.0 - smooth(into / ROCKET_JET_RAMP_S);
            frenzy = 1.0 - smooth(into / (s * 0.75));
        }
    }
    Phase { cycle, t, index, phase, rise, jet, frenzy }
}

/// The newest cue's index at `t` seconds into the cycle.
pub fn rocket_cue(t: f64) -> usize {
    let mut c = 0;
    while c < ROCKET_CUES.len() - 1 && t >= ROCKET_CUES[c + 1].1 {
        c += 1;
    }
    c
}

/// How tall a mound's jet stands at the cycle's `jet` and `frenzy`.
pub fn rocket_jet_scale(jet: f64, frenzy: f64) -> f64 {
    clamp01(jet) * (1.0 + (ROCKET_FRENZY_JET - 1.0) * clamp01(frenzy))
}

/// A mound: anchored x and z, its size, its jet's height and a chunk's flight, its surges' rate.
#[derive(Clone, Debug, PartialEq)]
pub struct Mound {
    pub x: f64,
    pub z: f64,
    pub seed: u32,
    pub r: f64,
    pub h: f64,
    pub jet_h: f64,
    pub flight: f64,
    pub pulse: f64,
}

/// The mounds round an anchored point of the world's own grid; two players at one place read the same list.
pub fn rocket_mounds(ax: f64, az: f64) -> Vec<Mound> {
    let mut out = Vec::new();
    if !ax.is_finite() || !az.is_finite() {
        return out;
    }
    let c = ROCKET_MOUND_CELL_M;
    let n = (ROCKET_MOUND_REACH_M / c).ceil() as i64;
    let (cx0, cz0) = ((ax / c).floor(), (az / c).floor());
    for dz in -n..=n {
        for dx in -n..=n {
            let (cx, cz) = (cx0 + dx as f64, cz0 + dz as f64);
            let seed = seed_of(SEED0, &[cx, cz]);
            let mut r = seeded_rng(seed);
            if r() >= ROCKET_MOUND_CHANCE {
                continue;
            }
            let x = (cx + 0.15 + 0.7 * r()) * c;
            let z = (cz + 0.15 + 0.7 * r()) * c;
            if hypot(&[x - ax, z - az]) > ROCKET_MOUND_REACH_M {
                continue;
            }
            let r_ = lerp(ROCKET_MOUND_R_M[0], ROCKET_MOUND_R_M[1], r());
            let h = lerp(ROCKET_MOUND_H_M[0], ROCKET_MOUND_H_M[1], r());
            let jet_h = lerp(ROCKET_JET_H_M[0], ROCKET_JET_H_M[1], r());
            let flight = lerp(ROCKET_JET_FLIGHT_S[0], ROCKET_JET_FLIGHT_S[1], r());
            let pulse = 0.35 + 0.5 * r();
            out.push(Mound { x, z, seed, r: r_, h, jet_h, flight, pulse });
        }
    }
    out
}

/// Which horse a flight is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Great,
    Foal,
    Herd,
}

/// A horse's crossing of one cycle.
#[derive(Clone, Debug, PartialEq)]
pub struct Flight {
    pub kind: Kind,
    pub start: f64,
    pub s: f64,
    pub bearing: f64,
    pub sweep: f64,
    pub elev: f64,
    pub len: f64,
    pub coat: usize,
    pub seed: u32,
    pub farts: Vec<f64>,
}

fn farts_of(s: f64, every: f64, seed: u32) -> Vec<f64> {
    let mut f = seeded_rng(seed);
    let mut out = Vec::new();
    let mut x = every * (0.3 + 0.5 * f());
    while x < s {
        out.push(x);
        x += every * (0.75 + 0.5 * f());
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn flight(
    kind: Kind,
    start: f64,
    s: f64,
    bearing: f64,
    sweep: f64,
    elev: f64,
    len: f64,
    coat: usize,
    seed: u32,
) -> Flight {
    let every = match kind {
        Kind::Great => 0.9,
        Kind::Foal => 0.7,
        Kind::Herd => 0.6,
    };
    Flight { kind, start, s, bearing, sweep, elev, len, coat, seed, farts: farts_of(s, every, seed) }
}

/// The horses of one cycle: the great horse, its foals on its way, the frenzy's herd any way. Seeded by the stage's
/// moment and the cycle, so every client reads the same sky.
pub fn rocket_flights(at: f64, cycle: f64) -> Vec<Flight> {
    let base = seed_of(SEED0, &[stage_seed(at), cycle]);
    let mut r = seeded_rng(base);
    let [e0, e1] = ROCKET_HORSE_ELEV_DEG;
    let elev_of = |k: f64| ((e0 + (e1 - e0) * k) * PI) / 180.0;
    let coats = ROCKET_COATS.len() as f64;
    let mut out = Vec::new();
    let way = r() * 2.0 * PI;
    let dir = if r() < 0.5 { -1.0 } else { 1.0 };
    let high = r();
    let coat = (r() * coats).floor() as usize;
    let [g_at, g_s, g_len] = ROCKET_GREAT;
    let great_seed = seed_of(SEED0, &[base as f64, 1.0]);
    out.push(flight(
        Kind::Great,
        g_at,
        g_s,
        way,
        dir * ROCKET_HORSE_SWEEP,
        elev_of(0.35 + 0.4 * high),
        g_len,
        coat,
        great_seed,
    ));
    for i in 0..ROCKET_FOALS_N {
        let seed = seed_of(SEED0, &[base as f64, 100.0 + i as f64]);
        let mut f = seeded_rng(seed);
        let bearing = way + (f() - 0.5) * 0.3;
        let elev = elev_of(clamp01(0.15 + 0.7 * f()));
        let len = ROCKET_FOALS_LEN * (0.85 + 0.3 * f());
        let coat = (f() * coats).floor() as usize;
        let start = ROCKET_FOALS_AT + i as f64 * ROCKET_FOALS_EVERY;
        out.push(flight(Kind::Foal, start, ROCKET_FOALS_S, bearing, dir * ROCKET_HORSE_SWEEP, elev, len, coat, seed));
    }
    let frenzy_at: f64 = dfo_js::sum(ROCKET_PHASES[..3].iter().map(|p| p.1));
    let frenzy_s = ROCKET_PHASES[3].1;
    let (mut i, mut start) = (0, frenzy_at + 0.5);
    while start < frenzy_at + frenzy_s {
        let seed = seed_of(SEED0, &[base as f64, 1000.0 + i as f64]);
        let mut f = seeded_rng(seed);
        let s = lerp(ROCKET_HERD_S[0], ROCKET_HERD_S[1], f());
        let bearing = f() * 2.0 * PI;
        let side = if f() < 0.5 { -1.0 } else { 1.0 };
        let sweep = side * ROCKET_HORSE_SWEEP * (0.7 + 0.4 * f());
        let elev = elev_of(f());
        let len = lerp(ROCKET_HERD_LEN[0], ROCKET_HERD_LEN[1], f());
        let coat = (f() * coats).floor() as usize;
        out.push(flight(Kind::Herd, start, s, bearing, sweep, elev, len, coat, seed));
        i += 1;
        start += ROCKET_HERD_EVERY;
    }
    out
}

/// A horse `k` through its crossing: [dir from the eye, forward, rump].
pub fn rocket_horse_at(f: &Flight, k: f64) -> [V3; 3] {
    let at = |q: f64| {
        let e = f.elev + 0.1 * sin(PI * q) + 0.035 * sin(q * 19.0 + (f.seed % 7) as f64);
        sky_dir(f.bearing + f.sweep * q, e)
    };
    let (dir, a, b) = (at(k), at(k - 0.004), at(k + 0.004));
    let forward = super::unit3([b[0] - a[0], b[1] - a[1], b[2] - a[2]]);
    let back = (f.len * 0.33) / ROCKET_SKY_R;
    let rump = super::unit3([dir[0] - forward[0] * back, dir[1] - forward[1] * back, dir[2] - forward[2] * back]);
    [dir, forward, rump]
}

/// A horse in flight: its place, its way, its length, its coat and its gallop's clock.
#[derive(Clone, Debug, PartialEq)]
pub struct Horse {
    pub at: V3,
    pub forward: V3,
    pub len: f64,
    pub coat: usize,
    pub gallop: f64,
}

/// A fart's cloud still hanging: its place, its size and its fade.
#[derive(Clone, Debug, PartialEq)]
pub struct GasPuff {
    pub at: V3,
    pub size: f64,
    pub fade: f64,
}

/// The sky at `t` seconds into the cycle round the eye: the horses in flight and the farts' clouds.
pub fn rocket_sky(flights: &[Flight], t: f64, eye: V3) -> (Vec<Horse>, Vec<GasPuff>) {
    let (mut horses, mut puffs) = (Vec::new(), Vec::new());
    let r = ROCKET_SKY_R;
    let place = |d: V3| [eye[0] + d[0] * r, eye[1] + d[1] * r, eye[2] + d[2] * r];
    for f in flights {
        let since = t - f.start;
        if since < 0.0 || since > f.s + ROCKET_PUFF_S {
            continue;
        }
        if since <= f.s {
            let [dir, forward, _] = rocket_horse_at(f, since / f.s);
            let pace = if f.kind == Kind::Great { 2.2 } else { 3.4 };
            let gallop = since * pace + (f.seed % 13) as f64;
            horses.push(Horse { at: place(dir), forward, len: f.len, coat: f.coat, gallop });
        }
        for &ft in &f.farts {
            let age = since - ft;
            if !(0.0..=ROCKET_PUFF_S).contains(&age) {
                continue;
            }
            let [_, forward, rump] = rocket_horse_at(f, ft / f.s);
            let k = age / ROCKET_PUFF_S;
            for i in 0..ROCKET_PUFFS {
                let i = i as f64;
                let back = (f.len * (0.12 + 0.22 * i) * (0.4 + k)) / r;
                let rise = (f.len * 0.08 * k * (i + 1.0)) / r;
                let d = [rump[0] - forward[0] * back, rump[1] - forward[1] * back + rise, rump[2] - forward[2] * back];
                puffs.push(GasPuff {
                    at: place(d),
                    size: f.len * (0.16 + 0.07 * i) * (0.5 + 1.1 * k.sqrt()),
                    fade: m::pow(1.0 - k, 1.4),
                });
            }
        }
    }
    (horses, puffs)
}
