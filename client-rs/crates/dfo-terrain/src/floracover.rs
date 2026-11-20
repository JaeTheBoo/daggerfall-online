//! The woods past the streamed grid (`src/world/terrain/floraCover.js`), by the near law: the middle ring's packed
//! flora samples, the near law's trees a tile, the canopy's cover from afar, and a far pixel's own trees as the stream
//! would stand them. With the forest field they read (src/world/terrain/terrainNature.js forestCover and forestAt, FOREST1's numbers).
//! The far views draw from these; the GL upload is theirs.

use crate::nature::{
    layout_nature, BASE_CHANCE_ON_DIRT, BASE_CHANCE_ON_GRASS, BASE_CHANCE_ON_STONE, DESERT_NATURE_SCALE, MAX_STEEPNESS,
};
use crate::sampler::{generate_samples, perlin_noise, SCALED_BEACH_ELEVATION, STREAMING_TERRAIN_SCALE, TERRAIN_SIZE};
use crate::tiles::{assign_tiles, generate_tile_data, tile_data_at_f64, WORLD_MAP_TILE_DIM};
use crate::{in_bay, HeightSource};

/// World of Daggerfall's Tree records, by the climate's summer nature archive.
pub fn tree_records(archive: u32) -> Option<&'static [u32]> {
    Some(match archive {
        500 => &[12, 13, 14, 15, 16, 18, 30],
        501 => &[11, 12, 13, 16, 30],
        502 => &[12, 13, 15, 16, 17, 18, 30],
        503 => &[5, 11, 12, 13, 28, 30],
        504 => &[12, 13, 14, 15, 16, 17, 18, 25, 30],
        506 => &[5, 11, 12, 13, 14, 15, 16, 24, 25, 30],
        508 => &[13, 15, 16, 18, 24, 25, 30],
        510 => &[5, 11, 12, 13, 15, 16, 24, 25, 30],
        _ => return None,
    })
}
pub fn is_tree_record(archive: u32, record: u32) -> bool {
    tree_records(archive).is_some_and(|r| r.contains(&record))
}

/// FOREST1's field: its octaves (wavelength in tiles, weight, the rotation's cos and sin, an offset), its warp, and
/// where it turns from plain to forest.
const FOREST_OCTAVES: [(f64, f64, f64, f64, f64); 3] =
    [(192.0, 0.58, 0.8, 0.6, 17.3), (72.0, 0.27, 0.28, 0.96, 91.7), (26.0, 0.15, 5.0 / 13.0, 12.0 / 13.0, 53.1)];
const FOREST_WARP: f64 = 48.0;
const FOREST_WARP_WAVE: f64 = 140.0;
pub const FOREST_EDGE: [f64; 2] = [0.495, 0.525];
/// A grass tile's chances: a Tree inside a forest, a Tree on a plain; and the ground's share by tile record.
pub const FOREST_TREE: f64 = 0.5;
pub const PLAIN_TREE: f64 = 0.02;
pub const FOREST_GROUND: [f64; 3] = [0.6, 1.0, 0.15];

fn smoothstep(a: f64, b: f64, v: f64) -> f64 {
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// forestCover: the forest field at a world tile (`tx` east, `tz` north), about 0.4 to 0.6, forest where it is high.
pub fn forest_cover(tx: f64, tz: f64) -> f64 {
    let (w, k) = (FOREST_WARP_WAVE, 2.0 * FOREST_WARP);
    let wx = tx + (perlin_noise(tx / w + 211.3, tz / w + 7.9) - 0.5) * k;
    let wz = tz + (perlin_noise(tx / w + 37.1, tz / w + 151.7) - 0.5) * k;
    let mut n = 0.0;
    for (wave, weight, c, s, off) in FOREST_OCTAVES {
        n += perlin_noise((wx * c - wz * s) / wave + off, (wx * s + wz * c) / wave + off) * weight;
    }
    n
}

/// forestAt: how much forest a world tile is, 0 a plain, 1 the woods.
pub fn forest_at(tx: f64, tz: f64) -> f64 {
    smoothstep(FOREST_EDGE[0], FOREST_EDGE[1], forest_cover(tx, tz))
}

/// How much of the land FOREST1's field makes woods: the far views' expectation.
pub const FLORA_WOOD_SHARE: f64 = 0.45;
/// How many crowns' widths of ground a crown hides seen from afar.
pub const FLORA_GRAZING: f64 = 2.2;
/// The canopy's surface over the ground, a share of the trees' own height.
pub const FLORA_LIFT: f64 = 0.7;
/// The near ground's classes' shares over the land: dirt, grass, stone.
pub const FLORA_GROUND: [f64; 3] = [0.054, 0.927, 0.019];

/// The shifts of a packed sample's bytes: the forest field, and its corners' dirt, grass and stone shares, x255.
pub const FLORA_WOOD: u32 = 0;
pub const FLORA_DIRT: u32 = 8;
pub const FLORA_GRASS: u32 = 16;
pub const FLORA_STONE: u32 = 24;
/// A sample's four corners, in tiles from it.
const CORNERS: [[f64; 2]; 4] = [[-4.0, -4.0], [4.0, -4.0], [-4.0, 4.0], [4.0, 4.0]];

fn tan_steep() -> f64 {
    libm::tan(MAX_STEEPNESS * std::f64::consts::PI / 180.0)
}
fn cos_steep() -> f64 {
    libm::cos(MAX_STEEPNESS * std::f64::consts::PI / 180.0)
}
/// JS Math.round on a share of 255 (never negative here).
fn byte(v: f64) -> u32 {
    (v.clamp(0.0, 1.0) * 255.0 + 0.5).floor() as u32
}

/// midRingFloraPixel: one middle-ring pixel's (sub + 1)^2 samples, row j (north) by column i (east), each packing
/// [wood, dirt, grass, stone]. `heights` the pixel's own samples (world units).
pub fn mid_ring_flora_pixel(heights: &[f64], px: i32, py: i32, sub: usize) -> Vec<u32> {
    // shortcut: a corner must land on a whole tile (tileDataAt's dice are a tile's), so `sub` divides 128; every caller's does.
    assert!(WORLD_MAP_TILE_DIM.is_multiple_of(sub), "sub {sub} does not divide the pixel's tiles");
    let (w, dim) = (sub + 1, WORLD_MAP_TILE_DIM as f64);
    let (step, cell) = (dim / sub as f64, TERRAIN_SIZE / sub as f64);
    let to_sample = 1.0 / STREAMING_TERRAIN_SCALE;
    let h = |i: i64, j: i64| heights[j.clamp(0, sub as i64) as usize * w + i.clamp(0, sub as i64) as usize];
    let t2 = tan_steep() * tan_steep();
    let mut out = vec![0u32; w * w];
    for j in 0..=sub as i64 {
        for i in 0..=sub as i64 {
            let hh = h(i, j);
            let gx = (h(i + 1, j) - h(i - 1, j)) / (2.0 * cell);
            let gz = (h(i, j + 1) - h(i, j - 1)) / (2.0 * cell);
            let steep = gx * gx + gz * gz > t2;
            let mut n = [0u32; 4];
            for [dx, dy] in CORNERS {
                let x = (i as f64 * step + dx).clamp(0.0, dim);
                let y = (j as f64 * step + dy).clamp(0.0, dim);
                let height = hh * to_sample;
                if steep || height < SCALED_BEACH_ELEVATION {
                    continue;
                }
                let c = tile_data_at_f64(height, x as usize, y as usize, px, py);
                if c != 0 {
                    n[c as usize] += 1;
                }
            }
            let wood = forest_at(
                (px as f64) * dim + (i as f64 * step).min(127.0),
                -(py as f64) * dim + (j as f64 * step).min(127.0),
            );
            let q = |k: usize| byte(n[k] as f64 / 4.0);
            out[j as usize * w + i as usize] =
                byte(wood) << FLORA_WOOD | q(1) << FLORA_DIRT | q(2) << FLORA_GRASS | q(3) << FLORA_STONE;
        }
    }
    out
}

/// unpackFlora: a packed sample's [wood, dirt, grass, stone], 0 to 1.
pub fn unpack_flora(v: u32) -> [f64; 4] {
    [FLORA_WOOD, FLORA_DIRT, FLORA_GRASS, FLORA_STONE].map(|s| ((v >> s) & 255) as f64 / 255.0)
}

/// A climate's flora as the near law reads it (floraSpec's shape, without a zone's lands).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FloraSpec {
    pub forests: bool,
    pub desert: bool,
    pub tree_share: f64,
}

/// floraSpec: `nature_archive` the climate's summer nature archive, `desert` its base type the desert's, `forests`
/// the Real forests switch.
pub fn flora_spec(nature_archive: u32, desert: bool, forests: bool) -> FloraSpec {
    match tree_records(nature_archive) {
        None => FloraSpec { forests: false, desert, tree_share: 0.0 },
        Some(t) => FloraSpec {
            forests: forests && !desert,
            desert,
            tree_share: if forests && !desert { 1.0 } else { t.len() as f64 / 31.0 },
        },
    }
}

/// treesPerTile: the near law's Trees a tile where a sample stands, `byte` the WOODS byte (128 by default).
pub fn trees_per_tile(wood: f64, dirt: f64, grass: f64, stone: f64, spec: &FloraSpec, byte: f64) -> f64 {
    if spec.tree_share.is_nan() || spec.tree_share <= 0.0 {
        return 0.0;
    }
    if spec.forests {
        let g = FOREST_GROUND;
        return (PLAIN_TREE + (FOREST_TREE - PLAIN_TREE) * wood) * (g[0] * dirt + g[1] * grass + g[2] * stone);
    }
    let elevation = (byte / 128.0).clamp(0.4, 1.0);
    let d = [BASE_CHANCE_ON_DIRT, BASE_CHANCE_ON_GRASS, BASE_CHANCE_ON_STONE];
    (d[0] * dirt + d[1] * grass + d[2] * stone)
        * elevation
        * (if spec.desert { DESERT_NATURE_SCALE } else { 1.0 })
        * spec.tree_share
}

/// canopyCover: the share of the ground `trees` a tile's crowns hide from afar, each `crown_m` metres across.
pub fn canopy_cover(trees: f64, crown_m: f64) -> f64 {
    if trees.is_nan() || trees <= 0.0 {
        return 0.0;
    }
    let tile = libm::pow(TERRAIN_SIZE / WORLD_MAP_TILE_DIM as f64, 2.0);
    1.0 - libm::exp(-trees * FLORA_GRAZING * crown_m * crown_m * (std::f64::consts::PI / 4.0) / tile)
}

/// standsTrees: a far vertex stands trees on a face no steeper than MAX_STEEPNESS (`ny` its normal's y) and over the
/// beach line (`h` the sample's own height).
pub fn stands_trees(ny: f64, h: f64) -> bool {
    ny >= cos_steep() && h >= SCALED_BEACH_ELEVATION
}

/// expectedTrees: a far vertex's Trees where the field is past its resolution, the woods' share of the land on grass.
pub fn expected_trees(spec: &FloraSpec, byte: f64) -> f64 {
    trees_per_tile(FLORA_WOOD_SHARE, 0.0, 1.0, 0.0, spec, byte)
}

/// The forest field's own value a middle-ring sample carries, packed over this range.
pub const LANDS_COVER: [f64; 2] = [0.15, 0.85];
pub fn pack_cover(c: f64) -> u8 {
    byte((c - LANDS_COVER[0]) / (LANDS_COVER[1] - LANDS_COVER[0])) as u8
}
pub fn unpack_cover(b: u8) -> f64 {
    LANDS_COVER[0] + (b as f64 / 255.0) * (LANDS_COVER[1] - LANDS_COVER[0])
}

/// midRingCoverPixel: the field's own value at the middle ring's samples (midRingFloraPixel's lattice); a pixel of
/// the Bay's answers nothing (zeros).
pub fn mid_ring_cover_pixel(px: i32, py: i32, sub: usize) -> Vec<u8> {
    let (w, dim) = (sub + 1, WORLD_MAP_TILE_DIM as f64);
    let step = dim / sub as f64;
    let mut out = vec![0u8; w * w];
    if in_bay(px, py) {
        return out;
    }
    let (ox, oz) = (px as f64 * dim, -(py as f64) * dim);
    for j in 0..=sub {
        for i in 0..=sub {
            out[j * w + i] =
                pack_cover(forest_cover(ox + (i as f64 * step).min(127.0), oz + (j as f64 * step).min(127.0)));
        }
    }
    out
}

/// bandTreeArt: a band tree's [archive, record] from its code (a record, or `archive * 256 + record` for another
/// archive's flat).
pub fn band_tree_art(archive: u32, code: u32) -> [u32; 2] {
    if code >= 256 {
        [code / 256, code % 256]
    } else {
        [archive, code]
    }
}

/// bandTreesPixel with the Real forests switch off: a far pixel's Trees as the stream would stand them (its kernel's
/// samples, its ground's squares, DFU's scatter), `[x, y, z, record]` a tree in the pixel's own frame.
pub fn band_trees_pixel(ground: &impl HeightSource, px: i32, py: i32, archive: u32, climate_type: i32) -> Vec<f32> {
    let samples = generate_samples(ground, px, py);
    let mut tilemap = vec![0u8; WORLD_MAP_TILE_DIM * WORLD_MAP_TILE_DIM];
    assign_tiles(&generate_tile_data(&samples, px, py), &mut tilemap);
    layout_nature(&samples, &tilemap, px, py, ground.height(px, py), climate_type, None)
        .into_iter()
        .filter(|f| is_tree_record(archive, f.record))
        .flat_map(|f| [f.x as f32, f.y as f32, f.z as f32, f.record as f32])
        .collect()
}
