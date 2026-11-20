//! The hit and damage rules the JS client still computes, ported bit for bit: the stock core (`src/combat/formulas.js`,
//! DFU's FormulaHelper), the Physical Combat And Armor Overhaul core the game runs by default (`src/combat/pcaao.js`),
//! and the small PvP, friendly-fire and health-share laws beside them.
//!
//! The game server runs the same JS cores (game-server/src/foes.js, allyBlows.js, shots.js, bossBlows.js and
//! siegeBlows.js import `calculateAttackDamage`), so a client port is for SHOWING and PREDICTING: the stats card, the
//! HUD's numbers, a blow the page still rolls. Every function that yields a damage, a hit or a roll outcome is listed
//! under CLIENT-DECIDES in the crate's README.
//!
//! The JS reads entity objects through readers (`liveStat`, `skillValue`, the equip table). Here a caller hands the
//! numbers those readers answer as plain [`Fighter`], [`Weapon`] and [`ArmorPiece`] values. The JS reads
//! `Math.random`; here every roll comes from a caller's `rolls` stream, drawn in the JS's order.

pub mod pcaao;
pub mod pvp;
pub mod rules;
pub mod stock;

use dfo_sheet::skills::SKILL_COUNT;

/// The eight attributes as the live readers answer them (`liveStat`: base plus every modifier).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stats {
    pub strength: f64,
    pub intelligence: f64,
    pub willpower: f64,
    pub agility: f64,
    pub endurance: f64,
    pub personality: f64,
    pub speed: f64,
    pub luck: f64,
}

/// An armour piece on a struck body part, as the overhaul reads it: its reduction row (`pcaaoArmorMaterialIdentifier`,
/// 1..10) and its condition in per cent (`conditionPercentage`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ArmorPiece {
    pub material_id: f64,
    pub condition_pct: f64,
}

/// The shield in a fighter's left hand: its template (109 Buckler .. 112 Tower), its reduction row and condition, and
/// the body parts it covers (`SHIELD_PARTS`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shield {
    pub template_index: f64,
    pub piece: ArmorPiece,
    pub covers: Vec<f64>,
}

/// A monster's natural attacks: up to three `(min, max)` spans (`MobileEnemy.MinDamage..MaxDamage3`).
pub type Basics = [(f64, f64); 3];

/// One side of a blow, as the JS formulas read an entity. Every number is the one the JS reader answers.
#[derive(Clone, Debug, PartialEq)]
pub struct Fighter {
    pub is_player: bool,
    /// `isClass`: `Some(false)` a monster, `Some(true)` a class enemy, `None` for neither (the player).
    pub is_class: Option<bool>,
    pub level: f64,
    pub race_id: f64,
    pub stats: Stats,
    /// Live skill values by DFU skill id (`skillValue`).
    pub skills: [f64; SKILL_COUNT],
    /// The career's attack-modifier byte (`attackModifierFlags`), or none.
    pub attack_modifier_flags: Option<f64>,
    /// `career.weaponArmorShieldsBitfield` (the expert set sits at bits 16..21).
    pub weapon_armor_shields_bitfield: f64,
    /// `career.abilityFlagsAndSpellPointsBitfield`.
    pub ability_bitfield: f64,
    pub health: f64,
    pub max_health: f64,
    /// `entityImprovedAdrenalineRush`.
    pub improved_adrenaline_rush: bool,
    /// `enchantChanceToHitMod`: the attacker's ChanceToHitModifier channel.
    pub enchant_to_hit: f64,
    pub biography_avoid_hit_mod: f64,
    pub career_index: Option<f64>,
    /// `affinity === 'Human'`.
    pub affinity_human: bool,
    /// `liveVampirism`.
    pub vampire: bool,
    /// `armorValues` per body part (the struck part's entry).
    pub armor_values: Vec<f64>,
    /// The stock core's armour term past the table, per part: `entityArmorMod`.
    pub stock_armor_mod: [f64; 7],
    /// The overhaul's player armour term, per part: `entityEnchantArmorMod + entityArmorPoints`.
    pub pcaao_armor_mod: [f64; 7],
    /// `minMetalToHit`, -1 for none.
    pub min_metal_to_hit: f64,
    pub in_beast_form: bool,
    /// `clawMetalDamage` (combat/clawMetal.js): the gauntlets' metal on a beast's claws.
    pub claw_metal: f64,
    pub basics: Option<Basics>,
    /// `reflexes`: the player's Reflexes setting (2 = Average).
    pub reflexes: Option<f64>,
    /// The armour on each body part (`struckSlotItem`), for the overhaul's reduction.
    pub armor: [Option<ArmorPiece>; 7],
    /// The shield in the left hand, if any.
    pub shield: Option<Shield>,
}

impl Default for Fighter {
    fn default() -> Self {
        Fighter {
            is_player: false,
            is_class: None,
            level: 1.0,
            race_id: 0.0,
            stats: Stats::default(),
            skills: [0.0; SKILL_COUNT],
            attack_modifier_flags: None,
            weapon_armor_shields_bitfield: 0.0,
            ability_bitfield: 0.0,
            health: 0.0,
            max_health: 0.0,
            improved_adrenaline_rush: false,
            enchant_to_hit: 0.0,
            biography_avoid_hit_mod: 0.0,
            career_index: None,
            affinity_human: false,
            vampire: false,
            armor_values: Vec::new(),
            stock_armor_mod: [0.0; 7],
            pcaao_armor_mod: [0.0; 7],
            min_metal_to_hit: -1.0,
            in_beast_form: false,
            claw_metal: 0.0,
            basics: None,
            reflexes: None,
            armor: [None; 7],
            shield: None,
        }
    }
}

impl Fighter {
    /// The live skill `id`, 0 for an id out of range.
    pub fn skill(&self, id: usize) -> f64 {
        self.skills.get(id).copied().unwrap_or(0.0)
    }
    /// `EntityTypes.EnemyMonster`.
    pub fn is_monster(&self) -> bool {
        !self.is_player && self.is_class == Some(false)
    }
    /// `EntityTypes.EnemyClass`.
    pub fn is_class_enemy(&self) -> bool {
        !self.is_player && self.is_class == Some(true)
    }
    /// The armour value of body part `part` (`armorValues[part] ?? 0`).
    pub(crate) fn armor_value(&self, part: f64) -> f64 {
        idx(part).and_then(|i| self.armor_values.get(i)).copied().unwrap_or(0.0)
    }
}

/// A weapon as the formulas read it, resolved off its template (characters/weapons.js, systems/equip.js).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Weapon {
    pub template_index: f64,
    /// The weapon material 0..9.
    pub material: f64,
    /// `flags` (0x10: an edged weapon, for the Skeletal Warrior's rule).
    pub flags: f64,
    /// `weaponMinDamage` / `weaponMaxDamage` of the template.
    pub min_damage: f64,
    pub max_damage: f64,
    /// `weaponSkillUsed` of the template (HandToHand when none).
    pub skill: usize,
    /// `weaponProficiencyFlag`: the expert bit, -1 for an unlisted template.
    pub proficiency_flag: f64,
    /// `getItemHands(weapon) === ITEM_HANDS.Both`.
    pub two_handed: bool,
    /// A Short Bow or a Long Bow.
    pub is_bow: bool,
    pub condition_pct: f64,
    /// `poisonType`, -1 for none.
    pub poison_type: f64,
}

/// What the HUD is told of a blow (`notes`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Notes {
    pub hit: bool,
    pub critical: bool,
    pub backstab: bool,
    pub ineffective: bool,
}

/// The port's own modifier doors the JS cores read (systems/entityMods.js, the stock's mod hooks). Each is identity
/// unless a caller has the same law to apply.
pub struct Hooks<'a> {
    /// `weaponDamageMods(weapon, d)`: the weapon's own modifiers over its roll.
    pub weapon_damage: &'a dyn Fn(f64) -> f64,
    /// `weaponBlowMods(weapon, d, attacker, target, info)`: the blow modifiers.
    pub blow: &'a dyn Fn(f64) -> f64,
    /// `adjustWeaponHitChanceMod`: the stock's (and Roleplay Realism's archery) hit hook.
    pub adjust_hit: &'a dyn Fn(f64) -> f64,
    /// `adjustWeaponAttackDamage`: the stock's (and Roleplay Realism's archery) damage hook.
    pub adjust_damage: &'a dyn Fn(f64) -> f64,
}

fn identity(x: f64) -> f64 {
    x
}

impl Hooks<'static> {
    /// Every door identity: no gear modifiers and no mod hooks.
    pub const IDENTITY: Hooks<'static> =
        Hooks { weapon_damage: &identity, blow: &identity, adjust_hit: &identity, adjust_damage: &identity };
}

/// `Dice100.SuccessRoll`: `Math.floor(roll01 * 100) < chance`.
pub fn dice100(chance: f64, roll01: f64) -> bool {
    (roll01 * 100.0).floor() < chance
}

/// `Random.Range(min, max + 1)`: the inclusive integer roll.
pub(crate) fn range(min: f64, max: f64, rolls: &mut dyn FnMut() -> f64) -> f64 {
    min + (rolls() * (max + 1.0 - min)).floor()
}

/// A JS number used as an array index: `Some` only for a whole number in `usize` range.
pub(crate) fn idx(v: f64) -> Option<usize> {
    (v >= 0.0 && v.fract() == 0.0 && v < 1e9).then_some(v as usize)
}

/// JS `x | 0` / `x >>> 0` on a number already known to be whole and small enough; ToInt32 for the rest.
pub(crate) fn to_i32(v: f64) -> i32 {
    if !v.is_finite() {
        return 0;
    }
    let m = v.trunc().rem_euclid(4294967296.0);
    (m as u32) as i32
}

/// JS `Math.max(lo, Math.min(hi, v))`, NaN carried through.
pub(crate) fn clamp_js(v: f64, lo: f64, hi: f64) -> f64 {
    dfo_motor::jsmath::max(lo, dfo_motor::jsmath::min(hi, v))
}
