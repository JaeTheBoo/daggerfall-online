//! The law the snow lies by (src/systems/snowfall.js): the mod's settings as it clamps them, the snowpack's depth over
//! the game's hours, the depth a place resolves to, the winter archives' coverage masks and the main roads' distance
//! fields, the track masks' rasterizer, scroll and contact ramp, the persistent track field kept in the save, the
//! bodies' hollows, the context weights, a blanket quad's blend and the Basic Roads classifier.

use super::{distance_f, lerp_f, round_byte, smooth_step_f, ToGlobal};
use crate::seafloor::{clamp01, f32r, round_to_int};
use std::collections::HashMap;
use std::hash::Hash;

// ---- DynamicSnowSettings and ReadSettings -------------------------------------------------------------------------

/// DynamicSnowMod.MeshResolutions and MaskResolutions: the Surface options' values.
pub const MESH_RESOLUTIONS: [usize; 3] = [97, 129, 161];
pub const MASK_RESOLUTIONS: [usize; 3] = [128, 256, 512];

/// DynamicSnowSettings: every value as the mod clamps it (floats held as the f32 they are).
#[derive(Clone, Debug, PartialEq)]
pub struct SnowSettings {
    pub corpse_impressions_enabled: bool,
    pub corpse_remaining_snow_depth: f64,
    pub corpse_impression_width: f64,
    pub enabled: bool,
    pub activation_override: i32,
    pub debug_snow_depth_override: f64,
    pub settlement_minimum_depth: f64,
    pub settlement_maximum_depth: f64,
    pub wilderness_minimum_depth: f64,
    pub wilderness_maximum_depth: f64,
    pub snowfall_depth_step: f64,
    pub snowfall_depth_hours: f64,
    pub melt_depth_step: f64,
    pub melt_depth_hours: f64,
    pub settlement_boundary_feather: f64,
    pub location_loader_integration: bool,
    pub location_loader_maximum_depth: f64,
    pub location_loader_boundary_feather: f64,
    pub basic_roads_integration: bool,
    pub path_maximum_depth: f64,
    pub path_boundary_feather: f64,
    pub road_berms_enabled: bool,
    pub road_berm_rise: f64,
    pub road_berm_width: f64,
    pub snow_radius: f64,
    pub mesh_resolution: usize,
    pub mask_resolution: usize,
    pub recenter_distance: f64,
    pub max_snow_slope: f64,
    pub texture_world_size: f64,
    pub compression_darkening: f64,
    pub track_impression_strength: f64,
    pub impression_shoulder_width: f64,
    pub player_track_width: f64,
    pub player_remaining_snow: f64,
    pub player_stamp_spacing: f64,
    pub npc_tracks_enabled: bool,
    pub npc_track_width: f64,
    pub npc_remaining_snow: f64,
    pub npc_stamp_spacing: f64,
    pub passive_refill_hours: f64,
    pub snowfall_refill_hours: f64,
    pub streamed_blanket_prototype: bool,
    pub distant_tracks_enabled: bool,
}

impl Default for SnowSettings {
    /// DynamicSnowSettings' field initialisers (SNOWFALL_BUILT_IN).
    fn default() -> Self {
        let f = |v: f64| f32r(v);
        SnowSettings {
            corpse_impressions_enabled: true,
            corpse_remaining_snow_depth: f(0.1),
            corpse_impression_width: f(1.5),
            enabled: true,
            activation_override: 0,
            debug_snow_depth_override: 0.0,
            settlement_minimum_depth: f(0.2),
            settlement_maximum_depth: f(0.4),
            wilderness_minimum_depth: f(0.4),
            wilderness_maximum_depth: f(0.8),
            snowfall_depth_step: f(0.1),
            snowfall_depth_hours: 3.0,
            melt_depth_step: f(0.1),
            melt_depth_hours: 72.0,
            settlement_boundary_feather: 8.0,
            location_loader_integration: true,
            location_loader_maximum_depth: f(0.1),
            location_loader_boundary_feather: 4.0,
            basic_roads_integration: true,
            path_maximum_depth: f(0.1),
            path_boundary_feather: 1.0,
            road_berms_enabled: true,
            road_berm_rise: f(0.05),
            road_berm_width: 2.0,
            snow_radius: 32.0,
            mesh_resolution: 161,
            mask_resolution: 256,
            recenter_distance: 6.0,
            max_snow_slope: 55.0,
            texture_world_size: 4.0,
            compression_darkening: f(0.18),
            track_impression_strength: 1.0,
            impression_shoulder_width: f(0.5),
            player_track_width: f(0.7),
            player_remaining_snow: f(0.18),
            player_stamp_spacing: f(0.25),
            npc_tracks_enabled: true,
            npc_track_width: f(0.55),
            npc_remaining_snow: f(0.28),
            npc_stamp_spacing: f(0.5),
            passive_refill_hours: 12.0,
            snowfall_refill_hours: f(1.5),
            streamed_blanket_prototype: true,
            distant_tracks_enabled: true,
        }
    }
}

/// A declared setting's value as the mod's settings store answers it.
#[derive(Clone, Debug, PartialEq)]
pub enum SettingValue {
    Bool(bool),
    Num(f64),
    Str(String),
    Missing,
}

/// JS's Number(v).
fn js_number(v: &SettingValue) -> f64 {
    match v {
        SettingValue::Bool(b) => *b as i32 as f64,
        SettingValue::Num(n) => *n,
        SettingValue::Missing => f64::NAN,
        SettingValue::Str(s) => {
            let t = s.trim();
            if t.is_empty() {
                0.0
            } else {
                t.parse::<f64>().unwrap_or(f64::NAN)
            }
        }
    }
}
/// v < lo ? lo : v > hi ? hi : v (a NaN passes through, as the JS's does).
fn clamp_f(v: f64, lo: f64, hi: f64) -> f64 {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}
/// Math.trunc(Number(v)) || 0, held to lo..hi.
fn clamp_index(v: &SettingValue, lo: i32, hi: i32) -> i32 {
    let t = js_number(v).trunc();
    let t = if t.is_nan() { 0.0 } else { t };
    (clamp_f(t, lo as f64, hi as f64)) as i32
}
/// DynamicSnowMod.FiniteRoadValue.
fn finite_road_value(value: f64, fallback: f64, min: f64, max: f64) -> f64 {
    if value.is_finite() {
        clamp_f(value, min, max)
    } else {
        fallback
    }
}

/// DynamicSnowMod.ReadSettings: the mod's settings, clamped as it clamps them. `read(key)` answers a declared key
/// (General.Enabled is `Enabled`, every other key `Section.Key`).
pub fn snowfall_settings(read: &dyn Fn(&str) -> SettingValue) -> SnowSettings {
    let num = |k: &str| f32r(js_number(&read(k)));
    let yes = |k: &str| read(k) == SettingValue::Bool(true);
    let f = f32r;
    let mut s = SnowSettings { enabled: yes("Enabled"), ..SnowSettings::default() };
    s.activation_override = clamp_index(&read("General.ActivationOverride"), 0, 2);
    s.debug_snow_depth_override = clamp_f(num("Snowpack.DebugSnowDepthOverride"), 0.0, f(0.8));
    s.settlement_minimum_depth = clamp_f(num("Snowpack.SettlementMinimumDepth"), f(0.1), 1.0);
    s.settlement_maximum_depth = clamp_f(num("Snowpack.SettlementMaximumDepth"), s.settlement_minimum_depth, 1.0);
    s.wilderness_minimum_depth = clamp_f(num("Snowpack.WildernessMinimumDepth"), f(0.1), 1.0);
    s.wilderness_maximum_depth = clamp_f(num("Snowpack.WildernessMaximumDepth"), s.wilderness_minimum_depth, 1.0);
    s.snowfall_depth_step = clamp_f(num("Snowpack.SnowfallDepthStep"), f(0.01), f(0.2));
    s.snowfall_depth_hours = clamp_f(num("Snowpack.SnowfallDepthHours"), f(0.25), 24.0);
    s.melt_depth_step = clamp_f(num("Snowpack.MeltDepthStep"), f(0.01), f(0.2));
    s.melt_depth_hours = clamp_f(num("Snowpack.MeltDepthHours"), 1.0, 240.0);
    s.settlement_boundary_feather = clamp_f(num("Context.SettlementBoundaryFeather"), 0.0, 32.0);
    s.location_loader_integration = yes("Context.LocationLoaderIntegration");
    s.location_loader_maximum_depth = clamp_f(num("Context.LocationLoaderMaximumDepth"), f(0.1), 1.0);
    s.location_loader_boundary_feather = clamp_f(num("Context.LocationLoaderBoundaryFeather"), 0.0, 32.0);
    s.basic_roads_integration = yes("Basic Roads.Enabled");
    s.path_maximum_depth = finite_road_value(num("Basic Roads.PathMaximumDepth"), f(0.1), f(0.1), 1.0);
    s.path_boundary_feather = finite_road_value(num("Basic Roads.PathFeather"), 1.0, 0.0, 4.0);
    s.road_berms_enabled = yes("Basic Roads.BermsEnabled");
    s.road_berm_rise = finite_road_value(num("Basic Roads.BermRise"), f(0.05), 0.0, f(0.1));
    s.road_berm_width = finite_road_value(num("Basic Roads.BermWidth"), 2.0, 0.0, 4.0);
    s.snow_radius = clamp_f(num("Surface.SnowRadius"), 16.0, 64.0);
    s.mesh_resolution = MESH_RESOLUTIONS[clamp_index(&read("Surface.MeshResolution"), 0, 2) as usize];
    s.mask_resolution = MASK_RESOLUTIONS[clamp_index(&read("Surface.MaskResolution"), 0, 2) as usize];
    s.recenter_distance = clamp_f(num("Surface.RecenterDistance"), 2.0, 12.0);
    s.max_snow_slope = clamp_f(num("Surface.MaxSnowSlope"), 30.0, 75.0);
    s.texture_world_size = clamp_f(num("Visual.TextureWorldSize"), 1.0, 12.0);
    s.compression_darkening = clamp01(num("Visual.CompressionDarkening"));
    s.track_impression_strength = clamp01(num("Visual.ImpressionStrength"));
    s.impression_shoulder_width = clamp_f(num("Visual.ImpressionShoulderWidth"), 0.0, 1.0);
    s.player_track_width = clamp_f(num("Player.TrackWidth"), f(0.3), f(1.4));
    s.player_remaining_snow = clamp_f(num("Player.RemainingSnow"), f(0.05), f(0.8));
    s.player_stamp_spacing = clamp_f(num("Player.StampSpacing"), f(0.1), f(0.8));
    s.npc_tracks_enabled = yes("NPC Tracks.Enabled");
    s.npc_track_width = clamp_f(num("NPC Tracks.TrackWidth"), f(0.3), f(1.4));
    s.npc_remaining_snow = clamp_f(num("NPC Tracks.RemainingSnow"), f(0.05), f(0.8));
    s.npc_stamp_spacing = clamp_f(num("NPC Tracks.StampSpacing"), f(0.2), f(1.5));
    s.passive_refill_hours = clamp_f(num("Refill.PassiveRefillHours"), 0.0, 48.0);
    s.snowfall_refill_hours = clamp_f(num("Refill.SnowfallRefillHours"), f(0.1), 12.0);
    s.streamed_blanket_prototype = yes("Distance Prototype.Enabled");
    s.distant_tracks_enabled = yes("Distance Prototype.DistantTracks");
    s
}

// ---- SnowpackState ------------------------------------------------------------------------------------------------

const SECONDS_PER_HOUR: f64 = 3600.0;
/// Clamp(double), the snowpack's: a non-finite value is the minimum.
fn clamp_d(value: f64, minimum: f64, maximum: f64) -> f64 {
    if value.is_finite() {
        minimum.max(maximum.min(value))
    } else {
        minimum
    }
}

/// The snowpack's part of the mod's save record.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SnowpackRecord {
    pub snowpack_format_version: Option<f64>,
    pub settlement_depth: Option<f64>,
    pub wilderness_depth: Option<f64>,
    pub phase_progress_seconds: Option<f64>,
    pub phase_was_snowing: Option<bool>,
}

/// SnowpackState: the two depths (vanilla locations' and the wild's), the phase the weather is in and how far through
/// its interval, in double as the mod keeps it; game seconds are DaggerfallDateTime.ToSeconds().
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SnowpackState {
    pub settlement_min: f64,
    pub settlement_max: f64,
    pub wilderness_min: f64,
    pub wilderness_max: f64,
    pub snowfall_step: f64,
    pub melt_step: f64,
    pub snowfall_interval: f64,
    pub melt_interval: f64,
    pub last_observed_game_seconds: f64,
    pub has_time_anchor: bool,
    pub has_configuration: bool,
    pub has_season_observation: bool,
    pub was_winter: bool,
    pub preserve_restored_winter: bool,
    pub settlement_depth: f64,
    pub wilderness_depth: f64,
    pub phase_progress_seconds: f64,
    pub phase_was_snowing: bool,
}

impl SnowpackState {
    /// Configure(settings, resetProgress).
    pub fn configure(&mut self, s: &SnowSettings, reset_progress: bool) {
        self.settlement_min = s.settlement_minimum_depth;
        self.settlement_max = self.settlement_min.max(s.settlement_maximum_depth);
        self.wilderness_min = s.wilderness_minimum_depth;
        self.wilderness_max = self.wilderness_min.max(s.wilderness_maximum_depth);
        self.snowfall_step = s.snowfall_depth_step;
        self.melt_step = s.melt_depth_step;
        self.snowfall_interval = s.snowfall_depth_hours * SECONDS_PER_HOUR;
        self.melt_interval = s.melt_depth_hours * SECONDS_PER_HOUR;
        if !self.has_configuration {
            self.settlement_depth = self.settlement_min;
            self.wilderness_depth = self.wilderness_min;
            self.has_configuration = true;
        } else {
            self.settlement_depth = clamp_d(self.settlement_depth, self.settlement_min, self.settlement_max);
            self.wilderness_depth = clamp_d(self.wilderness_depth, self.wilderness_min, self.wilderness_max);
        }
        if reset_progress {
            self.phase_progress_seconds = 0.0;
        }
    }

    /// Restore(data): a record of SnowpackFormatVersion 1 is taken back, clamped; anything else starts the pack over.
    pub fn restore(&mut self, data: Option<&SnowpackRecord>) {
        self.settlement_depth = self.settlement_min;
        self.wilderness_depth = self.wilderness_min;
        self.phase_progress_seconds = 0.0;
        self.phase_was_snowing = false;
        self.preserve_restored_winter = false;
        if let Some(d) = data.filter(|d| d.snowpack_format_version == Some(1.0)) {
            let n = |v: Option<f64>| v.unwrap_or(f64::NAN);
            self.settlement_depth = clamp_d(n(d.settlement_depth), self.settlement_min, self.settlement_max);
            self.wilderness_depth = clamp_d(n(d.wilderness_depth), self.wilderness_min, self.wilderness_max);
            let was_snowing = d.phase_was_snowing == Some(true);
            let interval = if was_snowing { self.snowfall_interval } else { self.melt_interval };
            let p = n(d.phase_progress_seconds);
            if p.is_finite() && p >= 0.0 && p < interval {
                self.phase_progress_seconds = p;
            }
            self.phase_was_snowing = was_snowing;
            self.preserve_restored_winter = true;
        }
        self.has_season_observation = false;
        self.has_time_anchor = false;
    }

    /// Write(data). The depths go into the record as floats, as the record's fields are.
    pub fn write(&self, data: &mut SnowpackRecord) {
        data.snowpack_format_version = Some(1.0);
        data.settlement_depth = Some(f32r(self.settlement_depth));
        data.wilderness_depth = Some(f32r(self.wilderness_depth));
        data.phase_progress_seconds = Some(self.phase_progress_seconds);
        data.phase_was_snowing = Some(self.phase_was_snowing);
    }

    /// ResetClock(now).
    pub fn reset_clock(&mut self, now: f64) {
        self.last_observed_game_seconds = now;
        self.has_time_anchor = now != 0.0;
    }

    /// Advance(now, winter, desert, snowing): true when a depth changed.
    pub fn advance(&mut self, now: f64, winter: bool, desert: bool, snowing: bool) -> bool {
        let mut changed = false;
        if !self.has_season_observation {
            self.has_season_observation = true;
            self.was_winter = winter;
            if !winter || !self.preserve_restored_winter {
                changed = self.reset_depths() || changed;
            }
            self.preserve_restored_winter = false;
        } else if winter != self.was_winter {
            self.was_winter = winter;
            changed = self.reset_depths() || changed;
            self.reset_clock(now);
            self.phase_was_snowing = snowing;
            return changed;
        }
        if !self.has_time_anchor || now <= self.last_observed_game_seconds {
            self.reset_clock(now);
            self.phase_turn(snowing);
            return changed;
        }
        let elapsed = now - self.last_observed_game_seconds;
        self.last_observed_game_seconds = now;
        if !winter || desert {
            self.phase_turn(snowing);
            return changed;
        }
        changed = self.apply_elapsed(elapsed) || changed;
        self.phase_turn(snowing);
        changed
    }

    fn phase_turn(&mut self, snowing: bool) {
        if snowing != self.phase_was_snowing {
            self.phase_was_snowing = snowing;
            self.phase_progress_seconds = 0.0;
        }
    }

    /// At the end the phase is driving toward: the maximums in a snowfall, the minimums out of one.
    fn at_limit(&self) -> bool {
        if self.phase_was_snowing {
            self.settlement_depth >= self.settlement_max && self.wilderness_depth >= self.wilderness_max
        } else {
            self.settlement_depth <= self.settlement_min && self.wilderness_depth <= self.wilderness_min
        }
    }

    /// ApplyElapsed(elapsed): whole intervals step both depths, the remainder carried; at the limit the phase's
    /// progress is dropped.
    fn apply_elapsed(&mut self, elapsed: f64) -> bool {
        if self.at_limit() {
            self.phase_progress_seconds = 0.0;
            return false;
        }
        let interval = if self.phase_was_snowing { self.snowfall_interval } else { self.melt_interval };
        self.phase_progress_seconds += elapsed;
        let steps = (self.phase_progress_seconds / interval).floor();
        if steps < 1.0 {
            return false;
        }
        self.phase_progress_seconds -= steps * interval;
        let delta = (if self.phase_was_snowing { self.snowfall_step } else { -self.melt_step }) * steps;
        let (settlement, wilderness) = (self.settlement_depth, self.wilderness_depth);
        self.settlement_depth = clamp_d(self.settlement_depth + delta, self.settlement_min, self.settlement_max);
        self.wilderness_depth = clamp_d(self.wilderness_depth + delta, self.wilderness_min, self.wilderness_max);
        if self.at_limit() {
            self.phase_progress_seconds = 0.0;
        }
        settlement != self.settlement_depth || wilderness != self.wilderness_depth
    }

    /// ResetDepths(): both to their minimums, the progress dropped; true when either moved.
    fn reset_depths(&mut self) -> bool {
        let moved = self.settlement_depth != self.settlement_min || self.wilderness_depth != self.wilderness_min;
        self.settlement_depth = self.settlement_min;
        self.wilderness_depth = self.wilderness_min;
        self.phase_progress_seconds = 0.0;
        moved
    }
}

// ---- SnowDepthRules -----------------------------------------------------------------------------------------------

/// SnowDepthRules.Excluded: a context that stands no snow.
pub const SNOW_EXCLUDED: [f64; 4] = [-1.0, 0.0, 0.0, 0.0];

/// SnowDepthRules.Resolve(context, wilderness, settlement, locationCap, settings), in float: the context's x the
/// settlement weight, y the authored locations' cap weight, z the path's, w the berm's (each byte / 255).
pub fn resolve_snow_depth(
    ctx: &[f64; 4],
    wilderness: f64,
    settlement: f64,
    location_cap: f64,
    s: &SnowSettings,
) -> f64 {
    if ctx[0] < 0.0 {
        return 0.0;
    }
    let mut depth = lerp_f(wilderness, settlement, ctx[0]);
    let ceiling = lerp_f(s.wilderness_maximum_depth, s.settlement_maximum_depth, ctx[0]);
    let rise = if s.road_berms_enabled && s.basic_roads_integration { s.road_berm_rise } else { 0.0 };
    depth = f32r(depth + 0f64.max(f32r(ceiling - depth)).min(f32r(rise * ctx[3])));
    let capped = lerp_f(depth, depth.min(location_cap), ctx[1]);
    let path = lerp_f(depth, depth.min(s.path_maximum_depth), ctx[2]);
    depth.min(capped.min(path))
}

/// A Color32 context as the shader and Resolve read it: each byte / 255 in float.
pub fn context_of(r: u8, g: u8, b: u8, a: u8) -> [f64; 4] {
    [f32r(r as f64 / 255.0), f32r(g as f64 / 255.0), f32r(b as f64 / 255.0), f32r(a as f64 / 255.0)]
}

// ---- SnowCoverageData ---------------------------------------------------------------------------------------------

pub const SNOW_MASK_ARCHIVES: [i32; 3] = [103, 303, 403];
const MASK_RECORDS: usize = 56;
const MASK_TILE: usize = 64;
const MASK_PIXELS: usize = 4096;
/// The byte count of one archive's masks (DynamicSnowMod.SurfaceMaskByteCount).
pub const SNOW_MASK_BYTES: usize = MASK_RECORDS * MASK_PIXELS;
const ROAD_RECORDS: [i32; 3] = [46, 47, 55];
const SQRT2_F: f32 = std::f32::consts::SQRT_2;

/// A tile's turn applied to its (u, v), as TrySample and RoadDistance read a mask (the TileMap byte's two low bits).
/// Basic Roads' PathUV turns a track tile the same way.
fn turn_x(tile: u8, u: f64, v: f64) -> f64 {
    match tile & 3 {
        1 => v,
        2 => f32r(1.0 - u),
        3 => f32r(1.0 - v),
        _ => u,
    }
}
fn turn_y(tile: u8, u: f64, v: f64) -> f64 {
    match tile & 3 {
        1 => f32r(1.0 - u),
        2 => f32r(1.0 - v),
        3 => u,
        _ => v,
    }
}

struct ArchiveMasks {
    archive: i32,
    pixels: Vec<u8>,
    full: Vec<bool>,
    roads: Vec<(i32, Vec<f32>)>,
    by_tile: [u8; 256],
}

/// SnowCoverageData: the three winter archives' surface masks, which records are snow from edge to edge, and the main
/// roads' (records 46, 47 and 55) distance fields in tile pixels.
pub struct SnowCoverage {
    archives: Vec<ArchiveMasks>,
}

impl SnowCoverage {
    /// `masks`: the three archives' bytes, in SNOW_MASK_ARCHIVES' order.
    pub fn new(masks: &[Vec<u8>]) -> Result<Self, &'static str> {
        if masks.len() != SNOW_MASK_ARCHIVES.len() {
            return Err("Three winter surface-mask arrays are required.");
        }
        let mut archives = Vec::new();
        for (i, &archive) in SNOW_MASK_ARCHIVES.iter().enumerate() {
            let pixels = &masks[i];
            if pixels.len() != SNOW_MASK_BYTES {
                return Err("A winter surface-mask asset has an invalid size.");
            }
            let full: Vec<bool> = (0..MASK_RECORDS)
                .map(|j| pixels[j * MASK_PIXELS..(j + 1) * MASK_PIXELS].iter().all(|&p| p == 255))
                .collect();
            let roads = ROAD_RECORDS.iter().map(|&r| (r, road_distance_field(pixels, r as usize))).collect();
            let mut by_tile = [0u8; 256];
            for (b, slot) in by_tile.iter_mut().enumerate() {
                let record = b >> 2;
                *slot = (record < MASK_RECORDS && full[record]) as u8;
            }
            archives.push(ArchiveMasks { archive, pixels: pixels.clone(), full, roads, by_tile });
        }
        Ok(SnowCoverage { archives })
    }

    fn archive(&self, archive: i32) -> Option<&ArchiveMasks> {
        self.archives.iter().find(|a| a.archive == archive)
    }

    /// RoadDistance(archive, tile, u, v): tile widths from the road's bare edge, infinity off a road record.
    pub fn road_distance(&self, archive: i32, tile: u8, u: f64, v: f64) -> f64 {
        let Some(field) =
            self.archive(archive).and_then(|a| a.roads.iter().find(|(r, _)| *r == (tile >> 2) as i32)).map(|(_, f)| f)
        else {
            return f64::INFINITY;
        };
        let x = turn_x(tile, u, v);
        let y = f32r(1.0 - turn_y(tile, u, v));
        let (cx, cy) = (clamp01(x), clamp01(y));
        let (px, py) = (f32r(cx * 63.0), f32r(cy * 63.0));
        let (x0, y0) = (px.floor() as usize, py.floor() as usize);
        let (x1, y1) = ((x0 + 1).min(63), (y0 + 1).min(63));
        let (fx, fy) = (f32r(px - x0 as f64), f32r(py - y0 as f64));
        let at = |x: usize, y: usize| field[y * 64 + x] as f64;
        let along = lerp_f(lerp_f(at(x0, y0), at(x1, y0), fx), lerp_f(at(x0, y1), at(x1, y1), fx), fy);
        let (ox, oy) = (f32r(x - cx), f32r(y - cy));
        f32r(f32r(along / 63.0) + f32r(f32r(f32r(ox * ox) + f32r(oy * oy)).sqrt()))
    }

    /// TrySample(archive, tileData, u, v, out coverage): the coverage 0..1, or None when the archive or record is none
    /// of the masks'.
    pub fn sample(&self, archive: i32, tile: u8, u: f64, v: f64) -> Option<f64> {
        let record = (tile >> 2) as usize;
        let a = self.archive(archive)?;
        if record >= MASK_RECORDS {
            return None;
        }
        let px = f32r(clamp01(turn_x(tile, u, v)) * 63.0);
        let py = f32r(f32r(1.0 - clamp01(turn_y(tile, u, v))) * 63.0);
        let (x0, y0) = (px.floor() as usize, py.floor() as usize);
        let (x1, y1) = ((x0 + 1).min(63), (y0 + 1).min(63));
        let (fx, fy) = (f32r(px - x0 as f64), f32r(py - y0 as f64));
        let o = record * MASK_PIXELS;
        let p = |x: usize, y: usize| a.pixels[o + y * MASK_TILE + x] as f64;
        let top = lerp_f(p(x0, y0), p(x1, y0), fx);
        let bottom = lerp_f(p(x0, y1), p(x1, y1), fx);
        Some(f32r(lerp_f(top, bottom, fy) / 255.0))
    }

    /// IsFullySnowCovered(archive, tileData).
    pub fn is_fully_snow_covered(&self, archive: i32, tile: u8) -> bool {
        let record = (tile >> 2) as usize;
        self.archive(archive).is_some_and(|a| record < MASK_RECORDS && a.full[record])
    }

    /// IsFullySnowCovered for every TileMap byte of one archive at once: 1 where the byte's record is snow edge to
    /// edge, None for none of the masks' archives.
    pub fn full_by_tile(&self, archive: i32) -> Option<&[u8; 256]> {
        self.archive(archive).map(|a| &a.by_tile)
    }
}

/// A road record's distance field: 0 on a bare pixel, else the chamfer distance (1 and 1.4142135) to one, two passes,
/// forward and back, in float.
fn road_distance_field(pixels: &[u8], record: usize) -> Vec<f32> {
    let mut d: Vec<f32> =
        (0..MASK_PIXELS).map(|m| if pixels[record * MASK_PIXELS + m] == 0 { 0.0 } else { 10000.0 }).collect();
    for pass in 0..2 {
        for r in 0..64i32 {
            for c in 0..64i32 {
                let x = if pass == 0 { c } else { 63 - c };
                let y = if pass == 0 { r } else { 63 - r };
                let step = if pass != 0 { 1 } else { -1 };
                let i = (y * 64 + x) as usize;
                let (nx, ny) = (x + step, y + step);
                if (0..64).contains(&nx) {
                    d[i] = d[i].min(d[(y * 64 + nx) as usize] + 1.0);
                }
                if (0..64).contains(&ny) {
                    d[i] = d[i].min(d[(ny * 64 + x) as usize] + 1.0);
                    if x > 0 {
                        d[i] = d[i].min(d[(ny * 64 + x - 1) as usize] + SQRT2_F);
                    }
                    if x < 63 {
                        d[i] = d[i].min(d[(ny * 64 + x + 1) as usize] + SQRT2_F);
                    }
                }
            }
        }
    }
    d
}

/// The climate's settings as SnowCoverageData.GetWinterArchive reads them.
#[derive(Clone, Copy, Debug)]
pub struct ClimateGround {
    pub climate_type: i32,
    pub ground_archive: i32,
}

/// SnowCoverageData.GetWinterArchive: the climate's ground archive, plus one (its winter set) off the desert.
pub fn winter_archive_of(cs: Option<ClimateGround>) -> i32 {
    match cs {
        None => 0,
        Some(c) if c.climate_type == 0 => c.ground_archive,
        Some(c) => c.ground_archive + 1,
    }
}

// ---- the static snow a place takes --------------------------------------------------------------------------------

/// EncodeStaticSnow(depthMultiplier, coverage): the multiplier over two in r and b, the coverage in g.
pub fn encode_static_snow(depth_multiplier: f64, coverage: f64, out: &mut [u8]) {
    let b = round_byte(f32r(clamp01(f32r(depth_multiplier / 2.0)) * 255.0));
    out[0] = b;
    out[1] = round_byte(f32r(clamp01(coverage) * 255.0));
    out[2] = b;
    out[3] = 255;
}

/// TrySampleStaticSnow's depth multiplier: coverage squared, tapered over the last ten degrees below the slope limit.
pub fn static_snow_multiplier(coverage: f64, steepness: f64, max_snow_slope: f64) -> f64 {
    if coverage.is_nan() || coverage <= 0.0 {
        return 0.0;
    }
    let edge = 0f64.max(f32r(max_snow_slope - 10.0));
    f32r(f32r(coverage * coverage) * f32r(1.0 - smooth_step_f(edge, max_snow_slope, steepness)))
}

/// SnapToGrid(position, spacing, origin), in float (Mathf.Round: banker's).
pub fn snap_to_grid(x: f64, z: f64, spacing: f64, ox: f64, oz: f64) -> [f64; 2] {
    [
        f32r(ox + f32r(round_to_int(f32r(f32r(x - ox) / spacing)) * spacing)),
        f32r(oz + f32r(round_to_int(f32r(f32r(z - oz) / spacing)) * spacing)),
    ]
}

// ---- the track masks ----------------------------------------------------------------------------------------------

/// A mask of `res` x `res` RGBA bytes, every pixel full snow (FillFullSnow).
pub fn full_snow_mask(res: usize) -> Vec<u8> {
    vec![255; res * res * 4]
}

/// The segment rasterizer the three masks share (DynamicSnowController.RasterizeSegment, MidDetailSnowRing.
/// RasterizeHistory, FarTrackMask.StampSegment): a capsule of the track's width from `start` to `end` (scene metres)
/// pressed into the mask's red channel, its floor `remaining` x 255 at the centre and rising to full by a SmoothStep
/// from a quarter of the half-width out; a pixel only ever goes down. The mask's pixel (0, 0) is at `origin`, `scale`
/// pixels a metre, the half-width at least `min_radius` pixels. `on_pixel(x, z)` hears each pixel changed; answers
/// the count.
#[allow(clippy::too_many_arguments)]
pub fn rasterize_track(
    pixels: &mut [u8],
    res: usize,
    origin_x: f64,
    origin_z: f64,
    scale: f64,
    min_radius: f64,
    (sx, sz): (f64, f64),
    (ex, ez): (f64, f64),
    width: f64,
    remaining: f64,
    mut on_pixel: Option<&mut dyn FnMut(usize, usize)>,
) -> u32 {
    let ax = f32r(f32r(sx - origin_x) * scale);
    let az = f32r(f32r(sz - origin_z) * scale);
    let bx = f32r(f32r(ex - origin_x) * scale);
    let bz = f32r(f32r(ez - origin_z) * scale);
    let radius = min_radius.max(f32r(f32r(width * 0.5) * scale));
    let last = res as f64 - 1.0;
    let x0 = f32r(ax.min(bx) - radius).floor().clamp(0.0, last) as usize;
    let x1 = f32r(ax.max(bx) + radius).ceil().clamp(0.0, last) as usize;
    let z0 = f32r(az.min(bz) - radius).floor().clamp(0.0, last) as usize;
    let z1 = f32r(az.max(bz) + radius).ceil().clamp(0.0, last) as usize;
    let (dx, dz) = (f32r(bx - ax), f32r(bz - az));
    let sqr = f32r(f32r(dx * dx) + f32r(dz * dz));
    let floor = round_to_int(f32r(clamp01(remaining) * 255.0));
    let mut changed = 0;
    for i in z0..=z1 {
        for j in x0..=x1 {
            let (jf, if_) = (j as f64, i as f64);
            let t = if sqr > f32r(0.0001) {
                clamp01(f32r(f32r(f32r(f32r(jf - ax) * dx) + f32r(f32r(if_ - az) * dz)) / sqr))
            } else {
                0.0
            };
            let dist = distance_f(jf, if_, f32r(ax + f32r(dx * t)), f32r(az + f32r(dz * t)));
            if dist > radius {
                continue;
            }
            let v = round_to_int(lerp_f(floor, 255.0, smooth_step_f(0.25, 1.0, f32r(dist / radius))));
            let k = (i * res + j) * 4;
            if v < pixels[k] as f64 {
                pixels[k] = v as u8;
                if let Some(f) = on_pixel.as_mut() {
                    f(j, i);
                }
                changed += 1;
            }
        }
    }
    changed
}

/// The scroll the masks make when their centre moves (ScrollDynamicMask, ScrollHistory, ScrollPixels): the pixels move
/// by (-dx, -dz) into `scratch`, the uncovered edge full snow. False when the move is a whole mask or more (the caller
/// fills it); true when `scratch` now holds the new pixels (the old array is the next scratch).
pub fn scroll_mask(pixels: &[u8], scratch: &mut [u8], res: usize, dx: i64, dz: i64) -> bool {
    let r = res as i64;
    if dx.abs() >= r || dz.abs() >= r {
        return false;
    }
    let lead = if dx < 0 { -dx } else { 0 } as usize;
    let span = (r - dx.abs()) as usize;
    for i in 0..res {
        let src = i as i64 + dz;
        let row = i * res;
        if src < 0 || src >= r {
            scratch[row * 4..(row + res) * 4].fill(255);
            continue;
        }
        scratch[row * 4..(row + lead) * 4].fill(255);
        let from = ((src * r + lead as i64 + dx) * 4) as usize;
        scratch[(row + lead) * 4..(row + lead + span) * 4].copy_from_slice(&pixels[from..from + span * 4]);
        scratch[(row + lead + span) * 4..(row + res) * 4].fill(255);
    }
    true
}

/// ContainsDeformation: any pixel's red below full.
pub fn contains_deformation(pixels: &[u8]) -> bool {
    pixels.iter().step_by(4).any(|&r| r < 255)
}

// ---- SnowContactRamp ----------------------------------------------------------------------------------------------

/// SnowContactRamp.Apply(pixels, width, height, radius): where full snow (g at or over 250) meets bare ground the
/// snow's static depth ramps up over `radius` pixels: a two-pass chamfer distance from every pixel that is not full
/// snow, the depth (b into r) scaled by it, the distance's share in alpha.
pub fn snow_contact_ramp(pixels: &mut [u8], width: usize, height: usize, radius: f64) {
    if width < 2 || height < 2 || pixels.len() != width * height * 4 || radius < 1.0 {
        return;
    }
    let n = width * height;
    let mut d = vec![0u16; n];
    for (i, di) in d.iter_mut().enumerate() {
        let k = i * 4;
        pixels[k] = pixels[k + 2];
        *di = if pixels[k + 1] > 1 { 255 } else { 0 };
    }
    for j in 0..height {
        for x in 0..width {
            let i = j * width + x;
            let mut a = d[i];
            if a == 0 {
                continue;
            }
            if x > 0 {
                a = a.min(d[i - 1] + 1);
            }
            if j > 0 {
                a = a.min(d[i - width] + 1);
                if x > 0 {
                    a = a.min(d[i - width - 1] + 1);
                }
                if x + 1 < width {
                    a = a.min(d[i - width + 1] + 1);
                }
            }
            d[i] = a.min(255);
        }
    }
    for j in (0..height).rev() {
        for x in (0..width).rev() {
            let i = j * width + x;
            let mut a = d[i];
            if a == 0 {
                continue;
            }
            if x + 1 < width {
                a = a.min(d[i + 1] + 1);
            }
            if j + 1 < height {
                a = a.min(d[i + width] + 1);
                if x > 0 {
                    a = a.min(d[i + width - 1] + 1);
                }
                if x + 1 < width {
                    a = a.min(d[i + width + 1] + 1);
                }
            }
            d[i] = a.min(255);
        }
    }
    for (i, &di) in d.iter().enumerate() {
        let k = i * 4;
        let a = di as f64;
        if pixels[k + 1] >= 250 && a <= radius {
            let t = if radius == 1.0 { 0.0 } else { clamp01(f32r(f32r(a - 1.0) / f32r(radius - 1.0))) };
            pixels[k] = round_byte(f32r(pixels[k + 2] as f64 * t));
            pixels[k + 3] = round_byte(f32r(255.0 * t));
        } else {
            // bare ground: its distance, nought
            pixels[k + 3] = if pixels[k + 1] > 1 { 255 } else { 0 };
        }
    }
}

// ---- PersistentTrackField -----------------------------------------------------------------------------------------

pub const TRACK_CELL_SIZE: f64 = 0.5;
pub const TRACK_MAX_CELLS: usize = 65536;
const BUCKET: i64 = 64;
const MAX_PACKED_CHARACTERS: usize = 2_097_152;
const KEY_BIAS: i64 = 1 << 25;
const KEY_SPAN: i64 = 1 << 26;
/// MakeKey(x, z): one number for a cell (C#'s long (x << 32) | (uint)z, as the JS keeps it in a safe integer).
fn make_key(x: i64, z: i64) -> i64 {
    (x + KEY_BIAS) * KEY_SPAN + (z + KEY_BIAS)
}
fn key_x(k: i64) -> i64 {
    k.div_euclid(KEY_SPAN) - KEY_BIAS
}
fn key_z(k: i64) -> i64 {
    k.rem_euclid(KEY_SPAN) - KEY_BIAS
}
fn floor_divide(v: i64, d: i64) -> i64 {
    v.div_euclid(d)
}

/// C#'s Dictionary and HashSet as they ENUMERATE: entries live in slots in the order they were added, a removal frees
/// its slot and the next add takes the slot freed last. The track field's save writes its cells in this order, and a
/// mask's stamp walks a bucket's cells in it.
#[derive(Clone, Debug)]
pub struct SlotMap<K, V> {
    index: HashMap<K, usize>,
    keys: Vec<Option<K>>,
    vals: Vec<Option<V>>,
    free: Vec<usize>,
}

impl<K: Copy + Eq + Hash, V> Default for SlotMap<K, V> {
    fn default() -> Self {
        SlotMap { index: HashMap::new(), keys: Vec::new(), vals: Vec::new(), free: Vec::new() }
    }
}

impl<K: Copy + Eq + Hash, V> SlotMap<K, V> {
    pub fn len(&self) -> usize {
        self.index.len()
    }
    pub fn is_empty(&self) -> bool {
        self.index.is_empty()
    }
    pub fn get(&self, key: &K) -> Option<&V> {
        self.index.get(key).and_then(|&i| self.vals[i].as_ref())
    }
    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let i = *self.index.get(key)?;
        self.vals[i].as_mut()
    }
    pub fn set(&mut self, key: K, value: V) {
        let i = match self.index.get(&key) {
            Some(&i) => i,
            None => {
                let i = self.free.pop().unwrap_or(self.keys.len());
                if i == self.keys.len() {
                    self.keys.push(None);
                    self.vals.push(None);
                }
                self.index.insert(key, i);
                self.keys[i] = Some(key);
                i
            }
        };
        self.vals[i] = Some(value);
    }
    pub fn delete(&mut self, key: &K) -> bool {
        let Some(i) = self.index.remove(key) else { return false };
        self.keys[i] = None;
        self.vals[i] = None;
        self.free.push(i);
        true
    }
    pub fn clear(&mut self) {
        *self = SlotMap { index: HashMap::new(), keys: Vec::new(), vals: Vec::new(), free: Vec::new() };
    }
    /// The live entries in the enumeration's order.
    pub fn iter(&self) -> impl Iterator<Item = (K, &V)> {
        self.keys.iter().zip(&self.vals).filter_map(|(k, v)| Some(((*k)?, v.as_ref()?)))
    }
    /// The slot count (live and free), the walk's bound.
    fn slots(&self) -> usize {
        self.keys.len()
    }
}

#[derive(Clone, Copy, Debug)]
struct TrackCell {
    remaining: u8,
    sequence: u64,
}

/// The track field's part of the mod's save record.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrackRecord {
    pub format_version: Option<f64>,
    pub cell_count: Option<f64>,
    pub packed_cells: Option<String>,
}

/// PersistentTrackField: the tracks in 0.5 m cells of the land (global metres), each the least snow left in it, at
/// most 65,536 (the oldest written go first), in buckets of 64 x 64 cells; kept in the save.
#[derive(Clone, Debug, Default)]
pub struct PersistentTrackField {
    cells: SlotMap<i64, TrackCell>,
    buckets: HashMap<i64, SlotMap<i64, ()>>,
    order: Vec<(i64, u64)>,
    order_head: usize,
    next_sequence: u64,
    pub last_save_raw_bytes: usize,
    pub last_save_compressed_bytes: usize,
    pub last_save_base64_characters: usize,
    pub evicted_cells: u64,
    /// Moves on every change to what the record packs, and never back.
    pub revision: u64,
    packed: Option<(u64, String, usize)>,
    /// How many times a record was packed.
    pub packs: u64,
}

impl PersistentTrackField {
    pub fn count(&self) -> usize {
        self.cells.len()
    }
    pub fn has_deformation(&self) -> bool {
        !self.cells.is_empty()
    }
    fn order_count(&self) -> usize {
        self.order.len() - self.order_head
    }

    /// The cells in the Dictionary's order: (x, z, snow left 0..255).
    pub fn cells(&self) -> Vec<(i64, i64, u8)> {
        self.cells.iter().map(|(k, c)| (key_x(k), key_z(k), c.remaining)).collect()
    }

    /// StampSegment(start, end, width, remainingSnow): the capsule pressed into the cells, in double.
    pub fn stamp_segment(&mut self, world: &dyn ToGlobal, s: (f64, f64), e: (f64, f64), width: f64, remaining: f64) {
        if width <= 0.0 || remaining >= 1.0 {
            return;
        }
        let [mut x1, mut z1] = world.to_global(s.0, s.1);
        let [mut x2, mut z2] = world.to_global(e.0, e.1);
        x1 /= TRACK_CELL_SIZE;
        z1 /= TRACK_CELL_SIZE;
        x2 /= TRACK_CELL_SIZE;
        z2 /= TRACK_CELL_SIZE;
        let radius = 0.75f64.max((width * 0.5) / 0.5);
        let min_x = (x1.min(x2) - radius).floor() as i64;
        let max_x = (x1.max(x2) + radius).ceil() as i64;
        let min_z = (z1.min(z2) - radius).floor() as i64;
        let max_z = (z1.max(z2) + radius).ceil() as i64;
        let (dx, dz) = (x2 - x1, z2 - z1);
        let sqr = dx * dx + dz * dz;
        let floor = round_to_int(f32r(clamp01(remaining) * 255.0));
        for i in min_z..=max_z {
            for j in min_x..=max_x {
                let (cx, cz) = (j as f64 + 0.5, i as f64 + 0.5);
                let t = if sqr > 0.0001 { 0f64.max(1f64.min(((cx - x1) * dx + (cz - z1) * dz) / sqr)) } else { 0.0 };
                let (ox, oz) = (cx - (x1 + dx * t), cz - (z1 + dz * t));
                let dist = (ox * ox + oz * oz).sqrt();
                if dist > radius {
                    continue;
                }
                let k = smooth_step_f(0.25, 1.0, f32r(dist / radius));
                self.set_cell_minimum(j, i, round_to_int(lerp_f(floor, 255.0, k)) as u8);
            }
        }
    }

    /// ApplyToMask(pixels, resolution, sceneCenter, diameter, preserved...): every cell in the mask's square stamped
    /// as a disc into its red (StampMaskPoint), except inside the preserved pixel rectangle `p` (min x, max x, min z,
    /// max z: the part a scroll kept; [0, -1, 0, -1] for none).
    pub fn apply_to_mask(
        &self,
        world: &dyn ToGlobal,
        pixels: &mut [u8],
        res: usize,
        center: (f64, f64),
        diameter: f64,
        p: [i64; 4],
    ) -> u32 {
        if pixels.len() != res * res * 4 || res < 2 || diameter <= 0.0 || self.cells.is_empty() {
            return 0;
        }
        let [wx, wz] = world.to_global(center.0, center.1);
        let half = diameter * 0.5;
        let min_x = ((wx - half) / 0.5).floor() as i64 - 1;
        let max_x = ((wx + half) / 0.5).ceil() as i64 + 1;
        let min_z = ((wz - half) / 0.5).floor() as i64 - 1;
        let max_z = ((wz + half) / 0.5).ceil() as i64 + 1;
        let (bx0, bx1) = (floor_divide(min_x, BUCKET), floor_divide(max_x, BUCKET));
        let (bz0, bz1) = (floor_divide(min_z, BUCKET), floor_divide(max_z, BUCKET));
        let scale = f32r(f32r(res as f64 - 1.0) / diameter);
        let radius = 0.75f64.max(f32r(0.3 * scale));
        let mut changed = 0;
        for bz in bz0..=bz1 {
            for bx in bx0..=bx1 {
                let Some(bucket) = self.buckets.get(&make_key(bx, bz)) else { continue };
                // a bucket whose every disc lies in the preserved rectangle writes nothing
                if discs_within(bx * BUCKET, wx, half, scale, radius, res, p[0], p[1])
                    && discs_within(bz * BUCKET, wz, half, scale, radius, res, p[2], p[3])
                {
                    continue;
                }
                for q in 0..bucket.slots() {
                    let Some(key) = bucket.keys[q] else { continue };
                    let Some(cell) = self.cells.get(&key) else { continue };
                    let (x, z) = (key_x(key), key_z(key));
                    if x < min_x || x > max_x || z < min_z || z > max_z {
                        continue;
                    }
                    let (gx, gz) = ((x as f64 + 0.5) * 0.5, (z as f64 + 0.5) * 0.5);
                    let px = f32r((gx - (wx - half)) * scale);
                    let pz = f32r((gz - (wz - half)) * scale);
                    changed += stamp_mask_point(pixels, res, px, pz, radius, cell.remaining, p);
                }
            }
        }
        changed
    }

    /// Refill(byteStep): every cell rises by the step; a cell that reaches full is gone.
    pub fn refill(&mut self, byte_step: u32) {
        if byte_step == 0 || self.cells.is_empty() {
            return;
        }
        self.revision += 1;
        for q in 0..self.cells.slots() {
            let Some(key) = self.cells.keys[q] else { continue };
            let v = 255.min(self.cells.vals[q].unwrap().remaining as u32 + byte_step);
            if v >= 255 {
                self.remove_cell(key);
                continue;
            }
            self.cells.vals[q].as_mut().unwrap().remaining = v as u8;
        }
        self.compact(0);
    }

    /// Clear().
    pub fn clear(&mut self) {
        let (revision, packs) = (self.revision, self.packs);
        *self = PersistentTrackField { revision, packs, ..Default::default() };
    }

    /// WriteSaveData(data): nine bytes a cell (x and z little-endian, the snow left), deflated, base64, into the
    /// record. A field unchanged since the last record writes that record's text again rather than packing it again.
    ///
    /// The deflate is miniz's, not the JS's own writer: the two pack the same cells to different bytes, and any
    /// inflater reads either (the JS's writer already differs from .NET's DeflateStream the same way).
    pub fn write_save_data(&mut self, data: &mut TrackRecord) {
        data.format_version = Some(1.0);
        data.cell_count = Some(self.cells.len() as f64);
        self.last_save_raw_bytes = self.cells.len() * 9;
        if self.cells.is_empty() {
            data.packed_cells = Some(String::new());
            self.last_save_compressed_bytes = 0;
            self.last_save_base64_characters = 0;
            return;
        }
        if self.packed.as_ref().map(|p| p.0) != Some(self.revision) {
            let raw = self.raw_cells();
            let packed = miniz_oxide::deflate::compress_to_vec(&raw, 6);
            self.packed = Some((self.revision, bytes_to_base64(&packed), packed.len()));
            self.packs += 1;
        }
        let (_, text, compressed) = self.packed.as_ref().unwrap();
        self.last_save_compressed_bytes = *compressed;
        self.last_save_base64_characters = text.len();
        data.packed_cells = Some(text.clone());
    }

    /// The record's bytes before the deflate: x and z as little-endian int32, then the snow left, a cell.
    pub fn raw_cells(&self) -> Vec<u8> {
        let mut raw = Vec::with_capacity(self.cells.len() * 9);
        for (key, cell) in self.cells.iter() {
            raw.extend_from_slice(&(key_x(key) as i32).to_le_bytes());
            raw.extend_from_slice(&(key_z(key) as i32).to_le_bytes());
            raw.push(cell.remaining);
        }
        raw
    }

    /// RestoreSaveData(data): true when the record was taken (or held nothing); a malformed one leaves the field empty.
    pub fn restore_save_data(&mut self, data: Option<&TrackRecord>) -> bool {
        self.clear();
        let Some(d) = data else { return true };
        let count = d.cell_count.unwrap_or(0.0);
        let text = d.packed_cells.as_deref().unwrap_or("");
        if count == 0.0 || count.is_nan() || text.is_empty() {
            return true;
        }
        if d.format_version != Some(1.0)
            || count.fract() != 0.0
            || count < 0.0
            || count > TRACK_MAX_CELLS as f64
            || text.chars().count() > MAX_PACKED_CHARACTERS
        {
            return false;
        }
        let ok = text.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/' || b == b'=');
        let raw = if ok { miniz_oxide::inflate::decompress_to_vec(&base64_to_bytes(text)).ok() } else { None };
        match raw {
            Some(raw) if raw.len() == count as usize * 9 => {
                for c in raw.chunks_exact(9) {
                    if c[8] < 255 {
                        let x = i32::from_le_bytes([c[0], c[1], c[2], c[3]]) as i64;
                        let z = i32::from_le_bytes([c[4], c[5], c[6], c[7]]) as i64;
                        self.set_cell_minimum(x, z, c[8]);
                    }
                }
                true
            }
            _ => {
                self.clear();
                false
            }
        }
    }

    /// SetCellMinimum(x, z, remaining): a cell keeps the least snow it was left; a new or deeper one is the newest
    /// written; past the limit the oldest go.
    fn set_cell_minimum(&mut self, x: i64, z: i64, remaining: u8) {
        if remaining == 255 {
            return;
        }
        let key = make_key(x, z);
        if let Some(cell) = self.cells.get(&key).copied() {
            if remaining < cell.remaining {
                self.compact(1);
                self.revision += 1;
                self.next_sequence += 1;
                let seq = self.next_sequence;
                let c = self.cells.get_mut(&key).unwrap();
                c.remaining = remaining;
                c.sequence = seq;
                self.order.push((key, seq));
                self.compact(0);
            }
            return;
        }
        self.compact(1);
        self.next_sequence += 1;
        let seq = self.next_sequence;
        self.cells.set(key, TrackCell { remaining, sequence: seq });
        self.revision += 1;
        self.order.push((key, seq));
        let bucket_key = make_key(floor_divide(x, BUCKET), floor_divide(z, BUCKET));
        self.buckets.entry(bucket_key).or_default().set(key, ());
        while self.cells.len() > TRACK_MAX_CELLS && self.order_count() > 0 {
            let (k, s) = self.order[self.order_head];
            self.order_head += 1;
            if self.cells.get(&k).is_some_and(|c| c.sequence == s) {
                self.remove_cell(k);
                self.evicted_cells += 1;
            }
        }
        self.compact(0);
    }

    /// CompactInsertionOrder(pendingAppend): the queue keeps only live references once it is over twice the cells.
    fn compact(&mut self, pending_append: usize) {
        if self.cells.is_empty() {
            if self.order_count() != 0 {
                self.order.clear();
                self.order_head = 0;
            }
            return;
        }
        if self.order_count() + pending_append <= 1024usize.max(2 * self.cells.len()) {
            return;
        }
        let live: Vec<(i64, u64)> = self.order[self.order_head..]
            .iter()
            .copied()
            .filter(|(k, s)| self.cells.get(k).is_some_and(|c| c.sequence == *s))
            .collect();
        self.order = live;
        self.order_head = 0;
    }

    /// RemoveCell(key).
    fn remove_cell(&mut self, key: i64) {
        self.cells.delete(&key);
        let bucket_key = make_key(floor_divide(key_x(key), BUCKET), floor_divide(key_z(key), BUCKET));
        if let Some(bucket) = self.buckets.get_mut(&bucket_key) {
            bucket.delete(&key);
            if bucket.is_empty() {
                self.buckets.remove(&bucket_key);
            }
        }
    }
}

/// Whether the discs of a bucket's 64 cells from `first` on one axis all lie within the preserved pixels [lo, hi]:
/// StampMaskPoint's own reach of the first cell and of the last.
#[allow(clippy::too_many_arguments)]
fn discs_within(first: i64, w: f64, half: f64, scale: f64, radius: f64, res: usize, lo: i64, hi: i64) -> bool {
    let a = f32r(((first as f64 + 0.5) * 0.5 - (w - half)) * scale);
    let b = f32r((((first + BUCKET - 1) as f64 + 0.5) * 0.5 - (w - half)) * scale);
    let last = res as f64 - 1.0;
    f32r(a - radius).floor().clamp(0.0, last) as i64 >= lo && f32r(b + radius).ceil().clamp(0.0, last) as i64 <= hi
}

/// StampMaskPoint: a disc of `radius` pixels at (cx, cz) lowering the red to `target`, outside the preserved
/// rectangle; answers the pixels changed.
fn stamp_mask_point(pixels: &mut [u8], res: usize, cx: f64, cz: f64, radius: f64, target: u8, p: [i64; 4]) -> u32 {
    let last = res as f64 - 1.0;
    let x0 = f32r(cx - radius).floor().clamp(0.0, last) as i64;
    let x1 = f32r(cx + radius).ceil().clamp(0.0, last) as i64;
    let z0 = f32r(cz - radius).floor().clamp(0.0, last) as i64;
    let z1 = f32r(cz + radius).ceil().clamp(0.0, last) as i64;
    let [p_min_x, p_max_x, p_min_z, p_max_z] = p;
    if x0 >= p_min_x && x1 <= p_max_x && z0 >= p_min_z && z1 <= p_max_z {
        return 0;
    }
    let mut changed = 0;
    for i in z0..=z1 {
        for j in x0..=x1 {
            if !(j < p_min_x || j > p_max_x || i < p_min_z || i > p_max_z) {
                continue;
            }
            if distance_f(j as f64, i as f64, cx, cz) > radius {
                continue;
            }
            let k = (i as usize * res + j as usize) * 4;
            if target < pixels[k] {
                pixels[k] = target;
                changed += 1;
            }
        }
    }
    changed
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// src/systems/save/base64Bytes.js bytesToBase64.
pub fn bytes_to_base64(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        s.push(B64[(n >> 18) as usize & 63] as char);
        s.push(B64[(n >> 12) as usize & 63] as char);
        s.push(if c.len() > 1 { B64[(n >> 6) as usize & 63] as char } else { '=' });
        s.push(if c.len() > 2 { B64[n as usize & 63] as char } else { '=' });
    }
    s
}

/// src/systems/save/base64Bytes.js base64ToBytes: anything outside the alphabet is skipped.
pub fn base64_to_bytes(s: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let (mut buf, mut bits) = (0u32, 0u32);
    for b in s.bytes() {
        let Some(v) = B64.iter().position(|&c| c == b) else { continue };
        buf = (buf << 6) | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
        }
    }
    out
}

// ---- CorpseImpressions --------------------------------------------------------------------------------------------

/// CorpseImpressions.Rasterize: a body's hollow, a rounded square of `radius` pixels at (x, z) lowering the green to
/// `refilled` at its middle 40%, rising by a SmoothStep to full at its edge.
pub fn rasterize_corpse(pixels: &mut [u8], res: usize, x: f64, z: f64, radius: f64, refilled: f64) -> bool {
    let reach = f32r(radius + 0.5);
    let last = res as f64 - 1.0;
    if radius <= 0.0
        || f32r(x + reach) < 0.0
        || f32r(z + reach) < 0.0
        || f32r(x - reach) > last
        || f32r(z - reach) > last
    {
        return false;
    }
    let x0 = 0f64.max(f32r(x - reach).floor()) as usize;
    let x1 = last.min(f32r(x + reach).ceil()) as usize;
    let z0 = 0f64.max(f32r(z - reach).floor()) as usize;
    let z1 = last.min(f32r(z + reach).ceil()) as usize;
    let mut changed = false;
    for i in z0..=z1 {
        for j in x0..=x1 {
            let ox = 0f64.max(f32r(f32r(j as f64 - x).abs() - 0.5));
            let oz = 0f64.max(f32r(f32r(i as f64 - z).abs() - 0.5));
            let d = f32r(f32r(f32r(ox * ox) + f32r(oz * oz)).sqrt());
            let t = clamp01(f32r(f32r(f32r(d / radius) - f32r(0.4)) / f32r(0.6)));
            let s = f32r(f32r(t * t) * f32r(3.0 - f32r(2.0 * t)));
            let v = round_to_int(lerp_f(refilled, 255.0, s));
            let k = (i * res + j) * 4 + 1;
            if v < pixels[k] as f64 {
                pixels[k] = v as u8;
                changed = true;
            }
        }
    }
    changed
}

/// A body lying in the snow outdoors: its global metres as it fell, its id, and whether it is still there (the
/// flag the scene clears when the body is looted away or its pile cleared). Two refs are one body when they share
/// the flag or the id.
#[derive(Clone, Debug)]
pub struct CorpseRef {
    pub id: Option<u64>,
    pub x: f64,
    pub z: f64,
    pub alive: std::rc::Rc<std::cell::Cell<bool>>,
}

impl CorpseRef {
    fn alive(&self) -> bool {
        self.alive.get()
    }
}

#[derive(Clone, Debug)]
struct Impression {
    corpse: CorpseRef,
    x: f64,
    z: f64,
    refilled: u32,
}

/// CorpseImpressions: the bodies lying in the snow outdoors, each kept at its global place; a body gone refills over
/// the refill's hours and is then forgotten.
#[derive(Clone, Debug)]
pub struct CorpseImpressions {
    impressions: Vec<Impression>,
    pub enabled: bool,
    pub width: f64,
}

impl Default for CorpseImpressions {
    fn default() -> Self {
        CorpseImpressions { impressions: Vec::new(), enabled: true, width: f32r(1.5) }
    }
}

impl CorpseImpressions {
    pub fn has_impressions(&self) -> bool {
        self.enabled && !self.impressions.is_empty()
    }
    pub fn active_count(&self) -> usize {
        self.impressions.iter().filter(|i| i.corpse.alive()).count()
    }

    /// Register(corpse): a body not yet held, in the exterior; false when it is not one or is held already.
    pub fn register(&mut self, corpse: &CorpseRef) -> bool {
        if !self.enabled || !corpse.alive() {
            return false;
        }
        let held = self.impressions.iter().any(|i| {
            std::rc::Rc::ptr_eq(&i.corpse.alive, &corpse.alive) || (corpse.id.is_some() && i.corpse.id == corpse.id)
        });
        if held {
            return false;
        }
        self.impressions.push(Impression { corpse: corpse.clone(), x: corpse.x, z: corpse.z, refilled: 0 });
        true
    }
    pub fn clear(&mut self) {
        self.impressions.clear();
    }

    /// Refill(byteStep): a body gone fills back by the step and is forgotten at full; true when any was gone.
    pub fn refill(&mut self, byte_step: u32) -> bool {
        let mut any = false;
        for n in (0..self.impressions.len()).rev() {
            let i = &mut self.impressions[n];
            if i.corpse.alive() {
                continue;
            }
            any = true;
            i.refilled = 255.min(i.refilled + byte_step);
            if i.refilled == 255 {
                self.impressions.remove(n);
            }
        }
        any
    }

    /// Project(pixels, resolution, center, diameter): the mask's green reset to full and every body stamped into it;
    /// true when any green changed.
    pub fn project(
        &self,
        world: &dyn ToGlobal,
        pixels: &mut [u8],
        res: usize,
        center: (f64, f64),
        diameter: f64,
    ) -> bool {
        if diameter <= 0.0 {
            return false;
        }
        let mut changed = false;
        for g in pixels.iter_mut().skip(1).step_by(4) {
            if *g != 255 {
                changed = true;
            }
            *g = 255;
        }
        if !self.enabled || self.impressions.is_empty() {
            return changed;
        }
        let [gx, gz] = world.to_global(center.0, center.1);
        let (ox, oz) = (gx - diameter * 0.5, gz - diameter * 0.5);
        let scale = f32r(f32r(res as f64 - 1.0) / diameter);
        let radius = f32r(f32r(f32r(self.width * 0.5)) * scale);
        for i in &self.impressions {
            let (x, z) = (f32r((i.x - ox) * scale), f32r((i.z - oz) * scale));
            changed = rasterize_corpse(pixels, res, x, z, radius, i.refilled as f64) || changed;
        }
        changed
    }
}

// ---- SnowContextData's own law ------------------------------------------------------------------------------------

/// SnowContextData.OutsideWeight(outside, feather): 255 inside, falling by a smoothstep to 0 at the feather.
pub fn outside_weight(outside: f64, feather: f64) -> u8 {
    if outside <= 0.0 {
        return 255;
    }
    if feather <= 0.0 || outside >= feather {
        return 0;
    }
    let t = outside / feather;
    let s = t * t * (3.0 - 2.0 * t);
    round_byte(f32r((1.0 - s) * 255.0))
}

/// SnowContextData.IsVanillaLocation: DFRegion.LocationTypes up to HiddenLocation (13).
pub fn is_vanilla_location(kind: i32) -> bool {
    kind <= 13
}

/// A rectangle of the land in global metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub min_x: f64,
    pub min_z: f64,
    pub max_x: f64,
    pub max_z: f64,
}

/// SnowContextData.LocationRect(mapX, mapY, location): a location's block grid in global metres: its pixel's corner,
/// its tile origin (256 world units a tile) and 4096 world units a block, over StreamingWorld.SceneMapRatio.
pub fn location_rect(map_x: i32, map_y: i32, tile_origin: (i32, i32), width: i32, height: i32) -> Rect {
    let x = map_x as f64 * 32768.0 + tile_origin.0 as f64 * 2.0 * 128.0;
    let z = (499 - map_y) as f64 * 32768.0 + tile_origin.1 as f64 * 2.0 * 128.0;
    Rect {
        min_x: x / 40.0,
        min_z: z / 40.0,
        max_x: (x + width as f64 * 4096.0) / 40.0,
        max_z: (z + height as f64 * 4096.0) / 40.0,
    }
}

fn rect_distance(r: &Rect, x: f64, z: f64) -> f64 {
    let ox = (r.min_x - x).max(x - r.max_x).max(0.0);
    let oz = (r.min_z - z).max(z - r.max_z).max(0.0);
    (ox * ox + oz * oz).sqrt()
}

/// SampleSettlement / SampleLocationCap: the nearest rectangle's outside weight (255 inside one), 0 with none.
pub fn rect_weight(rects: &[Rect], x: f64, z: f64, feather: f64) -> u8 {
    if rects.is_empty() {
        return 0;
    }
    let mut best = f64::MAX;
    for r in rects {
        best = best.min(rect_distance(r, x, z));
        if best == 0.0 {
            return 255;
        }
    }
    outside_weight(best, feather)
}

// ---- BlanketSurfaceSamples.InterpolateQuad ------------------------------------------------------------------------

/// One blanket vertex as BlanketSurfaceSamples keeps it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BlanketVertex {
    pub height: f64,
    pub normal: [f64; 3],
    pub context_a: [f64; 4],
    pub offset: f64,
}

/// A point's blend under the blanket: the height and normal blended, the three corners' contexts carried for the
/// shader to resolve and blend.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct QuadBlend {
    pub height: f64,
    pub normal: [f64; 3],
    pub context_a: [f64; 4],
    pub context_b: [f64; 4],
    pub context_c: [f64; 4],
    pub blend: [f64; 3],
    pub offset: f64,
}

fn blend3(p: f64, q: f64, r: f64, wa: f64, wm: f64, wc: f64) -> f64 {
    f32r(f32r(f32r(p * wa) + f32r(q * wm)) + f32r(r * wc))
}

/// InterpolateQuad(a, right, top, c, fx, fz): a grid cell's two triangles' barycentrics (the diagonal from a to c).
pub fn interpolate_quad(
    a: &BlanketVertex,
    right: &BlanketVertex,
    top: &BlanketVertex,
    c: &BlanketVertex,
    fx: f64,
    fz: f64,
) -> QuadBlend {
    let mid = if fz >= fx { top } else { right };
    let wa = f32r(1.0 - fx.max(fz));
    let wm = f32r(fz - fx).abs();
    let wc = fx.min(fz);
    let mut normal = [0.0; 3];
    for (k, n) in normal.iter_mut().enumerate() {
        *n = blend3(a.normal[k], mid.normal[k], c.normal[k], wa, wm, wc);
    }
    QuadBlend {
        height: blend3(a.height, mid.height, c.height, wa, wm, wc),
        normal,
        context_a: a.context_a,
        context_b: mid.context_a,
        context_c: c.context_a,
        blend: [wa, wm, wc],
        offset: blend3(a.offset, mid.offset, c.offset, wa, wm, wc),
    }
}

// ---- BasicRoadsClassifier and BasicRoadsTerrain -------------------------------------------------------------------

/// BasicRoadsClassifier.Kind.
pub const ROAD_NONE: u8 = 0;
pub const ROAD_ROAD: u8 = 1;
pub const ROAD_PATH: u8 = 2;
const ROAD_EDGE: [i32; 4] = [47, 47, 55, 55];
const TRACK_STRAIGHT: [i32; 4] = [0, 99, 11, 26];
const TRACK_DIAGONAL: [i32; 4] = [0, 99, 51, 52];
const TRACK_EDGE: [i32; 4] = [0, 99, 12, 27];
const TRACK_CORNER: [i32; 4] = [0, 99, 10, 25];
const PATH_POLYGONS: [&[[f64; 2]]; 4] = [
    &[[0.5, 0.0], [1.0, 0.0], [1.0, 1.0], [0.5, 1.0]],
    &[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.5, 1.0], [0.0, 0.5]],
    &[[0.5, 0.0], [1.0, 0.0], [1.0, 0.5]],
    &[[0.0, 0.0], [0.5, 0.0], [1.0, 0.5], [1.0, 1.0], [0.5, 1.0], [0.0, 0.5]],
];
const HALF_SQRT2_F: f64 = 0.707_106_77_f32 as f64;
/// The road records Basic Roads paints: its road and the tracks' four sets.
pub const PAINTED_ROAD_RECORDS: [u8; 11] = [46, 47, 55, 10, 11, 12, 25, 26, 27, 51, 52];

/// BasicRoadsClassifier.PathEdgeDistance(tile, u, v): signed distance in tile widths to a track's painted edge, 0 or
/// less on the track; infinity for a tile that is no track.
pub fn path_edge_distance(tile: u8, u: f64, v: f64) -> f64 {
    let (x, y) = (turn_x(tile, u, v), turn_y(tile, u, v));
    match tile >> 2 {
        11 | 26 => f32r(0.5 - x),
        10 | 25 => f32r(f32r(f32r(y - x) - 0.5) * HALF_SQRT2_F),
        12 | 27 => f32r(f32r(f32r(y - x) + 0.5) * HALF_SQRT2_F),
        51 | 52 => f32r(f32r(f32r(x - y).abs() - 0.5) * HALF_SQRT2_F),
        _ => f64::INFINITY,
    }
}

/// BasicRoadsClassifier.PathOutsideDistance(tile, u, v): tile widths from (u, v) to the track's painted polygon, 0 on
/// it, infinity for a tile that is no track.
pub fn path_outside_distance(tile: u8, u: f64, v: f64) -> f64 {
    let poly = match tile >> 2 {
        11 | 26 => 0,
        10 | 25 => 1,
        12 | 27 => 2,
        51 | 52 => 3,
        _ => return f64::INFINITY,
    };
    let (x, y) = (turn_x(tile, u, v), turn_y(tile, u, v));
    if (0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y) && path_edge_distance(tile, u, v) <= 0.0 {
        return 0.0;
    }
    let pts = PATH_POLYGONS[poly];
    let mut best = f64::INFINITY;
    for i in 0..pts.len() {
        let [ax, ay] = pts[i];
        let [bx, by] = pts[(i + 1) % pts.len()];
        let (ex, ey) = (f32r(bx - ax), f32r(by - ay));
        let t = clamp01(f32r(
            f32r(f32r(f32r(x - ax) * ex) + f32r(f32r(y - ay) * ey)) / f32r(f32r(ex * ex) + f32r(ey * ey)),
        ));
        let dx = f32r(f32r(x - ax) - f32r(t * ex));
        let dy = f32r(f32r(y - ay) - f32r(t * ey));
        best = best.min(f32r(f32r(dx * dx) + f32r(dy * dy)));
    }
    f32r(best.sqrt())
}

/// BasicRoadsClassifier.Corners(west, east): the diagonal bits a pixel's neighbours carry into its corners.
pub fn road_corners(west: i32, east: i32) -> i32 {
    ((east & 5) | (west & 0x50)) & 255
}

/// A location's rectangle in tiles.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TileRect {
    pub x_min: i32,
    pub x_max: i32,
    pub y_min: i32,
    pub y_max: i32,
}

/// The classifier's paint: the tile `record` painted (turned, flipped) over `tile`, or None where it is refused (no
/// overwrite over a tile already painted, or record 99).
fn road_paint(tile: i32, record: i32, rotate: bool, flip: bool, overwrite: bool) -> Option<i32> {
    if (!overwrite && tile >= 0) || record == 99 {
        return None;
    }
    Some((record << 2) | rotate as i32 | (flip as i32) << 1)
}

/// BasicRoadsClassifier.Predict(x, y, flags, corners, ground, road, locationRect): the tile Basic Roads paints at
/// (x, y) of a pixel whose network bits are `flags` (and `corners`), a road's, or a track's on ground set `ground`, or
/// -1. A road inside a location's rectangle is 184 (the location's own paving stands there).
#[allow(clippy::too_many_arguments)]
pub fn predict_road_tile(x: i32, y: i32, flags: i32, corners: i32, ground: i32, road: bool, rect: &TileRect) -> i32 {
    if !(0..128).contains(&x) || !(0..128).contains(&y) || !(0..=3).contains(&ground) {
        return -1;
    }
    let g = ground as usize;
    let mut tile = -1;
    let mut painted = false;
    let straight = if road { 46 } else { TRACK_STRAIGHT[g] };
    let diagonal = if road { 46 } else { TRACK_DIAGONAL[g] };
    let edge = if road { ROAD_EDGE[g] } else { TRACK_EDGE[g] };
    fn paint(tile: &mut i32, painted: Option<&mut bool>, record: i32, rotate: bool, flip: bool, overwrite: bool) {
        if let Some(t) = road_paint(*tile, record, rotate, flip, overwrite) {
            *tile = t;
            if let Some(p) = painted {
                *p = true;
            }
        }
    }
    if flags != 0 {
        let mid = x == 63 || x == 64;
        let mid_y = y == 63 || y == 64;
        if (flags & 0x80 != 0 && mid && y > 63) || (flags & 8 != 0 && mid && y < 64) {
            paint(&mut tile, Some(&mut painted), straight, false, x == 64, true);
        }
        if (flags & 0x80 != 0 && mid && y == 63) || (flags & 8 != 0 && mid && y == 64) {
            paint(&mut tile, Some(&mut painted), edge, x == y, x == 64, false);
        }
        if (flags & 0x20 != 0 && mid_y && x > 63) || (flags & 2 != 0 && mid_y && x < 64) {
            paint(&mut tile, Some(&mut painted), straight, true, y == 64, true);
        }
        if (flags & 0x20 != 0 && mid_y && x == 63) || (flags & 2 != 0 && mid_y && x == 64) {
            paint(&mut tile, Some(&mut painted), edge, x == y, x == 64, false);
        }
        if (flags & 0x40 != 0 && x == y && x > 63) || (flags & 4 != 0 && x == y && x < 64) {
            paint(&mut tile, Some(&mut painted), diagonal, false, false, true);
        }
        if !painted
            && ((flags & 0x40 != 0 && ((x == y + 1 && x > 63) || (x + 1 == y && y > 63)))
                || (flags & 4 != 0 && ((x == y + 1 && x <= 64) || (x + 1 == y && y <= 64))))
        {
            paint(&mut tile, Some(&mut painted), edge, false, x == y + 1, true);
        }
        let nx = 127 - x;
        if (flags & 1 != 0 && nx == y && x < 64) || (flags & 0x10 != 0 && nx == y && x > 63) {
            paint(&mut tile, Some(&mut painted), diagonal, true, false, true);
        }
        if !painted
            && ((flags & 1 != 0 && ((nx == y + 1 && x < 64) || (nx + 1 == y && y > 63)))
                || (flags & 0x10 != 0 && ((nx == y + 1 && x >= 63) || (nx + 1 == y && y <= 64))))
        {
            paint(&mut tile, Some(&mut painted), edge, true, nx != y + 1, true);
        }
        if !road {
            let corner = TRACK_CORNER[g];
            if flags & 0x80 != 0 && flags & 2 != 0 && x == 63 && y == 64 {
                paint(&mut tile, None, corner, false, false, true);
            }
            if flags & 0x80 != 0 && flags & 0x20 != 0 && x == 64 && y == 64 {
                paint(&mut tile, None, corner, true, true, true);
            }
            if flags & 8 != 0 && flags & 2 != 0 && x == 63 && y == 63 {
                paint(&mut tile, None, corner, true, false, true);
            }
            if flags & 8 != 0 && flags & 0x20 != 0 && x == 64 && y == 63 {
                paint(&mut tile, None, corner, false, true, true);
            }
        }
        if road && x > rect.x_min && x < rect.x_max && y > rect.y_min && y < rect.y_max {
            return 184;
        }
    }
    if corners & 1 != 0 && x == 127 && y == 127 {
        paint(&mut tile, None, edge, true, false, true);
    }
    if corners & 4 != 0 && x == 127 && y == 0 {
        paint(&mut tile, None, edge, false, false, true);
    }
    if corners & 0x10 != 0 && x == 0 && y == 0 {
        paint(&mut tile, None, edge, true, true, true);
    }
    if corners & 0x40 != 0 && x == 0 && y == 127 {
        paint(&mut tile, None, edge, false, true, true);
    }
    tile
}

/// The painter's own word for a tile (x, z, tile byte), past the Bay.
pub type RoadKindAt = Box<dyn Fn(i32, i32, u8) -> u8>;

/// A pixel's Basic Roads network bits; `kind_at` (past the Bay) answers the painter's own word for a tile instead.
pub struct RoadNet {
    pub roads: i32,
    pub road_corners: i32,
    pub paths: i32,
    pub path_corners: i32,
    pub kind_at: Option<RoadKindAt>,
}

/// BasicRoadsClassifier.Classify: a painted tile is the network's road when a road's prediction on any ground set is
/// it, a track's when (on the two track sets, where no road is) a track's is; an authored location tile is neither.
pub fn classify_road_tile(x: i32, y: i32, actual: u8, net: &RoadNet, rect: &TileRect, authored: bool) -> u8 {
    if authored {
        return ROAD_NONE;
    }
    let actual = actual as i32;
    if (0..=3).any(|g| predict_road_tile(x, y, net.roads, net.road_corners, g, true, rect) == actual) {
        return ROAD_ROAD;
    }
    for g in 2..=3 {
        if predict_road_tile(x, y, net.roads, net.road_corners, g, true, rect) < 0
            && predict_road_tile(x, y, net.paths, net.path_corners, g, false, rect) == actual
        {
            return ROAD_PATH;
        }
    }
    ROAD_NONE
}

/// BasicRoadsTerrain.MarkAuthoredBlock(authored, ground, originX, originZ): a block's own ground (each tile whose
/// record is under 56, the tiles TerrainHelper.SetLocationTiles stamps) marked authored, row 0 south. `ground` is the
/// block's RmbGroundTiles' texture records, [x][y] with y from the north.
pub fn mark_authored_block(
    authored: &mut [u8],
    ground: &[Vec<i32>],
    origin_x: i32,
    origin_z: i32,
) -> Result<(), &'static str> {
    if authored.len() != 16384
        || ground.len() != 16
        || ground.iter().any(|c| c.len() != 16)
        || origin_x < 0
        || origin_z < 0
        || origin_x + 16 > 128
        || origin_z + 16 > 128
    {
        return Err("Malformed authored exterior ground block.");
    }
    for i in 0..16 {
        for j in 0..16 {
            if ground[j][15 - i] < 56 {
                authored[((origin_z as usize + i) * 128) + origin_x as usize + j] = 1;
            }
        }
    }
    Ok(())
}

/// BasicRoadsTerrain: one pixel's painted tiles, each road record classified as the network's road or track. A network
/// with its own `kind_at` (past the Bay, the painter's curves) classifies by it; an authored tile is still none.
#[derive(Clone, Debug)]
pub struct BasicRoadsTerrain {
    pub map_x: i32,
    pub map_y: i32,
    pub tiles: Vec<u8>,
    pub kinds: Vec<u8>,
    pub road_tiles: u32,
    pub path_tiles: u32,
}

impl BasicRoadsTerrain {
    /// `tiles`: the pixel's 128 x 128 TileMap bytes (record << 2 | turn), row 0 south; `authored`: the tiles a
    /// location's own blocks lay (non-zero); `rect`: the location's rectangle in tiles.
    pub fn new(
        map_x: i32,
        map_y: i32,
        tiles: &[u8],
        authored: &[u8],
        net: &RoadNet,
        rect: &TileRect,
    ) -> Result<Self, &'static str> {
        if tiles.len() != 16384 || authored.len() != tiles.len() {
            return Err("Expected 128 by 128 promoted and authored tile arrays.");
        }
        let mut t = BasicRoadsTerrain {
            map_x,
            map_y,
            tiles: tiles.to_vec(),
            kinds: vec![0; 16384],
            road_tiles: 0,
            path_tiles: 0,
        };
        for z in 0..128 {
            for x in 0..128 {
                let i = (z * 128 + x) as usize;
                let tile = t.tiles[i];
                if !PAINTED_ROAD_RECORDS.contains(&(tile >> 2)) {
                    continue;
                }
                let k = match &net.kind_at {
                    Some(kind_at) => {
                        if authored[i] != 0 {
                            ROAD_NONE
                        } else {
                            kind_at(x, z, tile)
                        }
                    }
                    None => classify_road_tile(x, z, tile, net, rect, authored[i] != 0),
                };
                t.kinds[i] = k;
                if k == ROAD_ROAD {
                    t.road_tiles += 1;
                }
                if k == ROAD_PATH {
                    t.path_tiles += 1;
                }
            }
        }
        Ok(t)
    }

    pub fn at(&self, x: i32, z: i32) -> u8 {
        if (0..128).contains(&x) && (0..128).contains(&z) {
            self.kinds[(z * 128 + x) as usize]
        } else {
            ROAD_NONE
        }
    }

    /// PathTile(x, z): the tile byte where a track lies, else 0.
    pub fn path_tile(&self, x: i32, z: i32) -> u8 {
        if self.at(x, z) == ROAD_PATH {
            self.tiles[(z * 128 + x) as usize]
        } else {
            0
        }
    }

    /// SamplePath(x, z, tileMetres, featherMetres): the track weight at (x, z) in tiles, 255 on a track, falling
    /// over the feather outside.
    pub fn sample_path(&self, x: f64, z: f64, tile_metres: f64, feather_metres: f64) -> u8 {
        if self.path_tiles == 0 || tile_metres <= 0.0 || feather_metres < 0.0 || feather_metres > tile_metres {
            return 0;
        }
        let (fx, fz) = (x.floor() as i32, z.floor() as i32);
        let mut best = f64::INFINITY;
        for i in 0.max(fz - 1)..=127.min(fz + 1) {
            for j in 0.max(fx - 1)..=127.min(fx + 1) {
                let k = (i * 128 + j) as usize;
                if self.kinds[k] != ROAD_PATH {
                    continue;
                }
                let d = path_outside_distance(self.tiles[k], f32r(x - j as f64), f32r(z - i as f64));
                best = best.min(f32r(d * tile_metres));
                if best == 0.0 {
                    return 255;
                }
            }
        }
        outside_weight(best, feather_metres)
    }

    /// SampleBerm(x, z, tileMetres, width, archive, coverage): the road shoulder's weight, a bell over `width` metres
    /// out from a main road's bare edge.
    pub fn sample_berm(
        &self,
        x: f64,
        z: f64,
        tile_metres: f64,
        width: f64,
        archive: i32,
        coverage: &SnowCoverage,
    ) -> u8 {
        if self.road_tiles == 0 || width <= 0.0 || width > tile_metres {
            return 0;
        }
        let (fx, fz) = (x.floor() as i32, z.floor() as i32);
        let mut best = f64::INFINITY;
        for i in 0.max(fz - 1)..=127.min(fz + 1) {
            for j in 0.max(fx - 1)..=127.min(fx + 1) {
                let k = (i * 128 + j) as usize;
                if self.kinds[k] == ROAD_ROAD {
                    let d = coverage.road_distance(archive, self.tiles[k], f32r(x - j as f64), f32r(z - i as f64));
                    best = best.min(f32r(d * tile_metres));
                }
            }
        }
        if best <= 0.0 || best >= width {
            return 0;
        }
        let t = f32r(best / width);
        let bell = f32r(f32r(4.0 * t) * f32r(1.0 - t));
        round_byte(f32r(f32r(bell * bell) * 255.0))
    }
}

impl std::fmt::Debug for RoadNet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RoadNet").field("roads", &self.roads).field("paths", &self.paths).finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_round_trips() {
        for n in 0..10 {
            let b: Vec<u8> = (0..n).map(|i| (i * 37 + 5) as u8).collect();
            assert_eq!(base64_to_bytes(&bytes_to_base64(&b)), b);
        }
        assert_eq!(bytes_to_base64(b"ab"), "YWI=");
    }

    #[test]
    fn track_field_round_trips_through_its_record() {
        struct Id;
        impl ToGlobal for Id {
            fn to_global(&self, x: f64, z: f64) -> [f64; 2] {
                [x, z]
            }
        }
        let mut f = PersistentTrackField::default();
        f.stamp_segment(&Id, (1.0, 2.0), (4.0, 3.0), 1.2, 0.2);
        assert!(f.count() > 0);
        let mut rec = TrackRecord::default();
        f.write_save_data(&mut rec);
        let mut g = PersistentTrackField::default();
        assert!(g.restore_save_data(Some(&rec)));
        assert_eq!(f.cells(), g.cells());
    }
}
