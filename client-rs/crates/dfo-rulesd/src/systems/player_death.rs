//! `src/systems/playerDeath.js` (DFU PlayerDeath.cs): the death's cry and its sinking eye, frame by frame. The host
//! plays the sound, runs the reset (the video and the menu) when `tick` says so, and fades the screen by `fade`.

pub const DEATH_FALL_SPEED: f64 = 2.5;
pub const DEATH_TIME_BEFORE_RESET: f64 = 3.0;
pub const DEATH_FADE_DURATION: f64 = 2.0;
/// `SOUND.WoodElfMalePain1`: classic's one death cry.
pub const CLASSIC_PLAYER_DEATH_SOUND: i64 = 405;
/// `src/player/motor.js` EYE_HEIGHT and CAPSULE_HEIGHT.
pub const EYE_HEIGHT: f64 = 1.7;
pub const CAPSULE_HEIGHT: f64 = 1.8;

/// GetRaceGenderPain3Sound's eight arms, by Races (1 Breton .. 8 Argonian): male, female.
const PAIN3: [(i64, [i64; 2]); 8] = [
    (1, [392, 45]),
    (2, [395, 48]),
    (3, [398, 51]),
    (4, [401, 54]),
    (5, [404, 57]),
    (6, [407, 60]),
    (7, [410, 424]),
    (8, [42, 427]),
];

/// `raceGenderPain3Sound(race, gender)`: -1 for a race outside the eight.
pub fn race_gender_pain3_sound(race: f64, gender: &str) -> i64 {
    PAIN3.iter().find(|(r, _)| *r as f64 == race).map_or(-1, |(_, s)| s[usize::from(gender != "male")])
}

/// `playerDeathSound(race, gender, voices)`: the race's cry with combat voices on, else classic's.
pub fn player_death_sound(race: f64, gender: &str, voices: bool) -> i64 {
    if !voices {
        return CLASSIC_PLAYER_DEATH_SOUND;
    }
    let clip = race_gender_pain3_sound(race, gender);
    if clip >= 0 {
        clip
    } else {
        CLASSIC_PLAYER_DEATH_SOUND
    }
}

/// `deathCameraTarget(capsuleHeight)`: a quarter of the capsule below the feet.
pub fn death_camera_target(capsule_height: f64) -> f64 {
    capsule_height - capsule_height * 1.25
}

/// `PlayerDeathSequence`.
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerDeathSequence {
    pub start_camera_height: f64,
    pub target_camera_height: f64,
    pub current_camera_height: f64,
    pub elapsed: f64,
    pub reset: bool,
    /// The cry to play as it begins.
    pub death_sound: i64,
}

impl PlayerDeathSequence {
    /// `race` None for classic's cry; `voices` the CombatVoices setting at the death.
    pub fn new(eye_height: f64, capsule_height: f64, race: Option<(f64, &str)>, voices: bool) -> Self {
        PlayerDeathSequence {
            start_camera_height: eye_height,
            target_camera_height: death_camera_target(capsule_height),
            current_camera_height: eye_height,
            elapsed: 0.0,
            reset: false,
            death_sound: race.map_or(CLASSIC_PLAYER_DEATH_SOUND, |(r, g)| player_death_sound(r, g, voices)),
        }
    }

    /// One frame; true on the frame the host's reset is due.
    pub fn tick(&mut self, dt: f64) -> bool {
        if self.reset {
            return false;
        }
        self.elapsed += dt;
        if self.current_camera_height > self.target_camera_height {
            self.current_camera_height -= DEATH_FALL_SPEED * dt;
            if self.current_camera_height < self.target_camera_height {
                self.current_camera_height = self.target_camera_height;
            }
        }
        if self.elapsed > DEATH_TIME_BEFORE_RESET {
            self.reset = true;
            return true;
        }
        false
    }

    /// How far the eye has sunk.
    pub fn drop(&self) -> f64 {
        self.start_camera_height - self.current_camera_height
    }

    /// FadeHUDToBlack's 0..1.
    pub fn fade(&self) -> f64 {
        dfo_items::js::min(1.0, self.elapsed / DEATH_FADE_DURATION)
    }
}
