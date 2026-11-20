//! The sea's own surface over one streamed pixel (src/world/deepWater/deepWaterSurface.js, the mod's
//! WaterSurfaceManager.BuildSurfaceMesh): flat, pixel-local, y 0 (the host lifts it to the sea plus
//! [`SURFACE_RENDER_Y_OFFSET`]). Its cells are the clipped and water tiles, the visually wet cells the bake or the
//! pixel's heights call water, grown along the edges toward a wet neighbour and feathered four cells out; then either
//! one quad for a fully submerged pure-ocean pixel or the cells merged into rectangles.

use super::bake::DeepWatersBake;
use super::cap::should_clip_promoted_water_texel;
use super::tile::{
    cell_contains_water_tile, is_cell_visually_wet, map_data_fully_submerged, map_data_has_water, DeepWaterTileData,
};
use crate::seafloor::{clamp01, is_local_point_pure_water_tile, is_local_point_water, MapData, TILE_WORLD_SIZE};
use crate::tiles::WORLD_MAP_TILE_DIM;
use crate::HeightSource;

pub const SURFACE_GRID_RESOLUTION: usize = 128;
const SHORELINE_SEED_SCAN_CELLS: usize = 32;
const SHORELINE_SURFACE_FEATHER_CELLS: i32 = 4;
/// SurfaceRenderYOffset: the surface's height over the sea's own.
pub const SURFACE_RENDER_Y_OFFSET: f64 = 0.03;

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * clamp01(t)
}

/// The surface's buffers, pixel-local. `cells` is the 128 x 128 mask (`z * 128 + x`), None for the one-quad case.
pub struct SurfaceMesh {
    pub positions: Vec<f32>,
    pub uvs: Vec<f32>,
    pub indices: Vec<u32>,
    pub cells: Option<Vec<u8>>,
}

/// What BuildSurfaceMesh reads of a pixel.
pub struct SurfaceInput<'b, 'a, G: HeightSource> {
    pub map_pixel: (i32, i32),
    pub map_data: MapData<'b>,
    /// The pixel's converted tilemap, unpatched (`z * 128 + x`).
    pub tilemap_bytes: Option<&'b [u8]>,
    pub tile: Option<&'b DeepWaterTileData<'b, 'a, G>>,
    pub bake: Option<&'b DeepWatersBake<'a, G>>,
}

/// ShouldHaveSurface: the pixel has water, or the bake gives it or a cardinal neighbour sea.
pub fn should_have_surface<G: HeightSource>(
    px: i32,
    py: i32,
    m: &MapData,
    bake: Option<&DeepWatersBake<'_, G>>,
) -> bool {
    map_data_has_water(m) || bake.is_some_and(|b| b.map_pixel_or_cardinal_neighbor_has_water_cells(px, py))
}

impl<G: HeightSource> SurfaceInput<'_, '_, G> {
    fn baked_water(&self, fx: f64, fz: f64) -> bool {
        self.bake.is_some_and(|b| b.is_water_at(self.map_pixel.0, self.map_pixel.1, fx, fz))
    }

    fn clipped_tile_in_cell(&self, cx: usize, cz: usize, res: usize) -> bool {
        let Some(tm) = self.tilemap_bytes else { return false };
        let n = WORLD_MAP_TILE_DIM;
        let (x0, x1) = ((cx * n / res).min(n - 1), (((cx + 1) * n - 1) / res).min(n - 1));
        let (z0, z1) = ((cz * n / res).min(n - 1), (((cz + 1) * n - 1) / res).min(n - 1));
        (z0..=z1).any(|i| (x0..=x1).any(|j| should_clip_promoted_water_texel(&self.map_data, tm[i * n + j], j, i, n)))
    }

    fn sample_water(&self, fx: f64, fz: f64) -> bool {
        if is_local_point_water(&self.map_data, fx, fz) {
            return true;
        }
        let Some(t) = self.tile else { return false };
        if !t.is_ocean_connected || !t.has_distance_field() {
            return false;
        }
        is_local_point_pure_water_tile(&self.map_data, fx, fz)
            && t.is_baked_water(fx * TILE_WORLD_SIZE, fz * TILE_WORLD_SIZE)
    }

    /// Any of four quarter-points (and, for the baked shore, the centre first) water by `f`.
    fn quarters(cx: usize, cz: usize, res: usize, centre: bool, f: impl Fn(f64, f64) -> bool) -> bool {
        let r = res as f64;
        let (a, b, c, d) = (cx as f64 / r, (cx + 1) as f64 / r, cz as f64 / r, (cz + 1) as f64 / r);
        (centre && f(lerp(a, b, 0.5), lerp(c, d, 0.5)))
            || f(lerp(a, b, 0.25), lerp(c, d, 0.25))
            || f(lerp(a, b, 0.75), lerp(c, d, 0.25))
            || f(lerp(a, b, 0.25), lerp(c, d, 0.75))
            || f(lerp(a, b, 0.75), lerp(c, d, 0.75))
    }

    fn baked_shore_cell(&self, cx: usize, cz: usize, res: usize) -> bool {
        self.bake.is_some() && res > 0 && Self::quarters(cx, cz, res, true, |x, z| self.baked_water(x, z))
    }

    fn surface_cell_water(&self, cx: usize, cz: usize, res: usize) -> bool {
        if self.clipped_tile_in_cell(cx, cz, res) || cell_contains_water_tile(&self.map_data, cx, cz, res) {
            return true;
        }
        if !is_cell_visually_wet(&self.map_data, cx, cz, res) {
            return false;
        }
        self.baked_shore_cell(cx, cz, res) || Self::quarters(cx, cz, res, false, |x, z| self.sample_water(x, z))
    }

    fn neighbor_shoreline(&self, cells: &mut [u8], n: usize) {
        let Some(b) = self.bake else { return };
        if !self.tile.is_some_and(|t| t.is_ocean_connected) {
            return;
        }
        let (px, py) = self.map_pixel;
        let has = |x: i32, y: i32| b.map_pixel_has_water_cells(x, y) || b.map_pixel_has_fine_water_cells(x, y);
        let (w, e, s, nn) = (has(px - 1, py), has(px + 1, py), has(px, py - 1), has(px, py + 1));
        if !w && !e && !s && !nn {
            return;
        }
        let m = &self.map_data;
        let mut visited = vec![false; n * n];
        let mut queue = std::collections::VecDeque::new();
        let enqueue =
            |x: i32, z: i32, visited: &mut Vec<bool>, queue: &mut std::collections::VecDeque<(usize, usize)>| {
                if x >= 0 && z >= 0 && x < n as i32 && z < n as i32 && !visited[z as usize * n + x as usize] {
                    visited[z as usize * n + x as usize] = true;
                    if is_cell_visually_wet(m, x as usize, z as usize, n) {
                        queue.push_back((x as usize, z as usize));
                    }
                }
            };
        let first = |sx: i32, stx: i32, sz: i32, stz: i32, visited: &mut Vec<bool>, queue: &mut _| {
            for i in 0..SHORELINE_SEED_SCAN_CELLS.min(n) as i32 {
                let (x, z) = (sx + stx * i, sz + stz * i);
                if !(x >= 0 && z >= 0 && x < n as i32 && z < n as i32) {
                    break;
                }
                if is_cell_visually_wet(m, x as usize, z as usize, n) {
                    enqueue(x, z, visited, queue);
                    break;
                }
            }
        };
        let last = n as i32 - 1;
        // west, east, then row z = 0 for mapPixelY - 1 and z = n - 1 for mapPixelY + 1, the C#'s pairing
        for i in 0..n as i32 {
            if w {
                first(0, 1, i, 0, &mut visited, &mut queue);
            }
        }
        for i in 0..n as i32 {
            if e {
                first(last, -1, i, 0, &mut visited, &mut queue);
            }
        }
        for i in 0..n as i32 {
            if s {
                first(i, 0, 0, 1, &mut visited, &mut queue);
            }
        }
        for i in 0..n as i32 {
            if nn {
                first(i, 0, last, -1, &mut visited, &mut queue);
            }
        }
        while let Some((x, z)) = queue.pop_front() {
            cells[z * n + x] = 1;
            let (x, z) = (x as i32, z as i32);
            for (dx, dz) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                if x + dx >= 0 && z + dz >= 0 && x + dx < n as i32 && z + dz < n as i32 {
                    let k = (z + dz) as usize * n + (x + dx) as usize;
                    if !visited[k] {
                        visited[k] = true;
                        if is_cell_visually_wet(m, (x + dx) as usize, (z + dz) as usize, n) {
                            queue.push_back(((x + dx) as usize, (z + dz) as usize));
                        }
                    }
                }
            }
        }
    }

    fn feather(&self, cells: &mut [u8], n: usize) {
        let mut depth = vec![0i32; n * n];
        let mut queue = std::collections::VecDeque::new();
        for i in 0..n {
            for j in 0..n {
                if cells[i * n + j] != 0 {
                    depth[i * n + j] = 1;
                    queue.push_back((j, i));
                }
            }
        }
        while let Some((x, z)) = queue.pop_front() {
            let d = depth[z * n + x];
            if d > SHORELINE_SURFACE_FEATHER_CELLS {
                continue;
            }
            for k in -1i32..=1 {
                for l in -1i32..=1 {
                    if l == 0 && k == 0 {
                        continue;
                    }
                    let (x2, z2) = (x as i32 + l, z as i32 + k);
                    if x2 < 0 || z2 < 0 || x2 >= n as i32 || z2 >= n as i32 {
                        continue;
                    }
                    let (x2, z2) = (x2 as usize, z2 as usize);
                    if depth[z2 * n + x2] != 0 {
                        continue;
                    }
                    depth[z2 * n + x2] = d + 1;
                    if is_cell_visually_wet(&self.map_data, x2, z2, n) || self.baked_shore_cell(x2, z2, n) {
                        cells[z2 * n + x2] = 1;
                        queue.push_back((x2, z2));
                    }
                }
            }
        }
    }
}

/// AppendSurfaceQuad: two triangles, Unity's winding (0, 2, 1), (0, 3, 2).
fn quad(x0: f64, x1: f64, z0: f64, z1: f64, out: &mut SurfaceMesh) {
    let s = TILE_WORLD_SIZE;
    let count = (out.positions.len() / 3) as u32;
    let (a, b, c, d) = (x0 * s, x1 * s, z0 * s, z1 * s);
    for v in [a, 0.0, c, b, 0.0, c, b, 0.0, d, a, 0.0, d] {
        out.positions.push(v as f32);
    }
    for v in [x0, z0, x1, z0, x1, z1, x0, z1] {
        out.uvs.push(v as f32);
    }
    out.indices.extend_from_slice(&[count, count + 2, count + 1, count, count + 3, count + 2]);
}

/// BuildSurfaceMesh: None when no cell is water.
pub fn build_surface_mesh<G: HeightSource>(p: &SurfaceInput<'_, '_, G>) -> Option<SurfaceMesh> {
    let n = SURFACE_GRID_RESOLUTION;
    let (px, py) = p.map_pixel;
    let own = map_data_has_water(&p.map_data);
    let baked = p.bake.is_some_and(|b| b.map_pixel_has_water_cells(px, py));
    let mut out = SurfaceMesh { positions: Vec::new(), uvs: Vec::new(), indices: Vec::new(), cells: None };
    // IsFullWaterTile
    let full = own
        && match p.bake {
            None => true,
            Some(b) => {
                b.map_pixel_has_water_cells(px, py)
                    && !b.map_pixel_has_land_cells(px, py)
                    && map_data_fully_submerged(&p.map_data)
            }
        };
    if full {
        quad(0.0, 1.0, 0.0, 1.0, &mut out);
        return Some(out);
    }
    let mut cells = vec![0u8; n * n];
    if own || baked {
        for i in 0..n {
            for j in 0..n {
                if p.surface_cell_water(j, i, n) {
                    cells[i * n + j] = 1;
                }
            }
        }
    }
    p.neighbor_shoreline(&mut cells, n);
    p.feather(&mut cells, n);
    let mut used = vec![false; n * n];
    for k in 0..n {
        for l in 0..n {
            if cells[k * n + l] == 0 || used[k * n + l] {
                continue;
            }
            let mut m = 1;
            while l + m < n && cells[k * n + l + m] != 0 && !used[k * n + l + m] {
                m += 1;
            }
            let mut rows = 1;
            while k + rows < n && (l..l + m).all(|c| cells[(k + rows) * n + c] != 0 && !used[(k + rows) * n + c]) {
                rows += 1;
            }
            for a in k..k + rows {
                for b in l..l + m {
                    used[a * n + b] = true;
                }
            }
            let r = n as f64;
            quad(l as f64 / r, (l + m) as f64 / r, k as f64 / r, (k + rows) as f64 / r, &mut out);
        }
    }
    if out.positions.is_empty() {
        return None;
    }
    out.cells = Some(cells);
    Some(out)
}
