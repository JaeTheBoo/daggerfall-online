//! The jungle's storeys over a pixel (src/world/terrain/jungleNature.js jungleLayout past its tile pass): the
//! graht-oaks stood first where a canopy zone closes the pixel, the roadside pairs ([`crate::jungle_roadside`]), the
//! pixel's own flats but those on the jungle's tiles, then the canopy a cell at a time, the understorey and mid storey
//! (a young tree or a palm a cell at most) and the floor a tile at a time - each keeping off the trails, the graht-oaks'
//! feet, the canopy's trunks (this pixel's and, across its edges, its neighbours' by their pure tile hashes) and the
//! pairs' trunks.
//!
//! The tile pass is dfo-rulesg's `jungle_nature::jungle_tiles` (the JS's share, mine, ground, slope, light, glade,
//! open and foot arrays): this takes its answer. The graht-oaks are dfo-scene's `graht_sites` and `graht_foot_mask`.

use dfo_motor::jsmath::atan;
use dfo_rulesg::gather_stand::ground_at;
use dfo_rulesg::jungle_nature::{
    canopy_site, canopy_species, eco_origin, from_pool, JungleTiles, JUNGLE, JUNGLE_COVER, JUNGLE_PALMS, TAN_MAX_SQ,
};
use dfo_scene::jungle::canopy::canopy_share;
use dfo_scene::jungle::graht::{graht_foot_mask, graht_sites, GrahtSites};
use dfo_scene::jungle::models::{JUNGLE_ARCHIVE, JUNGLE_MEASURES, JUNGLE_SPECIES};
use dfo_terrain::jungle::region::jungle_depth_at;
use dfo_terrain::jungle::trails::{trail_clear, trails_reach};
use dfo_terrain::nature::{tile_draw, walk_ground_at, SLOPE_SINK_RATIO};
use dfo_terrain::pathdata::Paths;
use dfo_terrain::sampler::{SCALED_BEACH_ELEVATION, STREAMING_TERRAIN_SCALE, TERRAIN_SIZE};
use dfo_terrain::tiles::WORLD_MAP_TILE_DIM;

use crate::jungle_roadside::{stand_pairs, PairJob, StoodPair, JUNGLE_ROADSIDE};

const BEACH_M: f64 = SCALED_BEACH_ELEVATION * STREAMING_TERRAIN_SCALE;

/// A flat the layout lays: its record and archive, where it stands (pixel-local m, y up), and a jungle tree's species
/// and scale (None for a palm, a plant of the floor, or a flat of the pixel's own).
#[derive(Clone, Debug, PartialEq)]
pub struct Flat {
    pub record: u32,
    pub archive: u32,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub wood: bool,
    pub jungle: Option<usize>,
    pub js: Option<f64>,
}

/// What the storeys read of a pixel: its tile pass, the jungle field's 3x3, the canopy zones' 3x3 (None where none
/// closes it), the heightmap (`x * 129 + y`) and the network the roadside pairs stand astride (None for none).
pub struct StoreysIn<'a> {
    pub px: i32,
    pub py: i32,
    pub tiles: &'a JungleTiles,
    pub nine: &'a [f64; 9],
    pub canopy: Option<&'a [f64; 9]>,
    pub heightmap: &'a [f32],
    pub net: Option<&'a Paths<'a>>,
}

/// jungleLayout's answer: the flats, the pairs and the graht-oaks (dfo-scene's GRAHT_TREE_FLOATS a tree).
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub flats: Vec<Flat>,
    pub pairs: Vec<StoodPair>,
    pub graht: Vec<f32>,
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// jungleLayout past its tile pass: `own` the pixel's own flats (layoutNature's).
pub fn jungle_storeys(a: &StoreysIn, own: &[Flat]) -> Layout {
    let t = a.tiles;
    let t_dim = WORLD_MAP_TILE_DIM;
    let scale = TERRAIN_SIZE / t_dim as f64;
    let (px, py) = (a.px, a.py);
    let (ox, oz) = (px * t_dim as i32, -py * t_dim as i32);
    let origin = eco_origin(px, py);
    let hm = a.heightmap;
    let at = |ti: usize| f64::from(t.share[ti]);
    let place_at = |mx: f64, mz: f64, g2: f64| {
        walk_ground_at(hm, mx, mz) - (atan(g2.sqrt()) * (180.0 / std::f64::consts::PI)) / SLOPE_SINK_RATIO
    };
    let trails = t.whole || trails_reach(a.nine);
    let on_trail = |ti: usize, mx: f64, mz: f64, species: usize, js: f64| {
        trails && at(ti) >= 1.0 && !trail_clear(px, py, mx, mz, JUNGLE_MEASURES[species].foot * js)
    };
    let graht = match a.canopy {
        Some(canopy) => graht_sites(&GrahtSites {
            ox: f64::from(ox),
            oz: f64::from(oz),
            tiles: t_dim,
            tile_m: scale,
            share: &|mx, mz| canopy_share(jungle_depth_at(px, py, canopy, mx, mz)),
            grows_on: &|ti| t.grows_on(ti),
            steep_at: &|ti| t.steep_at(ti),
            ground: &|mx, mz| walk_ground_at(hm, mx, mz),
            trail_ok: &|mx, mz, reach| !trails || trail_clear(px, py, mx, mz, reach),
            draw: &|wx, wz, k| tile_draw(wx as i32, wz as i32, k as i32),
        }),
        None => Vec::new(),
    };
    let on_foot = graht_foot_mask(&graht, t_dim, scale);
    let foot_at = |ti: usize| on_foot.as_ref().map_or(0, |m| m[ti]);
    let pairs = match a.net {
        Some(net) => {
            // pairTile's index as the JS reads it: a tile off the arrays is no pair's
            let tile_ok = |tx: i32, ty: i32| {
                let ti = i64::from(ty) * t_dim as i64 + i64::from(tx);
                ti >= 0
                    && (ti as usize) < t.share.len()
                    && t.pair_tile(ti as usize % t_dim, ti as usize / t_dim)
                    && foot_at(ti as usize) == 0
            };
            let trail_ok = |x: f64, z: f64, r: f64| !trails || trail_clear(px, py, x, z, r);
            stand_pairs(&PairJob { px, py, net: Some(net), heightmap: hm, tile_ok: &tile_ok, trail_ok: &trail_ok })
        }
        None => Vec::new(),
    };
    let mut pair_trunks: Vec<[f64; 3]> = Vec::new();
    let mut near_pair_tile = (!pairs.is_empty()).then(|| vec![0u8; t_dim * t_dim]);
    for p in &pairs {
        for tr in &p.trees {
            pair_trunks.push([tr.x, tr.z, p.js]);
            let reach = ((JUNGLE_ROADSIDE.clear * p.js) / scale).ceil() as i64 + 1;
            let (tx, ty) = ((tr.x / scale).floor() as i64, (tr.z / scale).floor() as i64);
            let top = t_dim as i64 - 1;
            if let Some(m) = near_pair_tile.as_mut() {
                for y in 0.max(ty - reach)..=top.min(ty + reach) {
                    for x in 0.max(tx - reach)..=top.min(tx + reach) {
                        m[(y * t_dim as i64 + x) as usize] = 1;
                    }
                }
            }
        }
    }
    let near_pair = |mx: f64, mz: f64, clear: f64| {
        let Some(m) = &near_pair_tile else { return false };
        let top = (t_dim - 1) as f64;
        let i = (mz / scale).floor().min(top) as i64 * t_dim as i64 + (mx / scale).floor().min(top) as i64;
        if i < 0 || m[i as usize] == 0 {
            return false;
        }
        pair_trunks.iter().any(|&[x, z, js]| {
            let (dx, dz, r) = (mx - x, mz - z, clear * js);
            dx * dx + dz * dz < r * r
        })
    };

    let mut out: Vec<Flat> = own
        .iter()
        .filter(|f| {
            let top = (t_dim - 1) as f64;
            let i = (f.z / scale + 1e-6).floor().min(top) as i64 * t_dim as i64
                + (f.x / scale + 1e-6).floor().min(top) as i64;
            i < 0 || t.mine[i as usize] == 0
        })
        .cloned()
        .collect();

    // the canopy, a cell at a time, each cell's tree kept for the storeys under it (x, z, scale as Float32)
    let c = JUNGLE.cell;
    let cells = t_dim / c;
    let mut trunks = vec![f32::NAN; cells * cells * 3];
    let [in0, in1] = JUNGLE.inset;
    for cy in 0..cells {
        for cx in 0..cells {
            let (wx, wz) = (ox + (cx * c) as i32, oz + (cy * c) as i32);
            let draw = |k: i32| tile_draw(wx, wz, k);
            if !canopy_site(f64::from(wx), f64::from(wz)) {
                continue;
            }
            let tx = (cx * c) as f64 + c as f64 * (in0 + (in1 - in0) * draw(20));
            let tz = (cy * c) as f64 + c as f64 * (in0 + (in1 - in0) * draw(21));
            let ti = tz.floor() as usize * t_dim + tx.floor() as usize;
            if t.ground[ti] == 0.0 || f64::from(t.g2[ti]) > TAN_MAX_SQ || foot_at(ti) != 0 {
                continue;
            }
            let light = f64::from(t.light[ti]);
            if draw(22) >= JUNGLE.canopy * at(ti) * (1.0 - light) * f64::from(t.ground[ti]) {
                continue;
            }
            let (mx, mz) = (tx * scale, tz * scale);
            let above = ground_at(hm, mx, mz) - BEACH_M;
            let emergent = draw(23) < JUNGLE.emergent;
            let species = if emergent {
                from_pool(&JUNGLE.emergents, draw(24))
            } else {
                canopy_species(origin, tx, tz, above, light, draw(24))
            };
            let [s0, s1] = if emergent { JUNGLE.emergent_scale } else { JUNGLE.canopy_scale };
            let js = s0 + (s1 - s0) * draw(25);
            if on_trail(ti, mx, mz, species, js) || near_pair(mx, mz, JUNGLE_ROADSIDE.clear) {
                continue;
            }
            let k = (cy * cells + cx) * 3;
            trunks[k] = mx as f32;
            trunks[k + 1] = mz as f32;
            trunks[k + 2] = js as f32;
            out.push(Flat {
                record: JUNGLE_SPECIES[species].record,
                archive: JUNGLE_ARCHIVE,
                x: mx,
                y: place_at(mx, mz, f64::from(t.g2[ti])),
                z: mz,
                wood: true,
                jungle: Some(species),
                js: Some(js),
            });
        }
    }

    // a cell's canopy trunk: this pixel's where it stands; a neighbour pixel's by its pure tile hashes
    let trunk_at = |i: i64, j: i64| -> Option<[f64; 3]> {
        if i >= 0 && (i as usize) < cells && j >= 0 && (j as usize) < cells {
            let k = (j as usize * cells + i as usize) * 3;
            if trunks[k].is_nan() {
                return None;
            }
            return Some([f64::from(trunks[k]), f64::from(trunks[k + 1]), f64::from(trunks[k + 2])]);
        }
        let (wx, wz) = (ox + (i * c as i64) as i32, oz + (j * c as i64) as i32);
        if !canopy_site(f64::from(wx), f64::from(wz)) {
            return None;
        }
        let cf = c as f64;
        let x = (i as f64 * cf + cf * (in0 + (in1 - in0) * tile_draw(wx, wz, 20))) * scale;
        let z = (j as f64 * cf + cf * (in0 + (in1 - in0) * tile_draw(wx, wz, 21))) * scale;
        let [s0, s1] =
            if tile_draw(wx, wz, 23) < JUNGLE.emergent { JUNGLE.emergent_scale } else { JUNGLE.canopy_scale };
        Some([x, z, s0 + (s1 - s0) * tile_draw(wx, wz, 25)])
    };
    let crowded = |mx: f64, mz: f64, cx: i64, cy: i64, clear: f64| {
        for j in cy - 1..=cy + 1 {
            for i in cx - 1..=cx + 1 {
                let Some([x, z, s]) = trunk_at(i, j) else { continue };
                let (dx, dz, r) = (mx - x, mz - z, clear * s);
                if dx * dx + dz * dz < r * r {
                    return true;
                }
            }
        }
        false
    };

    // the understorey and the mid storey, a cell at a time
    let [u0, u1] = JUNGLE.under_inset;
    let mut taken = vec![false; t_dim * t_dim];
    for cy in 0..cells {
        for cx in 0..cells {
            let (wx, wz) = (ox + (cx * c) as i32, oz + (cy * c) as i32);
            let draw = |k: i32| tile_draw(wx, wz, k);
            let tx = (cx * c) as f64 + c as f64 * (u0 + (u1 - u0) * draw(40));
            let tz = (cy * c) as f64 + c as f64 * (u0 + (u1 - u0) * draw(41));
            let ti = tz.floor() as usize * t_dim + tx.floor() as usize;
            let ground = f64::from(t.ground[ti]);
            if ground == 0.0 || foot_at(ti) != 0 {
                continue;
            }
            let (mx, mz, g2, j) = (tx * scale, tz * scale, f64::from(t.g2[ti]), at(ti));
            let fields = 1.0 - f64::from(t.open[ti]);
            let (ci, cj) = (cx as i64, cy as i64);
            let gap = !crowded(mx, mz, ci, cj, JUNGLE.crown);
            let under = if g2 > TAN_MAX_SQ {
                0.0
            } else {
                (if gap { JUNGLE.gap_under } else { JUNGLE.under }) * j * ground * fields
            };
            let palm = JUNGLE.palm * j * ground * fields;
            let roll = draw(42);
            if roll >= under + palm || crowded(mx, mz, ci, cj, JUNGLE.under_clear) {
                continue;
            }
            if near_pair(mx, mz, JUNGLE_ROADSIDE.clear) {
                continue;
            }
            if roll < under {
                let species = from_pool(&JUNGLE.young, draw(43));
                let [s0, s1] = JUNGLE.under_scale;
                let js = s0 + (s1 - s0) * draw(44);
                if on_trail(ti, mx, mz, species, js) {
                    continue;
                }
                out.push(Flat {
                    record: JUNGLE_SPECIES[species].record,
                    archive: JUNGLE_ARCHIVE,
                    x: mx,
                    y: place_at(mx, mz, g2),
                    z: mz,
                    wood: true,
                    jungle: Some(species),
                    js: Some(js),
                });
            } else {
                out.push(Flat {
                    record: JUNGLE_PALMS[(draw(45) * JUNGLE_PALMS.len() as f64).floor() as usize],
                    archive: JUNGLE_ARCHIVE,
                    x: mx,
                    y: place_at(mx, mz, g2),
                    z: mz,
                    wood: true,
                    jungle: None,
                    js: None,
                });
            }
            taken[ti] = true;
        }
    }

    // the floor, a tile at a time
    let [t0, t1] = JUNGLE.tile_inset;
    for y in 0..t_dim {
        for x in 0..t_dim {
            let ti = y * t_dim + x;
            let ground = f64::from(t.ground[ti]);
            if ground == 0.0 || taken[ti] || foot_at(ti) == 2 {
                continue;
            }
            let (wx, wz) = (ox + x as i32, oz + y as i32);
            let draw = |k: i32| tile_draw(wx, wz, k);
            let (cx, cy) = ((x / c) as i64, (y / c) as i64);
            let mx = (x as f64 + t0 + (t1 - t0) * draw(30)) * scale;
            let mz = (y as f64 + t0 + (t1 - t0) * draw(31)) * scale;
            let cover = lerp(JUNGLE.cover, JUNGLE.glade_cover, f64::from(t.glade[ti])) * at(ti) * ground;
            if draw(32) >= cover || crowded(mx, mz, cx, cy, JUNGLE.cover_clear) || near_pair(mx, mz, JUNGLE.cover_clear)
            {
                continue;
            }
            out.push(Flat {
                record: JUNGLE_COVER[(draw(36) * JUNGLE_COVER.len() as f64).floor() as usize],
                archive: JUNGLE_ARCHIVE,
                x: mx,
                y: place_at(mx, mz, f64::from(t.g2[ti])),
                z: mz,
                wood: true,
                jungle: None,
                js: None,
            });
        }
    }
    Layout { flats: out, pairs, graht }
}
