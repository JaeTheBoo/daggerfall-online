//! The water a map pixel draws: src/world/water/waterBed.js (the bed carved under the water, the sheet's depths, the
//! halo that makes a near grid's seams agree) and src/render/waterSurface.js (the sheet's own quads, the frame's
//! uniforms). The ground the eye sees is lowered into a bowl under the water; the sheet keeps the grid as it stood and
//! carries the depth under each vertex. Only the drawn ground moves: the game's heights never do.

#[cfg(test)]
use dfo_render::IDENTITY;
use dfo_render::{PuddleMask, WaterFrame, WaterSheet};

use crate::sampler::Ghost;
use crate::surface::{hypot, Grid};
use crate::tiles::{convert_tile, lookup_table, tile_data_at, WORLD_MAP_TILE_DIM};
use crate::water::{water_mask_table, PUDDLE_RECORDS};
use crate::HeightSource;

/// The bed's depth at the heart of wide water, world units.
pub const BED_DEPTH: f64 = 4.0;
/// How far from the bank the bed reaches its depth (three tiles).
pub const BED_RAMP: f64 = 19.2;
/// A tile's side, world units.
pub const TILE_UNITS: f64 = 6.4;
/// src/world/water/waterCorners.js NO_BED_DEPTH: the depth the tint reads for water on ground never carved.
pub const NO_BED_DEPTH: f32 = 1.2;
/// The sheet's depth over ground never carved (negative: no swell, no bed under it).
pub const SHEET_NO_BED: f32 = -NO_BED_DEPTH;
/// A vertex this close (chamfer units, 3 a cell) to the bank is not carved, so the ground meets the sheet's edge.
pub const SHELF_CHAMFER: f32 = 4.0;
/// How far past a near pixel's edge the bed looks, in tiles: its ramp and the tile a vertex's vote reaches into.
pub const BED_HALO_TILES: usize = (BED_RAMP / TILE_UNITS).ceil() as usize + 1;
/// src/systems/wind/wind.js: a wind row's length at a calm, and its span to a gale.
pub const WIND_ROW_CALM: f64 = 0.0046;
pub const WIND_ROW_SPAN: f64 = 0.0262;

const BIG: f32 = 1e9;

/// bedProfile: a smoothstep off the bank (a shallow shelf, the slope, a flat heart).
pub fn bed_profile(t: f64) -> f64 {
    let c = t.clamp(0.0, 1.0);
    c * c * (3.0 - 2.0 * c)
}

/// The bed's two fields over a grid, (width/stride + 1) x (height/stride + 1), x fastest: the sheet's depths and the
/// ground's carve.
pub struct BedFields {
    pub depths: Vec<f32>,
    pub carve: Vec<f32>,
}

/// bedHalo's answer: each tile's water corners in a band `tp` deep round the 128-tile map, `dim` a row (the map's own
/// tiles left 0).
pub struct BedHalo {
    pub tp: usize,
    pub dim: usize,
    pub bits: Vec<u8>,
}

/// bedFields: every grid vertex's bed depth and carve, or None where no vertex is wet. A vertex is wet when every
/// tile meeting it calls that corner water (the drawn table); a tile past the map's edge is no vote. `bytes` is the
/// converted tilemap, `tile_dim` a row; `halo` (stride 1 only) adds the neighbours' votes and banks.
pub fn bed_fields(
    bytes: &[u8],
    stride: usize,
    tile_dim: usize,
    width: usize,
    height: usize,
    halo: Option<&BedHalo>,
) -> Option<BedFields> {
    let table = water_mask_table(true);
    if let (Some(h), 1) = (halo, stride) {
        return halo_bed_fields(bytes, tile_dim, width, height, &table, h);
    }
    let (gx, gz) = (width / stride + 1, height / stride + 1);
    let mut wet = vec![false; gx * gz];
    let mut any = false;
    for vz in 0..gz {
        let cz = vz * stride;
        let (south, north) = (cz > 0, cz < height);
        for vx in 0..gx {
            let cx = vx * stride;
            let (west, east) = (cx > 0, cx < width);
            let bits = |x: usize, z: usize| table[bytes[z * tile_dim + x] as usize];
            // the tile south-west of a vertex votes its corner bit 3, south-east 2, north-west 1, north-east 0
            if (south && west && bits(cx - 1, cz - 1) & 8 == 0)
                || (south && east && bits(cx, cz - 1) & 4 == 0)
                || (north && west && bits(cx - 1, cz) & 2 == 0)
                || (north && east && bits(cx, cz) & 1 == 0)
                || !((south || north) && (west || east))
            {
                continue;
            }
            wet[vz * gx + vx] = true;
            any = true;
        }
    }
    if !any {
        return None;
    }
    let d = chamfer(&wet, gx, gz);
    let unit = stride as f64 * TILE_UNITS / 3.0;
    let mut f = BedFields { depths: vec![0.0; gx * gz], carve: vec![0.0; gx * gz] };
    for i in 0..gx * gz {
        if wet[i] {
            f.depths[i] = depth_at(d[i], unit);
            f.carve[i] = carve_at(d[i], unit);
        }
    }
    flush_puddles(&mut f.carve, bytes, tile_dim, width, height, stride, gx, gz);
    Some(f)
}

fn depth_at(d: f32, unit: f64) -> f32 {
    (BED_DEPTH * bed_profile(d.min(BIG) as f64 * unit / BED_RAMP)) as f32
}

/// The ground's carve at a chamfer distance: nothing within a cell of the bank, then the bed's profile.
fn carve_at(d: f32, unit: f64) -> f32 {
    (BED_DEPTH * bed_profile((d as f64 - SHELF_CHAMFER as f64).min(BIG as f64) * unit / BED_RAMP)) as f32
}

/// A vertex touching a puddle tile is not carved: its water's edge is the art's, anywhere in the tile.
#[allow(clippy::too_many_arguments)]
fn flush_puddles(
    carve: &mut [f32],
    bytes: &[u8],
    tile_dim: usize,
    width: usize,
    height: usize,
    stride: usize,
    gx: usize,
    gz: usize,
) {
    for tz in 0..height {
        for tx in 0..width {
            if !PUDDLE_RECORDS.contains(&(bytes[tz * tile_dim + tx] >> 2)) {
                continue;
            }
            let (x0, z0) = (tx / stride, tz / stride);
            for (vx, vz) in [(x0, z0), (x0 + 1, z0), (x0, z0 + 1), (x0 + 1, z0 + 1)] {
                if vx < gx && vz < gz {
                    carve[vz * gx + vx] = 0.0;
                }
            }
        }
    }
}

fn halo_bed_fields(
    bytes: &[u8],
    tile_dim: usize,
    width: usize,
    height: usize,
    table: &[u8; 256],
    halo: &BedHalo,
) -> Option<BedFields> {
    let pad = halo.tp as i64 - 1;
    let (gx, gz) = (width + 1, height + 1);
    let (ex, ez) = (gx + 2 * pad as usize, gz + 2 * pad as usize);
    let bits_at = |tx: i64, tz: i64| {
        if tx >= 0 && tz >= 0 && tx < width as i64 && tz < height as i64 {
            table[bytes[tz as usize * tile_dim + tx as usize] as usize]
        } else {
            halo.bits[(tz + halo.tp as i64) as usize * halo.dim + (tx + halo.tp as i64) as usize]
        }
    };
    let mut wet = vec![false; ex * ez];
    let mut any = false;
    for vz in 0..ez {
        let cz = vz as i64 - pad;
        for vx in 0..ex {
            let cx = vx as i64 - pad;
            if bits_at(cx - 1, cz - 1) & 8 != 0
                && bits_at(cx, cz - 1) & 4 != 0
                && bits_at(cx - 1, cz) & 2 != 0
                && bits_at(cx, cz) & 1 != 0
            {
                wet[vz * ex + vx] = true;
                any |= cx >= 0 && cz >= 0 && cx < gx as i64 && cz < gz as i64;
            }
        }
    }
    if !any {
        return None;
    }
    let d = chamfer(&wet, ex, ez);
    let unit = TILE_UNITS / 3.0;
    let mut f = BedFields { depths: vec![0.0; gx * gz], carve: vec![0.0; gx * gz] };
    let p = pad as usize;
    for z in 0..gz {
        for x in 0..gx {
            let i = (z + p) * ex + x + p;
            if wet[i] {
                f.depths[z * gx + x] = depth_at(d[i], unit);
                f.carve[z * gx + x] = carve_at(d[i], unit);
            }
        }
    }
    flush_puddles(&mut f.carve, bytes, tile_dim, width, height, 1, gx, gz);
    Some(f)
}

/// The 3-4 chamfer from every dry vertex (3 a step, 4 a diagonal); a wet vertex with no bank in the grid keeps BIG.
fn chamfer(wet: &[bool], gx: usize, gz: usize) -> Vec<f32> {
    let mut d: Vec<f32> = wet.iter().map(|&w| if w { BIG } else { 0.0 }).collect();
    for z in 0..gz {
        for x in 0..gx {
            let i = z * gx + x;
            if !wet[i] {
                continue;
            }
            let mut v = d[i];
            if x > 0 {
                v = v.min(d[i - 1] + 3.0);
            }
            if z > 0 {
                v = v.min(d[i - gx] + 3.0);
                if x > 0 {
                    v = v.min(d[i - gx - 1] + 4.0);
                }
                if x < gx - 1 {
                    v = v.min(d[i - gx + 1] + 4.0);
                }
            }
            d[i] = v;
        }
    }
    for z in (0..gz).rev() {
        for x in (0..gx).rev() {
            let i = z * gx + x;
            if !wet[i] {
                continue;
            }
            let mut v = d[i];
            if x < gx - 1 {
                v = v.min(d[i + 1] + 3.0);
            }
            if z < gz - 1 {
                v = v.min(d[i + gx] + 3.0);
                if x < gx - 1 {
                    v = v.min(d[i + gx + 1] + 4.0);
                }
                if x > 0 {
                    v = v.min(d[i + gx - 1] + 4.0);
                }
            }
            d[i] = v;
        }
    }
    d
}

/// bedHalo: the neighbours' tiles BED_HALO_TILES past the map's edge, each classed and marched by its own pixel's law
/// off its own kernel (the ghost), so two pixels carve a shared seam vertex from the same tiles.
pub fn bed_halo(ground: &impl HeightSource, px: i32, py: i32) -> BedHalo {
    let (tp, side) = (BED_HALO_TILES as i32, WORLD_MAP_TILE_DIM as i32);
    let dim = (side + 2 * tp) as usize;
    let (table, lookup) = (water_mask_table(true), lookup_table());
    let mut ghost = Ghost::new(ground, px, py);
    let mut bits = vec![0u8; dim * dim];
    // a corner of a neighbour's tile: its class in ITS frame (its index's jitter, its latitude)
    let mut corner = |x: i32, z: i32, dx: i32, dz: i32| {
        let h = (ghost.sample(x, z) as f32 as f64 * crate::sampler::MAX_TERRAIN_HEIGHT) as f32;
        tile_data_at(h, (x - dx * side) as usize, (z + dz * side) as usize, px + dx, py + dz)
    };
    for tz in -tp..side + tp {
        // the map's Y runs south: a tile before row 0 is the south neighbour's (py + 1)
        let dz = if tz < 0 {
            1
        } else if tz >= side {
            -1
        } else {
            0
        };
        for tx in -tp..side + tp {
            let dx = if tx < 0 {
                -1
            } else if tx >= side {
                1
            } else {
                0
            };
            if dx == 0 && dz == 0 {
                continue;
            }
            let b = [
                corner(tx, tz, dx, dz),
                corner(tx + 1, tz, dx, dz),
                corner(tx, tz + 1, dx, dz),
                corner(tx + 1, tz + 1, dx, dz),
            ];
            let shape = (b[0] & 1) | (b[1] & 1) << 1 | (b[2] & 1) << 2 | (b[3] & 1) << 3;
            let ring = (b.iter().map(|&v| v as usize).sum::<usize>()) >> 2;
            bits[(tz + tp) as usize * dim + (tx + tp) as usize] =
                table[convert_tile(lookup[shape as usize | ring << 4]) as usize];
        }
    }
    BedHalo { tp: tp as usize, dim, bits }
}

/// bedNearEdge: whether a tilemap's water comes within the halo's reach of the map's edge.
pub fn bed_near_edge(bytes: &[u8]) -> bool {
    let (side, reach) = (WORLD_MAP_TILE_DIM, BED_HALO_TILES);
    let table = water_mask_table(true);
    (0..side).any(|z| {
        let band = z < reach || z >= side - reach;
        (0..side).any(|x| (band || x < reach || x >= side - reach) && table[bytes[z * side + x] as usize] != 0)
    })
}

/// carveBed: a copy of the grid with every vertex lowered by its carve (a strided grid's skirt follows its edge
/// vertex) and the normals re-lit where the carve made a slope (central differences, clamped at the edge).
pub fn carve_bed(grid: &Grid, carve: &[f32], gx: usize, gz: usize) -> Grid {
    let (mut p, mut nm) = (grid.positions.clone(), grid.normals.clone());
    let g = gx * gz;
    for i in 0..g {
        if carve[i] > 0.0 {
            p[i * 3 + 1] -= carve[i];
        }
    }
    if p.len() > g * 3 && gx == gz {
        let mut o = g;
        for e in 0..4 {
            for i in 0..gx {
                let src = crate::surface::edge_vertex(e, i as i32, gx as i32) as usize;
                p[o * 3 + 1] -= carve[src];
                o += 1;
            }
        }
    }
    let y = |p: &[f32], x: i64, z: i64| {
        p[(z.clamp(0, gz as i64 - 1) as usize * gx + x.clamp(0, gx as i64 - 1) as usize) * 3 + 1] as f64
    };
    let pos = &grid.positions;
    let cell_x = if gx > 1 { pos[3] as f64 - pos[0] as f64 } else { TILE_UNITS };
    let cell_z = if gz > 1 { pos[gx * 3 + 2] as f64 - pos[2] as f64 } else { TILE_UNITS };
    for z in 0..gz {
        for x in 0..gx {
            let i = z * gx + x;
            let lowered = carve[i] > 0.0
                || carve[z * gx + x.saturating_sub(1)] > 0.0
                || carve[z * gx + (x + 1).min(gx - 1)] > 0.0
                || carve[z.saturating_sub(1) * gx + x] > 0.0
                || carve[(z + 1).min(gz - 1) * gx + x] > 0.0;
            if !lowered {
                continue;
            }
            let (xi, zi) = (x as i64, z as i64);
            let nx = (y(&p, xi - 1, zi) - y(&p, xi + 1, zi)) / (2.0 * cell_x);
            let nz = (y(&p, xi, zi - 1) - y(&p, xi, zi + 1)) / (2.0 * cell_z);
            let l = hypot(&[nx, 1.0, nz]);
            nm[i * 3] = (nx / l) as f32;
            nm[i * 3 + 1] = (1.0 / l) as f32;
            nm[i * 3 + 2] = (nz / l) as f32;
        }
    }
    Grid { positions: p, normals: nm }
}

/// sheetDepthsOf: the sheet's depths - a wet vertex its bed's, a bank vertex beside one 0 (where the foam lies), and
/// SHEET_NO_BED elsewhere (water on ground the carve never reached).
pub fn sheet_depths_of(depths: &[f32], gx: usize, gz: usize) -> Vec<f32> {
    let mut out = vec![0.0; depths.len()];
    for z in 0..gz {
        for x in 0..gx {
            let i = z * gx + x;
            if depths[i] > 0.0 {
                out[i] = depths[i];
                continue;
            }
            let bank = (z.saturating_sub(1)..=(z + 1).min(gz - 1))
                .any(|nz| (x.saturating_sub(1)..=(x + 1).min(gx - 1)).any(|nx| depths[nz * gx + nx] > 0.0));
            out[i] = if bank { 0.0 } else { SHEET_NO_BED };
        }
    }
    out
}

/// One grid's bed, whole.
pub struct WaterBed {
    /// What the ground moved (the carve).
    pub depths: Vec<f32>,
    /// The sheet's own depths, attribute 1.
    pub sheet_depths: Vec<f32>,
    /// The ground to draw, carved.
    pub ground: Grid,
    pub gx: usize,
    pub gz: usize,
}

/// waterBedOf over a pixel's 128-tile map: None where the grid holds no wet vertex (the ground draws as built and the
/// water lies on it). `halo` is bed_halo's band for a near grid whose water comes near its edge.
pub fn water_bed_of(grid: &Grid, bytes: &[u8], stride: usize, halo: Option<&BedHalo>) -> Option<WaterBed> {
    let t = WORLD_MAP_TILE_DIM;
    let f = bed_fields(bytes, stride, t, t, t, halo)?;
    let (gx, gz) = (t / stride + 1, t / stride + 1);
    let ground = carve_bed(grid, &f.carve, gx, gz);
    Some(WaterBed { sheet_depths: sheet_depths_of(&f.depths, gx, gz), depths: f.carve, ground, gx, gz })
}

/// The bed as the world builds it (src/world/terrain/terrainGen.js restrideGrid): with the halo at stride 1 when water nears an edge.
pub fn pixel_bed(
    ground: &impl HeightSource,
    px: i32,
    py: i32,
    grid: &Grid,
    bytes: &[u8],
    stride: usize,
) -> Option<WaterBed> {
    let halo = (stride == 1 && bed_near_edge(bytes)).then(|| bed_halo(ground, px, py));
    water_bed_of(grid, bytes, stride, halo.as_ref())
}

/// tilemapRectHasWater: does the `width` x `height` corner of a `dim`-wide tilemap carry any drawn water.
pub fn tilemap_rect_has_water(bytes: &[u8], dim: usize, width: usize, height: usize) -> bool {
    let table = water_mask_table(true);
    (0..height.min(dim)).any(|y| (0..width.min(dim)).any(|x| table[bytes[y * dim + x] as usize] != 0))
}

/// buildWaterIndices over a pixel's 128-tile map: the grid's quads (its layout, two triangles a cell) whose tiles
/// carry any water corner; None when none does. The skirt is never water.
pub fn build_water_indices(bytes: &[u8], stride: usize) -> Option<Vec<u32>> {
    let t = WORLD_MAP_TILE_DIM;
    let table = water_mask_table(true);
    let g = t / stride + 1;
    let mut out = Vec::new();
    for z in 0..g - 1 {
        for x in 0..g - 1 {
            let wet = (z * stride..(z + 1) * stride)
                .any(|tz| (x * stride..(x + 1) * stride).any(|tx| table[bytes[tz * t + tx] as usize] != 0));
            if !wet {
                continue;
            }
            let i0 = (z * g + x) as u32;
            let (i1, i2) = (i0 + 1, i0 + g as u32);
            out.extend([i0, i2, i2 + 1, i0, i2 + 1, i1]);
        }
    }
    (!out.is_empty()).then_some(out)
}

/// The climate's water (ground record 0, GetColor32's RGBA) averaged to the sheet's body colour, 0..1.
pub fn body_color(record0: &dfo_assets::baseimage::Rgba) -> [f32; 3] {
    let mut sum = [0.0f64; 3];
    let n = (record0.colors.len() / 4).max(1) as f64;
    for c in record0.colors.chunks_exact(4) {
        for k in 0..3 {
            sum[k] += c[k] as f64;
        }
    }
    sum.map(|s| (s / n / 255.0) as f32)
}

/// A pixel's water sheet for dfo-render's ScenePasses, or None when its tilemap carries no water: the sheet's quads
/// over the grid as it stood, with the bed's depths when one was carved (else SHEET_NO_BED throughout). `model` places
/// the pixel; `puddles` are water::puddle_masks of its ground archive.
pub fn water_sheet(
    grid: &Grid,
    bed: Option<&WaterBed>,
    bytes: &[u8],
    stride: usize,
    model: [f32; 16],
    body_color: [f32; 3],
    puddles: Vec<PuddleMask>,
) -> Option<WaterSheet> {
    let indices = build_water_indices(bytes, stride)?;
    let depths = match bed {
        // the sheet's own depths cover the g*g grid; the skirt is never indexed
        Some(b) => {
            let mut d = b.sheet_depths.clone();
            d.resize(grid.positions.len() / 3, SHEET_NO_BED);
            d
        }
        None => vec![SHEET_NO_BED; grid.positions.len() / 3],
    };
    Some(WaterSheet {
        positions: grid.positions.clone(),
        depths,
        indices,
        model,
        tile_size: TILE_UNITS as f32,
        tile_dim: WORLD_MAP_TILE_DIM as u32,
        tilemap: bytes.to_vec(),
        corners: water_mask_table(true).to_vec(),
        body_color,
        puddles,
        open: false,
    })
}

/// windStrength01: a wind row's strength 0..1 on the sky's scale; None is calm.
pub fn wind_strength01(wind: Option<[f64; 2]>) -> f64 {
    wind.map_or(0.0, |w| ((hypot(&w) - WIND_ROW_CALM) / WIND_ROW_SPAN).clamp(0.0, 1.0))
}

/// waterUniforms as dfo-render's WaterFrame: the clock in real seconds (0 when `still`), the eased wind row (None is
/// calm, the direction the row's), the front's rain 0..1, and the sky's zenith and horizon (None the default day).
pub fn water_frame(
    seconds: f64,
    wind: Option<[f64; 2]>,
    rain: f64,
    sky: Option<([f32; 3], [f32; 3])>,
    still: bool,
) -> WaterFrame {
    let base = WaterFrame::default();
    let mut dir = [0.7f64, (1.0f64 - 0.49).sqrt()];
    if let Some(w) = wind {
        let m = hypot(&w);
        if m > 1e-9 {
            dir = [w[0] / m, w[1] / m];
        }
    }
    let (sky_zenith, sky_horizon) = sky.unwrap_or((base.sky_zenith, base.sky_horizon));
    WaterFrame {
        seconds: if still { 0.0 } else { seconds as f32 },
        wind_dir: dir.map(|v| v as f32),
        wind_strength: wind_strength01(wind) as f32,
        // `rain || 0`: NaN is dry
        rain: if rain.is_nan() { 0.0 } else { rain.clamp(0.0, 1.0) as f32 },
        sky_zenith,
        sky_horizon,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat_grid(g: usize) -> Grid {
        let mut positions = Vec::new();
        for z in 0..g {
            for x in 0..g {
                positions.extend([x as f32 * 6.4, 10.0, z as f32 * 6.4]);
            }
        }
        let normals = [0.0, 1.0, 0.0].repeat(g * g);
        Grid { positions, normals }
    }

    /// A 128-tile map of grass (record 2) with a square pond of bare water.
    fn pond(x0: usize, x1: usize) -> Vec<u8> {
        let mut b = vec![2u8 << 2; 128 * 128];
        for z in x0..x1 {
            for x in x0..x1 {
                b[z * 128 + x] = 0;
            }
        }
        b
    }

    #[test]
    fn a_pond_is_carved_to_its_heart_and_its_bank_stays() {
        let bytes = pond(40, 80);
        let f = bed_fields(&bytes, 1, 128, 128, 128, None).unwrap();
        let g = 129;
        // the heart: far past the ramp from every bank
        assert_eq!(f.depths[60 * g + 60], BED_DEPTH as f32);
        assert_eq!(f.carve[60 * g + 60], BED_DEPTH as f32);
        // the bank vertex (the pond's edge row) is dry; one cell in is wet but not carved (the shelf)
        assert_eq!(f.depths[60 * g + 40], 0.0);
        assert!(f.depths[60 * g + 41] > 0.0);
        assert_eq!(f.carve[60 * g + 41], 0.0);
        // the profile rises off the bank
        assert!(f.depths[60 * g + 42] > f.depths[60 * g + 41]);
        let sheet = sheet_depths_of(&f.depths, g, g);
        assert_eq!(sheet[60 * g + 40], 0.0, "the bank beside water is foam, 0");
        assert_eq!(sheet[10 * g + 10], SHEET_NO_BED, "dry land far off is no bed");
    }

    #[test]
    fn no_water_no_bed_no_sheet() {
        let bytes = vec![2u8 << 2; 128 * 128];
        assert!(bed_fields(&bytes, 1, 128, 128, 128, None).is_none());
        assert!(build_water_indices(&bytes, 1).is_none());
        assert!(!tilemap_rect_has_water(&bytes, 128, 128, 128));
        let grid = flat_grid(129);
        assert!(water_sheet(&grid, None, &bytes, 1, IDENTITY, [0.0; 3], Vec::new()).is_none());
    }

    #[test]
    fn a_puddle_tile_keeps_its_ground() {
        let mut bytes = pond(40, 80);
        bytes[60 * 128 + 60] = 9 << 2; // a shallow-water tile in the pond's heart
        let f = bed_fields(&bytes, 1, 128, 128, 128, None).unwrap();
        assert_eq!(f.carve[60 * 129 + 60], 0.0);
        assert_eq!(f.carve[61 * 129 + 61], 0.0);
        assert!(f.depths[60 * 129 + 60] > 0.0, "the sheet still knows its depth");
    }

    #[test]
    fn the_carve_lowers_the_ground_and_tilts_its_slopes() {
        let bytes = pond(40, 80);
        let grid = flat_grid(129);
        let bed = water_bed_of(&grid, &bytes, 1, None).unwrap();
        assert_eq!(bed.ground.positions[(60 * 129 + 60) * 3 + 1], 10.0 - BED_DEPTH as f32);
        assert_eq!(grid.positions[(60 * 129 + 60) * 3 + 1], 10.0, "the input is untouched");
        // on the slope off the west bank the normal leans east (toward the deeper water)
        let n = &bed.ground.normals[(60 * 129 + 44) * 3..][..3];
        assert!(n[0] > 0.0 && n[1] < 1.0);
        let sheet = water_sheet(&grid, Some(&bed), &bytes, 1, IDENTITY, [0.1; 3], Vec::new()).unwrap();
        assert!(sheet.check().is_ok());
        assert_eq!(sheet.indices.len(), 40 * 40 * 6);
    }

    #[test]
    fn a_strided_quad_is_wet_when_any_tile_is() {
        let mut bytes = vec![2u8 << 2; 128 * 128];
        bytes[5 * 128 + 6] = 0;
        let idx = build_water_indices(&bytes, 4).unwrap();
        // quad (1, 1) of the 33-wide grid
        assert_eq!(idx, vec![34, 67, 68, 34, 68, 35]);
        assert!(tilemap_rect_has_water(&bytes, 128, 7, 6) && !tilemap_rect_has_water(&bytes, 128, 6, 6));
    }

    #[test]
    fn the_frame_takes_the_wind_and_clamps_the_rain() {
        let f = water_frame(3.0, Some([0.0, 0.0]), 2.0, None, false);
        assert_eq!(f.wind_dir, WaterFrame::default().wind_dir);
        assert_eq!((f.wind_strength, f.rain, f.seconds), (0.0, 1.0, 3.0));
        let f = water_frame(3.0, Some([0.3, 0.4]), 0.5, None, true);
        assert_eq!((f.wind_dir, f.wind_strength, f.seconds), ([0.6, 0.8], 1.0, 0.0));
        assert_eq!(BED_HALO_TILES, 4);
    }
}
