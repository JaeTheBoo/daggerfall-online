//! Roleplay & Realism's quest line (`src/systems/roleplayRealism/rrQuestLine.js`): its tables and factions, the fort's
//! proximity lines, the master armorer's shop and its custom armor shelf. Minting the shelf's items is the item crate's:
//! the shelf answers each item's fields.
//!
//! CLIENT-DECIDES: the custom armor shelf is stocked on the page (`rrCustomArmorStock`, src/systems/roleplayRealism/rrQuestLine.js:223) and sold
//! through the page's trade window; the server would hold the shelf by the player's level.

use serde_json::Value;

/// `RR_TEXT`.
pub const RR_TEXT: &[(&str, &str)] = &[
    ("fortVerynear1", "You see many heavy bootprints in the mud and even spot a discarded shield."),
    ("fortVerynear2", "These are definite tracks from of a band of warriors somewhere nearby."),
    ("fortNear", "You spot signs of recent activity in the area that seem to lead to the {0}."),
    ("customArmor", "Custom Armor"),
    ("dharjenCustomArmor", "Dharjen Custom Armor"),
    ("notEnoughMaterials", "Sorry I have not yet sourced enough rare materials to make you armor."),
    ("lordVerathonName", "Lord Verathon"),
    ("captainUlthegaName", "Captain Ulthega"),
    ("orthusDharjenName", "Orthus Dharjen"),
];

/// A line of `RR_TEXT`.
pub fn rr_text(key: &str) -> &'static str {
    RR_TEXT.iter().find(|(k, _)| *k == key).map_or("", |(_, v)| *v)
}

/// `RR_PLACES_TABLE`.
pub const RR_PLACES_TABLE: [&str; 3] = [
    "Aldleigh,              0x3181, 1, -1",
    "Northrock_Fort_Ext,    0x73A0, 1, -1",
    "Northrock_Fort,        0x73A1, 1, -1",
];
/// `RR_FACTIONS_TABLE`.
pub const RR_FACTIONS_TABLE: [&str; 3] =
    ["Lord_Verathon,         0, -1, 1020", "Captain_Ulthega,       0, -1, 1021", "Orthus_Dharjen,        0, -1, 1022"];
/// `RR_QUEST_LIST`.
pub const RR_QUEST_LIST: &str = "RoleplayRealism";

/// One of `RR_CUSTOM_FACTIONS`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CustomFaction {
    /// The JS record's `id`.
    pub id: i64,
    /// The JS record's `parent`.
    pub parent: i64,
    /// The JS record's `kind`.
    pub kind: i64,
    /// The JS record's `name`.
    pub name: &'static str,
    /// The JS record's `summon`.
    pub summon: i64,
    /// The JS record's `region`.
    pub region: i64,
    /// The JS record's `power`.
    pub power: i64,
    /// The JS record's `face`.
    pub face: i64,
    /// The JS record's `race`.
    pub race: i64,
    /// The JS record's `flat1`.
    pub flat1: i64,
    /// The JS record's `sgroup`.
    pub sgroup: i64,
    /// The JS record's `ggroup`.
    pub ggroup: i64,
    /// The JS record's `children`.
    pub children: Option<&'static [i64]>,
}

/// `RR_CUSTOM_FACTIONS`.
pub const RR_CUSTOM_FACTIONS: [CustomFaction; 3] = [
    CustomFaction {
        id: 1020,
        parent: 0,
        kind: 4,
        name: "Lord Verathon",
        summon: -1,
        region: 16,
        power: 10,
        face: 12,
        race: 2,
        flat1: (183 << 7) + 20,
        sgroup: 3,
        ggroup: 0,
        children: Some(&[1021]),
    },
    CustomFaction {
        id: 1021,
        parent: 1020,
        kind: 4,
        name: "Captain Ulthega",
        summon: -1,
        region: 16,
        power: 2,
        face: 57,
        race: 2,
        flat1: (180 << 7) + 2,
        sgroup: 4,
        ggroup: 0,
        children: None,
    },
    CustomFaction {
        id: 1022,
        parent: 0,
        kind: 4,
        name: "Orthus Dharjen",
        summon: -1,
        region: 17,
        power: 2,
        face: 380,
        race: 2,
        flat1: (334 << 7) + 14,
        sgroup: 1,
        ggroup: 0,
        children: None,
    },
];

/// `RR_FORT_PIXEL`.
// BAY-OWN: Northrock Fort's map pixel, a fixed place of the Bay's own map.
pub const RR_FORT_PIXEL: (f64, f64) = (938.0, 51.0);

const FORT_NEAR: &[((f64, f64), &str)] = &[
    ((938.0, 50.0), "south"),
    ((939.0, 50.0), "southwest"),
    ((939.0, 51.0), "west"),
    ((939.0, 52.0), "northwest"),
    ((938.0, 52.0), "north"),
    ((937.0, 52.0), "northeast"),
    ((937.0, 51.0), "east"),
    ((937.0, 50.0), "southeast"),
];

/// `rrFortProximityLines(mapPixelX, mapPixelY)`: two lines on the fort's pixel, the way to it on a neighbour.
pub fn rr_fort_proximity_lines(x: f64, y: f64) -> Vec<String> {
    if !((937.0..=939.0).contains(&x) && (50.0..=52.0).contains(&y)) {
        return Vec::new();
    }
    if (x, y) == RR_FORT_PIXEL {
        return vec![rr_text("fortVerynear1").into(), rr_text("fortVerynear2").into()];
    }
    // the talk's DIRECTION_HINTS say each way as its own name
    FORT_NEAR
        .iter()
        .find(|(p, _)| *p == (x, y))
        .map_or_else(Vec::new, |(_, d)| vec![rr_text("fortNear").replace("{0}", d)])
}

/// `rrMasterArmBuildingKey(regionIndex)`.
pub fn rr_master_arm_building_key(region: f64) -> i64 {
    match region {
        r if r == 52.0 => 131_342,
        r if r == 18.0 => 197_134,
        r if r == 48.0 => 131_598,
        _ => 0,
    }
}

/// `RR_ARMORER_BLOCK`, `RR_ARMORER_RECORD`.
pub const RR_ARMORER_BLOCK: &str = "ARMRAM03.RMB";
/// One of the table above, as the JS names it.
pub const RR_ARMORER_RECORD: i64 = 14;

/// `rrMasterArmBuildingKeyIn(location)`: the classic key while ARMRAM03 stands in its classic cell, else the cell it
/// stands in now. `location` is loose JSON (`regionIndex`, `exterior.exteriorData.{blockNames, width}`).
pub fn rr_master_arm_building_key_in(location: Option<&Value>) -> i64 {
    let key = rr_master_arm_building_key(
        location.and_then(|l| l.get("regionIndex")).map_or(f64::NAN, |v| crate::js::to_number(Some(v))),
    );
    let ed = location.and_then(|l| l.get("exterior")).and_then(|e| e.get("exteriorData"));
    let names = ed.and_then(|e| e.get("blockNames")).and_then(Value::as_array);
    let width = ed.and_then(|e| e.get("width")).and_then(Value::as_f64).filter(|w| *w > 0.0);
    let (Some(names), Some(width)) = (names, width) else { return key };
    if key == 0 {
        return key;
    }
    let (cx, cy) = (((key >> 16) & 0xff) as f64, ((key >> 8) & 0xff) as f64);
    let mut first: Option<(f64, f64)> = None;
    for (i, n) in names.iter().enumerate() {
        if n.as_str() != Some(RR_ARMORER_BLOCK) {
            continue;
        }
        let (x, y) = (i as f64 % width, (i as f64 / width).floor());
        if x == cx && y == cy {
            return key;
        }
        first.get_or_insert((x, y));
    }
    first.map_or(key, |(x, y)| {
        i64::from(crate::js::to_int32(x).wrapping_shl(16))
            + i64::from(crate::js::to_int32(y).wrapping_shl(8))
            + RR_ARMORER_RECORD
    })
}

/// `rrMasterArmorerDiscovery(location, variantOf)`: the shop's key and its name where its record carries a variant.
pub fn rr_master_armorer_discovery(location: Option<&Value>, has_variant: bool) -> Option<(i64, &'static str)> {
    location?;
    has_variant.then(|| (rr_master_arm_building_key_in(location), rr_text("dharjenCustomArmor")))
}

// shortcut: private copy of src/systems/armorMaterials.js:ARMOR_MATERIAL (the custom ones), dedupe at merge.
const MITHRIL: f64 = 517.0;
const ADAMANTIUM: f64 = 518.0;
const EBONY: f64 = 519.0;
const ORCISH: f64 = 520.0;
const DAEDRIC: f64 = 521.0;
/// `RR_CUSTOM_ARMOR_MATERIALS`.
pub const RR_CUSTOM_ARMOR_MATERIALS: [f64; 5] = [MITHRIL, ADAMANTIUM, EBONY, ORCISH, DAEDRIC];

/// `rrCustomArmorOffered(level)`.
pub fn rr_custom_armor_offered(level: f64) -> bool {
    level >= 9.0
}

/// `rrCustomArmorMaterials(level)`: the ladder, stopping at the first material the level cannot have.
pub fn rr_custom_armor_materials(level: f64) -> Vec<f64> {
    let mut out = Vec::new();
    for m in RR_CUSTOM_ARMOR_MATERIALS {
        if level < 9.0
            || (level < 12.0 && m >= ADAMANTIUM)
            || (level < 15.0 && m >= ORCISH)
            || (level < 18.0 && m >= DAEDRIC)
        {
            break;
        }
        out.push(m);
    }
    out
}

/// `rrCustomArmorVariants(templateIndex, templateVariants)`: the variant span, `None` for a shield.
pub fn rr_custom_armor_variants(template_index: f64, variants: f64) -> Option<(f64, f64)> {
    match template_index as i64 {
        _ if template_index.fract() != 0.0 => None,
        102 | 105 | 106 => Some((1.0, 3.0)),
        104 => Some((2.0, 5.0)),
        103 => Some((1.0, 1.0)),
        107 | 108 => Some((1.0, variants - 1.0)),
        _ => None,
    }
}

/// One shelf item's fields (`mint({ group: 'Armor', templateIndex, material, variant? })`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArmorOrder {
    /// The JS record's `templateIndex`.
    pub template_index: f64,
    /// The JS record's `material`.
    pub material: f64,
    /// The JS record's `variant`.
    pub variant: Option<f64>,
}

/// `rrCustomArmorStock(level, { armorTemplates, customTemplates })`: for each material, every armor type's variants,
/// then each custom armor class. `armor_templates` is (index, variants) in the template order.
pub fn rr_custom_armor_stock(level: f64, armor_templates: &[(f64, f64)], custom_templates: &[f64]) -> Vec<ArmorOrder> {
    let mut out = Vec::new();
    for material in rr_custom_armor_materials(level) {
        for (index, variants) in armor_templates {
            let Some((lo, hi)) = rr_custom_armor_variants(*index, *variants) else { continue };
            let mut v = lo;
            while v <= hi {
                out.push(ArmorOrder { template_index: *index, material, variant: Some(v) });
                v += 1.0;
            }
        }
        for t in custom_templates {
            out.push(ArmorOrder { template_index: *t, material, variant: None });
        }
    }
    out
}
