//! The Rocket's host, its heard side (src/scenes/rocketHost.js): the sky's neighs and farts since the last frame, the
//! frenzy's farts held to a budget, a mound's splash near the traveller while the jets are up, the earth's rumble on
//! the rise and the frenzy, and the made fart (src/world/rocketEvent.js rocketSounds and rocketFartSamples, which the host
//! alone reads). The show itself is dfo-scene's `events::rocket`; what its drawn side hands dfo-render's `rocket` pass
//! is [`rocket_look`], [`placed_mounds`] and [`rocket_show`].
#![allow(clippy::neg_cmp_op_on_partial_ord)] // the JS's NaN reads: a NaN fails every test

use dfo_audio::cues::{Clip, Cue, Opts3d};
use dfo_audio::ears::{ANIMAL_HORSE, SPLASH_LARGE};
use dfo_render::rocket::{rocket_light, RocketHorse, RocketLook, RocketMound, RocketPuff, RocketShow};
use dfo_scene::events::rocket::{rocket_horse_at, Flight, Kind, ROCKET_MOUND_CELL_M};
use dfo_scene::events::{lerp, seed_of, seeded_rng, V3};

pub const ROCKET_FART_KEYS: [&str; 3] = ["rocket:fart0", "rocket:fart1", "rocket:fart2"];
pub const ROCKET_REGROUND_S: f64 = 2.0;
pub const ROCKET_FARTS_HZ: f64 = 8.0;
pub const ROCKET_SPLASH_EVERY_S: [f64; 2] = [0.6, 0.25];
pub const ROCKET_SPLASH_NEAR_M: f64 = 45.0;
pub const ROCKET_SKY_EAR_M: f64 = 50.0;
pub const ROCKET_FART_RATE: u32 = 22050;

/// A fart's make: seconds, its pitch from f0 to f1, its wobble and its flutter.
struct Variant {
    s: f64,
    f0: f64,
    f1: f64,
    wobble: f64,
    flutter: f64,
}
const VARIANTS: [Variant; 3] = [
    Variant { s: 0.55, f0: 150.0, f1: 210.0, wobble: 0.22, flutter: 26.0 },
    Variant { s: 1.1, f0: 62.0, f1: 48.0, wobble: 0.3, flutter: 17.0 },
    Variant { s: 0.8, f0: 95.0, f1: 75.0, wobble: 0.45, flutter: 34.0 },
];

/// rocketFartSamples: variant `v`'s made fart, mono at ROCKET_FART_RATE, peaking at 0.9.
pub fn rocket_fart_samples(v: i32) -> Vec<f32> {
    let i = v.rem_euclid(3) as usize;
    let p = &VARIANTS[i];
    let n = (p.s * ROCKET_FART_RATE as f64).round() as usize;
    let mut out = vec![0f32; n];
    let mut r = seeded_rng(seed_of(0x70c4e7, &[0xfa27 as f64, i as f64]));
    let (mut phase, mut lp1, mut lp2, mut jitter, mut peak) = (0f64, 0f64, 0f64, 0f64, 0f64);
    let tau = 2.0 * std::f64::consts::PI;
    for (j, o) in out.iter_mut().enumerate() {
        let k = j as f64 / n as f64;
        if j % 64 == 0 {
            jitter = jitter * 0.6 + (r() - 0.5) * 0.4;
        }
        let f = lerp(p.f0, p.f1, k) * (1.0 + p.wobble * (tau * 7.0 * k + 4.0 * k * k).sin() * 0.5 + p.wobble * jitter);
        phase += f / ROCKET_FART_RATE as f64;
        phase -= phase.floor();
        let pulse = if phase < 0.32 { 1.0 - phase / 0.16 } else { -0.45 };
        let flutter = 0.55 + 0.45 * (tau * p.flutter * k * p.s + 3.0 * jitter).sin();
        let env = (k / 0.04).min(1.0) * (1.0 - k).powf(0.8);
        let x = (pulse * flutter + (r() - 0.5) * 0.35) * env;
        lp1 += 0.16 * (x - lp1);
        lp2 += 0.16 * (lp1 - lp2);
        *o = lp2 as f32;
        peak = peak.max(lp2.abs());
    }
    if peak > 0.0 {
        for o in &mut out {
            *o = (*o as f64 * (0.9 / peak)) as f32;
        }
    }
    out
}

/// A sound of the sky in rocketSounds: a neigh or a fart, whose horse, the way to it, its seed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkySound {
    pub fart: bool,
    pub who: Kind,
    pub dir: V3,
    pub seed: u32,
}

/// rocketSounds: the neighs (as a horse sets out, the great one again at its middle) and farts in (from, to].
pub fn rocket_sounds(flights: &[Flight], from: f64, to: f64) -> Vec<SkySound> {
    let mut out = Vec::new();
    if !(to > from) {
        return out;
    }
    let inside = |t: f64| t > from && t <= to;
    for f in flights {
        let neighs: &[f64] = if f.kind == Kind::Great { &[0.0, f.s * 0.5] } else { &[0.0] };
        for &n in neighs {
            if inside(f.start + n) {
                out.push(SkySound { fart: false, who: f.kind, dir: rocket_horse_at(f, n / f.s)[0], seed: f.seed });
            }
        }
        for &ft in &f.farts {
            if inside(f.start + ft) {
                let seed = f.seed.wrapping_add((ft * 1000.0).round() as u32);
                out.push(SkySound { fart: true, who: f.kind, dir: rocket_horse_at(f, ft / f.s)[2], seed });
            }
        }
    }
    out
}

/// VOICE: a horse kind's neigh pitch and loudness, its farts' pitch, loudness and variant.
struct Voice {
    neigh: [f64; 2],
    nv: f64,
    fart: [f64; 2],
    fv: f64,
    kind: usize,
}
fn voice(k: Kind) -> Voice {
    match k {
        Kind::Great => Voice { neigh: [0.78, 0.82], nv: 1.8, fart: [0.55, 0.7], fv: 1.6, kind: 1 },
        Kind::Foal => Voice { neigh: [1.5, 1.9], nv: 1.1, fart: [1.4, 2.0], fv: 1.0, kind: 0 },
        Kind::Herd => Voice { neigh: [0.85, 1.8], nv: 0.9, fart: [0.7, 1.9], fv: 0.65, kind: 2 },
    }
}

/// A made fart at `pos`. The app registers [`rocket_fart_samples`] under its key before it plays.
pub fn fart_cue(v: usize, pos: V3, volume: f64, pitch: f64) -> Cue {
    let opts = Opts3d {
        ref_distance: Some(ROCKET_SKY_EAR_M),
        max_distance: Some(2000.0),
        pitch: Some(pitch),
        ..Default::default()
    };
    Cue::Play3d { clip: Clip::Key(ROCKET_FART_KEYS[v].to_string()), pos, volume, opts }
}

/// The earth's rumble on the show's `rise` and `frenzy` cues, under the traveller's feet.
pub fn rumble_cue(cue: &str, stand: V3) -> Option<Cue> {
    let rise = cue == "rise";
    (rise || cue == "frenzy").then(|| {
        fart_cue(1, [stand[0], stand[1] - 2.0, stand[2]], if rise { 1.4 } else { 2.2 }, if rise { 0.5 } else { 0.35 })
    })
}

/// The mounds' key: asked again when the traveller crosses a cell or the scene's origin moves (`a` anchored, `o` the
/// origin in the world).
pub fn mound_key(a: [f64; 2], o: [f64; 2]) -> String {
    let c = ROCKET_MOUND_CELL_M;
    format!("{},{},{},{}", (a[0] / c).floor(), (a[1] / c).floor(), o[0].round(), o[1].round())
}

/// The host's ears between frames: the fart budget, the splash's wait and the cycle's second last heard.
#[derive(Clone, Debug)]
pub struct RocketEars {
    budget: f64,
    splash_in: f64,
    pub last_t: Option<f64>,
}
impl Default for RocketEars {
    fn default() -> Self {
        Self { budget: ROCKET_FARTS_HZ, splash_in: 0.0, last_t: None }
    }
}

impl RocketEars {
    /// hear: the sky's sounds since the last frame, then a splash at a mound top (`tops`, each mound's x, y + h, z)
    /// near `stand` now and then while `jet` is up. `rand` is Math.random, drawn in the JS's order.
    #[allow(clippy::too_many_arguments)]
    pub fn hear(
        &mut self,
        dt: f64,
        t: f64,
        flights: &[Flight],
        stand: V3,
        jet: f64,
        frenzy: f64,
        tops: &[V3],
        rand: &mut impl FnMut() -> f64,
    ) -> Vec<Cue> {
        let mut out = Vec::new();
        self.budget = (self.budget + dt * ROCKET_FARTS_HZ).min(ROCKET_FARTS_HZ);
        let near = |d: V3| [0, 1, 2].map(|i| stand[i] + d[i] * ROCKET_SKY_EAR_M);
        let mut pick = |r: [f64; 2]| r[0] + (r[1] - r[0]) * rand();
        if let Some(last) = self.last_t.filter(|&l| t > l) {
            for s in rocket_sounds(flights, last, t) {
                let v = voice(s.who);
                if !s.fart {
                    let opts = Opts3d {
                        ref_distance: Some(ROCKET_SKY_EAR_M),
                        max_distance: Some(2000.0),
                        pitch: Some(pick(v.neigh)),
                        ..Default::default()
                    };
                    out.push(Cue::Play3d { clip: Clip::Index(ANIMAL_HORSE), pos: near(s.dir), volume: v.nv, opts });
                } else if self.budget >= 1.0 || s.who != Kind::Herd {
                    self.budget -= 1.0;
                    out.push(fart_cue(v.kind, near(s.dir), v.fv, pick(v.fart)));
                }
            }
        }
        if jet < 0.2 || tops.is_empty() {
            return out;
        }
        self.splash_in -= dt;
        if self.splash_in > 0.0 {
            return out;
        }
        self.splash_in = ROCKET_SPLASH_EVERY_S[usize::from(frenzy > 0.5)];
        let close: Vec<&V3> =
            tops.iter().filter(|m| (m[0] - stand[0]).hypot(m[2] - stand[2]) < ROCKET_SPLASH_NEAR_M).collect();
        if close.is_empty() {
            return out;
        }
        let at = *close[(pick([0.0, 1.0]) * close.len() as f64).floor() as usize];
        let opts = Opts3d {
            ref_distance: Some(6.0),
            max_distance: Some(90.0),
            pitch: Some(pick([0.45, 0.65])),
            ..Default::default()
        };
        out.push(Cue::Play3d { clip: Clip::Index(SPLASH_LARGE), pos: at, volume: 1.1, opts });
        if pick([0.0, 1.0]) < 0.5 {
            out.push(fart_cue(2, at, 0.8, pick([0.8, 1.3])));
        }
        out
    }
}

/// The event's tables as dfo-render's rocket pass writes them into its shaders (src/render/rocketPass.js's generated colours).
pub fn rocket_look() -> RocketLook {
    use dfo_scene::events::rocket as r;
    RocketLook {
        poop: r::ROCKET_POOP,
        poop_dark: r::ROCKET_POOP_DARK,
        poop_shine: r::ROCKET_POOP_SHINE,
        mound: r::ROCKET_MOUND,
        mound_top: r::ROCKET_MOUND_TOP,
        gas: r::ROCKET_GAS,
        gas_edge: r::ROCKET_GAS_EDGE,
        frenzy_zenith: r::ROCKET_FRENZY_ZENITH,
        frenzy_horizon: r::ROCKET_FRENZY_HORIZON,
        frenzy_swirl: r::ROCKET_FRENZY_SWIRL,
        wash: r::ROCKET_WASH,
        coats: r::ROCKET_COATS.to_vec(),
        manes: r::ROCKET_MANES.to_vec(),
        rain_span_m: r::ROCKET_RAIN_SPAN_M,
        rain_top_m: r::ROCKET_RAIN_TOP_M,
        horse_girth: r::ROCKET_HORSE_GIRTH,
        horse_legs: r::ROCKET_HORSE_LEGS,
    }
}

/// placeMounds: the mounds round the anchored traveller (`rocket_mounds(ax, az)`, the world's own grid) brought into
/// the scene (`o`, where the scene's origin stands in the world) and stood on `ground` (the traveller's height `stand_y`
/// where none is streamed).
pub fn placed_mounds(
    mounds: &[dfo_scene::events::rocket::Mound],
    o: [f64; 2],
    stand_y: f64,
    ground: &dyn Fn(f64, f64) -> Option<f64>,
) -> Vec<RocketMound> {
    mounds
        .iter()
        .map(|m| {
            let (x, z) = (m.x - o[0], m.z - o[1]);
            let y = ground(x, z).filter(|h| h.is_finite()).unwrap_or(stand_y);
            RocketMound {
                at: [x as f32, y as f32, z as f32],
                r: m.r as f32,
                h: m.h as f32,
                jet_h: m.jet_h as f32,
                flight: m.flight as f32,
                pulse: m.pulse as f32,
                seed: m.seed,
            }
        })
        .collect()
}

/// src/scenes/rocketHost.js draw: the frame's show for dfo-render's rocket pass. `t` the cycle's second, `rise`, `jet` (already
/// rocketJetScale's) and `frenzy` weighted by the show's weight, `since` the seconds since the show began (the pass's
/// clock), the sky's horses and clouds round the camera's `eye`, `light` the frame's ambient and sun scale.
#[allow(clippy::too_many_arguments)]
pub fn rocket_show(
    flights: &[Flight],
    t: f64,
    rise: f64,
    jet: f64,
    frenzy: f64,
    since: f64,
    eye: V3,
    light: ([f32; 3], f32),
) -> RocketShow {
    let (horses, puffs) = dfo_scene::events::rocket::rocket_sky(flights, t, eye);
    let f3 = |v: V3| v.map(|x| x as f32);
    RocketShow {
        rise: rise as f32,
        jet: jet as f32,
        frenzy: frenzy as f32,
        horses: horses
            .iter()
            .map(|h| RocketHorse {
                at: f3(h.at),
                forward: f3(h.forward),
                len: h.len as f32,
                coat: h.coat as u32,
                gallop: h.gallop as f32,
            })
            .collect(),
        puffs: puffs.iter().map(|p| RocketPuff { at: f3(p.at), size: p.size as f32, fade: p.fade as f32 }).collect(),
        seconds: since.max(0.0),
        light: rocket_light(light.0, light.1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_scene::events::rocket::rocket_flights;

    #[test]
    fn the_show_and_its_mounds_for_the_pass() {
        let look = rocket_look();
        assert_eq!((look.coats.len(), look.manes.len()), (6, 6));
        let ms = dfo_scene::events::rocket::rocket_mounds(100.0, 100.0);
        assert!(!ms.is_empty());
        let placed = placed_mounds(&ms, [50.0, 50.0], 3.0, &|x, _| (x > 60.0).then_some(7.0));
        for (m, p) in ms.iter().zip(&placed) {
            assert_eq!(p.at[0], (m.x - 50.0) as f32);
            assert_eq!(p.at[1], if m.x - 50.0 > 60.0 { 7.0 } else { 3.0 });
        }
        let fl = rocket_flights(1_000_000.0, 0.0);
        let show = rocket_show(&fl, 60.0, 1.0, 1.0, 0.0, 60.0, [0.0; 3], ([0.0; 3], 0.0));
        let (h, p) = dfo_scene::events::rocket::rocket_sky(&fl, 60.0, [0.0; 3]);
        assert_eq!((show.horses.len(), show.puffs.len()), (h.len(), p.len()));
        assert_eq!(show.light, 0.35);
    }

    // Pinned from a Node run of src/world/rocketEvent.js.
    #[test]
    fn fart_and_sounds_match_the_js() {
        let f = rocket_fart_samples(0);
        assert_eq!(f.len(), 12128);
        assert_eq!(rocket_fart_samples(4).len(), 24255);
        assert_eq!(crate::events::fnv_f32(&rocket_fart_samples(2)), 2573380331);
        let fl = rocket_flights(1_000_000.0, 0.0);
        let s = rocket_sounds(&fl, 0.0, 125.0);
        assert_eq!((s.len(), s.iter().filter(|x| x.fart).count()), (887, 838));
        assert!((s[0].dir[0] + 0.5090511497393954).abs() < 1e-12 && s[0].seed == 2317718895 && !s[0].fart);
        assert!(rocket_sounds(&fl, 5.0, 5.0).is_empty());
    }

    #[test]
    fn ears_budget_and_splash() {
        let fl = rocket_flights(1_000_000.0, 0.0);
        let mut e = RocketEars::default();
        let mut r = || 0.25;
        assert!(e.hear(0.1, 1.0, &fl, [0.0; 3], 1.0, 0.0, &[], &mut r).is_empty());
        e.last_t = Some(0.0);
        let tops = [[10.0, 2.0, 0.0], [100.0, 2.0, 0.0]];
        let c = e.hear(0.1, 0.0001, &fl, [0.0; 3], 1.0, 0.0, &tops, &mut r);
        assert_eq!(c.len(), 2);
        assert!(matches!(&c[0], Cue::Play3d { clip: Clip::Index(SPLASH_LARGE), pos, .. } if *pos == [10.0, 2.0, 0.0]));
        assert!(e.hear(0.1, 0.0002, &fl, [0.0; 3], 1.0, 0.0, &tops, &mut r).is_empty());
        assert!(rumble_cue("rise", [0.0; 3]).is_some() && rumble_cue("fall", [0.0; 3]).is_none());
        assert_eq!(mound_key([23.0, -1.0], [0.4, 0.6]), "1,-1,0,1");
    }
}
