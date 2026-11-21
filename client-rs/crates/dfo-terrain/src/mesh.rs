//! A pixel's grid (near or far ring) as a mesh dfo-render draws with its world program: one quad a tile, grouped into one draw per
//! ground record. The JS draws the same grid with a tilemap program (src/render/renderer.js TERRAIN_FS) that picks each tile's
//! record and turn per fragment; here each tile's quad carries that turn in its UVs, so the textured result is the
//! same without a tilemap pass. Not ported from TERRAIN_FS: the shore blends, road edges, ecotone, snow and water bed.

use dfo_render::{MeshData, MeshDraw, TexKey, IDENTITY};

use crate::surface::{edge_vertex, Grid};
use crate::tiles::WORLD_MAP_TILE_DIM;

/// The tile set's records (MeshReader's 56).
const GROUND_RECORDS: u8 = 56;

/// TERRAIN_FS's ROT[t] * uv + TRANS[t] for a converted byte's low two bits.
pub fn tile_uv(transform: u8, u: f32, v: f32) -> [f32; 2] {
    match transform & 3 {
        0 => [u, v],
        1 => [v, 1.0 - u],
        2 => [1.0 - u, 1.0 - v],
        _ => [1.0 - v, u],
    }
}

/// The textured mesh of a `grid` at any stride under `tilemap_bytes` (convertTile's bytes), records from
/// TEXTURE.`archive`: one quad a tile, as the JS's tilemap program textures the far ring per fragment, and past stride 1
/// the skirt, each segment under its first tile. Its model is the identity: the caller places the pixel.
// shortcut: a quad per tile at every stride (about 65k vertices a pixel), so the far ring is no lighter than the near;
// merge runs of one record or texture per fragment before the stream draws many far pixels.
pub fn pixel_mesh(grid: &Grid, tilemap_bytes: &[u8], archive: u16) -> MeshData {
    let t = WORLD_MAP_TILE_DIM;
    let stride = grid_stride(grid.positions.len() / 3).expect("pixel_mesh takes a build_grid grid");
    let s = stride;
    let g = t / s + 1;
    let vertex = |a: &[f32], i: usize| [a[i * 3], a[i * 3 + 1], a[i * 3 + 2]];
    // A tile corner on a coarse cell: the plane of the cell's triangle it lies in (buildTerrainIndices' diagonal from
    // (0, 0) to (1, 1)), as the GPU interpolates the far grid, so a tile's quad lies on the ring's own surface.
    let corner = |a: &[f32], x: usize, z: usize| -> [f32; 3] {
        let (cx, cz) = ((x / s).min(g - 2), (z / s).min(g - 2));
        let (u, v) = ((x - cx * s) as f32 / s as f32, (z - cz * s) as f32 / s as f32);
        let at = |dx: usize, dz: usize| vertex(a, (cz + dz) * g + cx + dx);
        let (p00, p10, p01, p11) = (at(0, 0), at(1, 0), at(0, 1), at(1, 1));
        std::array::from_fn(|k| {
            if v >= u {
                p00[k] + u * (p11[k] - p01[k]) + v * (p01[k] - p00[k])
            } else {
                p00[k] + u * (p10[k] - p00[k]) + v * (p11[k] - p10[k])
            }
        })
    };
    let mut m = MeshData {
        positions: Vec::with_capacity(t * t * 12),
        normals: Vec::with_capacity(t * t * 12),
        uvs: Vec::with_capacity(t * t * 8),
        indices: Vec::with_capacity(t * t * 6),
        draws: Vec::new(),
        model: IDENTITY,
    };
    for record in 0..GROUND_RECORDS {
        let first = m.indices.len() as u32;
        for (i, &byte) in tilemap_bytes.iter().enumerate().filter(|(_, b)| *b >> 2 == record) {
            let (x, z) = (i % t, i / t);
            let base = (m.positions.len() / 3) as u32;
            // corners (x, z), (x + 1, z), (x, z + 1), (x + 1, z + 1): buildTerrainIndices' i0, i1, i2, i3
            for (dx, dz) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                m.positions.extend(corner(&grid.positions, x + dx, z + dz));
                m.normals.extend(corner(&grid.normals, x + dx, z + dz));
                m.uvs.extend(tile_uv(byte, dx as f32, dz as f32));
            }
            m.indices.extend([base, base + 2, base + 3, base, base + 3, base + 1]);
        }
        // the far ring's skirt: each edge segment hung under the tile it starts at, in both windings
        if stride > 1 {
            for e in 0..4 {
                for k in 0..g - 1 {
                    let tile = match e {
                        0 => k * s,
                        1 => (t - 1) * t + k * s,
                        2 => k * s * t,
                        _ => k * s * t + t - 1,
                    };
                    if tilemap_bytes[tile] >> 2 != record {
                        continue;
                    }
                    let base = (m.positions.len() / 3) as u32;
                    for (j, top) in [(k, true), (k + 1, true), (k, false), (k + 1, false)] {
                        let v = if top { edge_vertex(e, j as i32, g as i32) as usize } else { g * g + e * g + j };
                        m.positions.extend(vertex(&grid.positions, v));
                        m.normals.extend(vertex(&grid.normals, v));
                        m.uvs.extend(tile_uv(tilemap_bytes[tile], (j - k) as f32, if top { 0.0 } else { 1.0 }));
                    }
                    let (t0, t1, b0, b1) = (base, base + 1, base + 2, base + 3);
                    m.indices.extend([t0, b0, b1, t0, b1, t1, t0, b1, b0, t0, t1, b1]);
                }
            }
        }
        let count = m.indices.len() as u32 - first;
        if count > 0 {
            m.draws.push(MeshDraw {
                first_index: first,
                index_count: count,
                texture: TexKey::new(archive, record as u16, 0),
            });
        }
    }
    m
}

/// The stride a build_grid grid of `vertices` was built at (its skirt counted past stride 1).
fn grid_stride(vertices: usize) -> Option<usize> {
    let t = WORLD_MAP_TILE_DIM;
    [1, 2, 4, 8, 16, 32, 64, 128].into_iter().find(|&s| {
        let g = t / s + 1;
        vertices == g * g + if s > 1 { 4 * g } else { 0 }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turns_follow_the_shader_table() {
        // corner (1, 0) of a tile under each transform: ROT[t] * (1, 0) + TRANS[t]
        assert_eq!(tile_uv(0, 1.0, 0.0), [1.0, 0.0]);
        assert_eq!(tile_uv(1, 1.0, 0.0), [0.0, 0.0]);
        assert_eq!(tile_uv(2, 1.0, 0.0), [0.0, 1.0]);
        assert_eq!(tile_uv(3, 1.0, 0.0), [1.0, 1.0]);
    }

    #[test]
    fn one_quad_a_tile_one_draw_a_record() {
        let g = WORLD_MAP_TILE_DIM + 1;
        // each vertex's x is its grid index, so a quad's corners name the grid vertices they copied
        let grid =
            Grid { positions: (0..g * g).flat_map(|i| [i as f32, 0.0, 0.0]).collect(), normals: vec![0.0; g * g * 3] };
        let mut bytes = vec![2 << 2; WORLD_MAP_TILE_DIM * WORLD_MAP_TILE_DIM];
        bytes[0] = 0;
        bytes[5] = 49 << 2 | 3;
        let m = pixel_mesh(&grid, &bytes, 302);
        assert_eq!(m.check().unwrap(), bytes.len() * 4);
        let recs: Vec<_> = m.draws.iter().map(|d| (d.texture.record, d.index_count)).collect();
        assert_eq!(recs, vec![(0, 6), (2, (bytes.len() as u32 - 2) * 6), (49, 6)]);
        assert!(m.draws.iter().all(|d| d.texture.archive == 302));
        // record 49's one tile (x 5, z 0) is drawn last: corners 5, 6, 5 + 129, 6 + 129, turned by transform 3
        let n = m.positions.len() / 3;
        let xs: Vec<f32> = (n - 4..n).map(|v| m.positions[v * 3]).collect();
        assert_eq!(xs, [5.0, 6.0, 134.0, 135.0]);
        assert_eq!(&m.uvs[(n - 4) * 2..], &[1.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn the_far_ring_lies_on_its_coarse_grid() {
        let (s, t) = (4usize, WORLD_MAP_TILE_DIM);
        let g = t / s + 1;
        // a coarse grid whose height is a plane, plus its skirt: every tile corner must stand on the plane
        let f = |x: f32, z: f32| 0.5 * x - 0.25 * z;
        let mut positions: Vec<f32> = (0..g * g)
            .flat_map(|i| {
                let (x, z) = (((i % g) * s) as f32, ((i / g) * s) as f32);
                [x, f(x, z), z]
            })
            .collect();
        for e in 0..4 {
            for i in 0..g {
                let v = edge_vertex(e, i as i32, g as i32) as usize * 3;
                positions.extend([positions[v], positions[v + 1] - 40.0, positions[v + 2]]);
            }
        }
        let grid = Grid { normals: vec![0.0; positions.len()], positions };
        let bytes: Vec<u8> = (0..t * t).map(|i| ((i % 3) as u8) << 2).collect();
        let m = pixel_mesh(&grid, &bytes, 302);
        assert_eq!(m.check().unwrap(), (t * t + 4 * (g - 1)) * 4);
        let tiles = m.positions.chunks_exact(3).filter(|p| (p[1] - f(p[0], p[2])).abs() < 1e-4);
        assert_eq!(tiles.count(), t * t * 4 + 4 * (g - 1) * 2, "tile corners and the skirt's tops on the plane");
    }
}
