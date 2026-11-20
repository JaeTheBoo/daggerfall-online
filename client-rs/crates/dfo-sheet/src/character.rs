//! The character as the sheet rules read it: the fields of the JS entity (and of the save that carries it) that
//! the attribute, skill, level and effect rules touch. Field names follow the JS (`camelCase`, and the
//! underscored live fields such as `_mods`), so a save or a home's record deserializes straight into it.
//!
//! The class fields (`Career`) are plain data here. The game's own classes come from CLASS*.CFG, which the
//! ARENA2 readers in `dfo-assets` will read; they fill a `Career` the same way the JS ClassFile fills its career.

use serde::Deserialize;
use std::collections::BTreeMap;

/// The eight attributes, in DFCareer.Stats order (`STAT_KEYS_ORDER`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[allow(missing_docs)]
pub enum Stat {
    Strength = 0,
    Intelligence = 1,
    Willpower = 2,
    Agility = 3,
    Endurance = 4,
    Personality = 5,
    Speed = 6,
    Luck = 7,
}

impl Stat {
    /// Every attribute, in `STAT_KEYS_ORDER`.
    pub const ALL: [Stat; 8] = [
        Stat::Strength,
        Stat::Intelligence,
        Stat::Willpower,
        Stat::Agility,
        Stat::Endurance,
        Stat::Personality,
        Stat::Speed,
        Stat::Luck,
    ];

    /// The key the JS and the save spell the attribute with.
    pub fn key(self) -> &'static str {
        STAT_KEYS[self as usize]
    }

    /// The attribute a key names, or `None`.
    pub fn from_key(key: &str) -> Option<Stat> {
        STAT_KEYS
            .iter()
            .position(|k| *k == key)
            .map(|i| Stat::ALL[i])
    }
}

/// `STAT_KEYS_ORDER`.
pub const STAT_KEYS: [&str; 8] = [
    "strength",
    "intelligence",
    "willpower",
    "agility",
    "endurance",
    "personality",
    "speed",
    "luck",
];

/// A value per attribute, as a JS object keyed by attribute name; a key absent or null is `None`. Unknown keys
/// are ignored. A null is remembered apart, because JS arithmetic reads it as 0 where it reads an absent one as NaN.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PerStat {
    values: [Option<f64>; 8],
    nulls: [bool; 8],
}

impl PerStat {
    /// `map[stat]`, `None` where absent or null.
    pub fn get(&self, stat: Stat) -> Option<f64> {
        self.values[stat as usize]
    }

    /// `map[stat] ?? 0`.
    pub fn or0(&self, stat: Stat) -> f64 {
        self.get(stat).unwrap_or(0.0)
    }

    /// `map[stat]` in JS arithmetic: null is 0, absent is NaN.
    pub fn arith(&self, stat: Stat) -> f64 {
        match self.get(stat) {
            Some(v) => v,
            None if self.nulls[stat as usize] => 0.0,
            None => f64::NAN,
        }
    }

    /// Writes one attribute.
    pub fn set(&mut self, stat: Stat, v: f64) {
        self.values[stat as usize] = Some(v);
        self.nulls[stat as usize] = false;
    }
}

impl<'de> Deserialize<'de> for PerStat {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let m: BTreeMap<String, Option<f64>> = BTreeMap::deserialize(d)?;
        let mut out = PerStat::default();
        for (k, v) in m {
            if let Some(s) = Stat::from_key(&k) {
                out.values[s as usize] = v;
                out.nulls[s as usize] = v.is_none();
            }
        }
        Ok(out)
    }
}

/// A value per skill id, as a JS object keyed by the id (`{ "22": 15 }`); absent or null is `None`.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(transparent)]
pub struct PerSkill(pub BTreeMap<usize, Option<f64>>);

impl PerSkill {
    /// `map[id]`, `None` where absent or null.
    pub fn get(&self, id: usize) -> Option<f64> {
        self.0.get(&id).copied().flatten()
    }

    /// `map[id] ?? 0`.
    pub fn or0(&self, id: usize) -> f64 {
        self.get(id).unwrap_or(0.0)
    }
}

/// `entity.skills`: the player's 35 values, or a foe's one flat number (SetEnemyCareer).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum Skills {
    /// Every skill the same value (a foe).
    Flat(f64),
    /// One value a skill, by id; a null entry is `None`.
    List(Vec<Option<f64>>),
}

/// The class: its skill groups and the numbers the sheet reads (DFCareer).
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Career {
    /// The class name.
    pub name: Option<String>,
    /// The three primary skill ids.
    pub primary_skills: Vec<usize>,
    /// The three major skill ids.
    pub major_skills: Vec<usize>,
    /// The six minor skill ids.
    pub minor_skills: Vec<usize>,
    /// The career's advancement multiplier (two decimals).
    pub advancement_multiplier: Option<f64>,
    /// Special abilities in the low byte, the spell point multiplier in bits 10..12.
    pub ability_flags_and_spell_points_bitfield: Option<i64>,
    /// The class's health a level.
    pub hit_points_per_level: Option<f64>,
}

/// One entry of `entity.activeEffects`: an effect on the character, as the page and the save hold it.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ActiveEffect {
    /// The entry's kind (`fortifyAttribute`, `invisNormal`, `disease`, ...).
    pub kind: Option<String>,
    /// The effect has run out but is still listed.
    pub ended: bool,
    /// A marker of an effect a game server holds on the body (servedSpell.js): the room's, not the sheet's.
    pub served: bool,
    /// The attribute a Fortify, Drain or Transfer entry acts on.
    pub stat: Option<String>,
    /// The entry's magnitude.
    pub magnitude: Option<f64>,
    /// A signed per-attribute map (disease, poison, racial override, artifact, survival).
    pub stat_mods: Option<PerStat>,
    /// The entry's lift of an attribute's ceiling (the Mace of Molag Bal).
    pub stat_max_mods: Option<PerStat>,
    /// Per-skill mods (the racial override's +30).
    pub skill_mods: Option<PerSkill>,
    /// A poison's state (`waiting` before it acts).
    pub state: Option<String>,
    /// The classic effect type.
    #[serde(rename = "type")]
    pub effect_type: Option<i64>,
    /// The classic effect sub-type.
    pub sub_type: Option<i64>,
    /// The magic rounds left, as the spell icons show them.
    pub rounds_remaining: Option<f64>,
}

impl ActiveEffect {
    /// `a.kind === kind`.
    pub fn is(&self, kind: &str) -> bool {
        self.kind.as_deref() == Some(kind)
    }
}

/// `entity._mentor`: the profile mentoring lays over a character (mentorMode.js mentorProfile).
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Mentor {
    /// The share of a skill's points above the baseline the mentor keeps.
    pub skill_factor: Option<f64>,
    /// The highest a mentored skill reads.
    pub skill_ceiling: Option<f64>,
    /// The points each attribute is cut by.
    pub stat_cut: Option<PerStat>,
    /// The level the world builds around.
    pub world_level: Option<f64>,
    /// The level the mentor fights at.
    pub level: Option<f64>,
    /// What the build's own powers act at.
    pub power_scale: Option<f64>,
    /// The gear's share.
    pub gear_scale: Option<f64>,
    /// The damage taken multiplier.
    pub damage_taken_mult: Option<f64>,
}

/// `entity._mods`: the sum of the modifier channels (systems/entityMods.js computeEntityMods).
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct EntityMods {
    /// Attribute mods.
    pub stats: Option<PerStat>,
    /// Lifts of an attribute's ceiling.
    pub stat_max: Option<PerStat>,
    /// Skill mods.
    pub skills: Option<PerSkill>,
    /// The carry weight multiplier the folds add.
    pub weight_mult: Option<f64>,
    /// The folds' magicka.
    pub magicka: Option<f64>,
}

/// `entity._enchantMods`: the worn enchantments' fold (enchantments.js).
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct EnchantMods {
    /// Enhances Skill's per-skill mods.
    pub skill_mods: Option<PerSkill>,
    /// Improves Talents' athleticism.
    pub improved_athleticism: bool,
    /// Increased Weight Allowance's multiplier.
    pub weight_allowance_mult: Option<f64>,
}

/// The online layer a page lays on its character (systems/renownLayer.js): Renown's level and the Firmament's
/// extra health, magicka and Endurance. The JS keeps it beside the entity in a WeakMap; here it rides the
/// character, never saved.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OnlineLayer {
    /// The Renown level the layer was last put on for; `None` with the layer off.
    pub level: Option<f64>,
    /// The Firmament's `{ hp, mp, end }`; `None` for none.
    pub extra: Option<LayerExtra>,
}

/// The Firmament's part of the online layer.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LayerExtra {
    /// Health, whole.
    pub hp: f64,
    /// Magicka, whole.
    pub mp: f64,
    /// Endurance the health floor reads.
    pub end: f64,
}

/// The character the sheet rules read.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Character {
    /// The player's own character (Master Skills caps only a player's skills).
    pub is_player: bool,
    /// The permanent attributes.
    pub stats: Option<PerStat>,
    /// The permanent skills.
    pub skills: Option<Skills>,
    /// Per-skill pins over either skills shape.
    pub skill_overrides: Option<PerSkill>,
    /// The class.
    pub career: Option<Career>,
    /// The level.
    pub level: Option<f64>,
    /// Played online (Master Skills always on, the online level climb).
    #[serde(rename = "_online")]
    pub online: bool,
    /// Master Skills switched on offline.
    pub master_skills: bool,
    /// The skills mastered (each may climb past 100).
    pub mastered_skills: Option<Vec<i64>>,
    /// Mentoring's profile.
    #[serde(rename = "_mentor")]
    pub mentor: Option<Mentor>,
    /// A pupil beside a mentor.
    #[serde(rename = "_pupil")]
    pub pupil: bool,
    /// The effects on the character.
    pub active_effects: Option<Vec<ActiveEffect>>,
    /// The modifier channels.
    #[serde(rename = "_mods")]
    pub mods: Option<EntityMods>,
    /// The enchantment fold.
    #[serde(rename = "_enchantMods")]
    pub enchant_mods: Option<EnchantMods>,
    /// Character creation finished.
    pub chargen_done: bool,
    /// The skill use tallies.
    pub skill_uses: Option<Vec<f64>>,
    /// The banked progress of each skill past 100.
    pub skill_progress: Option<Vec<f64>>,
    /// The reflexes setting (0..4).
    pub reflexes: Option<f64>,
    /// The classic minute of the last raise check.
    pub last_skill_check_time: Option<f64>,
    /// The level-up skill sum at creation.
    pub starting_level_up_skill_sum: Option<f64>,
    /// The level-up skill sum held.
    pub current_level_up_skill_sum: Option<f64>,
    /// The stored maximum health (DaggerfallEntity's raw `maxHealth`).
    pub max_health: Option<f64>,
    /// The lycanthrope's limiter on the maximum.
    pub max_health_limiter: Option<f64>,
    /// Renown's online health.
    pub renown_hp: Option<f64>,
    /// The Spire's Stoneskin.
    pub spire_hp: Option<f64>,
    /// The stored maximum magicka (read only without a class).
    pub max_magicka: Option<f64>,
    /// The maximum magicka's modifier.
    pub max_magicka_modifier: Option<f64>,
    /// Renown's online magicka.
    pub renown_mp: Option<f64>,
    /// The online health floor's share of the layer.
    pub even_hp: Option<f64>,
    /// Current health.
    pub health: Option<f64>,
    /// Current magicka.
    pub magicka: Option<f64>,
    /// Current fatigue (x64 units).
    pub fatigue: Option<f64>,
    /// The character's id.
    pub character_id: Option<String>,
    /// The two words of skills raised since the sheet was last closed.
    pub skills_recently_raised: Option<Vec<u32>>,
    /// A staff event's mini boss (never held).
    pub staff_boss: bool,
    /// A staff member steering an event's boss.
    pub staff_pilot: bool,
    /// A level-up is owed.
    pub ready_to_level_up: Option<bool>,
    /// The level the owed level-up takes the character to.
    pub pending_level: Option<f64>,
    /// The owed level-up's bonus pool.
    pub pending_bonus_pool: Option<f64>,
    /// The Oghma Infinium's latch.
    pub oghma_level_up: bool,
    /// `"virtue"` for the Oblivion leveling.
    pub leveling_system: Option<String>,
    /// The pack, as the save carries it (the sheet slice reads `uid` and `equipSlot`).
    pub items: Option<Vec<serde_json::Value>>,
    /// The online layer (never saved).
    #[serde(skip)]
    pub layer: OnlineLayer,
}

impl Character {
    /// `entity.stats?.[stat] ?? 0`.
    pub fn stat(&self, stat: Stat) -> f64 {
        self.stats.as_ref().map_or(0.0, |s| s.or0(stat))
    }

    /// `entity.level ?? 1`.
    pub fn level_or1(&self) -> f64 {
        self.level.unwrap_or(1.0)
    }

    /// The live effect list, empty when there is none.
    pub fn effects(&self) -> &[ActiveEffect] {
        self.active_effects.as_deref().unwrap_or(&[])
    }

    /// `Array.isArray(entity.skills) ? entity.skills : null`.
    pub fn skill_list(&self) -> Option<&Vec<Option<f64>>> {
        match &self.skills {
            Some(Skills::List(l)) => Some(l),
            _ => None,
        }
    }

    /// `entity.skills[id]` as arithmetic reads it: a null entry is 0, an entry past the list (or a flat number's)
    /// is `undefined`, which is NaN.
    pub fn skill_or_nan(&self, id: usize) -> f64 {
        match self.skill_list().and_then(|l| l.get(id)) {
            Some(v) => v.unwrap_or(0.0),
            None => f64::NAN,
        }
    }

    /// `entity.skills?.[id] ?? 0` for a list (a flat number has no entries).
    pub fn skill_or0(&self, id: usize) -> f64 {
        self.skill_list()
            .and_then(|l| l.get(id).copied().flatten())
            .unwrap_or(0.0)
    }
}
