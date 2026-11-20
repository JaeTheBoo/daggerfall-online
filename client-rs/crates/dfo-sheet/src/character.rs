//! The character as the sheet rules read it: the fields of the JS entity (and of the save that carries it) that
//! the attribute, skill, level and effect rules touch. Field names follow the JS (`camelCase`, and the
//! underscored live fields such as `_mods`), so a save or a home's record deserializes straight into it.
//!
//! The class fields (`Career`) are plain data here. The game's own classes come from CLASS*.CFG, which the
//! ARENA2 readers in `dfo-assets` will read; they fill a `Career` the same way the JS ClassFile fills its career.

use crate::jsval::{self, JsNum};
use serde::{Deserialize, Deserializer};
use serde_json::Value;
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

/// A value per attribute, as a JS object keyed by attribute name. Unknown keys are ignored; anything but an
/// object holds no attribute.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PerStat {
    values: [JsNum; 8],
}

impl PerStat {
    /// `map[stat]` as `??` reads it: `None` where absent or null.
    pub fn get(&self, stat: Stat) -> Option<f64> {
        self.values[stat as usize].opt()
    }

    /// `map[stat]`, the JS value.
    pub fn raw(&self, stat: Stat) -> &JsNum {
        &self.values[stat as usize]
    }

    /// `map[stat] ?? 0`.
    pub fn or0(&self, stat: Stat) -> f64 {
        self.get(stat).unwrap_or(0.0)
    }

    /// `map[stat]` in JS arithmetic: null is 0, absent is NaN.
    pub fn arith(&self, stat: Stat) -> f64 {
        self.values[stat as usize].num()
    }

    /// Writes one attribute.
    pub fn set(&mut self, stat: Stat, v: f64) {
        self.values[stat as usize] = JsNum::Num(v);
    }
}

impl<'de> Deserialize<'de> for PerStat {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let mut out = PerStat::default();
        if let Value::Object(m) = Value::deserialize(d)? {
            for (k, v) in m {
                if let Some(s) = Stat::from_key(&k) {
                    out.values[s as usize] = JsNum::from_value(&v);
                }
            }
        }
        Ok(out)
    }
}

/// A value per skill id, as a JS object keyed by the id (`{ "22": 15 }`) or an array. Keys that are no index are
/// kept out: no skill id reads them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PerSkill(pub BTreeMap<usize, JsNum>);

impl PerSkill {
    /// `map[id]` as `??` reads it: `None` where absent or null.
    pub fn get(&self, id: usize) -> Option<f64> {
        self.0.get(&id).and_then(JsNum::opt)
    }

    /// `map[id]`, the JS value.
    pub fn raw(&self, id: usize) -> JsNum {
        self.0.get(&id).cloned().unwrap_or_default()
    }

    /// `map[id] ?? 0`.
    pub fn or0(&self, id: usize) -> f64 {
        self.get(id).unwrap_or(0.0)
    }
}

impl<'de> Deserialize<'de> for PerSkill {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let mut out = BTreeMap::new();
        match Value::deserialize(d)? {
            Value::Object(m) => {
                for (k, v) in m {
                    if let Some(i) = JsNum::Str(k).as_index() {
                        out.insert(i, JsNum::from_value(&v));
                    }
                }
            }
            Value::Array(a) => {
                for (i, v) in a.iter().enumerate() {
                    out.insert(i, JsNum::from_value(v));
                }
            }
            _ => {}
        }
        Ok(PerSkill(out))
    }
}

/// `entity.skills`: the player's 35 values, or a foe's one flat number (SetEnemyCareer).
#[derive(Clone, Debug, PartialEq)]
pub enum Skills {
    /// Neither an array nor an object: a foe's flat number, or anything else a save holds there.
    Flat(JsNum),
    /// One value a skill, by id.
    List(Vec<JsNum>),
    /// An object keyed by skill id: `skills[id]` reads it, `Array.isArray` does not.
    Map(PerSkill),
}

impl<'de> Deserialize<'de> for Skills {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = Value::deserialize(d)?;
        Ok(match jsval::list_of(&v) {
            Some(l) => Skills::List(l),
            None if v.is_object() => Skills::Map(serde_json::from_value(v).unwrap_or_default()),
            None => Skills::Flat(JsNum::from_value(&v)),
        })
    }
}

/// The class: its skill groups and the numbers the sheet reads (DFCareer).
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Career {
    /// The class name.
    #[serde(deserialize_with = "jsval::string")]
    pub name: Option<String>,
    /// The three primary skill ids.
    #[serde(deserialize_with = "jsval::num_list")]
    pub primary_skills: Option<Vec<JsNum>>,
    /// The three major skill ids.
    #[serde(deserialize_with = "jsval::num_list")]
    pub major_skills: Option<Vec<JsNum>>,
    /// The six minor skill ids.
    #[serde(deserialize_with = "jsval::num_list")]
    pub minor_skills: Option<Vec<JsNum>>,
    /// The career's advancement multiplier (two decimals).
    pub advancement_multiplier: JsNum,
    /// Special abilities in the low byte, the spell point multiplier in bits 10..12.
    pub ability_flags_and_spell_points_bitfield: JsNum,
    /// The class's health a level.
    pub hit_points_per_level: JsNum,
    /// The save held a falsy non-object here (`0`, `false`, `''`): property reads find nothing, and a truthiness
    /// test reads no class.
    #[serde(skip)]
    pub falsy: bool,
}

/// One entry of `entity.activeEffects`: an effect on the character, as the page and the save hold it.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ActiveEffect {
    /// The entry's kind (`fortifyAttribute`, `invisNormal`, `disease`, ...).
    #[serde(deserialize_with = "jsval::string")]
    pub kind: Option<String>,
    /// The effect has run out but is still listed.
    #[serde(deserialize_with = "jsval::truthy")]
    pub ended: bool,
    /// A marker of an effect a game server holds on the body (servedSpell.js): the room's, not the sheet's.
    #[serde(deserialize_with = "jsval::truthy")]
    pub served: bool,
    /// The JS throws reading this entry: a null entry, or the stand-in for a list it cannot iterate.
    #[serde(skip)]
    pub unreadable: bool,
    /// The attribute a Fortify, Drain or Transfer entry acts on.
    #[serde(deserialize_with = "jsval::string")]
    pub stat: Option<String>,
    /// The entry's magnitude.
    pub magnitude: JsNum,
    /// A signed per-attribute map (disease, poison, racial override, artifact, survival).
    pub stat_mods: Option<PerStat>,
    /// The entry's lift of an attribute's ceiling (the Mace of Molag Bal).
    pub stat_max_mods: Option<PerStat>,
    /// Per-skill mods (the racial override's +30).
    pub skill_mods: Option<PerSkill>,
    /// A poison's state (`waiting` before it acts).
    #[serde(deserialize_with = "jsval::string")]
    pub state: Option<String>,
    /// The classic effect type.
    #[serde(rename = "type")]
    pub effect_type: JsNum,
    /// The classic effect sub-type.
    pub sub_type: JsNum,
    /// The magic rounds left, as the spell icons show them.
    pub rounds_remaining: JsNum,
}

impl Career {
    /// A skill group's list, empty where the save holds none.
    pub fn group(list: &Option<Vec<JsNum>>) -> &[JsNum] {
        list.as_deref().unwrap_or(&[])
    }

    /// `list.includes(id)`: strict, so only the number `id` matches.
    pub fn group_has(list: &Option<Vec<JsNum>>, id: usize) -> bool {
        Career::group(list).iter().any(|v| v.is(id as f64))
    }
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
    pub skill_factor: JsNum,
    /// The highest a mentored skill reads.
    pub skill_ceiling: JsNum,
    /// The points each attribute is cut by.
    pub stat_cut: Option<PerStat>,
    /// The level the world builds around.
    pub world_level: JsNum,
    /// The level the mentor fights at.
    pub level: JsNum,
    /// What the build's own powers act at.
    pub power_scale: JsNum,
    /// The gear's share.
    pub gear_scale: JsNum,
    /// The damage taken multiplier.
    pub damage_taken_mult: JsNum,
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
    pub weight_mult: JsNum,
    /// The folds' magicka.
    pub magicka: JsNum,
}

/// `entity._enchantMods`: the worn enchantments' fold (enchantments.js).
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct EnchantMods {
    /// Enhances Skill's per-skill mods.
    pub skill_mods: Option<PerSkill>,
    /// Improves Talents' athleticism.
    #[serde(deserialize_with = "jsval::truthy")]
    pub improved_athleticism: bool,
    /// Increased Weight Allowance's multiplier.
    pub weight_allowance_mult: JsNum,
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

/// A list field the JS reads and writes by index (`skillProgress`, `skillsRecentlyRaised`).
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Bank {
    /// Null or absent (or, for the raised words, any value the JS replaces before use).
    #[default]
    None,
    /// An array's entries.
    List(Vec<JsNum>),
    /// An object's index keys, held as a list. The JS writes keys onto it, and it has no `fill` or `length`.
    Keys(Vec<JsNum>),
    /// A number, string or boolean: a write to it throws (ESM is strict mode), and an index reads undefined.
    Fixed,
}

/// The highest object key read as a list index. shortcut: a key past it is dropped; the rules read 35 skills, and a
/// save would need a larger tally list to reach it.
const BANK_KEYS: usize = 4096;

impl Bank {
    /// `list?.[i]`.
    pub fn at(&self, i: usize) -> JsNum {
        match self {
            Bank::List(l) | Bank::Keys(l) => l.get(i).cloned().unwrap_or_default(),
            _ => JsNum::Undefined,
        }
    }

    /// The entries a write lands in; `None` where the write throws or there is nothing yet.
    pub fn entries_mut(&mut self) -> Option<&mut Vec<JsNum>> {
        match self {
            Bank::List(l) | Bank::Keys(l) => Some(l),
            _ => None,
        }
    }

    /// `skillProgress` as `??=` keeps it: null makes a list, any other primitive is kept.
    fn read(v: &Value) -> Bank {
        match v {
            Value::Null => Bank::None,
            Value::Array(_) => Bank::List(jsval::list_of(v).unwrap_or_default()),
            Value::Object(o) => {
                let mut l = Vec::new();
                for (k, x) in o {
                    if let Some(i) = JsNum::Str(k.clone()).as_index().filter(|&i| i < BANK_KEYS) {
                        if l.len() <= i {
                            l.resize(i + 1, JsNum::Undefined);
                        }
                        l[i] = JsNum::from_value(x);
                    }
                }
                Bank::Keys(l)
            }
            _ => Bank::Fixed,
        }
    }
}

impl<'de> Deserialize<'de> for Bank {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(Bank::read(&Value::deserialize(d)?))
    }
}

/// `deserialize_with` for `skillsRecentlyRaised`: `raisedWords` replaces a falsy value and anything shorter than
/// two words (an array, a one-character string); a truthy number or boolean has no length and is kept.
fn raised_words<'de, D: Deserializer<'de>>(d: D) -> Result<Bank, D::Error> {
    let v = Value::deserialize(d)?;
    Ok(match &v {
        _ if !JsNum::from_value(&v).truthy() => Bank::None,
        Value::String(s) if s.encode_utf16().count() < 2 => Bank::None,
        _ => Bank::read(&v),
    })
}

/// The character the sheet rules read.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Character {
    /// The player's own character (Master Skills caps only a player's skills).
    #[serde(deserialize_with = "jsval::truthy")]
    pub is_player: bool,
    /// The permanent attributes.
    pub stats: Option<PerStat>,
    /// The permanent skills.
    pub skills: Option<Skills>,
    /// Per-skill pins over either skills shape.
    pub skill_overrides: Option<PerSkill>,
    /// The class.
    #[serde(deserialize_with = "career")]
    pub career: Option<Career>,
    /// The level.
    pub level: JsNum,
    /// Played online (Master Skills always on, the online level climb).
    #[serde(rename = "_online")]
    #[serde(deserialize_with = "jsval::strict_true")]
    pub online: bool,
    /// Master Skills switched on offline.
    #[serde(deserialize_with = "jsval::strict_true")]
    pub master_skills: bool,
    /// The skills mastered (each may climb past 100).
    #[serde(deserialize_with = "jsval::loose_list")]
    pub mastered_skills: Option<Vec<JsNum>>,
    /// Mentoring's profile.
    #[serde(rename = "_mentor")]
    #[serde(deserialize_with = "jsval::object")]
    pub mentor: Option<Mentor>,
    /// A pupil beside a mentor.
    #[serde(rename = "_pupil")]
    #[serde(deserialize_with = "jsval::truthy")]
    pub pupil: bool,
    /// The effects on the character.
    #[serde(deserialize_with = "effect_list")]
    pub active_effects: Option<Vec<ActiveEffect>>,
    /// The modifier channels.
    #[serde(rename = "_mods")]
    #[serde(deserialize_with = "jsval::object")]
    pub mods: Option<EntityMods>,
    /// The enchantment fold.
    #[serde(rename = "_enchantMods")]
    #[serde(deserialize_with = "jsval::object")]
    pub enchant_mods: Option<EnchantMods>,
    /// Character creation finished.
    #[serde(deserialize_with = "jsval::truthy")]
    pub chargen_done: bool,
    /// The skill use tallies.
    #[serde(deserialize_with = "jsval::loose_list")]
    pub skill_uses: Option<Vec<JsNum>>,
    /// The banked progress of each skill past 100.
    pub skill_progress: Bank,
    /// The reflexes setting (0..4).
    pub reflexes: JsNum,
    /// The classic minute of the last raise check.
    pub last_skill_check_time: JsNum,
    /// The level-up skill sum at creation.
    pub starting_level_up_skill_sum: JsNum,
    /// The level-up skill sum held.
    pub current_level_up_skill_sum: JsNum,
    /// The stored maximum health (DaggerfallEntity's raw `maxHealth`).
    pub max_health: JsNum,
    /// The lycanthrope's limiter on the maximum.
    pub max_health_limiter: JsNum,
    /// Renown's online health.
    pub renown_hp: JsNum,
    /// The Spire's Stoneskin.
    pub spire_hp: JsNum,
    /// The stored maximum magicka (read only without a class).
    pub max_magicka: JsNum,
    /// The maximum magicka's modifier.
    pub max_magicka_modifier: JsNum,
    /// Renown's online magicka.
    pub renown_mp: JsNum,
    /// The online health floor's share of the layer.
    pub even_hp: JsNum,
    /// Current health.
    pub health: JsNum,
    /// Current magicka.
    pub magicka: JsNum,
    /// Current fatigue (x64 units).
    pub fatigue: JsNum,
    /// The character's id.
    pub character_id: JsNum,
    /// The two words of skills raised since the sheet was last closed.
    #[serde(deserialize_with = "raised_words")]
    pub skills_recently_raised: Bank,
    /// A staff event's mini boss (never held).
    #[serde(deserialize_with = "jsval::truthy")]
    pub staff_boss: bool,
    /// A staff member steering an event's boss.
    #[serde(deserialize_with = "jsval::truthy")]
    pub staff_pilot: bool,
    /// A level-up is owed.
    pub ready_to_level_up: JsNum,
    /// The level the owed level-up takes the character to.
    pub pending_level: JsNum,
    /// The owed level-up's bonus pool.
    pub pending_bonus_pool: JsNum,
    /// The Oghma Infinium's latch.
    #[serde(deserialize_with = "jsval::truthy")]
    pub oghma_level_up: bool,
    /// `"virtue"` for the Oblivion leveling.
    #[serde(deserialize_with = "jsval::string")]
    pub leveling_system: Option<String>,
    /// The pack, as the save carries it (the sheet slice reads `uid` and `equipSlot`).
    pub items: Option<Value>,
    /// The online layer (never saved).
    #[serde(skip)]
    pub layer: OnlineLayer,
}

/// `deserialize_with` for `career`: as `jsval::object`, but a falsy primitive is kept (marked), because the JS
/// reads its properties without throwing where a truthiness test reads no class.
fn career<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Career>, D::Error> {
    let v = Value::deserialize(d)?;
    Ok(match &v {
        Value::Null => None,
        Value::Object(_) => serde_json::from_value(v).ok(),
        _ => Some(Career {
            falsy: !JsNum::from_value(&v).truthy(),
            ..Career::default()
        }),
    })
}

impl Character {
    /// `!!entity.career`.
    pub fn has_career(&self) -> bool {
        self.career.as_ref().is_some_and(|c| !c.falsy)
    }

    /// `entity.stats?.[stat] ?? 0`.
    pub fn stat(&self, stat: Stat) -> f64 {
        self.stats.as_ref().map_or(0.0, |s| s.or0(stat))
    }

    /// `entity.level ?? 1`.
    pub fn level_or1(&self) -> f64 {
        self.level.or(1.0)
    }

    /// False when the JS throws walking the effect list (`liveStat` reads `a.kind` on every entry).
    pub fn effects_readable(&self) -> bool {
        !self.effects().iter().any(|a| a.unreadable)
    }

    /// The live effect list, empty when there is none.
    pub fn effects(&self) -> &[ActiveEffect] {
        self.active_effects.as_deref().unwrap_or(&[])
    }

    /// `Array.isArray(entity.skills) ? entity.skills : null`.
    pub fn skill_list(&self) -> Option<&Vec<JsNum>> {
        match &self.skills {
            Some(Skills::List(l)) => Some(l),
            _ => None,
        }
    }

    /// `entity.skills[id]` as arithmetic reads it: a null entry is 0, an entry past the list (or a flat number's)
    /// is `undefined`, which is NaN.
    pub fn skill_or_nan(&self, id: usize) -> f64 {
        self.skill_raw(id).num()
    }

    /// `entity.skills?.[id] ?? 0` for a list (a flat number has no entries).
    pub fn skill_or0(&self, id: usize) -> f64 {
        self.skill_raw(id).or(0.0)
    }

    /// `entity.skills[key]` for a key as a save holds it (a skill id out of a class list).
    pub fn skill_at(&self, key: &JsNum) -> JsNum {
        key.as_index()
            .map_or(JsNum::Undefined, |i| self.skill_raw(i))
    }

    /// `entity.skills?.[id]`, the JS value (undefined past a list's end or for a flat value).
    pub fn skill_raw(&self, id: usize) -> JsNum {
        match &self.skills {
            Some(Skills::List(l)) => l.get(id).cloned().unwrap_or_default(),
            Some(Skills::Map(m)) => m.raw(id),
            _ => JsNum::Undefined,
        }
    }
}

/// `deserialize_with` for `activeEffects`. An array's object entries, each lenient; a null entry is marked
/// unreadable (the JS throws on its `.kind`), any other primitive reads as an empty entry. A string iterates its
/// characters, which hold no effect, so it reads as no list. Any other truthy value cannot be iterated: one
/// unreadable entry stands for it. `None` for a falsy value.
fn effect_list<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Vec<ActiveEffect>>, D::Error> {
    let v = Value::deserialize(d)?;
    let unreadable = ActiveEffect {
        unreadable: true,
        ..ActiveEffect::default()
    };
    Ok(match &v {
        Value::Array(a) => Some(
            a.iter()
                .map(|x| match x {
                    Value::Object(_) => serde_json::from_value(x.clone()).unwrap_or_default(),
                    Value::Null => unreadable.clone(),
                    _ => ActiveEffect::default(),
                })
                .collect(),
        ),
        Value::String(_) => None,
        _ if JsNum::from_value(&v).truthy() => Some(vec![unreadable]),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn read(v: Value) -> Character {
        serde_json::from_value(v).expect("any save reads")
    }

    #[test]
    fn reads_odd_lists_as_the_js_walks_them() {
        assert_eq!(
            read(json!({"skillProgress": 5})).skill_progress,
            Bank::Fixed
        );
        assert_eq!(
            read(json!({"skillProgress": null})).skill_progress,
            Bank::None
        );
        assert_eq!(
            read(json!({"skillProgress": {"1": 0.5}})).skill_progress,
            Bank::Keys(vec![JsNum::Undefined, JsNum::Num(0.5)])
        );
        assert!(!read(json!({"activeEffects": true})).effects_readable());
        assert!(!read(json!({"activeEffects": [null]})).effects_readable());
        assert!(read(json!({"activeEffects": [5, "x"]})).effects_readable());
        assert!(read(json!({"activeEffects": "abc"})).effects().is_empty());
        assert_eq!(read(json!({"level": null})).level.num(), 0.0);
    }

    #[test]
    fn raises_land_where_the_js_writes_them() {
        use crate::advance::raise_skills;
        let save = |skills: Value, recent: Value| {
            read(
                json!({"chargenDone": true, "skills": skills, "skillUses": [15000, 0],
                "career": {"advancementMultiplier": 1, "primarySkills": [], "majorSkills": [], "minorSkills": []},
                "lastSkillCheckTime": 0, "reflexes": 2, "level": 1, "skillsRecentlyRaised": recent}),
            )
        };
        // an object skill list takes the raise on its key
        let mut e = save(json!({"0": 50, "1": 50}), Value::Null);
        assert_eq!(raise_skills(&mut e, 1e9).map(|o| o.raised), Some(vec![0]));
        assert_eq!(e.skill_raw(0).num(), 51.0);
        // raised words held as a number: the JS throws on the write
        let mut e = save(json!([50, 50]), json!(7));
        assert!(raise_skills(&mut e, 1e9).is_none());
        // as an object: the bit lands on its key
        let mut e = save(json!([50, 50]), json!({}));
        assert!(raise_skills(&mut e, 1e9).is_some());
        assert_eq!(e.skills_recently_raised, Bank::Keys(vec![JsNum::Num(1.0)]));
    }
}
