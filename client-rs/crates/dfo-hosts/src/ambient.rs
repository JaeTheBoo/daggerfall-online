//! The creatures round the player (src/scenes/ambientLifeHost.js, src/systems/ambientLife/ambientCast.js and src/systems/ambientLife/ambientBody.js):
//! who stands now by the hour, the weather, the climate, a town and a coast, and the sixteen floats an instance
//! carries to the instanced pass. They are the open world's on the enhanced lane: the hosts build none indoors.
//!
//! The birds' flight and the ground's runners (src/systems/ambientLife/ambientFlight.js, src/systems/ambientLife/ambientGround.js) step in
//! [`ambient_motion`](crate::ambient_motion).

use crate::clock::{hour_of, is_night, DUSK_HOUR};
use crate::weather::{ambience_for_exterior, fall_for_weather, Ambience, Fall, Weather};

/// src/scenes/ambientLifeHost.js AL_CAST_EVERY_S: game seconds between two reads of who stands.
pub const AL_CAST_EVERY_S: f64 = 0.5;
/// src/systems/ambientLife/ambientBody.js AL_INSTANCE_FLOATS: x, y, z, scale | yaw, pitch, bank, phase | spread, amp, kind, glow | r, g, b, lift.
pub const AL_INSTANCE_FLOATS: usize = 16;
/// src/systems/ambientLife/ambientBody.js AL_MAX_INSTANCES: the most the pass draws at once.
pub const AL_MAX_INSTANCES: usize = 320;
/// src/systems/ambientLife/ambientBody.js AL_REACH and AL_EDGE: a creature fades out over the last AL_EDGE metres before its reach.
pub const AL_REACH: f64 = 85.0;
pub const AL_EDGE: f64 = 15.0;

/// src/systems/ambientLife/ambientCast.js AL_SHAPE: how the pass builds a kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Wing = 0,
    Ground = 1,
    Glow = 2,
}

/// src/systems/ambientLife/ambientCast.js AL_KINDS, by id. `a` and `b` are its body in metres, `colors` the backs it may wear, `lift` its
/// underside's pale, `speed` metres a second, `flush` how near the player comes before it goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Sparrow,
    Starling,
    Crow,
    Pigeon,
    Gull,
    Parrot,
    Hawk,
    Vulture,
    Bat,
    Butterfly,
    Rat,
    Lizard,
    Squirrel,
    Crab,
    Firefly,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KindLook {
    pub shape: Shape,
    pub a: [f32; 4],
    pub b: [f32; 4],
    pub colors: &'static [[f32; 3]],
    pub lift: f32,
    pub flap_hz: f32,
    pub speed: f32,
    pub flush: f32,
}

#[allow(clippy::too_many_arguments)]
const fn look(
    shape: Shape,
    a: [f32; 4],
    b: [f32; 4],
    colors: &'static [[f32; 3]],
    lift: f32,
    flap_hz: f32,
    speed: f32,
    flush: f32,
) -> KindLook {
    KindLook { shape, a, b, colors, lift, flap_hz, speed, flush }
}

impl Kind {
    /// The kind's id, the pass's table index.
    pub fn id(self) -> u32 {
        self as u32
    }

    pub fn look(self) -> KindLook {
        use Shape::*;
        match self {
            Kind::Sparrow => look(
                Wing,
                [0.15, 0.15, 0.08, 0.07],
                [0.07, 0.035, 0.03, 0.12],
                &[[0.36, 0.27, 0.18], [0.30, 0.24, 0.17], [0.42, 0.33, 0.22]],
                0.4,
                13.0,
                7.0,
                9.0,
            ),
            Kind::Starling => look(
                Wing,
                [0.2, 0.2, 0.1, 0.08],
                [0.06, 0.04, 0.05, 0.08],
                &[[0.1, 0.1, 0.11], [0.13, 0.12, 0.14]],
                0.1,
                10.0,
                10.0,
                14.0,
            ),
            Kind::Crow => look(
                Wing,
                [0.45, 0.42, 0.2, 0.17],
                [0.14, 0.08, 0.06, 0.1],
                &[[0.06, 0.06, 0.07], [0.09, 0.08, 0.09]],
                0.04,
                4.5,
                8.0,
                14.0,
            ),
            Kind::Pigeon => look(
                Wing,
                [0.33, 0.3, 0.15, 0.12],
                [0.1, 0.06, 0.05, 0.12],
                &[[0.46, 0.47, 0.52], [0.38, 0.39, 0.44], [0.55, 0.53, 0.52]],
                0.25,
                7.0,
                9.0,
                8.0,
            ),
            Kind::Gull => look(
                Wing,
                [0.62, 0.42, 0.18, 0.14],
                [0.1, 0.07, 0.12, 0.08],
                &[[0.72, 0.74, 0.78], [0.62, 0.64, 0.68]],
                0.7,
                3.2,
                9.0,
                12.0,
            ),
            Kind::Parrot => look(
                Wing,
                [0.3, 0.38, 0.13, 0.1],
                [0.22, 0.04, 0.06, 0.1],
                &[[0.12, 0.55, 0.2], [0.75, 0.15, 0.1], [0.15, 0.35, 0.75]],
                0.2,
                8.0,
                9.0,
                11.0,
            ),
            Kind::Hawk => look(
                Wing,
                [0.62, 0.5, 0.28, 0.24],
                [0.2, 0.09, 0.08, 0.06],
                &[[0.32, 0.22, 0.14], [0.26, 0.19, 0.13]],
                0.5,
                2.6,
                10.0,
                25.0,
            ),
            Kind::Vulture => look(
                Wing,
                [1.15, 0.7, 0.45, 0.42],
                [0.22, 0.13, 0.04, 0.1],
                &[[0.16, 0.12, 0.1], [0.2, 0.15, 0.11]],
                0.15,
                1.8,
                9.0,
                30.0,
            ),
            Kind::Bat => look(
                Wing,
                [0.2, 0.12, 0.1, 0.13],
                [0.0, 0.0, -0.02, 0.0],
                &[[0.08, 0.06, 0.06], [0.1, 0.08, 0.07]],
                0.05,
                11.0,
                7.0,
                3.0,
            ),
            Kind::Butterfly => look(
                Wing,
                [0.06, 0.03, 0.04, 0.07],
                [0.0, 0.0, -0.03, 0.2],
                &[[0.95, 0.85, 0.3], [0.95, 0.95, 0.9], [0.9, 0.5, 0.15], [0.35, 0.5, 0.95]],
                0.2,
                11.0,
                1.2,
                1.2,
            ),
            Kind::Rat => look(
                Ground,
                [0.2, 0.05, 0.07, 0.18],
                [0.008, 0.0, 0.03, 0.0],
                &[[0.27, 0.23, 0.2], [0.22, 0.2, 0.18]],
                0.2,
                0.0,
                3.4,
                4.5,
            ),
            Kind::Lizard => look(
                Ground,
                [0.17, 0.04, 0.035, 0.2],
                [0.015, -0.01, 0.06, 0.0],
                &[[0.45, 0.4, 0.24], [0.35, 0.42, 0.22], [0.5, 0.36, 0.25]],
                0.3,
                0.0,
                4.2,
                4.0,
            ),
            Kind::Squirrel => look(
                Ground,
                [0.2, 0.055, 0.09, 0.2],
                [0.06, 0.16, 0.035, 0.0],
                &[[0.48, 0.26, 0.12], [0.4, 0.37, 0.34]],
                0.45,
                0.0,
                3.8,
                5.5,
            ),
            Kind::Crab => look(
                Ground,
                [0.11, 0.09, 0.05, 0.0],
                [0.0, 0.0, 0.1, 1.0],
                &[[0.62, 0.26, 0.14], [0.5, 0.32, 0.18]],
                0.35,
                0.0,
                1.6,
                3.0,
            ),
            Kind::Firefly => {
                look(Glow, [0.05, 0.0, 0.0, 0.0], [0.0; 4], &[[1.0, 0.9, 0.38], [0.8, 1.0, 0.4]], 0.0, 0.0, 0.4, 0.0)
            }
        }
    }

    /// src/systems/ambientLife/ambientCast.js AL_FLOCK_SIZE: a flock's size range by its kind (the kinds that flock).
    pub fn flock_size(self) -> Option<[u32; 2]> {
        match self {
            Kind::Starling => Some([14, 26]),
            Kind::Crow => Some([6, 14]),
            Kind::Gull => Some([5, 10]),
            Kind::Parrot => Some([6, 12]),
            _ => None,
        }
    }
}

/// src/systems/ambientLife/ambientCast.js AmbientPalette: a climate's kinds and its multipliers; `town` its towns' roof bird.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub flock: Option<Kind>,
    pub wander: Kind,
    pub perch: Kind,
    pub soar: Option<Kind>,
    pub runner: Kind,
    pub butterflies: f64,
    pub fireflies: f64,
    pub bats: f64,
    pub town: Kind,
}

/// src/systems/ambientLife/ambientCast.js climatePalette: by MapsFile climate index (223..232, the same ten past the Bay); any other reads as
/// the woods.
pub fn climate_palette(climate: i32) -> Palette {
    use Kind::*;
    let p = |flock, wander, perch, soar, runner, butterflies, fireflies| Palette {
        flock,
        wander,
        perch,
        soar,
        runner,
        butterflies,
        fireflies,
        bats: 1.0,
        town: Pigeon,
    };
    let woods = p(Some(Starling), Sparrow, Pigeon, Some(Hawk), Squirrel, 1.0, 0.8);
    let desert = p(None, Sparrow, Crow, Some(Vulture), Lizard, 0.0, 0.0);
    match climate {
        223 => Palette { bats: 0.5, town: Gull, ..p(Some(Gull), Gull, Gull, Some(Gull), Crab, 0.0, 0.0) },
        224 | 225 => desert,
        226 => p(Some(Crow), Sparrow, Crow, Some(Hawk), Lizard, 0.4, 0.0),
        227 => Palette { town: Parrot, ..p(Some(Parrot), Parrot, Parrot, Some(Hawk), Lizard, 1.3, 1.2) },
        228 => p(Some(Crow), Sparrow, Crow, None, Rat, 0.3, 1.3),
        229 => p(Some(Starling), Sparrow, Pigeon, Some(Hawk), Lizard, 1.0, 0.6),
        230 => p(Some(Starling), Sparrow, Crow, Some(Hawk), Squirrel, 0.6, 0.4),
        232 => Palette { bats: 1.8, town: Crow, ..p(Some(Crow), Crow, Crow, None, Rat, 0.0, 0.0) },
        _ => woods,
    }
}

/// src/systems/ambientLife/ambientCast.js AL_BASE: the counts at full life, before the weather, the season and the density.
pub const AL_BASE_FLOCKS: f64 = 1.0;
pub const AL_BASE_WANDERERS: f64 = 5.0;
pub const AL_BASE_PERCHED: f64 = 8.0;
pub const AL_BASE_SOARERS: f64 = 2.0;
pub const AL_BASE_BATS: f64 = 4.0;
pub const AL_BASE_RUNNERS: f64 = 5.0;
pub const AL_BASE_BUTTERFLIES: f64 = 8.0;
pub const AL_BASE_FIREFLIES: f64 = 28.0;

/// src/systems/ambientLife/ambientCast.js AmbientCast: who stands. `roost` is night: the roofs' birds asleep and slower to go.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cast {
    pub flocks: u32,
    pub flock_kind: Option<Kind>,
    pub wanderers: u32,
    pub wander_kind: Kind,
    pub perched: u32,
    pub perch_kind: Kind,
    pub soarers: u32,
    pub soar_kind: Option<Kind>,
    pub bats: u32,
    pub runners: u32,
    pub runner_kind: Kind,
    pub butterflies: u32,
    pub fireflies: u32,
    pub roost: bool,
}

/// src/systems/ambientLife/ambientCast.js NO_CAST: nothing stands (indoors, the switch off).
pub const NO_CAST: Cast = Cast {
    flocks: 0,
    flock_kind: None,
    wanderers: 0,
    wander_kind: Kind::Sparrow,
    perched: 0,
    perch_kind: Kind::Pigeon,
    soarers: 0,
    soar_kind: None,
    bats: 0,
    runners: 0,
    runner_kind: Kind::Rat,
    butterflies: 0,
    fireflies: 0,
    roost: false,
};

/// What the cast reads (ambientCast's argument): `weather` the word the creatures read ([`wildlife_word`]),
/// `climate` the player's pixel's index, `winter` the climate season's, `town` buildings round the player, `coast`
/// water near, `density` 0..2 the player's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CastInput {
    pub minute_of_day: f64,
    pub weather: Weather,
    pub climate: i32,
    pub winter: bool,
    pub town: bool,
    pub coast: bool,
    pub density: f64,
}

/// src/systems/ambientLife/ambientCast.js ambientCast: the birds seen fly when DFU's ambience hears birds (SunnyDay), the night is the bats'
/// and the fireflies'; rain, a storm, sand or ash shelter everything that flies.
pub fn ambient_cast(f: CastInput) -> Cast {
    let night = is_night(f.minute_of_day);
    let preset = ambience_for_exterior(f.weather, night);
    let p = climate_palette(f.climate);
    let shelter = matches!(preset, Ambience::Rain | Ambience::Storm)
        || matches!(f.weather, Weather::Sandstorm | Weather::Ashfall);
    let snow = f.weather == Weather::Snow;
    let fog = f.weather == Weather::Fog;
    let d = if f.density.is_finite() { f.density.clamp(0.0, 2.0) } else { 1.0 };
    let air = if shelter {
        0.0
    } else {
        (if snow {
            0.5
        } else if fog {
            0.6
        } else {
            1.0
        }) * d
    };
    let day = preset == Ambience::SunnyDay && !shelter;
    let dusk = !shelter && hour_of(f.minute_of_day) == DUSK_HOUR - 1;
    let gulls = f.coast && !shelter && p.wander != Kind::Gull;
    let k = |on: bool, v: f64| if on { dfo_js::round(v) as u32 } else { 0 };
    Cast {
        flocks: k(day && p.flock.is_some(), AL_BASE_FLOCKS * air.min(1.0)),
        flock_kind: p.flock,
        wanderers: k(day, AL_BASE_WANDERERS * air),
        wander_kind: if gulls { Kind::Gull } else { p.wander },
        // Birds sit out a rain on the roofs, and roost there at night.
        perched: dfo_js::round(
            AL_BASE_PERCHED * if f.town { 1.5 } else { 1.0 } * if shelter || night { 0.5 } else { 1.0 } * d,
        ) as u32,
        perch_kind: if f.town {
            p.town
        } else if gulls {
            Kind::Gull
        } else {
            p.perch
        },
        soarers: k(day && (p.soar.is_some() || gulls), AL_BASE_SOARERS * air * if f.winter { 0.5 } else { 1.0 }),
        soar_kind: if gulls { Some(Kind::Gull) } else { p.soar },
        bats: k(
            night || dusk,
            AL_BASE_BATS * p.bats * if shelter || snow { 0.0 } else { 1.0 } * if f.winter { 0.3 } else { 1.0 } * d,
        ),
        runners: k(
            !snow && !shelter,
            AL_BASE_RUNNERS * if f.winter { 0.4 } else { 1.0 } * if night && f.town { 1.4 } else { 1.0 } * d,
        ),
        runner_kind: if night && f.town { Kind::Rat } else { p.runner },
        butterflies: k(day && !f.winter && !fog && !snow, AL_BASE_BUTTERFLIES * p.butterflies * d),
        fireflies: k(night && !f.winter && !shelter && !snow, AL_BASE_FIREFLIES * p.fireflies * d),
        roost: night,
    }
}

/// src/scenes/ambientLifeHost.js wildlifeDoor: the `?wildlife=` door's answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Door {
    Off,
    Density(f64),
}

/// src/scenes/ambientLifeHost.js wildlifeDoor: 'off', a density 0..2 ('on' and empty are 1), or `None` for the player's switch.
pub fn wildlife_door(v: Option<&str>) -> Option<Door> {
    let s = v?.trim().to_ascii_lowercase();
    match s.as_str() {
        "off" => Some(Door::Off),
        "on" | "" => Some(Door::Density(1.0)),
        _ => s.parse::<f64>().ok().filter(|n| n.is_finite()).map(|n| Door::Density(n.clamp(0.0, 2.0))),
    }
}

/// src/scenes/ambientLifeHost.js wildlifeDensity: the door wins, else the `ambientLife` pref (on is 1). 0 stands nothing.
pub fn wildlife_density(door: Option<Door>, pref_on: bool) -> f64 {
    match door {
        Some(Door::Off) => 0.0,
        Some(Door::Density(d)) => d,
        None => f64::from(u8::from(pref_on)),
    }
}

/// src/scenes/ambientLifeHost.js wildlifeWord: the word DFU's ambience hears, except a sandstorm or an ashfall by its own word
/// (the ear hears those as a cloudy day; the birds do not).
pub fn wildlife_word(heard: Weather, weather: Weather) -> Weather {
    if matches!(fall_for_weather(weather), Some(Fall::Sand | Fall::Ash)) {
        weather
    } else {
        heard
    }
}

/// One creature as src/systems/ambientLife/ambientBody.js writeBody reads it: where it stands, its turn, its wings and its colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub kind: Kind,
    pub pos: [f64; 3],
    pub scale: f64,
    pub fade: f64,
    pub yaw: f64,
    pub pitch: f64,
    pub bank: f64,
    pub phase: f64,
    pub spread: f64,
    pub amp: f64,
    pub glow: f64,
    pub rgb: [f64; 3],
    pub lift: f64,
    pub reach: f64,
}

/// src/systems/ambientLife/ambientBody.js reachShare: how much of a body shows `d` metres from the player.
pub fn reach_share(reach: f64, d: f64) -> f64 {
    ((reach - d) / AL_EDGE).clamp(0.0, 1.0)
}

/// src/systems/ambientLife/ambientBody.js writeBody: the body's sixteen floats, its size by `share`; the angles wrapped (JS `%`, sign kept)
/// so a body that lives for hours keeps a float's precision.
pub fn write_body(b: &Body, share: f64) -> [f32; AL_INSTANCE_FLOATS] {
    let tau = std::f64::consts::TAU;
    [
        b.pos[0],
        b.pos[1],
        b.pos[2],
        b.scale * b.fade * share,
        b.yaw % tau,
        b.pitch,
        b.bank,
        b.phase % tau,
        b.spread,
        b.amp,
        f64::from(b.kind.id()),
        b.glow,
        b.rgb[0],
        b.rgb[1],
        b.rgb[2],
        b.lift,
    ]
    .map(|v| v as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cast(minute: f64, weather: Weather, climate: i32, winter: bool, town: bool, coast: bool, density: f64) -> Cast {
        ambient_cast(CastInput { minute_of_day: minute, weather, climate, winter, town, coast, density })
    }

    // Expected values from node: ambientCast({...}) on the JS.
    #[test]
    fn a_sunny_noon_in_a_woodland_town() {
        let c = cast(720.0, Weather::Sunny, 231, false, true, false, 1.0);
        assert_eq!((c.flocks, c.flock_kind), (1, Some(Kind::Starling)));
        assert_eq!((c.wanderers, c.wander_kind, c.perched, c.perch_kind), (5, Kind::Sparrow, 12, Kind::Pigeon));
        assert_eq!((c.soarers, c.soar_kind, c.bats), (2, Some(Kind::Hawk), 0));
        assert_eq!((c.runners, c.runner_kind, c.butterflies, c.fireflies, c.roost), (5, Kind::Squirrel, 8, 0, false));
    }

    #[test]
    fn snow_on_a_winter_coast_brings_gulls_and_no_runners() {
        let c = cast(1050.0, Weather::Snow, 223, true, false, true, 1.5);
        assert_eq!((c.flocks, c.flock_kind, c.wanderers, c.wander_kind), (1, Some(Kind::Gull), 4, Kind::Gull));
        assert_eq!((c.perched, c.perch_kind, c.soarers, c.soar_kind), (12, Kind::Gull, 1, Some(Kind::Gull)));
        assert_eq!((c.bats, c.runners, c.runner_kind, c.butterflies), (0, 0, Kind::Crab, 0));
    }

    #[test]
    fn a_rainforest_town_night_is_bats_rats_and_fireflies() {
        let c = cast(1380.0, Weather::Cloudy, 227, false, true, false, 2.0);
        assert_eq!((c.flocks, c.wanderers, c.perched, c.perch_kind), (0, 0, 12, Kind::Parrot));
        assert_eq!((c.bats, c.runners, c.runner_kind, c.fireflies, c.roost), (8, 14, Kind::Rat, 67, true));
    }

    #[test]
    fn fog_in_the_desert_and_rain_off_the_map() {
        let c = cast(600.0, Weather::Fog, 224, false, false, true, 0.7);
        assert_eq!((c.flocks, c.flock_kind, c.wanderers, c.wander_kind), (0, None, 2, Kind::Gull));
        assert_eq!((c.perched, c.soarers, c.runners, c.runner_kind), (6, 1, 4, Kind::Lizard));
        let r = cast(600.0, Weather::Rain, 999, false, false, false, 1.0);
        assert_eq!((r.flock_kind, r.perched, r.runners, r.soarers), (Some(Kind::Starling), 4, 0, 0), "the woods");
    }

    #[test]
    fn the_door_and_the_switch() {
        let d = |s: &str| wildlife_door(Some(s));
        assert_eq!(d("off"), Some(Door::Off));
        assert_eq!(d(" OFF "), Some(Door::Off));
        assert_eq!(d("on"), Some(Door::Density(1.0)));
        assert_eq!(d(""), Some(Door::Density(1.0)));
        assert_eq!(d("0.5"), Some(Door::Density(0.5)));
        assert_eq!(d("3"), Some(Door::Density(2.0)));
        assert_eq!(d("-1"), Some(Door::Density(0.0)));
        assert_eq!(d("x"), None);
        assert_eq!(wildlife_density(None, true), 1.0);
        assert_eq!(wildlife_density(Some(Door::Off), true), 0.0);
        assert_eq!(wildlife_density(Some(Door::Density(1.5)), false), 1.5);
        assert_eq!(wildlife_word(Weather::Cloudy, Weather::Sandstorm), Weather::Sandstorm);
        assert_eq!(wildlife_word(Weather::Cloudy, Weather::Snow), Weather::Cloudy);
    }

    #[test]
    fn a_body_writes_its_floats_in_the_pass_order() {
        let b = Body {
            kind: Kind::Crow,
            pos: [1.0, 2.0, 3.0],
            scale: 1.1,
            fade: 0.5,
            yaw: 7.0,
            pitch: 0.1,
            bank: -0.2,
            phase: -7.0,
            spread: 1.0,
            amp: 0.9,
            glow: 0.0,
            rgb: [0.1, 0.2, 0.3],
            lift: 0.04,
            reach: AL_REACH,
        };
        let f = write_body(&b, reach_share(b.reach, 77.5));
        assert_eq!(f[3], (1.1 * 0.5 * 0.5) as f32);
        assert_eq!(f[4], (7.0 - std::f64::consts::TAU) as f32);
        assert_eq!(f[7], (-7.0 + std::f64::consts::TAU) as f32, "JS % keeps the sign");
        assert_eq!(f[10], 2.0);
        assert_eq!(reach_share(AL_REACH, 100.0), 0.0);
        assert_eq!(reach_share(AL_REACH, 10.0), 1.0);
    }
}
