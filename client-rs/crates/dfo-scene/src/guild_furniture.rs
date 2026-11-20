//! Port of src/world/guildFurniture.js: the guild's own hall pieces - seven models (banker, standard, crest plaque,
//! throne, war table, weapon rack, brazier), each the guild shop's ware of its model id, built with the yards' face
//! kit under the guild art's archive. Every piece stands on its foot at y 0, its front to +z (a wall piece's back at
//! z 0). The pictures (src/world/guildFurnitureArt.js, the hall's arms) and the custom-model door are the host's: only
//! the archive's number and record names are ported here. The catalogue entries' names are the UI's words.

// The JS's own literals, kept to the digit (0.318 is a depth, not 1/pi).
#![allow(clippy::approx_constant)]

use crate::makers::js::{cos, sin};
use crate::merchant::kit::{assemble, box_, drum, Faces, YardModel, PLAIN, UNDER};

/// GUILD_ART_ARCHIVE (src/world/guildFurnitureArt.js): the pseudo-archive the pieces' pictures stand under.
pub const GUILD_ART_ARCHIVE: u32 = 38341;
/// GUILD_ART_REC: the shared materials, then the hall's arms.
pub mod rec {
    pub const OAK: u32 = 0;
    pub const DARKWOOD: u32 = 1;
    pub const GILT: u32 = 2;
    pub const IRON: u32 = 3;
    pub const VELVET: u32 = 4;
    pub const MAP: u32 = 5;
    pub const COALS: u32 = 6;
    pub const LEATHER: u32 = 7;
    pub const BANNER: u32 = 8;
    pub const SHIELD: u32 = 9;
}
use rec as R;

type V3 = [f64; 3];
/// A piece's builder.
pub type Build = fn() -> YardModel;

fn quad(f: &mut Faces, r: u32, a: V3, b: V3, c: V3, d: V3, out: V3) {
    f.quad(r, a, b, c, d, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], out);
}

/// picture: a face square to +z (or -z with `back`), its picture's top-left at the viewer's top-left.
#[allow(clippy::too_many_arguments)]
fn picture(f: &mut Faces, r: u32, x0: f64, y0: f64, x1: f64, y1: f64, z: f64, back: bool) {
    if !back {
        quad(f, r, [x1, y1, z], [x0, y1, z], [x0, y0, z], [x1, y0, z], [0.0, 0.0, 1.0]);
    } else {
        quad(f, r, [x0, y1, z], [x1, y1, z], [x1, y0, z], [x0, y0, z], [0.0, 0.0, -1.0]);
    }
}

#[allow(clippy::too_many_arguments)]
fn bx(f: &mut Faces, r: u32, x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64) {
    box_(f, r, x0, y0, z0, x1, y1, z1, &PLAIN);
}
#[allow(clippy::too_many_arguments)]
fn solid(f: &mut Faces, r: u32, x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64) {
    box_(f, r, x0, y0, z0, x1, y1, z1, &UNDER);
}
#[allow(clippy::too_many_arguments)]
fn dr(f: &mut Faces, r: u32, x: f64, z: f64, sides: u32, r0: f64, r1: f64, y0: f64, y1: f64) {
    drum(f, r, x, z, sides, r0, r1, y0, y1, r);
}

/// bankerModel: a counter of dark wood under a gilt rail, the shield on its front, a brass grille along its back, a
/// ledger, a coin scale and stacks of coin.
pub fn banker_model() -> YardModel {
    let f = &mut Faces::new();
    solid(f, R::DARKWOOD, -0.8, 0.0, -0.3, 0.8, 1.0, 0.3);
    solid(f, R::GILT, -0.84, 1.0, -0.34, 0.84, 1.05, 0.34);
    bx(f, R::GILT, -0.82, 0.0, -0.32, 0.82, 0.08, 0.32);
    for x in [-0.6, 0.6] {
        bx(f, R::OAK, x - 0.12, 0.2, 0.3, x + 0.12, 0.8, 0.32);
    }
    bx(f, R::GILT, -0.26, 0.18, 0.3, 0.26, 0.86, 0.315);
    picture(f, R::SHIELD, -0.23, 0.22, 0.23, 0.82, 0.318, false);
    for k in 0..=8 {
        let x = -0.76 + k as f64 * 0.19;
        bx(f, R::GILT, x - 0.012, 1.05, -0.3, x + 0.012, 1.5, -0.276);
    }
    bx(f, R::GILT, -0.78, 1.48, -0.31, 0.78, 1.52, -0.27);
    bx(f, R::LEATHER, -0.62, 1.05, -0.05, -0.22, 1.1, 0.2);
    bx(f, R::MAP, -0.6, 1.1, -0.03, -0.24, 1.112, 0.18);
    bx(f, R::IRON, 0.34, 1.05, 0.0, 0.38, 1.36, 0.04);
    bx(f, R::IRON, 0.2, 1.34, 0.0, 0.52, 1.36, 0.04);
    for x in [0.22, 0.5] {
        dr(f, R::GILT, x, 0.02, 8, 0.06, 0.07, 1.2, 1.22);
    }
    for (x, z, n) in [(0.1, 0.12, 5.0), (0.16, 0.2, 3.0), (0.62, 0.15, 4.0)] {
        dr(f, R::GILT, x, z, 8, 0.035, 0.035, 1.05, 1.05 + n * 0.012);
    }
    assemble(f, GUILD_ART_ARCHIVE)
}

/// standardModel: an iron foot, a pole with a gilt finial, a crossbar and the guild's banner, its arms both faces.
pub fn standard_model() -> YardModel {
    let f = &mut Faces::new();
    for (x, z) in [(0.0f64, 0.22f64), (0.19, -0.11), (-0.19, -0.11)] {
        bx(f, R::IRON, x.min(0.0) - 0.03, 0.0, z.min(0.0) - 0.03, x.max(0.0) + 0.03, 0.06, z.max(0.0) + 0.03);
    }
    dr(f, R::IRON, 0.0, 0.0, 8, 0.09, 0.05, 0.06, 0.24);
    dr(f, R::OAK, 0.0, 0.0, 8, 0.035, 0.03, 0.24, 2.7);
    dr(f, R::GILT, 0.0, 0.0, 8, 0.06, 0.0, 2.7, 2.92);
    solid(f, R::GILT, -0.42, 2.55, -0.025, 0.42, 2.6, 0.025);
    picture(f, R::BANNER, -0.38, 0.95, 0.38, 2.55, 0.045, false);
    picture(f, R::BANNER, -0.38, 0.95, 0.38, 2.55, -0.045, true);
    assemble(f, GUILD_ART_ARCHIVE)
}

/// crestPlaqueModel: the shield on a board of dark wood in a gilt rim, for a wall.
pub fn crest_plaque_model() -> YardModel {
    let f = &mut Faces::new();
    solid(f, R::DARKWOOD, -0.42, 0.0, 0.0, 0.42, 0.95, 0.05);
    bx(f, R::GILT, -0.42, 0.0, 0.05, 0.42, 0.04, 0.07);
    bx(f, R::GILT, -0.42, 0.91, 0.05, 0.42, 0.95, 0.07);
    bx(f, R::GILT, -0.42, 0.0, 0.05, -0.38, 0.95, 0.07);
    bx(f, R::GILT, 0.38, 0.0, 0.05, 0.42, 0.95, 0.07);
    picture(f, R::SHIELD, -0.34, 0.08, 0.34, 0.86, 0.072, false);
    assemble(f, GUILD_ART_ARCHIVE)
}

/// throneModel: a dais, a seat of dark wood on velvet, gilt arms, a tall back with the shield under a gilt crest.
pub fn throne_model() -> YardModel {
    let f = &mut Faces::new();
    solid(f, R::DARKWOOD, -0.75, 0.0, -0.6, 0.75, 0.18, 0.75);
    solid(f, R::DARKWOOD, -0.42, 0.18, -0.35, 0.42, 0.62, 0.4);
    solid(f, R::VELVET, -0.4, 0.62, -0.33, 0.4, 0.7, 0.38);
    for x in [-0.5, 0.42] {
        solid(f, R::DARKWOOD, x, 0.18, -0.3, x + 0.08, 0.92, 0.38);
        solid(f, R::GILT, x - 0.01, 0.92, -0.3, x + 0.09, 0.96, 0.42);
    }
    solid(f, R::DARKWOOD, -0.5, 0.62, -0.42, 0.5, 2.1, -0.32);
    bx(f, R::VELVET, -0.4, 0.75, -0.321, 0.4, 1.98, -0.32);
    bx(f, R::GILT, -0.3, 1.04, -0.32, 0.3, 1.82, -0.31);
    picture(f, R::SHIELD, -0.27, 1.07, 0.27, 1.79, -0.305, false);
    dr(f, R::GILT, -0.45, -0.37, 6, 0.06, 0.0, 2.1, 2.32);
    dr(f, R::GILT, 0.45, -0.37, 6, 0.06, 0.0, 2.1, 2.32);
    bx(f, R::GILT, -0.18, 2.1, -0.4, 0.18, 2.36, -0.34);
    assemble(f, GUILD_ART_ARCHIVE)
}

/// warTableModel: a long oak table on turned legs, a map of Tamriel over it, the guild's markers on it.
pub fn war_table_model() -> YardModel {
    let f = &mut Faces::new();
    solid(f, R::OAK, -1.1, 0.82, -0.6, 1.1, 0.9, 0.6);
    quad(
        f,
        R::MAP,
        [-1.0, 0.903, -0.52],
        [1.0, 0.903, -0.52],
        [1.0, 0.903, 0.52],
        [-1.0, 0.903, 0.52],
        [0.0, 1.0, 0.0],
    );
    for x in [-0.98, 0.98] {
        for z in [-0.48, 0.48] {
            dr(f, R::DARKWOOD, x, z, 6, 0.06, 0.05, 0.0, 0.82);
        }
    }
    bx(f, R::DARKWOOD, -1.0, 0.18, -0.04, 1.0, 0.24, 0.04);
    for (x, z, r) in [
        (-0.5, 0.1, R::VELVET),
        (-0.2, -0.22, R::VELVET),
        (0.3, 0.18, R::IRON),
        (0.62, -0.1, R::IRON),
        (0.05, 0.3, R::GILT),
    ] {
        dr(f, r, x, z, 6, 0.035, 0.02, 0.905, 0.99);
    }
    assemble(f, GUILD_ART_ARCHIVE)
}

/// weaponRackModel: an oak frame against a wall, three swords and two spears in it, the shield over them.
pub fn weapon_rack_model() -> YardModel {
    let f = &mut Faces::new();
    for x in [-0.7, 0.62] {
        solid(f, R::OAK, x, 0.0, 0.0, x + 0.08, 1.8, 0.12);
    }
    for y in [0.25, 0.95, 1.55] {
        solid(f, R::OAK, -0.7, y, 0.0, 0.7, y + 0.07, 0.12);
    }
    for x in [-0.45, -0.15, 0.15] {
        bx(f, R::IRON, x - 0.025, 0.32, 0.13, x + 0.025, 1.35, 0.15);
        bx(f, R::GILT, x - 0.09, 1.3, 0.12, x + 0.09, 1.33, 0.16);
        bx(f, R::LEATHER, x - 0.018, 1.33, 0.13, x + 0.018, 1.5, 0.15);
    }
    for x in [0.38, 0.52] {
        dr(f, R::OAK, x, 0.14, 6, 0.018, 0.018, 0.27, 1.9);
        dr(f, R::IRON, x, 0.14, 4, 0.035, 0.0, 1.9, 2.08);
    }
    bx(f, R::GILT, -0.24, 1.62, 0.12, 0.24, 2.12, 0.14);
    picture(f, R::SHIELD, -0.21, 1.65, 0.21, 2.09, 0.142, false);
    assemble(f, GUILD_ART_ARCHIVE)
}

/// brazierModel: an iron bowl on three legs, its coals glowing, a gilt band round its rim.
pub fn brazier_model() -> YardModel {
    let f = &mut Faces::new();
    for a in [0.0, 2.094, 4.189] {
        let (x, z) = (sin(a) * 0.22, cos(a) * 0.22);
        bx(f, R::IRON, x - 0.025, 0.0, z - 0.025, x + 0.025, 0.7, z + 0.025);
    }
    drum(f, R::IRON, 0.0, 0.0, 12, 0.14, 0.34, 0.62, 0.86, R::COALS);
    dr(f, R::GILT, 0.0, 0.0, 12, 0.345, 0.345, 0.84, 0.88);
    dr(f, R::COALS, 0.0, 0.0, 12, 0.3, 0.12, 0.88, 0.96);
    assemble(f, GUILD_ART_ARCHIVE)
}

/// GUILD_FURNITURE_BUILDS: each ware's builder by its key.
pub const GUILD_FURNITURE_BUILDS: [(&str, Build); 7] = [
    ("banker", banker_model),
    ("standard", standard_model),
    ("crestplaque", crest_plaque_model),
    ("throne", throne_model),
    ("wartable", war_table_model),
    ("weaponrack", weapon_rack_model),
    ("brazier", brazier_model),
];

/// A ware's builder by its key.
pub fn guild_furniture_build(key: &str) -> Option<Build> {
    GUILD_FURNITURE_BUILDS.iter().find(|(k, _)| *k == key).map(|(_, b)| *b)
}

/// A decor light (decorLaw.js decorLightOf's shape).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DecorLight {
    pub color: [f64; 3],
    pub range: f64,
    pub intensity: f64,
}
/// GUILD_BRAZIER_LIGHT: warm, a room's reach.
pub const GUILD_BRAZIER_LIGHT: DecorLight = DecorLight { color: [1.0, 0.62, 0.3], range: 9.0, intensity: 1.6 };

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_piece_builds_on_its_foot_under_the_guild_archive() {
        for (key, build) in GUILD_FURNITURE_BUILDS {
            let m = build().mesh;
            assert!(!m.indices.is_empty(), "{key}");
            assert!(m.draws.iter().all(|d| d.archive == GUILD_ART_ARCHIVE), "{key}");
            let low = m.positions.iter().skip(1).step_by(3).fold(f32::MAX, |a, &y| a.min(y));
            assert_eq!(low, 0.0, "{key} stands at y 0");
        }
        assert!(guild_furniture_build("throne").is_some() && guild_furniture_build("x").is_none());
    }
}
