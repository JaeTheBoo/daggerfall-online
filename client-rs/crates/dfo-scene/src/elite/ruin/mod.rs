//! THE RUIN (`src/world/eliteGates/egRuin.js`): everything a hall of the Battlemages' academy is that the law is not, one
//! mesh a hall - the foundations under every disc, the bridges under every band and lane, the cornices under every edge,
//! the column rings and their lamps, the statues, the banners, the plates' arches and the band's own things among the
//! columns - each piece judged against the hall's law and let go whole where it would stand on a floor or in its room.
//!
//! The hall's spec is the law's (egCircleSpecs, the relay's) and comes in as data ([`spec::Spec`]); so do its niche boxes
//! (src/world/eliteGates/egHall.js egNicheBoxes) and, for a Brink hall, its route's progress (src/net/eliteGates/egRoute.js egRouteAlongAt) - the
//! rule crates hold those. Nothing here is a collider.

pub mod hall;
pub mod law;
pub mod parts;
pub mod plan;
pub mod shapes;
pub mod spec;
pub mod writer;

pub(crate) use crate::makers::js::hypot;
pub use crate::makers::js::{atan2, cos, round as js_round, sin, PI};
pub use hall::{build_ruin_part, ruin_budget, HallBudget, HallIn, Occluder, RuinPart, Tally};
pub use plan::{ruin_columns, Col, ColKind, RingPlan};

/// A point (hall frame).
pub type V3 = [f64; 3];

pub(crate) const TAU: f64 = PI * 2.0;

/// SD_REALM_ORIGIN (src/net/superDungeon/sdBrain.js).
pub const SD_REALM_ORIGIN: V3 = [25.6, 0.0, 25.6];
/// SD_LIP (src/world/superDungeon/sdRealm.js): the floor's lip.
pub const SD_LIP: f64 = 0.5;
/// SD_ISLAND_SIDES.
pub const SD_ISLAND_SIDES: usize = 48;
/// EG_BRINK_HALLS (src/net/eliteGates/egLaw.js): a Brink hall's first third wears the band above's forms.
pub const EG_BRINK_HALLS: [f64; 3] = [26.0, 51.0, 76.0];
/// EG_LAMP's height over the walk and its pitch along it (src/world/eliteGates/egHall.js).
pub const EG_LAMP_H: f64 = 2.6;
pub const EG_LAMP_PITCH: f64 = 24.0;

/// EG_KIT_RECORD (src/world/eliteGates/egKit.js) and EG_DRESS.pillar.
pub mod k {
    pub const SHAFT: u32 = 60;
    pub const MOULDING: u32 = 61;
    pub const VOUSSOIR: u32 = 62;
    pub const RELIEF: u32 = 63;
    pub const BANNER: u32 = 64;
    pub const COFFER: u32 = 65;
    pub const STATUE: u32 = 66;
    pub const FIXTURE: u32 = 67;
    pub const FOUND: u32 = 68;
    pub const CRYSTAL: u32 = 70;
    pub const CHAIN: u32 = 81;
    pub const ASHLAR: u32 = 56;
}

/// EG_KIT_MAP's moulding bands (src/world/eliteGates/egBandArt.js), by name.
pub mod mb {
    pub const FILLET: [f64; 2] = [0.0, 4.0 / 64.0];
    pub const ORNAMENT: [f64; 2] = [4.0 / 64.0, 22.0 / 64.0];
    pub const BAND: [f64; 2] = [22.0 / 64.0, 28.0 / 64.0];
    pub const COVE: [f64; 2] = [28.0 / 64.0, 48.0 / 64.0];
    pub const TORN: [f64; 2] = [48.0 / 64.0, 1.0];
    pub fn of(name: &str) -> [f64; 2] {
        match name {
            "fillet" => FILLET,
            "ornament" => ORNAMENT,
            "band" => BAND,
            "cove" => COVE,
            _ => TORN,
        }
    }
}

/// The fixture record's bands and cells.
pub mod fxb {
    pub const FLAME: [f64; 2] = [0.0, 0.5];
    pub const BODY: [f64; 2] = [0.5, 0.75];
    pub const GRILLE: [f64; 2] = [0.75, 1.0];
    pub const CELLS: f64 = 4.0;
    /// The flame's crossed quad, metres across and up.
    pub const QUAD: [f64; 2] = [0.5, 1.0];
}

/// The chain record's bands.
pub mod chb {
    pub const FACES: [f64; 2] = [0.0, 0.25];
    pub const OUTER: [f64; 2] = [0.5, 0.75];
    pub const INNER: [f64; 2] = [0.75, 1.0];
}

/// EG_FOUND_V: the found record's strata (v down, top to tip), its rows (H) and width.
pub mod fv {
    pub const SLAB: [f64; 2] = [0.0, 6.0 / 128.0];
    pub const COURSE: [f64; 2] = [6.0 / 128.0, 46.0 / 128.0];
    pub const ROW: f64 = 8.0 / 128.0;
    pub const RUBBLE: [f64; 2] = [46.0 / 128.0, 64.0 / 128.0];
    pub const DEEP: [f64; 2] = [64.0 / 128.0, 100.0 / 128.0];
    pub const HAZE: f64 = 100.0 / 128.0;
    pub const H: f64 = 128.0;
    pub const W: f64 = 64.0;
}

/// EG_KIT_MAP shaft's `around`, by band.
pub const SHAFT_AROUND: [f64; 4] = [2.0, 2.0, 2.0, 3.0];

/// EG_RUIN: the ruin's measures (m).
pub struct Ruin {
    pub ring: f64,
    pub pitch: [f64; 2],
    pub pitch_lite: f64,
    pub way_pad: f64,
    pub floor_pad: f64,
    pub step_pad: f64,
    pub depth: [f64; 2],
    pub lamp_top: [f64; 2],
    pub whole: [f64; 2],
    pub broken: [f64; 2],
    pub whole_every: usize,
    pub slab: f64,
    pub bay: [f64; 2],
    pub bay_lite: f64,
    pub fall: [f64; 2],
    pub tris: usize,
    pub tris_lite: usize,
}

pub const RUIN: Ruin = Ruin {
    ring: 2.5,
    pitch: [6.0, 9.0],
    pitch_lite: 12.0,
    way_pad: 4.0,
    floor_pad: 1.0,
    step_pad: 1.2,
    depth: [20.0, 40.0],
    lamp_top: [2.6, 3.4],
    whole: [7.2, 9.4],
    broken: [-1.5, 6.0],
    whole_every: 3,
    slab: 0.6,
    bay: [6.0, 8.0],
    bay_lite: 12.0,
    fall: [16.0, 28.0],
    tris: 20000,
    tris_lite: 12000,
};

/// EG_RUIN_CORNICE: its inner face past the floor's edge, its crown under the floor's top, its most reach.
pub struct Cornice {
    pub gap: f64,
    pub under: f64,
    pub reach: f64,
}
pub const CORNICE: Cornice = Cornice { gap: 0.004, under: 0.002, reach: 0.35 };

/// A spire's shape (EG_RUIN_FORMS' spire and the inline ones).
#[derive(Clone, Copy, Debug)]
pub struct SpireShape {
    pub sides: usize,
    pub rings: usize,
    pub jitter: f64,
    pub bend: f64,
    pub tip: f64,
    pub step: f64,
    pub twist: f64,
    pub len: f64,
    pub sats: f64,
    pub rec: u32,
}

/// A band's forms (EG_RUIN_FORMS): its column (radius, sides, taper), its courses (n, h, step), its spires, its statue.
#[derive(Clone, Copy, Debug)]
pub struct Form {
    pub col_r: f64,
    pub col_sides: usize,
    pub col_taper: f64,
    pub course_n: usize,
    pub course_h: f64,
    pub course_step: f64,
    pub spire: SpireShape,
    pub statue: f64,
}

#[allow(clippy::too_many_arguments)]
const fn sp(
    sides: usize,
    rings: usize,
    jitter: f64,
    bend: f64,
    tip: f64,
    step: f64,
    twist: f64,
    len: f64,
    sats: f64,
    rec: u32,
) -> SpireShape {
    SpireShape { sides, rings, jitter, bend, tip, step, twist, len, sats, rec }
}

pub const FORMS: [Form; 4] = [
    Form {
        col_r: 0.55,
        col_sides: 12,
        col_taper: 0.88,
        course_n: 5,
        course_h: 0.85,
        course_step: 0.55,
        spire: sp(7, 6, 0.18, 0.06, 0.18, 0.14, 0.0, 1.0, 0.0, k::FOUND),
        statue: 3.7,
    },
    Form {
        col_r: 0.6,
        col_sides: 12,
        col_taper: 0.9,
        course_n: 3,
        course_h: 0.8,
        course_step: 0.45,
        spire: sp(6, 7, 0.26, 0.2, 0.1, 0.05, 0.32, 1.1, 2.0, k::FOUND),
        statue: 3.5,
    },
    Form {
        col_r: 0.5,
        col_sides: 8,
        col_taper: 0.92,
        course_n: 2,
        course_h: 0.7,
        course_step: 0.4,
        spire: sp(5, 5, 0.05, 0.0, 0.02, 0.0, 0.0, 1.15, 5.0, k::CRYSTAL),
        statue: 2.6,
    },
    Form {
        col_r: 0.65,
        col_sides: 6,
        col_taper: 0.95,
        course_n: 3,
        course_h: 0.9,
        course_step: 0.6,
        spire: sp(6, 4, 0.03, 0.0, 0.7, 0.32, 0.0, 0.8, 5.0, k::CRYSTAL),
        statue: 3.8,
    },
];

pub fn form_of(band: i32) -> &'static Form {
    &FORMS[band.clamp(0, 3) as usize]
}

/// EG_KIT_STYLE (src/world/eliteGates/egKit.js): the names the ruin's builders read.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub capital: &'static str,
    pub cornice: &'static str,
    pub arch: &'static str,
    pub statue: &'static str,
    pub fixture: &'static str,
    pub hanging: &'static str,
    pub among: Option<&'static str>,
}

pub const STYLES: [Style; 4] = [
    Style {
        capital: "scroll",
        cornice: "egg-and-dart",
        arch: "round",
        statue: "battlemage",
        fixture: "tripod",
        hanging: "chandelier",
        among: None,
    },
    Style {
        capital: "skull",
        cornice: "skulls",
        arch: "pointed",
        statue: "mourner",
        fixture: "lantern",
        hanging: "cage",
        among: Some("obelisk"),
    },
    Style {
        capital: "crescent",
        cornice: "facets",
        arch: "lancet",
        statue: "raven",
        fixture: "moonlamp",
        hanging: "shards",
        among: Some("thorns"),
    },
    Style {
        capital: "spiked",
        cornice: "straps",
        arch: "squat",
        statue: "dremora",
        fixture: "basket",
        hanging: "girders",
        among: Some("pylon"),
    },
];

/// egKitStyle: band `band`'s forms (held to 0..3).
pub fn kit_style(band: i32) -> &'static Style {
    &STYLES[band.clamp(0, 3) as usize]
}

/// EG_FIXTURE_FLAME: the light's height over the fixture's foot.
pub fn fixture_flame(kind: &str) -> f64 {
    match kind {
        "tripod" => 1.1,
        "lantern" => 1.2,
        "moonlamp" => 1.64,
        _ => 1.45,
    }
}

/// FIXTURE_R: a fixture's reach about its column (m, at full size).
pub fn fixture_r(kind: &str) -> f64 {
    match kind {
        "tripod" => 0.5,
        "lantern" => 0.36,
        "moonlamp" => 0.26,
        _ => 0.47,
    }
}

/// The gallows' reach.
pub const GALLOWS: f64 = 1.05;

/// A cornice's profile: `[out, dy]` crown to foot and each face's moulding band.
#[derive(Clone, Debug)]
pub struct Profile {
    pub pts: Vec<[f64; 2]>,
    pub bands: Vec<&'static str>,
}

/// EG_CORNICES by name.
pub fn cornice_profile(kind: &str) -> Profile {
    let (pts, bands): (&[[f64; 2]], &[&str]) = match kind {
        "egg-and-dart" => (
            &[
                [0.0, 0.0],
                [0.3, 0.0],
                [0.3, -0.06],
                [0.27, -0.08],
                [0.32, -0.13],
                [0.32, -0.19],
                [0.27, -0.24],
                [0.24, -0.26],
                [0.24, -0.34],
                [0.2, -0.37],
                [0.13, -0.42],
                [0.07, -0.5],
                [0.03, -0.62],
                [0.01, -0.78],
            ],
            &[
                "fillet", "fillet", "fillet", "ornament", "ornament", "ornament", "band", "band", "cove", "cove",
                "cove", "cove", "torn",
            ],
        ),
        "skulls" => (
            &[
                [0.0, 0.0],
                [0.28, 0.0],
                [0.28, -0.05],
                [0.24, -0.08],
                [0.31, -0.11],
                [0.31, -0.13],
                [0.31, -0.42],
                [0.25, -0.45],
                [0.25, -0.5],
                [0.12, -0.6],
                [0.02, -0.76],
            ],
            &["fillet", "fillet", "fillet", "band", "band", "ornament", "cove", "cove", "cove", "torn"],
        ),
        "facets" => (
            &[
                [0.0, 0.0],
                [0.33, 0.0],
                [0.33, -0.05],
                [0.34, -0.17],
                [0.2, -0.3],
                [0.27, -0.38],
                [0.06, -0.62],
                [0.01, -0.68],
            ],
            &["fillet", "fillet", "ornament", "ornament", "band", "cove", "torn"],
        ),
        _ => (
            &[[0.0, 0.0], [0.34, 0.0], [0.34, -0.55], [0.22, -0.62], [0.01, -0.7]],
            &["fillet", "ornament", "band", "torn"],
        ),
    };
    Profile { pts: pts.to_vec(), bands: bands.to_vec() }
}

/// leanProfile: a profile at the phones' tier, its corners where its band turns (and its ends) alone.
pub fn lean_profile(p: &Profile) -> Profile {
    let n = p.pts.len();
    let keep: Vec<bool> = (0..n)
        .map(|j| j == 0 || j == n - 1 || p.bands.get(j).copied() != p.bands.get(j.wrapping_sub(1)).copied())
        .collect();
    Profile {
        pts: p.pts.iter().enumerate().filter(|(j, _)| keep[*j]).map(|(_, q)| *q).collect(),
        bands: p.bands.iter().enumerate().filter(|(j, _)| keep[*j]).map(|(_, q)| *q).collect(),
    }
}

pub(crate) fn clamp(v: f64, a: f64, b: f64) -> f64 {
    if v < a {
        a
    } else if v > b {
        b
    } else {
        v
    }
}

pub(crate) fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// `Math.pow` (V8's ieee754::pow, fdlibm's).
pub(crate) fn pow(a: f64, b: f64) -> f64 {
    libm::pow(a, b)
}

/// ToInt32 (`x | 0`).
pub fn to_i32(v: f64) -> i32 {
    if !v.is_finite() {
        return 0;
    }
    (v.trunc().rem_euclid(4294967296.0) as u64 as u32) as i32
}

/// ToUint32 (`x >>> 0`).
pub fn to_u32(v: f64) -> u32 {
    to_i32(v) as u32
}

fn imul(a: u32, b: u32) -> u32 {
    a.wrapping_mul(b)
}

const RUIN_SALT: u32 = 0x0e6a51;

/// h01: a seeded hash in [0, 1) of a key's whole numbers.
pub fn h01(seed: u32, a: i32, b: i32, c: i32) -> f64 {
    let mut h = seed
        ^ imul(a.wrapping_add(1) as u32, 0x9e3779b1)
        ^ imul(b.wrapping_add(1) as u32, 0x85ebca6b)
        ^ imul(c.wrapping_add(1) as u32, 0xc2b2ae35);
    h = imul(h ^ (h >> 16), 0x7feb352d);
    h = imul(h ^ (h >> 15), 0x846ca68b);
    (h ^ (h >> 16)) as f64 / 4294967296.0
}

/// sdSeed (src/net/superDungeon/sdBrain.js): egSeed's mix.
pub fn sd_seed(s: u32, salt: u32) -> u32 {
    let mut h = imul(s, 0x9e3779b1) ^ salt;
    h = imul(h ^ (h >> 16), 0x85ebca6b);
    h = imul(h ^ (h >> 13), 0xc2b2ae35);
    h ^ (h >> 16)
}

/// egBandOfHall.
pub fn band_of_hall(h: f64) -> i32 {
    if h <= 25.0 {
        0
    } else if h <= 50.0 {
        1
    } else if h <= 75.0 {
        2
    } else {
        3
    }
}

/// hallSeed: the ruin's die for hall `spec`.
pub fn hall_seed(spec: &spec::Spec) -> u32 {
    sd_seed(to_u32(spec.seed), RUIN_SALT ^ imul(to_i32(spec.h) as u32, 0x2545f491))
}

/// egRuinBands: the bands a circle's ruin wears (a Brink circle's the band above's first).
pub fn ruin_bands(c: f64) -> Vec<i32> {
    let h = 5.0 * (c - 1.0) + 1.0;
    let band = band_of_hall(h);
    if EG_BRINK_HALLS.contains(&h) && band > 0 {
        vec![band - 1, band]
    } else {
        vec![band]
    }
}

/// egRuinLampTint: the lamp's tint for a column of band `band`.
pub fn ruin_lamp_tint(band: i32) -> [f64; 3] {
    super::atmos::eg_atmos_of(band).lamp
}
