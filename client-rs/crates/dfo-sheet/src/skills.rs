//! The skills model (src/systems/skills.js): the 35 skills, what each reads in a formula and on a screen, the
//! level-up skill sum, the jump multiplier and the "raised since the sheet was closed" marks.

use crate::character::{Character, Skills};
use crate::master::master_capped_skill;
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

fn pinned(e: &Character, skill: usize) -> Option<f64> {
    e.skill_overrides.as_ref().and_then(|o| o.get(skill))
}

/// `permanentSkillValue(entity, id)`: the stored value, no effect mods.
pub fn permanent_skill_value(e: &Character, skill: usize) -> f64 {
    if let Some(v) = pinned(e, skill) {
        return v;
    }
    match &e.skills {
        Some(Skills::Flat(v)) => *v,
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
    let shown = display_skill_value(e, skill);
    let real = real_skill_value(e, skill);
    // `!==`: NaN is never equal to itself, here as in the JS
    if real != shown {
        format!("{} ({})", js_number(shown), js_number(real))
    } else {
        js_number(shown)
    }
}

/// `String(n)` for the numbers a sheet prints.
pub fn js_number(n: f64) -> String {
    if n.is_nan() {
        "NaN".into()
    } else if n.is_infinite() {
        if n > 0.0 { "Infinity" } else { "-Infinity" }.into()
    } else if n == n.trunc() && n.abs() < 1e21 {
        format!("{}", n as i64)
    } else {
        // the shortest form that reads back the same, as JS prints it (between 1e-7 and 1e21)
        format!("{n}")
    }
}

fn raised_words(e: &mut Character) -> &mut Vec<u32> {
    let w = e.skills_recently_raised.get_or_insert_with(Vec::new);
    if w.len() < SKILLS_RECENTLY_RAISED_WORDS {
        *w = vec![0; SKILLS_RECENTLY_RAISED_WORDS];
    }
    w
}

/// `getSkillRecentlyIncreased(entity, id)`: the skill went up since the sheet was last closed. Mints the words
/// as the JS does when the character has none.
pub fn get_skill_recently_increased(e: &mut Character, skill: usize) -> bool {
    let w = raised_words(e);
    w.get(skill / 32)
        .is_some_and(|word| word & (1u32 << (skill % 32)) != 0)
}

/// `setSkillRecentlyIncreased(entity, id)`.
pub fn set_skill_recently_increased(e: &mut Character, skill: usize) {
    // an id past the minted words is not a skill; growing to it could ask for gigabytes
    if skill >= SKILLS_RECENTLY_RAISED_WORDS * 32 {
        return;
    }
    let w = raised_words(e);
    if w.len() <= skill / 32 {
        w.resize(skill / 32 + 1, 0);
    }
    w[skill / 32] |= 1u32 << (skill % 32);
}

/// `resetSkillsRecentlyRaised(entity)`.
pub fn reset_skills_recently_raised(e: &mut Character) {
    raised_words(e).fill(0);
}

/// `levelUpSkillSum(entity)`: primaries + majors - the lowest major + the highest minor, each at its effective
/// value. `None` where the JS throws (no class, or no skill list).
pub fn level_up_skill_sum(e: &Character) -> Option<f64> {
    let c = e.career.as_ref()?;
    // `entity.skills[id]` throws only where `skills` is null or undefined; a flat number reads undefined
    e.skills.as_ref()?;
    let v =
        |skill: usize| effective_skill(master_capped_skill(e, e.skill_or_nan(skill), Some(skill)));
    let mut sum = 0.0;
    for &s in &c.primary_skills {
        sum += v(s);
    }
    let mut lowest_major = f64::INFINITY;
    for &s in &c.major_skills {
        let x = v(s);
        sum += x;
        if x < lowest_major {
            lowest_major = x;
        }
    }
    sum -= lowest_major;
    let mut highest_minor = f64::NEG_INFINITY;
    for &s in &c.minor_skills {
        let x = v(s);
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
    let bits = e
        .career
        .as_ref()
        .and_then(|c| c.ability_flags_and_spell_points_bitfield)
        .unwrap_or(0);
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
