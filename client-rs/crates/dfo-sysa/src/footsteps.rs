//! `src/systems/footsteps.js`: PlayerFootsteps' sound-set decision and its stride machine. The clips themselves are
//! played by the host; this answers which pair and when.

use crate::js::jsmath;

/// `FOOTSTEP`: the clip ids.
pub mod clip {
    pub const STONE1: u32 = 309;
    pub const STONE2: u32 = 330;
    pub const OUTSIDE1: u32 = 310;
    pub const OUTSIDE2: u32 = 331;
    pub const SNOW1: u32 = 311;
    pub const SNOW2: u32 = 332;
    pub const WOOD1: u32 = 313;
    pub const WOOD2: u32 = 333;
    pub const SHALLOW: u32 = 334;
    pub const SUBMERGED: u32 = 346;
}
pub const WALK_STEP_INTERVAL: f64 = 2.5;
pub const FOOTSTEP_VOLUME: f64 = 0.7;

/// `FOOTSTEP_KIND`: the surface, as the wire carries it.
pub mod kind {
    pub const OUTSIDE: usize = 0;
    pub const SNOW: usize = 1;
    pub const WOOD: usize = 2;
    pub const STONE: usize = 3;
    pub const SUBMERGED: usize = 4;
    pub const SHALLOW: usize = 5;
}

/// `FOOTSTEP_CLIP_SETS`, indexed by kind.
pub const FOOTSTEP_CLIP_SETS: [[u32; 2]; 6] = [
    [clip::OUTSIDE1, clip::OUTSIDE2],
    [clip::SNOW1, clip::SNOW2],
    [clip::WOOD1, clip::WOOD2],
    [clip::STONE1, clip::STONE2],
    [clip::SUBMERGED, clip::SUBMERGED],
    [clip::SHALLOW, clip::SHALLOW],
];

/// src/world/weather.js isSnowFreeClimate: the four climates no snow falls in.
const SNOW_FREE_CLIMATES: [f64; 4] = [224.0, 225.0, 227.0, 229.0];
/// `CLIMATES.Woodlands`, what an unset climate reads as.
const WOODLANDS: f64 = 231.0;

/// Where the player stands, as pickFootstepKind reads it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StepPlace {
    pub inside: bool,
    pub in_building: bool,
    pub winter: bool,
    pub climate_index: Option<f64>,
    pub on_exterior_water: bool,
    pub on_exterior_path: bool,
    pub on_static_geometry: bool,
    pub dungeon_swimming: bool,
    pub dungeon_shallow: bool,
}

/// `pickFootstepKind(ctx)`: DFU's write order - the place, then exterior water, then path, then the dungeon water.
pub fn pick_footstep_kind(c: &StepPlace) -> usize {
    let mut k = if !c.inside && !c.on_static_geometry {
        if c.winter && !SNOW_FREE_CLIMATES.contains(&c.climate_index.unwrap_or(WOODLANDS)) {
            kind::SNOW
        } else {
            kind::OUTSIDE
        }
    } else if c.in_building {
        kind::WOOD
    } else {
        kind::STONE
    };
    if c.on_exterior_water {
        k = kind::SUBMERGED;
    }
    if c.on_exterior_path {
        k = kind::STONE;
    }
    if c.dungeon_swimming {
        k = kind::SUBMERGED;
    } else if c.dungeon_shallow {
        k = kind::SHALLOW;
    }
    k
}
/// `pickFootstepSet(ctx)`.
pub fn pick_footstep_set(c: &StepPlace) -> [u32; 2] {
    FOOTSTEP_CLIP_SETS[pick_footstep_kind(c)]
}

/// A sprite's own step (`spriteStep`): it owns the stride while set.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpriteStep {
    pub fell: bool,
    pub volume_scale: Option<f64>,
}

/// The motor's state each frame, as `update` reads it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepMotion {
    pub grounded: bool,
    pub standing_still: bool,
    pub swimming: bool,
    pub levitating: bool,
    pub on_foot: bool,
    pub on_exterior_water: bool,
    pub half_speed: bool,
    pub sprite_step: Option<SpriteStep>,
}

impl Default for StepMotion {
    fn default() -> Self {
        StepMotion {
            grounded: false,
            standing_still: false,
            swimming: false,
            levitating: false,
            on_foot: true,
            on_exterior_water: false,
            half_speed: false,
            sprite_step: None,
        }
    }
}

/// `FootstepMachine`: the stride, the alternating clip and the landing latch.
#[derive(Clone, Debug, PartialEq)]
pub struct FootstepMachine {
    pub last: Option<[f64; 2]>,
    pub distance: f64,
    pub alternate: bool,
    pub lost_grounding: bool,
    pub ignore_lost_grounding: bool,
    pub dungeon_shallow: bool,
}

impl Default for FootstepMachine {
    fn default() -> Self {
        FootstepMachine {
            last: None,
            distance: 0.0,
            alternate: false,
            lost_grounding: false,
            ignore_lost_grounding: true,
            dungeon_shallow: false,
        }
    }
}

impl FootstepMachine {
    /// `waterStep(centreY, surf, swimming)`: shallow entered at `y - 0.57 < water`, left at `y - 0.95 >= water`.
    pub fn water_step(&mut self, centre_y: f64, surf: Option<f64>, swimming: bool) -> bool {
        if swimming {
            return self.dungeon_shallow;
        }
        match surf {
            None => self.dungeon_shallow = false,
            Some(s) if centre_y - 0.95 >= s => self.dungeon_shallow = false,
            Some(s) if !self.dungeon_shallow && centre_y - 0.57 < s => self.dungeon_shallow = true,
            _ => {}
        }
        self.dungeon_shallow
    }

    /// `rebase()`: the floating origin moved the world, so the stride re-seeds.
    pub fn rebase(&mut self) {
        self.last = None;
    }

    fn next_clip(&mut self, set: [u32; 2]) -> u32 {
        let c = if self.alternate { set[1] } else { set[0] };
        self.alternate = !self.alternate;
        c
    }

    /// `update(pos, m, set)`: a clip and its volume to play, or None.
    pub fn update(&mut self, pos: [f64; 3], m: &StepMotion, set: [u32; 2]) -> Option<(u32, f64)> {
        let here = [pos[0], pos[2]];
        let last = *self.last.get_or_insert(here);
        if let Some(sp) = m.sprite_step {
            self.last = Some(here);
            self.distance = 0.0;
            if !sp.fell {
                return None;
            }
            return Some((self.next_clip(set), FOOTSTEP_VOLUME * sp.volume_scale.unwrap_or(1.0)));
        }
        if m.levitating || (!m.on_foot && !m.on_exterior_water) {
            self.distance = 0.0;
            return None;
        }
        if !m.swimming {
            if !m.grounded {
                self.distance = 0.0;
                self.lost_grounding = true;
                return None;
            }
            if self.lost_grounding {
                self.distance = 0.0;
                self.last = Some(here);
                self.lost_grounding = false;
                if self.ignore_lost_grounding {
                    self.ignore_lost_grounding = false;
                    return None;
                }
                return Some((self.next_clip(set), FOOTSTEP_VOLUME));
            }
        }
        if m.standing_still {
            return None;
        }
        self.distance += jsmath::hypot2(here[0] - last[0], here[1] - last[1]);
        self.last = Some(here);
        if self.distance <= WALK_STEP_INTERVAL {
            return None;
        }
        let volume = if m.half_speed { FOOTSTEP_VOLUME * 0.5 } else { FOOTSTEP_VOLUME };
        let c = self.next_clip(set);
        self.distance = 0.0;
        Some((c, volume))
    }
}
