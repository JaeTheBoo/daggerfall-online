//! Exterior water (src/player/exteriorSurface.js) and the swimmer's sunk capsule (motor.js `_beginSink`,
//! `_beginUnsink`, `forceUnsink` and DecideHeightAction's sink arms).
//!
//! Above ground Daggerfall Unity has no submersion: the one water state is OnExteriorWaterMethod, read from a ray
//! down from the capsule's centre and the terrain tile under the feet. Where it is Swimming the host sets the motor's
//! `on_exterior_water`, and the motor sinks the capsule to the swim height.

use crate::motor::{
    HeightAction, PlayerMotor, CAPSULE_RADIUS, CROUCH_EYE_HEIGHT, EYE_HEIGHT, HEIGHT_TIMER_FAST,
};

/// motor.js SWIM_HEIGHT: the sunk capsule.
pub const SWIM_HEIGHT: f64 = 0.30;
/// motor.js SWIM_EYE_HEIGHT: the sunk eye, half the swim height over the sphere's centre.
pub const SWIM_EYE_HEIGHT: f64 = CAPSULE_RADIUS + SWIM_HEIGHT / 2.0;
/// motor.js HEIGHT_TIMER_SLOW: the sink's and the unsink's clock.
pub const HEIGHT_TIMER_SLOW: f64 = 0.4;
/// exteriorSurface.js WALKING_RAY_DISTANCE and RIDING_RAY_DISTANCE: the down ray is cast twice these.
pub const WALKING_RAY_DISTANCE: f64 = 1.0;
pub const RIDING_RAY_DISTANCE: f64 = 2.0;
/// exteriorSurface.js SWIM_COVERAGE: the water's share of the feet's spot that swims.
pub const SWIM_COVERAGE: f64 = 0.5;
/// terrainSurface.js WATER_TILE_INDEX: record 0 is water.
pub const WATER_TILE_INDEX: i32 = 0;

/// waterCorners.js WATER_MASK_TABLE: each converted tile byte's water corners (bit 0 the (0,0) corner, 1 (1,0),
/// 2 (0,1), 3 (1,1)). Built in the JS from the tile atlas's march table; the fixture checks this copy against it.
#[rustfmt::skip]
pub const WATER_MASK_TABLE: [u8; 256] = [
    15,15,15,15,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,11,14,13,7,10,12,5,3,2,8,4,1,
    15,15,15,15,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,
    0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,11,14,13,7,10,12,5,3,2,8,4,1,15,15,15,15,
    0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,11,14,13,7,10,12,5,3,
    2,8,4,1,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,15,0,0,0,0,0,0,0,0,0,0,0,0,
    0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,
    9,6,0,0,9,6,0,0,9,6,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,
    0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,
];

/// PlayerMotor.OnExteriorWaterMethod.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExteriorWater {
    None,
    Swimming,
    WaterWalking,
}

/// rayDistanceFor: the walking distance on foot, the riding one otherwise (horse, cart and ship alike).
pub fn ray_distance_for(on_foot: bool) -> f64 {
    if on_foot {
        WALKING_RAY_DISTANCE
    } else {
        RIDING_RAY_DISTANCE
    }
}

/// onShallowWaterTile: the shore records that wade.
pub fn on_shallow_water_tile(tile_index: i32) -> bool {
    matches!(
        tile_index,
        5 | 6 | 8 | 20 | 21 | 23 | 30 | 31 | 33..=36 | 49
    )
}

/// onPathTile: the road records.
pub fn on_path_tile(tile_index: i32) -> bool {
    matches!(tile_index, 46 | 47 | 55)
}

/// terrainSurface.js convertTile: a raw tilemap byte to its record byte (record << 2 | rotate/flip).
pub fn convert_tile(tile: u8) -> u8 {
    if tile == 0xff {
        return 0;
    }
    let mut record = ((tile as u32 * 4) & 0xff) as u8;
    if tile & 64 != 0 {
        record += 1;
    }
    if tile & 128 != 0 {
        record += 2;
    }
    record
}

/// terrainSurface.js playerTileMapIndex: the record under the player, -1 off built terrain.
pub fn player_tile_map_index(raw_tile: Option<u8>) -> i32 {
    raw_tile.map_or(-1, |t| (convert_tile(t) >> 2) as i32)
}

/// What the ray down from the controller's centre met (exteriorSurface.js downProbe).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DownProbe {
    pub hit: bool,
    pub terrain: bool,
    pub static_geometry: bool,
    pub dist: f64,
}

/// downProbe: the nearer of the terrain floor (`terrain_y`, -Infinity or NaN for none) and the nearest mesh straight
/// down (`mesh_dist`, Infinity or NaN for none) within twice `ray_distance`; a tie is the mesh's.
pub fn down_probe(centre_y: f64, terrain_y: f64, mesh_dist: f64, ray_distance: f64) -> DownProbe {
    let max_dist = ray_distance * 2.0;
    let ty = if terrain_y.is_finite() {
        terrain_y
    } else {
        f64::NEG_INFINITY
    };
    let terrain_dist = if ty <= centre_y {
        centre_y - ty
    } else {
        f64::INFINITY
    };
    let md = if !(mesh_dist >= 0.0) {
        f64::INFINITY
    } else {
        mesh_dist
    };
    let dist = crate::jsmath::min(terrain_dist, md);
    if !(dist <= max_dist) {
        return DownProbe {
            hit: false,
            terrain: false,
            static_geometry: false,
            dist: f64::INFINITY,
        };
    }
    let terrain = terrain_dist < md;
    DownProbe {
        hit: true,
        terrain,
        static_geometry: !terrain,
        dist,
    }
}

/// GetOnExteriorGroundMethod: on terrain, outdoors.
pub fn on_exterior_ground_method(inside: bool, probe: Option<&DownProbe>) -> bool {
    !inside && probe.is_some_and(|p| p.hit && p.terrain)
}

/// GetOnExteriorStaticGeometryMethod: on a model, outdoors.
pub fn on_exterior_static_geometry_method(inside: bool, probe: Option<&DownProbe>) -> bool {
    !inside && probe.is_some_and(|p| p.hit && p.static_geometry)
}

/// exteriorWaterMethod: where the drawn water covers the feet the body swims (or water-walks); else DFU's record
/// law - record 0 swims, the shore records wade, the rest are dry.
pub fn exterior_water_method(
    on_ground: bool,
    tile_index: i32,
    water_walking: bool,
    coverage: Option<f64>,
) -> ExteriorWater {
    if on_ground && coverage.is_some_and(|c| c >= SWIM_COVERAGE) {
        return if water_walking {
            ExteriorWater::WaterWalking
        } else {
            ExteriorWater::Swimming
        };
    }
    let shallow = on_shallow_water_tile(tile_index);
    if !on_ground || (tile_index != WATER_TILE_INDEX && !shallow) {
        return ExteriorWater::None;
    }
    if water_walking || shallow {
        ExteriorWater::WaterWalking
    } else {
        ExteriorWater::Swimming
    }
}

/// waterCoverage: a corner mask's water blended bilinearly at the fraction (fx, fy) inside the tile.
pub fn water_coverage(mask: u8, fx: f64, fy: f64) -> f64 {
    let c00 = (mask & 1) as f64;
    let c10 = ((mask >> 1) & 1) as f64;
    let c01 = ((mask >> 2) & 1) as f64;
    let c11 = ((mask >> 3) & 1) as f64;
    let top = c00 + (c10 - c00) * fx;
    let bottom = c01 + (c11 - c01) * fx;
    top + (bottom - top) * fy
}

/// feetWaterCoverage: the drawn water's coverage at the feet's fraction in the tile, None off a built pixel.
pub fn feet_water_coverage(raw_tile: Option<u8>, feet: Option<[f64; 2]>) -> Option<f64> {
    let (t, f) = (raw_tile?, feet?);
    Some(water_coverage(
        WATER_MASK_TABLE[convert_tile(t) as usize],
        f[0],
        f[1],
    ))
}

/// exteriorPathMethod: on a road tile.
pub fn exterior_path_method(on_ground: bool, tile_index: i32) -> bool {
    on_ground && on_path_tile(tile_index)
}

/// The three methods as PlayerMotor.Update runs them (exteriorSurfaces).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExteriorSurfaces {
    pub water: ExteriorWater,
    pub path: bool,
    pub static_geometry: bool,
    pub on_ground: bool,
    pub tile_index: i32,
}

/// exteriorSurfaces: one probe, one tile read, three answers. `tile_index` overrides the raw tile's record.
pub fn exterior_surfaces(
    inside: bool,
    raw_tile: Option<u8>,
    tile_index: Option<i32>,
    water_walking: bool,
    probe: Option<&DownProbe>,
    feet: Option<[f64; 2]>,
) -> ExteriorSurfaces {
    let idx = tile_index.unwrap_or_else(|| player_tile_map_index(raw_tile));
    let on_ground = on_exterior_ground_method(inside, probe);
    ExteriorSurfaces {
        water: exterior_water_method(
            on_ground,
            idx,
            water_walking,
            feet_water_coverage(raw_tile, feet),
        ),
        path: exterior_path_method(on_ground, idx),
        static_geometry: on_exterior_static_geometry_method(inside, probe),
        on_ground,
        tile_index: idx,
    }
}

/// exteriorSwimLatch's swimming: IsPlayerSwimming survives above ground on a water tile alone (submersion and the
/// motor's swim are always cleared there).
pub fn exterior_swim_latch(was_swimming: bool, tile_index: i32) -> bool {
    tile_index == WATER_TILE_INDEX && was_swimming
}

/// exteriorSwimming: the host's IsPlayerSwimming for one frame - sunk swims, an unsink does not, else the latch.
pub fn exterior_swimming(was_swimming: bool, sunk: bool, unsunk: bool, tile_index: i32) -> bool {
    if sunk {
        return true;
    }
    if unsunk {
        return false;
    }
    exterior_swim_latch(was_swimming, tile_index)
}

impl PlayerMotor {
    /// DecideHeightAction's arms ahead of the crouch: a crouched levitator stood, the sink and the unsink, and the
    /// levitating or swimming frame that toggles nothing. True when one of them took the frame.
    pub(crate) fn sink_arms(&mut self) -> bool {
        let lev = self.levitating();
        // a body the hands hold (on the wall, or in a move) is out of the water
        let on_water =
            self.client.on_exterior_water && !lev && self.pk.wall.is_none() && self.pk.mv.is_none();
        if lev && self.crouching {
            self.height_action = Some(HeightAction::Stand);
        } else if on_water && !self.client.toggle_sink {
            self.client.toggle_sink = true;
            if !self.client.sunk {
                self.begin_sink();
            } else {
                self.height_action = Some(HeightAction::Sink);
                self.height_timer_max = HEIGHT_TIMER_SLOW;
            }
        } else if !on_water && self.client.toggle_sink {
            self.client.toggle_sink = false;
            if self.client.sunk {
                self.begin_unsink();
            } else {
                self.height_action = Some(HeightAction::Unsink);
                self.height_timer_max = HEIGHT_TIMER_SLOW;
            }
        } else if !(lev || on_water) {
            return false;
        }
        true
    }

    /// _beginSink: the capsule drops to the swim height at once; the eye follows over the slow clock.
    fn begin_sink(&mut self) {
        self.client.cam_from = if self.crouching {
            CROUCH_EYE_HEIGHT
        } else {
            EYE_HEIGHT
        };
        self.crouching = false;
        self.client.sunk = true;
        self.client.cam_to = SWIM_EYE_HEIGHT;
        self.height_action = Some(HeightAction::Sink);
        self.height_timer_max = HEIGHT_TIMER_SLOW;
    }

    /// _beginUnsink: the standing capsule back, the eye climbing from the swim eye.
    pub(crate) fn begin_unsink(&mut self) {
        self.client.cam_from = SWIM_EYE_HEIGHT;
        self.client.sunk = false;
        self.crouching = false;
        self.client.cam_to = EYE_HEIGHT + self.standing_height_adjustment / 2.0;
        self.height_action = Some(HeightAction::Unsink);
        self.height_timer_max = HEIGHT_TIMER_SLOW;
    }

    /// forceUnsink: `HeightAction = DoUnsinking` from outside, never over an unsink under way.
    pub fn force_unsink(&mut self) {
        if self.height_action == Some(HeightAction::Unsink) {
            return;
        }
        if self.client.sunk {
            self.begin_unsink();
        }
    }

    /// isInWaterTile: the sunk capsule.
    pub fn is_in_water_tile(&self) -> bool {
        self.client.sunk
    }

    /// The sink's and the unsink's eye across their clock, or the sunk eye; None elsewhere.
    pub(crate) fn sink_eye(&self, t: f64) -> Option<f64> {
        let c = &self.client;
        match self.height_action {
            Some(HeightAction::Sink | HeightAction::Unsink) => {
                Some(c.cam_from + (c.cam_to - c.cam_from) * t)
            }
            _ if c.sunk => Some(SWIM_EYE_HEIGHT),
            _ => None,
        }
    }

    /// The sink's and the unsink's clock ends them (Update's first two arms). True when the action was one.
    pub(crate) fn sink_clock(&mut self, action: HeightAction, max: f64) -> bool {
        if !matches!(action, HeightAction::Sink | HeightAction::Unsink) {
            return false;
        }
        if self.height_timer >= max {
            self.height_action = None;
            self.height_timer = 0.0;
            self.height_timer_max = HEIGHT_TIMER_FAST;
        }
        true
    }
}
