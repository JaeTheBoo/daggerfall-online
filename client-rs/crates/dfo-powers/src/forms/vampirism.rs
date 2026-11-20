//! The vampirism curse (src/systems/vampirism.js): VampirismEffect as the client runs it, the art both curses wear,
//! the live race, and the sun's rules at the travel map's door.

use dfo_sheet::races::{race_by_id, race_by_key, RaceTemplate, RACE_TEMPLATES};
use dfo_society::talk_session::race_display_name;
use dfo_travel::clock::{is_day_from_minutes, MINUTES_PER_DAY};

use super::lycanthropy::VAMPIRE_SPELL_TAG;
use super::WEREBOAR;
use super::{book_spell_name, clan, skill, sound, BookSpell, Cured, Curse, FormsEntity, Made, VampirismCurse, SILVER};

/// `VAMPIRISM_CURSE_KEY`.
pub const VAMPIRISM_CURSE_KEY: &str = "Vampirism-Curse";
/// `VAMPIRE_STAT_MOD`: the night's lift, the sun's cut.
pub const VAMPIRE_STAT_MOD: f64 = 20.0;
/// `VAMPIRE_SKILL_MOD`.
pub const VAMPIRE_SKILL_MOD: f64 = 30.0;
/// `VAMPIRE_STATS`: every stat but Intelligence, which only the Anthotis add.
pub const VAMPIRE_STATS: [&str; 7] = ["strength", "willpower", "agility", "endurance", "personality", "speed", "luck"];
/// `VAMPIRE_SKILLS`.
pub const VAMPIRE_SKILLS: [i64; 6] =
    [skill::JUMPING, skill::RUNNING, skill::STEALTH, skill::CRITICAL_STRIKE, skill::CLIMBING, skill::HAND_TO_HAND];
/// `VAMPIRE_BASE_SPELLS`: Levitate, Charm Mortal, Calm Humanoid.
pub const VAMPIRE_BASE_SPELLS: [i64; 3] = [4, 90, 91];
/// `NOT_SATED_TEXT_ID`: TEXT.RSC 36, "you must feed".
pub const NOT_SATED_TEXT_ID: i64 = 36;
/// `SUNLIGHT_TRAVEL_TEXT`: the travel map's refusal by day.
pub const SUNLIGHT_TRAVEL_TEXT: &str = "You cannot initiate fast travel during the day.";
/// `VAMPIRE_HOOD_TEXT`: the hint on the enhanced skin.
pub const VAMPIRE_HOOD_TEXT: &str =
    "Raise the hood of a cloak or robe to travel by day. Use Raise hood on its card in your pack.";
/// `VAMPIRE_HOOD_TEXT_CLASSIC`: the hint on the classic skin.
pub const VAMPIRE_HOOD_TEXT_CLASSIC: &str = "Use a cloak or robe on your doll until its hood is up.";
/// `EFFECT_BITS.toParalysis`.
pub const IMMUNE_PARALYSIS_BIT: i64 = 1;
/// `EFFECT_BITS.toDisease`.
pub const IMMUNE_DISEASE_BIT: i64 = 64;
/// `SPECIAL_ABILITY_BITS.holyDamage`.
pub const HOLY_DAMAGE_BIT: i64 = 32;

/// `VAMPIRE_CLAN_SPELLS`: a clan's own spells.
pub fn vampire_clan_spells(c: i64) -> &'static [i64] {
    match c {
        clan::VRASETH => &[85],
        clan::KHULARI => &[50],
        clan::MONTALION => &[94],
        clan::THRAFEY => &[64],
        clan::GARLYTHI => &[17],
        clan::SELENU => &[11, 12, 13],
        clan::LYREZI => &[23, 6],
        clan::HAARVENU => &[20, 33],
        _ => &[],
    }
}

/// `vampireSpellIds(clan)`: the three every vampire has, then the clan's own.
pub fn vampire_spell_ids(c: i64) -> Vec<i64> {
    VAMPIRE_BASE_SPELLS.iter().chain(vampire_clan_spells(c)).copied().collect()
}

/// `vampireStatMod(clockMinutes, sunAverse)`: in the sun (by day, under no roof, not jailed: `sheltered` false) the
/// curse's stats stand 20 down, or 0 under a raised hood; out of it, 20 up.
pub fn vampire_stat_mod(sky_minutes: f64, sheltered: bool, sun_averse: bool) -> f64 {
    if is_day_from_minutes(sky_minutes) && !sheltered {
        if sun_averse {
            -VAMPIRE_STAT_MOD
        } else {
            0.0
        }
    } else {
        VAMPIRE_STAT_MOD
    }
}

/// `createVampirismCurse(entity, clan, { now, restore })`: the entry (a clan of 0 is the Lyrezi), the old life ended
/// unless the curse is given back, and the clan's spells. `None` when the entity already carries an override.
pub fn create_vampirism_curse(
    e: &mut FormsEntity,
    c: i64,
    now: f64,
    restore: bool,
    record_name: &dyn Fn(i64) -> Option<String>,
) -> Option<Made> {
    if e.curse.is_some() {
        return None;
    }
    let c = if c == 0 { clan::LYREZI } else { c };
    e.curse = Some(Curse::Vampirism(VampirismCurse { clan: c, last_time_fed: now, ..Default::default() }));
    e.pending = None;
    let mut made = Made { cure_old_life: !restore, ..Default::default() };
    if !restore && e.realm_book {
        made.asked_realm = true;
    } else {
        made.granted = grant_vampire_spells(e, c, record_name);
    }
    Some(made)
}

/// `grantVampireSpells(entity, clan)`: each loaded record of the clan's list into the book, once. Answers how many.
pub fn grant_vampire_spells(e: &mut FormsEntity, c: i64, record_name: &dyn Fn(i64) -> Option<String>) -> usize {
    let mut granted = 0;
    for id in vampire_spell_ids(c) {
        let Some(name) = record_name(id) else { continue };
        let name = book_spell_name(&name);
        if e.spells.iter().any(|s| s.tag.as_deref() == Some(VAMPIRE_SPELL_TAG) && s.name == name) {
            continue;
        }
        e.spells.push(BookSpell { tag: Some(VAMPIRE_SPELL_TAG.into()), name, index: Some(id) });
        granted += 1;
    }
    granted
}

/// `consumeVampirismPending(entity, { now })`: a pending clan with no lycanthropy strain becomes the curse.
pub fn consume_vampirism_pending(
    e: &mut FormsEntity,
    now: f64,
    record_name: &dyn Fn(i64) -> Option<String>,
) -> Option<Made> {
    let p = e.pending?;
    if p.lycanthropy != 0 || p.clan == clan::NONE {
        return None;
    }
    create_vampirism_curse(e, p.clan, now, false, record_name)
}

/// `vampirismMagicRound(entity, { nowMinutes, skyMinutes })`: the stat mods for the sky (see [`vampire_stat_mod`]),
/// the skills' +30, silver to be hit, and the thirst on the character's own clock `now`.
pub fn vampirism_magic_round(e: &mut FormsEntity, now: f64, sky: f64, sheltered: bool) {
    let averse = racial_sun_averse(e);
    let satiated = is_vampire_satiated(e, now);
    let Some(entry) = e.vampirism_mut() else { return };
    let m = vampire_stat_mod(sky, sheltered, averse);
    entry.stat_mods = VAMPIRE_STATS.iter().map(|&s| (s, m)).collect();
    if entry.clan == clan::ANTHOTIS {
        entry.stat_mods.push(("intelligence", m));
    }
    entry.skill_mods = VAMPIRE_SKILLS.iter().map(|&s| (s, VAMPIRE_SKILL_MOD)).collect();
    entry.satiated = Some(satiated);
    e.min_metal_to_hit = Some(SILVER);
}

/// `isVampireSatiated(entity, nowMinutes)`: fed within the last day (true for anyone not a vampire).
pub fn is_vampire_satiated(e: &FormsEntity, now: f64) -> bool {
    e.vampirism().is_none_or(|v| now - v.last_time_fed <= MINUTES_PER_DAY)
}

/// `onVampireHit(entity, nowMinutes)`: any landed attack feeds.
pub fn on_vampire_hit(e: &mut FormsEntity, now: f64) {
    if let Some(v) = e.vampirism_mut() {
        v.last_time_fed = now;
    }
}

/// `racialRestBlock(entity, nowMinutes)`: an unfed vampire cannot rest; answers the refusal's TEXT.RSC id.
pub fn racial_rest_block(e: &FormsEntity, now: f64) -> Option<i64> {
    e.vampirism()?;
    (!is_vampire_satiated(e, now)).then_some(NOT_SATED_TEXT_ID)
}

/// `racialOverrideHeadArt(entity)`: the beast's head in beast form, the vampire's face by birth race and gender;
/// answers the file and record.
pub fn racial_override_head_art(e: &FormsEntity) -> Option<(&'static str, f64)> {
    if let Some(l) = e.lycanthropy().filter(|l| l.is_transformed) {
        return Some((if l.infection_type == WEREBOAR { "WERE00I0.IMG" } else { "WERE01I0.IMG" }, 0.0));
    }
    e.vampirism()?;
    let race_id = e.race.as_deref().and_then(race_by_key).map_or(1, |r| r.id);
    Some(("VAMP00I0.CIF", f64::from(if e.female { 0 } else { 8 }) + f64::from(race_id) - 1.0))
}

/// `racialPaperDollBackground(entity)`: the beast's full body, or the vampire's crypt.
pub fn racial_paper_doll_background(e: &FormsEntity) -> Option<&'static str> {
    if let Some(l) = e.lycanthropy().filter(|l| l.is_transformed) {
        return Some(if l.infection_type == WEREBOAR { "BOAR00I0.IMG" } else { "WOLF00I0.IMG" });
    }
    e.vampirism().map(|_| "SCBG08I0.IMG")
}

/// `racialSuppressPaperDollBodyAndItems(entity)`: in beast form the doll is the background alone.
pub fn racial_suppress_paper_doll_body_and_items(e: &FormsEntity) -> bool {
    e.lycanthropy().is_some_and(|l| l.is_transformed)
}

/// `vampireAttackVoice(entity, rolls)`: a vampire's grunt by gender, 20% the bark, else the attack cry.
pub fn vampire_attack_voice(e: &FormsEntity, rolls: &mut dyn FnMut() -> f64) -> Option<i64> {
    e.vampirism()?;
    let bark = (rolls() * 100.0).floor() < 20.0;
    Some(match (e.female, bark) {
        (true, true) => sound::FEMALE_VAMPIRE_BARK,
        (true, false) => sound::FEMALE_VAMPIRE_ATTACK,
        (false, true) => sound::VAMPIRE_BARK,
        (false, false) => sound::VAMPIRE_ATTACK,
    })
}

/// `birthRaceTemplate(entity)`: the race the character was made as, by key or name, else by id.
pub fn birth_race_template(e: &FormsEntity) -> Option<&'static RaceTemplate> {
    let by_name = e.race.as_deref().and_then(|r| RACE_TEMPLATES.iter().find(|t| t.key == r || t.name == r));
    by_name.or_else(|| {
        let id = e.race_id?;
        (id.trunc() == id && (0.0..=255.0).contains(&id)).then(|| race_by_id(id as u8)).flatten()
    })
}

/// The race a sheet reads (`liveRaceTemplate`): a curse's clone of the birth race with its own name and flags.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiveRace {
    /// The birth race's key, `None` for a character with no known race.
    pub key: Option<&'static str>,
    pub name: String,
    pub resistance_flags: i64,
    pub immunity_flags: i64,
    pub special_abilities: i64,
}

/// `liveRaceTemplate(entity)`: the vampire is named "Vampire", immune to paralysis and disease, harmed by holy
/// ground; the lycanthrope is immune to disease and named for its beast while changed. `None` with no race at all.
pub fn live_race_template(e: &FormsEntity) -> Option<LiveRace> {
    let birth = birth_race_template(e);
    let base = match birth {
        Some(r) => LiveRace {
            key: Some(r.key),
            name: r.name.to_string(),
            resistance_flags: i64::from(r.resistance_flags),
            immunity_flags: i64::from(r.immunity_flags),
            special_abilities: i64::from(r.special_abilities),
        },
        None => LiveRace {
            key: None,
            name: e.race.clone().unwrap_or_else(|| "Breton".into()),
            resistance_flags: 0,
            immunity_flags: 0,
            special_abilities: 0,
        },
    };
    match &e.curse {
        None => birth.map(|_| base),
        Some(Curse::Vampirism(_)) => Some(LiveRace {
            name: "Vampire".into(),
            immunity_flags: base.immunity_flags | IMMUNE_PARALYSIS_BIT | IMMUNE_DISEASE_BIT,
            special_abilities: base.special_abilities | HOLY_DAMAGE_BIT,
            ..base
        }),
        Some(Curse::Lycanthropy(l)) => Some(LiveRace {
            name: l.race_name_override.clone().unwrap_or(base.name.clone()),
            immunity_flags: base.immunity_flags | IMMUNE_DISEASE_BIT,
            ..base
        }),
    }
}

/// `liveRaceName(entity)`: a curse's own name, else the birth race's shown name.
pub fn live_race_name(e: &FormsEntity) -> String {
    match live_race_template(e) {
        Some(t) if e.curse.is_some() => t.name,
        t => race_display_name(t.and_then(|t| t.key).or(e.race.as_deref())),
    }
}

/// `racialSunAverse(entity)`: the vampire's sun rules apply, unless a hood is up.
pub fn racial_sun_averse(e: &FormsEntity) -> bool {
    e.vampirism().is_some() && !e.hood_up
}

/// `careerSunAverse(entity)`: the career's DamageFromSunlight, unless a hood is up.
pub fn career_sun_averse(e: &FormsEntity) -> bool {
    e.career_sun_damage && !e.hood_up
}

/// The travel map's refusal by day: the line, then the hood's hint for the skin in use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TravelBlock {
    pub text: &'static str,
    pub hint: &'static str,
}

fn travel_block(now: f64, enhanced: bool) -> Option<TravelBlock> {
    is_day_from_minutes(now).then_some(TravelBlock {
        text: SUNLIGHT_TRAVEL_TEXT,
        hint: if enhanced { VAMPIRE_HOOD_TEXT } else { VAMPIRE_HOOD_TEXT_CLASSIC },
    })
}

/// `racialFastTravelBlock(entity, nowMinutes)`: a bare-headed vampire cannot fast travel by day.
pub fn racial_fast_travel_block(e: &FormsEntity, now: f64, enhanced: bool) -> Option<TravelBlock> {
    if !racial_sun_averse(e) {
        return None;
    }
    travel_block(now, enhanced)
}

/// `careerFastTravelBlock(entity, nowMinutes)`: nor can a bare-headed sun-damaged career.
pub fn career_fast_travel_block(e: &FormsEntity, now: f64, enhanced: bool) -> Option<TravelBlock> {
    if !career_sun_averse(e) {
        return None;
    }
    travel_block(now, enhanced)
}

/// `cureVampirism(entity)`: the clan remembered, the curse ended, the tagged spells out of the book. The host passes
/// [`super::CURE_ADVANCE_MINUTES`] and ends the clan's quests.
pub fn cure_vampirism(e: &mut FormsEntity) -> Option<Cured> {
    let c = e.vampirism()?.clan;
    e.curse = None;
    e.previous_vampire_clan = Some(c);
    e.min_metal_to_hit = None;
    if !e.realm_book {
        e.spells.retain(|s| s.tag.as_deref() != Some(VAMPIRE_SPELL_TAG));
    }
    Some(Cured { asked_realm: e.realm_book, refresh_head: false })
}
