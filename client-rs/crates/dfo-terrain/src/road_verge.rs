//! Port of src/world/road/roadVerge.js: how much room a wilderness flat or a low-poly tree has beside the roads, the
//! painted path tiles and a location's solid flats. Also ports src/world/lowPolyTrees.js `lptVariety` (a tree's own
//! scale and turn) and src/world/climateSwaps.js `getNatureArchive`, the two pieces the verge reads.

// `!(x > k)` and the open range tests keep the JS's NaN answers.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use crate::lpt::lpt_crown;
use crate::pathdata::{Paths, MP_WORLD_UNITS};
use crate::roadband::road_room;
use crate::roadclearance::UNITS_PER_METRE;
use dfo_js::imul;
use dfo_js::jsmath::hypot;

pub use crate::roadband::{ARMS, PATH_HALF_M};

/// A map pixel (m).
const PIXEL_M: f64 = MP_WORLD_UNITS / UNITS_PER_METRE;
/// A terrain tile (m): 128 to a map pixel.
pub const TILE_M: f64 = PIXEL_M / 128.0;
/// The smallest a fitted tree is drawn, of its prototype: a tree whose root stands on a path is a sapling, never
/// nothing.
pub const LPT_FIT_FLOOR: f64 = 0.2;
/// src/world/road/roadPainter.js TILE's road records: road, roadDirt, roadGrass.
pub const ROAD_TILES: [u8; 3] = [46, 47, 55];

/// src/world/climateSwaps.js SEASON.
pub const SEASON_SUMMER: u32 = 0;
pub const SEASON_WINTER: u32 = 1;
const NATURE_WINTER_SETS: [u32; 4] = [504, 506, 508, 510];
const NATURE_SETS: [u32; 8] = [500, 501, 502, 503, 504, 506, 508, 510];

/// `getNatureArchive`: a nature set's archive for the season (a winter set's snowy one in Winter); an archive no set
/// names is the temperate woodland's, or itself past 511.
pub fn get_nature_archive(base: u32, season: u32) -> u32 {
    if !NATURE_SETS.contains(&base) {
        return if base > 511 { base } else { 504 };
    }
    if season == SEASON_WINTER && NATURE_WINTER_SETS.contains(&base) {
        base + 1
    } else {
        base
    }
}

/// src/world/lowPolyTrees.js LPT_SCALE_MIN / LPT_SCALE_MAX.
pub const LPT_SCALE_MIN: f64 = 0.6;
pub const LPT_SCALE_MAX: f64 = 1.4;

fn unit(a: f64, b: f64, c: f64, salt: f64) -> f64 {
    let mut h = imul(a, 73856093.0) ^ imul(b, 19349663.0) ^ imul(c, 83492791.0) ^ imul(salt, 2654435761.0);
    h = imul(f64::from(h ^ ((h as u32) >> 15) as i32), 2246822507.0);
    h = imul(f64::from(h ^ ((h as u32) >> 13) as i32), 3266489909.0);
    h ^= ((h as u32) >> 16) as i32;
    f64::from(h as u32) / 4294967296.0
}

/// A tree's own draw: its scale and its turn (radians).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Variety {
    pub scale: f64,
    pub yaw: f64,
}

/// `lptVariety(px, py, x, z, location)`: a tree's own scale and turn, a function of where it stands. A location's
/// flat keeps its scale.
pub fn lpt_variety(px: i32, py: i32, x: f64, z: f64, location: bool) -> Variety {
    let (qx, qz) = (dfo_js::round(x * 16.0), dfo_js::round(z * 16.0));
    let k = f64::from(imul(f64::from(px), 1009.0)) + f64::from(py);
    let yaw = unit(qx, qz, k, 1.0) * std::f64::consts::PI * 2.0;
    if location {
        return Variety { scale: 1.0, yaw };
    }
    Variety { scale: LPT_SCALE_MIN + (LPT_SCALE_MAX - LPT_SCALE_MIN) * unit(qx, qz, k, 2.0), yaw }
}

/// `vergeClear`: does a disc of `radius` (m) about the pixel-local point stand clear of every road and track?
pub fn verge_clear(net: Option<&Paths>, px: i32, py: i32, x: f64, z: f64, radius: f64) -> bool {
    road_room(net, px, py, x, z, radius) >= radius
}

/// `lptCrownOf`: a nature record's crown under Low Poly Trees (m, before the tree's own scale), the summer tree's or
/// the winter one's, whichever reaches farther; 0 for a record the mod leaves a picture.
pub fn lpt_crown_of(base_archive: u32, record: u32) -> f64 {
    let mut crown: f64 = 0.0;
    for season in [SEASON_SUMMER, SEASON_WINTER] {
        let key = format!("{}_{record}", get_nature_archive(base_archive, season));
        crown = crown.max(lpt_crown(&key).unwrap_or(0.0));
    }
    crown
}

/// `natureReach`: how far a wilderness flat reaches about its root (m) - its classic picture's half width, or the
/// crown Low Poly Trees stands there at the tree's own scale, whichever is wider.
#[allow(clippy::too_many_arguments)]
pub fn nature_reach(half_width: f64, base_archive: u32, record: u32, px: i32, py: i32, x: f64, z: f64) -> f64 {
    let crown = lpt_crown_of(base_archive, record);
    half_width.max(if crown > 0.0 { crown * lpt_variety(px, py, x, z, false).scale } else { 0.0 })
}

/// `pathTileMask`: the pixel's path tiles (128 x 128, 1 a path) - a tile the road painter wrote or marked, or one of
/// the painter's three road records.
pub fn path_tile_mask(tilemap: &[u8], paths: Option<&[u8]>) -> Vec<u8> {
    tilemap
        .iter()
        .enumerate()
        .map(|(i, &t)| u8::from(paths.is_some_and(|p| p[i] != 0) || ROAD_TILES.contains(&(t & 0x3f))))
        .collect()
}

/// `tileRoom`: how far (m) a pixel-local point stands from the nearest path tile of its pixel; `reach` when none
/// comes nearer, 0 on one.
pub fn tile_room(mask: &[u8], x: f64, z: f64, reach: f64) -> f64 {
    if !(reach > 0.0) {
        return if reach.is_nan() { reach } else { reach.max(0.0) };
    }
    if x.is_nan() || z.is_nan() {
        return reach;
    }
    let n = (reach / TILE_M).ceil();
    let (cx, cz) = ((x / TILE_M).floor(), (z / TILE_M).floor());
    let mut room = reach;
    let mut tz = (cz - n).max(0.0);
    while tz <= (cz + n).min(127.0) {
        let mut tx = (cx - n).max(0.0);
        while tx <= (cx + n).min(127.0) {
            if mask[(tz * 128.0 + tx) as usize] != 0 {
                let dx = (tx * TILE_M - x).max(0.0).max(x - (tx + 1.0) * TILE_M);
                let dz = (tz * TILE_M - z).max(0.0).max(z - (tz + 1.0) * TILE_M);
                let d = hypot(&[dx, dz]);
                if d < room {
                    room = d;
                }
            }
            tx += 1.0;
        }
        tz += 1.0;
    }
    room
}

/// `lptFitCap`: the largest a low-poly tree may be drawn at a root (its prototype's scale times this): its room over
/// its crown, never under LPT_FIT_FLOOR; infinite where the crown is unknown (0).
#[allow(clippy::too_many_arguments)]
pub fn lpt_fit_cap(
    mask: Option<&[u8]>,
    net: Option<&Paths>,
    px: i32,
    py: i32,
    x: f64,
    z: f64,
    crown: f64,
    widest: f64,
) -> f64 {
    if !(crown > 0.0) {
        return f64::INFINITY;
    }
    let reach = crown * widest;
    let mut room = mask.map_or(reach, |m| tile_room(m, x, z, reach));
    if net.is_some() {
        room = room.min(road_room(net, px, py, x, z, reach));
    }
    if room >= reach {
        f64::INFINITY
    } else {
        LPT_FIT_FLOOR.max(room / crown)
    }
}

/// A solid body of a pixel, pixel-local: its centre `c` (x, y, z) and radius `r`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Solid {
    pub c: [f64; 3],
    pub r: f64,
}

/// `lptTrunkCap`: a location's low-poly tree is drawn no wider than the room its root has to the nearest solid flat
/// of its pixel, over its trunk; infinite where nothing is near enough.
pub fn lpt_trunk_cap(solids: &[Solid], x: f64, z: f64, trunk: f64, widest: f64) -> f64 {
    if !(trunk > 0.0) || solids.is_empty() {
        return f64::INFINITY;
    }
    let room = solids.iter().map(|s| hypot(&[s.c[0] - x, s.c[2] - z]) - s.r).fold(f64::INFINITY, f64::min);
    if room >= trunk * widest {
        f64::INFINITY
    } else {
        LPT_FIT_FLOOR.max(room / trunk)
    }
}
