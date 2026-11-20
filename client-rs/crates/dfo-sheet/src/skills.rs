//! The skills model (src/systems/skills.js): the 35 skills, what each reads in a formula and on a screen, the
//! level-up skill sum, the jump multiplier and the "raised since the sheet was closed" marks.

use crate::character::{Bank, Character, Skills};
use crate::js;
use crate::jsval::JsNum;
use crate::master::{master_capped_skill, master_capped_skill_key};
use crate::mentor::mentored_skill;
use crate::softcap::effective_skill;

/// `SKILL_COUNT`.
pub const SKILL_COUNT: usize = 35;

/// `SKILLS`: the skill ids, in DFU's enum order.
pub mod id {
    #![allow(missing_docs)]
    pub const MEDICAL: usize = 0;
    pub const ETIQUETTE: usize = 1;
    pub const STREETWISE: usize = 2;
    pub const JUMPING: usize = 3;
    pub const ORCISH: usize = 4;
    pub const HARPY: usize = 5;
    pub const GIANTISH: usize = 6;
    pub const DRAGONISH: usize = 7;
    pub const NYMPH: usize = 8;
    pub const DAEDRIC: usize = 9;
    pub const SPRIGGAN: usize = 10;
    pub const CENTAURIAN: usize = 11;
    pub const IMPISH: usize = 12;
    pub const LOCKPICKING: usize = 13;
    pub const MERCANTILE: usize = 14;
    pub const PICKPOCKET: usize = 15;
    pub const STEALTH: usize = 16;
    pub const SWIMMING: usize = 17;
    pub const CLIMBING: usize = 18;
    pub const BACKSTABBING: usize = 19;
    pub const DODGING: usize = 20;
    pub const RUNNING: usize = 21;
    pub const DESTRUCTION: usize = 22;
    pub const RESTORATION: usize = 23;
    pub const ILLUSION: usize = 24;
    pub const ALTERATION: usize = 25;
    pub const THAUMATURGY: usize = 26;
    pub const MYSTICISM: usize = 27;
    pub const SHORT_BLADE: usize = 28;
    pub const LONG_BLADE: usize = 29;
    pub const HAND_TO_HAND: usize = 30;
    pub const AXE: usize = 31;
    pub const BLUNT_WEAPON: usize = 32;
    pub const ARCHERY: usize = 33;
    pub const CRITICAL_STRIKE: usize = 34;
}

/// `SKILL_KEYS`: the enum keys, by id (code identity, not what a window prints).
pub const SKILL_KEYS: [&str; SKILL_COUNT] = [
    "Medical",
    "Etiquette",
    "Streetwise",
    "Jumping",
    "Orcish",
    "Harpy",
    "Giantish",
    "Dragonish",
    "Nymph",
    "Daedric",
    "Spriggan",
    "Centaurian",
    "Impish",
    "Lockpicking",
    "Mercantile",
    "Pickpocket",
    "Stealth",
    "Swimming",
    "Climbing",
    "Backstabbing",
    "Dodging",
    "Running",
    "Destruction",
    "Restoration",
    "Illusion",
    "Alteration",
    "Thaumaturgy",
    "Mysticism",
    "ShortBlade",
    "LongBlade",
    "HandToHand",
    "Axe",
    "BluntWeapon",
    "Archery",
    "CriticalStrike",
];

/// `SKILL_NAMES` in English: what a window prints. The other languages come from the text packs.
pub const SKILL_NAMES_EN: [&str; SKILL_COUNT] = [
    "Medical",
    "Etiquette",
    "Streetwise",
    "Jumping",
    "Orcish",
    "Harpy",
    "Giantish",
    "Dragonish",
    "Nymph",
    "Daedric",
    "Spriggan",
    "Centaurian",
    "Impish",
    "Lockpicking",
    "Mercantile",
    "Pickpocket",
    "Stealth",
    "Swimming",
    "Climbing",
    "Backstabbing",
    "Dodging",
    "Running",
    "Destruction",
    "Restoration",
    "Illusion",
    "Alteration",
    "Thaumaturgy",
    "Mysticism",
    "Short Blade",
    "Long Blade",
    "Hand-to-Hand",
    "Axe",
    "Blunt Weapon",
    "Archery",
    "Critical Strike",
];

/// `MAGIC_SKILLS`: the six schools.
pub const MAGIC_SKILLS: [usize; 6] = [
    id::DESTRUCTION,
    id::RESTORATION,
    id::ILLUSION,
    id::ALTERATION,
    id::THAUMATURGY,
    id::MYSTICISM,
];

/// `WEAPON_SKILL`: a weapon's name to the skill it uses.
pub const WEAPON_SKILL: [(&str, usize); 18] = [
    ("Dagger", id::SHORT_BLADE),
    ("Tanto", id::SHORT_BLADE),
    ("Wakazashi", id::SHORT_BLADE),
    ("Shortsword", id::SHORT_BLADE),
    ("Broadsword", id::LONG_BLADE),
    ("Longsword", id::LONG_BLADE),
    ("Saber", id::LONG_BLADE),
    ("Katana", id::LONG_BLADE),
    ("Claymore", id::LONG_BLADE),
    ("Dai-Katana", id::LONG_BLADE),
    ("Battle Axe", id::AXE),
    ("War Axe", id::AXE),
    ("Staff", id::BLUNT_WEAPON),
    ("Mace", id::BLUNT_WEAPON),
    ("Flail", id::BLUNT_WEAPON),
    ("Warhammer", id::BLUNT_WEAPON),
    ("Short Bow", id::ARCHERY),
    ("Long Bow", id::ARCHERY),
];

/// `SKILLS_RECENTLY_RAISED_WORDS`.
pub const SKILLS_RECENTLY_RAISED_WORDS: usize = 2;

/// `o && o[skillId] != null ? o[skillId]`: a pin over either skills shape.
fn pinned(e: &Character, skill: usize) -> Option<f64> {
    e.skill_overrides.as_ref().and_then(|o| o.get(skill))
}

/// `permanentSkillValue(entity, id)`: the stored value, no effect mods.
pub fn permanent_skill_value(e: &Character, skill: usize) -> f64 {
    if let Some(v) = pinned(e, skill) {
        return v;
    }
    match &e.skills {
        Some(Skills::Flat(JsNum::Num(v))) => *v,
        _ => e.skill_or0(skill),
    }
}

/// `skillModOf(entity, id)`: the effect mods a skill reads with (enchantments, the racial override, the channels).
pub fn skill_mod_of(e: &Character, skill: usize) -> f64 {
    let mut m = e
        .enchant_mods
        .as_ref()
        .and_then(|x| x.skill_mods.as_ref())
        .map_or(0.0, |s| s.or0(skill));
    for a in e.effects() {
        if a.is("racialOverride") && !a.ended {
            m += a.skill_mods.as_ref().map_or(0.0, |s| s.or0(skill));
        }
    }
    m + e
        .mods
        .as_ref()
        .and_then(|x| x.skills.as_ref())
        .map_or(0.0, |s| s.or0(skill))
}

/// `skillValue(entity, id)`: what a formula reads (the softcap's effective value, mentored, plus the mods).
pub fn skill_value(e: &Character, skill: usize) -> f64 {
    if let Some(v) = pinned(e, skill) {
        return v;
    }
    let base = master_capped_skill(e, permanent_skill_value(e, skill), Some(skill));
    effective_skill(mentored_skill(e, base)) + skill_mod_of(e, skill)
}

/// `displaySkillValue(entity, id)`: what a screen prints (0..200, mentored, plus the mods).
pub fn display_skill_value(e: &Character, skill: usize) -> f64 {
    if let Some(v) = pinned(e, skill) {
        return v;
    }
    let base = master_capped_skill(e, permanent_skill_value(e, skill), Some(skill));
    mentored_skill(e, base) + skill_mod_of(e, skill)
}

/// `realSkillValue(entity, id)`: the real value (no mentor cap) plus the mods.
pub fn real_skill_value(e: &Character, skill: usize) -> f64 {
    if let Some(v) = pinned(e, skill) {
        return v;
    }
    permanent_skill_value(e, skill) + skill_mod_of(e, skill)
}

/// `skillValueText(entity, id)`: "85 (150)" while mentoring lowers it, "150" otherwise.
pub fn skill_value_text(e: &Character, skill: usize) -> String {
    // a pin is printed as the save holds it (`String(true)` is "true")
    if let Some(o) = e
        .skill_overrides
        .as_ref()
        .filter(|o| o.get(skill).is_some())
    {
        return o.raw(skill).to_js_string();
    }
    let shown = display_skill_value(e, skill);
    let real = real_skill_value(e, skill);
    // `!==`: NaN is never equal to itself, here as in the JS
    if real != shown {
        format!("{} ({})", js_number(shown), js_number(real))
    } else {
        js_number(shown)
    }
}

/// `String(n)`.
pub fn js_number(n: f64) -> String {
    crate::js::number_to_string(n)
}

/// `raisedWords(entity)`: mints two zero words for a missing or short list. `None` for a number, string or
/// boolean, which the JS keeps and cannot write to.
fn raised_words(e: &mut Character) -> Option<&mut Vec<JsNum>> {
    let mint = match &e.skills_recently_raised {
        Bank::None => true,
        Bank::List(w) => w.len() < SKILLS_RECENTLY_RAISED_WORDS,
        _ => false,
    };
    if mint {
        e.skills_recently_raised = Bank::List(vec![JsNum::Num(0.0); SKILLS_RECENTLY_RAISED_WORDS]);
    }
    e.skills_recently_raised.entries_mut()
}

/// A word as the bit operators read it (ToInt32: an old save's negative int32 and a fresh uint32 alike).
fn word(w: &[JsNum], i: usize) -> u32 {
    w.get(i).map_or(0, |v| js::to_int32(v.num()) as u32)
}

/// `getSkillRecentlyIncreased(entity, id)`: the skill went up since the sheet was last closed. Mints the words
/// as the JS does when the character has none.
pub fn get_skill_recently_increased(e: &mut Character, skill: usize) -> bool {
    raised_words(e).is_some_and(|w| word(w, skill / 32) & (1u32 << (skill % 32)) != 0)
}

/// `setSkillRecentlyIncreased(entity, id)`. `None` where the JS throws (the words are a primitive).
pub fn set_skill_recently_increased(e: &mut Character, skill: usize) -> Option<()> {
    let w = raised_words(e)?;
    // an id past the minted words is not a skill; growing to it could ask for gigabytes
    if skill >= SKILLS_RECENTLY_RAISED_WORDS * 32 {
        return Some(());
    }
    let i = skill / 32;
    if w.len() <= i {
        w.resize(i + 1, JsNum::Undefined);
    }
    w[i] = JsNum::Num(f64::from(word(w, i) | (1u32 << (skill % 32))));
    Some(())
}

/// `resetSkillsRecentlyRaised(entity)`. `None` where the JS throws: a primitive, or an object (it has no `fill`).
pub fn reset_skills_recently_raised(e: &mut Character) -> Option<()> {
    raised_words(e)?;
    let Bank::List(w) = &mut e.skills_recently_raised else {
        return None;
    };
    w.fill(JsNum::Num(0.0));
    Some(())
}

/// `levelUpSkillSum(entity)`: primaries + majors - the lowest major + the highest minor, each at its effective
/// value. `None` where the JS throws (no class, or no skill list).
pub fn level_up_skill_sum(e: &Character) -> Option<f64> {
    let c = e.career.as_ref()?;
    let (p, m, n) = (
        c.primary_skills.as_ref()?,
        c.major_skills.as_ref(),
        c.minor_skills.as_ref(),
    );
    // `entity.skills[id]` throws only where `skills` is null or undefined; a flat number reads undefined
    let v = |id: &JsNum| -> Option<f64> {
        e.skills.as_ref()?;
        Some(effective_skill(master_capped_skill_key(
            e,
            e.skill_at(id).num(),
            Some(id),
        )))
    };
    let mut sum = 0.0;
    for s in p {
        sum += v(s)?;
    }
    let mut lowest_major = f64::INFINITY;
    for s in m? {
        let x = v(s)?;
        sum += x;
        if x < lowest_major {
            lowest_major = x;
        }
    }
    sum -= lowest_major;
    let mut highest_minor = f64::NEG_INFINITY;
    for s in n? {
        let x = v(s)?;
        if x > highest_minor {
            highest_minor = x;
        }
    }
    Some(sum + highest_minor)
}

/// `JUMP_SPELL_MULTIPLIER`.
pub const JUMP_SPELL_MULTIPLIER: f64 = 0.6;
/// `ATHLETICISM_MULTIPLIER`.
pub const ATHLETICISM_MULTIPLIER: f64 = 0.1;
/// `IMPROVED_ATHLETICISM_MULTIPLIER`.
pub const IMPROVED_ATHLETICISM_MULTIPLIER: f64 = 0.1;

/// `isEnhancedJumping(entity)`: a Jumping effect is listed (ended or not, as the JS reads it).
pub fn is_enhanced_jumping(e: &Character) -> bool {
    e.effects().iter().any(|a| a.is("jumping"))
}

/// `jumpSpeedMultiplier(entity)`: AcrobatMotor's liftoff multiplier, which the motor reads.
pub fn jump_speed_multiplier(e: &Character) -> f64 {
    let mut m = 1.0 + (skill_value(e, id::JUMPING) * 0.5) / 100.0;
    if is_enhanced_jumping(e) {
        m += JUMP_SPELL_MULTIPLIER;
    }
    let bits = e.career.as_ref().map_or(0, |c| {
        i64::from(js::to_int32(
            c.ability_flags_and_spell_points_bitfield.or(0.0),
        ))
    });
    let athleticism = crate::special::SPECIAL_ABILITY_BITS.athleticism;
    if bits & athleticism == athleticism {
        m += ATHLETICISM_MULTIPLIER;
        if e.enchant_mods
            .as_ref()
            .is_some_and(|x| x.improved_athleticism)
        {
            m += IMPROVED_ATHLETICISM_MULTIPLIER;
        }
    }
    m
}
