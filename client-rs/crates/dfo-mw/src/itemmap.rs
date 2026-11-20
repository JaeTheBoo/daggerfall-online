//! Every Daggerfall equippable against Morrowind's records, ported from src/formats/morrowind/mwItemMap.js:
//! garments by CLOT type (and dye, rung and pick), armour by search token and material chain, and the worn-body
//! composer (the priority law, robe and skirt reserves, the shield's own ladder, the port's own models, a beast's
//! feet and helms). A row that resolves to nothing says why in a note; the skin stands. Display data only.
use crate::fp_records::Weapon;
use crate::fp_records::{Armor, BodyPart, Clothing, PartRef};
use crate::fp_rig::ARM_PARTS;
use crate::fp_tables::{df_to_mw_material, DF_TO_MW_WEAPON};
use crate::jsmath::hypot3;
use serde::Serialize;
use std::collections::HashMap;

/// Daggerfall's armour templates (src/combat/enemyEquipment.js ARMOR_ENUM), in the table's order.
pub mod armor_enum {
    pub const CUIRASS: i32 = 102;
    pub const GAUNTLETS: i32 = 103;
    pub const GREAVES: i32 = 104;
    pub const LEFT_PAULDRON: i32 = 105;
    pub const RIGHT_PAULDRON: i32 = 106;
    pub const HELM: i32 = 107;
    pub const BOOTS: i32 = 108;
    pub const BUCKLER: i32 = 109;
    pub const ROUND_SHIELD: i32 = 110;
    pub const KITE_SHIELD: i32 = 111;
    pub const TOWER_SHIELD: i32 = 112;
}
use armor_enum as ae;
pub const ARMOR_ENUM: [(&str, i32); 11] = [
    ("Cuirass", ae::CUIRASS),
    ("Gauntlets", ae::GAUNTLETS),
    ("Greaves", ae::GREAVES),
    ("Left_Pauldron", ae::LEFT_PAULDRON),
    ("Right_Pauldron", ae::RIGHT_PAULDRON),
    ("Helm", ae::HELM),
    ("Boots", ae::BOOTS),
    ("Buckler", ae::BUCKLER),
    ("Round_Shield", ae::ROUND_SHIELD),
    ("Kite_Shield", ae::KITE_SHIELD),
    ("Tower_Shield", ae::TOWER_SHIELD),
];

/// Daggerfall's armour materials (src/systems/armorMaterials.js ARMOR_MATERIAL), in the table's order.
pub const ARMOR_MATERIAL: [(&str, i32); 14] = [
    ("None", -1),
    ("Leather", 0x0000),
    ("Chain", 0x0100),
    ("Chain2", 0x0103),
    ("Iron", 0x0200),
    ("Steel", 0x0201),
    ("Silver", 0x0202),
    ("Elven", 0x0203),
    ("Dwarven", 0x0204),
    ("Mithril", 0x0205),
    ("Adamantium", 0x0206),
    ("Ebony", 0x0207),
    ("Orcish", 0x0208),
    ("Daedric", 0x0209),
];
pub fn armor_material(name: &str) -> Option<i32> {
    ARMOR_MATERIAL.iter().find(|(n, _)| *n == name).map(|e| e.1)
}
fn armor_material_name(v: i32) -> Option<&'static str> {
    ARMOR_MATERIAL.iter().find(|(_, x)| *x == v).map(|e| e.0)
}

/// MW's CLOT types (loadclot.hpp).
pub mod clothing_type {
    pub const PANTS: i64 = 0;
    pub const SHOES: i64 = 1;
    pub const SHIRT: i64 = 2;
    pub const BELT: i64 = 3;
    pub const ROBE: i64 = 4;
    pub const RGLOVE: i64 = 5;
    pub const LGLOVE: i64 = 6;
    pub const SKIRT: i64 = 7;
    pub const RING: i64 = 8;
    pub const AMULET: i64 = 9;
}
use clothing_type as ct;

/// The wearable garment templates' names (src/characters/itemTemplates.json, indices 141..216).
pub const CLOTHING_NAME: [(i32, &str); 76] = [
    (141, "Straps"),
    (142, "Armbands"),
    (143, "Kimono"),
    (144, "Fancy Armbands"),
    (145, "Sash"),
    (146, "Eodoric"),
    (147, "Shoes"),
    (148, "Tall Boots"),
    (149, "Boots"),
    (150, "Sandals"),
    (151, "Casual Pants"),
    (152, "Breeches"),
    (153, "Short Skirt"),
    (154, "Casual Cloak"),
    (155, "Formal Cloak"),
    (156, "Khajiit Suit"),
    (157, "Dwynnen Surcoat"),
    (158, "Short Tunic"),
    (159, "Formal Tunic"),
    (160, "Toga"),
    (161, "Reversible Tunic"),
    (162, "Loincloth"),
    (163, "Plain Robes"),
    (164, "Priest Robes"),
    (165, "Short Shirt"),
    (166, "Short Shirt"),
    (167, "Long Shirt"),
    (168, "Long Shirt"),
    (169, "Short Shirt"),
    (170, "Short Shirt"),
    (171, "Long Shirt"),
    (172, "Long Shirt"),
    (173, "Open Tunic"),
    (174, "Wrap"),
    (175, "Long Skirt"),
    (176, "Anticlere Surcoat"),
    (177, "Challenger Straps"),
    (178, "Short Shirt"),
    (179, "Long Shirt"),
    (180, "Vest"),
    (181, "Champion Straps"),
    (182, "Brassiere"),
    (183, "Formal Brassiere"),
    (184, "Peasant Blouse"),
    (185, "Eodoric"),
    (186, "Shoes"),
    (187, "Tall Boots"),
    (188, "Boots"),
    (189, "Sandals"),
    (190, "Casual Pants"),
    (191, "Casual Cloak"),
    (192, "Formal Cloak"),
    (193, "Khajiit Suit"),
    (194, "Formal Eodoric"),
    (195, "Evening Gown"),
    (196, "Day Gown"),
    (197, "Casual Dress"),
    (198, "Strapless Dress"),
    (199, "Loincloth"),
    (200, "Plain Robes"),
    (201, "Priestess Robes"),
    (202, "Short Shirt"),
    (203, "Short Shirt"),
    (204, "Long Shirt"),
    (205, "Long Shirt"),
    (206, "Short Shirt"),
    (207, "Short Shirt"),
    (208, "Long Shirt"),
    (209, "Long Shirt"),
    (210, "Open Tunic"),
    (211, "Wrap"),
    (212, "Long Skirt"),
    (213, "Tights"),
    (214, "Short Shirt"),
    (215, "Long Shirt"),
    (216, "Vest"),
];
pub fn clothing_name(template: i32) -> Option<&'static str> {
    CLOTHING_NAME.iter().find(|(i, _)| *i == template).map(|e| e.1)
}

/// A garment row: the CLOT type it resolves against and the reserve it triggers ("robe" or "skirt").
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct ClothingRow {
    #[serde(rename = "type")]
    pub kind: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reserve: Option<&'static str>,
}
const fn crow(kind: i64, reserve: Option<&'static str>) -> ClothingRow {
    ClothingRow { kind, reserve }
}
const ROBE: Option<&str> = Some("robe");
const SKIRT: Option<&str> = Some("skirt");
pub const DF_CLOTHING_ROWS: [(&str, ClothingRow); 43] = [
    ("Straps", crow(ct::SHIRT, None)),
    ("Challenger Straps", crow(ct::SHIRT, None)),
    ("Champion Straps", crow(ct::SHIRT, None)),
    ("Armbands", crow(ct::SHIRT, None)),
    ("Fancy Armbands", crow(ct::SHIRT, None)),
    ("Eodoric", crow(ct::SHIRT, None)),
    ("Formal Eodoric", crow(ct::SHIRT, None)),
    ("Short Tunic", crow(ct::SHIRT, None)),
    ("Formal Tunic", crow(ct::SHIRT, None)),
    ("Reversible Tunic", crow(ct::SHIRT, None)),
    ("Open Tunic", crow(ct::SHIRT, None)),
    ("Short Shirt", crow(ct::SHIRT, None)),
    ("Long Shirt", crow(ct::SHIRT, None)),
    ("Vest", crow(ct::SHIRT, None)),
    ("Brassiere", crow(ct::SHIRT, None)),
    ("Formal Brassiere", crow(ct::SHIRT, None)),
    ("Peasant Blouse", crow(ct::SHIRT, None)),
    ("Khajiit Suit", crow(ct::SHIRT, None)),
    ("Casual Pants", crow(ct::PANTS, None)),
    ("Breeches", crow(ct::PANTS, None)),
    ("Loincloth", crow(ct::PANTS, None)),
    ("Tights", crow(ct::PANTS, None)),
    ("Shoes", crow(ct::SHOES, None)),
    ("Sandals", crow(ct::SHOES, None)),
    ("Boots", crow(ct::SHOES, None)),
    ("Tall Boots", crow(ct::SHOES, None)),
    ("Short Skirt", crow(ct::SKIRT, SKIRT)),
    ("Long Skirt", crow(ct::SKIRT, SKIRT)),
    ("Wrap", crow(ct::SKIRT, SKIRT)),
    ("Sash", crow(ct::BELT, None)),
    ("Kimono", crow(ct::ROBE, ROBE)),
    ("Toga", crow(ct::ROBE, ROBE)),
    ("Plain Robes", crow(ct::ROBE, ROBE)),
    ("Priest Robes", crow(ct::ROBE, ROBE)),
    ("Priestess Robes", crow(ct::ROBE, ROBE)),
    ("Casual Cloak", crow(ct::ROBE, ROBE)),
    ("Formal Cloak", crow(ct::ROBE, ROBE)),
    ("Dwynnen Surcoat", crow(ct::ROBE, ROBE)),
    ("Anticlere Surcoat", crow(ct::ROBE, ROBE)),
    ("Casual Dress", crow(ct::ROBE, ROBE)),
    ("Strapless Dress", crow(ct::ROBE, ROBE)),
    ("Evening Gown", crow(ct::ROBE, ROBE)),
    ("Day Gown", crow(ct::ROBE, ROBE)),
];
pub fn clothing_row(name: &str) -> Option<ClothingRow> {
    DF_CLOTHING_ROWS.iter().find(|(n, _)| *n == name).map(|e| e.1)
}

/// The reference's reserve lists (npcanimation.cpp:635-650), by PRT index.
pub fn reserves(kind: Option<&str>) -> &'static [usize] {
    match kind {
        Some("robe") => &[4, 5, 21, 22, 13, 14, 19, 20, 11, 12, 3],
        Some("skirt") => &[4, 21, 22],
        _ => &[],
    }
}

/// Daggerfall's armour material to the tokens Morrowind's armour ids carry, a chain tried in order.
pub const DF_TO_MW_ARMOR_MATERIAL: [(&str, &[&str]); 13] = [
    ("Leather", &["netch"]),
    ("Chain", &["chain", "iron"]),
    ("Chain2", &["chain", "iron"]),
    ("Iron", &["iron"]),
    ("Steel", &["steel"]),
    ("Silver", &["steel"]),
    ("Elven", &["steel"]),
    ("Dwarven", &["dwemer"]),
    ("Mithril", &["ebony"]),
    ("Adamantium", &["adamantium", "ebony"]),
    ("Ebony", &["ebony"]),
    ("Orcish", &["orcish"]),
    ("Daedric", &["daedric"]),
];
fn armor_chain(name: &str) -> Option<&'static [&'static str]> {
    DF_TO_MW_ARMOR_MATERIAL.iter().find(|(n, _)| *n == name).map(|e| e.1)
}

/// Daggerfall's own colour per material: the mean of its 16-index ART_PAL band.
pub const DF_MATERIAL_RGB: [(&str, [u8; 3]); 13] = [
    ("Iron", [0x4e, 0x4e, 0x53]),
    ("Steel", [0x79, 0x79, 0x79]),
    ("Silver", [0xa3, 0xa3, 0xa7]),
    ("Elven", [0xa6, 0xa6, 0xa7]),
    ("Dwarven", [0x97, 0x8a, 0x10]),
    ("Mithril", [0x2a, 0x38, 0x49]),
    ("Adamantium", [0x2e, 0x2e, 0x30]),
    ("Ebony", [0x3a, 0x3a, 0x3a]),
    ("Orcish", [0x31, 0x40, 0x26]),
    ("Daedric", [0x83, 0x2c, 0x10]),
    ("Leather", [0x8e, 0x63, 0x47]),
    ("Chain", [0x6b, 0x6b, 0x75]),
    ("Chain2", [0x6b, 0x6b, 0x75]),
];
/// Daggerfall's ten clothing dyes, by index.
pub const DF_CLOTHING_DYE_RGB: [[u8; 3]; 10] = [
    [0x4d, 0x6f, 0x9b],
    [0x6b, 0x6b, 0x75],
    [0x83, 0x2c, 0x10],
    [0x8e, 0x63, 0x47],
    [0x80, 0x59, 0x6f],
    [0x8e, 0x72, 0x4e],
    [0x79, 0x79, 0x79],
    [0x4e, 0x7a, 0x7b],
    [0x97, 0x8a, 0x10],
    [0x56, 0x70, 0x53],
];
const DYE_NAMES: [&str; 10] =
    ["Blue", "Grey", "Red", "Dark Brown", "Purple", "Light Brown", "White", "Aquamarine", "Yellow", "Green"];

/// An armour row: `tokens` tried in order, `not` excluded, `sides` one record per side.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct ArmorRow {
    pub tokens: &'static [&'static str],
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    pub not: &'static [&'static str],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sides: Option<&'static [&'static str]>,
}
const fn arow(
    tokens: &'static [&'static str],
    not: &'static [&'static str],
    sides: Option<&'static [&'static str]>,
) -> ArmorRow {
    ArmorRow { tokens, not, sides }
}
const ROW_CUIRASS: ArmorRow = arow(&["cuirass"], &[], None);
const ROW_GREAVES: ArmorRow = arow(&["greaves"], &[], None);
const ROW_HELM: ArmorRow = arow(&["helmet", "helm"], &[], None);
const ROW_BOOTS: ArmorRow = arow(&["boots"], &[], None);
const ROW_GAUNTLETS: ArmorRow = arow(&["gauntlet", "bracer"], &[], Some(&["left", "right"]));
const ROW_LEFT_PAULDRON: ArmorRow = arow(&["pauldron"], &[], Some(&["left"]));
const ROW_RIGHT_PAULDRON: ArmorRow = arow(&["pauldron"], &[], Some(&["right"]));
const ROW_SHIELD: ArmorRow = arow(&["shield"], &["towershield"], None);
const ROW_TOWER: ArmorRow = arow(&["towershield"], &[], None);

/// The classic rows, and a mod's pieces against the classic row of their shape (templates 515-526).
pub fn armor_row_of(template: i32) -> Option<ArmorRow> {
    Some(match template {
        ae::CUIRASS | 515 | 520 => ROW_CUIRASS,
        ae::GREAVES | 516 | 521 => ROW_GREAVES,
        ae::HELM | 522 => ROW_HELM,
        ae::BOOTS | 519 | 523 => ROW_BOOTS,
        ae::GAUNTLETS | 524 => ROW_GAUNTLETS,
        ae::LEFT_PAULDRON | 517 => ROW_LEFT_PAULDRON,
        ae::RIGHT_PAULDRON | 518 => ROW_RIGHT_PAULDRON,
        ae::BUCKLER | ae::ROUND_SHIELD | ae::KITE_SHIELD => ROW_SHIELD,
        ae::TOWER_SHIELD => ROW_TOWER,
        525 => arow(&["bracer", "gauntlet"], &[], Some(&["left"])),
        526 => arow(&["bracer", "gauntlet"], &[], Some(&["right"])),
        _ => return None,
    })
}
fn is_helm_row(template: i32) -> bool {
    armor_row_of(template) == Some(ROW_HELM)
}

/// A CLOT id's rung on the clothing ladder (common_, expensive_, extravagant_, exquisite_), or -1.
pub fn clothing_tier_of(id: &str) -> i32 {
    let l = id.to_lowercase();
    ["common", "expensive", "extravagant", "exquisite"]
        .iter()
        .position(|t| l.strip_prefix(t).is_some_and(|r| r.starts_with('_')))
        .map_or(-1, |i| i as i32)
}
pub const CLOTH_PICK_NEAREST: usize = 3;
pub const CLOTH_PICK_BAND: [f64; 2] = [1.5, 32.0];

pub const WEREWOLF_ROBE_ID: &str = "werewolfrobe";
/// The werewolf's robe, the last record of the id winning.
pub fn werewolf_robe_of(clothes: &[Clothing]) -> Option<&Clothing> {
    clothes.iter().rev().find(|c| c.id == WEREWOLF_ROBE_ID)
}

/// A measured colour of a record (the build's texture sampler), None when nothing is measurable.
pub type ColourOf<'a, R> = &'a dyn Fn(&R) -> Option<[f64; 3]>;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ClothingPick {
    pub record: Option<Clothing>,
    pub row: Option<ClothingRow>,
    pub note: String,
}

/// Math.round for the non-negative distances the notes print.
fn js_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

/// One garment against the CLOT records: by type, id-sorted, unenchanted, never the werewolf's robe, with a
/// ground mesh; narrowed to a person's rung, then picked by dye (and a person's pick among the nearest).
pub fn mw_clothing_record(
    clothes: &[Clothing],
    name: &str,
    dye: Option<i64>,
    colour_of: Option<ColourOf<Clothing>>,
    tier: Option<i64>,
    pick: Option<i64>,
) -> ClothingPick {
    let Some(row) = clothing_row(name) else {
        return ClothingPick { record: None, row: None, note: format!("\"{name}\" is not a garment row") };
    };
    let mut pool: Vec<&Clothing> = clothes
        .iter()
        .filter(|c| c.kind == row.kind && !c.enchanted && c.id != WEREWOLF_ROBE_ID && !c.model.is_empty())
        .collect();
    pool.sort_by(|a, b| a.id.cmp(&b.id));
    if pool.is_empty() {
        let note = format!("no MW clothing of type {} in these archives - the classic sprite stands", row.kind);
        return ClothingPick { record: None, row: Some(row), note };
    }
    let picking = pick.filter(|p| *p >= 0);
    if let Some(t) = tier.filter(|t| (0..=3).contains(t)) {
        for d in [0, -1, 1, -2, 2, -3, 3] {
            let r = t + d;
            if !(0..=3).contains(&r) {
                continue;
            }
            let rung: Vec<&Clothing> = pool.iter().copied().filter(|c| clothing_tier_of(&c.id) as i64 == r).collect();
            if !rung.is_empty() {
                pool = rung;
                break;
            }
        }
    }
    // JS `dye | 0` indexes the table; an index outside it is no dye
    let want = dye.and_then(|d| usize::try_from(d as i32).ok()).and_then(|d| DF_CLOTHING_DYE_RGB.get(d));
    if let (Some(want), Some(colour_of)) = (want, colour_of) {
        let w = want.map(|v| v as f64);
        let mut best: Option<&Clothing> = None;
        let mut best_d = f64::INFINITY;
        let mut near: Vec<(&Clothing, f64)> = vec![];
        for c in &pool {
            let Some(rgb) = colour_of(c) else { continue };
            let d = hypot3(rgb[0] - w[0], rgb[1] - w[1], rgb[2] - w[2]);
            if picking.is_some() {
                near.push((c, d));
            }
            if d < best_d {
                best_d = d;
                best = Some(c);
            }
        }
        if let (Some(p), false) = (picking, near.is_empty()) {
            near.sort_by(|a, b| match a.1.partial_cmp(&b.1) {
                Some(o) if o != std::cmp::Ordering::Equal => o,
                _ => a.0.id.cmp(&b.0.id),
            });
            let band = near[0].1 * CLOTH_PICK_BAND[0] + CLOTH_PICK_BAND[1];
            let mut k = CLOTH_PICK_NEAREST.min(near.len());
            while k > 1 && near[k - 1].1 > band {
                k -= 1;
            }
            let i = (p as usize) % k;
            let chosen = near[i];
            let note = format!("picked by dye (distance {}, {} of the {k} nearest)", js_round(chosen.1), i + 1);
            return ClothingPick { record: Some(chosen.0.clone()), row: Some(row), note };
        }
        if let Some(b) = best {
            let note = format!("resolved by dye (distance {})", js_round(best_d));
            return ClothingPick { record: Some(b.clone()), row: Some(row), note };
        }
    }
    if let Some(p) = picking {
        let i = (p as usize) % pool.len();
        let note = format!("picked ({} of {})", i + 1, pool.len());
        return ClothingPick { record: Some(pool[i].clone()), row: Some(row), note };
    }
    ClothingPick { record: Some(pool[0].clone()), row: Some(row), note: "resolved".into() }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ArmorPick {
    pub records: Vec<Armor>,
    pub row: Option<ArmorRow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub material: Option<&'static str>,
    pub note: String,
}

/// One armour piece against the ARMO records: the material chain walked by piece, id-sorted, sided where the row
/// asks. Empty `records` keeps the classic sprite; the note says why.
pub fn mw_armor_records(armors: &[Armor], template: i32, material: Option<i32>) -> ArmorPick {
    let Some(row) = armor_row_of(template) else {
        return ArmorPick {
            records: vec![],
            row: None,
            material: None,
            note: format!("template {template} is not an armor row"),
        };
    };
    let m_name = material.and_then(armor_material_name);
    let Some(chain) = m_name.and_then(armor_chain) else {
        let shown = m_name.map_or_else(|| material.map_or("undefined".into(), |m| m.to_string()), str::to_string);
        return ArmorPick {
            records: vec![],
            row: Some(row),
            material: None,
            note: format!("no MW material for {shown}"),
        };
    };
    let by_token = |tok: &str| -> Vec<&Armor> {
        armors
            .iter()
            .filter(|r| {
                let id = r.id.to_lowercase();
                id.contains(tok) && !row.not.iter().any(|n| id.contains(n))
            })
            .collect()
    };
    let by_piece = |list: Vec<&'_ Armor>| -> Vec<Armor> {
        for t in row.tokens {
            let hit: Vec<Armor> =
                list.iter().filter(|r| r.id.to_lowercase().contains(t)).map(|r| (*r).clone()).collect();
            if !hit.is_empty() {
                return hit;
            }
        }
        vec![]
    };
    let mut token = chain[chain.len() - 1];
    let mut pool: Vec<Armor> = vec![];
    for tok in chain {
        let hit = by_piece(by_token(tok));
        if !hit.is_empty() {
            token = tok;
            pool = hit;
            break;
        }
    }
    pool.sort_by(|a, b| a.id.cmp(&b.id));
    if pool.is_empty() {
        let note = format!("no {} {} in these archives - the classic sprite stands", chain.join("/"), row.tokens[0]);
        return ArmorPick { records: vec![], row: Some(row), material: Some(token), note };
    }
    let Some(sides) = row.sides else {
        return ArmorPick {
            records: vec![pool[0].clone()],
            row: Some(row),
            material: Some(token),
            note: "resolved".into(),
        };
    };
    let mut records = vec![];
    let mut missing = vec![];
    for side in sides {
        match pool.iter().find(|r| r.id.to_lowercase().contains(side)) {
            Some(hit) => records.push(hit.clone()),
            None => missing.push(*side),
        }
    }
    if records.is_empty() {
        let note = format!("no sided {} ({}) - the classic sprite stands", row.tokens[0], sides.join("/"));
        return ArmorPick { records, row: Some(row), material: Some(token), note };
    }
    let note = if missing.is_empty() {
        "resolved".into()
    } else {
        format!("resolved, but the {} side is missing", missing.join(" and "))
    };
    ArmorPick { records, row: Some(row), material: Some(token), note }
}

/// The ARMO/CLOT INDX enum (loadarmo.hpp PartReferenceType): name, bones, and the skin slot it hides.
pub struct ArmoPart {
    pub name: &'static str,
    pub bones: &'static [&'static str],
    pub shadows: Option<&'static str>,
}
const fn ap(name: &'static str, bones: &'static [&'static str], shadows: Option<&'static str>) -> ArmoPart {
    ArmoPart { name, bones, shadows }
}
pub const ARMO_PART: [ArmoPart; 27] = [
    ap("head", &["head"], Some("head")),
    ap("hair", &["head"], Some("hair")),
    ap("neck", &["neck"], Some("neck")),
    ap("cuirass", &["chest"], Some("chest")),
    ap("groin", &["groin"], Some("groin")),
    ap("skirt", &["groin"], None),
    ap("right hand", &["right hand"], Some("hand:right")),
    ap("left hand", &["left hand"], Some("hand:left")),
    ap("right wrist", &["right wrist"], Some("wrist:right")),
    ap("left wrist", &["left wrist"], Some("wrist:left")),
    ap("shield", &["shield bone"], None),
    ap("right forearm", &["right forearm"], Some("forearm:right")),
    ap("left forearm", &["left forearm"], Some("forearm:left")),
    ap("right upper arm", &["right upper arm"], Some("upperarm:right")),
    ap("left upper arm", &["left upper arm"], Some("upperarm:left")),
    ap("right foot", &["right foot"], Some("foot:right")),
    ap("left foot", &["left foot"], Some("foot:left")),
    ap("right ankle", &["right ankle"], Some("ankle:right")),
    ap("left ankle", &["left ankle"], Some("ankle:left")),
    ap("right knee", &["right knee"], Some("knee:right")),
    ap("left knee", &["left knee"], Some("knee:left")),
    ap("right upper leg", &["right upper leg"], Some("upperleg:right")),
    ap("left upper leg", &["left upper leg"], Some("upperleg:left")),
    ap("right pauldron", &["right clavicle"], None),
    ap("left pauldron", &["left clavicle"], None),
    ap("weapon", &[], None),
    ap("tail", &["tail"], Some("tail")),
];
fn armo_index(name: &str) -> Option<usize> {
    ARMO_PART.iter().position(|r| r.name == name)
}
fn armo_row(part: i32) -> Option<&'static ArmoPart> {
    usize::try_from(part).ok().and_then(|i| ARMO_PART.get(i))
}
/// PRT_Shield's row in ARMO_PART.
const PRT_SHIELD: usize = 10;

/// One own model's part: its ARMO_PART slot, its mesh, the slots it covers beyond its own.
#[derive(Clone, Debug, PartialEq)]
pub struct OwnPart {
    pub part: &'static str,
    pub model: String,
    pub hides: &'static [&'static str],
}

/// The port's own worn model (src/characters/ownModels/ownArmorModels.js OWN_MW_ARMOR).
#[derive(Clone, Debug, PartialEq)]
pub struct OwnArmor {
    pub id: String,
    pub template_index: i32,
    pub material: i32,
    pub parts: Vec<OwnPart>,
    /// The open helm's parts, where the piece comes in two styles (the default is `parts`).
    pub open: Option<Vec<OwnPart>>,
    pub skin_from: Option<&'static [&'static str]>,
    pub fit_to: Option<&'static str>,
}

const BRIGANDINE_SKIN_FROM: &[&str] = &["chest", "groin", "upperleg", "knee"];
pub const RRI_JERKIN_TEMPLATE: i32 = 520;

fn op(part: &'static str, model: &str, hides: &'static [&'static str]) -> OwnPart {
    OwnPart { part, model: model.into(), hides }
}

/// A metal's plate set: steel's helm has a closed and an open style, ebony's one closed helm.
fn plate_set(metal: &str, material: i32, open_helm: bool) -> Vec<OwnArmor> {
    let m = |s: &str| format!("{metal}_plate_{s}.nif");
    let piece = |name: &str, t: i32, parts: Vec<OwnPart>| OwnArmor {
        id: format!("daggerfall_{metal}_{name}"),
        template_index: t,
        material,
        parts,
        open: None,
        skin_from: None,
        fit_to: None,
    };
    let helm_closed = vec![op("hair", &m(if open_helm { "helm_closed" } else { "helm" }), &["head"])];
    let mut helm = piece("helm", ae::HELM, helm_closed);
    if open_helm {
        helm.open = Some(vec![op("hair", &m("helm_open"), &[])]);
    }
    vec![
        piece("cuirass", ae::CUIRASS, vec![op("cuirass", &m("cuirass"), &[]), op("skirt", &m("skirt"), &[])]),
        piece(
            "gauntlets",
            ae::GAUNTLETS,
            vec![
                op("right hand", &m("gauntlet_right"), &["right wrist", "right forearm"]),
                op("left hand", &m("gauntlet_left"), &["left wrist", "left forearm"]),
            ],
        ),
        piece(
            "greaves",
            ae::GREAVES,
            vec![op("right upper leg", &m("greave_right"), &[]), op("left upper leg", &m("greave_left"), &[])],
        ),
        piece("left_pauldron", ae::LEFT_PAULDRON, vec![op("left pauldron", &m("pauldron_left"), &["left upper arm"])]),
        piece(
            "right_pauldron",
            ae::RIGHT_PAULDRON,
            vec![op("right pauldron", &m("pauldron_right"), &["right upper arm"])],
        ),
        helm,
        piece(
            "boots",
            ae::BOOTS,
            vec![
                op("right foot", &m("boot_right"), &["right ankle", "right knee"]),
                op("left foot", &m("boot_left"), &["left ankle", "left knee"]),
            ],
        ),
    ]
}

/// Every own worn model, in the JS table's order: the brigandines (Iron to Daedric), the steel plate, the ebony.
pub fn own_mw_armor() -> Vec<OwnArmor> {
    let mut out: Vec<OwnArmor> = ARMOR_MATERIAL
        .iter()
        .filter(|(_, v)| *v >= 0x0200)
        .map(|(metal, v)| OwnArmor {
            id: format!("daggerfall_brigandine_{}", metal.to_lowercase()),
            template_index: RRI_JERKIN_TEMPLATE,
            material: *v,
            parts: vec![op("cuirass", &format!("brigandine_{}.nif", metal.to_lowercase()), &[])],
            open: None,
            skin_from: Some(BRIGANDINE_SKIN_FROM),
            fit_to: Some("chest"),
        })
        .collect();
    out.extend(plate_set("steel", 0x0201, true));
    out.extend(plate_set("ebony", 0x0207, false));
    out
}

/// The own model a worn piece wears, or None for one that resolves through Morrowind's records.
pub fn own_armor_model_for(template: i32, material: i32) -> Option<OwnArmor> {
    own_mw_armor().into_iter().find(|a| a.template_index == template && a.material == material)
}
fn own_parts<'a>(own: &'a OwnArmor, helm_style: Option<&str>) -> &'a [OwnPart] {
    match (helm_style.unwrap_or("closed"), &own.open) {
        ("open", Some(open)) => open,
        _ => &own.parts,
    }
}
/// Every mesh an own model can wear, every style's, first seen first.
fn own_models_of(own: &OwnArmor) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for p in own.parts.iter().chain(own.parts.iter()).chain(own.open.iter().flatten()) {
        if !out.contains(&p.model) {
            out.push(p.model.clone());
        }
    }
    out
}

pub const CLOAK_NAMES: [&str; 2] = ["Casual Cloak", "Formal Cloak"];
/// Each dye's cloak painting (src/characters/ownModels/ownClothingModels.js CLOAK_DYE_PAINTING).
const CLOAK_DYE_PAINTING: [&str; 10] =
    ["blue", "grey", "red", "dark_brown", "purple", "light_brown", "white", "blue", "light_brown", "green"];

#[derive(Clone, Debug, PartialEq)]
pub struct OwnCloak {
    pub id: &'static str,
    pub model: String,
    pub painting: &'static str,
}
/// The cloak a worn garment wears, or None for a garment that is not a cloak.
pub fn own_cloak_for(name: Option<&str>, dye: Option<i64>) -> Option<OwnCloak> {
    if !CLOAK_NAMES.contains(&name?) {
        return None;
    }
    let i = dye.unwrap_or(0) as i32;
    let painting = usize::try_from(i).ok().and_then(|i| CLOAK_DYE_PAINTING.get(i)).unwrap_or(&CLOAK_DYE_PAINTING[0]);
    Some(OwnCloak { id: "daggerfall_cloak", model: format!("cloak_{painting}.nif"), painting })
}

/// A townsperson's outfit (ownClothingModels.js TOWNSFOLK_OUTFITS): the slots it hides, the skin it covers.
#[derive(Clone, Debug, PartialEq)]
pub struct Outfit {
    pub id: String,
    pub model: String,
    pub hides: Vec<String>,
    pub covers: Vec<&'static str>,
}
pub fn own_outfit_for(id: &str) -> Option<Outfit> {
    let pair = |parts: &[&str]| -> Vec<String> {
        parts.iter().flat_map(|p| [format!("right {p}"), format!("left {p}")]).collect()
    };
    type Row<'a> = (i32, &'a [&'a str], &'a [&'a str], &'a [&'a str]);
    let rows: [Row; 11] = [
        (381, &["groin"], &[], &[]),
        (382, &["groin"], &[], &[]),
        (383, &["groin"], &[], &[]),
        (384, &["groin"], &["ankle", "foot"], &[]),
        (385, &["cuirass", "groin"], &["upper arm", "forearm", "upper leg", "knee", "ankle", "foot"], &[]),
        (386, &["cuirass", "groin"], &["wrist", "upper leg", "knee", "ankle", "foot"], &[]),
        (387, &["groin"], &["wrist", "ankle", "foot"], &[]),
        (388, &["cuirass", "groin", "hair"], &["upper leg", "knee", "ankle", "foot"], &[]),
        (389, &["cuirass", "groin", "hair"], &["upper leg", "knee", "ankle", "foot"], &[]),
        (390, &["cuirass", "groin"], &["wrist", "upper leg", "knee", "ankle", "foot"], &[]),
        (398, &["groin", "hair"], &["upper leg", "foot"], &["chest"]),
    ];
    rows.iter().find(|r| format!("townsfolk_{}", r.0) == id).map(|(n, whole, sided, covers)| Outfit {
        id: format!("townsfolk_{n}"),
        model: format!("townsfolk_{n}.nif"),
        hides: whole.iter().map(|s| s.to_string()).chain(pair(sided)).collect(),
        covers: covers.to_vec(),
    })
}

/// One worn piece handed to the composer. `kind` is "armor" (template, material), "clothing" (template or name,
/// dye, a person's tier and pick), "record" (a CLOT record whole, with its reserve) or "outfit" (an outfit id).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct WornPiece {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(rename = "templateIndex", skip_serializing_if = "Option::is_none")]
    pub template_index: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub material: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dye: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tier: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pick: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record: Option<Clothing>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reserve: Option<String>,
}

/// A part mesh the worn body adds, on its bones.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WornAdd {
    pub slot: String,
    #[serde(rename = "partName", skip_serializing_if = "Option::is_none")]
    pub part_name: Option<String>,
    pub bones: Vec<String>,
    pub model: String,
    #[serde(rename = "recordId")]
    pub record_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub piece: Option<WornPiece>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hides: Option<Vec<String>>,
    #[serde(rename = "skinFrom", skip_serializing_if = "Option::is_none")]
    pub skin_from: Option<Vec<String>>,
    #[serde(rename = "fitTo", skip_serializing_if = "Option::is_none")]
    pub fit_to: Option<Option<String>>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WornComposition {
    pub adds: Vec<WornAdd>,
    pub shadows: Vec<String>,
    #[serde(rename = "fpShadows")]
    pub fp_shadows: Vec<String>,
    pub covers: Vec<String>,
    pub notes: Vec<String>,
}

/// A beast race's footwear and helmet switches: feet "worn", "shafts" or "hidden"; helm "worn", "open" or "hidden".
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BeastWear {
    pub feet: &'static str,
    pub helm: &'static str,
}
pub const BEAST_WEAR_WORN: BeastWear = BeastWear { feet: "worn", helm: "worn" };

/// What the composer reads.
pub struct ComposeArgs<'a> {
    pub pieces: Vec<WornPiece>,
    pub armors: &'a [Armor],
    pub clothes: &'a [Clothing],
    pub body_pool: &'a [BodyPart],
    pub female: bool,
    pub colour_of: Option<ColourOf<'a, Clothing>>,
    pub helm_style: Option<&'a str>,
    pub beast: bool,
    pub beast_wear: BeastWear,
}

fn is_beast_foot(name: &str) -> bool {
    name == "right foot" || name == "left foot"
}
fn beast_refused(id: &str) -> String {
    format!("{id} covers the head - a beast race wears no closed helm")
}
fn beast_bared(id: &str) -> String {
    format!("{id} - a beast race's feet stay bare")
}
fn beast_no_footwear(id: &str) -> String {
    format!("{id} - a beast race wears no footwear")
}
fn beast_refusal(refused: &str, id: &str) -> String {
    if refused == "helm" {
        beast_refused(id)
    } else {
        beast_no_footwear(id)
    }
}

/// What a beast's figure draws of one record: refused for a head or foot part, or the record without its feet.
fn beast_cut(parts: &[PartRef], wear: BeastWear) -> (Option<&'static str>, Option<Vec<PartRef>>, usize) {
    let name = |r: &PartRef| armo_row(r.part).map(|p| p.name);
    if wear.helm != "worn" && parts.iter().any(|r| name(r) == Some("head")) {
        return (Some("helm"), None, 0);
    }
    if wear.feet == "hidden" && parts.iter().any(|r| name(r).is_some_and(is_beast_foot)) {
        return (Some("feet"), None, 0);
    }
    if wear.feet != "shafts" {
        return (None, None, 0);
    }
    let kept: Vec<PartRef> = parts.iter().filter(|r| !name(r).is_some_and(is_beast_foot)).cloned().collect();
    let bared = parts.len() - kept.len();
    (None, (bared > 0).then_some(kept), bared)
}

struct Slot {
    prio: i32,
    add: Option<WornAdd>,
    shadow: bool,
    under: Option<WornAdd>,
}

fn claim(slots: &mut [Slot], part: Option<usize>, prio: i32, add: Option<WornAdd>, under: Option<WornAdd>) {
    let Some(slot) = part.and_then(|p| slots.get_mut(p)) else { return };
    if prio <= slot.prio {
        return;
    }
    slot.prio = prio;
    slot.add = add;
    slot.shadow = true;
    slot.under = under;
}

/// The reference's slotlist order (npcanimation.cpp:590-604) as a rank.
fn worn_order(p: &WornPiece) -> i32 {
    match p.kind.as_deref() {
        Some("outfit") => 0,
        Some("record") => match p.reserve.as_deref() {
            Some("robe") => 0,
            Some("skirt") => 1,
            _ => 11,
        },
        Some("clothing") => {
            let name = p.name.as_deref().or_else(|| p.template_index.and_then(clothing_name));
            match name.and_then(clothing_row) {
                Some(r) if r.reserve == Some("robe") => 0,
                Some(r) if r.reserve == Some("skirt") => 1,
                Some(r) if r.kind == ct::SHIRT => 10,
                _ => 11,
            }
        }
        _ => match p.template_index {
            Some(ae::HELM) => 2,
            Some(ae::CUIRASS) => 3,
            Some(ae::GREAVES) => 4,
            Some(ae::LEFT_PAULDRON) => 5,
            Some(ae::RIGHT_PAULDRON) => 6,
            Some(ae::BOOTS) => 7,
            Some(ae::GAUNTLETS) => 8,
            _ => 12,
        },
    }
}

fn body_map(pool: &[BodyPart]) -> HashMap<String, &BodyPart> {
    pool.iter().map(|b| (b.id.to_lowercase(), b)).collect()
}

fn bones_of(row: &ArmoPart) -> Vec<String> {
    row.bones.iter().map(|s| s.to_string()).collect()
}

/// One record's part references, claimed at one priority (never-traps: each miss is a note).
#[allow(clippy::too_many_arguments)]
fn compose_refs(
    rec_id: &str,
    parts: &[PartRef],
    prio: i32,
    female: bool,
    body_by_id: &HashMap<String, &BodyPart>,
    slots: &mut [Slot],
    notes: &mut Vec<String>,
    piece: &WornPiece,
) {
    for r in parts {
        let Some(row) = armo_row(r.part) else {
            notes.push(format!("{rec_id}: INDX {} is outside the enum", r.part));
            continue;
        };
        if row.name == "weapon" {
            continue;
        }
        let f = r.female.as_deref().filter(|s| !s.is_empty());
        let m = r.male.as_deref().filter(|s| !s.is_empty());
        let Some(id) = (if female { f } else { None }).or(m).or(f) else {
            notes.push(format!("{rec_id}: {} names no body part", row.name));
            continue;
        };
        let Some(body) = body_by_id.get(id) else {
            notes.push(format!("{rec_id}: {} wants \"{id}\" and no BODY record carries it", row.name));
            continue;
        };
        let add = WornAdd {
            slot: format!("{} ({rec_id})", row.name),
            part_name: Some(row.name.into()),
            bones: bones_of(row),
            model: body.model.clone(),
            record_id: Some(id.into()),
            piece: Some(piece.clone()),
            hides: None,
            skin_from: None,
            fit_to: None,
        };
        claim(slots, Some(r.part as usize), prio, Some(add), None);
    }
}

/// getShieldMesh (actoranimation.cpp:108-139): the shield body (no male fallback for women), a hard refusal when
/// the named body is missing or not armour (the slot reserves empty), else the record's own ground mesh.
fn shield_mesh_of(
    armo: &Armor,
    female: bool,
    body_by_id: &HashMap<String, &BodyPart>,
    notes: &mut Vec<String>,
) -> Option<(String, Option<String>, bool)> {
    for r in armo.parts.iter().filter(|r| r.part == PRT_SHIELD as i32) {
        let f = r.female.as_deref().filter(|s| !s.is_empty());
        let Some(id) = (if female && f.is_some() { f } else { r.male.as_deref().filter(|s| !s.is_empty()) }) else {
            continue;
        };
        let body = body_by_id.get(id);
        match body {
            Some(b) if b.body_kind == Some(2) => {
                if !b.model.is_empty() {
                    return Some((b.model.clone(), Some(id.into()), false));
                }
            }
            _ => {
                let why = if body.is_none() { "is in no BODY record" } else { "is not armor-kind" };
                notes.push(format!(
                    "{}: shield body \"{id}\" {why} - the slot reserves EMPTY (getShieldMesh's own refusal)",
                    armo.id
                ));
                return None;
            }
        }
    }
    Some((armo.model.clone(), None, true))
}

const FP_FALLBACK_PARTS: [&str; 4] = ARM_PARTS;

/// addPartGroup's ladder (npcanimation.cpp:873-921) over one record's references: a woman's CNAM, then the BNAM,
/// each with ".1st" in first person (falling back to the plain record only for an arm part).
fn part_group_picks<'a>(
    parts: &[PartRef],
    body_by_id: &HashMap<String, &'a BodyPart>,
    female: bool,
    first_person: bool,
) -> Vec<(PartRef, &'static ArmoPart, Option<&'a BodyPart>)> {
    let ext = if first_person { ".1st" } else { "" };
    let pick = |id: Option<&str>| -> Option<&'a BodyPart> {
        let id = id.filter(|s| !s.is_empty())?;
        if let Some(found) = body_by_id.get(&format!("{id}{ext}")) {
            return Some(found);
        }
        if !first_person {
            return None;
        }
        body_by_id.get(id).copied().filter(|p| FP_FALLBACK_PARTS.contains(&p.slot.as_str()))
    };
    let mut out = vec![];
    for r in parts {
        let Some(row) = armo_row(r.part).filter(|row| row.name != "weapon") else { continue };
        let f = r.female.as_deref().filter(|s| !s.is_empty());
        let body = (if female && f.is_some() { pick(f) } else { None }).or_else(|| pick(r.male.as_deref()));
        out.push((r.clone(), row, body.filter(|b| !b.model.is_empty())));
    }
    out
}

/// One record's parts in first person (the werewolf's robe): the first claimant of a slot keeps it; a reference
/// nothing answers reserves its slot.
pub fn first_person_part_group(rec: &Clothing, body_pool: &[BodyPart], female: bool) -> (Vec<WornAdd>, Vec<i32>) {
    let by_id = body_map(body_pool);
    let mut adds = vec![];
    let mut reserved = vec![];
    let mut held: Vec<i32> = vec![];
    for (r, row, body) in part_group_picks(&rec.parts, &by_id, female, true) {
        if held.contains(&r.part) {
            continue;
        }
        held.push(r.part);
        let Some(body) = body else {
            reserved.push(r.part);
            continue;
        };
        adds.push(WornAdd {
            slot: format!("{} ({})", row.name, rec.id),
            part_name: Some(row.name.into()),
            bones: bones_of(row),
            model: body.model.clone(),
            record_id: Some(body.id.to_lowercase()),
            piece: None,
            hides: None,
            skin_from: None,
            fit_to: None,
        });
    }
    (adds, reserved)
}

/// The bones the first person draws worn parts on: the arms and the shield.
const FP_WORN_BONES: [&str; 9] = [
    "left hand",
    "right hand",
    "left wrist",
    "right wrist",
    "left forearm",
    "right forearm",
    "left upper arm",
    "right upper arm",
    "shield bone",
];
pub fn fp_worn_adds(adds: &[WornAdd]) -> Vec<WornAdd> {
    adds.iter().filter(|a| a.bones.iter().any(|b| FP_WORN_BONES.contains(&b.as_str()))).cloned().collect()
}

/// Compose the worn pieces onto the body's part rows: what to add, which skin slots (or single sides) to shadow in
/// third and first person, what an outfit covers without hiding, and a note for everything that keeps its sprite.
pub fn compose_worn_armor(a: &ComposeArgs) -> WornComposition {
    let mut notes: Vec<String> = vec![];
    let wear = a.beast.then_some(a.beast_wear);
    let body_by_id = body_map(a.body_pool);
    let mut slots: Vec<Slot> =
        (0..ARMO_PART.len()).map(|_| Slot { prio: 1, add: None, shadow: false, under: None }).collect();
    let mut ordered = a.pieces.clone();
    ordered.sort_by_key(worn_order);
    let mut hair_hidden = 0;
    let mut cloak_add: Option<WornAdd> = None;
    let mut cloak_name: Option<String> = None;
    let mut outfit_add: Option<WornAdd> = None;
    let mut covers: Vec<String> = vec![];
    for piece in &ordered {
        match piece.kind.as_deref() {
            Some("outfit") => {
                let id = piece.id.clone().unwrap_or_default();
                let Some(o) = own_outfit_for(&id) else {
                    notes.push(format!("outfit {id}: no outfit the port carries"));
                    continue;
                };
                if let Some(first) = &outfit_add {
                    let first = first.record_id.clone().unwrap_or_default();
                    notes.push(format!("outfit {}: a second outfit - the first ({first}) is the one drawn", o.id));
                    continue;
                }
                let prio = 1 << 1;
                let add = WornAdd {
                    slot: format!("outfit ({})", o.id),
                    part_name: Some("outfit".into()),
                    bones: vec![],
                    model: o.model.clone(),
                    record_id: Some(o.id.clone()),
                    piece: Some(piece.clone()),
                    hides: Some(o.hides.clone()),
                    skin_from: None,
                    fit_to: None,
                };
                for h in &o.hides {
                    claim(&mut slots, armo_index(h), prio, None, Some(add.clone()));
                }
                for c in &o.covers {
                    if !covers.iter().any(|x| x == c) {
                        covers.push(c.to_string());
                    }
                }
                outfit_add = Some(add);
            }
            Some("record") => {
                let Some(rec) = &piece.record else { continue };
                let base = match piece.reserve.as_deref() {
                    Some("robe") => 11,
                    Some("skirt") => 3,
                    _ => 0,
                };
                let prio = (base + 1) << 1;
                for (r, row, body) in part_group_picks(&rec.parts, &body_by_id, a.female, false) {
                    let Some(body) = body else {
                        let f = r.female.as_deref().filter(|s| !s.is_empty());
                        let m = r.male.as_deref().filter(|s| !s.is_empty());
                        let want = (if a.female { f } else { None }).or(m).or(f).unwrap_or("(none)");
                        notes.push(format!(
                            "{}: {} wants \"{want}\" and no BODY record answers it - the slot is held empty (reserveIndividualPart)",
                            rec.id, row.name
                        ));
                        claim(&mut slots, Some(r.part as usize), prio, None, None);
                        continue;
                    };
                    let add = WornAdd {
                        slot: format!("{} ({})", row.name, rec.id),
                        part_name: Some(row.name.into()),
                        bones: bones_of(row),
                        model: body.model.clone(),
                        record_id: Some(body.id.to_lowercase()),
                        piece: Some(piece.clone()),
                        hides: None,
                        skin_from: None,
                        fit_to: None,
                    };
                    claim(&mut slots, Some(r.part as usize), prio, Some(add), None);
                }
                for &p in reserves(piece.reserve.as_deref()) {
                    claim(&mut slots, Some(p), prio, None, None);
                }
            }
            Some("clothing") => {
                let name = piece.name.clone().or_else(|| piece.template_index.and_then(clothing_name).map(Into::into));
                if let Some(cloak) = own_cloak_for(name.as_deref(), piece.dye) {
                    if cloak_add.is_some() {
                        notes.push(format!(
                            "{}: a second cloak - the first ({}) is the one drawn",
                            name.as_deref().unwrap_or("undefined"),
                            cloak_name.as_deref().unwrap_or("undefined")
                        ));
                        continue;
                    }
                    cloak_add = Some(WornAdd {
                        slot: format!("cloak ({})", cloak.id),
                        part_name: Some("cloak".into()),
                        bones: vec![],
                        model: cloak.model,
                        record_id: Some(cloak.id.into()),
                        piece: Some(piece.clone()),
                        hides: None,
                        skin_from: None,
                        fit_to: None,
                    });
                    cloak_name = name.clone();
                    continue;
                }
                let n = name.clone().unwrap_or_else(|| "undefined".into());
                let res = mw_clothing_record(a.clothes, &n, piece.dye, a.colour_of, piece.tier, piece.pick);
                let Some(record) = res.record else {
                    let label = name
                        .clone()
                        .unwrap_or_else(|| piece.template_index.map_or("undefined".into(), |t| t.to_string()));
                    notes.push(format!("{label}: {}", res.note));
                    continue;
                };
                let (refused, cut, bared) = wear.map_or((None, None, 0), |w| beast_cut(&record.parts, w));
                if let Some(r) = refused {
                    notes.push(format!("{n}: {}", beast_refusal(r, &record.id)));
                    continue;
                }
                if bared > 0 {
                    notes.push(format!("{n}: {}", beast_bared(&record.id)));
                }
                let row = res.row.unwrap();
                let base = match row.reserve {
                    Some("robe") => 11,
                    Some("skirt") => 3,
                    _ => 0,
                };
                let prio = (base + 1) << 1;
                let parts = cut.as_deref().unwrap_or(&record.parts);
                compose_refs(&record.id, parts, prio, a.female, &body_by_id, &mut slots, &mut notes, piece);
                for &p in reserves(row.reserve) {
                    claim(&mut slots, Some(p), prio, None, None);
                }
            }
            _ => {
                let prio = (1 << 1) + 1;
                let t = piece.template_index.unwrap_or(i32::MIN);
                let tl = piece.template_index.map_or("undefined".into(), |t| t.to_string());
                if wear.is_some_and(|w| w.helm == "hidden") && is_helm_row(t) {
                    notes.push(format!("armor {tl}: a beast race wears no helmet"));
                    continue;
                }
                if let Some(own) = own_armor_model_for(t, piece.material.unwrap_or(i32::MIN)) {
                    let own_parts = own_parts(&own, a.helm_style);
                    let own_head = wear.is_some_and(|w| w.helm != "worn")
                        && own_parts.iter().any(|p| p.part == "head" || p.hides.contains(&"head"));
                    let own_feet =
                        wear.is_some_and(|w| w.feet == "hidden") && own_parts.iter().any(|p| is_beast_foot(p.part));
                    if own_head || own_feet {
                        notes.push(format!(
                            "armor {tl}: {}",
                            beast_refusal(if own_head { "helm" } else { "feet" }, &own.id)
                        ));
                        continue;
                    }
                    for p in own_parts {
                        if wear.is_some_and(|w| w.feet == "shafts") && is_beast_foot(p.part) {
                            notes.push(format!("armor {tl}: {}", beast_bared(&own.id)));
                            continue;
                        }
                        let at = armo_index(p.part);
                        let row = &ARMO_PART[at.unwrap()];
                        let add = WornAdd {
                            slot: format!("{} ({})", row.name, own.id),
                            part_name: Some(row.name.into()),
                            bones: bones_of(row),
                            model: p.model.clone(),
                            record_id: Some(own.id.clone()),
                            piece: Some(piece.clone()),
                            hides: None,
                            skin_from: own.skin_from.map(|s| s.iter().map(|x| x.to_string()).collect()),
                            fit_to: own.skin_from.map(|_| own.fit_to.map(Into::into)),
                        };
                        claim(&mut slots, at, prio, Some(add.clone()), None);
                        for h in p.hides {
                            claim(&mut slots, armo_index(h), prio, None, Some(add.clone()));
                        }
                    }
                    continue;
                }
                let res = mw_armor_records(a.armors, t, piece.material);
                if res.records.is_empty() {
                    notes.push(format!("armor {tl}: {}", res.note));
                    continue;
                }
                if let Some(w) = wear {
                    let refused =
                        res.records.iter().find_map(|r| beast_cut(&r.parts, w).0.map(|why| (r.id.clone(), why)));
                    if let Some((id, why)) = refused {
                        notes.push(format!("armor {tl}: {}", beast_refusal(why, &id)));
                        continue;
                    }
                }
                if is_helm_row(t) {
                    hair_hidden = hair_hidden.max(prio);
                }
                let is_shield = (ae::BUCKLER..=ae::TOWER_SHIELD).contains(&t);
                for armo in &res.records {
                    if is_shield {
                        let Some((model, record_id, ground)) = shield_mesh_of(armo, a.female, &body_by_id, &mut notes)
                        else {
                            claim(&mut slots, Some(PRT_SHIELD), prio, None, None);
                            continue;
                        };
                        let suffix = if ground { " - ground mesh, the reference's own fallback" } else { "" };
                        let add = WornAdd {
                            slot: format!("shield ({}){suffix}", armo.id),
                            part_name: None,
                            bones: bones_of(&ARMO_PART[PRT_SHIELD]),
                            model,
                            record_id,
                            piece: Some(piece.clone()),
                            hides: None,
                            skin_from: None,
                            fit_to: None,
                        };
                        claim(&mut slots, Some(PRT_SHIELD), prio, Some(add), None);
                        continue;
                    }
                    if armo.parts.is_empty() {
                        notes.push(format!("{}: no worn part references - the ground mesh is not a body", armo.id));
                        continue;
                    }
                    let (_, cut, bared) = wear.map_or((None, None, 0), |w| beast_cut(&armo.parts, w));
                    if bared > 0 {
                        notes.push(format!("armor {tl}: {}", beast_bared(&armo.id)));
                    }
                    let parts = cut.as_deref().unwrap_or(&armo.parts);
                    compose_refs(&armo.id, parts, prio, a.female, &body_by_id, &mut slots, &mut notes, piece);
                }
            }
        }
    }
    if hair_hidden != 0 {
        claim(&mut slots, Some(1), hair_hidden, None, None);
    }
    let mut adds = vec![];
    let mut shadows: Vec<String> = vec![];
    let mut fp_shadows: Vec<String> = vec![];
    let push_unique = |v: &mut Vec<String>, k: &str| {
        if !v.iter().any(|x| x == k) {
            v.push(k.into());
        }
    };
    for (i, s) in slots.iter().enumerate() {
        if !s.shadow {
            continue;
        }
        if let Some(add) = &s.add {
            adds.push(add.clone());
        }
        if let Some(key) = ARMO_PART[i].shadows {
            push_unique(&mut shadows, key);
            let hidden_from_fp = s.under.as_ref().is_some_and(|u| fp_worn_adds(std::slice::from_ref(u)).is_empty());
            if !hidden_from_fp {
                push_unique(&mut fp_shadows, key);
            }
        }
    }
    adds.extend(outfit_add);
    adds.extend(cloak_add);
    WornComposition { adds, shadows, fp_shadows, covers, notes }
}

/// The plainest shirt a woman's bare chest wears while Show Nudity is off.
pub fn modesty_shirt() -> WornPiece {
    WornPiece { kind: Some("clothing".into()), name: Some("Short Shirt".into()), ..Default::default() }
}

/// compose_worn_armor, then once more with the modesty shirt when a woman's chest would show.
pub fn compose_worn_modest(a: &ComposeArgs, show: bool) -> WornComposition {
    let worn = compose_worn_armor(a);
    let covered = worn.shadows.iter().any(|s| s == "chest") || worn.covers.iter().any(|s| s == "chest");
    if show || !a.female || covered {
        return worn;
    }
    let mut pieces = a.pieces.clone();
    pieces.push(modesty_shirt());
    compose_worn_armor(&ComposeArgs { pieces, ..*a })
}

/// Apply the shadows to the skin rows: "chest" drops the slot, "hand:right" trims that side's bones.
pub fn shadow_skin_rows(rows: &[(String, Vec<String>)], shadows: &[String]) -> Vec<(String, Vec<String>)> {
    let mut whole: Vec<&str> = vec![];
    let mut sided: HashMap<&str, Vec<&str>> = HashMap::new();
    for s in shadows {
        let mut it = s.split(':');
        let slot = it.next().unwrap_or("");
        match it.next() {
            Some(side) if !side.is_empty() => sided.entry(slot).or_default().push(side),
            _ => whole.push(slot),
        }
    }
    let mut out = vec![];
    for (slot, bones) in rows {
        if whole.contains(&slot.as_str()) {
            continue;
        }
        let Some(sides) = sided.get(slot.as_str()) else {
            out.push((slot.clone(), bones.clone()));
            continue;
        };
        let kept: Vec<String> =
            bones.iter().filter(|b| !sides.iter().any(|sd| b.starts_with(&format!("{sd} ")))).cloned().collect();
        if !kept.is_empty() {
            out.push((slot.clone(), kept));
        }
    }
    out
}

/// A Daggerfall item in an equip slot, its look already applied (the caller's drawnPiece).
#[derive(Clone, Debug, Default)]
pub struct DfItem {
    pub template_index: Option<i32>,
    pub material: Option<i32>,
    pub dye: Option<i64>,
}

/// DF's worn armour: the seven armour slots, and the hands for shields only. `slot` reads an equip slot by name.
pub fn df_worn_armor(slot: &dyn Fn(&str) -> Option<DfItem>) -> Vec<WornPiece> {
    let mut worn = vec![];
    let take = |it: Option<DfItem>, worn: &mut Vec<WornPiece>| {
        if let Some(t) = it.as_ref().and_then(|i| i.template_index).filter(|t| armor_row_of(*t).is_some()) {
            worn.push(WornPiece {
                kind: None,
                template_index: Some(t),
                material: Some(it.and_then(|i| i.material).unwrap_or(0)),
                ..Default::default()
            });
        }
    };
    for k in ["Head", "RightArm", "LeftArm", "ChestArmor", "Gloves", "LegsArmor", "Feet"] {
        take(slot(k), &mut worn);
    }
    for k in ["RightHand", "LeftHand"] {
        let it = slot(k);
        if it.as_ref().and_then(|i| i.template_index).is_some_and(|t| (ae::BUCKLER..=ae::TOWER_SHIELD).contains(&t)) {
            take(it, &mut worn);
        }
    }
    worn
}

/// DF's whole worn readout: the armour (kind "armor") then the garments of the clothing and cloak slots.
pub fn df_worn_equipment(slot: &dyn Fn(&str) -> Option<DfItem>) -> Vec<WornPiece> {
    let mut worn: Vec<WornPiece> =
        df_worn_armor(slot).into_iter().map(|p| WornPiece { kind: Some("armor".into()), ..p }).collect();
    for k in ["ChestClothes", "LegsClothes", "Feet", "Cloak1", "Cloak2"] {
        let Some(it) = slot(k) else { continue };
        let Some(t) = it.template_index else { continue };
        let Some(name) = clothing_name(t) else { continue };
        worn.push(WornPiece {
            kind: Some("clothing".into()),
            template_index: Some(t),
            name: Some(name.into()),
            dye: Some(it.dye.unwrap_or(0)),
            ..Default::default()
        });
    }
    worn
}

/// The inspector's report row: an item, the records it found, why, and the two colours side by side.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ReportRow {
    pub family: &'static str,
    pub item: String,
    pub found: Vec<String>,
    pub note: String,
    #[serde(rename = "dfColour")]
    pub df_colour: Option<String>,
    #[serde(rename = "mwColour")]
    pub mw_colour: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reserve: Option<Option<&'static str>>,
}

fn hex(c: Option<[f64; 3]>) -> Option<String> {
    let c = c?;
    Some(
        "#".to_string()
            + &c.iter()
                .map(|v| {
                    let r = (v + 0.5).floor() as i64;
                    let s = if r < 0 { format!("-{:x}", -r) } else { format!("{r:x}") };
                    format!("{s:0>2}")
                })
                .collect::<String>(),
    )
}
fn rgb(c: [u8; 3]) -> Option<[f64; 3]> {
    Some(c.map(|v| v as f64))
}

/// The report's weapon pick: the records, a Morrowind weapon type and a material name.
pub type PickWeapon<'a> = &'a dyn Fn(&[Weapon], i32, &str) -> Option<Weapon>;

/// What the report reads beside the armour: the weapon records and the pick, the clothes, a colour sampler.
pub struct ReportArgs<'a> {
    pub weapons: Option<&'a [Weapon]>,
    pub pick_weapon: Option<PickWeapon<'a>>,
    pub clothes: Option<&'a [Clothing]>,
    pub armor_colour: Option<ColourOf<'a, Armor>>,
    pub weapon_colour: Option<ColourOf<'a, Weapon>>,
    pub clothing_colour: Option<ColourOf<'a, Clothing>>,
}

/// Every armour row and material against the archives attached, and the weapons and garments when given.
pub fn mw_item_report(armors: &[Armor], o: &ReportArgs) -> Vec<ReportRow> {
    let mut rows = vec![];
    for (a_name, tmpl) in ARMOR_ENUM {
        for (m_name, _) in DF_TO_MW_ARMOR_MATERIAL {
            if m_name == "Chain2" {
                continue;
            }
            let item = format!("{m_name} {}", a_name.replace('_', " "));
            let df_colour = hex(DF_MATERIAL_RGB.iter().find(|e| e.0 == m_name).and_then(|e| rgb(e.1)));
            if let Some(own) = own_armor_model_for(tmpl, armor_material(m_name).unwrap()) {
                rows.push(ReportRow {
                    family: "armor",
                    item,
                    found: own_models_of(&own),
                    note: "the port's own model (characters/ownModels/ownArmorModels.js) - no record of the archives is asked".into(),
                    df_colour,
                    mw_colour: None,
                    reserve: None,
                });
                continue;
            }
            let res = mw_armor_records(armors, tmpl, armor_material(m_name));
            let mw_colour = o.armor_colour.zip(res.records.first()).and_then(|(c, r)| hex(c(r)));
            rows.push(ReportRow {
                family: "armor",
                item,
                found: res.records.iter().map(|r| r.id.clone()).collect(),
                note: res.note,
                df_colour,
                mw_colour,
                reserve: None,
            });
        }
    }
    if let (Some(weapons), Some(pick)) = (o.weapons, o.pick_weapon) {
        for (w_name, w_type) in DF_TO_MW_WEAPON {
            for (m_name, m_rgb) in DF_MATERIAL_RGB {
                if matches!(m_name, "Leather" | "Chain" | "Chain2") {
                    continue;
                }
                let rec = pick(weapons, w_type, m_name);
                let chain = df_to_mw_material(m_name).unwrap_or(&[]);
                let note = match &rec {
                    Some(r) if chain.iter().any(|t| r.id.contains(t)) => "resolved".to_string(),
                    Some(_) => format!("resolved to the type's first - no {} of this type", chain.join("/")),
                    None => "no record of this type - the classic sprite stands".into(),
                };
                rows.push(ReportRow {
                    family: "weapon",
                    item: format!("{m_name} {}", w_name.replace('_', " ")),
                    found: rec.iter().map(|r| r.id.clone()).collect(),
                    note,
                    df_colour: hex(rgb(m_rgb)),
                    mw_colour: o.weapon_colour.zip(rec.as_ref()).and_then(|(c, r)| hex(c(r))),
                    reserve: None,
                });
            }
        }
    }
    if let Some(clothes) = o.clothes {
        for (name, row) in DF_CLOTHING_ROWS {
            for (dye, dye_name) in DYE_NAMES.iter().enumerate() {
                let item = format!("{dye_name} {name}");
                let df_colour = hex(rgb(DF_CLOTHING_DYE_RGB[dye]));
                if let Some(cloak) = own_cloak_for(Some(name), Some(dye as i64)) {
                    rows.push(ReportRow {
                        family: "clothing",
                        item,
                        found: vec![cloak.model],
                        note: format!(
                            "the port's own cloak (characters/ownModels/ownClothingModels.js), the {} painting - no record of the archives is asked",
                            cloak.painting.replacen('_', " ", 1)
                        ),
                        df_colour,
                        mw_colour: None,
                        reserve: Some(None),
                    });
                    continue;
                }
                let res = mw_clothing_record(clothes, name, Some(dye as i64), o.clothing_colour, None, None);
                rows.push(ReportRow {
                    family: "clothing",
                    item,
                    found: res.record.iter().map(|r| r.id.clone()).collect(),
                    note: res.note,
                    df_colour,
                    mw_colour: o.clothing_colour.zip(res.record.as_ref()).and_then(|(c, r)| hex(c(r))),
                    reserve: Some(row.reserve),
                });
            }
        }
    }
    rows
}

/// Daggerfall's weapon templates (src/characters/weapons.js WEAPONS), in the table's order.
pub const WEAPONS: [(&str, i32); 19] = [
    ("Dagger", 113),
    ("Tanto", 114),
    ("Staff", 115),
    ("Shortsword", 116),
    ("Wakazashi", 117),
    ("Broadsword", 118),
    ("Saber", 119),
    ("Longsword", 120),
    ("Katana", 121),
    ("Claymore", 122),
    ("Dai_Katana", 123),
    ("Mace", 124),
    ("Flail", 125),
    ("Warhammer", 126),
    ("Battle_Axe", 127),
    ("War_Axe", 128),
    ("Short_Bow", 129),
    ("Long_Bow", 130),
    ("Arrow", 131),
];
/// Daggerfall's weapon materials (src/characters/weapons.js WEAPON_MATERIALS), in the table's order.
pub const WEAPON_MATERIALS: [(&str, i32); 11] = [
    ("None", -1),
    ("Iron", 0),
    ("Steel", 1),
    ("Silver", 2),
    ("Elven", 3),
    ("Dwarven", 4),
    ("Mithril", 5),
    ("Adamantium", 6),
    ("Ebony", 7),
    ("Orcish", 8),
    ("Daedric", 9),
];
/// The port's own weapons that carry their own mesh (src/characters/ownModels/ownWeaponModels.js OWN_MW_MODELS).
pub const OWN_MW_MODELS: [(i32, &str, &str); 2] =
    [(560, "Dwarven Thunderlock", "thunderlock.nif"), (562, "Dwarven Pistolet", "pistolet.nif")];
/// The cloak's paintings, one mesh each (ownClothingModels.js CLOAK_PAINTINGS).
pub const CLOAK_PAINTINGS: [&str; 8] = ["blue", "grey", "red", "dark_brown", "purple", "light_brown", "white", "green"];
/// The weapon rows kept as sprites rather than mapped, each with its reason.
pub const DECLARED_SPRITE_WEAPONS: [(&str, &str); 1] =
    [("Arrow", "ammunition - drawn by the bow\u{2019}s own attachArrow, never in the hand")];

/// One combination of the coverage census: mapped, a sprite (with its reason), the port's own model, or UNMAPPED.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CoverageRow {
    pub kind: &'static str,
    pub item: String,
    pub material: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub via: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub own: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub index: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

fn cov(kind: &'static str, item: String, material: &str, via: Option<&'static str>) -> CoverageRow {
    CoverageRow { kind, item, material: material.into(), via, reason: None, own: None, index: None, model: None }
}

/// Every weapon template x material, armour template x material, mod template x material and wearable garment
/// answers mapped, sprite or own; anything else is UNMAPPED, so a census pin fails on it.
pub fn item_map_coverage() -> Vec<CoverageRow> {
    let mut out = vec![];
    for (index, name, model) in OWN_MW_MODELS {
        out.push(CoverageRow {
            index: Some(index),
            model: Some(model.into()),
            ..cov("own", name.into(), "n/a", Some("ownWeaponModels"))
        });
    }
    let materials = || WEAPON_MATERIALS.iter().filter(|(_, m)| *m != -1);
    for (w_name, _) in WEAPONS {
        for (m_name, _) in materials() {
            if let Some((_, reason)) = DECLARED_SPRITE_WEAPONS.iter().find(|(n, _)| *n == w_name) {
                out.push(CoverageRow { reason: Some(reason), ..cov("sprite", w_name.into(), m_name, None) });
            } else if df_to_mw_weapon_has(w_name) {
                out.push(cov("mapped", w_name.into(), m_name, Some("weapon")));
            } else {
                out.push(cov("UNMAPPED", w_name.into(), m_name, None));
            }
        }
    }
    let own_row = |item: String, m_name: &str, via: &'static str, tmpl: i32, own: &OwnArmor| CoverageRow {
        own: Some("ownArmorModels"),
        index: Some(tmpl),
        model: Some(own_models_of(own).join(" + ")),
        ..cov("own", item, m_name, Some(via))
    };
    for (a_name, tmpl) in ARMOR_ENUM {
        for (m_name, m) in ARMOR_MATERIAL.iter().filter(|(_, m)| *m != -1) {
            if let Some(own) = own_armor_model_for(tmpl, *m) {
                out.push(own_row(a_name.into(), m_name, "armor", tmpl, &own));
                continue;
            }
            let has_row = armor_row_of(tmpl).is_some();
            let has_mat = armor_chain(m_name).is_some();
            if has_row && has_mat {
                out.push(cov("mapped", a_name.into(), m_name, Some("armor")));
            } else {
                out.push(cov("UNMAPPED", a_name.into(), m_name, None));
            }
        }
    }
    for index in crate::fp_tables::MOD_WEAPON_TEMPLATES {
        for (m_name, _) in materials() {
            let kind = if crate::fp_tables::mod_weapon_to_mw(index).is_some() { "mapped" } else { "UNMAPPED" };
            out.push(cov(kind, format!("template {index}"), m_name, Some("mod weapon")));
        }
    }
    for index in MOD_ARMOR_TEMPLATES {
        for (m_name, m) in ARMOR_MATERIAL.iter().filter(|(_, m)| *m != -1) {
            if let Some(own) = own_armor_model_for(index, *m) {
                out.push(own_row(format!("template {index}"), m_name, "mod armor", index, &own));
                continue;
            }
            let ok = armor_row_of(index).is_some() && armor_chain(m_name).is_some();
            out.push(cov(
                if ok { "mapped" } else { "UNMAPPED" },
                format!("template {index}"),
                m_name,
                Some("mod armor"),
            ));
        }
    }
    for (idx, name) in CLOTHING_NAME {
        let item = format!("{name} ({idx})");
        if CLOAK_NAMES.contains(&name) {
            let model = CLOAK_PAINTINGS.iter().map(|p| format!("cloak_{p}.nif")).collect::<Vec<_>>().join(" + ");
            out.push(CoverageRow {
                own: Some("ownClothingModels"),
                index: Some(idx),
                model: Some(model),
                ..cov("own", item, "any dye", Some("clothing"))
            });
        } else if clothing_row(name).is_some() {
            out.push(cov("mapped", item, "any dye", Some("clothing")));
        } else {
            out.push(cov("UNMAPPED", item, "any dye", None));
        }
    }
    out
}

fn df_to_mw_weapon_has(name: &str) -> bool {
    DF_TO_MW_WEAPON.iter().any(|(n, _)| *n == name)
}

/// A mod's armour templates (MOD_ARMOR_ROWS' keys), each against the classic row of its shape.
pub const MOD_ARMOR_TEMPLATES: [i32; 12] = [515, 516, 517, 518, 519, 520, 521, 522, 523, 524, 525, 526];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mod_rows_follow_their_classic_shape() {
        assert_eq!(armor_row_of(515), armor_row_of(ae::CUIRASS));
        assert!(armor_row_of(101).is_none());
        assert_eq!(own_mw_armor().len(), 10 + 7 + 7);
    }
}
