//! The riding sprite and its sound (src/systems/riding.js, DFU TransportManager.cs Update): which art and loop a
//! mode takes, where the horse's head or the cart's shafts sit on screen, and the four-frame trot with its clop,
//! fade-out and neighs.
//!
//! shortcut: loadRidingArt (the CFA frames dyed by src/systems/horse/horseCoats.js recolorHorse) is not ported; port it with
//! the horse coats.

pub const HORSE_TEXTURE: &str = "MRED00I0.CFA";
pub const CART_TEXTURE: &str = "MRED01I0.CFA";
pub const ANIM_FRAME_TIME: f64 = 0.125;
pub const WALK_FRAME_TIME: f64 = 2.0 * ANIM_FRAME_TIME;
pub const RIDING_VOLUME_SCALE: f64 = 0.6;
pub const SCALE_FACTOR_X: f64 = 0.8;
pub const NATIVE_SCREEN_HEIGHT: f64 = 200.0;
pub const STOP_RIDING_DELAY: f64 = 0.2;

pub const SOUND_NEIGH: &str = "AnimalHorse";
pub const SOUND_HORSE_SLOW: &str = "HorseClop";
pub const SOUND_HORSE_FAST: &str = "HorseClop2";
pub const SOUND_CART: &str = "HorseAndCart";

/// src/systems/transport.js TRANSPORT_MODES.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RideMode {
    Foot,
    Horse,
    Cart,
    Ship,
    Dragon,
}

impl RideMode {
    /// isHorseRide: hooves under the player.
    pub fn is_horse_ride(self) -> bool {
        matches!(self, RideMode::Horse | RideMode::Cart)
    }
}

pub fn riding_texture_name(mode: RideMode) -> &'static str {
    if mode == RideMode::Cart {
        CART_TEXTURE
    } else {
        HORSE_TEXTURE
    }
}

pub fn riding_loop_clip(mode: RideMode) -> &'static str {
    if mode == RideMode::Cart {
        SOUND_CART
    } else {
        SOUND_HORSE_FAST
    }
}

pub fn next_neigh_delay(roll: f64) -> f64 {
    2.0 + (roll * 38.0).floor()
}
pub fn mount_neigh_delay(roll: f64) -> f64 {
    1.0 + (roll * 4.0).floor()
}

/// The sprite's screen rect [x, y, w, h], bottom-centred over the HUD, as classic's 320x200 scaled.
pub fn riding_rect(canvas: [f64; 2], art: [f64; 2], hud_offset: f64) -> [f64; 4] {
    let scale_y = canvas[1] / NATIVE_SCREEN_HEIGHT;
    let scale_x = scale_y * SCALE_FACTOR_X;
    let (w, h) = (art[0] * scale_x, art[1] * scale_y);
    [canvas[0] / 2.0 - w / 2.0, canvas[1] - h - hud_offset, w, h]
}

/// What the player's motion is this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RideInput {
    pub mode: RideMode,
    pub standing_still: bool,
    pub grounded: bool,
    pub paused: bool,
    pub moving_less_than_half_speed: bool,
    pub running: bool,
    pub walking: bool,
    pub sound_volume: f64,
}

impl Default for RideInput {
    fn default() -> Self {
        RideInput {
            mode: RideMode::Foot,
            standing_still: false,
            grounded: true,
            paused: false,
            moving_less_than_half_speed: true,
            running: false,
            walking: false,
            sound_volume: 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RideFrame {
    pub frame: u8,
    pub clip: Option<&'static str>,
    pub playing: bool,
    pub volume: f64,
    pub pitch: f64,
    pub neigh: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RidingAnimator {
    frame_index: u8,
    /// 0 is DFU's "not started".
    last_frame_time: f64,
    now: f64,
    neigh_time: f64,
    was_moving_less_than_half_speed: bool,
    stop_at: Option<f64>,
    playing: bool,
    clip: Option<&'static str>,
}

impl Default for RidingAnimator {
    fn default() -> Self {
        RidingAnimator {
            frame_index: 0,
            last_frame_time: 0.0,
            now: 0.0,
            neigh_time: 0.0,
            was_moving_less_than_half_speed: true,
            stop_at: None,
            playing: false,
            clip: None,
        }
    }
}

impl RidingAnimator {
    /// Mounting: the trot restarts and a neigh comes in 1..4 s.
    pub fn mount(&mut self, mode: RideMode, roll: f64) {
        self.frame_index = 0;
        self.last_frame_time = 0.0;
        self.playing = false;
        self.stop_at = None;
        self.clip = Some(riding_loop_clip(mode));
        self.neigh_time = self.now + mount_neigh_delay(roll);
    }

    /// One frame; `rolls` is asked only when a neigh is due.
    pub fn update(&mut self, dt: f64, i: &RideInput, mut rolls: impl FnMut() -> f64) -> RideFrame {
        self.now += dt;
        if !i.mode.is_horse_ride() {
            return RideFrame { frame: 0, clip: self.clip, playing: false, volume: 0.0, pitch: 1.0, neigh: false };
        }
        if i.standing_still || !i.grounded || i.paused {
            self.last_frame_time = 0.0;
            self.frame_index = 0;
            if self.stop_at.is_none() && self.playing {
                self.stop_at = Some(self.now + STOP_RIDING_DELAY);
            }
            if self.stop_at.is_some_and(|s| self.now >= s) {
                self.playing = false;
                self.stop_at = None;
            }
        } else {
            let step = if i.walking { WALK_FRAME_TIME } else { ANIM_FRAME_TIME };
            if self.last_frame_time == 0.0 {
                self.last_frame_time = self.now;
            } else if self.now > self.last_frame_time + step {
                self.last_frame_time = self.now;
                self.frame_index = if self.frame_index == 3 { 0 } else { self.frame_index + 1 };
            }
            if i.mode == RideMode::Horse {
                self.stop_at = None;
                if i.walking || (!self.was_moving_less_than_half_speed && i.moving_less_than_half_speed) {
                    self.was_moving_less_than_half_speed = true;
                    self.clip = Some(SOUND_HORSE_SLOW);
                } else if self.was_moving_less_than_half_speed && !i.moving_less_than_half_speed {
                    self.was_moving_less_than_half_speed = false;
                    self.clip = Some(SOUND_HORSE_FAST);
                }
            }
            self.playing = true;
        }
        let slow = i.moving_less_than_half_speed || i.walking;
        let volume = (if slow { RIDING_VOLUME_SCALE * 0.5 } else { RIDING_VOLUME_SCALE }) * i.sound_volume;
        let pitch = if i.running { 1.2 } else { 1.0 };
        let mut neigh = false;
        if self.neigh_time < self.now {
            neigh = true;
            self.neigh_time = self.now + next_neigh_delay(rolls());
        }
        RideFrame { frame: self.frame_index, clip: self.clip, playing: self.playing, volume, pitch, neigh }
    }
}
