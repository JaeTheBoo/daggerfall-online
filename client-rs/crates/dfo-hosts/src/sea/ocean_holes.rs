//! The ocean pits as they are shown (the display half of src/scenes/oceanHolesHost.js and src/scenes/oceanHolesPits.js, and
//! src/scenes/deepWater/deepWatersSwitch.js): the mod's sliders read as the C# reads them, the record a pit's discs, miasma, black
//! floor and entrance are drawn from, and the entrance's box. Which pixel holds a pit and how its floor is cut are
//! dfo-terrain's (`ocean_holes`); the bake filter and the tile queue wait on the deep waters' seafloor host.

use dfo_motor::jsmath::fround as f32r;
use dfo_terrain::ocean_holes::{get_scaled_slider_value, SURFACE_OUTER_RADIUS};

/// src/scenes/deepWater/deepWatersSwitch.js DEEP_WATERS_VENDOR: Iliac Puddle No More's settings key.
pub const DEEP_WATERS_VENDOR: &str = "iliac-puddle-no-more";
/// src/world/oceanHoles.js OCEAN_HOLES_VENDOR.
pub const OCEAN_HOLES_VENDOR: &str = "ocean-holes";
/// src/world/oceanHoles.js SURFACE_MIASMA_MAX_PARTICLES and SURFACE_MIASMA_HEIGHT.
pub const SURFACE_MIASMA_MAX_PARTICLES: f64 = 72.0;
pub const SURFACE_MIASMA_HEIGHT: f64 = 300.0;

/// The keys whose change re-evaluates the loaded pits.
pub const PIT_REFRESH_KEYS: [&str; 5] =
    ["SurfaceHoleSize", "SeafloorHoleSize", "PitSpawnRate", "MiasmaParticleCount", "MiasmaHeight"];

/// The mod's switch: on only with its dependency on.
pub fn ocean_holes_on(deep_waters_on: bool, enabled: Option<bool>) -> bool {
    deep_waters_on && enabled == Some(true)
}

/// Mathf.RoundToInt: halves to the even neighbour.
pub fn round_half_even(v: f64) -> f64 {
    let f = v.floor();
    if v - f == 0.5 {
        if f % 2.0 == 0.0 {
            f
        } else {
            f + 1.0
        }
    } else {
        (v + 0.5).floor()
    }
}

/// The seven sliders as read.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PitSettings {
    pub surface_hole_radius: f64,
    pub seafloor_hole_scale: f64,
    pub pit_spawn_rate: f64,
    pub miasma_particle_count: f64,
    pub miasma_height: f64,
    pub dungeon_visual_intensity: f64,
    pub dungeon_visual_darkness: f64,
}

// its input is never NaN (`or0` first)
fn clamp01(v: f64) -> f64 {
    v.clamp(0.0, 1.0)
}
/// `f32(get(k) || 0)`: NaN and 0 read as 0.
fn or0(v: f64) -> f64 {
    let f = f32r(v);
    if f == 0.0 || f.is_nan() {
        0.0
    } else {
        f
    }
}

/// ApplySettings: `get(key)` a slider's value (`General.<key>`, NaN where unset).
pub fn pit_settings(get: impl Fn(&str) -> f64) -> PitSettings {
    PitSettings {
        surface_hole_radius: get_scaled_slider_value(get("SurfaceHoleSize"), SURFACE_OUTER_RADIUS),
        seafloor_hole_scale: get_scaled_slider_value(get("SeafloorHoleSize"), 1.0),
        pit_spawn_rate: f32r(clamp01(or0(get("PitSpawnRate")))),
        miasma_particle_count: round_half_even(get_scaled_slider_value(
            get("MiasmaParticleCount"),
            SURFACE_MIASMA_MAX_PARTICLES,
        ))
        .max(0.0),
        miasma_height: get_scaled_slider_value(get("MiasmaHeight"), SURFACE_MIASMA_HEIGHT),
        dungeon_visual_intensity: f32r(clamp01(or0(get("DungeonVisualIntensity")))),
        dungeon_visual_darkness: f32r(clamp01(or0(get("DungeonVisualDarkness")))),
    }
}

/// A disc of the pit: its height in the tile's frame and its radius.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Disc {
    pub y: f64,
    pub radius: f64,
}

/// What a pit is drawn from, in its tile's frame.
#[derive(Debug, Clone, PartialEq)]
pub struct Pit {
    pub map: [i32; 2],
    pub local_x: f64,
    pub local_z: f64,
    pub decoration_exclusion_radius: f64,
    /// The blue-black disc on the sea, and under it.
    pub core: Disc,
    pub underside: Disc,
    /// The miasma: its height base, count, rise and radius.
    pub miasma: Disc,
    pub miasma_count: f64,
    pub miasma_height: f64,
    /// The black disc in the pit, and the entrance a swimmer touches (its box's size).
    pub black: Disc,
    pub entrance_y: f64,
    pub entrance_size: [f64; 3],
    pub opening_y: f64,
}

/// BuildPit's record: the pit at world (x, z) over a tile translated by `t`, the sea's top `surface_y` and the
/// opening found in its floor `opening` (dfo-terrain's find_pit_opening_y).
pub fn pit_record(map: [i32; 2], world: [f64; 2], t: [f64; 3], surface_y: f64, opening: f64, s: &PitSettings) -> Pit {
    let local = |y: f64| f32r(y - t[1]);
    let scale = s.seafloor_hole_scale;
    Pit {
        map,
        local_x: f32r(world[0] - t[0]),
        local_z: f32r(world[1] - t[2]),
        decoration_exclusion_radius: f32r(32.0 * scale),
        core: Disc { y: local(f32r(surface_y + f32r(0.07))), radius: s.surface_hole_radius },
        underside: Disc { y: local(f32r(surface_y - f32r(0.01))), radius: s.surface_hole_radius },
        miasma: Disc { y: local(f32r(surface_y + f32r(0.12))), radius: f32r(s.surface_hole_radius - 1.0).max(0.0) },
        miasma_count: s.miasma_particle_count,
        miasma_height: s.miasma_height,
        black: Disc { y: local(f32r(opening + f32r(0.08))), radius: f32r(12.0 * scale) },
        entrance_y: local(f32r(opening + f32r(0.22))),
        entrance_size: [f32r(18.0 * scale), f32r(0.35), f32r(18.0 * scale)],
        opening_y: local(opening),
    }
}

/// src/scenes/oceanHolesPits.js: the entrance's box about the pit's marker (the tile's frame) - eight corners and twelve
/// triangles, for the collider a swimmer touches.
pub fn entrance_box(p: &Pit) -> ([f64; 24], [u32; 36]) {
    let [sx, sy, sz] = p.entrance_size;
    let (x, y, z) = (p.local_x, p.entrance_y, p.local_z);
    let (bx, by, bz) = (sx / 2.0, sy / 2.0, sz / 2.0);
    let pos = [
        x - bx,
        y - by,
        z - bz,
        x + bx,
        y - by,
        z - bz,
        x + bx,
        y + by,
        z - bz,
        x - bx,
        y + by,
        z - bz,
        x - bx,
        y - by,
        z + bz,
        x + bx,
        y - by,
        z + bz,
        x + bx,
        y + by,
        z + bz,
        x - bx,
        y + by,
        z + bz,
    ];
    let idx =
        [0, 2, 1, 0, 3, 2, 4, 5, 6, 4, 6, 7, 0, 1, 5, 0, 5, 4, 3, 7, 6, 3, 6, 2, 0, 4, 7, 0, 7, 3, 1, 2, 6, 1, 6, 5];
    (pos, idx)
}
