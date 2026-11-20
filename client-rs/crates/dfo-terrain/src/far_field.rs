//! Port of src/render/farField.js: the far field, the land past the far ring out to 393 km - its vertex data from the
//! worker's bytes (each vertex its cell's centre, its height the worker's ground, its colour the far ring's tint, the
//! summits' snow and the woods' canopy), and its cells' indices in the painter's order with the far ring's footprint
//! left out. With src/render/midRing.js plantCanopy and layGround, the two it calls.
//!
//! The JS builds a step at a time (a generator, the frame's share of a rebuild) and owns its GL buffers
//! (FarFieldMesh); here the build is whole and the buffers are the renderer's.

use dfo_js::jsmath::hypot;
use dfo_js::round;

use crate::floracover::{canopy_cover, expected_trees, FloraSpec, FLORA_GROUND, FLORA_LIFT};
use crate::midring::{far_field_side, FAR_CELL, FAR_RADIUS, FAR_REBUILD_DRIFT, FAR_SAMPLES};
use crate::sampler::{BASE_HEIGHT_SCALE, SCALED_BEACH_ELEVATION, TERRAIN_SIZE};
use crate::snowcap::{cap_share, whiten};

/// The far field's rim, the haze closed into the sky over its outer two fifths, and the far plane while it stands.
pub const FAR_RIM_END: f64 = (FAR_RADIUS - FAR_REBUILD_DRIFT) as f64 * FAR_CELL as f64 * TERRAIN_SIZE * 0.95;
pub const FAR_RIM_START: f64 = FAR_RIM_END * 0.6;
pub const FAR_LENS_FAR: f64 = (FAR_RADIUS + 1) as f64 * FAR_CELL as f64 * TERRAIN_SIZE * 1.5;

/// farFieldDisabled: `?farfield=off` in a launch's query.
pub fn far_field_disabled(search: &str) -> bool {
    let mut at = 0;
    while let Some(i) = search[at..].find("farfield=off") {
        let s = at + i;
        let before = search[..s].chars().last();
        let after = search[s + 12..].chars().next();
        if matches!(before, Some('?') | Some('&')) && !after.is_some_and(|c| c.is_alphanumeric() || c == '_') {
            return true;
        }
        at = s + 1;
    }
    false
}

/// A climate's trees as the far views draw them (render/farFlora.js floraOf's art): crown width, height, colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FloraArt {
    pub w: f64,
    pub h: f64,
    pub rgb: [f64; 3],
}

/// The near ground's mean tile colours (render/farFlora.js groundArt).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroundArt {
    pub dirt: [f64; 3],
    pub grass: [f64; 3],
    pub stone: [f64; 3],
}

/// A vertex's flora: its climate's spec and art, and its ground's art.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flora {
    pub spec: FloraSpec,
    pub art: Option<FloraArt>,
    pub ground: Option<GroundArt>,
}

fn js_byte(v: f64) -> u8 {
    dfo_js::to_uint32(round(v)) as u8
}

/// midRing.js plantCanopy: a vertex's canopy (cover, then colour) at `k`, answering its lift.
pub fn plant_canopy(canopy: &mut [u8], k: usize, trees: f64, art: Option<&FloraArt>) -> f64 {
    let cover = art.map_or(0.0, |a| canopy_cover(trees, a.w));
    let o = k * 4;
    canopy[o] = js_byte(cover * 255.0);
    let Some(art) = art.filter(|_| cover > 0.0) else { return 0.0 };
    for c in 0..3 {
        canopy[o + 1 + c] = js_byte(art.rgb[c]);
    }
    cover * art.h * FLORA_LIFT
}

/// midRing.js layGround: a vertex's ground mixed by its classes' shares.
pub fn lay_ground(colors: &mut [u8], o: usize, ground: Option<&GroundArt>, dirt: f64, grass: f64, stone: f64) {
    let sum = dirt + grass + stone;
    let Some(g) = ground.filter(|_| sum > 0.0) else { return };
    for c in 0..3 {
        colors[o + c] = js_byte((g.dirt[c] * dirt + g.grass[c] * grass + g.stone[c] * stone) / sum);
    }
}

/// The worker's answers a build reads, per vertex `v` at its centre pixel (px, py).
pub trait FarSource {
    /// The ground at the vertex's node (midRingGrid.js farFieldCell's).
    fn height_of(&mut self, byte: u8, px: i32, py: i32, v: usize) -> f64;
    /// The far ring's tint.
    fn tint_at(&mut self, px: i32, py: i32, byte: u8, v: usize) -> [u8; 3];
    fn ocean_at(&mut self, px: i32, py: i32, v: usize) -> bool;
    /// The cap line (m above the sea), read only when the build lays snow.
    fn snow_at(&mut self, _px: i32, _py: i32, _v: usize) -> f64 {
        f64::NAN
    }
    /// Whether the build lays the woods (floraAt given).
    fn has_flora(&self) -> bool {
        false
    }
    fn flora_at(&mut self, _px: i32, _py: i32, _byte: u8, _v: usize) -> Option<Flora> {
        None
    }
}

/// The far field's vertices.
pub struct FarVertices {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub colors: Vec<u8>,
    pub sea: Vec<u8>,
    pub side: usize,
    pub flora: Option<Vec<u8>>,
}

/// farFieldVertices: round base cell (base_cx, base_cy), `high` and `low` the worker's bytes, `snow` whether a cap
/// line is laid (snowAt given).
#[allow(clippy::too_many_arguments)]
pub fn far_field_vertices(
    high: &[u8],
    low: &[u8],
    base_cx: i32,
    base_cy: i32,
    radius: i32,
    cell: i32,
    sea_y: f64,
    snow: bool,
    src: &mut impl FarSource,
) -> FarVertices {
    let side = far_field_side(radius);
    let n = side * side;
    let s = TERRAIN_SIZE;
    let mut positions = vec![0f32; n * 3];
    let mut normals = vec![0f32; n * 3];
    let mut colors = vec![0u8; n * 3];
    let mut sea = vec![0u8; n];
    let (bx, by, half) = ((base_cx * cell) as f64, (base_cy * cell) as f64, cell as f64 / 2.0);
    let majority = (FAR_SAMPLES.len() * FAR_SAMPLES.len()) as f64 / 2.0;
    let mut caps = snow.then(|| vec![0f32; n]);
    let with_flora = src.has_flora();
    let mut flora = with_flora.then(|| vec![0u8; n * 4]);
    let mut lift = with_flora.then(|| vec![0f32; n]);
    for j in 0..side {
        for i in 0..side {
            let v = j * side + i;
            let o = v * 3;
            let cx = base_cx - radius + i as i32;
            let cy = base_cy - radius + j as i32;
            let (xc, yc) = ((cx * cell) as f64 + half, (cy * cell) as f64 + half);
            let (px, py) = (xc.floor() as i32, yc.floor() as i32);
            let wet = low[v] as f64 > majority || src.ocean_at(px, py, v);
            positions[o] = ((xc - bx) * s) as f32;
            positions[o + 1] = (if wet { sea_y } else { src.height_of(high[v], px, py, v) }) as f32;
            positions[o + 2] = ((by + 1.0 - yc) * s) as f32;
            let t = src.tint_at(px, py, if wet { 0 } else { high[v] }, v);
            colors[o..o + 3].copy_from_slice(&t);
            if wet {
                sea[v] = 255;
                continue;
            }
            if let Some(c) = caps.as_mut() {
                c[v] = src.snow_at(px, py, v) as f32;
            }
            let f = if with_flora && high[v] as f64 * BASE_HEIGHT_SCALE >= SCALED_BEACH_ELEVATION {
                src.flora_at(px, py, high[v], v)
            } else {
                None
            };
            if let Some(f) = f {
                let g = FLORA_GROUND;
                lay_ground(&mut colors, o, f.ground.as_ref(), g[0], g[1], g[2]);
                let trees = expected_trees(&f.spec, high[v] as f64);
                lift.as_mut().unwrap()[v] = plant_canopy(flora.as_mut().unwrap(), v, trees, f.art.as_ref()) as f32;
            }
        }
    }
    let span = cell as f64 * s;
    let last = side as i64 - 1;
    let h = |pos: &[f32], i: i64, j: i64| {
        pos[((j.clamp(0, last) * side as i64 + i.clamp(0, last)) * 3 + 1) as usize] as f64
    };
    for j in 0..side as i64 {
        for i in 0..side as i64 {
            // rows run south (+j is -z): the far ring's own differences
            let nx = h(&positions, i - 1, j) - h(&positions, i + 1, j);
            let nz = h(&positions, i, j + 1) - h(&positions, i, j - 1);
            let ny = 2.0 * span;
            let l = hypot(&[nx, ny, nz]);
            let v = (j * side as i64 + i) as usize;
            let o = v * 3;
            normals[o] = (nx / l) as f32;
            normals[o + 1] = (ny / l) as f32;
            normals[o + 2] = (nz / l) as f32;
            if let Some(c) = caps.as_ref() {
                let share = cap_share(positions[o + 1] as f64 - sea_y, normals[o + 1] as f64, c[v] as f64);
                if sea[v] == 0 {
                    whiten(&mut colors, o, share);
                }
                if let Some(fl) = flora.as_mut().filter(|fl| fl[v * 4] != 0) {
                    whiten(fl, v * 4 + 1, share);
                }
            }
        }
    }
    if let Some(lift) = lift {
        for v in 0..n {
            positions[v * 3 + 1] = (positions[v * 3 + 1] as f64 + lift[v] as f64) as f32;
        }
    }
    FarVertices { positions, normals, colors, sea, side, flora }
}

/// The far ring's footprint, pixel-corner coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Covered {
    pub x0: f64,
    pub x1: f64,
    pub y0: f64,
    pub y1: f64,
}

/// cellOffsets: every (dx, dy) within `reach` by its cell centre's distance, farthest first, then dy, then dx.
pub fn cell_offsets(reach: i32) -> Vec<[i16; 2]> {
    let mut list: Vec<(i32, i32, f64)> = Vec::new();
    for dy in -reach..=reach {
        for dx in -reach..=reach {
            let (a, b) = (dx as f64 + 0.5, dy as f64 + 0.5);
            list.push((dx, dy, a * a + b * b));
        }
    }
    list.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.1.cmp(&b.1)).then(a.0.cmp(&b.0)));
    list.into_iter().map(|(dx, dy, _)| [dx as i16, dy as i16]).collect()
}

/// farFieldOrder: the field's cells farthest first from the traveller's cell (cur_cx, cur_cy), each cell whose four
/// corners lie in `covered` left out.
pub fn far_field_order(
    base_cx: i32,
    base_cy: i32,
    cur_cx: i32,
    cur_cy: i32,
    radius: i32,
    cell: i32,
    covered: Covered,
) -> Vec<u32> {
    let side = far_field_side(radius) as i32;
    let centre = |k: i32| (k * cell) as f64 + cell as f64 / 2.0;
    let cells = side - 1;
    let offs = cell_offsets(radius + 2 * FAR_REBUILD_DRIFT + 1);
    let (ci, cj) = (cur_cx - (base_cx - radius), cur_cy - (base_cy - radius));
    let mut keep = vec![false; (cells * cells).max(0) as usize];
    let mut k = 0;
    for j in 0..cells {
        let cy = base_cy - radius + j;
        let in_y = centre(cy) >= covered.y0 && centre(cy + 1) <= covered.y1;
        for i in 0..cells {
            let cx = base_cx - radius + i;
            if in_y && centre(cx) >= covered.x0 && centre(cx + 1) <= covered.x1 {
                continue;
            }
            keep[(j * cells + i) as usize] = true;
            k += 1;
        }
    }
    let mut out = Vec::with_capacity(k * 6);
    for [dx, dy] in offs {
        let (i, j) = (ci + dx as i32, cj + dy as i32);
        if i < 0 || j < 0 || i >= cells || j >= cells || !keep[(j * cells + i) as usize] {
            continue;
        }
        let i0 = (j * side + i) as u32;
        let (i1, i2) = (i0 + 1, i0 + side as u32);
        let i3 = i2 + 1;
        out.extend([i0, i2, i3, i0, i3, i1]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_kill_door_reads_the_query() {
        assert!(far_field_disabled("?farfield=off"));
        assert!(far_field_disabled("?a=1&farfield=off&b"));
        assert!(!far_field_disabled("?farfield=offish"));
        assert!(!far_field_disabled("?xfarfield=off"));
    }
}
