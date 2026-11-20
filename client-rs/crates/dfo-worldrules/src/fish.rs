//! world/passiveFish.js: the passive fish's species, how one is picked for a depth and a climate, and where a fish or
//! a schoolmate is placed in the water column. Also the Unity draws (`Random.Range`, `insideUnitCircle`) and vector
//! helpers the deep water's spawn rules share.
//!
//! Left out: the `PassiveFishSchool` and `PassiveFish` steering (a drawn billboard's per-frame animation that asks the
//! engine for raycasts and water columns every frame; the drawing host keeps it) and `restoreIconAspect` (a picture).
//!
//! CLIENT-DECIDES: src/world/passiveFish.js:273 `pickSpecies`: the species is the item (templates 9001 to 9007) the
//! player takes. Server: pick the species, or check the taken template against the pixel's climate and depth.

use std::sync::OnceLock;

use dfo_motor::jsmath::{self, cos, fround as f32, hypot2, hypot3, max, min, sin, sqrt};

use crate::js;

/// A roll: `Random.value`, a number in 0..1. The JS takes the same stream from its injectable roll.
pub type Roll<'a> = &'a mut dyn FnMut() -> f64;

/// `x` held to 0..1; NaN stays NaN as in the JS.
pub fn clamp01(v: f64) -> f64 {
    v.clamp(0.0, 1.0)
}

/// `Random.Range(int, int)`: `min` when the range is empty, else `min` plus a whole step drawn below `max`.
pub fn range_int(min: f64, max_exclusive: f64, roll: Roll) -> f64 {
    if max_exclusive <= min {
        min
    } else {
        min + jsmath::floor(roll() * (max_exclusive - min))
    }
}

/// `Random.Range(float, float)`, every step in float32 as the C# does it.
pub fn range_float(min: f64, max: f64, roll: Roll) -> f64 {
    f32(f32(min) + f32(f32(f32(max) - f32(min)) * f32(roll())))
}

/// `Mathf.RoundToInt`: halves go to the even neighbour.
pub fn round_to_int(v: f64) -> f64 {
    let f = jsmath::floor(v);
    if v - f != 0.5 {
        js::round(v)
    } else if f % 2.0 == 0.0 {
        f
    } else {
        f + 1.0
    }
}

/// `Math.acos` as V8 answers it (fdlibm's `__ieee754_acos`); jsmath has none.
#[allow(clippy::excessive_precision, clippy::approx_constant)]
pub fn acos(x: f64) -> f64 {
    const PI: f64 = 3.14159265358979311600e+00;
    const PIO2_HI: f64 = 1.57079632679489655800e+00;
    const PIO2_LO: f64 = 6.12323399573676603587e-17;
    const PS: [f64; 6] = [
        1.66666666666666657415e-01,
        -3.25565818622400915405e-01,
        2.01212532134862925881e-01,
        -4.00555345006794114027e-02,
        7.91534994289814532176e-04,
        3.47933107596021167570e-05,
    ];
    const QS: [f64; 4] = [
        -2.40339491173441421878e+00,
        2.02094576023350569471e+00,
        -6.88283971605453293030e-01,
        7.70381505559019352791e-02,
    ];
    let pq = |z: f64| {
        let p = z * (PS[0] + z * (PS[1] + z * (PS[2] + z * (PS[3] + z * (PS[4] + z * PS[5])))));
        let q = 1.0 + z * (QS[0] + z * (QS[1] + z * (QS[2] + z * QS[3])));
        p / q
    };
    let bits = x.to_bits();
    let hx = (bits >> 32) as u32 as i32;
    let lx = bits as u32;
    let ix = hx & 0x7fff_ffff;
    if ix >= 0x3ff0_0000 {
        if ((ix - 0x3ff0_0000) as u32 | lx) == 0 {
            return if hx > 0 { 0.0 } else { PI + 2.0 * PIO2_LO };
        }
        return f64::NAN;
    }
    if ix < 0x3fe0_0000 {
        if ix <= 0x3c60_0000 {
            return PIO2_HI + PIO2_LO;
        }
        let r = pq(x * x);
        return PIO2_HI - (x - (PIO2_LO - x * r));
    }
    if hx < 0 {
        let z = (1.0 + x) * 0.5;
        let s = sqrt(z);
        let w = pq(z) * s - PIO2_LO;
        return PI - 2.0 * (s + w);
    }
    let z = (1.0 - x) * 0.5;
    let s = sqrt(z);
    let df = f64::from_bits(s.to_bits() & 0xffff_ffff_0000_0000);
    let c = (z - df * df) / (s + df);
    let w = pq(z) * s + c;
    2.0 * (df + w)
}

/// A point or a direction in the world.
pub type V3 = [f64; 3];

fn sqr_mag(v: V3) -> f64 {
    v[0] * v[0] + v[1] * v[1] + v[2] * v[2]
}

/// `Vector3.Normalize`: zero when the length is under Unity's epsilon.
pub fn normalized(v: V3) -> V3 {
    let m = hypot3(v[0], v[1], v[2]);
    if m > 1e-5 {
        [v[0] / m, v[1] / m, v[2] / m]
    } else {
        [0.0; 3]
    }
}

fn dot3(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross3(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn lerp3(a: V3, b: V3, t: f64) -> V3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

/// `v` turned `angle` radians about the unit `axis` (Rodrigues).
fn rotate_about(v: V3, axis: V3, angle: f64) -> V3 {
    let (c, s) = (cos(angle), sin(angle));
    let d = dot3(axis, v) * (1.0 - c);
    let x = cross3(axis, v);
    [v[0] * c + x[0] * s + axis[0] * d, v[1] * c + x[1] * s + axis[1] * d, v[2] * c + x[2] * s + axis[2] * d]
}

const K_EPSILON: f64 = 0.00001;

/// A unit vector square to the unit `n` (Unity's OrthoNormalVectorFast).
fn ortho_normal(n: V3) -> V3 {
    if n[2].abs() > std::f64::consts::FRAC_1_SQRT_2 {
        let k = 1.0 / sqrt(n[1] * n[1] + n[2] * n[2]);
        return [0.0, -n[2] * k, n[1] * k];
    }
    let k = 1.0 / sqrt(n[0] * n[0] + n[1] * n[1]);
    [-n[1] * k, n[0] * k, 0.0]
}

/// `Vector3.Slerp`: `a` turned toward `b` by `t` (held to 0..1) of the angle between them, its length lerped. A straight
/// lerp when either is zero or both point the same way; a half turn about any square axis when they point apart.
pub fn vector3_slerp(a: V3, b: V3, t: f64) -> V3 {
    let t = clamp01(t);
    let am = hypot3(a[0], a[1], a[2]);
    let bm = hypot3(b[0], b[1], b[2]);
    if am < K_EPSILON || bm < K_EPSILON {
        return lerp3(a, b, t);
    }
    let len = am + (bm - am) * t;
    let d = dot3(a, b) / (am * bm);
    if d > 1.0 - K_EPSILON {
        return lerp3(a, b, t);
    }
    let an = [a[0] / am, a[1] / am, a[2] / am];
    let out = if d < -1.0 + K_EPSILON {
        rotate_about(an, ortho_normal(an), std::f64::consts::PI * t)
    } else {
        rotate_about(an, normalized(cross3(a, b)), acos(d) * t)
    };
    [out[0] * len, out[1] * len, out[2] * len]
}

/// `Vector3.Reflect`.
pub fn reflect3(dir: V3, n: V3) -> V3 {
    let k = -2.0 * dot3(n, dir);
    [dir[0] + n[0] * k, dir[1] + n[1] * k, dir[2] + n[2] * k]
}

/// `Random.insideUnitCircle`: a uniform point in the unit disc, by rejection (64 tries, then the centre).
pub fn inside_unit_circle(roll: Roll) -> [f64; 2] {
    for _ in 0..64 {
        let x = roll() * 2.0 - 1.0;
        let y = roll() * 2.0 - 1.0;
        if x * x + y * y <= 1.0 {
            return [x, y];
        }
    }
    [0.0, 0.0]
}

/// WaterBiome's flags (world/underwater/underwaterDecorations.js).
pub mod water_biome {
    pub const NONE: u32 = 0;
    pub const OPEN_OCEAN: u32 = 1;
    pub const TROPICAL: u32 = 2;
    pub const TEMPERATE: u32 = 4;
    pub const SWAMP: u32 = 8;
    pub const COLD: u32 = 0x10;
    pub const DESERT: u32 = 0x20;
    pub const ANY: u32 = 0x3f;
}
use water_biome as wb;

/// ClimateToBiome: a pixel's climate to its water biome; the open ocean for any other climate.
pub fn climate_to_biome(climate_index: f64) -> u32 {
    if !climate_index.is_finite() || climate_index.fract() != 0.0 {
        return wb::OPEN_OCEAN;
    }
    match climate_index as i64 {
        229 | 227 => wb::TROPICAL,
        228 => wb::SWAMP,
        231 | 232 => wb::TEMPERATE,
        230 | 226 => wb::COLD,
        224 | 225 => wb::DESERT,
        _ => wb::OPEN_OCEAN,
    }
}

/// The fish items' templates, 9001 to 9007 (CustomItemTemplateIndices).
pub const FISH_TEMPLATE_INDICES: [f64; 7] = [9001.0, 9002.0, 9003.0, 9004.0, 9005.0, 9006.0, 9007.0];
/// FishItemGroup: ItemGroups.UselessItems2, where custom items live.
pub const FISH_ITEM_GROUP: f64 = 9.0;
/// The depth fraction over which a species' (or a foe's) weight falls off past its band's edge.
pub const DEPTH_EDGE_SOFTNESS: f64 = 0.18;
/// The fish pictures' archive.
pub const FISH_TEXTURE_ARCHIVE: f64 = 216.0;

/// One passive fish species: its item, picture, weight, size, speeds, school size, biomes and depth band.
#[derive(Debug, Clone, PartialEq)]
pub struct Species {
    pub template_index: f64,
    pub item_name: String,
    pub texture_archive: f64,
    pub texture_record: f64,
    pub spawn_weight: f64,
    pub billboard_height: f64,
    pub billboard_aspect: f64,
    pub texture_name: String,
    pub cruise_speed_multiplier: f64,
    pub flee_speed_multiplier: f64,
    pub min_school_size: f64,
    pub max_school_size: f64,
    pub min_height_multiplier: f64,
    pub max_height_multiplier: f64,
    pub flee_dart_hold_min: f64,
    pub flee_dart_hold_max: f64,
    pub biomes: u32,
    pub min_depth_fraction: f64,
    pub max_depth_fraction: f64,
}

/// What [`passive_fish_species`] takes, in the constructor's order. The C#'s defaults for the last five are 1, 1, 1.6,
/// 2.8 and [`FISH_TEXTURE_ARCHIVE`].
#[derive(Debug, Clone)]
pub struct SpeciesArgs<'a> {
    pub template_index: f64,
    pub item_name: &'a str,
    pub texture_record: f64,
    pub spawn_weight: f64,
    pub billboard_height: f64,
    pub billboard_aspect: f64,
    pub texture_name: &'a str,
    pub cruise_speed_multiplier: f64,
    pub flee_speed_multiplier: f64,
    pub min_school_size: f64,
    pub max_school_size: f64,
    pub biomes: u32,
    pub min_depth_fraction: f64,
    pub max_depth_fraction: f64,
    pub min_height_multiplier: f64,
    pub max_height_multiplier: f64,
    pub flee_dart_hold_min: f64,
    pub flee_dart_hold_max: f64,
    pub texture_archive: f64,
}

/// The species' clamps: at least one in a school and the max no less; a height multiplier of at least 0.05; a dart
/// held at least 0.1 s; no biome means every biome; the depth band in order and inside 0..1.
pub fn passive_fish_species(a: &SpeciesArgs) -> Species {
    let min_school = max(1.0, a.min_school_size);
    let min_h = max(f32(0.05), f32(a.min_height_multiplier));
    let dart_min = max(f32(0.1), f32(a.flee_dart_hold_min));
    Species {
        template_index: a.template_index,
        item_name: a.item_name.to_string(),
        texture_archive: a.texture_archive,
        texture_record: a.texture_record,
        spawn_weight: a.spawn_weight,
        billboard_height: f32(a.billboard_height),
        billboard_aspect: f32(a.billboard_aspect),
        texture_name: a.texture_name.to_string(),
        cruise_speed_multiplier: f32(a.cruise_speed_multiplier),
        flee_speed_multiplier: f32(a.flee_speed_multiplier),
        min_school_size: min_school,
        max_school_size: max(min_school, a.max_school_size),
        min_height_multiplier: min_h,
        max_height_multiplier: max(min_h, f32(a.max_height_multiplier)),
        flee_dart_hold_min: dart_min,
        flee_dart_hold_max: max(dart_min, f32(a.flee_dart_hold_max)),
        biomes: if a.biomes == wb::NONE { wb::ANY } else { a.biomes },
        min_depth_fraction: clamp01(min(f32(a.min_depth_fraction), f32(a.max_depth_fraction))),
        max_depth_fraction: clamp01(max(f32(a.min_depth_fraction), f32(a.max_depth_fraction))),
    }
}

/// One catalog row: the template, name, record, weight, height, aspect, texture name, cruise and flee multipliers,
/// school sizes, biomes, depth band, height multipliers and dart hold.
type Row = (f64, &'static str, f64, f64, f64, f64, &'static str, [f64; 4], u32, [f64; 2], [f64; 4]);

#[rustfmt::skip]
const ROWS: [Row; 7] = [
    (9001.0, "Longnose Butterflyfish", 42.0, 10.0, 0.5, 1.3958334, "longnose_butterflyfish", [1.0, 1.0, 8.0, 16.0], wb::TROPICAL, [0.0, 0.35], [0.85, 1.15, 1.1, 2.2]),
    (9002.0, "Largemouth Bass", 43.0, 4.0, 1.2, 2.2962964, "largemouth_bass", [1.3, 1.3, 1.0, 2.0], wb::TEMPERATE | wb::SWAMP | wb::DESERT, [0.0, 0.45], [0.9, 1.25, 1.8, 3.2]),
    (9003.0, "Canary Rockfish", 44.0, 8.0, 0.5, 2.7333333, "canary_rockfish", [1.2, 1.2, 2.0, 4.0], wb::OPEN_OCEAN | wb::TEMPERATE | wb::COLD | wb::DESERT, [0.35, 1.0], [0.85, 1.15, 1.3, 2.4]),
    (9004.0, "Crucian Carp", 45.0, 6.0, 1.2, 1.64, "crucian_carp", [0.8, 0.8, 1.0, 3.0], wb::TEMPERATE | wb::SWAMP, [0.0, 0.4], [0.85, 1.2, 1.6, 3.0]),
    (9005.0, "Mackerel", 46.0, 15.0, 0.8, 2.2666667, "mackerel", [1.1, 1.1, 5.0, 12.0], wb::ANY, [0.1, 1.0], [0.8, 1.2, 0.9, 1.8]),
    (9006.0, "White Zebra Angelfish", 47.0, 2.0, 0.4, 0.625, "white_zebra_angelfish", [1.3, 1.3, 1.0, 1.0], wb::TROPICAL, [0.0, 0.35], [0.85, 1.15, 1.1, 2.0]),
    (9007.0, "Finulon", 41.0, 5.0, 1.8, 1.7083334, "finulon", [1.2, 1.2, 1.0, 1.0], wb::OPEN_OCEAN | wb::COLD, [0.6, 1.0], [0.8, 1.1, 1.4, 2.6]),
];

/// The seven species (PassiveFishSpeciesCatalog.All), in the catalog's order.
pub fn catalog() -> &'static [Species] {
    static ALL: OnceLock<Vec<Species>> = OnceLock::new();
    ALL.get_or_init(|| {
        ROWS.iter()
            .map(|&(t, name, rec, w, h, asp, tex, s, biomes, d, m)| {
                passive_fish_species(&SpeciesArgs {
                    template_index: t,
                    item_name: name,
                    texture_record: rec,
                    spawn_weight: w,
                    billboard_height: h,
                    billboard_aspect: asp,
                    texture_name: tex,
                    cruise_speed_multiplier: s[0],
                    flee_speed_multiplier: s[1],
                    min_school_size: s[2],
                    max_school_size: s[3],
                    biomes,
                    min_depth_fraction: d[0],
                    max_depth_fraction: d[1],
                    min_height_multiplier: m[0],
                    max_height_multiplier: m[1],
                    flee_dart_hold_min: m[2],
                    flee_dart_hold_max: m[3],
                    texture_archive: FISH_TEXTURE_ARCHIVE,
                })
            })
            .collect()
    })
}

/// A species by its item template.
pub fn species_of_template(template_index: f64) -> Option<&'static Species> {
    catalog().iter().find(|s| s.template_index == template_index)
}

/// Whether an item template is one of the fish.
pub fn is_fish_template_index(template_index: f64) -> bool {
    FISH_TEMPLATE_INDICES.contains(&template_index)
}

/// DepthWeight01: 1 inside the species' band, falling to 0 over [`DEPTH_EDGE_SOFTNESS`] past either edge.
pub fn depth_weight01(s: &Species, depth_fraction: f64) -> f64 {
    if depth_fraction >= s.min_depth_fraction && depth_fraction <= s.max_depth_fraction {
        return 1.0;
    }
    let off = if depth_fraction < s.min_depth_fraction {
        f32(s.min_depth_fraction - depth_fraction)
    } else {
        f32(depth_fraction - s.max_depth_fraction)
    };
    clamp01(f32(1.0 - f32(off / f32(DEPTH_EDGE_SOFTNESS))))
}

/// EffectiveWeight: none outside the species' biomes, else its weight times the depth's.
pub fn effective_weight(s: &Species, biome: u32, depth_fraction: f64) -> f64 {
    if s.biomes & biome == 0 {
        return 0.0;
    }
    f32(s.spawn_weight * depth_weight01(s, depth_fraction))
}

fn total_weight(spawnable: &[&Species]) -> f64 {
    spawnable.iter().fold(0.0, |t, s| t + s.spawn_weight)
}

/// PickRandom(climate, depth): a species drawn by its effective weight, or by its bare weight when the biome and the
/// depth leave none. `spawnable` is the catalog's spawnable species in order.
pub fn pick_species<'a>(
    spawnable: &[&'a Species],
    climate_index: f64,
    depth_fraction: f64,
    roll: Roll,
) -> Option<&'a Species> {
    if total_weight(spawnable) <= 0.0 {
        return None;
    }
    let biome = climate_to_biome(climate_index);
    let depth = clamp01(f32(depth_fraction));
    let mut sum = 0.0;
    for s in spawnable {
        sum = f32(sum + effective_weight(s, biome, depth));
    }
    if sum <= 0.0 {
        return pick_species_by_weight(spawnable, roll);
    }
    let mut r = f32(roll() * sum);
    for s in spawnable {
        let w = effective_weight(s, biome, depth);
        if r < w {
            return Some(s);
        }
        r = f32(r - w);
    }
    spawnable.last().copied()
}

/// PickRandom(): a whole draw below the total weight walked down the list; the first when it runs off.
pub fn pick_species_by_weight<'a>(spawnable: &[&'a Species], roll: Roll) -> Option<&'a Species> {
    let total = total_weight(spawnable);
    if total <= 0.0 {
        return None;
    }
    let mut n = jsmath::floor(roll() * total);
    for s in spawnable {
        if n < s.spawn_weight {
            return Some(s);
        }
        n -= s.spawn_weight;
    }
    spawnable.first().copied()
}

/// A water column (DeepWaterWorld.TryGetWaterColumn): the sea's surface, its floor and the depth between.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Column {
    pub ocean_y: f64,
    pub seafloor_y: f64,
    pub depth: f64,
}

/// What the placement rules ask of the sea: the column at a point and its rendered floor there.
pub trait WaterColumns {
    /// The column at (x, z), or none (land, or outside the sea).
    fn column(&self, x: f64, z: f64) -> Option<Column>;
    /// The floor's rendered height (the column's own floor where no mesh has one).
    fn rendered_seafloor_y(&self, column: &Column, x: f64, z: f64) -> f64;
}

pub const FISH_ATTEMPTS_PER_PIXEL: f64 = 90.0;
pub const PASSIVE_FISH_FREQUENCY_AT_MIDPOINT: f64 = 3.0;
pub const MINIMUM_FISH_COLUMN_DEPTH: f64 = 8.0;
pub const SPAWN_SEAFLOOR_CLEARANCE: f64 = 1.2;
pub const SPAWN_SURFACE_CLEARANCE: f64 = 1.4;
pub const SCHOOL_MEMBER_RADIUS: [f64; 2] = [1.2, 5.0];
pub const SCHOOL_MEMBER_MIN_SEPARATION: f64 = 2.2;
pub const SCHOOL_POSITION_ATTEMPTS: usize = 24;
pub const DEEP_FISH_FLOOR_BIAS_START: f64 = 0.55;
pub const DEEP_FISH_FLOOR_BAND_METERS: f64 = 35.0;
pub const MAX_PENDING_FISH_SPAWNS_PER_FRAME: f64 = 5.0;
/// The most live fish (and the cap with no mod instance).
pub const MAX_LIVE_FISH_LIMIT: f64 = 1080.0;
/// A school turns back from water shallower than this, and so does a fish.
pub const MINIMUM_SWIM_DEPTH: f64 = 2.0;

/// ScaledAttemptsPerPixel: 90 times the frequency over its midpoint's 3, in floats, rounded as Unity rounds.
pub fn scaled_attempts_per_pixel(frequency: f64) -> f64 {
    max(0.0, round_to_int(f32(FISH_ATTEMPTS_PER_PIXEL * f32(f32(frequency) / PASSIVE_FISH_FREQUENCY_AT_MIDPOINT))))
}

/// GetSchoolRadius: 2.5 m and 0.45 m a fish, held to 1.2..5.
pub fn school_radius(school_size: f64) -> f64 {
    min(5.0, max(1.2, 2.5 + school_size * 0.45))
}

/// GetFishBillboardSize: (width, height), the width the height times the species' aspect.
pub fn fish_billboard_size(s: &Species, height: f64) -> (f64, f64) {
    (height * s.billboard_aspect, height)
}

/// The height band a fish may swim in at a point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColumnRange {
    pub min_y: f64,
    pub max_y: f64,
    pub ocean_y: f64,
    pub column: Column,
}

/// TryResolveColumnRange: a column at least 8 m deep, between the floor's clearance and the surface's; none when the
/// band is empty.
pub fn resolve_column_range(
    w: &dyn WaterColumns,
    x: f64,
    z: f64,
    floor_clearance: f64,
    surface_clearance: f64,
) -> Option<ColumnRange> {
    let col = w.column(x, z)?;
    if col.depth < MINIMUM_FISH_COLUMN_DEPTH {
        return None;
    }
    let min_y = w.rendered_seafloor_y(&col, x, z) + floor_clearance;
    let max_y = col.ocean_y - surface_clearance;
    if max_y <= min_y {
        None
    } else {
        Some(ColumnRange { min_y, max_y, ocean_y: col.ocean_y, column: col })
    }
}

/// TryPickFishY: a depth inside the species' band of the sea's depth and inside the column's range; past 0.55 of the
/// depth the pick leans toward the floor's lowest 35 m. The world height, or none.
pub fn pick_fish_y(min_y: f64, max_y: f64, ocean_y: f64, s: &Species, water_depth: f64, roll: Roll) -> Option<f64> {
    if max_y <= min_y {
        return None;
    }
    let depth = max(1.0, water_depth);
    let lo = max(s.min_depth_fraction * depth, ocean_y - max_y);
    let hi = min(s.max_depth_fraction * depth, ocean_y - min_y);
    if hi <= lo {
        return None;
    }
    let mut d = range_float(lo, hi, roll);
    let bias = clamp01((clamp01((ocean_y - min_y) / depth) - DEEP_FISH_FLOOR_BIAS_START) / 0.45);
    if bias > 0.0 {
        d += (range_float(max(lo, hi - DEEP_FISH_FLOOR_BAND_METERS), hi, roll) - d) * bias;
    }
    Some(ocean_y - d)
}

/// TryResolveFishPosition: the clearances at least half the tallest the species draws; the point and its column.
pub fn resolve_fish_position(
    w: &dyn WaterColumns,
    x: f64,
    z: f64,
    s: &Species,
    water_depth: f64,
    roll: Roll,
) -> Option<(V3, Column)> {
    let half = 0.5 * s.billboard_height * s.max_height_multiplier;
    let r = resolve_column_range(w, x, z, max(SPAWN_SEAFLOOR_CLEARANCE, half), max(SPAWN_SURFACE_CLEARANCE, half))?;
    let y = pick_fish_y(r.min_y, r.max_y, r.ocean_y, s, water_depth, roll)?;
    Some(([x, y, z], r.column))
}

/// TryPickSchoolmatePosition: 24 tries on the ring 1.2 m to the school's radius, within a metre of the centre's depth,
/// at least 2.2 m from every schoolmate already placed. The point and its column, or none.
pub fn pick_schoolmate_position(
    w: &dyn WaterColumns,
    center: V3,
    radius: f64,
    existing: Option<&[V3]>,
    roll: Roll,
) -> Option<(V3, Column)> {
    let sep_sq = f32(4.84);
    for _ in 0..SCHOOL_POSITION_ATTEMPTS {
        let mut c = inside_unit_circle(roll);
        if c[0] * c[0] + c[1] * c[1] < 0.01 {
            c = [1.0, 0.0];
        }
        let m = hypot2(c[0], c[1]);
        let r = range_float(SCHOOL_MEMBER_RADIUS[0], radius, roll);
        let x = center[0] + (c[0] / m) * r;
        let z = center[2] + (c[1] / m) * r;
        let Some(range) = resolve_column_range(w, x, z, SPAWN_SEAFLOOR_CLEARANCE, SPAWN_SURFACE_CLEARANCE) else {
            continue;
        };
        let mut pos = [x, range_float(range.min_y, range.max_y, roll), z];
        // ClampToSchoolDepth asks the column again.
        if let Some(col) = w.column(x, z) {
            let lo = w.rendered_seafloor_y(&col, x, z) + SPAWN_SEAFLOOR_CLEARANCE;
            let hi = col.ocean_y - SPAWN_SURFACE_CLEARANCE;
            pos[1] = min(hi, max(lo, center[1] + range_float(-1.0, 1.0, roll)));
        }
        let clear =
            existing.is_none_or(|e| e.iter().all(|q| sqr_mag([pos[0] - q[0], pos[1] - q[1], pos[2] - q[2]]) >= sep_sq));
        if clear {
            return Some((pos, range.column));
        }
    }
    None
}

/// A ray's hit: how far along it, and the surface's outward normal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RayHit {
    pub dist: f64,
    pub normal: V3,
}

/// A ray against an upright capsule (a character controller: feet at `feet`, caps of `radius`, `height` tall): the
/// nearest hit within `max_dist`. Only near crossings count, so a ray starting inside meets nothing (Physics.Raycast).
pub fn ray_upright_capsule(o: V3, d: V3, max_dist: f64, feet: V3, radius: f64, height: f64) -> Option<RayHit> {
    let ya = feet[1] + radius;
    let yb = feet[1] + max(radius, height - radius);
    let mut best: Option<RayHit> = None;
    let mut take = |t: f64, n: V3| {
        if t >= 0.0 && t <= max_dist && best.is_none_or(|b| t < b.dist) {
            best = Some(RayHit { dist: t, normal: normalized(n) });
        }
    };
    let ox = o[0] - feet[0];
    let oz = o[2] - feet[2];
    let a = d[0] * d[0] + d[2] * d[2];
    if a > 1e-12 {
        let b = 2.0 * (ox * d[0] + oz * d[2]);
        let c = ox * ox + oz * oz - radius * radius;
        let disc = b * b - 4.0 * a * c;
        if disc >= 0.0 {
            let t = (-b - sqrt(disc)) / (2.0 * a);
            let y = o[1] + d[1] * t;
            if y >= ya && y <= yb {
                take(t, [ox + d[0] * t, 0.0, oz + d[2] * t]);
            }
        }
    }
    for cy in [ya, yb] {
        let (lx, ly, lz) = (o[0] - feet[0], o[1] - cy, o[2] - feet[2]);
        let b = lx * d[0] + ly * d[1] + lz * d[2];
        let c = lx * lx + ly * ly + lz * lz - radius * radius;
        let disc = b * b - c;
        if disc < 0.0 {
            continue;
        }
        let t = -b - sqrt(disc);
        let p = [o[0] + d[0] * t, o[1] + d[1] * t, o[2] + d[2] * t];
        if (cy == ya && p[1] <= ya) || (cy == yb && p[1] >= yb) {
            take(t, [p[0] - feet[0], p[1] - cy, p[2] - feet[2]]);
        }
    }
    best
}
