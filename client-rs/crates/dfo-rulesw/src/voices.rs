//! src/scenes/hostCombat.js, the combat voices: a foe's attack cry and pain (`enemyAttackVoice`, `enemyPainVoice`,
//! `enemyHeavyPainVoice`, its gender and its once-rolled race), the play from its chest (`playFoeVoice`), and the
//! player's grunt, climbing strain and pain cry (`playerAttackGrunt`, `playerClimbStrain`, `playerPainVoice`,
//! `playPlayerVoice`).
//!
//! The clip tables are dfo-actors' (`combat::voices`); the vampire's grunt and the beast's silence are dfo-powers'
//! (`forms::vampirism`, `forms::scenes`). `combatVoicesEnabled()` (the Enhancements' CombatVoices switch) is the
//! host's `voices_on`.

use dfo_actors::combat::voices::{
    combat_voice, is_heavy_damage, player_voice, roll_voice_race, Voice, ATTACK_VOICE_CHANCE, PAIN_VOICE_CHANCE,
};
use dfo_actors::enemy::sounds::KNIGHT_CITY_WATCH;
use dfo_combat::damage::dice100;
use dfo_powers::forms::scenes::suppress_optional_combat_voices;
use dfo_powers::forms::vampirism::vampire_attack_voice;
use dfo_powers::forms::FormsEntity;

use crate::Play3d;

/// A mobile's gender as the voices read it (`f.gender`: `'male'`, `'female'`, or none for a monster).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Gender {
    Male,
    Female,
    #[default]
    Unspecified,
}

/// The foe the voices read: its entity's `isClass` and `maxHealth`, its `gender`, `mobileType`, and the race its
/// first voice rolled (`voiceRace`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VoiceFoe {
    pub is_class: bool,
    pub max_health: Option<f64>,
    pub gender: Gender,
    pub mobile_type: i64,
    pub voice_race: Option<i32>,
}

impl VoiceFoe {
    /// `foeVoiceGender`: female, but the city watch's knight is always male.
    fn male(&self) -> bool {
        !(self.gender == Gender::Female && self.mobile_type != KNIGHT_CITY_WATCH)
    }

    /// `foeVoiceRace`: rolled once, at the first voice, and kept.
    fn race(&mut self, rolls: &mut dyn FnMut() -> f64) -> i32 {
        *self.voice_race.get_or_insert_with(|| roll_voice_race(rolls) as i32)
    }
}

/// `enemyAttackVoice(f, rolls)` (EnemyAttack.cs:217-226): a class foe's cry at its melee damage frame, one in five.
pub fn enemy_attack_voice(f: &mut VoiceFoe, voices_on: bool, rolls: &mut dyn FnMut() -> f64) -> Option<Voice> {
    if !voices_on || !f.is_class {
        return None;
    }
    if !dice100(ATTACK_VOICE_CHANCE, rolls()) {
        return None;
    }
    let race = f.race(rolls);
    Some(combat_voice(race, f.male(), true, false, rolls))
}

/// `enemyHeavyPainVoice(f, rolls)` (EnemySounds.cs:158-177, called directly): the heavy pain cry with no switch and no
/// dice, monsters too. Its own gender pick: male only for a male or the city watch.
pub fn enemy_heavy_pain_voice(f: &mut VoiceFoe, rolls: &mut dyn FnMut() -> f64) -> Voice {
    let male = f.gender == Gender::Male || f.mobile_type == KNIGHT_CITY_WATCH;
    let race = f.race(rolls);
    combat_voice(race, male, false, true, rolls)
}

/// `enemyPainVoice(f, damage, rolls)` (WeaponManager.cs:597-607): a class foe's pain when struck, two in five; heavy at
/// a quarter of its most health.
pub fn enemy_pain_voice(
    f: &mut VoiceFoe,
    damage: f64,
    voices_on: bool,
    rolls: &mut dyn FnMut() -> f64,
) -> Option<Voice> {
    if !voices_on || !f.is_class || damage <= 0.0 {
        return None;
    }
    if !dice100(PAIN_VOICE_CHANCE, rolls()) {
        return None;
    }
    let race = f.race(rolls);
    let heavy = is_heavy_damage(damage, f.max_health.unwrap_or(0.0));
    Some(combat_voice(race, f.male(), false, heavy, rolls))
}

/// `playFoeVoice(audio, foe, voice, volume)`: a voice that has a clip plays from the foe's chest (0.9 above its
/// feet), pitch lifted; `volume` is asked only then.
pub fn play_foe_voice(feet: [f64; 3], voice: Option<Voice>, volume: impl FnOnce() -> f64) -> Option<Play3d> {
    let v = voice.filter(|v| v.clip >= 0)?;
    Some(Play3d {
        clip: i64::from(v.clip),
        at: [feet[0], feet[1] + 0.9, feet[2]],
        volume: volume(),
        max_distance: 16.0,
        linear: false,
        pitch: Some(1.0 + v.pitch_lift),
    })
}

/// The player as the voices read them: the forms entity (its curse and `female`) and its race's id (`RACES[race]`,
/// `None` reads Breton).
pub struct VoicePlayer<'a> {
    pub entity: &'a FormsEntity,
    pub race: Option<i32>,
}

impl VoicePlayer<'_> {
    fn race(&self) -> i32 {
        self.race.unwrap_or(1)
    }
    fn male(&self) -> bool {
        !self.entity.female
    }
    /// The grunt's clip: a vampire's own, at the source's pitch, else the race's (PlayAttackVoice).
    fn grunt(&self, rolls: &mut dyn FnMut() -> f64) -> Voice {
        if let Some(c) = vampire_attack_voice(self.entity, rolls) {
            return Voice { clip: c as i32, pitch_lift: 0.0 };
        }
        player_voice(self.race(), self.male(), true, false, rolls)
    }
}

/// `playerAttackGrunt(playerEntity, isBow, rolls)` (WeaponManager.cs:385-389): one swing in five, never a bow's, never
/// in a beast's form.
pub fn player_attack_grunt(
    p: &VoicePlayer,
    voices_on: bool,
    is_bow: bool,
    rolls: &mut dyn FnMut() -> f64,
) -> Option<Voice> {
    if !voices_on || suppress_optional_combat_voices(p.entity) || is_bow {
        return None;
    }
    if !dice100(ATTACK_VOICE_CHANCE, rolls()) {
        return None;
    }
    Some(p.grunt(rolls))
}

/// `playerClimbStrain(playerEntity, rolls)`: a hard climb's effort in the grunt's voice, on the grunt's gates (no dice:
/// when is the climb's).
pub fn player_climb_strain(p: &VoicePlayer, voices_on: bool, rolls: &mut dyn FnMut() -> f64) -> Option<Voice> {
    if !voices_on || suppress_optional_combat_voices(p.entity) {
        return None;
    }
    Some(p.grunt(rolls))
}

/// `playerPainVoice(playerEntity, damage, rolls)` (PlayerFootsteps.RemoveHealth): two hits in five cry out, heavy at a
/// quarter of the most health (`maxHealth`).
pub fn player_pain_voice(
    p: &VoicePlayer,
    voices_on: bool,
    damage: f64,
    rolls: &mut dyn FnMut() -> f64,
) -> Option<Voice> {
    if !voices_on || suppress_optional_combat_voices(p.entity) || !(damage > 0.0) {
        return None;
    }
    if !dice100(PAIN_VOICE_CHANCE, rolls()) {
        return None;
    }
    let heavy = is_heavy_damage(damage, p.entity.max_health.unwrap_or(0.0));
    Some(player_voice(p.race(), p.male(), false, heavy, rolls))
}

/// `playPlayerVoice(audio, voice)`: one shot at the listener, `(clip, volume, rate)` with the rate `1 + pitchLift`.
pub fn play_player_voice(voice: Option<Voice>) -> Option<(i32, f64, f64)> {
    let v = voice.filter(|v| v.clip >= 0)?;
    Some((v.clip, 1.0, 1.0 + v.pitch_lift))
}
