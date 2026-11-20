//! The Elite Gates' bands' air: `src/world/eliteGates/egAtmos.js` EG_ATMOS and egAtmosOf. Each band's fog, its
//! three-colour ambient, its key light, its grade, the lamps' tint, its motes and its sky's colours: what the
//! renderer and the sky read for a hall of that band.

use crate::makers::js::hypot;

pub type Rgb = [f64; 3];

/// A kind of drifting mote, how many, and its colour range.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motes {
    pub kind: &'static str,
    pub n: u32,
    pub lo: Rgb,
    pub hi: Rgb,
}

/// One band's air.
#[derive(Clone, Debug, PartialEq)]
pub struct Atmos {
    /// Exponential fog's density and colour.
    pub fog_density: f64,
    pub fog_color: Rgb,
    /// The hemisphere ambient: sky, equator, ground.
    pub tri_sky: Rgb,
    pub tri_equator: Rgb,
    pub tri_ground: Rgb,
    /// The key light: its scale, its unit direction, its colour.
    pub key_scale: f64,
    pub key_dir: Rgb,
    pub key_color: Rgb,
    /// The grade: adaptKey, adaptMax, bloom, vignette, contrast.
    pub grade: [f64; 5],
    pub lamp: Rgb,
    pub motes: Vec<Motes>,
    /// The sky's named colours, in the JS's order.
    pub sky: Vec<(&'static str, Rgb)>,
}

fn unit(x: f64, y: f64, z: f64) -> Rgb {
    let n = hypot(&[x, y, z]);
    [x / n, y / n, z / n]
}

/// EG_ATMOS[band].
fn atmos(band: usize) -> Atmos {
    let m = |kind, n, lo, hi| Motes { kind, n, lo, hi };
    match band {
        0 => Atmos {
            fog_density: 0.005,
            fog_color: [0.16, 0.05, 0.03],
            tri_sky: [0.3, 0.27, 0.3],
            tri_equator: [0.3, 0.2, 0.14],
            tri_ground: [0.9, 0.34, 0.1],
            key_scale: 0.75,
            key_dir: unit(0.2, 0.75, 0.6),
            key_color: [0.9, 0.9, 0.95],
            grade: [0.12, 1.15, 0.8, 0.34, 1.08],
            lamp: [1.0, 0.76, 0.4],
            motes: vec![
                m("ember", 600, [0.42, 0.08, 0.03], [1.0, 0.66, 0.26]),
                m("ash", 360, [0.12, 0.1, 0.09], [0.3, 0.24, 0.21]),
            ],
            sky: vec![
                ("zenith", [0.1, 0.014, 0.011]),
                ("horizon", [0.34, 0.05, 0.03]),
                ("deep", [0.2, 0.045, 0.02]),
                ("glow", [0.9, 0.38, 0.07]),
                ("lid", [0.07, 0.02, 0.016]),
                ("lit", [0.6, 0.19, 0.06]),
                ("rock", [0.012, 0.004, 0.004]),
                ("up", [0.85, 0.28, 0.05]),
            ],
        },
        1 => Atmos {
            fog_density: 0.0075,
            fog_color: [0.1, 0.09, 0.14],
            tri_sky: [0.8, 0.76, 1.02],
            tri_equator: [0.64, 0.58, 0.82],
            tri_ground: [0.9, 0.84, 1.18],
            key_scale: 0.62,
            key_dir: unit(-0.3, 0.8, 0.4),
            key_color: [0.75, 0.82, 0.98],
            grade: [0.13, 1.45, 0.85, 0.36, 1.06],
            lamp: [0.55, 0.85, 1.0],
            motes: vec![m("soul", 800, [0.2, 0.26, 0.4], [0.32, 0.47, 0.54])],
            sky: vec![
                ("zenith", [0.024, 0.014, 0.05]),
                ("horizon", [0.14, 0.1, 0.22]),
                ("deep", [0.08, 0.07, 0.13]),
                ("glow", [0.3, 0.28, 0.42]),
                ("star", [0.78, 0.84, 1.0]),
                ("soul", [0.42, 0.9, 1.0]),
                ("aurora", [0.5, 0.46, 0.72]),
                ("hem", [0.5, 0.88, 0.92]),
                ("rock", [0.02, 0.016, 0.03]),
                ("up", [0.42, 0.44, 0.5]),
            ],
        },
        2 => Atmos {
            fog_density: 0.006,
            fog_color: [0.022, 0.026, 0.044],
            tri_sky: [1.1, 1.2, 1.6],
            tri_equator: [0.75, 0.8, 1.05],
            tri_ground: [0.4, 0.42, 0.58],
            key_scale: 1.35,
            key_dir: unit(-0.55, 0.45, 0.7),
            key_color: [0.75, 0.8, 0.98],
            grade: [0.14, 2.0, 0.75, 0.36, 1.08],
            lamp: [0.78, 0.84, 1.0],
            motes: vec![m("dust", 800, [0.2, 0.22, 0.28], [0.4, 0.43, 0.5])],
            sky: vec![
                ("zenith", [0.003, 0.0035, 0.008]),
                ("horizon", [0.022, 0.026, 0.046]),
                ("deep", [0.004, 0.005, 0.009]),
                ("glow", [0.5, 0.55, 0.66]),
                ("moon", [0.42, 0.45, 0.52]),
                ("mare", [0.22, 0.24, 0.29]),
                ("high", [0.56, 0.6, 0.68]),
                ("halo", [0.09, 0.11, 0.17]),
                ("star", [0.62, 0.66, 0.76]),
                ("aurora", [0.5, 0.55, 0.62]),
                ("rock", [0.004, 0.004, 0.007]),
                ("up", [0.01, 0.01, 0.015]),
            ],
        },
        _ => Atmos {
            fog_density: 0.009,
            fog_color: [0.14, 0.05, 0.02],
            tri_sky: [1.05, 0.68, 0.52],
            tri_equator: [1.25, 0.68, 0.4],
            tri_ground: [2.1, 0.74, 0.2],
            key_scale: 0.62,
            key_dir: unit(0.4, 0.7, -0.5),
            key_color: [1.0, 0.76, 0.56],
            grade: [0.14, 1.6, 0.9, 0.36, 1.08],
            lamp: [1.0, 0.52, 0.18],
            motes: vec![
                m("spark", 600, [0.5, 0.12, 0.03], [1.0, 0.72, 0.3]),
                m("cinder", 400, [0.1, 0.08, 0.07], [0.24, 0.19, 0.16]),
            ],
            sky: vec![
                ("zenith", [0.1, 0.022, 0.011]),
                ("horizon", [0.42, 0.12, 0.03]),
                ("deep", [0.06, 0.022, 0.015]),
                ("glow", [0.92, 0.38, 0.07]),
                ("lid", [0.085, 0.032, 0.02]),
                ("lit", [0.68, 0.26, 0.06]),
                ("rock", [0.032, 0.024, 0.022]),
                ("fire", [1.0, 0.62, 0.22]),
                ("up", [1.0, 0.36, 0.06]),
            ],
        },
    }
}

/// egAtmosOf: band `band`'s air, the band held to 0..3.
pub fn eg_atmos_of(band: i32) -> Atmos {
    atmos(band.clamp(0, 3) as usize)
}

impl Atmos {
    /// A colour of the sky by its name.
    pub fn sky(&self, name: &str) -> Option<Rgb> {
        self.sky.iter().find(|(k, _)| *k == name).map(|(_, c)| *c)
    }
}
