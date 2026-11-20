//! `src/systems/appearances.js` with the parts of `src/net/appearanceLaw.js` it reads: the looks a character holds
//! and the Wardrobe's acts.
//!
//! A look is `{ t, m, v }` (template, material, variant); its key is `"t.m.v"`. A character remembers every look it
//! has held (`entity.appearances`), and at a Clothing Store, an Armorer or a Weaponsmith a worn piece takes any held look
//! of its kind for a fee. The look rides the piece as its `appearance` field.
//!
//! Text is the English default of each `t(key, default)` the JS reads.

use std::collections::HashMap;
use std::sync::OnceLock;

use dfo_items::armor::{clamp_armor_variant, ARMOR_CHAIN, ARMOR_CHAIN2, ARMOR_IRON, ARMOR_LEATHER};
use dfo_items::info::material_name;
use dfo_items::{Item, ItemRules};
use serde_json::{json, Map, Value};

use crate::building_locks::types as bt;
use crate::js::{js_string, round};

/// `APPEARANCE_KINDS`: each template a look can be of, and its kind.
const APPEARANCE_KINDS: [(i64, &str); 43] = [
    (102, "chest"),
    (103, "hands"),
    (104, "legs"),
    (105, "leftArm"),
    (106, "rightArm"),
    (107, "head"),
    (108, "feet"),
    (109, "shield"),
    (110, "shield"),
    (111, "shield"),
    (112, "shield"),
    (113, "dagger"),
    (114, "shortBlade"),
    (116, "shortBlade"),
    (117, "shortBlade"),
    (118, "longBlade"),
    (119, "longBlade"),
    (120, "longBlade"),
    (121, "longBlade"),
    (122, "greatBlade"),
    (123, "greatBlade"),
    (115, "staff"),
    (124, "mace"),
    (125, "flail"),
    (126, "warhammer"),
    (127, "axe"),
    (128, "greatAxe"),
    (129, "bow"),
    (130, "bow"),
    (513, "axe"),
    (514, "lightFlail"),
    (515, "chest"),
    (516, "legs"),
    (517, "leftArm"),
    (518, "rightArm"),
    (519, "feet"),
    (520, "chest"),
    (521, "legs"),
    (522, "head"),
    (523, "feet"),
    (524, "hands"),
    (525, "leftArm"),
    (526, "rightArm"),
];

/// `LOOK_KIND_ORDER`: the kinds as the Wardrobe lists them, head to foot then the weapons.
pub const LOOK_KIND_ORDER: [&str; 19] = [
    "head",
    "rightArm",
    "leftArm",
    "chest",
    "hands",
    "legs",
    "feet",
    "shield",
    "dagger",
    "shortBlade",
    "longBlade",
    "greatBlade",
    "axe",
    "greatAxe",
    "mace",
    "flail",
    "warhammer",
    "staff",
    "bow",
];

/// `LOOK_VARIANTS`: the armour templates that draw more than one style, and how many.
const LOOK_VARIANTS: [(i64, i64); 7] = [(102, 5), (103, 2), (104, 7), (105, 5), (106, 5), (107, 6), (108, 3)];

/// `WARDROBE_FEE_SHARE`, `WARDROBE_FEE_MIN`: a look costs a twentieth of a piece of it, never under 25 gold.
pub const WARDROBE_FEE_SHARE: f64 = 20.0;
pub const WARDROBE_FEE_MIN: f64 = 25.0;
/// `WARDROBE_SHOPS`: the tailor and the two smiths.
pub const WARDROBE_SHOPS: [f64; 3] = [bt::CLOTHING_STORE, bt::ARMORER, bt::WEAPON_SMITH];

/// One look of the catalogue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    pub t: i64,
    pub m: i64,
    pub v: i64,
    pub kind: &'static str,
}

impl Look {
    /// `lookCode`: the look's key.
    pub fn code(&self) -> String {
        format!("{}.{}.{}", self.t, self.m, self.v)
    }
    /// The look as a piece carries it.
    pub fn to_field(&self) -> Value {
        json!({ "t": self.t, "m": self.m, "v": self.v })
    }
}

fn kind_of(t: i64) -> Option<&'static str> {
    APPEARANCE_KINDS.iter().find(|(k, _)| *k == t).map(|(_, v)| *v)
}

fn whole(v: Option<&Value>) -> Option<i64> {
    let x = v?.as_f64()?;
    (x.is_finite() && x.fract() == 0.0 && x.abs() < 9.0e15).then_some(x as i64)
}

/// `groupOfTemplate`: `Armor` or `Weapons` for a look's template, `None` for any other.
pub fn group_of_template(t: i64) -> Option<&'static str> {
    kind_of(t)?;
    let armor = (102..=112).contains(&t) || (515..=526).contains(&t);
    Some(if armor { "Armor" } else { "Weapons" })
}

/// `pieceKind`: the kind of look a piece takes, where its template is one of its group's.
pub fn piece_kind(item: &Value) -> Option<&'static str> {
    let t = whole(item.get("templateIndex"))?;
    let group = item.get("group").and_then(Value::as_str);
    (group_of_template(t) == group).then(|| kind_of(t)).flatten()
}

fn look_material(t: i64, m: i64) -> i64 {
    if group_of_template(t) == Some("Armor") && m == ARMOR_CHAIN2 {
        ARMOR_CHAIN
    } else {
        m
    }
}

/// `lookVariant`: a variant clamped to the styles its template and material draw.
pub fn look_variant(t: i64, m: i64, v: Option<i64>) -> i64 {
    let n = LOOK_VARIANTS.iter().find(|(k, _)| *k == t).map_or(0, |(_, n)| *n);
    if n == 0 {
        return 0;
    }
    let c = clamp_armor_variant(t as f64, m as f64, v.unwrap_or(0) as f64);
    // the clamp answers a whole number for whole inputs
    (c as i64).min(n - 1).max(0)
}

fn never_minted(t: i64, m: i64, v: i64) -> bool {
    t == 108 && look_material(t, m) == ARMOR_CHAIN && v != 1
}

/// `lookVariants`: the styles a template draws in a material, each once.
pub fn look_variants(t: i64, m: i64) -> Vec<i64> {
    let n = LOOK_VARIANTS.iter().find(|(k, _)| *k == t).map_or(0, |(_, n)| *n).max(1);
    let mut out: Vec<i64> = Vec::new();
    for v in 0..n {
        let x = look_variant(t, m, Some(v));
        if !out.contains(&x) {
            out.push(x);
        }
    }
    out.retain(|&v| !never_minted(t, m, v));
    out
}

struct Catalogue {
    all: Vec<Look>,
    by_key: HashMap<String, usize>,
}

fn catalogue() -> &'static Catalogue {
    static C: OnceLock<Catalogue> = OnceLock::new();
    C.get_or_init(|| {
        let armor_mats: Vec<i64> =
            [ARMOR_LEATHER, ARMOR_CHAIN].into_iter().chain((0..10).map(|i| ARMOR_IRON + i)).collect();
        let weapon_mats: Vec<i64> = (0..10).collect();
        let mut all = Vec::new();
        for kind in LOOK_KIND_ORDER {
            // LOOK_TEMPLATES: the keys 102..130 in ascending order, as Object.keys lists integer keys
            let mut temps: Vec<i64> = APPEARANCE_KINDS
                .iter()
                .filter(|(t, k)| (102..=130).contains(t) && *k == kind)
                .map(|(t, _)| *t)
                .collect();
            temps.sort_unstable();
            for t in temps {
                let mats = if group_of_template(t) == Some("Armor") { &armor_mats } else { &weapon_mats };
                for &m in mats {
                    for v in look_variants(t, m) {
                        all.push(Look { t, m, v, kind });
                    }
                }
            }
        }
        let by_key = all.iter().enumerate().map(|(i, a)| (a.code(), i)).collect();
        Catalogue { all, by_key }
    })
}

/// `ALL_LOOKS`: every look there is, in the Wardrobe's order.
pub fn all_looks() -> &'static [Look] {
    &catalogue().all
}

/// `lookOfKey`: the look a key names, `None` for any other value.
pub fn look_of_key(key: &Value) -> Option<&'static Look> {
    let c = catalogue();
    c.by_key.get(key.as_str()?).map(|&i| &c.all[i])
}

fn look_of_code(code: &str) -> Option<&'static Look> {
    look_of_key(&Value::from(code))
}

/// `lookCode` of any record: its three fields as text, the way a template string writes them.
fn code_of(a: &Value) -> String {
    let part = |k: &str| a.get(k).map_or_else(|| "undefined".to_string(), js_string);
    format!("{}.{}.{}", part("t"), part("m"), part("v"))
}

/// `isLook`: whole `t`, `m`, `v` naming a look there is.
pub fn is_look(a: &Value) -> bool {
    let ints = ["t", "m", "v"].iter().all(|k| whole(a.get(*k)).is_some());
    ints && look_of_code(&code_of(a)).is_some()
}

/// `lookOfPiece`: a piece's own look; `None` for an artifact, a gilded piece or a piece no look is of.
pub fn look_of_piece(item: &Value) -> Option<&'static Look> {
    let t = whole(item.get("templateIndex")).filter(|t| (102..=130).contains(t) && kind_of(*t).is_some())?;
    if group_of_template(t) != item.get("group").and_then(Value::as_str) {
        return None;
    }
    if item.get("artifact") == Some(&Value::Bool(true)) || item.get("rarity").and_then(Value::as_str) == Some("gilded")
    {
        return None;
    }
    // shortcut: a material that is not a number reads as no look, where the JS would key it as text
    let m = match item.get("material") {
        None | Some(Value::Null) => 0,
        v => whole(v)?,
    };
    let m = look_material(t, m);
    look_of_code(&format!("{}.{}.{}", t, m, look_variant(t, m, whole(item.get("variant")))))
}

/// `appearanceOf`: the look a piece is wearing (its `appearance`, or the wire's `ap`), where it is of the piece's kind.
pub fn appearance_of(item: &Value) -> Option<&'static Look> {
    if !item.is_object() {
        return None;
    }
    let raw = match item.get("appearance") {
        Some(a) if !a.is_null() => a.clone(),
        _ => match item.get("ap") {
            Some(Value::Array(ap)) => {
                let at = |i: usize| ap.get(i).cloned().unwrap_or(Value::Null);
                json!({ "t": at(0), "m": at(1), "v": at(2) })
            }
            _ => return None,
        },
    };
    if !is_look(&raw) {
        return None;
    }
    let look = look_of_code(&code_of(&raw))?;
    (piece_kind(item) == Some(look.kind)).then_some(look)
}

/// `isWardrobeShop`.
pub fn is_wardrobe_shop(building_type: Option<f64>) -> bool {
    building_type.is_some_and(|b| WARDROBE_SHOPS.contains(&b))
}

/// `lookStub`: a look's stand-in piece, for a namer or a pricer.
pub fn look_stub(look: &Look) -> Item {
    let mut it = Item::new(group_of_template(look.t).unwrap_or(""), look.t);
    it.set_num("material", look.m as f64);
    it.set_num("variant", look.v as f64);
    it
}

/// `wardrobeFee`: what laying a look over a piece costs.
pub fn wardrobe_fee(rules: &ItemRules, look: &Look) -> f64 {
    WARDROBE_FEE_MIN.max(round(rules.item_base_value(&look_stub(look)) / WARDROBE_FEE_SHARE))
}

/// `appearancesOf`: the keys of the looks a character holds, each once, in its list's order.
pub fn appearances_of(entity: &Value) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for k in entity.get("appearances").and_then(Value::as_array).into_iter().flatten() {
        if let (Some(_), Some(s)) = (look_of_key(k), k.as_str()) {
            if !out.iter().any(|o| o == s) {
                out.push(s.to_string());
            }
        }
    }
    out
}

/// `holdsLook`.
pub fn holds_look(entity: &Value, look: &Look) -> bool {
    appearances_of(entity).contains(&look.code())
}

/// `noteHeldLooks`: every armour piece and weapon in the pack, the wagon and the Materials Bag adds its look; the list
/// is replaced in the catalogue's order. How many looks were added.
///
/// The JS keeps a per-record memo so a frame's sweep reads each piece once; the answer is the same without it.
pub fn note_held_looks(entity: &mut Value) -> usize {
    if !entity.is_object() {
        return 0;
    }
    let mut fresh = Vec::new();
    for list in ["items", "wagonItems", "bagItems"] {
        for it in entity.get(list).and_then(Value::as_array).into_iter().flatten() {
            let g = it.get("group").and_then(Value::as_str);
            if g != Some("Armor") && g != Some("Weapons") {
                continue;
            }
            if let Some(l) = look_of_piece(it) {
                fresh.push(l.code());
            }
        }
    }
    let have = appearances_of(entity);
    let mut add: Vec<String> = fresh.into_iter().filter(|k| !have.contains(k)).collect();
    add.dedup();
    add.sort_unstable();
    add.dedup();
    if add.is_empty() {
        return 0;
    }
    let all: Vec<Value> =
        all_looks().iter().map(Look::code).filter(|k| have.contains(k) || add.contains(k)).map(Value::from).collect();
    if let Some(m) = entity.as_object_mut() {
        m.insert("appearances".into(), Value::Array(all));
    }
    add.len()
}

/// One kind's group on the Wardrobe's page: its looks in the catalogue's order, each with whether it is held.
#[derive(Clone, Debug, PartialEq)]
pub struct LookGroup {
    pub kind: &'static str,
    pub held: usize,
    pub total: usize,
    pub looks: Vec<(&'static Look, bool)>,
}

/// `lookGroups`.
pub fn look_groups(entity: &Value) -> Vec<LookGroup> {
    let have = appearances_of(entity);
    LOOK_KIND_ORDER
        .iter()
        .map(|&kind| {
            let looks: Vec<(&Look, bool)> =
                all_looks().iter().filter(|a| a.kind == kind).map(|a| (a, have.contains(&a.code()))).collect();
            LookGroup { kind, held: looks.iter().filter(|l| l.1).count(), total: looks.len(), looks }
        })
        .collect()
}

/// `looksCount`: `(held, total)`.
pub fn looks_count(entity: &Value) -> (usize, usize) {
    (appearances_of(entity).len(), all_looks().len())
}

/// `kindName`: a kind's name as a page heads its group.
pub fn kind_name(kind: &str) -> String {
    let name = match kind {
        "head" => "Head",
        "rightArm" => "Right arm",
        "leftArm" => "Left arm",
        "chest" => "Chest",
        "hands" => "Hands",
        "legs" => "Legs",
        "feet" => "Feet",
        "shield" => "Shields",
        "dagger" => "Daggers",
        "shortBlade" => "Short blades",
        "longBlade" => "Long blades",
        "greatBlade" => "Two-handed blades",
        "axe" => "One-handed axes",
        "greatAxe" => "Two-handed axes",
        "mace" => "Maces",
        "flail" => "Flails",
        "warhammer" => "Warhammers",
        "staff" => "Staves",
        "bow" => "Bows",
        other => other,
    };
    name.to_string()
}

/// `lookStyle`: a look's style among its material's, 1-based, or 0 where the material draws one style only.
pub fn look_style(look: &Look) -> usize {
    let vs = look_variants(look.t, look.m);
    if vs.len() > 1 {
        vs.iter().position(|&v| v == look.v).map_or(0, |i| i + 1)
    } else {
        0
    }
}

/// `lookName`: "Steel Cuirass", "Iron Helm, style 3".
pub fn look_name(rules: &ItemRules, look: &Look) -> String {
    let stub = look_stub(look);
    let material = material_name(&stub);
    let name = rules.book.by_index(look.t as f64).and_then(|t| t.name.clone()).unwrap_or_default();
    let whole = if material.is_empty() { name } else { format!("{material} {name}") };
    match look_style(look) {
        0 => whole,
        n => format!("{whole}, style {n}"),
    }
}

/// `lookLine`: "Looks like Ebony Katana", or empty where the piece wears its own look.
pub fn look_line(rules: &ItemRules, item: &Value) -> String {
    appearance_of(item).map_or_else(String::new, |a| format!("Looks like {}", look_name(rules, a)))
}

/// `wardrobePieces`: the worn pieces a look can be laid over, as `(slot, kind)`, head to foot then the hands.
pub fn wardrobe_pieces(table: &[Value]) -> Vec<(usize, &'static str)> {
    let order = |k: &str| LOOK_KIND_ORDER.iter().position(|o| *o == k).unwrap_or(usize::MAX);
    let mut out: Vec<(usize, &str)> = table
        .iter()
        .enumerate()
        .filter_map(|(slot, it)| piece_kind(it).filter(|k| LOOK_KIND_ORDER.contains(k)).map(|k| (slot, k)))
        .collect();
    out.sort_by_key(|&(slot, k)| (order(k), slot));
    out
}

/// `looksForPiece`: every held look of a piece's kind but its own.
pub fn looks_for_piece(entity: &Value, item: &Value) -> Vec<&'static Look> {
    let Some(kind) = piece_kind(item) else { return Vec::new() };
    let own = look_of_piece(item);
    let have = appearances_of(entity);
    all_looks().iter().filter(|a| a.kind == kind && Some(*a) != own && have.contains(&a.code())).collect()
}

/// What the Wardrobe reads of the character beside the piece: whether the piece is worn now, and the gold carried.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wearer {
    pub worn: bool,
    pub gold: f64,
}

/// `wearRefusal`: why a look cannot be laid over a piece now, by its word, or `None`.
pub fn wear_refusal(
    rules: &ItemRules,
    entity: &Value,
    who: Wearer,
    item: &Value,
    look: Option<&Value>,
) -> Option<&'static str> {
    let Some(a) = look.filter(|l| crate::js::truthy(l)).and_then(|l| look_of_code(&code_of(l))) else {
        return Some("look");
    };
    if !who.worn {
        return Some("worn");
    }
    if piece_kind(item) != Some(a.kind) {
        return Some("kind");
    }
    if look_of_piece(item) == Some(a) {
        return Some("own");
    }
    if !holds_look(entity, a) {
        return Some("uncollected");
    }
    if appearance_of(item) == Some(a) {
        return Some("same");
    }
    if who.gold < wardrobe_fee(rules, a) {
        return Some("gold");
    }
    None
}

/// What `wearAppearance` answers.
#[derive(Clone, Debug, PartialEq)]
pub struct Worn {
    pub ok: bool,
    pub reason: Option<&'static str>,
    pub fee: f64,
}

/// `wearAppearance`: lay a look over a worn piece. The piece takes the look; the caller deducts `fee` from the gold
/// carried (src/systems/court.js deductGold). Refused in a word, nothing taken.
pub fn wear_appearance(rules: &ItemRules, entity: &Value, who: Wearer, item: &mut Value, look: Option<&Value>) -> Worn {
    if let Some(reason) = wear_refusal(rules, entity, who, item, look) {
        return Worn { ok: false, reason: Some(reason), fee: 0.0 };
    }
    let Some(a) = look.and_then(|l| look_of_code(&code_of(l))) else {
        return Worn { ok: false, reason: Some("look"), fee: 0.0 };
    };
    let fee = wardrobe_fee(rules, a);
    if let Some(m) = item.as_object_mut() {
        m.insert("appearance".into(), a.to_field());
    }
    Worn { ok: true, reason: None, fee }
}

/// `clearAppearance`: a worn piece's own look back, for nothing. `Err` holds the refusal's word.
pub fn clear_appearance(worn: bool, item: &mut Value) -> Result<(), &'static str> {
    if !worn {
        return Err("worn");
    }
    let Some(m) = item.as_object_mut() else { return Err("none") };
    if !m.get("appearance").is_some_and(crate::js::truthy) {
        return Err("none");
    }
    m.shift_remove("appearance");
    Ok(())
}

/// `previewPiece`: a copy of the piece wearing `look` (its own look for `None`), for the preview's drawing.
pub fn preview_piece(item: &Value, look: Option<&Look>) -> Value {
    let mut own: Map<String, Value> = item.as_object().cloned().unwrap_or_default();
    own.shift_remove("appearance");
    if let Some(l) = look {
        own.insert("appearance".into(), l.to_field());
    }
    Value::Object(own)
}

/// `slotName`: the slot a piece is worn in, as a page names it.
pub fn slot_name(slot: i64) -> String {
    match slot {
        12 => kind_name("head"),
        13 => kind_name("rightArm"),
        15 => kind_name("leftArm"),
        18 => kind_name("chest"),
        20 => kind_name("hands"),
        23 => kind_name("legs"),
        26 => kind_name("feet"),
        19 => "Right hand".into(),
        21 => "Left hand".into(),
        _ => String::new(),
    }
}
