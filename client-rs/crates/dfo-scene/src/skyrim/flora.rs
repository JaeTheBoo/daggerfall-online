//! Skyrim's plants (`src/world/tamriel/skyrimFlora.js`, `src/world/tamriel/skyrimFloraArt.js`, `src/world/tamriel/skyrimFloraMesh.js`): the catalogue
//! under its pseudo-archive, each picture cut by its alpha, the ground plants as three crossed cards and the hanging
//! moss as two crossed strips draped from trees, rocks and the landmarks.
//!
//! **Departure:** the JS's art door fetches and decodes each PNG for the texture store; here a host hands the decoded
//! RGBA to [`cut_picture`] (the repo's files are [`flora_path`]).

/// The pseudo-archive for every Skyrim plant flat.
pub const SKYRIM_FLORA_ARCHIVE: u32 = 38362;
/// Meadow-style cards a ground plant stands on.
pub const SKYRIM_FLORA_CARDS: usize = 3;

/// One plant: its zone, its file under the zone's folder and whether it drapes (never ground cover).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FloraEntry {
    pub zone: &'static str,
    pub name: &'static str,
    pub hang: bool,
}
const fn e(zone: &'static str, name: &'static str) -> FloraEntry {
    FloraEntry { zone, name, hang: false }
}

/// Every plant in record order: record i is SKYRIM_FLORA[i]; its file is `<name>.png`.
pub const SKYRIM_FLORA: [FloraEntry; 37] = [
    e("pinewood", "Fern_SK_A"),
    e("pinewood", "Fern_SK_B"),
    e("pinewood", "MoraTapinella_SK_A"),
    e("pinewood", "MoraTapinella_SK_B"),
    e("pinewood", "MountainFlowerYellow_SK_A"),
    e("pinewood", "MountainFlowerYellow_SK_C"),
    e("pinewood", "Thistle_SK_A"),
    e("pinewood", "Thistle_SK_B"),
    e("reach", "DeadShrub_SK_A"),
    e("reach", "DeadShrub_SK_B"),
    FloraEntry { zone: "reach", name: "HangingMoss_SK_A", hang: true },
    FloraEntry { zone: "reach", name: "HangingMoss_SK_B", hang: true },
    e("reach", "Juniper_SK_A"),
    e("reach", "Juniper_SK_B"),
    e("frozenCoast", "LichenShrub_SK_A"),
    e("frozenCoast", "LichenShrub_SK_B"),
    e("frozenCoast", "Snowberry_SK_A"),
    e("frozenCoast", "Snowberry_SK_B"),
    e("frozenCoast", "SpikyGrass_SK_A"),
    e("frozenCoast", "SpikyGrass_SK_B"),
    e("tundra", "Deathbell_SK_A"),
    e("tundra", "Deathbell_SK_B"),
    e("tundra", "DragonsTongue_SK_A"),
    e("tundra", "DragonsTongue_SK_B"),
    e("tundra", "Lavender_SK_A"),
    e("tundra", "Lavender_SK_B"),
    e("tundra", "MountainFlowerBlue_SK_A"),
    e("tundra", "MountainFlowerBlue_SK_B"),
    e("tundra", "MountainFlowerBlue_SK_C"),
    e("tundra", "MountainFlowerPurple_SK_A"),
    e("tundra", "MountainFlowerPurple_SK_B"),
    e("tundra", "MountainFlowerPurple_SK_C"),
    e("tundra", "MountainFlowerRed_SK_A"),
    e("tundra", "MountainFlowerRed_SK_B"),
    e("tundra", "MountainFlowerRed_SK_C"),
    e("tundra", "TundraCotton_SK_A"),
    e("tundra", "TundraCotton_SK_B"),
];

/// A plant's picture in the repo (`src/assets/skyrim/flora/<zone>/<name>.png`).
pub fn flora_path(e: &FloraEntry) -> String {
    format!("src/assets/skyrim/flora/{}/{}.png", e.zone, e.name)
}

/// The hanging moss's records: drapes only.
pub fn skyrim_hanging_records() -> Vec<u32> {
    (0..SKYRIM_FLORA.len() as u32).filter(|&i| SKYRIM_FLORA[i as usize].hang).collect()
}
pub fn is_skyrim_hanging_record(record: u32) -> bool {
    SKYRIM_FLORA.get(record as usize).is_some_and(|e| e.hang)
}

/// The lands' cover picks for a zone, `[archive, record, weight]`; the hanging moss stays out.
pub fn skyrim_cover_picks(zone: &str, weight: u32) -> Vec<[u32; 3]> {
    (0..SKYRIM_FLORA.len())
        .filter(|&i| SKYRIM_FLORA[i].zone == zone && !SKYRIM_FLORA[i].hang)
        .map(|i| [SKYRIM_FLORA_ARCHIVE, i as u32, weight])
        .collect()
}

/// A plant's decoded RGBA cut by its alpha: 128 and over whole, under it none.
pub fn cut_picture(rgba: &[u8]) -> Vec<u8> {
    let mut out = rgba.to_vec();
    for a in out.iter_mut().skip(3).step_by(4) {
        *a = if *a >= 128 { 255 } else { 0 };
    }
    out
}

// ─── the plants drawn (src/world/tamriel/skyrimFloraMesh.js) ───

use crate::lands::mesh::LAND_KINDS;
use crate::lands::props::{land_measures, LAND_PROP_FLOATS};
use crate::makers::js::{cos, sin, PI};
use crate::makers::meshkit::{MeshBuilder, Model, Tex, Uv, V3};

/// Classic mountain-rock records on TEXTURE.510: moss may drape from them.
const ROCK_RECORDS: [u32; 5] = [1, 6, 17, 18, 27];
/// The billboards' law: ground and tips v = 0, crown and attach v = 1.
const UV: [Uv; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
const HANG_SALT: i32 = 81;
const HANG_RATE: f64 = 0.55;

/// Whether a nature flat is a mountain rock moss may drape from.
pub fn is_skyrim_moss_rock(base_archive: u32, record: u32) -> bool {
    (base_archive == 510 || base_archive == 511) && ROCK_RECORDS.contains(&record)
}

/// src/world/terrain/terrainNature.js tileDraw: draw `k` of world tile (tx, tz), uniform in [0, 1).
fn tile_draw(tx: i32, tz: i32, k: i32) -> f64 {
    let m = |a: i32, b: u32| (a as u32).wrapping_mul(b);
    let mut h = m(tx, 0x9e3779b1) ^ m(tz, 0x85ebca77) ^ m(k.wrapping_add(0x632be5ab), 0xc2b2ae3d);
    h = (h ^ (h >> 16)).wrapping_mul(0x85ebca6b);
    h = (h ^ (h >> 13)).wrapping_mul(0xc2b2ae35);
    (h ^ (h >> 16)) as f64 / 4294967296.0
}

/// Three vertical cards at 60 degrees, foot at (x, y, z).
#[allow(clippy::too_many_arguments)]
pub fn crossed_plant_at(mb: &mut MeshBuilder, tex: Tex, x: f64, y: f64, z: f64, w: f64, h: f64, yaw: f64) {
    let hw = w / 2.0;
    for k in 0..SKYRIM_FLORA_CARDS {
        let a = yaw + (k as f64 / SKYRIM_FLORA_CARDS as f64) * PI;
        let (dx, dz) = (cos(a) * hw, sin(a) * hw);
        let n = [-sin(a), 0.0, cos(a)];
        mb.sheet(
            tex,
            [x - dx, y, z - dz],
            [x + dx, y, z + dz],
            [x + dx, y + h, z + dz],
            [x - dx, y + h, z - dz],
            n,
            UV,
        );
    }
}

/// Two crossed strips hung from (x, y, z) down `len`.
#[allow(clippy::too_many_arguments)]
pub fn hanging_moss_at(mb: &mut MeshBuilder, tex: Tex, x: f64, y: f64, z: f64, w: f64, len: f64, turn: f64) {
    let hw = w / 2.0;
    for a in [turn, turn + PI / 2.0] {
        let (dx, dz) = (cos(a) * hw, sin(a) * hw);
        let n = [-sin(a), 0.0, cos(a)];
        let (p0, p1) = ([x - dx, y - len, z - dz], [x + dx, y - len, z + dz]);
        mb.sheet(tex, p0, p1, [x + dx, y, z + dz], [x - dx, y, z - dz], n, UV);
    }
}

/// One plant record's stands: its feet (pixel-local m) and its card size.
pub struct Plants {
    pub record: u32,
    pub centers: Vec<V3>,
    pub w: f64,
    pub h: f64,
}
/// A tree or a rock the moss may hang from: its foot and its height.
pub struct Host {
    pub c: V3,
    pub h: f64,
    pub tree: bool,
}

/// standSkyrimFlora's mesh: the plants' cards and the moss hung from the hosts and the landmarks (spires and groves
/// `land_props`' floats), in the pixel's own frame, and the sheets stood; None for none. The host adds it as a static
/// and unions its box (the JS's PIXEL_FRAME is the identity).
pub fn skyrim_flora_mesh(
    plants: &[Plants],
    hosts: &[Host],
    land_props: &[f32],
    px: i32,
    py: i32,
) -> Option<(Model, usize)> {
    let mut mb = MeshBuilder::new();
    let mut n = 0;
    let (pxf, pyf) = (px as f64, py as f64);
    for p in plants {
        let tex = [SKYRIM_FLORA_ARCHIVE, p.record];
        for c in &p.centers {
            let yaw = tile_draw((c[0] * 4.0 + pxf).floor() as i32, (c[2] * 4.0 + pyf).floor() as i32, HANG_SALT) * PI;
            crossed_plant_at(&mut mb, tex, c[0], c[1], c[2], p.w, p.h, yaw);
            n += SKYRIM_FLORA_CARDS;
        }
    }
    let hang = skyrim_hanging_records();
    if !hang.is_empty() {
        let mut place = |mb: &mut MeshBuilder, x: f64, y: f64, z: f64, host_h: f64| {
            let (tx, tz) = ((x * 4.0 + pxf).floor() as i32, (z * 4.0 + pyf).floor() as i32);
            let u = tile_draw(tx, tz, HANG_SALT);
            if u >= HANG_RATE {
                return;
            }
            let pick = (tile_draw(tx, tz, HANG_SALT + 1) * hang.len() as f64).floor() as usize % hang.len();
            let len = (host_h * 0.55).min(1.4);
            let w = len * 0.35;
            hanging_moss_at(mb, [SKYRIM_FLORA_ARCHIVE, hang[pick]], x, y, z, w, len, u * PI * 2.0);
            n += 2;
        };
        for h in hosts {
            let [x, y, z] = h.c;
            // a tree: mid-crown; a rock flat: near its top
            place(&mut mb, x, y + h.h * if h.tree { 0.72 } else { 0.88 }, z, h.h);
        }
        for f in land_props.chunks_exact(LAND_PROP_FLOATS) {
            if !(f[5] >= 0.0 && f[6] >= 0.0) {
                continue; // a negative or NaN kind or variant is no landmark
            }
            let kind = f[5] as usize;
            if LAND_KINDS.get(kind).is_none_or(|k| *k != "spire" && *k != "grove") {
                continue;
            }
            let Some(m) = land_measures(kind, f[6] as u32) else { continue };
            let top = m.top * f[4] as f64;
            if top < 1.2 {
                continue;
            }
            place(&mut mb, f[0] as f64, f[1] as f64 + top * 0.92, f[2] as f64, top);
        }
    }
    if n == 0 {
        return None;
    }
    Some((mb.build(), n))
}
