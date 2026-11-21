//! The PvP spell bar's law (src/systems/wild/pvpKit.js): the toolkit, a slot as saved, its name, its scaling, its cost,
//! and the classic spell record a slot casts.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::js::{floor, max, min, round, trunc};
use super::text::Text;

/// `PVP_KIT` (src/systems/wild/pvpKit.js): the old bar's slots, a gift's reach, a buff's rounds, the scaling's two skill ends.
pub const PVP_KIT_SLOTS: usize = 8;
/// `PVP_KIT.reachM` (src/systems/wild/pvpKit.js).
pub const PVP_KIT_REACH_M: f64 = 15.0;
/// `PVP_KIT.rounds` (src/systems/wild/pvpKit.js).
pub const PVP_KIT_ROUNDS: f64 = 12.0;
/// `PVP_KIT.lo` (src/systems/wild/pvpKit.js).
pub const PVP_KIT_LO: f64 = 100.0;
/// `PVP_KIT.hi` (src/systems/wild/pvpKit.js).
pub const PVP_KIT_HI: f64 = 300.0;

/// DFU's elements as the picker lists them (src/systems/wild/pvpKit.js `KIT_ELEMENTS`).
pub const KIT_ELEMENTS: [i64; 5] = [0, 1, 3, 2, 4];
/// DFU's eight attributes (src/systems/wild/pvpKit.js `KIT_ATTRIBUTES`).
pub const KIT_ATTRIBUTES: [i64; 8] = [0, 1, 2, 3, 4, 5, 6, 7];

/// `PVP_CAST_PER_SKILL` (src/combat/pvpSpellCrit.js).
// shortcut: private copy of src/combat/pvpSpellCrit.js:PVP_CAST_PER_SKILL (owned by the combat port), dedupe at merge.
pub const PVP_CAST_PER_SKILL: f64 = 0.15;

/// What a toolkit spell's player picks (`pick`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KitPick {
    /// An element.
    Element,
    /// An attribute.
    Attribute,
}

/// One toolkit spell (src/systems/wild/pvpKit.js `KIT_SPELLS`'s entry).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KitSpellDef {
    /// Its id.
    pub id: &'static str,
    /// Its cost, per cent of maximum magicka.
    pub cost: f64,
    /// What the player picks.
    pub pick: Option<KitPick>,
    /// The scaling's two ends.
    pub scale: Option<[f64; 2]>,
    /// The default icon.
    pub icon: i64,
}

const fn def(id: &'static str, cost: f64, pick: Option<KitPick>, scale: Option<[f64; 2]>, icon: i64) -> KitSpellDef {
    KitSpellDef { id, cost, pick, scale, icon }
}

/// The toolkit, in its order (src/systems/wild/pvpKit.js `KIT_SPELLS`, `KIT_IDS`).
pub const KIT_SPELLS: [KitSpellDef; 11] = [
    def("damage", 8.0, Some(KitPick::Element), None, 2),
    def("heal", 12.0, None, Some([25.0, 35.0]), 3),
    def("shield", 15.0, None, Some([10.0, 25.0]), 47),
    def("resist", 12.0, Some(KitPick::Element), Some([30.0, 90.0]), 1),
    def("reflect", 12.0, None, Some([10.0, 30.0]), 9),
    def("absorb", 12.0, None, Some([10.0, 30.0]), 25),
    def("fortify", 10.0, Some(KitPick::Attribute), Some([5.0, 20.0]), 45),
    def("regen", 10.0, None, Some([2.0, 4.0]), 1),
    def("jump", 6.0, None, None, 12),
    def("speed", 6.0, None, Some([5.0, 20.0]), 25),
    def("resurrect", 25.0, None, None, 10),
];

/// A toolkit spell by id.
pub fn kit_def(id: &str) -> Option<&'static KitSpellDef> {
    KIT_SPELLS.iter().find(|d| d.id == id)
}

/// Is `id` a toolkit spell's (`KIT_IDS.includes`)?
pub fn is_kit_id(id: &str) -> bool {
    kit_def(id).is_some()
}

/// A slot as saved: the spell, its pick, its icon (src/systems/wild/pvpKit.js `kitSlotOf`'s answer).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KitSlot {
    /// The toolkit spell.
    pub id: String,
    /// Its element or attribute, None where it picks nothing.
    pub pick: Option<i64>,
    /// Its icon, 0..68.
    pub icon: i64,
}

/// The bar a new player starts with (src/systems/wild/pvpKit.js `KIT_DEFAULT_BAR`).
pub const KIT_DEFAULT_BAR: [(&str, Option<i64>, i64); 8] = [
    ("damage", Some(0), 2),
    ("heal", None, 3),
    ("shield", None, 47),
    ("resist", Some(0), 1),
    ("reflect", None, 9),
    ("absorb", None, 25),
    ("fortify", Some(0), 45),
    ("regen", None, 1),
];

/// A slot as saved, from its raw JSON `raw` at place `i` (src/systems/wild/pvpKit.js `kitSlotOf`): anything else is the
/// default bar's slot there; a saved Cure is Regenerate.
pub fn kit_slot_of(raw: &Value, i: usize) -> KitSlot {
    let id_raw = raw.get("id").and_then(Value::as_str);
    let icon_raw = raw.get("icon");
    let cure = id_raw == Some("cure");
    let icon_raw: Option<f64> = if cure {
        match icon_raw.and_then(Value::as_f64) {
            Some(49.0) => Some(1.0),
            _ => icon_raw.and_then(Value::as_f64),
        }
    } else {
        icon_raw.and_then(Value::as_f64)
    };
    let id_raw = if cure { Some("regen") } else { id_raw };
    let (def_id, _, _) = KIT_DEFAULT_BAR[i % KIT_DEFAULT_BAR.len()];
    let spell = id_raw.and_then(kit_def).or_else(|| kit_def(def_id)).unwrap_or(&KIT_SPELLS[0]);
    let choices: Option<&[i64]> = match spell.pick {
        Some(KitPick::Element) => Some(&KIT_ELEMENTS),
        Some(KitPick::Attribute) => Some(&KIT_ATTRIBUTES),
        None => None,
    };
    let pick = choices.map(|c| {
        let p = raw.get("pick").and_then(Value::as_f64);
        match p {
            Some(p) if c.iter().any(|&x| x as f64 == p) => p as i64,
            _ => c[0],
        }
    });
    let icon = match icon_raw {
        Some(x) if super::js::is_int(x) && (0.0..69.0).contains(&x) => x as i64,
        _ => spell.icon,
    };
    KitSlot { id: spell.id.to_owned(), pick, icon }
}

/// A slot's own value as raw JSON (to read it again with `kit_slot_of`).
pub fn kit_slot_value(s: &KitSlot) -> Value {
    serde_json::json!({ "id": s.id, "pick": s.pick, "icon": s.icon })
}

/// A whole saved bar, eight slots (src/systems/wild/pvpKit.js `kitBarOf`).
pub fn kit_bar_of(raw: &Value) -> Vec<KitSlot> {
    (0..PVP_KIT_SLOTS)
        .map(|i| match raw.as_array() {
            Some(a) => kit_slot_of(a.get(i).unwrap_or(&Value::Null), i),
            None => kit_slot_of(&Value::Null, i),
        })
        .collect()
}

/// An element's word (src/systems/wild/pvpKit.js `kitElementName`): Magic for anything else.
pub fn kit_element_name(el: Option<i64>) -> Text {
    match el {
        Some(0) => Text::new("pvp.kit.fire", "Fire"),
        Some(1) => Text::new("pvp.kit.frost", "Frost"),
        Some(2) => Text::new("pvp.kit.poison", "Poison"),
        Some(3) => Text::new("pvp.kit.shock", "Shock"),
        _ => Text::new("pvp.kit.magic", "Magic"),
    }
}

/// An attribute's word (src/systems/wild/pvpKit.js `kitAttributeName`): Strength for anything else.
pub fn kit_attribute_name(a: Option<i64>) -> Text {
    match a {
        Some(1) => Text::new("pvp.kit.intelligence", "Intelligence"),
        Some(2) => Text::new("pvp.kit.willpower", "Willpower"),
        Some(3) => Text::new("pvp.kit.agility", "Agility"),
        Some(4) => Text::new("pvp.kit.endurance", "Endurance"),
        Some(5) => Text::new("pvp.kit.personality", "Personality"),
        Some(6) => Text::new("pvp.kit.speedAttr", "Speed"),
        Some(7) => Text::new("pvp.kit.luck", "Luck"),
        _ => Text::new("pvp.kit.strength", "Strength"),
    }
}

/// The spell's word on the bar (src/systems/wild/pvpKit.js `kitBaseName`): Damage for anything else.
pub fn kit_base_name(id: &str) -> Text {
    match id {
        "heal" => Text::new("pvp.kit.heal", "Heal"),
        "shield" => Text::new("pvp.kit.shield", "Shield"),
        "resist" => Text::new("pvp.kit.resist", "Resist"),
        "reflect" => Text::new("pvp.kit.reflect", "Reflect"),
        "absorb" => Text::new("pvp.kit.absorb", "Absorb"),
        "fortify" => Text::new("pvp.kit.fortify", "Fortify"),
        "regen" => Text::new("pvp.kit.regen", "Regenerate"),
        "jump" => Text::new("pvp.kit.jump", "Jump"),
        "speed" => Text::new("pvp.kit.speed", "Speed"),
        "resurrect" => Text::new("pvp.kit.resurrect", "Resurrect"),
        _ => Text::new("pvp.kit.damage", "Damage"),
    }
}

/// A slot's name: "Damage (Frost)", "Fortify Agility", "Heal" (src/systems/wild/pvpKit.js `kitSlotName`), in English.
pub fn kit_slot_name(slot: &Value) -> String {
    let s = kit_slot_of(slot, 0);
    let base = kit_base_name(&s.id).english();
    match s.id.as_str() {
        "damage" => format!("{base} ({})", kit_element_name(s.pick).english()),
        "resist" => format!("{base} {}", kit_element_name(s.pick).english()),
        "fortify" => format!("{base} {}", kit_attribute_name(s.pick).english()),
        _ => base,
    }
}

/// `Number(x) || 0`.
fn or0(x: f64) -> f64 {
    if x.is_nan() {
        0.0
    } else {
        x
    }
}

/// The scaling's number at governing skill `skill` (src/systems/wild/pvpKit.js `kitScale`).
pub fn kit_scale(id: &str, skill: f64) -> f64 {
    let Some(sc) = kit_def(id).and_then(|d| d.scale) else { return 0.0 };
    let f = max(0.0, min(1.0, (or0(skill) - PVP_KIT_LO) / (PVP_KIT_HI - PVP_KIT_LO)));
    sc[0] + (sc[1] - sc[0]) * f
}

/// What a cast of `id` costs at `max_magicka`: its per cent, never under 1 (src/systems/wild/pvpKit.js `kitCost`).
pub fn kit_cost(id: &str, max_magicka: f64) -> f64 {
    let cost = kit_def(id).map_or(0.0, |d| d.cost);
    max(1.0, round((cost * or0(max_magicka)) / 100.0))
}

/// A classic effect record (the spell engine's effect settings).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KitEffect {
    /// The classic effect type.
    #[serde(rename = "type")]
    pub kind: f64,
    /// Its subtype (-1 none).
    pub sub_type: f64,
    /// Duration base.
    pub duration_base: f64,
    /// Duration plus.
    pub duration_mod: f64,
    /// Duration per levels.
    pub duration_per_level: f64,
    /// Chance base.
    pub chance_base: f64,
    /// Chance plus.
    pub chance_mod: f64,
    /// Chance per levels.
    pub chance_per_level: f64,
    /// Magnitude base low.
    pub magnitude_base_low: f64,
    /// Magnitude base high.
    pub magnitude_base_high: f64,
    /// Magnitude plus low.
    pub magnitude_level_base: f64,
    /// Magnitude plus high.
    pub magnitude_level_high: f64,
    /// Magnitude per levels.
    pub magnitude_per_level: f64,
}

/// The magnitude fields alone (src/systems/wild/pvpKit.js `kitMagnitude`'s answer):
/// `[baseLow, baseHigh, levelBase, levelHigh, perLevel]`.
pub type KitMagnitude = [f64; 5];

/// A classic effect's settings for exactly `n` at caster level `level` (src/systems/wild/pvpKit.js `kitMagnitude`).
pub fn kit_magnitude(n: f64, level: f64) -> KitMagnitude {
    let lv = if level.is_nan() || level == 0.0 { 1.0 } else { level };
    let l = max(1.0, trunc(lv));
    let want = max(0.0, min(255.0 * l, round(or0(n))));
    let plus = floor(want / l);
    let base = want - plus * l;
    [base, base, plus, plus, 1.0]
}

const NONE: KitMagnitude = [0.0, 0.0, 0.0, 0.0, 1.0];

fn buff(kind: f64, sub_type: f64, chance: f64, mag: KitMagnitude) -> KitEffect {
    KitEffect {
        kind,
        sub_type,
        duration_base: PVP_KIT_ROUNDS,
        duration_mod: 0.0,
        duration_per_level: 1.0,
        chance_base: chance,
        chance_mod: 0.0,
        chance_per_level: 1.0,
        magnitude_base_low: mag[0],
        magnitude_base_high: mag[1],
        magnitude_level_base: mag[2],
        magnitude_level_high: mag[3],
        magnitude_per_level: mag[4],
    }
}

/// The classic Fireball's record (SPELLS.STD 14), Damage's own.
const FIREBALL: KitEffect = KitEffect {
    kind: 4.0,
    sub_type: 0.0,
    duration_base: 1.0,
    duration_mod: 1.0,
    duration_per_level: 1.0,
    chance_base: 1.0,
    chance_mod: 1.0,
    chance_per_level: 1.0,
    magnitude_base_low: 1.0,
    magnitude_base_high: 1.0,
    magnitude_level_base: 1.0,
    magnitude_level_high: 7.0,
    magnitude_per_level: 1.0,
};

/// The game's own Resurrect effect (src/systems/resurrect.js `resurrectionSpell().effects[0]`).
// shortcut: private copy of src/systems/resurrect.js:resurrectionSpell's effect (owned by the magic port), dedupe at merge.
const RESURRECT: KitEffect = KitEffect {
    kind: 45.0,
    sub_type: 255.0,
    duration_base: 1.0,
    duration_mod: 1.0,
    duration_per_level: 1.0,
    chance_base: 1.0,
    chance_mod: 1.0,
    chance_per_level: 1.0,
    magnitude_base_low: 1.0,
    magnitude_base_high: 1.0,
    magnitude_level_base: 1.0,
    magnitude_level_high: 1.0,
    magnitude_per_level: 1.0,
};

/// What a cast is sized by (`kitEffects`' options): the governing skill, the level, the health a share is of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KitSize {
    /// The governing school's live value.
    pub skill: f64,
    /// The level the spell lands at.
    pub level: f64,
    /// The health a heal, a shield or a regen is a share of.
    pub max_health: f64,
    /// The caster's maximum magicka (`kitSpell` alone).
    pub max_magicka: f64,
}

impl Default for KitSize {
    fn default() -> Self {
        KitSize { skill: 0.0, level: 1.0, max_health: 0.0, max_magicka: 0.0 }
    }
}

/// The classic effects a cast of `id` lands (src/systems/wild/pvpKit.js `kitEffects`).
pub fn kit_effects(id: &str, pick: i64, o: &KitSize) -> Vec<KitEffect> {
    let n = kit_scale(id, o.skill);
    let p = pick as f64;
    let share = |n: f64| kit_magnitude((n / 100.0) * o.max_health, o.level);
    match id {
        "damage" => {
            let m = kit_magnitude(PVP_CAST_PER_SKILL * o.skill, o.level);
            vec![KitEffect {
                magnitude_base_low: m[0],
                magnitude_base_high: m[1],
                magnitude_level_base: m[2],
                magnitude_level_high: m[3],
                magnitude_per_level: m[4],
                ..FIREBALL
            }]
        }
        "heal" => vec![buff(10.0, 8.0, 0.0, share(n))],
        "shield" => vec![buff(35.0, -1.0, 0.0, share(n))],
        "resist" => vec![buff(8.0, p, round(n), NONE)],
        "reflect" => vec![buff(21.0, -1.0, round(n), NONE)],
        "absorb" => vec![buff(20.0, -1.0, round(n), NONE)],
        "fortify" => vec![buff(9.0, p, 0.0, kit_magnitude(n, o.level))],
        "speed" => vec![buff(9.0, 6.0, 0.0, kit_magnitude(n, o.level))],
        "regen" => vec![buff(18.0, -1.0, 0.0, share(n))],
        "jump" => vec![buff(27.0, -1.0, 0.0, NONE)],
        "resurrect" => vec![RESURRECT],
        _ => Vec::new(),
    }
}

/// The school an effect is cast in (src/systems/spellcost.js `effectSchool`), for the kit's effect types.
// shortcut: private copy of src/systems/spellcost.js:effectSchool over the kit's types (owned by the magic port), dedupe at merge.
fn effect_school(kind: f64, sub_type: f64) -> i64 {
    let sub = (sub_type as i64) & 0xff;
    match (kind as i64, sub) {
        (8, 0..=4) => 25,
        (9, 0..=7) => 23,
        (10, 0..=9) => 23,
        (18 | 20 | 45, 255) => 23,
        (21, 255) => 26,
        (27 | 35, 255) => 25,
        _ => 22,
    }
}

/// The school a slot's spell scales with: its first effect's (src/systems/wild/pvpKit.js `kitSchool`).
pub fn kit_school(id: &str, pick: i64) -> i64 {
    let fx = kit_effects(id, pick, &KitSize::default());
    let e = fx.first().unwrap_or(&FIREBALL);
    effect_school(e.kind, e.sub_type)
}

/// The spell a slot casts (src/systems/wild/pvpKit.js `kitSpell`'s answer).
#[derive(Debug, Clone, PartialEq)]
pub struct KitSpell {
    /// Its name on the bar.
    pub name: String,
    /// Its icon.
    pub icon: i64,
    /// Its element.
    pub element: i64,
    /// Area at Range 4, Touch 1, CasterOnly 0.
    pub range_type: i64,
    /// Its effects.
    pub effects: Vec<KitEffect>,
    /// The toolkit spell (`pvpKit`).
    pub pvp_kit: String,
    /// What a cast costs (`pvpKitCost`).
    pub pvp_kit_cost: f64,
    /// A gift's reach, m (`pvpReach`), for every spell but Damage and Resurrect.
    pub pvp_reach: Option<f64>,
}

/// The spell a slot casts: a classic record the cast engine readies (src/systems/wild/pvpKit.js `kitSpell`; its `index`
/// is -1 and `custom` true).
pub fn kit_spell(slot: &Value, o: &KitSize) -> KitSpell {
    let s = kit_slot_of(slot, 0);
    let damage = s.id == "damage";
    let rez = s.id == "resurrect";
    KitSpell {
        name: kit_slot_name(&kit_slot_value(&s)),
        icon: s.icon,
        element: if damage { s.pick.unwrap_or(0) } else { 4 },
        range_type: if damage {
            4
        } else if rez {
            1
        } else {
            0
        },
        effects: kit_effects(&s.id, s.pick.unwrap_or(0), o),
        pvp_kit: s.id.clone(),
        pvp_kit_cost: kit_cost(&s.id, o.max_magicka),
        pvp_reach: if damage || rez { None } else { Some(PVP_KIT_REACH_M) },
    }
}

/// Is a spell whose `pvpKit` is `pvp_kit` a toolkit spell (src/systems/wild/pvpKit.js `isKitSpell`)?
pub fn is_kit_spell(pvp_kit: Option<&str>) -> bool {
    pvp_kit.is_some_and(is_kit_id)
}

/// The cast engine's word while the bar is up: only the toolkit is cast (src/systems/wild/pvpKit.js `kitRefusal`).
pub fn kit_refusal(is_kit: bool, active: bool) -> Option<Text> {
    (active && !is_kit).then(|| Text::new("pvp.kit.only", "With PvP on, you can cast only the spells on your PvP bar."))
}
