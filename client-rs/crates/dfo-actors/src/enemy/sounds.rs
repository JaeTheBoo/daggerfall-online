//! What a foe says (src/characters/enemy/enemySounds.js, DFU's EnemySounds.cs): the attract bark and move sounds on a
//! rolled delay, the attack grunt, the muted human classes, and the watch's halt call. The client plays these; the
//! rolls are the page's own stream, never shared with an outcome.

/// SPECIAL_ABILITY_BITS.acuteHearing: the career bit.
pub const ACUTE_HEARING_BIT: i64 = 1;
pub const ATTRACT_RADIUS: f64 = 16.0;
pub const MIN_ATTRACT_DELAY: f64 = 3.0;
pub const MAX_ATTRACT_DELAY: f64 = 9.0;
pub const MUTE_HUMAN_SOUNDS: bool = true;
pub const OCCLUDED_VOLUME_SCALE: f64 = 0.25;
pub const MOVE_SOUND_THRESHOLD: f64 = 0.8;
pub const ATTACK_SOUND_THRESHOLD: f64 = 0.5;
pub const COMPANION_ATTRACT_SCALE: f64 = 6.0;
pub const FOE_ATTRACT_SCALE: f64 = 2.5;
pub const HALT_GAP_S: f64 = 15.0;
pub const KNIGHT_CITY_WATCH: i64 = 146;

/// `isClassEnemyId(id)`: the 128 bit, on an Int32.
pub fn is_class_enemy_id(id: i64) -> bool {
    (id as i32) & 128 != 0
}

/// `acuteHearingMultiplier(playerEntity)`: `bits` the career's ability bitfield, `improved` the enchantments'
/// ImprovesTalents(AcuteHearing).
pub fn acute_hearing_multiplier(bits: i64, improved: bool) -> f64 {
    if (bits as i32 as i64) & ACUTE_HEARING_BIT == 0 {
        1.0
    } else if improved {
        1.5
    } else {
        1.25
    }
}

/// `attractStep(source, dt, companion)`: a monster's wait runs 2.5 times slower.
pub fn attract_step(mobile_type: Option<i64>, dt: f64, companion: bool) -> f64 {
    if companion || mobile_type.is_some_and(is_class_enemy_id) {
        dt
    } else {
        dt / FOE_ATTRACT_SCALE
    }
}

/// `ignoreHumanSounds(mobileType)`: every class but the watch is muted.
pub fn ignore_human_sounds(mobile_type: i64) -> bool {
    mobile_type != KNIGHT_CITY_WATCH && is_class_enemy_id(mobile_type) && MUTE_HUMAN_SOUNDS
}

/// `rollAttractDelay(rolls)`: whole seconds, 3 to 9.
pub fn roll_attract_delay(roll: f64) -> f64 {
    MIN_ATTRACT_DELAY + (roll * (MAX_ATTRACT_DELAY + 1.0 - MIN_ATTRACT_DELAY)).floor()
}

/// The base table's (move, bark, attack) sound clips of a kind (src/characters/enemy/enemyBasics.js): `None` for no row, a `None` clip
/// for a row without one.
pub fn sounds_of(mobile_type: i64) -> Option<(Option<i64>, Option<i64>, Option<i64>)> {
    let three = |b: i64| Some((Some(b), Some(b + 1), Some(b + 2)));
    match mobile_type {
        0..=20 => three(115 + 3 * mobile_type),
        21 => Some((Some(178), Some(179), Some(138))),
        22 => Some((Some(181), Some(182), Some(180))),
        23..=38 => three(183 + 3 * (mobile_type - 23)),
        39 => Some((None, None, None)),
        40 => three(216),
        41 | 42 => three(237 + 3 * (mobile_type - 41)),
        128..=145 => three(243),
        146 => Some((Some(243), Some(456), Some(245))),
        _ => None,
    }
}

/// A sound to play: its clip and volume.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sound {
    pub clip: i64,
    pub volume: f64,
}

/// `EnemySoundSource`: one foe's voice.
pub struct EnemySoundSource<R: FnMut() -> f64> {
    pub mobile_type: i64,
    rolls: R,
    pub muted: bool,
    pub volume_scale: f64,
    pub wait_counter: f64,
    pub wait_time: f64,
}

impl<R: FnMut() -> f64> EnemySoundSource<R> {
    /// A voice for `mobile_type`, its first wait rolled.
    pub fn new(mobile_type: i64, mut rolls: R) -> Self {
        let wait_time = roll_attract_delay(rolls());
        Self {
            mobile_type,
            rolls,
            muted: ignore_human_sounds(mobile_type),
            volume_scale: 1.0,
            wait_counter: 0.0,
            wait_time,
        }
    }

    /// `tick(dt, dist, isOccluded, { companion })`: the attract sound when its wait ran out in reach.
    pub fn tick(&mut self, dt: f64, dist: f64, occluded: &mut dyn FnMut() -> bool, companion: bool) -> Option<Sound> {
        self.wait_counter += if dt > 0.0 { dt } else { 0.0 };
        let in_radius = dist < ATTRACT_RADIUS;
        let wait = if companion { self.wait_time * COMPANION_ATTRACT_SCALE } else { self.wait_time };
        if !(self.wait_counter > wait) || !in_radius {
            return None;
        }
        let out = self.attract(occluded);
        self.wait_counter = 0.0;
        self.wait_time = roll_attract_delay((self.rolls)());
        out
    }

    fn attract(&mut self, occluded: &mut dyn FnMut() -> bool) -> Option<Sound> {
        if self.muted {
            return None;
        }
        self.volume_scale = if occluded() { OCCLUDED_VOLUME_SCALE } else { 1.0 };
        let (mv, bark, _) = sounds_of(self.mobile_type)?;
        let clip = if (self.rolls)() > MOVE_SOUND_THRESHOLD { mv } else { bark };
        Some(Sound { clip: clip?, volume: self.volume_scale })
    }

    /// `attack()`: the grunt half the time.
    pub fn attack(&mut self) -> Option<Sound> {
        if self.muted || !((self.rolls)() > ATTACK_SOUND_THRESHOLD) {
            return None;
        }
        let (_, _, clip) = sounds_of(self.mobile_type)?;
        Some(Sound { clip: clip?, volume: self.volume_scale })
    }
}

/// `WatchVoice`: the watch's "Halt!" at most once in HALT_GAP_S, from the nearest caller.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WatchVoice {
    pub since: f64,
}

impl Default for WatchVoice {
    fn default() -> Self {
        Self { since: f64::INFINITY }
    }
}

impl WatchVoice {
    /// `tick(dt, callers, { quiet })`: the index of the nearest caller (by `dists`) that calls now.
    pub fn tick(&mut self, dt: f64, dists: &[f64], quiet: bool) -> Option<usize> {
        self.since += if dt > 0.0 { dt } else { 0.0 };
        if quiet || dists.is_empty() || self.since < HALT_GAP_S {
            return None;
        }
        let mut near = 0;
        for (i, d) in dists.iter().enumerate() {
            if *d < dists[near] {
                near = i;
            }
        }
        self.since = 0.0;
        Some(near)
    }

    /// `end()`.
    pub fn end(&mut self) {
        self.since = f64::INFINITY;
    }
}
