//! The lycanthropy curse (src/systems/lycanthropy.js): LycanthropyEffect and MorphSelf as the client runs them.

use dfo_travel::clock::{is_full_moon_from_minutes, is_full_moon_night_from_minutes, DAYS_PER_MONTH, MINUTES_PER_DAY};

use super::{
    book_spell_name, renown_hp_of, skill, sound, BookSpell, Cured, Curse, FormsEntity, LycanthropyCurse, Made, IRON,
    LEFT_HAND_SLOT, RIGHT_HAND_SLOT, SILVER, WEREBOAR,
};
use crate::js;

/// `LYCANTHROPY_CURSE_KEY`.
pub const LYCANTHROPY_CURSE_KEY: &str = "Lycanthropy-Curse";
/// `LYCANTHROPY_SPELL_TAG`: the tag on the werebeast's free spell.
pub const LYCANTHROPY_SPELL_TAG: &str = "lycanthrope";
/// `VAMPIRE_SPELL_TAG`: the tag on the clan's spells.
pub const VAMPIRE_SPELL_TAG: &str = "vampire";
/// `NEED_TO_KILL_HEALTH_LIMIT_MINIMUM`: the ceiling never falls under this.
pub const NEED_TO_KILL_HEALTH_LIMIT_MINIMUM: f64 = 4.0;
/// `NEED_TO_KILL_PERIOD`: one classic month without an innocent's blood.
pub const NEED_TO_KILL_PERIOD: f64 = MINUTES_PER_DAY * DAYS_PER_MONTH;
/// `NEED_TO_KILL_HEALTH_LOSS_PER_MINUTE`: 24 a day.
pub const NEED_TO_KILL_HEALTH_LOSS_PER_MINUTE: f64 = 24.0 / MINUTES_PER_DAY;
/// `NEED_TO_KILL_NOTIFY_ROUNDS`: the hunt nag's cadence in rounds.
pub const NEED_TO_KILL_NOTIFY_ROUNDS: f64 = 30.0;
/// `LYCANTHROPE_STAT_MOD`.
pub const LYCANTHROPE_STAT_MOD: f64 = 40.0;
/// `LYCANTHROPE_SKILL_MOD`.
pub const LYCANTHROPE_SKILL_MOD: f64 = 30.0;
/// `LYCANTHROPE_STATS`.
pub const LYCANTHROPE_STATS: [&str; 4] = ["strength", "agility", "endurance", "speed"];
/// `LYCANTHROPE_SKILLS`.
pub const LYCANTHROPE_SKILLS: [i64; 7] = [
    skill::SWIMMING,
    skill::RUNNING,
    skill::STEALTH,
    skill::CRITICAL_STRIKE,
    skill::CLIMBING,
    skill::HAND_TO_HAND,
    skill::JUMPING,
];
/// `LYCANTHROPY_SPELL_ID`: SPELLS.STD record 92.
pub const LYCANTHROPY_SPELL_ID: i64 = 92;
/// `ENCHANTMENT_TYPES.SpecialArtifactEffect`.
pub const SPECIAL_ARTIFACT_EFFECT: i64 = 26;
/// `HIRCINE_RING_SUBTYPE`: the artifact effect's param on Hircine's Ring.
pub const HIRCINE_RING_SUBTYPE: i64 = 3;
/// `KNIGHT_CITY_WATCH`: the watch counts as innocent.
pub const KNIGHT_CITY_WATCH: i64 = 146;
/// `YOU_DREAM_OF_THE_MOON`.
pub const YOU_DREAM_OF_THE_MOON: &str = "You dream of the moon.";
/// `YOU_NEED_TO_HUNT`.
pub const YOU_NEED_TO_HUNT: &str = "You need to hunt the innocent.";
/// `ONCE_PER_DAY`.
pub const ONCE_PER_DAY: &str = "You may only cast this spell once per day.";
/// `INVENTORY_WHILE_SHAPECHANGED_TEXT`.
pub const INVENTORY_WHILE_SHAPECHANGED_TEXT: &str = "You cannot access the inventory while shapechanged...";
/// `NO_RESPONSE_TEXT`.
pub const NO_RESPONSE_TEXT: &str = "You get no response.";
/// `MOVE_SOUND_MIN_SECONDS`.
pub const MOVE_SOUND_MIN_SECONDS: f64 = 4.0;
/// `MOVE_SOUND_MAX_SECONDS`.
pub const MOVE_SOUND_MAX_SECONDS: f64 = 20.0;
/// `FRIGHTEN_BASE_CHANCE`.
pub const FRIGHTEN_BASE_CHANCE: f64 = 50.0;
/// `FRIGHTEN_CHANCE_PER_LEVEL`.
pub const FRIGHTEN_CHANCE_PER_LEVEL: f64 = 5.0;
/// `FRIGHTEN_MIN_CHANCE`.
pub const FRIGHTEN_MIN_CHANCE: f64 = 10.0;
/// `FRIGHTEN_MAX_CHANCE`.
pub const FRIGHTEN_MAX_CHANCE: f64 = 90.0;

/// `initMoveSoundTimer`: any real number of seconds in [4, 20).
pub fn init_move_sound_timer(rolls: &mut dyn FnMut() -> f64) -> f64 {
    MOVE_SOUND_MIN_SECONDS + rolls() * (MOVE_SOUND_MAX_SECONDS - MOVE_SOUND_MIN_SECONDS)
}

/// `isWearingHircineRing(entity)`: either ring slot carries the Hircine artifact effect.
pub fn is_wearing_hircine_ring(e: &FormsEntity) -> bool {
    e.rings.iter().flatten().any(|r| r.iter().any(|&(t, p)| t == SPECIAL_ARTIFACT_EFFECT && p == HIRCINE_RING_SUBTYPE))
}

/// `createLycanthropyCurse(entity, infectionType, { now, rolls, restore })`: the curse's entry, the old life ended
/// (unless the curse is given back) and the free spell. `record_name` reads a SPELLS.STD record's name, `None` while
/// the records are not loaded. `None` when the entity already carries an override.
pub fn create_lycanthropy_curse(
    e: &mut FormsEntity,
    infection_type: i64,
    now: f64,
    restore: bool,
    rolls: &mut dyn FnMut() -> f64,
    record_name: &dyn Fn(i64) -> Option<String>,
) -> Option<Made> {
    if e.curse.is_some() {
        return None;
    }
    let entry = LycanthropyCurse {
        infection_type,
        last_killed_innocent: now,
        move_sound_timer: Some(init_move_sound_timer(rolls)),
        ..Default::default()
    };
    e.curse = Some(Curse::Lycanthropy(entry));
    e.pending = None;
    let mut made = Made { cure_old_life: !restore, ..Default::default() };
    if !restore && e.realm_book {
        made.asked_realm = true;
    } else if grant_lycanthropy_spell(e, record_name) == Some(true) {
        made.granted = 1;
    }
    Some(made)
}

/// `grantLycanthropySpell(entity)`: record 92 into the book, tagged. `Some(false)` when the book has it already,
/// `Some(true)` when written, `None` when the record is not loaded (the JS's false).
pub fn grant_lycanthropy_spell(e: &mut FormsEntity, record_name: &dyn Fn(i64) -> Option<String>) -> Option<bool> {
    if e.spells.iter().any(|s| s.tag.as_deref() == Some(LYCANTHROPY_SPELL_TAG)) {
        return Some(false);
    }
    let name = record_name(LYCANTHROPY_SPELL_ID)?;
    e.spells.push(BookSpell {
        tag: Some(LYCANTHROPY_SPELL_TAG.into()),
        name: book_spell_name(&name),
        index: Some(LYCANTHROPY_SPELL_ID),
    });
    Some(true)
}

/// `consumeRacialOverridePending(entity, { now })`: a pending strain becomes the curse; a vampire's is left standing.
pub fn consume_racial_override_pending(
    e: &mut FormsEntity,
    now: f64,
    rolls: &mut dyn FnMut() -> f64,
    record_name: &dyn Fn(i64) -> Option<String>,
) -> Option<Made> {
    let strain = e.pending?.lycanthropy;
    if strain == 0 {
        return None;
    }
    create_lycanthropy_curse(e, strain, now, false, rolls, record_name)
}

/// What a round or a change asks the host to show.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shown {
    /// HUD lines, in order.
    pub said: Vec<&'static str>,
    /// The portrait changed.
    pub refresh_head: bool,
    /// The hand slots emptied by a change into the beast (the host unequips them).
    pub unequipped: Vec<i64>,
}

/// `lycanthropyMagicRound(entity, { nowMinutes, clockMinutes, skyMinutes, moonNight })`: the ring read, the full
/// moon's forced change, the beast's advantages, silver to be hit, and the urge's shrinking health ceiling. `now` is
/// the round's number (the nag's clock), `clock` the kill clock, `sky` the moon's; `moon_night` is the online lane.
pub fn lycanthropy_magic_round(
    e: &mut FormsEntity,
    now: f64,
    clock: f64,
    sky: f64,
    moon_night: bool,
    rolls: &mut dyn FnMut() -> f64,
) -> Shown {
    let mut shown = Shown::default();
    let ring = is_wearing_hircine_ring(e);
    let Some(entry) = e.lycanthropy_mut() else { return shown };
    entry.wearing_hircine_ring = ring;
    let moon_forces = if moon_night { is_full_moon_night_from_minutes(sky) } else { is_full_moon_from_minutes(sky) };
    if !ring && moon_forces && !entry.is_transformed {
        shown.said.push(YOU_DREAM_OF_THE_MOON);
        if let Morph::Changed { unequipped } = morph_self(e, true, clock, rolls) {
            shown.refresh_head = true;
            shown.unequipped = unequipped;
        }
    }
    let renown = renown_hp_of(e);
    let raw = e.raw_max_health.or(e.max_health).unwrap_or(0.0);
    let Some(entry) = e.lycanthropy_mut() else { return shown };
    lycanthrope_advantages(entry);
    let beast = entry.is_transformed;
    let since_kill = clock - entry.last_killed_innocent;
    entry.urge_to_kill_rising = !entry.wearing_hircine_ring && since_kill > NEED_TO_KILL_PERIOD;
    let urge = entry.urge_to_kill_rising;
    if urge && now - entry.last_urge_notify >= NEED_TO_KILL_NOTIFY_ROUNDS {
        entry.last_urge_notify = now;
        shown.said.push(YOU_NEED_TO_HUNT);
    }
    e.min_metal_to_hit = Some(if beast { SILVER } else { IRON });
    e.is_in_beast_form = Some(beast);
    if urge {
        // off the RAW maximum: a limit computed off the limited one would ratchet
        let urge_minutes = since_kill - NEED_TO_KILL_PERIOD;
        let limit = raw - js::round(urge_minutes * NEED_TO_KILL_HEALTH_LOSS_PER_MINUTE);
        let limit = if limit < NEED_TO_KILL_HEALTH_LIMIT_MINIMUM { NEED_TO_KILL_HEALTH_LIMIT_MINIMUM } else { limit };
        e.max_health_limiter = Some(limit);
        let ceiling = limit + renown;
        if e.health > ceiling {
            e.health = ceiling;
        }
    } else {
        e.max_health_limiter = None;
    }
    shown
}

/// `currentMaxHealth(entity)`: the maximum under the urge's ceiling (plus the online layer above it).
pub fn current_max_health(e: &FormsEntity) -> f64 {
    js::jsmath::min(e.max_health.unwrap_or(0.0), e.max_health_limiter.unwrap_or(f64::INFINITY) + renown_hp_of(e))
}

/// `lycanthropeAdvantages(entry)`: +40 on four stats and +30 on seven skills, in beast form only.
pub fn lycanthrope_advantages(entry: &mut LycanthropyCurse) {
    entry.stat_mods.clear();
    entry.skill_mods.clear();
    if !entry.is_transformed {
        return;
    }
    entry.stat_mods = LYCANTHROPE_STATS.iter().map(|&s| (s, LYCANTHROPE_STAT_MOD)).collect();
    entry.skill_mods = LYCANTHROPE_SKILLS.iter().map(|&s| (s, LYCANTHROPE_SKILL_MOD)).collect();
}

/// `morphHeals(entry, nowMinutes)`: a change heals once a day, whichever way it goes.
pub fn morph_heals(entry: &LycanthropyCurse, now: f64) -> bool {
    now - entry.last_morph_heal.unwrap_or(f64::NEG_INFINITY) > MINUTES_PER_DAY
}

/// What a change answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Morph {
    /// The form changed; the hand slots listed were emptied (Hand Wraps stay on the claws).
    Changed { unequipped: Vec<i64> },
    /// `{ refused: 'not a lycanthrope' }`.
    NotLycanthrope,
    /// `{ refused: ONCE_PER_DAY }`: the line is said.
    OncePerDay,
}

/// `morphSelf(entity, { force, nowMinutes, rolls })`: the once-a-day gate (Hircine's Ring lifts it, a forced change
/// ignores it), the hands emptied on the way in, the race name, the day's one heal, and the cast stamp.
pub fn morph_self(e: &mut FormsEntity, force: bool, now: f64, rolls: &mut dyn FnMut() -> f64) -> Morph {
    let mut unequipped = Vec::new();
    let Some(entry) = e.lycanthropy_mut() else { return Morph::NotLycanthrope };
    if !entry.is_transformed {
        let can_cast = entry.wearing_hircine_ring || now - entry.last_cast_morph_self > MINUTES_PER_DAY;
        if !can_cast && !force {
            return Morph::OncePerDay;
        }
        entry.is_transformed = true;
        entry.race_name_override =
            Some(if entry.infection_type == WEREBOAR { "Wereboar" } else { "Werewolf" }.to_string());
        entry.move_sound_timer = Some(init_move_sound_timer(rolls));
        for (i, slot) in [RIGHT_HAND_SLOT, LEFT_HAND_SLOT].into_iter().enumerate() {
            if e.hands[i].is_some_and(|h| !h.hand_wraps) {
                e.hands[i] = None;
                unequipped.push(slot);
            }
        }
    } else {
        entry.is_transformed = false;
        entry.race_name_override = None;
    }
    let max = current_max_health(e);
    let Some(entry) = e.lycanthropy_mut() else { return Morph::NotLycanthrope };
    let beast = entry.is_transformed;
    lycanthrope_advantages(entry);
    let heals = morph_heals(entry, now);
    if heals {
        entry.last_morph_heal = Some(now);
    }
    entry.last_cast_morph_self = now;
    e.is_in_beast_form = Some(beast);
    if heals {
        e.health = max;
    }
    Morph::Changed { unequipped }
}

/// `updateSatiation(entity, nowMinutes)`: an innocent's blood resets the kill clock and the urge.
pub fn update_satiation(e: &mut FormsEntity, now: f64) {
    let Some(entry) = e.lycanthropy_mut() else { return };
    entry.last_killed_innocent = now;
    entry.last_urge_notify = 0.0;
    entry.urge_to_kill_rising = false;
    e.max_health_limiter = None;
}

/// `killedInnocent(target, { isCivilian, mobileType })`: a civilian or the city watch, dead at the hit.
/// `target_health` is the struck one's `health ?? hp ?? 0`, `None` for no target.
pub fn killed_innocent(target_health: Option<f64>, is_civilian: bool, mobile_type: Option<i64>) -> bool {
    let Some(h) = target_health else { return false };
    (is_civilian || mobile_type == Some(KNIGHT_CITY_WATCH)) && h <= 0.0
}

/// `onLycanthropeHit(entity, target, { nowMinutes, isCivilian, mobileType })`: the satiation half of a landed hit.
pub fn on_lycanthrope_hit(
    e: &mut FormsEntity,
    target_health: Option<f64>,
    now: f64,
    is_civilian: bool,
    mobile_type: Option<i64>,
) {
    if e.lycanthropy().is_some() && killed_innocent(target_health, is_civilian, mobile_type) {
        update_satiation(e, now);
    }
}

/// `isTransformedLycanthrope(entity)`: in beast form now.
pub fn is_transformed_lycanthrope(e: &FormsEntity) -> bool {
    e.lycanthropy().is_some_and(|l| l.is_transformed)
}

/// `racialSuppressInventory(entity)`: the inventory's refusal line in beast form.
pub fn racial_suppress_inventory(e: &FormsEntity) -> Option<&'static str> {
    is_transformed_lycanthrope(e).then_some(INVENTORY_WHILE_SHAPECHANGED_TEXT)
}

/// `racialSuppressTalk(entity)`: every conversation's refusal line in beast form.
pub fn racial_suppress_talk(e: &FormsEntity) -> Option<&'static str> {
    is_transformed_lycanthrope(e).then_some(NO_RESPONSE_TEXT)
}

/// `racialSuppressCrime(entity)`: a beast is never tagged with a crime.
pub fn racial_suppress_crime(e: &FormsEntity) -> bool {
    is_transformed_lycanthrope(e)
}

/// `racialSuppressPopulationSpawns(entity)`: the streets stop filling around a beast.
pub fn racial_suppress_population_spawns(e: &FormsEntity) -> bool {
    is_transformed_lycanthrope(e)
}

/// `frightenChance(playerLevel, guardLevel)`: the percent the watch flees a beast's roar; a guard of unknown level is
/// taken at the beast's own.
pub fn frighten_chance(player_level: f64, guard_level: Option<f64>) -> f64 {
    let p = if player_level.is_finite() { player_level } else { 1.0 };
    let g = guard_level.filter(|g| g.is_finite()).unwrap_or(p);
    js::jsmath::min(
        FRIGHTEN_MAX_CHANCE,
        js::jsmath::max(FRIGHTEN_MIN_CHANCE, FRIGHTEN_BASE_CHANCE + FRIGHTEN_CHANCE_PER_LEVEL * (p - g)),
    )
}

/// `frightenRoar(entity)`: the strain's bark, for a beast.
pub fn frighten_roar(e: &FormsEntity) -> Option<i64> {
    let l = e.lycanthropy().filter(|l| l.is_transformed)?;
    Some(if l.infection_type == WEREBOAR { sound::WEREBOAR_BARK } else { sound::WEREWOLF_BARK })
}

/// `lycanthropeAttackVoice(entity, rolls)`: a beast's landed hit rolls 10% for the attack cry, else 20% the bark.
pub fn lycanthrope_attack_voice(e: &FormsEntity, rolls: &mut dyn FnMut() -> f64) -> Option<i64> {
    let l = e.lycanthropy().filter(|l| l.is_transformed)?;
    let boar = l.infection_type == WEREBOAR;
    if (rolls() * 100.0).floor() < 10.0 {
        return Some(if boar { sound::WEREBOAR_ATTACK } else { sound::WEREWOLF_ATTACK });
    }
    if (rolls() * 100.0).floor() < 20.0 {
        return Some(if boar { sound::WEREBOAR_BARK } else { sound::WEREWOLF_BARK });
    }
    None
}

/// `lycanthropeMoveSound(entity, dt, rolls)`: the beast's move noise on a real-time 4-20 s loop; `dt` in seconds.
pub fn lycanthrope_move_sound(e: &mut FormsEntity, dt: f64, rolls: &mut dyn FnMut() -> f64) -> Option<i64> {
    let l = e.lycanthropy_mut().filter(|l| l.is_transformed)?;
    // a curse saved before the timer existed arms it on this frame
    let Some(t) = l.move_sound_timer else {
        l.move_sound_timer = Some(init_move_sound_timer(rolls));
        return None;
    };
    let t = t - dt;
    l.move_sound_timer = Some(t);
    if t >= 0.0 {
        return None;
    }
    l.move_sound_timer = Some(init_move_sound_timer(rolls));
    Some(if l.infection_type == WEREBOAR { sound::WEREBOAR_MOVE } else { sound::WEREWOLF_MOVE })
}

/// `racialFpsWeapon(entity)`: the screen weapon is the wereclaws (`WERECLAWS_ITEM`) in beast form.
pub fn racial_fps_weapon(e: &FormsEntity) -> bool {
    is_transformed_lycanthrope(e)
}

/// `cureLycanthropy(entity, { nowMinutes })`: back to the man first, the curse ended, a full raw heal, the tagged
/// spell out of the book. The host passes [`super::CURE_ADVANCE_MINUTES`] and ends the $CUREWER quests.
pub fn cure_lycanthropy(e: &mut FormsEntity, now: f64) -> Option<Cured> {
    let beast = e.lycanthropy()?.is_transformed;
    if beast {
        morph_self(e, true, now, &mut || 0.0);
    }
    e.curse = None;
    e.is_in_beast_form = Some(false);
    e.max_health_limiter = None;
    e.min_metal_to_hit = None;
    e.health = e.raw_max_health.or(e.max_health).unwrap_or(e.health) + renown_hp_of(e);
    if !e.realm_book {
        e.spells.retain(|s| s.tag.as_deref() != Some(LYCANTHROPY_SPELL_TAG));
    }
    Some(Cured { asked_realm: e.realm_book, refresh_head: beast })
}
