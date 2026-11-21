//! src/scenes/hostCombat.js, a blow landing: one foe's blow on another foe (`applyDamageToNonPlayer`, EnemyAttack.cs
//! :303-392), what a blow on a wind-up sounds and looks like (`windupFeedback`) and the word my blow raises on it
//! (`windupTag`), whether a foe's swing reaches (`foeMeleeReaches`), and what a telegraphed landing does to the player
//! (`landBlowEffect`, `playerBlowFrame`).
//!
//! The damage roll is the host's (combat/formulas.js calculateAttackDamage, with its poison and break-line seams);
//! the health write and the death are the target pool's `damageFoe`, so a foe killed by a foe runs the same death
//! chain. This module answers what the landing plays and writes; [`Landed`] says what the host applies.

use dfo_actors::ai::foe_blows::BLOW_VERDICT_LIFE;
use dfo_actors::enemy::sounds::{is_class_enemy_id, sounds_of, KNIGHT_CITY_WATCH};
use dfo_audio::clips::{hit_sound_for, ENEMY_HIT_VOLUME};
use dfo_combat::damage::rules::{
    enemy_knockback_applies, enemy_weight_classic_units, melee_hit_connects, weapon_knockback_speed, MELEE_HIT_YAW_DEG,
};
use dfo_rulesd::ai::enemy_motor::{within_yaw, EnemyAi};
use dfo_rulesd::ai::tactics_brain::{Key, TacticsBrain};
use dfo_rulesm::served_swings::{zero_damage_hit_sound, SoundAt};
use dfo_sysa::blow_effects::{blow_effect_of, BlowEffect};

use crate::voices::{enemy_pain_voice, VoiceFoe};
use crate::Play3d;

/// `PARRY_1` (SoundClips.Parry1) and the nine parry clips after it.
pub const PARRY_1: i64 = 428;
pub const PARRY_SOUND_COUNT: f64 = 9.0;
/// `PARRY_VOLUME` (EnemySounds.cs:139): the parry ring's volume.
pub const PARRY_VOLUME: f64 = 1.1;
/// SoundClips.Hit2.
pub const HIT2: i64 = 109;

/// The kinds whose blows ring a parry when they do nothing (`ENEMY_BASICS[id].parrySounds`).
const PARRY_KINDS: [i64; 28] = [
    7, 8, 12, 15, 21, 24, 25, 26, 27, 31, 36, 38, 129, 130, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144,
    145, 146,
];

/// `ENEMY_BASICS[mobileType].parrySounds`.
pub fn parry_sounds(mobile_type: i64) -> bool {
    PARRY_KINDS.contains(&mobile_type)
}

/// `bloodCentre(feet, height)`: five eighths up the body.
pub fn blood_centre(feet: [f64; 3], height: f64) -> [f64; 3] {
    [feet[0], feet[1] + height / 2.0 + height / 8.0, feet[2]]
}

fn heard(clip: i64, at: [f64; 3], volume: f64, pitch: Option<f64>) -> Play3d {
    Play3d { clip, at, volume, max_distance: 16.0, linear: false, pitch }
}

/// The striking weapon as the landing reads it: none at all, held (`weapon` truthy; Hand Wraps are held), armed (held
/// and not Hand Wraps: a weapon's hit clips), and its swing clip (soundClips.js swingSoundFor).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StrikeWeapon {
    pub held: bool,
    pub armed: bool,
    pub swing_clip: i32,
}

/// The striking foe.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Striker {
    pub is_class: bool,
    /// Its feet (`attacker.ai?.feet`): where its miss rings and where the struck foe turns.
    pub feet: Option<[f64; 3]>,
}

/// The struck foe: its motor (feet, height, knockback), the brain's word that it is winding up
/// (`windupHolds(target.ai)`), and its entity's reads.
pub struct Struck<'a> {
    pub ai: Option<&'a mut EnemyAi>,
    pub windup_holds: bool,
    pub staff_boss: bool,
    pub is_class: bool,
    pub female: bool,
    /// `basics.weight` (`None`: no row).
    pub basics_weight: Option<f64>,
    /// `totalWeight(items)`, kg.
    pub items_kg: f64,
    pub blood_index: Option<f64>,
    pub parry_sounds: bool,
    pub voice: VoiceFoe,
}

/// The blood a landing shows (`hitEffects.showBloodSplash(index, at, null, bloodHit(damage, target))`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blood {
    pub index: f64,
    pub at: [f64; 3],
    pub damage: f64,
}

/// What a foe-on-foe landing did, for the host to apply in this order: the attacker's normal-power concealment
/// breaks (`break_concealment`), `plays` and `blood` go out, the target pool's `damageFoe(target, damage)` runs, and
/// the target turns on the attacker (`makeEnemyHostileToAttacker(attacker, hostile_at)`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Landed {
    pub damage: f64,
    pub break_concealment: bool,
    pub plays: Vec<Play3d>,
    pub blood: Option<Blood>,
    pub hostile_at: Option<[f64; 3]>,
}

/// `applyDamageToNonPlayer(attacker, target, opts)` after the damage roll: `damage` the formula's (0 a miss).
/// `voices_on` is CombatVoices; `rolls` the pool's dice (the pain voice, the parry); `unity` Math.random (the hit clip).
/// `direction` the shove's (`None` keeps the target's own).
#[allow(clippy::too_many_arguments)]
pub fn apply_damage_to_non_player(
    damage: f64,
    attacker: Striker,
    target: &mut Struck,
    weapon: StrikeWeapon,
    direction: Option<[f64; 3]>,
    bow_attack: bool,
    voices_on: bool,
    rolls: &mut dyn FnMut() -> f64,
    unity: &mut dyn FnMut() -> f64,
) -> Landed {
    let mut out = Landed { damage, break_concealment: damage > 0.0, ..Default::default() };
    let at = target.ai.as_ref().map_or([0.0; 3], |a| a.feet);
    let height = target.ai.as_ref().map_or(1.8, |a| a.height);
    let mid = [at[0], at[1] + height / 2.0, at[2]];
    if damage > 0.0 {
        out.plays.push(heard(i64::from(hit_sound_for(weapon.armed, unity())), at, ENEMY_HIT_VOLUME, None));
        out.blood = Some(Blood { index: target.blood_index.unwrap_or(0.0), at: blood_centre(at, height), damage });
        let w_basics = target.basics_weight.unwrap_or(f64::NAN);
        if let Some(ai) = target.ai.as_deref_mut() {
            if !target.staff_boss
                && !target.windup_holds
                && enemy_knockback_applies(ai.knockback_speed, attacker.is_class, w_basics)
            {
                let w = enemy_weight_classic_units(
                    target.is_class,
                    target.female,
                    target.basics_weight.unwrap_or(0.0),
                    target.items_kg,
                );
                if w > 0.0 {
                    ai.knockback_speed = weapon_knockback_speed(damage, w);
                    ai.knockback_dir = direction.or(ai.knockback_dir);
                }
            }
        }
        if let Some(v) = enemy_pain_voice(&mut target.voice, damage, voices_on, rolls).filter(|v| v.clip >= 0) {
            out.plays.push(heard(i64::from(v.clip), mid, 1.0, None));
        }
    } else {
        let roll = rolls();
        if let Some((sound, z)) =
            zero_damage_hit_sound(weapon.held, weapon.swing_clip, bow_attack, target.parry_sounds, roll)
        {
            let parry = z == SoundAt::Enemy;
            let where_ = if parry { at } else { attacker.feet.unwrap_or(at) };
            out.plays.push(heard(i64::from(sound), where_, if parry { PARRY_VOLUME } else { 1.0 }, None));
        }
    }
    out.hostile_at = attacker.feet;
    out
}

/// A blow's word on a wind-up (ai/tactics.js windupStruck): it held, broke, or staggered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    Hold,
    Break,
    Stagger,
}

impl Word {
    /// The brain's spelling (`'hold'`, `'break'`, `'stagger'`).
    pub fn parse(s: &str) -> Option<Word> {
        match s {
            "hold" => Some(Word::Hold),
            "break" => Some(Word::Break),
            "stagger" => Some(Word::Stagger),
            _ => None,
        }
    }
}

/// What a blow on a wind-up shows besides its sounds: the clang spark at the chest (its scale) and the camera's kick.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Feedback {
    pub plays: Vec<Play3d>,
    /// `hitEffects.showMissEffect('clang', at, { scale: 2.5 })`.
    pub clang: Option<[f64; 3]>,
    /// `shake(0.6)`: the host shakes only for the player's own blow.
    pub shake: Option<f64>,
}

/// `windupFeedback(word, f, fx)`: a stagger's clang, Hit2 and the kind's bark low (a person's voice stays DFU's: only
/// the living watch speaks) and a small kick; a hold's parry ring for a kind that parries with sound. `quiet_voice`
/// is `f.quietVoice`. `feet`/`height` are the foe's motor's (`None`: no motor, nothing shows).
pub fn windup_feedback(
    word: Option<Word>,
    mobile_type: i64,
    quiet_voice: bool,
    body: Option<([f64; 3], f64)>,
    rolls: &mut dyn FnMut() -> f64,
) -> Feedback {
    let mut out = Feedback::default();
    let (Some(word), Some((feet, height))) = (word, body) else { return out };
    let at = blood_centre(feet, height);
    match word {
        Word::Stagger => {
            out.clang = Some(at);
            out.plays.push(heard(HIT2, at, 1.0, None));
            let bark = sounds_of(mobile_type).and_then(|s| s.1);
            let voiced = !is_class_enemy_id(mobile_type) || (mobile_type == KNIGHT_CITY_WATCH && !quiet_voice);
            if let Some(bark) = bark.filter(|_| voiced) {
                out.plays.push(heard(bark, at, 1.0, Some(0.7)));
            }
            out.shake = Some(0.6);
        }
        Word::Hold if parry_sounds(mobile_type) => {
            let clip = PARRY_1 + (rolls() * PARRY_SOUND_COUNT).floor() as i64;
            out.plays.push(heard(clip, at, PARRY_VOLUME, None));
        }
        _ => {}
    }
    out
}

/// The words my blow on a telegraphing foe raises with its number (ui/hitNumbers.js HIT_TAGS).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tag {
    Stagger,
    Hold,
    Open,
}

impl Tag {
    /// `HIT_TAGS`' word.
    pub fn text(self) -> &'static str {
        match self {
            Tag::Stagger => "Stagger",
            Tag::Hold => "Holds",
            Tag::Open => "Open",
        }
    }
}

/// `windupTag(word, f, open)`: "Stagger" at a staggering break, "Holds" on a wind-up it does not break, "Open" on an
/// overreached foe it could not stagger; a break inside the stagger guard says nothing. The host tags the hit.
pub fn windup_tag(word: Option<Word>, open: bool) -> Option<Tag> {
    match word {
        Some(Word::Stagger) => Some(Tag::Stagger),
        Some(Word::Hold) => Some(Tag::Hold),
        None if open => Some(Tag::Open),
        _ => None,
    }
}

/// `foeMeleeReaches(foeAi, feet)` (EnemyAttack.MeleeDamage): in sight and within 0.25, or within MeleeDistance and the
/// hit yaw; a telegraphed blow that just landed answers its shape's verdict instead (foeBlows.js blowConnects, spent
/// once). Answers `(reaches, dodged)`: a dodge is told to the dodge listeners by the host. `now` is the brain's clock.
pub fn foe_melee_reaches(ai: &mut EnemyAi, feet: [f64; 3], now: Option<f64>) -> (bool, bool) {
    let dx = feet[0] - ai.feet[0];
    let dz = feet[2] - ai.feet[2];
    let classic = melee_hit_connects(ai.dist, ai.in_sight, within_yaw(ai.yaw, dx, dz, MELEE_HIT_YAW_DEG));
    blow_connects(ai, classic, now)
}

/// `blowConnects(ai, classic, now)` over the brain's fields on the motor: the landed verdict once, else `classic`.
fn blow_connects(ai: &mut EnemyAi, classic: bool, now: Option<f64>) -> (bool, bool) {
    let Some(v) = ai.io.blow_verdict.take() else { return (classic, false) };
    let fresh = match (now, ai.io.blow_at) {
        (Some(n), Some(a)) => n - a <= BLOW_VERDICT_LIFE,
        _ => true,
    };
    let turned = ai.io.blow_for.is_some_and(|k: Key| k != TacticsBrain::target_key(ai));
    if !fresh || turned {
        ai.io.blow_mult = None;
        return (classic, false);
    }
    if !v {
        ai.io.blow_mult = None;
        return (false, true);
    }
    (true, false)
}

/// What a telegraphed blow that landed on the player queues (systems/blowEffects.js queueBlowEffect, dfo-sysa
/// `BlowEffects::queue`): its shape's effect, the damage, and the line from the foe to the player's feet on the
/// ground (x, z).
#[derive(Clone, Debug, PartialEq)]
pub struct Queued {
    pub fx: BlowEffect,
    pub dmg: f64,
    pub dir: [f64; 2],
}

/// `landBlowEffect(f, dmg, playerFeet, now)`: a foe's blow's damage reached the player; a telegraphed blow that landed
/// there (`ai._blowFx`, spent here whatever happens) queues what its shape does. A stale landing, no damage or no
/// feet: nothing. `playerBlowFrame` (the queue drained and a bleed's tick, each frame) is dfo-sysa's
/// `BlowEffects::drain` and `tick_bleed`.
pub fn land_blow_effect(ai: &mut EnemyAi, dmg: f64, player_feet: Option<[f64; 3]>, now: f64) -> Option<Queued> {
    let w = ai.io.blow_fx.take()?;
    let p = player_feet?;
    if !(dmg > 0.0) || now - w.at > BLOW_VERDICT_LIFE {
        return None;
    }
    Some(Queued { fx: blow_effect_of(&w.kind, w.iron), dmg, dir: [p[0] - ai.feet[0], p[2] - ai.feet[2]] })
}
