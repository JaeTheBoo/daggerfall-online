//! Daggerfall Enemy Expansion's tables read as BestiaryMod.Start reads them (`src/systems/enemyExpansion/dexTables.js`):
//! careers, enemies, encounter tables. Rows and careers are JSON objects in the JS's shape (`serde_json::Value`); a
//! number JSON cannot hold is written as the realm fixtures write it ("NaN", "Inf", "-Inf"), -0 kept as a float.

use super::csv::{csv_lines, parse_array_arg, parse_bool, parse_cs_int, parse_float_array_arg, split_csv_header};
use super::csv::{split_csv_line, CsvTable};
use super::enums::*;
use crate::js::num_to_string;
use serde_json::{json, Map, Value};

/// A row or a career: a JS object.
pub type Row = Map<String, Value>;
/// `log(level, message)`.
pub type Log<'a> = &'a mut dyn FnMut(&str, &str);

/// A JS number as a JSON value (see the module docs).
pub fn jv(x: f64) -> Value {
    if x.is_nan() {
        json!("NaN")
    } else if x == f64::INFINITY {
        json!("Inf")
    } else if x == f64::NEG_INFINITY {
        json!("-Inf")
    } else if crate::js::is_safe_integer(x) && !(x == 0.0 && x.is_sign_negative()) {
        json!(x as i64)
    } else {
        serde_json::Number::from_f64(x).map_or(Value::Null, Value::Number)
    }
}

fn arr(v: &[f64]) -> Value {
    Value::Array(v.iter().map(|x| jv(*x)).collect())
}

/// src/systems/enemyExpansion/dexTables.js `parseEnum`: a member's name, or an integer string (any integer) as the member it names or the
/// number; white space round either. `ignore_case` for the name. The answer is the name (a JSON string) or the number.
pub fn parse_enum(names: &[(&str, i64)], token: &str, ignore_case: bool, what: &str) -> Result<Value, String> {
    let v = super::csv::js_trim(token);
    let d = v.strip_prefix(['+', '-']).unwrap_or(v);
    if !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()) {
        let n: f64 = v.parse().unwrap_or(f64::NAN);
        return Ok(names.iter().find(|(_, x)| *x as f64 == n).map_or_else(|| jv(n), |(name, _)| json!(name)));
    }
    let hit =
        names.iter().find(|(name, _)| if ignore_case { name.to_lowercase() == v.to_lowercase() } else { *name == v });
    match hit {
        Some((name, _)) => Ok(json!(name)),
        None => Err(format!("Requested value '{token}' was not found in {what}.")),
    }
}

fn indexed(list: &[&'static str]) -> Vec<(&'static str, i64)> {
    list.iter().enumerate().map(|(i, n)| (*n, i as i64)).collect()
}

/// `TOLERANCE` (src/systems/enemyExpansion/dexTables.js).
pub const TOLERANCE: &[&str] = &["Normal", "Immune", "Resistant", "LowTolerance", "CriticalWeakness"];
/// `ATTACK_MODIFIER` (src/systems/enemyExpansion/dexTables.js).
pub const ATTACK_MODIFIER: &[&str] = &["Normal", "Bonus", "Phobia"];
/// `ENEMY_GENDERS` (src/systems/enemyExpansion/dexTables.js).
pub const ENEMY_GENDERS: &[(&str, i64)] = &[("Unspecified", 0), ("Female", 1), ("Male", 2)];

// ---- careers ------------------------------------------------------------------------------------------------------

const TOLERANCE_BYTE: &[(&str, &str)] = &[
    ("Resistant", "resistanceFlags"),
    ("Immune", "immunityFlags"),
    ("LowTolerance", "lowToleranceFlags"),
    ("CriticalWeakness", "criticalWeaknessFlags"),
];

/// src/systems/enemyExpansion/dexTables.js `newCareer`: a fresh DFCareer in the port's career shape.
pub fn new_career(name: &str) -> Row {
    let mut c = Row::new();
    c.insert("name".into(), json!(name));
    for k in [
        "resistanceFlags",
        "immunityFlags",
        "lowToleranceFlags",
        "criticalWeaknessFlags",
        "abilityFlagsAndSpellPointsBitfield",
        "rapidHealing",
        "regeneration",
        "unknown1",
        "spellAbsorptionFlags",
        "attackModifierFlags",
        "forbiddenMaterialsFlags",
        "weaponArmorShieldsBitfield",
    ] {
        c.insert(k.into(), json!(0));
    }
    c.insert("primarySkills".into(), json!([0, 0, 0]));
    c.insert("majorSkills".into(), json!([0, 0, 0]));
    c.insert("minorSkills".into(), json!([0, 0, 0, 0, 0, 0]));
    for k in [
        "hitPointsPerLevel",
        "advancementMultiplierRaw",
        "advancementMultiplier",
        "strength",
        "intelligence",
        "willpower",
        "agility",
        "endurance",
        "personality",
        "speed",
        "luck",
    ] {
        c.insert(k.into(), json!(0));
    }
    c
}

fn int_field(c: &Row, k: &str) -> i32 {
    crate::js::to_int32(c.get(k).map_or(0.0, |v| if v.is_null() { 0.0 } else { crate::js::to_number(Some(v)) }))
}

/// src/systems/enemyExpansion/dexTables.js `setTolerance`: the effect's bit cleared from all four bytes, set in the one the tolerance names.
pub fn set_tolerance(career: &mut Row, effect: &str, tolerance: &str) {
    let bit = EFFECT_FLAGS.iter().find(|(n, _)| *n == effect).map_or(0, |(_, b)| *b);
    for (_, b) in TOLERANCE_BYTE {
        let v = int_field(career, b) & !bit;
        career.insert((*b).into(), json!(v));
    }
    if let Some((_, b)) = TOLERANCE_BYTE.iter().find(|(t, _)| *t == tolerance) {
        let v = int_field(career, b) | bit;
        career.insert((*b).into(), json!(v));
    }
}

/// src/systems/enemyExpansion/dexTables.js `setAttackModifier`: both of the group's bits cleared, the one named set.
pub fn set_attack_modifier(career: &mut Row, group: &str, modifier: &str) {
    let g = ENEMY_GROUPS.iter().find(|(n, _)| *n == group).map_or(-1, |(_, v)| *v);
    let Some([bonus, phobia]) = usize::try_from(g).ok().and_then(|i| GROUP_BITS.get(i)).copied() else { return };
    let mut f = int_field(career, "attackModifierFlags") & !(bonus | phobia);
    if modifier == "Bonus" {
        f |= bonus;
    } else if modifier == "Phobia" {
        f |= phobia;
    }
    career.insert("attackModifierFlags".into(), json!(f));
}

/// One write a career table's line makes on a career.
#[derive(Clone, Debug, PartialEq)]
pub enum CareerEdit {
    /// `career[key] = v`.
    Stat(&'static str, f64),
    /// `setTolerance(career, effect, tolerance)`.
    Tolerance(&'static str, String),
    /// `setAttackModifier(career, group, modifier)`.
    AttackModifier(&'static str, String),
}

/// A career spec (src/systems/enemyExpansion/dexTables.js `classicCareers` / `readCareerTable`): the classic career it copies, if any, and the
/// table's writes on it.
#[derive(Clone, Debug, PartialEq)]
pub struct CareerSpec {
    /// The JS record's `name`.
    pub name: String,
    /// `{ kind: 'monster' | 'class', index }`.
    pub base: Option<(&'static str, i64)>,
    /// The JS record's `edits`.
    pub edits: Vec<CareerEdit>,
}

/// The careers by name, in the JS Map's order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Careers(pub Vec<CareerSpec>);

impl Careers {
    /// `careers.get(name)`.
    pub fn get(&self, name: &str) -> Option<&CareerSpec> {
        self.0.iter().find(|s| s.name == name)
    }

    /// `careers.has(name) || some key equal ignoring case`.
    pub fn knows(&self, name: &str) -> bool {
        let l = name.to_lowercase();
        self.get(name).is_some() || self.0.iter().any(|s| s.name.to_lowercase() == l)
    }

    /// `careers.get(n) ?? values().find(name equal ignoring case)`, as an index.
    pub fn find(&self, name: &str) -> Option<usize> {
        let l = name.to_lowercase();
        self.0.iter().position(|s| s.name == name).or_else(|| self.0.iter().position(|s| s.name.to_lowercase() == l))
    }
}

/// src/systems/enemyExpansion/dexTables.js `classicCareers`: every MonsterCareers and ClassCareers member, and Guard (CLASS18).
pub fn classic_careers() -> Careers {
    let mut out: Vec<CareerSpec> = Vec::new();
    for (name, id) in MOBILE_TYPES {
        let base = if (0..=42).contains(id) {
            Some(("monster", *id))
        } else if (128..=145).contains(id) {
            Some(("class", id - 128))
        } else {
            None
        };
        if let Some(b) = base {
            out.push(CareerSpec { name: (*name).into(), base: Some(b), edits: Vec::new() });
        }
    }
    out.push(CareerSpec { name: "Guard".into(), base: Some(("class", 18)), edits: Vec::new() });
    Careers(out)
}

/// src/systems/enemyExpansion/dexTables.js `careerFromSpec`: a fresh career, or a copy of `base_career` (a classic one's), the spec's edits on it.
pub fn career_from_spec(spec: &CareerSpec, base_career: Option<&Row>) -> Row {
    let mut c = match (spec.base, base_career) {
        (Some(_), Some(b)) => b.clone(),
        _ => new_career(&spec.name),
    };
    for e in &spec.edits {
        match e {
            CareerEdit::Stat(k, v) => {
                c.insert((*k).into(), jv(*v));
            }
            CareerEdit::Tolerance(effect, t) => set_tolerance(&mut c, effect, t),
            CareerEdit::AttackModifier(g, m) => set_attack_modifier(&mut c, g, m),
        }
    }
    c
}

const STAT_COLUMNS: &[(&str, &str, &str)] = &[
    ("HitPointsPerLevel", "hitPointsPerLevel", "HitPointsPerLevel"),
    ("Strength", "strength", "Strength"),
    ("Intelligence", "intelligence", "Intelligence"),
    ("Willpower", "willpower", "Willpower"),
    ("Agility", "agility", "Agility"),
    ("Endurance", "endurance", "Strength"),
    ("Endurance", "endurance", "Strength"),
    ("Personality", "personality", "Personality"),
    ("Speed", "speed", "Speed"),
    ("Luck", "luck", "Luck"),
];

const OUT_OF_BOUNDS: &str = "Index was outside the bounds of the array.";

fn cell_of(tokens: &[String], c: usize) -> Result<&str, String> {
    tokens.get(c).map(String::as_str).ok_or_else(|| OUT_OF_BOUNDS.to_string())
}

/// src/systems/enemyExpansion/dexTables.js `readCareerTable`: one `.cdb.csv` over `careers` (new specs added, existing ones edited in place).
pub fn read_career_table(text: &str, careers: &mut Careers, asset_name: &str, log: Log) {
    let lines = csv_lines(text);
    let fields = split_csv_header(lines.first().map_or("", String::as_str));
    let lower: Vec<String> = fields.iter().map(|f| f.to_lowercase()).collect();
    let idx = |name: &str| lower.iter().position(|f| *f == name.to_lowercase());
    let Some(name_index) = idx("Name") else {
        log("error", &format!("[DEX] Career DB file '{asset_name}': could not find field 'Name' in header"));
        return;
    };
    for (i, line) in lines.iter().enumerate().skip(1) {
        let line_number = i + 1;
        let r: Result<(), String> = (|| {
            let tokens = split_csv_line(line);
            let career_name = cell_of(&tokens, name_index)?.to_string();
            let existing = careers.find(&career_name);
            let replacement = existing.is_some();
            let mut fresh = CareerSpec { name: career_name.clone(), base: None, edits: Vec::new() };
            macro_rules! spec {
                () => {
                    match existing {
                        Some(k) => &mut careers.0[k],
                        None => &mut fresh,
                    }
                };
            }
            for (col, key, missing) in STAT_COLUMNS {
                let c = idx(col);
                match c {
                    Some(c) if !cell_of(&tokens, c)?.is_empty() => {
                        let v = parse_cs_int(cell_of(&tokens, c)?, &format!("line={line_number}"))?;
                        spec!().edits.push(CareerEdit::Stat(key, v));
                    }
                    _ if !replacement => {
                        log("error", &format!("[DEX] Career '{career_name}' did not have {missing} specified"));
                        return Ok(());
                    }
                    _ => {}
                }
            }
            for effect in ["Magic", "Fire", "Frost", "Shock", "Poison", "Paralysis"] {
                if let Some(c) = idx(effect) {
                    if !cell_of(&tokens, c)?.is_empty() {
                        let t = parse_enum(&indexed(TOLERANCE), cell_of(&tokens, c)?, false, "Tolerance")?;
                        spec!().edits.push(CareerEdit::Tolerance(effect, t.as_str().unwrap_or("").into()));
                    }
                }
            }
            for group in ["Undead", "Daedra", "Humanoid", "Animals"] {
                if let Some(c) = idx(&format!("{group}AttackModifier")) {
                    if !cell_of(&tokens, c)?.is_empty() {
                        let m = parse_enum(&indexed(ATTACK_MODIFIER), cell_of(&tokens, c)?, false, "AttackModifier")?;
                        spec!().edits.push(CareerEdit::AttackModifier(group, m.as_str().unwrap_or("").into()));
                    }
                }
            }
            if !replacement {
                careers.0.push(fresh);
            }
            Ok(())
        })();
        if let Err(e) = r {
            log("error", &format!("[DEX] Error while parsing {asset_name}:{line_number}: {e}"));
        }
    }
}

// ---- enemies ------------------------------------------------------------------------------------------------------

/// src/systems/enemyExpansion/dexTables.js `isMonsterId`: 0-127 monsters, 128-255 classes, alternating every 128 ids.
pub fn is_monster_id(id: f64) -> bool {
    let q = (id / 128.0).trunc() % 2.0;
    q == 0.0
}

const CLASSIC_RANGED: &[&str] = &[
    "Battlemage",
    "Nightblade",
    "Bard",
    "Burglar",
    "Rogue",
    "Acrobat",
    "Thief",
    "Assassin",
    "Monk",
    "Archer",
    "Ranger",
    "Barbarian",
    "Warrior",
    "Knight",
];

/// src/systems/enemyExpansion/dexTables.js `classicCareerName`: a classic id's career by its enum name; the watch is Guard.
pub fn classic_career_name(id: f64) -> Result<Option<&'static str>, String> {
    if id < 128.0 {
        return Ok(mobile_type_name(id));
    }
    if id == 146.0 {
        return Ok(Some("Guard"));
    }
    if id < 256.0 {
        return Ok(mobile_type_name(id));
    }
    Err(format!("Mobile '{}' has unknown career", num_to_string(id)))
}

/// A `CustomEnemyProperties` (src/systems/enemyExpansion/dexTables.js `newCustomProperties`).
#[derive(Clone, Debug, PartialEq)]
pub struct Props {
    /// The JS record's `name`.
    pub name: Option<String>,
    /// The JS record's `career`.
    pub career: Option<String>,
    /// EnemyGroups' name, or the number Enum.Parse kept.
    pub group: Value,
    /// Skills' name, or a number.
    pub language: Value,
    /// The JS record's `spellbookTable`.
    pub spellbook_table: Option<String>,
    /// The JS record's `onHitEffect`.
    pub on_hit_effect: f64,
    /// EnemyGenders' name, or a number.
    pub forced_gender: Value,
    /// The JS record's `isTransparent`.
    pub is_transparent: bool,
    /// The JS record's `isSkeletal`.
    pub is_skeletal: bool,
    /// The JS record's `hasRangedAttack`.
    pub has_ranged_attack: bool,
    /// The JS record's `hasNoSpellAnimations`.
    pub has_no_spell_animations: bool,
    /// The JS record's `equipmentTable`.
    pub equipment_table: Option<String>,
}

impl Default for Props {
    fn default() -> Self {
        Props {
            name: None,
            career: None,
            group: json!("None"),
            language: json!("None"),
            spellbook_table: None,
            on_hit_effect: 0.0,
            forced_gender: json!("Unspecified"),
            is_transparent: false,
            is_skeletal: false,
            has_ranged_attack: false,
            has_no_spell_animations: false,
            equipment_table: None,
        }
    }
}

impl Props {
    /// The JS object.
    pub fn to_json(&self) -> Value {
        json!({
            "name": self.name, "career": self.career, "group": self.group, "language": self.language,
            "spellbookTable": self.spellbook_table, "onHitEffect": jv(self.on_hit_effect),
            "forcedGender": self.forced_gender, "isTransparent": self.is_transparent, "isSkeletal": self.is_skeletal,
            "hasRangedAttack": self.has_ranged_attack, "hasNoSpellAnimations": self.has_no_spell_animations,
            "equipmentTable": self.equipment_table,
        })
    }
}

const ENEMY_COLUMNS: &[&str] = &[
    "ID",
    "Name",
    "Career",
    "MaleTexture",
    "FemaleTexture",
    "CorpseTextureArchive",
    "CorpseTextureRecord",
    "FemaleCorpseTextureArchive",
    "FemaleCorpseTextureRecord",
    "HasIdle",
    "CastsMagic",
    "NoSpellAnims",
    "HasRangedAttack",
    "PrimaryAttackAnimFrames",
    "Team",
    "Level",
    "Behaviour",
    "Affinity",
    "Group",
    "Language",
    "MinDamage",
    "MaxDamage",
    "MinDamage2",
    "MaxDamage2",
    "MinDamage3",
    "MaxDamage3",
    "MinHealth",
    "MaxHealth",
    "ArmorValue",
    "MinMetalToHit",
    "Weight",
    "SeesThroughInvisibility",
    "MoveSound",
    "BarkSound",
    "AttackSound",
    "ParrySounds",
    "CanOpenDoors",
    "LootTableKey",
    "MapChance",
    "Spellbook",
    "OnHit",
    "NoBlood",
    "PrimaryAttackAnimFrames2",
    "ChanceForAttack2",
    "PrimaryAttackAnimFrames3",
    "ChanceForAttack3",
    "PrimaryAttackAnimFrames4",
    "ChanceForAttack4",
    "PrimaryAttackAnimFrames5",
    "ChanceForAttack5",
    "NoShadow",
    "ForcedGender",
    "GlowColor",
    "Transparent",
    "EquipmentTable",
];

/// The columns of an enemy table by name (`col`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cols(pub Vec<(&'static str, Option<usize>)>);

impl Cols {
    /// The columns `table` holds of ENEMY_COLUMNS.
    pub fn of(table: &CsvTable) -> Cols {
        Cols(ENEMY_COLUMNS.iter().map(|n| (*n, table.column(n))).collect())
    }

    /// `col[name]`.
    pub fn get(&self, name: &str) -> Option<usize> {
        self.0.iter().find(|(n, _)| *n == name).and_then(|(_, c)| *c)
    }
}

/// src/systems/enemyExpansion/dexTables.js `newMobileEnemy`: a fresh row.
pub fn new_mobile_enemy(id: f64) -> Row {
    let mut r = Row::new();
    r.insert("id".into(), jv(id));
    r.insert("behaviour".into(), json!("General"));
    r.insert("affinity".into(), json!("None"));
    r.insert("team".into(), json!("PlayerEnemy"));
    r.insert("maleTexture".into(), json!(0));
    r.insert("femaleTexture".into(), json!(0));
    r.insert("corpseTexture".into(), json!({ "archive": 0, "record": 0 }));
    r.insert("minMetalToHit".into(), json!(0));
    for k in [
        "minDamage",
        "maxDamage",
        "minDamage2",
        "maxDamage2",
        "minDamage3",
        "maxDamage3",
        "minHealth",
        "maxHealth",
        "level",
        "armorValue",
        "weight",
        "mapChance",
        "soulPts",
        "bloodIndex",
        "moveSound",
        "barkSound",
        "attackSound",
    ] {
        r.insert(k.into(), json!(0));
    }
    r
}

/// What `writeEnemyLine` answers for a line that reached its end.
#[derive(Clone, Debug, PartialEq)]
pub struct LineOk {
    /// The JS record's `careerName`.
    pub career_name: String,
    /// A raw spellbook the line names: (table name, spell ids).
    pub spellbook: Option<(String, Vec<f64>)>,
}

/// writeEnemyLine's context.
pub struct LineCtx<'a> {
    /// The JS record's `mobileId`.
    pub mobile_id: f64,
    /// The JS record's `enemyReplacement`.
    pub enemy_replacement: bool,
    /// The JS record's `classicReplacement`.
    pub classic_replacement: bool,
    /// The JS record's `careers`.
    pub careers: &'a Careers,
    /// The JS record's `lineNumber`.
    pub line_number: usize,
    /// TextManager's classic name for an id (for the messages).
    pub classic_name: &'a dyn Fn(f64) -> Option<String>,
}

fn truthy_row(r: &Row, k: &str) -> bool {
    crate::js::truthy(r.get(k))
}

/// src/systems/enemyExpansion/dexTables.js `writeEnemyLine`: one line's writes on `mobile` and `props`. `Ok(None)` where the C# hits a
/// `continue`, `Err` where it throws (the caller drops the line).
pub fn write_enemy_line(
    mobile: &mut Row,
    props: &mut Props,
    tokens: &[String],
    col: &Cols,
    ctx: &LineCtx,
    log: Log,
) -> Result<Option<LineOk>, String> {
    let ln = ctx.line_number;
    let cell = |name: &str| -> Result<&str, String> {
        let i = col.get(name).unwrap_or(usize::MAX);
        tokens.get(i).map(String::as_str).ok_or_else(|| OUT_OF_BOUNDS.to_string())
    };
    let has = |name: &str| -> Result<bool, String> { Ok(col.get(name).is_some() && !cell(name)?.is_empty()) };
    let at = |name: &str| format!("line={ln}, column={}", col.get(name).map_or(0, |c| c + 1));
    let int = |name: &str| -> Result<f64, String> { parse_cs_int(cell(name)?, &at(name)) };
    let plain = |name: &str| -> Result<f64, String> { parse_cs_int(cell(name)?, "") };
    let boolean = |name: &str| -> Result<bool, String> { parse_bool(Some(cell(name)?), &at(name)) };
    let er = ctx.enemy_replacement;
    let id_text = crate::js::to_js_string(mobile.get("id"));
    if has("Name")? {
        props.name = Some(cell("Name")?.into());
    } else if !er {
        log("error", &format!("[DEX] Enemy '{id_text}' did not have a Name specified."));
        return Ok(None);
    }
    let enemy_name = match props.name.as_deref() {
        Some(n) if !n.is_empty() => n.to_string(),
        _ => (ctx.classic_name)(ctx.mobile_id).unwrap_or_else(|| "null".into()),
    };
    if has("Career")? {
        props.career = Some(cell("Career")?.into());
    } else if !er {
        log("error", &format!("[DEX] Enemy '{enemy_name}' did not have a Career specified."));
        return Ok(None);
    }
    let career_name = match props.career.as_deref() {
        Some(c) if !c.is_empty() => c.to_string(),
        _ if ctx.classic_replacement => {
            classic_career_name(ctx.mobile_id)?.map_or_else(|| "undefined".to_string(), str::to_string)
        }
        _ => {
            log("error", &format!("[DEX] Enemy '{enemy_name}' has no defined career"));
            return Ok(None);
        }
    };
    if !ctx.careers.knows(&career_name) {
        log("error", &format!("[DEX] Enemy '{enemy_name}' has unknown career '{career_name}'"));
        return Ok(None);
    }
    if has("Behaviour")? {
        mobile.insert("behaviour".into(), parse_enum(MOBILE_BEHAVIOUR, cell("Behaviour")?, true, "MobileBehaviour")?);
    }
    let mut is_skeletal = false;
    if has("Affinity")? {
        if cell("Affinity")?.to_lowercase() == "skeletal" {
            is_skeletal = true;
            mobile.insert("affinity".into(), json!("Undead"));
        } else {
            let v = parse_enum(&indexed(MOBILE_AFFINITY), cell("Affinity")?, true, "MobileAffinity")?;
            mobile.insert("affinity".into(), v);
        }
    }
    if has("Team")? {
        mobile.insert("team".into(), parse_enum(&indexed(MOBILE_TEAMS), cell("Team")?, true, "MobileTeams")?);
    } else if !er {
        log("error", &format!("[DEX] Enemy '{enemy_name}' did not have a Team specified."));
        return Ok(None);
    }
    for (c, k) in [("MaleTexture", "maleTexture"), ("FemaleTexture", "femaleTexture")] {
        if has(c)? {
            mobile.insert(k.into(), jv(int(c)?));
        } else if !er {
            log("error", &format!("[DEX] Enemy '{enemy_name}' did not have a {c} specified."));
            return Ok(None);
        }
    }
    if has("CorpseTextureArchive")? && has("CorpseTextureRecord")? {
        let a = int("CorpseTextureArchive")?;
        let r = int("CorpseTextureRecord")?;
        mobile.insert("corpseTexture".into(), json!({ "archive": jv(a), "record": jv(r) }));
    } else if !er {
        log(
            "error",
            &format!(
                "[DEX] Enemy '{enemy_name}' did not have a CorpseTextureArchive or CorpseTextureRecord specified."
            ),
        );
        return Ok(None);
    }
    if has("FemaleCorpseTextureArchive")? && has("FemaleCorpseTextureRecord")? {
        let a = int("FemaleCorpseTextureArchive")?;
        let r = int("FemaleCorpseTextureRecord")?;
        mobile.insert("femaleCorpseTexture".into(), json!({ "archive": jv(a), "record": jv(r) }));
    }
    if has("HasIdle")? {
        mobile.insert("hasIdle".into(), json!(boolean("HasIdle")?));
    }
    if has("CastsMagic")? {
        mobile.insert("castsMagic".into(), json!(boolean("CastsMagic")?));
    }
    if has("NoSpellAnims")? {
        props.has_no_spell_animations = boolean("NoSpellAnims")?;
    }
    if has("HasRangedAttack")? {
        props.has_ranged_attack = boolean("HasRangedAttack")?;
    }
    if props.has_ranged_attack && mobile.get("rangedAttackAnimFrames").is_none_or(Value::is_null) {
        mobile.insert("rangedAttackAnimFrames".into(), json!([3, 2, 0, 0, 0, -1, 1, 1, 2, 3]));
    }
    if truthy_row(mobile, "castsMagic") {
        mobile.insert("hasRangedAttack1".into(), json!(true));
        mobile.insert("hasRangedAttack2".into(), json!(props.has_ranged_attack));
        if !props.has_no_spell_animations {
            mobile.insert("hasSpellAnimation".into(), json!(true));
        }
        if mobile.get("spellAnimFrames").is_none_or(Value::is_null) {
            mobile.insert("spellAnimFrames".into(), json!([0, 1, 2, 3, 3]));
        }
    } else {
        mobile.insert("hasRangedAttack1".into(), json!(props.has_ranged_attack));
        mobile.insert("hasRangedAttack2".into(), json!(false));
    }
    if has("PrimaryAttackAnimFrames")? {
        let v = parse_array_arg(Some(cell("PrimaryAttackAnimFrames")?), &at("PrimaryAttackAnimFrames"))?;
        mobile.insert("primaryAttackAnimFrames".into(), arr(&v));
    }
    for (n, chance) in [(2, 50.0), (3, 25.0), (4, 12.0), (5, 6.0)] {
        let fc = format!("PrimaryAttackAnimFrames{n}");
        if has(&fc)? {
            let v = parse_array_arg(Some(cell(&fc)?), &at(&fc))?;
            mobile.insert(format!("primaryAttackAnimFrames{n}"), arr(&v));
            let cc = format!("ChanceForAttack{n}");
            let c = if has(&cc)? { plain(&cc)? } else { chance };
            mobile.insert(format!("chanceForAttack{n}"), jv(c));
        }
    }
    let id = crate::js::to_number(mobile.get("id"));
    let monster = !er && is_monster_id(id);
    let num_of = |m: &Row, k: &str| crate::js::to_number(m.get(k));
    let plus_one = |x: f64| num_to_string(x + 1.0);
    if has("Level")? {
        mobile.insert("level".into(), jv(plain("Level")?));
    } else if monster {
        log("warn", &format!("[DEX] Monster '{enemy_name}' did not have a level specified. Defaulting to 1"));
        mobile.insert("level".into(), json!(1));
    }
    if has("MinDamage")? {
        mobile.insert("minDamage".into(), jv(plain("MinDamage")?));
    } else if monster {
        log("warn", &format!("[DEX] Monster '{enemy_name}' did not have a min damage specified. Defaulting to 1"));
        mobile.insert("minDamage".into(), json!(1));
    }
    if has("MaxDamage")? {
        mobile.insert("maxDamage".into(), jv(plain("MaxDamage")?));
    } else if monster {
        let m = num_of(mobile, "minDamage");
        log(
            "warn",
            &format!("[DEX] Monster '{enemy_name}' did not have a max damage specified. Defaulting to {}", plus_one(m)),
        );
        mobile.insert("maxDamage".into(), jv(m + 1.0));
    }
    for (c, k) in [
        ("MinDamage2", "minDamage2"),
        ("MaxDamage2", "maxDamage2"),
        ("MinDamage3", "minDamage3"),
        ("MaxDamage3", "maxDamage3"),
    ] {
        if has(c)? {
            mobile.insert(k.into(), jv(plain(c)?));
        }
    }
    if has("MinHealth")? {
        mobile.insert("minHealth".into(), jv(plain("MinHealth")?));
    } else if monster {
        log("warn", &format!("[DEX] Monster '{enemy_name}' did not have a min health specified. Defaulting to 1"));
        mobile.insert("minHealth".into(), json!(1));
    }
    if has("MaxHealth")? {
        mobile.insert("maxHealth".into(), jv(plain("MaxHealth")?));
    } else if monster {
        let m = num_of(mobile, "minHealth");
        log(
            "warn",
            &format!("[DEX] Monster '{enemy_name}' did not have a max health specified. Defaulting to {}", plus_one(m)),
        );
        mobile.insert("maxHealth".into(), jv(m + 1.0));
    }
    if has("ArmorValue")? {
        mobile.insert("armorValue".into(), jv(plain("ArmorValue")?));
    } else if monster {
        log("warn", &format!("[DEX] Monster '{enemy_name}' did not have an armor value specified. Defaulting to 0"));
        mobile.insert("armorValue".into(), json!(0));
    }
    if has("MinMetalToHit")? {
        let m = parse_enum(WEAPON_MATERIALS, cell("MinMetalToHit")?, true, "WeaponMaterialTypes")?;
        let v = match &m {
            Value::String(s) => jv(WEAPON_MATERIALS.iter().find(|(n, _)| n == s).map_or(f64::NAN, |(_, v)| *v as f64)),
            other => other.clone(),
        };
        mobile.insert("minMetalToHit".into(), v);
    }
    if has("Weight")? {
        mobile.insert("weight".into(), jv(plain("Weight")?));
    } else if monster {
        log("warn", &format!("[DEX] Monster '{enemy_name}' did not have a weight specified. Defaulting to 100"));
        mobile.insert("weight".into(), json!(100));
    }
    if has("SeesThroughInvisibility")? {
        mobile.insert("seesThroughInvisibility".into(), json!(boolean("SeesThroughInvisibility")?));
    }
    let monster_id = is_monster_id(id);
    // the C#'s own slip kept: a missing AttackSound writes BarkSound
    for (c, k, missing_key, class_default) in [
        ("MoveSound", "moveSound", "moveSound", 243),
        ("BarkSound", "barkSound", "barkSound", 244),
        ("AttackSound", "attackSound", "barkSound", 245),
    ] {
        if has(c)? {
            mobile.insert(k.into(), jv(plain(c)?));
        } else if !er {
            if monster_id {
                log(
                    "warn",
                    &format!("[DEX] Monster '{enemy_name}' does not have a defined {c}. This can cause issues."),
                );
                mobile.insert(missing_key.into(), json!(-1));
            } else {
                mobile.insert(missing_key.into(), json!(class_default));
            }
        }
    }
    if has("ParrySounds")? {
        mobile.insert("parrySounds".into(), json!(boolean("ParrySounds")?));
    }
    if has("CanOpenDoors")? {
        mobile.insert("canOpenDoors".into(), json!(boolean("CanOpenDoors")?));
    }
    if has("LootTableKey")? {
        mobile.insert("lootTableKey".into(), json!(cell("LootTableKey")?));
    }
    if has("MapChance")? {
        mobile.insert("mapChance".into(), jv(plain("MapChance")?));
    }
    if has("NoBlood")? {
        mobile.insert("bloodIndex".into(), json!(if boolean("NoBlood")? { 2 } else { 0 }));
    }
    if has("NoShadow")? {
        mobile.insert("noShadow".into(), json!(boolean("NoShadow")?));
    }
    if has("GlowColor")? {
        let ctx_s = format!("line={ln},column={}", col.get("GlowColor").unwrap_or(0));
        let c: Vec<f64> =
            parse_float_array_arg(Some(cell("GlowColor")?), &ctx_s)?.into_iter().map(|v| f64::from(v as f32)).collect();
        if c.len() < 3 {
            log("error", &format!("[DEX] Enemy '{enemy_name}' had invalid glow color '{}'", cell("GlowColor")?));
        } else {
            let a = if c.len() >= 4 { jv(c[3]) } else { json!(1) };
            mobile.insert("glowColor".into(), json!({ "r": jv(c[0]), "g": jv(c[1]), "b": jv(c[2]), "a": a }));
        }
    }
    props.is_skeletal = is_skeletal;
    if has("Group")? {
        props.group = parse_enum(ENEMY_GROUPS, cell("Group")?, false, "EnemyGroups")?;
    }
    if has("Language")? {
        props.language = parse_enum(&career_skills(), cell("Language")?, false, "Skills")?;
    }
    let mut spellbook = None;
    if has("Spellbook")? {
        let token = cell("Spellbook")?;
        let first = token.chars().next();
        if first.is_some_and(|c| c.is_ascii_digit()) || first == Some('[') || first == Some('{') {
            let name = num_to_string(ctx.mobile_id);
            spellbook = Some((name.clone(), parse_array_arg(Some(token), &at("Spellbook"))?));
            props.spellbook_table = Some(name);
        } else {
            props.spellbook_table = Some(token.into());
        }
    }
    if has("OnHit")? {
        props.on_hit_effect = plain("OnHit")?;
    }
    if has("ForcedGender")? {
        props.forced_gender = parse_enum(ENEMY_GENDERS, cell("ForcedGender")?, false, "EnemyGenders")?;
    }
    if has("Transparent")? {
        props.is_transparent = boolean("Transparent")?;
    }
    if has("EquipmentTable")? {
        props.equipment_table = Some(cell("EquipmentTable")?.into());
    }
    Ok(Some(LineOk { career_name, spellbook }))
}

/// A mod enemy as read: its row, props and career name.
#[derive(Clone, Debug, PartialEq)]
pub struct DexEnemy {
    /// The JS record's `row`.
    pub row: Row,
    /// The JS record's `props`.
    pub props: Props,
    /// The JS record's `careerName`.
    pub career_name: String,
}

/// A line of a classic id (kept for its writes over a later mod's row).
#[derive(Clone, Debug, PartialEq)]
pub struct ClassicLine {
    /// The JS record's `tokens`.
    pub tokens: Vec<String>,
    /// The JS record's `col`.
    pub col: Cols,
    /// The JS record's `lineNumber`.
    pub line_number: usize,
}

/// A classic id as the mod edits it: the whole row (none where its line failed), the props and the lines.
#[derive(Clone, Debug, PartialEq)]
pub struct ClassicEdit {
    /// The JS record's `row`.
    pub row: Option<Row>,
    /// The JS record's `props`.
    pub props: Props,
    /// The JS record's `lines`.
    pub lines: Vec<ClassicLine>,
}

/// src/systems/enemyExpansion/dexTables.js `readEnemyTables`' answer; every list in the JS Map's order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EnemyRead {
    /// The JS record's `enemies`.
    pub enemies: Vec<(f64, DexEnemy)>,
    /// The JS record's `classic`.
    pub classic: Vec<(f64, ClassicEdit)>,
    /// The JS record's `spellbooks`.
    pub spellbooks: Vec<(String, Vec<f64>)>,
    /// The JS record's `questFoes`.
    pub quest_foes: Vec<(f64, String)>,
}

impl EnemyRead {
    /// `enemies.get(id)`.
    pub fn enemy(&self, id: f64) -> Option<&DexEnemy> {
        self.enemies.iter().find(|(k, _)| *k == id).map(|(_, e)| e)
    }

    /// `classic.get(id)`.
    pub fn classic_of(&self, id: f64) -> Option<&ClassicEdit> {
        self.classic.iter().find(|(k, _)| *k == id).map(|(_, e)| e)
    }
}

/// readEnemyTables' readers of the game.
pub struct EnemyCtx<'a> {
    /// The live row of an id (`ENEMY_BASICS[id]`), `None` for none.
    pub live_row: &'a dyn Fn(f64) -> Option<Row>,
    /// `hasFoe(questName)`.
    pub has_foe: &'a dyn Fn(&str) -> bool,
    /// The JS record's `classicName`.
    pub classic_name: &'a dyn Fn(f64) -> Option<String>,
}

/// src/systems/enemyExpansion/dexTables.js `readEnemyTables` over the `.mdb.csv` files (name, text) in order.
pub fn read_enemy_tables(files: &[(String, String)], careers: &Careers, ctx: &EnemyCtx, log: Log) -> EnemyRead {
    let mut out = EnemyRead::default();
    for (asset_name, text) in files {
        let table = CsvTable::read(text);
        if table.fields.is_empty() || (table.fields.len() == 1 && table.fields[0].is_empty()) {
            continue;
        }
        let col = Cols::of(&table);
        let Some(id_col) = col.get("ID") else {
            log("error", &format!("[DEX] Monster DB file '{asset_name}': could not find field 'ID' in header"));
            continue;
        };
        for row in &table.rows {
            let r: Result<(), String> = (|| {
                let tok = row.tokens.get(id_col).map_or("undefined", String::as_str);
                let id = parse_cs_int(tok, "")?;
                let classic_replacement = is_classic_enemy_id(id);
                let enemy_replacement = classic_replacement || out.enemy(id).is_some();
                let mut mobile = if enemy_replacement {
                    let src = out
                        .enemy(id)
                        .map(|e| e.row.clone())
                        .or_else(|| out.classic_of(id).and_then(|c| c.row.clone()))
                        .or_else(|| (ctx.live_row)(id))
                        .unwrap_or_default();
                    let mut m = src;
                    m.insert("id".into(), jv(id));
                    m
                } else {
                    new_mobile_enemy(id)
                };
                let mut props = if classic_replacement {
                    match out.classic_of(id) {
                        Some(c) => c.props.clone(),
                        None => {
                            let p = Props {
                                has_ranged_attack: CLASSIC_RANGED.iter().any(|n| mobile_type(n) as f64 == id),
                                ..Props::default()
                            };
                            out.classic.push((id, ClassicEdit { row: None, props: p.clone(), lines: Vec::new() }));
                            p
                        }
                    }
                } else {
                    out.enemy(id).map(|e| e.props.clone()).unwrap_or_default()
                };
                let lctx = LineCtx {
                    mobile_id: id,
                    enemy_replacement,
                    classic_replacement,
                    careers,
                    line_number: row.line_number,
                    classic_name: ctx.classic_name,
                };
                let res = write_enemy_line(&mut mobile, &mut props, &row.tokens, &col, &lctx, log);
                // the props are the C#'s by reference: a line that fails half way keeps its writes
                if classic_replacement {
                    if let Some((_, c)) = out.classic.iter_mut().find(|(k, _)| *k == id) {
                        c.props = props.clone();
                    }
                } else if let Some((_, e)) = out.enemies.iter_mut().find(|(k, _)| *k == id) {
                    e.props = props.clone();
                }
                let Some(ok) = res? else { return Ok(()) };
                if let Some(sb) = ok.spellbook {
                    match out.spellbooks.iter_mut().find(|(n, _)| *n == sb.0) {
                        Some(e) => e.1 = sb.1,
                        None => out.spellbooks.push(sb),
                    }
                }
                if !enemy_replacement {
                    let quest_name = props.name.clone().unwrap_or_default().replace(' ', "_");
                    out.enemies.push((id, DexEnemy { row: mobile, props, career_name: ok.career_name }));
                    if !(ctx.has_foe)(&quest_name) {
                        out.quest_foes.push((id, quest_name));
                    }
                } else if classic_replacement {
                    if let Some((_, c)) = out.classic.iter_mut().find(|(k, _)| *k == id) {
                        c.row = Some(mobile);
                        c.lines.push(ClassicLine {
                            tokens: row.tokens.clone(),
                            col: col.clone(),
                            line_number: row.line_number,
                        });
                    }
                } else if let Some((_, e)) = out.enemies.iter_mut().find(|(k, _)| *k == id) {
                    e.row = mobile;
                    e.props = props;
                }
                Ok(())
            })();
            if let Err(e) = r {
                log("error", &format!("[DEX] Error while parsing {asset_name}:{}: {e}", row.line_number));
            }
        }
    }
    out
}

// ---- encounter tables ---------------------------------------------------------------------------------------------

/// src/systems/enemyExpansion/dexTables.js `DEX_DEFAULT_TABLES`: the 38 default tables' names, by table index.
pub fn dex_default_tables() -> Vec<String> {
    let mut v: Vec<String> = DUNGEON_TYPES.iter().map(|n| format!("Default{n}")).collect();
    v.push("DefaultUnderwater".into());
    for c in ["Desert", "Mountain", "Rainforest", "Subtropical", "Woodlands", "Haunted"] {
        for s in ["CityNight", "Day", "Night"] {
            v.push(format!("Default{c}{s}"));
        }
    }
    v
}

/// One encounter table.
#[derive(Clone, Debug, PartialEq)]
pub struct EncTable {
    /// The JS record's `name`.
    pub name: String,
    /// `null` for a default table.
    pub table_indices: Option<Vec<f64>>,
    /// `null` while its ids have not parsed.
    pub enemy_ids: Option<Vec<f64>>,
}

/// src/systems/enemyExpansion/dexTables.js `readEncounterTables`' answer: the tables (keyed by upper-cased name, in insertion order) and each
/// index's list of tables (indices into `all`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EncounterRead {
    /// The JS record's `all`.
    pub all: Vec<EncTable>,
    /// (upper-cased name, table) - the IgnoreCaseMap.
    pub tables: Vec<(String, usize)>,
    /// (index, tables) in the Map's order; -0 is 0 here.
    pub by_index: Vec<(f64, Vec<usize>)>,
}

impl EncounterRead {
    /// `tables.get(name)` (any case).
    pub fn table(&self, name: &str) -> Option<usize> {
        let u = name.to_uppercase();
        self.tables.iter().find(|(k, _)| *k == u).map(|(_, t)| *t)
    }

    fn set_table(&mut self, name: &str, t: usize) {
        let u = name.to_uppercase();
        match self.tables.iter_mut().find(|(k, _)| *k == u) {
            Some(e) => e.1 = t,
            None => self.tables.push((u, t)),
        }
    }

    fn at(&mut self, i: f64) -> &mut Vec<usize> {
        let k = if i == 0.0 { 0.0 } else { i };
        let p = match self.by_index.iter().position(|(x, _)| *x == k) {
            Some(p) => p,
            None => {
                self.by_index.push((k, Vec::new()));
                self.by_index.len() - 1
            }
        };
        &mut self.by_index[p].1
    }

    /// `byIndex.get(index) ?? []`: the tables.
    pub fn tables_at(&self, index: f64) -> Vec<&EncTable> {
        self.by_index
            .iter()
            .find(|(x, _)| *x == index)
            .map_or_else(Vec::new, |(_, l)| l.iter().map(|t| &self.all[*t]).collect())
    }
}

/// src/systems/enemyExpansion/dexTables.js `readEncounterTables` over the `.tdb.csv` files.
pub fn read_encounter_tables(files: &[(String, String)], log: Log) -> EncounterRead {
    let mut read = EncounterRead::default();
    for (asset_name, text) in files {
        let lines = csv_lines(text);
        let fields = split_csv_header(lines.first().map_or("", String::as_str));
        if fields.len() < 21 {
            log(
                "error",
                &format!("[DEX] Error while parsing {asset_name}: table database has invalid format (expected at least 21 columns)"),
            );
            continue;
        }
        let has_ti = fields[1].to_lowercase() == "table indices";
        for (k, line) in lines.iter().enumerate().skip(1) {
            let ln = k + 1;
            let r: Result<(), String> = (|| {
                let tokens = split_csv_line(line);
                if tokens.len() < 21 {
                    log(
                        "error",
                        &format!("[DEX] Error while parsing {asset_name}:{ln}: table database line has invalid format (expected at least 21 columns)"),
                    );
                    return Ok(());
                }
                let name = tokens[0].clone();
                let ctx2 = format!("line={ln}, column=2");
                let ids_ctx = format!("line={ln}");
                if let Some(t) = read.table(&name) {
                    if has_ti {
                        let ti = parse_array_arg(Some(&tokens[1]), &ctx2)?;
                        let old = read.all[t].table_indices.clone();
                        let same =
                            old.as_ref().is_some_and(|o| o.len() == ti.len() && o.iter().zip(&ti).all(|(a, b)| a == b));
                        if !ti.is_empty() && !same {
                            for i in old.unwrap_or_default() {
                                let all = &read.all;
                                let kept: Vec<usize> =
                                    read.by_index.iter().find(|(x, _)| *x == i).map_or_else(Vec::new, |(_, l)| {
                                        l.iter().copied().filter(|x| all[*x].name != name).collect()
                                    });
                                *read.at(i) = kept;
                            }
                            read.all[t].table_indices = Some(ti.clone());
                            for i in ti {
                                read.at(i).push(t);
                            }
                        }
                    }
                    let start = if has_ti { 2 } else { 1 };
                    let ids =
                        tokens[start..].iter().map(|id| parse_cs_int(id, &ids_ctx)).collect::<Result<Vec<_>, _>>()?;
                    read.all[t].enemy_ids = Some(ids);
                } else {
                    if !has_ti {
                        log("error", "[DEX] Error while parsing new encounter tables: table indices not specified");
                        return Ok(());
                    }
                    let ti = parse_array_arg(Some(&tokens[1]), &ctx2)?;
                    let t = read.all.len();
                    read.all.push(EncTable { name: name.clone(), table_indices: Some(ti.clone()), enemy_ids: None });
                    for i in ti {
                        read.at(i).push(t);
                    }
                    let ids = tokens[2..].iter().map(|id| parse_cs_int(id, &ids_ctx)).collect::<Result<Vec<_>, _>>()?;
                    read.all[t].enemy_ids = Some(ids);
                    read.set_table(&name, t);
                }
                Ok(())
            })();
            if let Err(e) = r {
                log("error", &format!("[DEX] Error while parsing {asset_name}:{ln}: {e}"));
            }
        }
    }
    read
}

/// src/systems/enemyExpansion/dexTables.js `addDefaultEncounterTables`: a `Default<type>` table from `vanilla(index)` for each index the mod's
/// tables did not name.
pub fn add_default_encounter_tables(read: &mut EncounterRead, vanilla: &dyn Fn(usize) -> Vec<f64>, log: Log) {
    for (index, name) in dex_default_tables().iter().enumerate() {
        if read.table(name).is_some() {
            if read.tables_at(index as f64).is_empty() {
                log("error", &format!("[DEX] Encounter index '{name}' has no tables"));
            }
            continue;
        }
        let t = read.all.len();
        read.all.push(EncTable { name: name.clone(), table_indices: None, enemy_ids: Some(vanilla(index)) });
        read.at(index as f64).push(t);
        read.set_table(name, t);
    }
}
