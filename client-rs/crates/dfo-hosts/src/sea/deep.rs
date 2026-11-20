//! Deep Waters (Iliac Puddle No More) drawn: the swimmer's underwater fog (src/scenes/deepWater/deepWatersPlayer.js `fog`,
//! `fogPresentation`), the decorations' archives (src/scenes/deepWater/deepWatersDecor.js), a fish's click box (src/scenes/deepWater/deepWatersFish.js), the
//! mod's look settings (src/scenes/deepWater/deepWatersHost.js) and the walls' one-sided collider faces. The sea's water state and fog laws
//! are dfo-terrain's `deep`; the floors and tiles its `deepwaters`. What spawns, what a pile holds and who stands the
//! deep's foes are rules (see the report's flagged list).

use dfo_render::screen::underwater_t;
use dfo_terrain::deep::{
    presentation_water_line_for_fog, scaled_slider_value, underwater_fog_color, underwater_fog_density_max,
    world_y_to_block_water_level, DEFAULT_UNDERWATER_FOG_COLOR,
};

/// The decorations' TEXTURE archives (DECORATION_ARCHIVES): kelp, rocks, wrecks and bones of the sea floor.
pub const DECORATION_ARCHIVES: [u32; 11] = [105, 106, 206, 211, 213, 253, 305, 306, 380, 501, 502];
/// A fish's activation key prefix.
pub const FISH_KEY_PREFIX: &str = "dwFish:";
/// DeepWaterFloorBuilder.SyncBuildChebyshevRadius: built as promoted within this of the player's pixel.
pub const SYNC_BUILD_CHEBYSHEV_RADIUS: i32 = 1;

/// AddFishClickCollider's depth: at least 0.35 m, else a quarter of the width.
pub fn fish_box_depth(w: f64) -> f64 {
    (w * 0.25).max(0.35)
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

/// The mod's look settings the fog reads (General.UnderwaterFogStrength and General.UnderwaterFogDistance, sliders 0..1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FogSettings {
    pub strength: f64,
    pub distance: f64,
}

/// The swimmer's fog (`fog`): None while the presentation is not under water (the host's own fog stands); else the
/// exponential density over the band UnderwaterFog ramps across (None above the band: the host's own density), and the
/// neutral grey the mod lays over the water's colour by the daylight.
pub fn deep_fog(
    under: bool,
    ocean_y: f64,
    camera_y: f64,
    daylight: f64,
    s: FogSettings,
) -> Option<(Option<f64>, [f64; 3])> {
    if !under {
        return None;
    }
    let max = underwater_fog_density_max(s.strength, s.distance).max(lerp(0.0, 0.0012, s.strength.clamp(0.0, 1.0)));
    let max = max.clamp(0.0, 0.03);
    let level = world_y_to_block_water_level(presentation_water_line_for_fog(ocean_y, camera_y));
    let t = underwater_t(level as f32, camera_y as f32) as f64;
    let c = underwater_fog_color(daylight, DEFAULT_UNDERWATER_FOG_COLOR);
    let lum = c[0] * 0.299 + c[1] * 0.587 + c[2] * 0.114;
    let g = lerp(lum * 0.9, 0.045, s.strength.clamp(0.0, 1.0) * 0.5);
    Some(((t > 0.0).then(|| lerp(0.0, max, t)), [g, g, g]))
}

/// A water column under a point: its depth, its sea top and its rendered floor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Column {
    pub depth: f64,
    pub ocean_y: f64,
    pub floor_y: f64,
}

/// HasNearbyWaterColumn: the point's own column, or one on a ring of `directions` at the near, middle and far radius,
/// at least `min_depth` deep.
pub fn has_nearby_column(
    x: f64,
    z: f64,
    min_d: f64,
    max_d: f64,
    directions: u32,
    min_depth: f64,
    column_at: &impl Fn(f64, f64) -> Option<Column>,
) -> bool {
    let deep = |px: f64, pz: f64| column_at(px, pz).is_some_and(|c| c.depth >= min_depth);
    if deep(x, z) {
        return true;
    }
    let n = directions.max(1);
    [min_d, (min_d + max_d) * 0.5, max_d].iter().any(|r| {
        (0..n).any(|i| {
            let a = std::f64::consts::PI * 2.0 * i as f64 / n as f64;
            deep(x + a.cos() * r, z + a.sin() * r)
        })
    })
}

/// IsPointInsideDeepWater: under the sea by the padding, over a column 0.25 deep or more and no more than 8 m under
/// its floor; off every column, one within 36 m.
pub fn inside_deep_water(p: [f64; 3], ocean_y: f64, pad: f64, column_at: &impl Fn(f64, f64) -> Option<Column>) -> bool {
    if p[1] > ocean_y + pad {
        return false;
    }
    match column_at(p[0], p[2]) {
        Some(c) => c.depth > 0.25 && p[1] <= c.ocean_y + pad && p[1] >= c.floor_y - 8.0,
        None => has_nearby_column(p[0], p[2], 4.0, 36.0, 8, 0.25, column_at),
    }
}

/// UnderwaterDistanceFog.TryGetUnderwaterPresentation (`fogPresentation`): whether the distance fog (and the surfaces'
/// underwater look) is under water, and the sea's top it read. `presentation_under` is the swimmer's own answer
/// (dfo-terrain `SwimState::presentation_underwater`); `playing` false (a pausing window): never.
pub fn fog_presentation(
    camera: [f64; 3],
    centre: [f64; 3],
    swimming: bool,
    playing: bool,
    sea_y: f64,
    presentation_under: impl FnOnce(f64) -> bool,
    column_at: &impl Fn(f64, f64) -> Option<Column>,
) -> (bool, f64) {
    if !playing {
        return (false, 0.0);
    }
    let mut ocean_y = sea_y;
    let c = column_at(camera[0], camera[2]).filter(|c| c.depth > 0.25).or_else(|| column_at(centre[0], centre[2]));
    if let Some(c) = c.filter(|c| c.depth > 0.25 && (ocean_y - c.ocean_y).abs() > 12.0) {
        ocean_y = c.ocean_y;
    }
    if camera[1] <= ocean_y + 0.25 || presentation_under(ocean_y) {
        return (true, ocean_y);
    }
    let head_y = centre[1] + 0.95;
    if swimming && head_y <= ocean_y - 0.15 {
        return (true, ocean_y);
    }
    (inside_deep_water([centre[0], head_y, centre[2]], ocean_y, -0.25, column_at), ocean_y)
}

/// DeepWaters.ApplySettings' decoration reads (`deepWatersDecorationSettings`): the switch, the populate radius, the
/// frequency (3.75 passes at the slider's middle) and the per-pixel cap (64..2304). `get` reads a General.* setting
/// as a number (a switch as 1 or 0).
pub fn decoration_settings(get: impl Fn(&str) -> f64) -> (bool, i64, f64, i64) {
    (
        get("General.SpawnUnderwaterDecorations") == 1.0,
        get("General.DecorationPopulateRadius").trunc() as i64,
        scaled_slider_value(get("General.DecorationFrequency"), 3.75),
        (get("General.MaxDecorationsPerTile").trunc() as i64).clamp(64, 2304),
    )
}

/// The walls' collider faces (`wallColliderIndices`): AppendHoleEdgeWalls writes every segment's quad twice (both
/// windings, drawn with no culling); a collider takes the surface once - the first six of every twelve past the floor
/// grid's.
pub fn wall_collider_indices(indices: &[u32], floor_grid_index_count: usize) -> Option<Vec<u32>> {
    let mut out = Vec::new();
    let mut i = floor_grid_index_count;
    while i + 12 <= indices.len() {
        out.extend_from_slice(&indices[i..i + 6]);
        i += 12;
    }
    (!out.is_empty()).then_some(out)
}

/// The seafloor's TEXTURE record, its strength and its colours by the biome's climate (src/world/deepWater/deepWaterLook.js
/// seafloorTexture, seafloorTextureStrength, seafloorPalette, seafloorAmbientBoost). `ground_archive` is the climate's
/// own ground (MapsFile.GetWorldClimateSettings), `snowy` whether it wears snow.
pub fn seafloor_texture(climate: i32, ground_archive: i32, snowy: bool) -> (i32, i32) {
    match climate {
        // UsesDfuGroundTexture: the ocean and the swamp take DFU's own ground
        223 | 228 => (ground_archive + snowy as i32, 1),
        227 | 229 => (402, 28),
        226 | 230 => (102, 3),
        224 | 225 => (2, 10),
        232 => (302, 3),
        231 => (302, 25),
        _ => (ground_archive, 1),
    }
}

pub fn seafloor_texture_strength(climate: i32) -> f64 {
    match climate {
        228 => 0.9,
        223 => 0.25,
        _ => 0.45,
    }
}

/// ApplyBiomePalette (sand, mid, deep, swamp), or the Seafloor shader's own defaults, which the ocean keeps.
pub fn seafloor_palette(climate: i32) -> [[f32; 3]; 4] {
    match climate {
        223 => [[0.74, 0.66, 0.49], [0.41, 0.38, 0.31], [0.18, 0.18, 0.2], [0.3, 0.27, 0.18]],
        227 | 229 => [[0.52, 0.67, 0.49], [0.24, 0.42, 0.32], [0.08, 0.2, 0.2], [0.16, 0.32, 0.22]],
        228 => [[0.38, 0.36, 0.21], [0.23, 0.25, 0.15], [0.08, 0.12, 0.09], [0.18, 0.17, 0.09]],
        226 | 230 => [[0.58, 0.63, 0.61], [0.34, 0.43, 0.47], [0.12, 0.18, 0.24], [0.24, 0.3, 0.32]],
        224 | 225 => [[0.78, 0.65, 0.42], [0.5, 0.39, 0.22], [0.23, 0.18, 0.13], [0.45, 0.34, 0.18]],
        231 | 232 => [[0.58, 0.62, 0.45], [0.33, 0.39, 0.28], [0.13, 0.18, 0.15], [0.24, 0.3, 0.19]],
        _ => [[0.3, 0.42, 0.43], [0.16, 0.23, 0.26], [0.06, 0.08, 0.11], [0.12, 0.18, 0.16]],
    }
}

/// UpdateLighting: the floor's ambient boost by the daylight (0..1).
pub fn seafloor_ambient_boost(daylight: f64) -> f64 {
    lerp(0.72, 1.0, daylight)
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: FogSettings = FogSettings { strength: 0.5, distance: 0.5 };

    #[test]
    fn the_fog_only_under_water() {
        assert_eq!(deep_fog(false, 0.0, -2.0, 1.0, S), None);
        let (density, grey) = deep_fog(true, 0.0, -2.0, 1.0, S).unwrap();
        let density = density.unwrap();
        assert!(density > 0.0 && density <= 0.03, "{density}");
        assert!(grey[0] == grey[1] && grey[1] == grey[2]);
        // by night the grey leans toward 0.045 off the night tint
        let (_, night) = deep_fog(true, 0.0, -2.0, 0.0, S).unwrap();
        assert!(night[0] < grey[0]);
    }

    #[test]
    fn deep_water_by_its_columns() {
        let col = |x: f64, _z: f64| (x > 30.0).then_some(Column { depth: 5.0, ocean_y: 0.0, floor_y: -5.0 });
        assert!(inside_deep_water([40.0, -1.0, 0.0], 0.0, -0.25, &col));
        assert!(!inside_deep_water([40.0, -20.0, 0.0], 0.0, -0.25, &col));
        // off every column, one within 36 m
        assert!(inside_deep_water([0.0, -1.0, 0.0], 0.0, -0.25, &col));
        assert!(!inside_deep_water([-50.0, -1.0, 0.0], 0.0, -0.25, &col));
        let (under, y) = fog_presentation([40.0, -0.5, 0.0], [40.0, -1.0, 0.0], false, true, 0.0, |_| false, &col);
        assert!(under && y == 0.0);
        assert_eq!(
            fog_presentation([40.0, -0.5, 0.0], [40.0, -1.0, 0.0], false, false, 0.0, |_| true, &col),
            (false, 0.0)
        );
    }

    #[test]
    fn the_floor_look_by_climate() {
        assert_eq!(seafloor_texture(223, 402, true), (403, 1));
        assert_eq!(seafloor_texture(231, 2, false), (302, 25));
        assert_eq!(seafloor_texture(240, 2, false), (2, 1));
        assert_eq!(seafloor_texture_strength(228), 0.9);
        assert_eq!(seafloor_palette(223)[0], [0.74, 0.66, 0.49]);
        assert_eq!(seafloor_palette(229), seafloor_palette(227));
        assert!((seafloor_ambient_boost(0.5) - 0.86).abs() < 1e-12);
    }

    #[test]
    fn walls_one_face_each_and_settings() {
        let idx: Vec<u32> = (0..30).collect();
        assert_eq!(wall_collider_indices(&idx, 6), Some(vec![6, 7, 8, 9, 10, 11, 18, 19, 20, 21, 22, 23]));
        assert_eq!(wall_collider_indices(&idx, 30), None);
        assert_eq!(fish_box_depth(0.8), 0.35);
        assert_eq!(fish_box_depth(4.0), 1.0);
        let s = decoration_settings(|k| match k {
            "General.SpawnUnderwaterDecorations" => 1.0,
            "General.DecorationPopulateRadius" => 2.7,
            "General.DecorationFrequency" => 0.5,
            _ => 10.0,
        });
        assert_eq!(s, (true, 2, 3.75, 64));
    }
}
