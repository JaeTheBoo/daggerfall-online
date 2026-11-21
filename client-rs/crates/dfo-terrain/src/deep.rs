//! The swimmer's water state and the underwater look: src/world/deepWater/deepWaterSwim.js (the in-water, swimming,
//! head-under and presentation-underwater decisions, the forged water line, the block water level) and the fog laws of
//! src/world/deepWater/deepWaterLook.js (the vision distance, the fog's density and colour by the daylight). Pure: the host hands the sea's
//! height, the capsule and the camera; the renderer's fog takes the answers (dfo-render's screen::underwater_fog).
//! These decide what the client shows; the motor's own swim stays the motor's.

pub const SWIM_ENTER_CLEARANCE: f64 = 0.1;
pub const SWIM_EXIT_CLEARANCE: f64 = 0.75;
pub const SWIM_PHYSICS_SURFACE_OFFSET: f64 = 0.55;
pub const HEAD_DIVE_BELOW_SURFACE: f64 = 0.25;
pub const CAMERA_ENTER_UNDERWATER_CLEARANCE: f64 = 0.04;
pub const CAMERA_EXIT_UNDERWATER_CLEARANCE: f64 = 0.08;
pub const FOG_CAMERA_CLEARANCE: f64 = 0.65;
pub const WATER_CONTACT_GRACE_SECONDS: f64 = 1.25;
pub const DESCEND_WATER_CONTACT_ALLOWANCE: f64 = 1.5;
/// PlayerEnterExit.blockWaterLevel with no water.
pub const NO_WATER_LEVEL: i32 = 10000;

/// PlayerSwimCheckY: the capsule centre + 50 * GlobalScale - 0.95.
pub fn swim_check_y(centre_y: f64) -> f64 {
    centre_y + 1.25 - 0.95
}

/// IsPlayerHeadUnderwater: the head a quarter metre under the sea.
pub fn head_underwater(centre_y: f64, ocean_y: f64) -> bool {
    centre_y + 1.9 - 0.95 < ocean_y - HEAD_DIVE_BELOW_SURFACE
}

/// IsPlayerHeadClearOfSurface.
pub fn head_clear_of_surface(centre_y: f64, ocean_y: f64) -> bool {
    centre_y + 1.9 - 0.95 > ocean_y
}

/// WorldYToBlockWaterLevel: DFU's blockWaterLevel for a world height (Mathf.Round's half-to-even, clamped to a short).
pub fn world_y_to_block_water_level(y: f64) -> i32 {
    (-y / 0.025).round_ties_even().clamp(-32768.0, 32767.0) as i32
}

/// The world height a blockWaterLevel stands for.
pub fn block_water_level_to_world_y(level: i32) -> f64 {
    -level as f64 * 0.025
}

/// ForgedSwimWaterLineY: the water line DFU is handed, 0.75 over the sea, or just over a swimmer who rides higher.
pub fn forged_swim_water_line_y(ocean_y: f64, is_swimming: bool, centre_y: f64) -> f64 {
    let line = ocean_y + SWIM_EXIT_CLEARANCE;
    let check = swim_check_y(centre_y);
    if is_swimming && check >= line {
        check + 0.05
    } else {
        line
    }
}

/// ClampSurfaceAscent's ceiling for the capsule centre while rising.
pub fn surface_ascent_ceiling(ocean_y: f64) -> f64 {
    ocean_y + SWIM_PHYSICS_SURFACE_OFFSET - 1.25 + 0.93
}

/// PresentationWaterLevelForFog: the height the underwater fog is fed - the sea, or the camera's check point less
/// 0.65 when that is higher.
pub fn presentation_water_line_for_fog(ocean_y: f64, camera_y: f64) -> f64 {
    ocean_y.max(camera_y + 1.25 - 0.95 - FOG_CAMERA_CLEARANCE)
}

/// One frame's reads for [`SwimState::step`].
#[derive(Clone, Copy, Debug, Default)]
pub struct SwimInput {
    pub now: f64,
    pub ocean_y: f64,
    pub centre_y: f64,
    pub camera_y: f64,
    pub descend: bool,
    pub ascend: bool,
    pub on_shore: bool,
    pub grounded: bool,
    /// The column here is carved and deep enough to swim.
    pub usable_column_here: bool,
}

/// The frame's answers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SwimAnswer {
    pub in_water: bool,
    pub swimming: bool,
    pub head_submerged: bool,
    /// The presentation is under water: the underwater fog and sound.
    pub underwater: bool,
    pub on_shore: bool,
}

/// DeepWaterSwimState: the contact grace, the forge and the presentation's hysteresis. One per world.
#[derive(Clone, Debug, Default)]
pub struct SwimState {
    pub water_contact_until: f64,
    /// The host sets this while it forges the motor's water line.
    pub forged: bool,
    head_init: bool,
    presentation_underwater: bool,
    pub last: SwimAnswer,
}

impl SwimState {
    /// ResetHeadWaterState.
    pub fn reset_head(&mut self, underwater: bool) {
        self.presentation_underwater = underwater;
        self.head_init = false;
    }

    /// ClearOutdoorWaterState.
    pub fn clear(&mut self) {
        self.last = SwimAnswer::default();
        self.forged = false;
        self.reset_head(false);
    }

    /// IsPresentationUnderwater, with its hysteresis: under below 0.04 over the sea (or the head under), out once the
    /// camera stands 0.08 clear.
    pub fn presentation_underwater(&mut self, ocean_y: f64, camera_y: f64, centre_y: f64) -> bool {
        let flag = camera_y < ocean_y + CAMERA_ENTER_UNDERWATER_CLEARANCE || head_underwater(centre_y, ocean_y);
        if !self.head_init {
            self.presentation_underwater = flag;
            self.head_init = true;
        }
        if self.presentation_underwater {
            if !flag && camera_y > ocean_y + CAMERA_EXIT_UNDERWATER_CLEARANCE {
                self.presentation_underwater = false;
            }
        } else if flag {
            self.presentation_underwater = true;
        }
        self.presentation_underwater
    }

    /// HasRecentCenterWaterContact.
    pub fn recent_contact(&mut self, f: &SwimInput) -> bool {
        if !f.descend && f.on_shore {
            self.water_contact_until = 0.0;
            return false;
        }
        let allowance = if f.descend { DESCEND_WATER_CONTACT_ALLOWANCE } else { SWIM_EXIT_CLEARANCE };
        if swim_check_y(f.centre_y) <= f.ocean_y + allowance && f.usable_column_here {
            self.water_contact_until = f.now + WATER_CONTACT_GRACE_SECONDS;
            return true;
        }
        if !f.descend && f.grounded {
            self.water_contact_until = 0.0;
            return false;
        }
        f.now < self.water_contact_until
    }

    /// OutdoorSwimDriver.Update's decisions, in its order.
    pub fn step(&mut self, f: &SwimInput) -> SwimAnswer {
        let on_shore = !f.descend && f.on_shore;
        let contact = self.recent_contact(f) && !on_shore;
        let clearance = if self.forged { SWIM_EXIT_CLEARANCE } else { SWIM_ENTER_CLEARANCE };
        let at_depth = swim_check_y(f.centre_y) < f.ocean_y + clearance;
        let swimming = contact && (at_depth || f.descend || f.ascend);
        let underwater = contact && self.presentation_underwater(f.ocean_y, f.camera_y, f.centre_y);
        let head_submerged = contact && head_underwater(f.centre_y, f.ocean_y);
        if on_shore {
            self.reset_head(false);
        }
        self.last = SwimAnswer { in_water: contact, swimming, head_submerged, underwater, on_shore };
        self.last
    }
}

pub const UNDERWATER_VISION_DISTANCE_AT_DEFAULT: f64 = 95.0;
pub const MIN_UNDERWATER_VISION_DISTANCE: f64 = 22.0;
pub const MAX_UNDERWATER_VISION_DISTANCE: f64 = 360.0;
const UNDERWATER_FOG_DENSITY_MAX_AT_MIDPOINT: f64 = 0.014;
pub const NIGHT_UNDERWATER_FOG_TINT: [f64; 4] = [0.035, 0.065, 0.075, 1.0];
/// DFU's water fog, Color32(14, 25, 21, 255).
pub const DEFAULT_UNDERWATER_FOG_COLOR: [f64; 4] = [14.0 / 255.0, 25.0 / 255.0, 21.0 / 255.0, 1.0];
/// The daylight's power (lifts dawn and dusk; night stays 0).
pub const SEA_DAYLIGHT_GAMMA: f64 = 0.5;

/// Mathf.Lerp: t clamped.
fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

/// FogDistanceSliderToMultiplier: 0.25 .. 1 over the slider's first half, 1 .. 6 over its second.
pub fn fog_distance_slider_to_multiplier(v: f64) -> f64 {
    let n = v.clamp(0.0, 1.0);
    if n <= 0.5 {
        lerp(0.25, 1.0, n / 0.5)
    } else {
        lerp(1.0, 6.0, (n - 0.5) / 0.5)
    }
}

/// GetScaledSliderValue, in the C#'s floats.
pub fn scaled_slider_value(v: f64, value_at_midpoint: f64) -> f64 {
    ((v as f32).clamp(0.0, 1.0) * (value_at_midpoint / 0.5) as f32) as f64
}

/// UnderwaterVisionDistance.
pub fn underwater_vision_distance(fog_distance_slider: f64) -> f64 {
    (UNDERWATER_VISION_DISTANCE_AT_DEFAULT * fog_distance_slider_to_multiplier(fog_distance_slider))
        .clamp(MIN_UNDERWATER_VISION_DISTANCE, MAX_UNDERWATER_VISION_DISTANCE)
}

/// UnderwaterFogDensityMax.
pub fn underwater_fog_density_max(fog_strength_slider: f64, fog_distance_slider: f64) -> f64 {
    scaled_slider_value(fog_strength_slider, UNDERWATER_FOG_DENSITY_MAX_AT_MIDPOINT)
        / fog_distance_slider_to_multiplier(fog_distance_slider)
}

/// GetDaylightFactor: 0 at night, else the light curve with the weather's scale, clamped, to SEA_DAYLIGHT_GAMMA.
pub fn daylight_factor(night: bool, daylight_scale: f64, weather_scale: f64) -> f64 {
    if night {
        0.0
    } else {
        (daylight_scale * weather_scale).clamp(0.0, 1.0).powf(SEA_DAYLIGHT_GAMMA)
    }
}

/// GetUnderwaterFogColor: the water fog's colour, to the night tint by the daylight (alpha kept).
pub fn underwater_fog_color(daylight: f64, water_fog_color: [f64; 4]) -> [f64; 4] {
    let night =
        [NIGHT_UNDERWATER_FOG_TINT[0], NIGHT_UNDERWATER_FOG_TINT[1], NIGHT_UNDERWATER_FOG_TINT[2], water_fog_color[3]];
    std::array::from_fn(|k| lerp(night[k], water_fog_color[k], daylight))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_level_rounds_half_to_even_and_clamps() {
        assert_eq!(world_y_to_block_water_level(-0.0125), 0); // -y / 0.025 = 0.5: even 0
        assert_eq!(world_y_to_block_water_level(-0.0625), 2); // 2.5: even 2
        assert_eq!(world_y_to_block_water_level(1e6), -32768);
        assert_eq!(block_water_level_to_world_y(-40), 1.0);
    }

    #[test]
    fn the_presentation_holds_until_the_camera_is_clear() {
        let mut s = SwimState::default();
        assert!(s.presentation_underwater(0.0, -0.1, -2.0));
        // the camera at 0.05: over the enter line, under the exit line - still under
        assert!(s.presentation_underwater(0.0, 0.05, 0.0));
        assert!(!s.presentation_underwater(0.0, 0.09, 0.0));
    }

    #[test]
    fn a_swimmer_who_leaves_the_column_keeps_the_grace() {
        let mut s = SwimState::default();
        let f = SwimInput { now: 0.0, centre_y: -2.0, camera_y: -0.3, usable_column_here: true, ..Default::default() };
        let a = s.step(&f);
        assert!(a.in_water && a.swimming && a.underwater && a.head_submerged);
        let later = SwimInput { now: 1.0, usable_column_here: false, ..f };
        assert!(s.step(&later).in_water);
        let gone = SwimInput { now: 1.3, ..later };
        assert!(!s.step(&gone).in_water);
    }
}
