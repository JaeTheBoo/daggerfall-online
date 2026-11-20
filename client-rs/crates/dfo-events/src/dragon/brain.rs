//! The dragon fight's numbers the client reads (`src/net/dragon/dragonBrain.js`): its beats, its reaches, its modes,
//! its blows and their shapes. The brain's own step loop, its shares and who earned it run on the server.

pub const DRAGON_TICK_MS: f64 = 250.0;
pub const DRAGON_STEP_MAX_MS: f64 = 1000.0;
pub const DRAGON_HP_SEND_MS: f64 = 250.0;
pub const DRAGON_STATE_SEND_MS: f64 = 5000.0;
pub const DRAGON_CHECKPOINT_MS: f64 = 2000.0;
pub const DRAGON_ENGAGE_R: f64 = 300.0;
pub const DRAGON_SHOT_R: f64 = 220.0;
pub const DRAGON_STAND_R: f64 = 150.0;
pub const DRAGON_ADMIT_R: f64 = 600.0;
pub const DRAGON_FAN_R: f64 = 4000.0;
pub const DRAGON_FIGHTERS_MAX: f64 = 128.0;
pub const DRAGON_OPENING_MS: f64 = 6000.0;
pub const DRAGON_SHIELD_MS: f64 = 3000.0;
pub const GROUNDED_MS: f64 = 12_000.0;
pub const GROUNDED_MS_P3: f64 = 16_000.0;
pub const GROUNDED_X: f64 = 1.3;
/// The most pending blows a state names, and how long a blow is kept past its landing (ms).
pub const DRAGON_BLOWS_KEPT: usize = 12;
pub const BLOW_KEEP_MS: f64 = 3000.0;
/// The modes: in the air, on the ground.
pub const DRAGON_MODE_AIR: f64 = 0.0;
pub const DRAGON_MODE_GROUND: f64 = 1.0;

/// A blow, by id (the wire's `a`): its key, wind-up (ms), share of the struck player's health, element, whether it is
/// thrown aloft, the first phase it comes in, and its weight in the draw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DragonBlow {
    pub id: u8,
    pub key: &'static str,
    pub wu: f64,
    pub p: f64,
    pub el: Option<&'static str>,
    pub air: bool,
    pub ph: u8,
    pub w: f64,
}
// One row of the JS table, in its column order.
#[allow(clippy::too_many_arguments)]
const fn blow(
    id: u8,
    key: &'static str,
    wu: f64,
    p: f64,
    el: Option<&'static str>,
    air: bool,
    ph: u8,
    w: f64,
) -> DragonBlow {
    DragonBlow { id, key, wu, p, el, air, ph, w }
}
/// `DRAGON_BLOWS`.
pub const DRAGON_BLOWS: [DragonBlow; 9] = [
    blow(0, "strafe", 1600.0, 0.25, Some("shock"), true, 1, 3.0),
    blow(1, "volley", 2000.0, 0.22, Some("shock"), true, 1, 3.0),
    blow(2, "breath", 1800.0, 0.3, Some("fire"), true, 1, 2.0),
    blow(3, "crash", 2200.0, 0.35, None, true, 1, 0.0),
    blow(4, "claw", 1300.0, 0.3, None, false, 1, 0.0),
    blow(5, "tail", 1400.0, 0.25, None, false, 1, 0.0),
    blow(6, "gust", 2100.0, 0.2, None, false, 1, 0.0),
    blow(7, "vent", 2400.0, 0.4, Some("fire"), true, 2, 3.0),
    blow(8, "rain", 2200.0, 0.25, None, true, 3, 3.0),
];
/// `DRAGON_BLOW[key]`.
pub fn dragon_blow(key: &str) -> Option<&'static DragonBlow> {
    DRAGON_BLOWS.iter().find(|b| b.key == key)
}
pub const STRAFE_HALF_LEN: f64 = 35.0;
pub const STRAFE_W: f64 = 6.0;
pub const STRAFE_ALT: f64 = 8.0;
pub const STRAFE_RUN_MS: f64 = 1200.0;
pub const VOLLEY_R: f64 = 4.0;
pub const VOLLEY_MAX: f64 = 5.0;
pub const BREATH_R: f64 = 20.0;
pub const BREATH_ARC: f64 = 70.0;
pub const BREATH_HOVER_M: f64 = 12.0;
pub const BREATH_ALT: f64 = 14.0;
pub const CRASH_R: f64 = 9.0;
pub const CLAW_R: f64 = 9.0;
pub const CLAW_ARC: f64 = 110.0;
pub const TAIL_R: f64 = 10.0;
pub const TAIL_ARC: f64 = 150.0;
pub const GUST_R: f64 = 11.0;
pub const GUST_CLIMB_MS: f64 = 2500.0;
pub const VENT_SAFE_R: f64 = 6.0;
pub const VENT_R: f64 = 32.0;
pub const VENT_ALT: f64 = 20.0;
pub const RAIN_DISCS: f64 = 8.0;
pub const RAIN_SPREAD_M: f64 = 15.0;
