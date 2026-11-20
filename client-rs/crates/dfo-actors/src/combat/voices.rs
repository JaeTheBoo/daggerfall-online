//! `src/combat/combatVoices.js`: the combat barks and pain cries by race and gender (SoundClips ids), the roll of a
//! foe's voice race and the heavy-damage test. The setting read and the audio play are the host's.

use crate::shared::jsmath;

/// `RACES` (`src/systems/races.js`).
pub mod races {
    pub const BRETON: i32 = 1;
    pub const REDGUARD: i32 = 2;
    pub const NORD: i32 = 3;
    pub const DARK_ELF: i32 = 4;
    pub const HIGH_ELF: i32 = 5;
    pub const WOOD_ELF: i32 = 6;
    pub const KHAJIIT: i32 = 7;
    pub const ARGONIAN: i32 = 8;
}
use races::*;

/// `ATTACK_VOICE_CHANCE`.
pub const ATTACK_VOICE_CHANCE: f64 = 20.0;
/// `PAIN_VOICE_CHANCE`.
pub const PAIN_VOICE_CHANCE: f64 = 40.0;

/// `rollVoiceRace(rolls)`: Breton..HighElf. One roll.
pub fn roll_voice_race(rolls: &mut dyn FnMut() -> f64) -> f64 {
    1.0 + jsmath::floor(rolls() * 5.0)
}

fn male_pain1(race: i32) -> Option<i32> {
    (BRETON..=ARGONIAN).contains(&race).then(|| 390 + 3 * (race - 1))
}

/// `raceGenderAttackSound(race, gender, rolls)`: the clip, -1 for none. `male` is `gender === 'male'`.
pub fn race_gender_attack_sound(race: i32, male: bool, rolls: &mut dyn FnMut() -> f64) -> i32 {
    if male {
        return male_pain1(race).unwrap_or(-1);
    }
    let pick2 =
        |rolls: &mut dyn FnMut() -> f64, a: i32, b: i32| if jsmath::floor(rolls() * 2.0) == 0.0 { a } else { b };
    match race {
        BRETON | REDGUARD | NORD => {
            let r = jsmath::floor(rolls() * 3.0);
            if r == 0.0 {
                43
            } else if r == 1.0 {
                44
            } else {
                53
            }
        }
        DARK_ELF | HIGH_ELF | WOOD_ELF => pick2(rolls, 55, 56),
        KHAJIIT => pick2(rolls, 61, 62),
        ARGONIAN => pick2(rolls, 425, 426),
        _ => -1,
    }
}

/// `raceGenderPainSound(race, gender, heavyDamage, rolls)`.
pub fn race_gender_pain_sound(race: i32, male: bool, heavy: bool, rolls: &mut dyn FnMut() -> f64) -> i32 {
    if male {
        return male_pain1(race).map_or(-1, |p| p + 1);
    }
    match race {
        WOOD_ELF | KHAJIIT => {
            if heavy {
                59
            } else {
                58
            }
        }
        BRETON | REDGUARD | NORD | DARK_ELF | HIGH_ELF | ARGONIAN => {
            if heavy {
                50
            } else if jsmath::floor(rolls() * 2.0) == 0.0 {
                46
            } else {
                52
            }
        }
        _ => -1,
    }
}

/// A voice to play: the clip (-1 = none) and the pitch lift (0..0.3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Voice {
    pub clip: i32,
    pub pitch_lift: f64,
}

/// `combatVoice({ race, gender, isAttack, heavyDamage, rolls })`: a foe's voice; a male High Elf speaks as a Wood Elf.
pub fn combat_voice(race: i32, male: bool, is_attack: bool, heavy: bool, rolls: &mut dyn FnMut() -> f64) -> Voice {
    let r = if male && race == HIGH_ELF { WOOD_ELF } else { race };
    player_voice(r, male, is_attack, heavy, rolls)
}

/// `playerVoice(...)`: the same tables with no NPC swap.
pub fn player_voice(race: i32, male: bool, is_attack: bool, heavy: bool, rolls: &mut dyn FnMut() -> f64) -> Voice {
    let clip = if is_attack {
        race_gender_attack_sound(race, male, rolls)
    } else {
        race_gender_pain_sound(race, male, heavy, rolls)
    };
    Voice { clip, pitch_lift: rolls() * 0.3 }
}

/// `isHeavyDamage(damage, maxHealth)`: a quarter of max health or more.
pub fn is_heavy_damage(damage: f64, max_health: f64) -> bool {
    damage >= (max_health / 4.0).trunc()
}
