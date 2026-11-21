//! The air (src/systems/weather/airTemperature.js): a temperature at every place, height and minute, pure in the three,
//! and the snow share of what falls in it. A host hands the law its map ([`AirGround`]): the climates, the ground's mean
//! height, the volcano's heat. src/systems/weather/airGround.js builds that map from the landforms and the drawing thread's terrain, so only
//! its `metresOfUnits` is here.

// Mirrors the JS shapes as written.
#![allow(clippy::type_complexity)]

use std::cell::RefCell;
use std::collections::HashMap;

use crate::travel::climate;
use crate::v8math::{cos, max, min, seeded_first};

/// Field metres a map pixel's side (src/world/terrain/terrainSampler.js TERRAIN_SIZE).
pub const TERRAIN_SIZE: f64 = 32768.0 * 0.025;
/// The map's pixels across and down (MapsFile).
pub const MAX_MAP_PIXEL_X: f64 = 1000.0;
pub const MAX_MAP_PIXEL_Y: f64 = 500.0;
/// The streamed terrain's vertical scale, and the kernel's sea in its units (src/world/terrain/terrainSampler.js).
pub const STREAMING_TERRAIN_SCALE: f64 = 1.25;
pub const SCALED_OCEAN_ELEVATION: f64 = (3.4 * 8.0f64) as f32 as f64;
/// The sea's surface in world metres.
pub const SEA_LEVEL_M: f64 = SCALED_OCEAN_ELEVATION * STREAMING_TERRAIN_SCALE;
pub const LAPSE_C_PER_M: f64 = 0.0065;
pub const COLDEST_DAY: f64 = 20.0;
pub const WARMEST_HOUR: f64 = 15.0;
pub const LATITUDE_C_PER_ROW: f64 = 0.008;
pub const SNOW_ALL_C: f64 = 0.0;
pub const RAIN_ALL_C: f64 = 2.5;
/// The day's swing under full cloud, a fall's chill and a snow system's own cold.
pub const FALL_DAY_UNDER_CLOUD: f64 = 0.4;
pub const FALL_CHILL: f64 = 1.5;
pub const FALL_SNOW_COLD: f64 = 1.5;
/// The Eltheric Ocean's box on the map's pixels, and the margin the latitude eases across (src/world/ethericSea.js).
pub const ETHER_BOX: (f64, f64, f64, f64) = (64.0, 8128.0, -7680.0, -2688.0);
pub const ETHER_MARGIN: f64 = 64.0;

/// A climate's air at the sea: its year's mean, the seasons' and the day's half-ranges, its spells' swing, its median row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AirRow {
    pub mean: f64,
    pub amp: f64,
    pub day: f64,
    pub spell: f64,
    pub row: f64,
}
const fn row(mean: f64, amp: f64, day: f64, spell: f64, r: f64) -> AirRow {
    AirRow { mean, amp, day, spell, row: r }
}
/// CLIMATE_AIR: each climate's row (an unknown climate reads the woodlands').
pub fn climate_air(c: i64) -> AirRow {
    match c {
        climate::OCEAN => row(11.0, 6.0, 2.0, 3.5, 263.0),
        climate::DESERT => row(22.0, 9.0, 8.0, 3.5, 443.0),
        climate::DESERT2 => row(21.0, 10.0, 9.0, 3.5, 476.0),
        climate::MOUNTAIN => row(13.8, 11.0, 5.0, 5.0, 194.0),
        climate::RAINFOREST => row(26.0, 2.0, 4.0, 1.5, 328.0),
        climate::SWAMP => row(16.0, 7.0, 3.0, 3.0, 325.0),
        climate::SUBTROPICAL => row(20.0, 6.0, 5.0, 2.5, 387.0),
        climate::MOUNTAIN_WOODS => row(11.2, 11.0, 5.0, 5.0, 134.0),
        climate::HAUNTED_WOODLANDS => row(10.4, 11.0, 4.5, 5.0, 18.0),
        _ => row(11.4, 11.0, 4.5, 5.0, 111.0),
    }
}

/// The spell's octaves (cell metres, minutes, weight), its drift (m a minute east, north) and its salt.
const SPELL_OCTAVES: [(f64, f64, f64); 2] = [(240000.0, 5760.0, 0.7), (60000.0, 1440.0, 0.3)];
const SPELL_DRIFT: (f64, f64) = (18.0, 6.0);
const SPELL_SALT: f64 = 1_095_324_244.0; // 'AIRT'
/// The sea's hand on the coasts: its share at the shore, the pixels it fades over inland and offshore, the reach.
pub const MARITIME_COAST: f64 = 0.5;
pub const MARITIME_INLAND: f64 = 12.0;
pub const MARITIME_OFFSHORE: f64 = 12.0;
const MARITIME_REACH: i64 = 12;
const TILE: i64 = 32;

fn smooth(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}
fn smooth_clamp(t: f64) -> f64 {
    if t <= 0.0 {
        0.0
    } else if t >= 1.0 {
        1.0
    } else {
        t * t * (3.0 - 2.0 * t)
    }
}
/// `v || 0` for a number.
pub(crate) fn or0(v: f64) -> f64 {
    if v.is_nan() || v == 0.0 {
        0.0
    } else {
        v
    }
}
/// `Math.max(0, Math.min(1, v))`.
pub(crate) fn clamp01(v: f64) -> f64 {
    max(0.0, min(1.0, v))
}

/// The snow share of what falls in air at `celsius`: 1 all snow, 0 all rain, between them both.
pub fn snow_share_of(celsius: f64) -> f64 {
    if !celsius.is_finite() {
        return 0.0;
    }
    if celsius <= SNOW_ALL_C {
        return 1.0;
    }
    if celsius >= RAIN_ALL_C {
        return 0.0;
    }
    1.0 - smooth((celsius - SNOW_ALL_C) / (RAIN_ALL_C - SNOW_ALL_C))
}
/// The climate's air at the sea on the year's day `day`.
pub fn season_air(p: &AirRow, day: f64) -> f64 {
    p.mean - p.amp * cos(2.0 * std::f64::consts::PI * (day - COLDEST_DAY) / 360.0)
}
/// The day's swing at `hour` under `cloud`.
pub fn day_air(p: &AirRow, hour: f64, cloud: f64) -> f64 {
    p.day
        * cos(2.0 * std::f64::consts::PI * (hour - WARMEST_HOUR) / 24.0)
        * (1.0 - (1.0 - FALL_DAY_UNDER_CLOUD) * min(1.0, max(0.0, cloud)))
}

fn hash3(i: f64, j: f64, k: f64, salt: f64) -> f64 {
    use crate::v8math::imul;
    let h = imul(i, 0x27d4_eb2d as f64)
        ^ imul(j, 0x1656_67b1 as f64)
        ^ imul(k, 0x9e37_79b1u32 as f64)
        ^ crate::js::to_int32(salt);
    seeded_first(h as u32)
}
fn noise3(x: f64, z: f64, t: f64, cell: f64, minutes: f64, salt: f64) -> f64 {
    let (qx, qz, qt) = (x / cell, z / cell, t / minutes);
    let (i, j, k) = (qx.floor(), qz.floor(), qt.floor());
    let (u, v, w) = (smooth(qx - i), smooth(qz - j), smooth(qt - k));
    let a0 = hash3(i, j, k, salt);
    let b0 = hash3(i + 1.0, j, k, salt);
    let c0 = hash3(i, j + 1.0, k, salt);
    let d0 = hash3(i + 1.0, j + 1.0, k, salt);
    let a1 = hash3(i, j, k + 1.0, salt);
    let b1 = hash3(i + 1.0, j, k + 1.0, salt);
    let c1 = hash3(i, j + 1.0, k + 1.0, salt);
    let d1 = hash3(i + 1.0, j + 1.0, k + 1.0, salt);
    let (e0, f0) = (a0 + (b0 - a0) * u, c0 + (d0 - c0) * u);
    let (e1, f1) = (a1 + (b1 - a1) * u, c1 + (d1 - c1) * u);
    let (z0, z1) = (e0 + (f0 - e0) * v, e1 + (f1 - e1) * v);
    z0 + (z1 - z0) * w
}
/// The spell in the air mass's own frame, in [-1, 1].
pub fn spell_of(x: f64, z: f64, t: f64) -> f64 {
    let mut n = 0.0;
    for (k, &(cell, minutes, weight)) in SPELL_OCTAVES.iter().enumerate() {
        n += weight * noise3(x, z, t, cell, minutes, SPELL_SALT + k as f64);
    }
    max(-1.0, min(1.0, (n - 0.5) * 4.0))
}
/// The spell at field (x, z) and event minute `t`, carried on its drift.
pub fn spell_at(x: f64, z: f64, t: f64) -> f64 {
    spell_of(x - SPELL_DRIFT.0 * t, z - SPELL_DRIFT.1 * t, t)
}

/// The year's day (0..360) and the hour (0..24) of a sky minute.
pub fn day_and_hour_of(sky_minutes: f64) -> (f64, f64) {
    let m = ((sky_minutes % 518_400.0) + 518_400.0) % 518_400.0;
    (m / 1440.0, (m % 1440.0) / 60.0)
}
/// The year's day of a sky minute.
pub fn day_of_sky(sky_minutes: f64) -> f64 {
    day_and_hour_of(sky_minutes).0
}

/// What falls at a place: the strongest wet band's intensity, its snow systems' own (`snow_whole`: the whole fall's),
/// and the cloud cover (None: covered where anything falls).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fall {
    pub intensity: f64,
    pub snow: f64,
    pub snow_whole: bool,
    pub cover: Option<f64>,
}
/// The air's terms off a fall: its wetness, its snow, the cover and the chill.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FallAir {
    pub wet: f64,
    pub snow: f64,
    pub cover: f64,
    pub chill: f64,
}
/// airFall.
pub fn air_fall(fall: Option<&Fall>) -> FallAir {
    let wet = fall.map_or(0.0, |f| clamp01(or0(f.intensity)));
    let snow = match fall {
        Some(f) if f.snow_whole => wet,
        Some(f) => clamp01(or0(f.snow)),
        None => 0.0,
    };
    let cover = match fall.and_then(|f| f.cover) {
        None => {
            if wet > 0.0 {
                1.0
            } else {
                0.0
            }
        }
        Some(c) => clamp01(or0(c)),
    };
    FallAir { wet, snow, cover, chill: wet * FALL_CHILL + snow * FALL_SNOW_COLD }
}

/// The host's map for the air: a pixel's climate (None or below zero: the sea), the ground's mean height at field
/// (x, z) in metres above the sea, the volcano's heat there, and the highest a pixel's ground stands.
pub trait AirGround {
    fn climate_at(&self, px: i64, py: i64) -> Option<i64>;
    fn ground_at(&self, _x: f64, _z: f64) -> Option<f64> {
        None
    }
    fn heat_at(&self, _x: f64, _z: f64) -> Option<f64> {
        None
    }
    fn top_at(&self, _px: i64, _py: i64) -> Option<f64> {
        None
    }
}

/// A biome overlay: how much of field (x, z) is the biome's air, and that air.
pub struct AirBiome {
    pub name: String,
    pub share: Box<dyn Fn(f64, f64) -> f64>,
    pub air: AirRow,
}

/// The air's numbers at a place: its climates blended, the latitude, the ground's height, the biomes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AirParams {
    pub mean: f64,
    pub amp: f64,
    pub day: f64,
    pub spell: f64,
    pub ground: f64,
    pub row: f64,
}

struct Tile {
    share: Vec<f32>,
    land: Vec<i16>,
}

/// The air over a host's map (setAirGround, setAirBiome): None reads the woodlands' air at the sea everywhere.
#[derive(Default)]
pub struct Air {
    pub ground: Option<Box<dyn AirGround>>,
    pub biomes: Vec<AirBiome>,
    tiles: RefCell<HashMap<(i64, i64), std::rc::Rc<Tile>>>,
}

impl Air {
    pub fn new(ground: Option<Box<dyn AirGround>>) -> Self {
        Air { ground, biomes: Vec::new(), tiles: RefCell::default() }
    }
    /// setAirBiome: one overlay a name; None clears it.
    pub fn set_biome(&mut self, name: &str, biome: Option<(Box<dyn Fn(f64, f64) -> f64>, AirRow)>) {
        self.biomes.retain(|b| b.name != name);
        if let Some((share, air)) = biome {
            self.biomes.push(AirBiome { name: name.to_string(), share, air });
        }
    }
    fn climate_of(&self, px: i64, py: i64) -> i64 {
        match self.ground.as_ref().and_then(|g| g.climate_at(px, py)) {
            Some(c) if c >= 0 => c,
            _ => climate::OCEAN,
        }
    }
    fn tile(&self, tx: i64, ty: i64) -> std::rc::Rc<Tile> {
        if let Some(t) = self.tiles.borrow().get(&(tx, ty)) {
            return t.clone();
        }
        let r = MARITIME_REACH;
        let w = TILE + 2 * r;
        let (x0, y0) = (tx * TILE - r, ty * TILE - r);
        let n = (w * w) as usize;
        const FAR: f32 = 1e9;
        let d = std::f64::consts::SQRT_2;
        let (mut to_sea, mut to_land) = (vec![0f32; n], vec![0f32; n]);
        let (mut near, mut sea_px) = (vec![0i16; n], vec![false; n]);
        for j in 0..w {
            for i in 0..w {
                let k = (j * w + i) as usize;
                let c = self.climate_of(x0 + i, y0 + j);
                let sea = c == climate::OCEAN;
                sea_px[k] = sea;
                to_sea[k] = if sea { 0.0 } else { FAR };
                to_land[k] = if sea { FAR } else { 0.0 };
                near[k] = if sea { -1 } else { c as i16 };
            }
        }
        let mut relax = |k: usize, q: usize, cost: f64| {
            if f64::from(to_sea[q]) + cost < f64::from(to_sea[k]) {
                to_sea[k] = (f64::from(to_sea[q]) + cost) as f32;
            }
            if f64::from(to_land[q]) + cost < f64::from(to_land[k]) {
                to_land[k] = (f64::from(to_land[q]) + cost) as f32;
                near[k] = near[q];
            }
        };
        let wu = w as usize;
        for j in 0..wu {
            for i in 0..wu {
                let k = j * wu + i;
                if i > 0 {
                    relax(k, k - 1, 1.0);
                }
                if j > 0 {
                    relax(k, k - wu, 1.0);
                    if i > 0 {
                        relax(k, k - wu - 1, d);
                    }
                    if i < wu - 1 {
                        relax(k, k - wu + 1, d);
                    }
                }
            }
        }
        for j in (0..wu).rev() {
            for i in (0..wu).rev() {
                let k = j * wu + i;
                if i < wu - 1 {
                    relax(k, k + 1, 1.0);
                }
                if j < wu - 1 {
                    relax(k, k + wu, 1.0);
                    if i < wu - 1 {
                        relax(k, k + wu + 1, d);
                    }
                    if i > 0 {
                        relax(k, k + wu - 1, d);
                    }
                }
            }
        }
        let t = TILE as usize;
        let (mut share, mut land) = (vec![0f32; t * t], vec![0i16; t * t]);
        let ru = r as usize;
        for j in 0..t {
            for i in 0..t {
                let k = (j + ru) * wu + (i + ru);
                let o = j * t + i;
                if sea_px[k] {
                    let dd = f64::from(to_land[k]);
                    share[o] = if dd >= f64::from(FAR) {
                        1.0
                    } else {
                        (MARITIME_COAST + (1.0 - MARITIME_COAST) * smooth_clamp((dd - 0.5) / MARITIME_OFFSHORE)) as f32
                    };
                    land[o] = if dd >= f64::from(FAR) { climate::OCEAN as i16 } else { near[k] };
                } else {
                    share[o] =
                        (MARITIME_COAST * (1.0 - smooth_clamp((f64::from(to_sea[k]) - 0.5) / MARITIME_INLAND))) as f32;
                    land[o] = near[k];
                }
            }
        }
        let tile = std::rc::Rc::new(Tile { share, land });
        let mut tiles = self.tiles.borrow_mut();
        if tiles.len() >= 512 {
            tiles.clear();
        }
        tiles.insert((tx, ty), tile.clone());
        tile
    }
    /// A pixel's maritime share and the climate whose air it carries.
    pub fn maritime_at(&self, px: i64, py: i64) -> (f64, i64) {
        let (tx, ty) = (px.div_euclid(TILE), py.div_euclid(TILE));
        let tile = self.tile(tx, ty);
        let o = ((py - ty * TILE) * TILE + (px - tx * TILE)) as usize;
        (f64::from(tile.share[o]), i64::from(tile.land[o]))
    }
    /// A pixel's air: its climate's row blended toward the Ocean's by its maritime share.
    pub fn pixel_air(&self, px: i64, py: i64) -> AirRow {
        let (m, land) = self.maritime_at(px, py);
        let own = climate_air(land);
        let ocean = climate_air(climate::OCEAN);
        let mix = |a: f64, b: f64| a + (b - a) * m;
        AirRow {
            mean: mix(own.mean, ocean.mean),
            amp: mix(own.amp, ocean.amp),
            day: mix(own.day, ocean.day),
            spell: mix(own.spell, ocean.spell),
            row: mix(own.row, ocean.row),
        }
    }
    /// airParamsAt: the air's numbers and the ground's height at field (x, z).
    pub fn params_at(&self, x: f64, z: f64) -> AirParams {
        let fx = x / TERRAIN_SIZE - 0.5;
        let fy = (MAX_MAP_PIXEL_Y - 1.0) - z / TERRAIN_SIZE + 0.5;
        let (x0, y0) = (fx.floor(), fy.floor());
        let (u, v) = (fx - x0, fy - y0);
        let mut out = AirParams::default();
        if x0.is_finite() && y0.is_finite() {
            for k in 0..4u32 {
                let w = (if k & 1 == 1 { u } else { 1.0 - u }) * (if k >> 1 == 1 { v } else { 1.0 - v });
                if w == 0.0 {
                    continue;
                }
                let p = self.pixel_air(x0 as i64 + i64::from(k & 1), y0 as i64 + i64::from(k >> 1));
                out.mean += w * p.mean;
                out.amp += w * p.amp;
                out.day += w * p.day;
                out.spell += w * p.spell;
                out.row += w * p.row;
            }
        }
        out.mean += latitude_share(fx, fy) * LATITUDE_C_PER_ROW * (max(0.0, min(MAX_MAP_PIXEL_Y - 1.0, fy)) - out.row);
        let g = self.ground.as_ref().and_then(|g| g.ground_at(x, z)).unwrap_or(0.0);
        out.ground = if g.is_finite() && g > 0.0 { g } else { 0.0 };
        if let Some(h) = self.ground.as_ref().and_then(|g| g.heat_at(x, z)) {
            out.mean += h;
        }
        for b in &self.biomes {
            let s = clamp01(or0((b.share)(x, z)));
            if s <= 0.0 {
                continue;
            }
            out.mean += (b.air.mean - out.mean) * s;
            out.amp += (b.air.amp - out.amp) * s;
            out.day += (b.air.day - out.day) * s;
            out.spell += (b.air.spell - out.spell) * s;
        }
        out
    }
    /// The air at field (x, z), `altitude` metres above the sea (None: the ground's height there), at event minute `t`
    /// whose sky minute is `sky_minutes`, under `fall`. Degrees C.
    pub fn temperature(
        &self,
        x: f64,
        z: f64,
        altitude: Option<f64>,
        t: f64,
        sky_minutes: f64,
        fall: Option<&Fall>,
    ) -> f64 {
        let p = self.params_at(x, z);
        let (day, hour) = day_and_hour_of(sky_minutes);
        let h = match altitude {
            Some(a) if a.is_finite() => a,
            _ => p.ground,
        };
        let f = air_fall(fall);
        let row = AirRow { mean: p.mean, amp: p.amp, day: p.day, spell: p.spell, row: p.row };
        season_air(&row, day) + day_air(&row, hour, f.cover) + p.spell * spell_at(x, z, t)
            - LAPSE_C_PER_M * max(0.0, h)
            - f.chill
    }
}

fn latitude_share(fx: f64, fy: f64) -> f64 {
    let (m, (bx0, bx1, by0, by1)) = (ETHER_MARGIN, ETHER_BOX);
    let depth = min(min(fx - (bx0 - m), (bx1 + m) - fx), min(fy - (by0 - m), (by1 + m) - fy));
    if depth <= 0.0 {
        1.0
    } else {
        1.0 - smooth_clamp(depth / m)
    }
}

/// A world height as metres above the sea.
pub fn altitude_of_world_y(y: f64) -> f64 {
    y - SEA_LEVEL_M
}
/// src/systems/weather/airGround.js metresOfUnits: kernel units as metres above the sea.
pub fn metres_of_units(units: f64) -> f64 {
    units * STREAMING_TERRAIN_SCALE - SEA_LEVEL_M
}
