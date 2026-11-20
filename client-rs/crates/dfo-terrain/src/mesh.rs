//! The near grid as a mesh dfo-render draws with its world program: one quad a tile, grouped into one draw per
//! ground record. The JS draws the same grid with a tilemap program (renderer.js TERRAIN_FS) that picks each tile's
//! record and turn per fragment; here each tile's quad carries that turn in its UVs, so the textured result is the
//! same without a tilemap pass. Not ported from TERRAIN_FS: the shore blends, road edges, ecotone, snow and water bed.

use dfo_render::{MeshData, MeshDraw, TexKey, IDENTITY};

use crate::surface::Grid;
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

/// The textured mesh of a stride-1 `grid` under `tilemap_bytes` (convertTile's bytes), records from TEXTURE.`archive`.
/// Its model is the identity: the caller places the pixel.
pub fn pixel_mesh(grid: &Grid, tilemap_bytes: &[u8], archive: u16) -> MeshData {
    let t = WORLD_MAP_TILE_DIM;
    let g = t + 1;
    assert_eq!(
        grid.positions.len(),
        g * g * 3,
        "pixel_mesh takes the stride-1 grid"
    );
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
        for (i, &byte) in tilemap_bytes
            .iter()
            .enumerate()
            .filter(|(_, b)| *b >> 2 == record)
        {
            let (x, z) = (i % t, i / t);
            let base = (m.positions.len() / 3) as u32;
            // corners (x, z), (x + 1, z), (x, z + 1), (x + 1, z + 1): buildTerrainIndices' i0, i1, i2, i3
            for (dx, dz) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let v = ((z + dz) * g + x + dx) * 3;
                m.positions.extend_from_slice(&grid.positions[v..v + 3]);
                m.normals.extend_from_slice(&grid.normals[v..v + 3]);
                m.uvs.extend(tile_uv(byte, dx as f32, dz as f32));
            }
            m.indices
                .extend([base, base + 2, base + 3, base, base + 3, base + 1]);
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
        let grid = Grid {
            positions: (0..g * g).flat_map(|i| [i as f32, 0.0, 0.0]).collect(),
            normals: vec![0.0; g * g * 3],
        };
        let mut bytes = vec![2 << 2; WORLD_MAP_TILE_DIM * WORLD_MAP_TILE_DIM];
        bytes[0] = 0;
        bytes[5] = 49 << 2 | 3;
        let m = pixel_mesh(&grid, &bytes, 302);
        assert_eq!(m.check().unwrap(), bytes.len() * 4);
        let recs: Vec<_> = m
            .draws
            .iter()
            .map(|d| (d.texture.record, d.index_count))
            .collect();
        assert_eq!(
            recs,
            vec![(0, 6), (2, (bytes.len() as u32 - 2) * 6), (49, 6)]
        );
        assert!(m.draws.iter().all(|d| d.texture.archive == 302));
        // record 49's one tile (x 5, z 0) is drawn last: corners 5, 6, 5 + 129, 6 + 129, turned by transform 3
        let n = m.positions.len() / 3;
        let xs: Vec<f32> = (n - 4..n).map(|v| m.positions[v * 3]).collect();
        assert_eq!(xs, [5.0, 6.0, 134.0, 135.0]);
        assert_eq!(
            &m.uvs[(n - 4) * 2..],
            &[1.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0]
        );
    }
}
