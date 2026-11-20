//! `src/world/oceanHoles.js`, its drawing half: which map pixels open a pit in the sea floor and where in the pixel it
//! stands, how the floor falls into it (DeformSeafloor's vertex pass, FindPitOpeningY), the flooded dungeon's water
//! level, and the two things the mod's CreateMaterials builds (the disc mesh, the miasma puff) with their colours.
//! Floats as the C# has them: every single-precision step rounds to f32, the hash is int32 with logical shifts.
//!
//! The rules half (the dungeon's name and map id, its template, the deep's roster, the loot ladder) is not here.

use crate::deep::scaled_slider_value;

pub const PIT_PIXEL_FREQUENCY: u32 = 48;
pub const MINIMUM_DEPTH: f64 = 70.0;
pub const MINIMUM_EDGE_DISTANCE: f64 = 256.0;
pub const FLOOR_FLATTEN_VARIANCE: f64 = 5.0;
pub const SURFACE_OUTER_RADIUS: f64 = 20.0;
pub const FLOOR_OUTER_RADIUS: f64 = 32.0;
pub const FLOOR_BLACK_RADIUS: f64 = 9.0;
pub const FLOOR_FLAT_RADIUS: f64 = 9.0;
pub const FLOOR_PIT_DEPTH: f64 = 14.0;
pub const SLIDER_MIDPOINT: f64 = 0.5;
pub const PLACEMENT_SALT: u32 = 1213156421;
pub const ABYSS_MAGIC_LIGHT_SCALE: f64 = 0.5;
pub const ABYSS_FOG_BLEND_AT_MIDPOINT: f32 = 0.85;
pub const ABYSS_FOG_DENSITY_AT_MIDPOINT: f64 = 0.25;
pub const ABYSS_FOG_COLOR: [f32; 4] = [0.012, 0.022, 0.026, 1.0];
pub const ABYSS_AMBIENT_LIGHT: [f32; 4] = [0.05, 0.075, 0.11, 1.0];
/// The pit's entrance: BuildPit's box, its half height.
pub const ENTRANCE_HALF_HEIGHT: f64 = 0.35f32 as f64 / 2.0;

/// CreateMaterials' colours: the blue-black discs (over the sea, and under it), the pit's black, the miasma's tint and
/// glow, and their render queues.
pub const SURFACE_INNER_COLOR: [f64; 4] = [2.0 / 255.0, 15.0 / 255.0, 46.0 / 255.0, 1.0];
pub const SURFACE_INNER_QUEUE: u32 = 3001;
pub const SURFACE_UNDERSIDE_QUEUE: u32 = 2001;
pub const FLOOR_INNER_COLOR: [f64; 4] = [0.0, 0.0, 0.0, 1.0];
pub const MIASMA_COLOR: [f32; 4] = [0.04, 0.005, 0.08, 0.72];
pub const MIASMA_EMISSION: [f32; 4] = [0.25, 0.02, 0.38, 1.0];
pub const MIASMA_QUEUE: u32 = 3002;

fn f32r(x: f64) -> f64 {
    x as f32 as f64
}

/// The JS's clamp01 (NaN passes through).
fn clamp01(v: f64) -> f64 {
    v.clamp(0.0, 1.0)
}

/// V8's Math.round: half up.
fn js_round(x: f64) -> f64 {
    let f = x.floor();
    if x - f >= 0.5 {
        f + 1.0
    } else {
        f
    }
}

/// StableHash: int32 arithmetic, every shift a logical one.
pub fn stable_hash(x: i32, y: i32, salt: u32) -> u32 {
    let num = (x.wrapping_mul(73856093) ^ y.wrapping_mul(19349663)) as u32 ^ salt;
    let num2 = (num ^ (num >> 16)).wrapping_mul(2146121005);
    let num3 = (num2 ^ (num2 >> 15)).wrapping_mul(-2073254261i32 as u32);
    num3 ^ (num3 >> 16)
}

/// IsPitPixel: 48 buckets, the rate a share of two of them (off at 0, one in 48 at 0.5, one in 24 at 1).
pub fn is_pit_pixel(x: i32, y: i32, rate: f64) -> bool {
    let num = stable_hash(x, y, PLACEMENT_SALT) as f64;
    let num2 = 89478486.0;
    let num3 = (num % 48.0) * num2 + (num / 48.0).floor();
    let rate = if rate.is_nan() { 0.0 } else { rate };
    let num4 = (f32r(clamp01(f32r(rate))) * (2.0 * num2)).trunc();
    num3 < num4
}

/// PlacementFraction: 0.28 + 0.44 of the hash's low sixteen bits - never nearer a pixel's edge than 28%.
pub fn placement_fraction(x: i32, y: i32, salt: u32) -> f64 {
    let h = (stable_hash(x, y, PLACEMENT_SALT ^ salt) & 0xffff) as f64;
    f32r(f32r(0.28) + f32r(f32r(f32r(h) / 65535.0) * f32r(0.44)))
}

/// GetScaledSliderValue (the deep water's own member).
pub fn get_scaled_slider_value(v: f64, at_midpoint: f64) -> f64 {
    scaled_slider_value(if v.is_nan() { 0.0 } else { v }, at_midpoint)
}

/// Color.Lerp in floats, t clamped.
fn color_lerp(a: [f64; 4], b: [f64; 4], t: f64) -> [f64; 4] {
    let k = if t < 0.0 {
        0.0
    } else if t > 1.0 {
        1.0
    } else {
        f32r(t)
    };
    std::array::from_fn(|i| f32r(a[i] + f32r(f32r(b[i] - a[i]) * k)))
}

/// GetMidpointColor: low to midpoint over the slider's first half, midpoint to high over its second.
pub fn get_midpoint_color(slider: f64, low: [f64; 4], mid: [f64; 4], high: [f64; 4]) -> [f64; 4] {
    let num = f32r(clamp01(f32r(slider)));
    if num <= 0.5 {
        color_lerp(low, mid, f32r(num / 0.5))
    } else {
        color_lerp(mid, high, f32r(f32r(num - 0.5) / 0.5))
    }
}

/// GetFloorPitDepth: the full depth inside the black radius, smoothstepped to nothing at the outer.
pub fn get_floor_pit_depth(distance: f64, scale: f64) -> f64 {
    let num = f32r(32.0 * scale);
    let num2 = f32r(9.0 * scale);
    if distance >= num {
        return 0.0;
    }
    if distance <= num2 {
        return 14.0;
    }
    let mut num3 = f32r(1.0 - f32r(f32r(distance - num2) / f32r(num - num2)));
    num3 = f32r(f32r(num3 * num3) * f32r(3.0 - f32r(2.0 * num3)));
    f32r(14.0 * num3)
}

/// Where a pit stands in its pixel's floor mesh and how far the floor may be flattened round it.
#[derive(Clone, Copy, Debug)]
pub struct PitSpot {
    pub fraction_x: f64,
    pub fraction_z: f64,
    pub size_x: f64,
    pub size_z: f64,
    pub scale: f64,
    pub allow_flatten: bool,
}

/// DeformSeafloor's vertex pass on a copy of the floor's positions (x, y, z; the mesh's own space): where flattening
/// is allowed and the floor strays more than FloorFlattenVariance from the pit's mean, the ring round it is
/// smoothstepped toward that mean; then every vertex within the outer radius falls by GetFloorPitDepth. Every vertex
/// is walked, the walls' with the grid's. None where there are no positions; else the new positions and `flattened`.
pub fn deform_seafloor_vertices(positions: &[f64], o: &PitSpot) -> Option<(Vec<f64>, bool)> {
    if positions.len() < 3 {
        return None;
    }
    let n = positions.len() / 3;
    let mut out = positions.to_vec();
    let num = f32r(o.fraction_x * o.size_x);
    let num2 = f32r(o.fraction_z * o.size_z);
    let num3 = f32r(32.0 * o.scale);
    let d2 = |out: &[f64], i: usize| {
        let (a, b) = (f32r(out[i * 3] - num), f32r(out[i * 3 + 2] - num2));
        f32r(f32r(a * a) + f32r(b * b))
    };
    let (mut num4, mut num5) = (0.0, 0usize);
    for i in 0..n {
        if d2(&out, i) <= f32r(num3 * num3) {
            num4 = f32r(num4 + out[i * 3 + 1]);
            num5 += 1;
        }
    }
    let mut num8: f64 = 0.0;
    if num5 > 0 {
        num4 = f32r(num4 / num5 as f64);
        let num9 = f32r(num3 * 2.0);
        for j in 0..n {
            if d2(&out, j) <= f32r(num9 * num9) {
                num8 = num8.max(f32r(out[j * 3 + 1] - num4).abs());
            }
        }
    }
    let flattened = o.allow_flatten && num5 > 0 && num8 > 5.0;
    let num12 = 256f64.min(num).min(f32r(o.size_x - num)).min(num2).min(f32r(o.size_z - num2));
    let num13 = num3.max(f32r(num8 * 2.0)).min(0f64.max(f32r(num12 - num3)));
    for k in 0..n {
        let num16 = f32r(d2(&out, k).sqrt());
        let mut y = f32r(out[k * 3 + 1]);
        if flattened && num16 < f32r(num3 + num13) {
            let mut num17 = if num16 <= num3 { 1.0 } else { f32r(1.0 - f32r(f32r(num16 - num3) / num13)) };
            num17 = f32r(f32r(num17 * num17) * f32r(3.0 - f32r(2.0 * num17)));
            y = f32r(y + f32r(f32r(num4 - y) * clamp01(num17)));
        }
        let depth = get_floor_pit_depth(num16, o.scale);
        if depth > 0.0 {
            y = f32r(y - depth);
        }
        out[k * 3 + 1] = y;
    }
    Some((out, flattened))
}

/// CommitExternalMeshChanges: the floor's height grid read back off the mesh's first grid-size-squared vertices, when
/// the mesh has that many.
pub fn height_grid_from_positions(positions: &[f64], grid: &mut [f64], grid_size: usize) {
    let num = grid_size * grid_size;
    if positions.len() / 3 < num {
        return;
    }
    for (i, g) in grid.iter_mut().take(num).enumerate() {
        *g = positions[i * 3 + 1];
    }
}

/// RaycastFloor: a ray down from 5 m over the sea, 1000 m long - the floor's height where it meets it.
pub fn raycast_floor_y(floor_y: Option<f64>, surface_y: f64) -> Option<f64> {
    let y = floor_y.filter(|y| y.is_finite())?;
    let top = f32r(surface_y + 5.0);
    (y <= top && top - y <= 1000.0).then_some(y)
}

/// FindPitOpeningY: the highest of the floor under the opening and sixteen rays round a 12 m ring.
pub fn find_pit_opening_y(
    floor_y_at: &dyn Fn(f64, f64) -> Option<f64>,
    world_x: f64,
    world_z: f64,
    surface_y: f64,
    mut floor_y: f64,
    scale: f64,
) -> f64 {
    let num = f32r(12.0 * scale);
    for i in 0..16 {
        let num2 = f32r(f32r(f32r(std::f64::consts::PI * 2.0) * i as f64) / 16.0);
        let at = floor_y_at(
            f32r(world_x + f32r(f32r(libm::cos(num2)) * num)),
            f32r(world_z + f32r(f32r(libm::sin(num2)) * num)),
        );
        if let Some(y) = raycast_floor_y(at, surface_y) {
            floor_y = floor_y.max(y);
        }
    }
    floor_y
}

/// WaterizeDungeon's level: in the block's own units, over the dungeon's highest model top, Mathf.RoundToInt'd and
/// held to a short's range.
pub fn abyss_water_level(start_y: f64, max_mesh_top_y: f64, dungeon_y: f64) -> f64 {
    let y = f32r(start_y);
    let top = f32r(y + 3.0).max(max_mesh_top_y);
    let v = f32r(f32r(-f32r(f32r(y + 2.5).max(f32r(top + 1.0)) - dungeon_y)) / f32r(0.025));
    let f = v.floor();
    let r = if v - f == 0.5 {
        if f % 2.0 == 0.0 {
            f
        } else {
            f + 1.0
        }
    } else {
        js_round(v)
    };
    r.clamp(-32767.0, 32766.0)
}

/// Renderer.bounds.max.y of one placed model: the mesh's own box's eight corners through the (column-major) placement
/// matrix, the highest; -inf for an empty mesh.
pub fn bounds_top_y(positions: &[f64], m: &[f64; 16]) -> f64 {
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for p in positions.chunks_exact(3) {
        for a in 0..3 {
            if p[a] < lo[a] {
                lo[a] = p[a];
            }
            if p[a] > hi[a] {
                hi[a] = p[a];
            }
        }
    }
    if hi[0] < lo[0] {
        return f64::NEG_INFINITY;
    }
    let mut top = f64::NEG_INFINITY;
    for x in [lo[0], hi[0]] {
        for y in [lo[1], hi[1]] {
            for z in [lo[2], hi[2]] {
                top = top.max(m[1] * x + m[5] * y + m[9] * z + m[13]);
            }
        }
    }
    top
}

/// GetOceanSurfaceWorldY: the terrain's height plus the ocean's share of its size.
pub fn ocean_surface_world_y(terrain_y: f64, ocean_local_y: f64) -> f64 {
    f32r(terrain_y + ocean_local_y)
}

/// A disc mesh's buffers.
pub struct Disc {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub indices: Vec<u16>,
}

/// CreateDiscMesh: a 48-segment unit disc on XZ, faced both ways (each wedge twice), every normal up.
pub fn create_disc_mesh() -> Disc {
    let mut positions = vec![0f32; 49 * 3];
    let mut normals = vec![0f32; 49 * 3];
    normals[1] = 1.0;
    for i in 0..48 {
        let num = f32r(f32r(f32r(std::f64::consts::PI * 2.0) * i as f64) / 48.0);
        positions[(i + 1) * 3] = libm::cos(num) as f32;
        positions[(i + 1) * 3 + 2] = libm::sin(num) as f32;
        normals[(i + 1) * 3 + 1] = 1.0;
    }
    let mut indices = Vec::with_capacity(288);
    for j in 0..48u16 {
        let (a, b) = (j + 1, (j + 1) % 48 + 1);
        indices.extend([0, b, a, 0, a, b]);
    }
    Disc { positions, normals, indices }
}

/// CreateMiasmaTexture: a 32 x 32 white puff, its alpha a squared radial falloff rippled by 0.85 + 0.15 sin(9x + 7y).
/// RGBA8, row 0 first.
pub fn create_miasma_texture() -> (usize, usize, Vec<u8>) {
    let mut px = vec![0u8; 32 * 32 * 4];
    for i in 0..32 {
        for j in 0..32 {
            let num = f32r(f32r(f32r(f32r(j as f64 + 0.5) / 32.0) * 2.0) - 1.0);
            let num2 = f32r(f32r(f32r(f32r(i as f64 + 0.5) / 32.0) * 2.0) - 1.0);
            let num3 = clamp01(f32r(1.0 - f32r(f32r(f32r(num * num) + f32r(num2 * num2)).sqrt())));
            let num4 = f32r(0.85 + f32r(0.15 * f32r(libm::sin(f32r(f32r(num * 9.0) + f32r(num2 * 7.0))))));
            let num5 = f32r(f32r(num3 * num3) * num4);
            let o = (i * 32 + j) * 4;
            px[o..o + 3].fill(255);
            px[o + 3] = js_round(clamp01(num5) * 255.0) as u8;
        }
    }
    (32, 32, px)
}
