//! The stats card's resistances (`src/ui/statsCard.js` RESIST_ROWS, resistanceRows) and the saving throw's chance they
//! read (`src/systems/spellcast.js` savingChance, careerTolerance, spellHasFlags, elementalResistanceChance): DFU's
//! FormulaHelper.SavingThrow folds, the port's resistance channel and its live willpower. The live willpower
//! (src/systems/statMods.js liveStat), the race's flags (src/systems/races.js) and the worn resistances (src/systems/entityMods.js entityResistMod's
//! `resist` table) are other crates' readers, handed in as [`SaveTarget`].

use serde_json::Value;

/// `EFFECT_FLAGS`.
pub mod flag {
    pub const PARALYSIS: i64 = 1;
    pub const MAGIC: i64 = 2;
    pub const POISON: i64 = 4;
    pub const FIRE: i64 = 8;
    pub const FROST: i64 = 16;
    pub const SHOCK: i64 = 32;
    pub const DISEASE: i64 = 64;
}
/// `ELEMENTS`.
pub mod element {
    pub const FIRE: i64 = 0;
    pub const FROST: i64 = 1;
    pub const DISEASE_OR_POISON: i64 = 2;
    pub const SHOCK: i64 = 3;
    pub const MAGIC: i64 = 4;
}

/// Four tolerance bytes: a race template's or a class's (resistance, immunity, low tolerance, critical weakness).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Tolerances {
    pub resistance: i64,
    pub immunity: i64,
    pub low_tolerance: i64,
    pub critical_weakness: i64,
}

/// What the saving throw reads of its target.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct SaveTarget {
    pub is_player: bool,
    /// The live race template's flags (a player's alone are read); None for none.
    pub race: Option<Tolerances>,
    /// The class's flags.
    pub career: Tolerances,
    /// The biography's resist mods (`biographyResistMagicMod`, `...Poison...`, `...Disease...`), 0 for none.
    pub bio_magic: f64,
    pub bio_poison: f64,
    pub bio_disease: f64,
    /// The port's resistance channel by name (fire, frost, shock, poison, magic).
    pub resist: Vec<(String, f64)>,
    /// The live willpower.
    pub willpower: f64,
    /// The body's active effects, as records (`kind`, `element`, `chance`, `ended`).
    pub active_effects: Vec<Value>,
}

/// `careerTolerance(career, flag)`: Resistant, then Immune, then LowTolerance, then CriticalWeakness, else Normal.
pub fn career_tolerance(c: &Tolerances, f: i64) -> &'static str {
    let has = |byte: i64| byte & f == f;
    if has(c.resistance) {
        "Resistant"
    } else if has(c.immunity) {
        "Immune"
    } else if has(c.low_tolerance) {
        "LowTolerance"
    } else if has(c.critical_weakness) {
        "CriticalWeakness"
    } else {
        "Normal"
    }
}

/// `spellHasFlags(element, checkFlags, spellEffectFlags)`, FormulaHelper.SpellHasFlags's six clauses.
pub fn spell_has_flags(el: i64, check: i64, spell: i64) -> bool {
    (el == element::FIRE && check & flag::FIRE != 0)
        || (el == element::FROST && check & flag::FROST != 0)
        || (el == element::DISEASE_OR_POISON && check & spell & (flag::DISEASE | flag::POISON) != 0)
        || (el == element::SHOCK && check & flag::SHOCK != 0)
        || (el == element::MAGIC && check & flag::MAGIC != 0)
        || (spell & flag::PARALYSIS != 0 && check & flag::PARALYSIS != 0)
}

/// `elementalResistanceChance(target, element)`: the chances of the body's live elemental resistances to `element`,
/// summed as the JS's `total += a.chance ?? 0` sums them: numbers add, and once a chance is a string (or a list or
/// record), the rest join as text ("10" and "10" make "01010"). Answers the JS's total.
pub fn elemental_resistance_chance(effects: &[Value], el: i64) -> Value {
    use dfo_items::js::{to_number, value_to_string};
    let mut sum = 0.0;
    let mut text: Option<String> = None;
    for a in effects {
        let ended = dfo_items::js::truthy(a.get("ended"));
        if a.get("kind").and_then(Value::as_str) == Some("elementalResistance")
            && a.get("element").and_then(Value::as_f64) == Some(el as f64)
            && !ended
        {
            let chance = a.get("chance").filter(|v| !v.is_null()).unwrap_or(&Value::Null);
            let joins = matches!(chance, Value::String(_) | Value::Array(_) | Value::Object(_));
            match &mut text {
                Some(t) => t.push_str(&if chance.is_null() { "0".into() } else { value_to_string(chance) }),
                None if joins => text = Some(dfo_js::num_str(sum) + &value_to_string(chance)),
                None => sum += to_number(Some(chance)),
            }
        }
    }
    text.map_or_else(|| dfo_items::js::number(sum), Value::String)
}

/// `RESIST_NAMES`: the flags the resistance channel names.
const RESIST_NAMES: [(i64, &str); 5] = [
    (flag::FIRE, "fire"),
    (flag::FROST, "frost"),
    (flag::SHOCK, "shock"),
    (flag::POISON, "poison"),
    (flag::MAGIC, "magic"),
];

/// `savingChance(element, effectFlags, target, modifier, pierce)`: `(immune, chance)` - the chance 5 to 95, or immune.
pub fn saving_chance(el: i64, effect_flags: i64, t: &SaveTarget, modifier: f64, pierce: f64) -> (bool, f64) {
    let mut saving = 50.0;
    let mut bio = 0.0;
    if t.is_player {
        let rt = t.race.unwrap_or_default();
        if spell_has_flags(el, rt.resistance, effect_flags) {
            saving += 30.0;
        }
        if spell_has_flags(el, rt.immunity, effect_flags) {
            saving = 100.0;
        }
        if spell_has_flags(el, rt.low_tolerance, effect_flags) {
            saving -= 25.0;
        }
        if spell_has_flags(el, rt.critical_weakness, effect_flags) {
            saving -= 50.0;
        }
    }
    // [Immune, CriticalWeakness, LowTolerance, Resistant]
    let mut tol = [false; 4];
    let mut fold = |f: i64| match career_tolerance(&t.career, f) {
        "Immune" => tol[0] = true,
        "CriticalWeakness" => tol[1] = true,
        "LowTolerance" => tol[2] = true,
        "Resistant" => tol[3] = true,
        _ => {}
    };
    if effect_flags & flag::PARALYSIS != 0 {
        fold(flag::PARALYSIS);
    }
    if effect_flags & flag::MAGIC != 0 {
        fold(flag::MAGIC);
        if t.is_player {
            bio += t.bio_magic;
        }
    }
    if effect_flags & flag::POISON != 0 {
        fold(flag::POISON);
        if t.is_player {
            bio += t.bio_poison;
        }
    }
    for f in [flag::FIRE, flag::FROST, flag::SHOCK] {
        if effect_flags & f != 0 {
            fold(f);
        }
    }
    if effect_flags & flag::DISEASE != 0 {
        fold(flag::DISEASE);
        if t.is_player {
            bio += t.bio_disease;
        }
    }
    if tol[0] {
        saving += 50.0;
    }
    if tol[1] {
        saving -= 50.0;
    }
    if tol[2] {
        saving -= 25.0;
    }
    if tol[3] {
        saving += 25.0;
    }
    saving += bio + modifier;
    for (f, name) in RESIST_NAMES {
        if effect_flags & f != 0 {
            let r = t.resist.iter().find(|(k, _)| k == name).map_or(0.0, |x| x.1);
            // `if (r?.[el])`: nought and NaN add nothing
            if r != 0.0 && !r.is_nan() {
                saving += r;
            }
        }
    }
    if saving >= 100.0 {
        return (true, 100.0);
    }
    saving += (t.willpower / 10.0).floor();
    saving -= if pierce.is_finite() { pierce.max(0.0) } else { 0.0 };
    // Math.max(5, Math.min(95, NaN)) is NaN
    (false, if saving.is_nan() { saving } else { saving.clamp(5.0, 95.0) })
}

/// `RESIST_ROWS`: the seven harms, each its element and its flag.
pub const RESIST_ROWS: [(&str, i64, i64); 7] = [
    ("Fire", element::FIRE, flag::FIRE),
    ("Frost", element::FROST, flag::FROST),
    ("Shock", element::SHOCK, flag::SHOCK),
    ("Magic", element::MAGIC, flag::MAGIC),
    ("Poison", element::DISEASE_OR_POISON, flag::POISON),
    ("Disease", element::DISEASE_OR_POISON, flag::DISEASE),
    ("Paralysis", element::MAGIC, flag::PARALYSIS),
];

/// One harm's row: the throw's chance, the ward's, the chance it is turned away at all, immune.
#[derive(Clone, Debug, PartialEq)]
pub struct ResistRow {
    pub label: &'static str,
    pub save: f64,
    pub ward: f64,
    pub total: f64,
    pub immune: bool,
}

/// `resistanceRows(entity)`: the ward first (0 to 100), then the throw.
pub fn resistance_rows(t: &SaveTarget) -> Vec<ResistRow> {
    RESIST_ROWS
        .iter()
        .map(|&(label, el, f)| {
            let (immune, chance) = saving_chance(el, f, t, 0.0, 0.0);
            // `Math.round(w || 0)`: a text total stays (and is read as a number), a falsy one is 0
            let w = elemental_resistance_chance(&t.active_effects, el);
            let w = if dfo_items::js::truthy(Some(&w)) { dfo_items::js::to_number(Some(&w)) } else { 0.0 };
            // `+ 0.0`: Math.max(0, -0) is +0
            let ward = dfo_items::js::round(w).clamp(0.0, 100.0) + 0.0;
            let total =
                if immune { 100.0 } else { dfo_items::js::round(100.0 - (100.0 - ward) * (1.0 - chance / 100.0)) };
            ResistRow { label, save: chance, ward, total, immune: immune || ward >= 100.0 }
        })
        .collect()
}
