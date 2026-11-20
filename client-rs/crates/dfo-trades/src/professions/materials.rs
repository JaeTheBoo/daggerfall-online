//! The materials the Stores hold (`src/net/professionLaw.js`): herbs and foods, DFU's metals and gems, the port's ores,
//! ingots, stone, woods, hides, leathers, cloth, reagents and Essence, the counters' stock, and a material's standing.

use std::sync::OnceLock;

use serde::Serialize;

use dfo_assets::maps::REGION_RACES;
use dfo_travel::js::{is_safe_integer, round};

/// The Stores tab's families, in its filter row's order.
pub const MATERIAL_FAMILIES: [(&str, &str); 10] = [
    ("metals", "Ores and Metals"),
    ("wood", "Wood"),
    ("herbs", "Herbs"),
    ("hides", "Hides and Cloth"),
    ("food", "Food"),
    ("stone", "Stone"),
    ("gems", "Gems"),
    ("essences", "Essences"),
    ("spoils", "Spoils of War"),
    ("siege", "Siege Works"),
];

/// DFU's two plant groups, as the material keys write them.
pub const PLANT_GROUPS: [(&str, &str); 2] = [("p1", "PlantIngredients1"), ("p2", "PlantIngredients2")];
pub const PLANT_GROUP_P1: [i64; 15] = [8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 23, 25];
pub const PLANT_GROUP_P2: [i64; 19] = [8, 9, 10, 11, 12, 13, 15, 16, 17, 21, 22, 24, 26, 27, 28, 29, 30, 31, 32];
/// The plants a group holds.
pub fn plant_group_templates(g: &str) -> &'static [i64] {
    match g {
        "p1" => &PLANT_GROUP_P1,
        "p2" => &PLANT_GROUP_P2,
        _ => &[],
    }
}
/// `regionPlantGroup`: a Redguard region's plants are southern, every other region's northern.
pub fn region_plant_group(region: f64) -> &'static str {
    let race = (is_safe_integer(region) && region >= 0.0).then(|| REGION_RACES.get(region as usize)).flatten();
    if race == Some(&1) {
        "p2"
    } else {
        "p1"
    }
}
/// `plantGroupFor`: the region's group where the plant is in it, else the one group it is in.
pub fn plant_group_for(template_index: i64, region: f64) -> Option<&'static str> {
    let g = region_plant_group(region);
    if plant_group_templates(g).contains(&template_index) {
        return Some(g);
    }
    let other = if g == "p1" { "p2" } else { "p1" };
    plant_group_templates(other).contains(&template_index).then_some(other)
}
/// `herbKey`: `p1:19`, or None for a template no group holds.
pub fn herb_key(template_index: i64, region: f64) -> Option<String> {
    plant_group_for(template_index, region).map(|g| format!("{g}:{template_index}"))
}
pub const FOOD_KEYS: [&str; 6] = ["food:apple", "food:orange", "food:mushroom", "food:egg", "food:meat", "food:fish"];
/// `foodKey`: Foraging's food code (2 fruit, 3 Mushroom, 4 Egg) as a key.
pub fn food_key(code: f64, fruit: Option<&str>) -> Option<&'static str> {
    if code == 2.0 {
        Some(if fruit == Some("Apple") { "food:apple" } else { "food:orange" })
    } else if code == 3.0 {
        Some("food:mushroom")
    } else if code == 4.0 {
        Some("food:egg")
    } else {
        None
    }
}
/// Marks value by tier, 1 to 7; an herb's by its rarity.
pub const TIER_VALUES: [f64; 7] = [1.0, 2.0, 4.0, 6.0, 9.0, 14.0, 40.0];
pub const HERB_VALUES: [f64; 3] = [1.0, 2.0, 5.0];
fn tier_value(tier: f64) -> f64 {
    TIER_VALUES.get((tier as usize).wrapping_sub(1)).copied().unwrap_or(f64::NAN)
}

/// src/net/nodeLaw.js `HERB_TABLES`: each climate's herbs by tier (Woodlands, Mountain Woods, Mountain, Haunted Woodlands,
/// Swamp, Rainforest, Subtropical, Desert and its twin).
const HERB_TABLES: [[&[i64]; 3]; 9] = [
    [&[9, 18, 10, 11], &[16, 17, 19, 20, 23], &[25, 26]],
    [&[14, 18, 15], &[12], &[22]],
    [&[14, 8], &[13], &[26]],
    [&[8, 12], &[21, 24], &[27]],
    [&[12, 13, 9], &[28], &[24]],
    [&[28, 15], &[27, 31, 10], &[22]],
    [&[29, 30, 11], &[31, 28], &[25]],
    [&[32, 8], &[30, 29], &[25]],
    [&[32, 8], &[30, 29], &[25]],
];
/// src/net/nodeLaw.js `herbTier`: a plant's commonest place's tier.
pub fn herb_tier(template_index: i64) -> Option<f64> {
    HERB_TABLES
        .iter()
        .filter_map(|t| t.iter().position(|row| row.contains(&template_index)))
        .min()
        .map(|t| t as f64 + 1.0)
}

/// What a hide row adds: the foes it is skinned from, the DFU part a body may give, its butchery, its cure.
#[derive(Clone, Debug, Serialize)]
pub struct HideParts {
    pub foes: Vec<i64>,
    pub part: Option<&'static str>,
    pub meat: Option<&'static str>,
    pub cures: Option<&'static str>,
}

/// A Stores material's row: a DFU item's (`group`) or a port template's (`name`, `icon`, `dye`).
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Material {
    pub key: String,
    pub family: &'static str,
    pub tier: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<&'static str>,
    pub template_index: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<[i64; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dye: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub hide: Option<HideParts>,
}
fn dfu(key: &str, family: &'static str, tier: f64, group: &'static str, template_index: i64) -> Material {
    Material {
        key: key.into(),
        family,
        tier,
        group: Some(group),
        template_index,
        name: None,
        icon: None,
        dye: None,
        value: None,
        hide: None,
    }
}
fn made(
    key: &str,
    family: &'static str,
    tier: f64,
    template_index: i64,
    name: &str,
    icon: [i64; 2],
    dye: Option<&'static str>,
) -> Material {
    Material {
        key: key.into(),
        family,
        tier,
        group: None,
        template_index,
        name: Some(name.into()),
        icon: Some(icon),
        dye,
        value: None,
        hide: None,
    }
}

pub const ICON_LODESTONE: [i64; 2] = [254, 66];
pub const ICON_IRON: [i64; 2] = [254, 63];
pub const ICON_DIAMOND: [i64; 2] = [254, 3];
pub const ICON_TWIGS: [i64; 2] = [254, 9];
pub const ICON_STAFF: [i64; 2] = [207, 7];
pub const ICON_ALOE: [i64; 2] = [254, 23];
pub const ICON_HAIR: [i64; 2] = [254, 55];
pub const ICON_WRAPPINGS: [i64; 2] = [254, 41];
pub const ICON_SCALES: [i64; 2] = [254, 37];
pub const ICON_FEATHER: [i64; 2] = [254, 53];
pub const ICON_GARMENT: [i64; 2] = [204, 0];
pub const ICON_ECTOPLASM: [i64; 2] = [254, 39];

/// `gemTierOfPrice`: to 10 gold 2, to 50 3, to 100 4, to 250 5, past it 6.
pub fn gem_tier_of_price(price: f64) -> f64 {
    if price <= 10.0 {
        2.0
    } else if price <= 50.0 {
        3.0
    } else if price <= 100.0 {
        4.0
    } else if price <= 250.0 {
        5.0
    } else {
        6.0
    }
}
/// src/systems/loot/gemGrades.js: DFU's eight gems, their names and prices, and the port's graded rows (1900 + grade x 8 + kind).
pub const GEM_IDS: [&str; 8] = ["ruby", "emerald", "sapphire", "diamond", "jade", "turquoise", "malachite", "amber"];
const GEM_KIND_NAMES: [&str; 8] = ["Ruby", "Emerald", "Sapphire", "Diamond", "Jade", "Turquoise", "Malachite", "Amber"];
pub const GEM_DFU_PRICES: [f64; 8] = [250.0, 425.0, 375.0, 500.0, 10.0, 50.0, 25.0, 100.0];
pub const GEM_ROW_GRADES: [&str; 4] = ["chipped", "flawed", "flawless", "perfect"];
const GEM_ROW_WORDS: [&str; 4] = ["Chipped", "Flawed", "Flawless", "Perfect"];
const GEM_ROW_SHARES: [f64; 4] = [0.25, 0.5, 2.0, 4.0];
pub const GEM_GRADE_TEMPLATE_BASE: i64 = 1900;
/// src/systems/loot/gemGrades.js `gradedGemPrice`: the grade's share of the kind's price, rounded, never under one gold.
pub fn graded_gem_price(base_price: f64, grade: &str) -> f64 {
    let share = GEM_ROW_GRADES.iter().position(|g| *g == grade).map_or(1.0, |i| GEM_ROW_SHARES[i]);
    f64::max(1.0, round(base_price * share))
}
/// src/systems/loot/gemGrades.js `gemGrade` of a gem id: 'plain' for a kind, the grade for `grade-kind`, None for no gem id.
pub fn gem_grade(id: &str) -> Option<&'static str> {
    if GEM_IDS.contains(&id) {
        return Some("plain");
    }
    let (g, kind) = id.split_once('-')?;
    let g = GEM_ROW_GRADES.iter().find(|x| **x == g)?;
    GEM_IDS.contains(&kind).then_some(*g)
}

/// The seven woods: id, name, tier.
pub const WOODS: [(&str, &str, f64); 7] = [
    ("pine", "Pine", 1.0),
    ("oak", "Oak", 2.0),
    ("cherry", "Cherry", 3.0),
    ("teak", "Teak", 4.0),
    ("mahogany", "Mahogany", 5.0),
    ("ironwood", "Ironwood", 6.0),
    ("ghostwood", "Ghostwood", 6.0),
];
/// `woodOf`: a wood's id from a log's or a plank's key.
pub fn wood_of(key: &str) -> Option<&'static str> {
    let (kind, id) = key.split_once(':')?;
    if (kind != "log" && kind != "plank") || id.is_empty() || !id.bytes().all(|b| b.is_ascii_lowercase()) {
        return None;
    }
    WOODS.iter().find(|w| w.0 == id).map(|w| w.0)
}

/// MobileTypes and Enemy Expansion ids of the foes a knife skins.
mod mob {
    pub const RAT: i64 = 0;
    pub const GIANT_BAT: i64 = 3;
    pub const GRIZZLY_BEAR: i64 = 4;
    pub const SABERTOOTH_TIGER: i64 = 5;
    pub const SPIDER: i64 = 6;
    pub const SLAUGHTERFISH: i64 = 11;
    pub const HARPY: i64 = 13;
    pub const GIANT_SCORPION: i64 = 20;
    pub const DRAGONLING: i64 = 34;
    pub const DRAGONLING_ALTERNATE: i64 = 40;
    pub const DREUGH: i64 = 41;
    pub const DEX_BAT: i64 = 260;
    pub const DEX_WOLF: i64 = 262;
    pub const DEX_SNOW_WOLF: i64 = 263;
    pub const DEX_DOG: i64 = 267;
    pub const DEX_BLOOD_SPIDER: i64 = 271;
    pub const DEX_BOAR: i64 = 278;
    pub const DEX_LAND_DREUGH: i64 = 279;
    pub const DEX_MOUNTAIN_LION: i64 = 280;
    pub const DEX_MUDCRAB: i64 = 281;
}

/// Every row the law holds, built once.
pub struct Rows {
    pub metals: Vec<Material>,
    pub ores: Vec<Material>,
    pub ingots: Vec<Material>,
    pub stones: Vec<Material>,
    pub mortar: Material,
    pub gems: Vec<Material>,
    pub graded_gems: Vec<Material>,
    pub daedra_heart: Material,
    pub siege_gem: Material,
    pub logs: Vec<Material>,
    pub planks: Vec<Material>,
    pub charcoal: Material,
    pub resin: Material,
    pub heartwood: Material,
    pub ram_kit: Material,
    pub parts: Vec<Material>,
    pub hides: Vec<Material>,
    pub cured_leather: Material,
    pub hardened_leather: Material,
    pub cloths: Vec<Material>,
    pub pearl: Material,
    pub reagents: Vec<Material>,
    pub arcane_essence: Material,
    /// The registry, in its order (`MINED`), and the loose door's rows (`LOOSE`).
    pub mined: Vec<Material>,
    pub loose: Vec<Material>,
    /// The DFU ingredients the Stores hold, by template (`DFU_ROWS`), in its order.
    pub dfu_rows: Vec<Material>,
}

fn build() -> Rows {
    let metals = vec![
        dfu("metal:iron", "metals", 1.0, "MetalIngredients", 71),
        dfu("metal:tin", "metals", 1.0, "MetalIngredients", 66),
        dfu("metal:copper", "metals", 1.0, "MetalIngredients", 72),
        dfu("metal:lead", "metals", 1.0, "MetalIngredients", 70),
        dfu("metal:sulphur", "metals", 1.0, "MetalIngredients", 69),
        dfu("metal:lodestone", "metals", 2.0, "MetalIngredients", 68),
        dfu("metal:mercury", "metals", 2.0, "MetalIngredients", 65),
        dfu("metal:silver", "metals", 3.0, "MetalIngredients", 73),
        dfu("metal:gold", "metals", 4.0, "MetalIngredients", 74),
        dfu("metal:platinum", "metals", 5.0, "MetalIngredients", 75),
        dfu("metal:brass", "metals", 2.0, "MetalIngredients", 67),
    ];
    let ore = |k: &str, t: f64, i: i64, n: &str, d: &'static str| made(k, "metals", t, i, n, ICON_LODESTONE, Some(d));
    let ores = vec![
        ore("ore:moonstone", 4.0, 610, "Moonstone Ore", "Elven"),
        ore("ore:dwarven", 4.0, 611, "Dwarven Scrap", "Dwarven"),
        ore("ore:mithril", 5.0, 612, "Mithril Ore", "Mithril"),
        ore("ore:adamantium", 6.0, 613, "Adamantium Ore", "Adamantium"),
        ore("ore:ebony", 6.0, 614, "Ebony Ore", "Ebony"),
        ore("ore:orichalcum", 6.0, 615, "Orichalcum Ore", "Orcish"),
    ];
    let ingot = |k: &str, t: f64, i: i64, n: &str, d: &'static str| made(k, "metals", t, i, n, ICON_IRON, Some(d));
    let ingots = vec![
        ingot("ingot:iron", 1.0, 620, "Iron Ingot", "Iron"),
        ingot("ingot:steel", 2.0, 621, "Steel Ingot", "Steel"),
        ingot("ingot:silver", 3.0, 622, "Silver Ingot", "Silver"),
        ingot("ingot:moonstone", 4.0, 623, "Moonstone Ingot", "Elven"),
        ingot("ingot:dwarven", 4.0, 624, "Dwarven Ingot", "Dwarven"),
        ingot("ingot:mithril", 5.0, 625, "Mithril Ingot", "Mithril"),
        ingot("ingot:adamantium", 6.0, 626, "Adamantium Ingot", "Adamantium"),
        ingot("ingot:ebony", 6.0, 627, "Ebony Ingot", "Ebony"),
        ingot("ingot:orichalcum", 6.0, 628, "Orichalcum Ingot", "Orcish"),
        ingot("ingot:daedric", 7.0, 629, "Daedric Ingot", "Daedric"),
        ingot("ingot:warforged", 6.0, 630, "Warforged Steel Ingot", "Steel"),
    ];
    let stones = vec![
        made("stone:rough", "stone", 1.0, 673, "Rough Stone", ICON_LODESTONE, None),
        made("stone:cut", "stone", 2.0, 674, "Cut Stone", ICON_LODESTONE, None),
    ];
    let mortar = made("stone:mortar", "stone", 2.0, 675, "Mortar", ICON_LODESTONE, None);
    let gems: Vec<Material> = GEM_IDS
        .iter()
        .enumerate()
        .map(|(k, kind)| dfu(&format!("gem:{kind}"), "gems", gem_tier_of_price(GEM_DFU_PRICES[k]), "Gems", k as i64))
        .collect();
    let mut graded_gems = Vec::new();
    for (g, grade) in GEM_ROW_GRADES.iter().enumerate() {
        for (k, kind) in GEM_IDS.iter().enumerate() {
            let mut m = dfu(
                &format!("gem:{grade}-{kind}"),
                "gems",
                gem_tier_of_price(graded_gem_price(GEM_DFU_PRICES[k], grade)),
                "Gems",
                GEM_GRADE_TEMPLATE_BASE + (g * 8 + k) as i64,
            );
            m.name = Some(format!("{} {}", GEM_ROW_WORDS[g], GEM_KIND_NAMES[k]));
            graded_gems.push(m);
        }
    }
    let daedra_heart = dfu("part:daedra-heart", "hides", gem_tier_of_price(500.0), "CreatureIngredients1", 53);
    let siege_gem = made("gem:siege", "gems", gem_tier_of_price(500.0), 678, "Siege-cracked Gem", ICON_DIAMOND, None);
    let logs: Vec<Material> = WOODS
        .iter()
        .enumerate()
        .map(|(i, w)| {
            made(&format!("log:{}", w.0), "wood", w.2, 635 + i as i64, &format!("{} Log", w.1), ICON_TWIGS, None)
        })
        .collect();
    let planks: Vec<Material> = WOODS
        .iter()
        .enumerate()
        .map(|(i, w)| {
            made(
                &format!("plank:{}", w.0),
                "wood",
                w.2,
                645 + i as i64,
                &format!("{} Plank", w.1),
                ICON_STAFF,
                Some("Iron"),
            )
        })
        .collect();
    let charcoal = made("wood:charcoal", "wood", 1.0, 652, "Charcoal", ICON_LODESTONE, None);
    let resin = made("wood:resin", "wood", 1.0, 653, "Resin", ICON_ALOE, None);
    let heartwood = made("wood:heartwood", "wood", 4.0, 654, "Heartwood", ICON_TWIGS, None);
    let mut ram_kit = made("work:ram", "siege", 5.0, 690, "Ram Kit", ICON_IRON, None);
    ram_kit.value = Some(108.0);
    let parts = vec![
        dfu("part:tooth", "hides", gem_tier_of_price(8.0), "MiscellaneousIngredients1", 56),
        dfu("part:venom", "hides", gem_tier_of_price(22.0), "CreatureIngredients1", 41),
        dfu("part:stinger", "hides", gem_tier_of_price(25.0), "CreatureIngredients2", 47),
        dfu("part:dragonscale", "hides", gem_tier_of_price(375.0), "CreatureIngredients2", 46),
    ];
    #[allow(clippy::too_many_arguments)]
    fn hide(
        key: &str,
        template_index: i64,
        name: &str,
        tier: f64,
        icon: [i64; 2],
        foes: &[i64],
        part: Option<&'static str>,
        meat: Option<&'static str>,
        cures: Option<&'static str>,
    ) -> Material {
        let mut m = made(key, "hides", tier, template_index, name, icon, None);
        m.hide = Some(HideParts { foes: foes.to_vec(), part, meat, cures });
        m
    }
    use mob::*;
    let (meat, fish, cured, hardened, tooth) =
        (Some("food:meat"), Some("food:fish"), Some("leather:cured"), Some("leather:hardened"), Some("part:tooth"));
    let hides = vec![
        hide("hide:rat", 655, "Rat Pelt", 1.0, ICON_HAIR, &[RAT], None, meat, cured),
        hide("hide:bat", 656, "Bat Leather", 2.0, ICON_HAIR, &[GIANT_BAT, DEX_BAT], None, meat, cured),
        hide("hide:bear", 657, "Bear Hide", 2.0, ICON_HAIR, &[GRIZZLY_BEAR], tooth, meat, cured),
        hide(
            "hide:tiger",
            658,
            "Tiger Pelt",
            3.0,
            ICON_HAIR,
            &[SABERTOOTH_TIGER, DEX_MOUNTAIN_LION],
            tooth,
            meat,
            cured,
        ),
        hide(
            "hide:spider",
            659,
            "Spider Silk",
            3.0,
            ICON_WRAPPINGS,
            &[SPIDER, DEX_BLOOD_SPIDER],
            Some("part:venom"),
            meat,
            None,
        ),
        hide(
            "hide:scorpion",
            660,
            "Scorpion Chitin",
            4.0,
            ICON_SCALES,
            &[GIANT_SCORPION],
            Some("part:stinger"),
            meat,
            hardened,
        ),
        hide(
            "hide:slaughterfish",
            661,
            "Slaughterfish Scales",
            4.0,
            ICON_SCALES,
            &[SLAUGHTERFISH],
            None,
            fish,
            hardened,
        ),
        hide("hide:harpy", 662, "Harpy Feathers", 5.0, ICON_FEATHER, &[HARPY], None, None, None),
        hide("hide:dreugh", 663, "Dreugh Shell", 5.0, ICON_SCALES, &[DREUGH, DEX_LAND_DREUGH], None, None, hardened),
        hide(
            "hide:dragonling",
            664,
            "Dragonling Scale",
            6.0,
            ICON_SCALES,
            &[DRAGONLING, DRAGONLING_ALTERNATE],
            Some("part:dragonscale"),
            None,
            hardened,
        ),
        hide("hide:wolf", 681, "Wolf Pelt", 2.0, ICON_HAIR, &[DEX_WOLF, DEX_SNOW_WOLF, DEX_DOG], tooth, meat, cured),
        hide("hide:boar", 682, "Boar Hide", 2.0, ICON_HAIR, &[DEX_BOAR], tooth, meat, cured),
        hide("hide:mudcrab", 683, "Mudcrab Chitin", 1.0, ICON_SCALES, &[DEX_MUDCRAB], None, meat, cured),
    ];
    let cured_leather = made("leather:cured", "hides", 2.0, 665, "Cured Leather", ICON_GARMENT, None);
    let hardened_leather = made("leather:hardened", "hides", 5.0, 666, "Hardened Leather", ICON_GARMENT, None);
    let cloths = vec![
        made("cloth:linen", "hides", 1.0, 668, "Linen Bolt", ICON_GARMENT, None),
        made("cloth:wool", "hides", 2.0, 669, "Wool Bolt", ICON_GARMENT, None),
        made("cloth:silk", "hides", 4.0, 670, "Silk Bolt", ICON_GARMENT, None),
        made("cloth:standard", "hides", 5.0, 671, "Standard-bearer's Silk", ICON_GARMENT, None),
    ];
    let pearl = dfu("gem:pearl", "gems", gem_tier_of_price(150.0), "MiscellaneousIngredients2", 77);
    let reagent = |key: &str, group: &'static str, t: i64, price: f64, value: f64| {
        let mut m = dfu(key, "essences", gem_tier_of_price(price), group, t);
        m.value = Some(value);
        m
    };
    let reagents = vec![
        reagent("reagent:werewolf-blood", "CreatureIngredients1", 33, 25.0, 5.0),
        reagent("reagent:fairy-dragon-scales", "CreatureIngredients1", 35, 90.0, 18.0),
        reagent("reagent:unicorn-horn", "CreatureIngredients3", 37, 200.0, 40.0),
        reagent("reagent:ectoplasm", "CreatureIngredients1", 39, 60.0, 12.0),
        reagent("reagent:troll-blood", "CreatureIngredients1", 42, 20.0, 4.0),
        reagent("reagent:snake-venom", "CreatureIngredients1", 43, 10.0, 2.0),
        reagent("reagent:mummy-wrappings", "CreatureIngredients2", 49, 40.0, 8.0),
        reagent("reagent:saint-hair", "CreatureIngredients1", 54, 200.0, 40.0),
        reagent("reagent:small-tooth", "MiscellaneousIngredients1", 58, 2.0, 1.0),
        reagent("reagent:pure-water", "MiscellaneousIngredients1", 59, 25.0, 5.0),
        reagent("reagent:rain-water", "MiscellaneousIngredients1", 60, 10.0, 2.0),
        reagent("reagent:orc-blood", "CreatureIngredients1", 61, 20.0, 4.0),
        reagent("reagent:elixir-vitae", "MiscellaneousIngredients1", 62, 30.0, 6.0),
        reagent("reagent:nectar", "MiscellaneousIngredients1", 63, 15.0, 3.0),
        reagent("reagent:ichor", "MiscellaneousIngredients1", 64, 20.0, 4.0),
        reagent("reagent:ivory", "MiscellaneousIngredients2", 76, 13.0, 3.0),
    ];
    let arcane_essence = made("essence:arcane", "essences", 3.0, 680, "Arcane Essence", ICON_ECTOPLASM, None);

    let mut mined: Vec<Material> = Vec::new();
    let put = |list: &mut Vec<Material>, m: &Material| match list.iter_mut().find(|x| x.key == m.key) {
        // a Map keeps a key's first place and its last value
        Some(x) => *x = m.clone(),
        None => list.push(m.clone()),
    };
    for m in metals
        .iter()
        .chain(&ores)
        .chain(&ingots)
        .chain(&stones)
        .chain(&gems)
        .chain([&siege_gem, &pearl])
        .chain(&logs)
        .chain(&planks)
        .chain([&charcoal, &resin, &heartwood])
        .chain(&hides)
        .chain([&cured_leather, &hardened_leather])
        .chain(&cloths)
        .chain(&parts)
        .chain([&mortar, &ram_kit])
        .chain(&reagents)
        .chain([&arcane_essence])
    {
        put(&mut mined, m);
    }
    let mut loose = Vec::new();
    for m in graded_gems.iter().chain([&daedra_heart]) {
        put(&mut loose, m);
    }
    let mut dfu_rows: Vec<Material> = Vec::new();
    for m in metals.iter().chain(&gems).chain([&pearl]).chain(&parts).chain(&reagents) {
        match dfu_rows.iter_mut().find(|x| x.template_index == m.template_index) {
            Some(x) => *x = m.clone(),
            None => dfu_rows.push(m.clone()),
        }
    }
    Rows {
        metals,
        ores,
        ingots,
        stones,
        mortar,
        gems,
        graded_gems,
        daedra_heart,
        siege_gem,
        logs,
        planks,
        charcoal,
        resin,
        heartwood,
        ram_kit,
        parts,
        hides,
        cured_leather,
        hardened_leather,
        cloths,
        pearl,
        reagents,
        arcane_essence,
        mined,
        loose,
        dfu_rows,
    }
}

/// The law's rows.
pub fn rows() -> &'static Rows {
    static ROWS: OnceLock<Rows> = OnceLock::new();
    ROWS.get_or_init(build)
}

impl Rows {
    /// `MINING_TEMPLATES`: ores, ingots, stone.
    pub fn mining_templates(&self) -> Vec<&Material> {
        self.ores.iter().chain(&self.ingots).chain(&self.stones).collect()
    }
    /// `WOOD_TEMPLATES`: logs, planks, Charcoal, Resin, Heartwood.
    pub fn wood_templates(&self) -> Vec<&Material> {
        self.logs.iter().chain(&self.planks).chain([&self.charcoal, &self.resin, &self.heartwood]).collect()
    }
    /// `HIDE_TEMPLATES`: hides, leathers, cloth.
    pub fn hide_templates(&self) -> Vec<&Material> {
        self.hides.iter().chain([&self.cured_leather, &self.hardened_leather]).chain(&self.cloths).collect()
    }
    /// `BEAR_HIDE`: the Ram Kit's hide.
    pub fn bear_hide(&self) -> &Material {
        &self.hides[2]
    }
}

/// `LOOSE_ONLY_KEYS`: the graded gems' and the Daedra's Heart's keys.
pub fn loose_only_keys() -> Vec<&'static str> {
    rows().loose.iter().map(|m| m.key.as_str()).collect()
}
/// `looseOnly`.
pub fn loose_only(key: &str) -> bool {
    rows().loose.iter().any(|m| m.key == key)
}
/// `gemGradeOfKey`: a graded row's grade, 'plain' for any other `gem:` key, None otherwise.
pub fn gem_grade_of_key(key: &str) -> Option<&'static str> {
    let id = key.strip_prefix("gem:")?;
    Some(gem_grade(id).unwrap_or("plain"))
}
/// `hideOfFoe`: the hide a foe's body gives.
pub fn hide_of_foe(mobile_type: f64) -> Option<&'static Material> {
    if !is_safe_integer(mobile_type) {
        return None;
    }
    rows().hides.iter().find(|h| h.hide.as_ref().is_some_and(|p| p.foes.contains(&(mobile_type as i64))))
}
/// `minedMaterial`: a registered or loose row.
pub fn mined_material(key: &str) -> Option<&'static Material> {
    let r = rows();
    r.mined.iter().find(|m| m.key == key).or_else(|| r.loose.iter().find(|m| m.key == key))
}
/// `MINED_KEYS`: the market's catalogue beside the herbs and foods.
pub fn mined_keys() -> Vec<&'static str> {
    rows().mined.iter().map(|m| m.key.as_str()).collect()
}

/// The `p1:12` shape, spelled once: the group and the template.
fn herb_key_parts(key: &str) -> Option<(&'static str, i64)> {
    let (g, n) = key.split_once(':')?;
    let g = match g {
        "p1" => "p1",
        "p2" => "p2",
        _ => return None,
    };
    let ok =
        !n.is_empty() && n.len() <= 3 && n.bytes().all(|b| b.is_ascii_digit()) && (n == "0" || !n.starts_with('0'));
    ok.then(|| (g, n.parse().unwrap_or(-1)))
}

/// `ingredientKeys`: the Stores keys a DFU ingredient is held under (dfo-magic's table, one home).
pub use dfo_magic::alchemy::{ingredient_keys, key_template};
/// `INGREDIENT_KEYS`: each group's herbs, then the DFU rows (dfo-magic's table, one home).
pub fn ingredient_key_list() -> Vec<&'static str> {
    dfo_magic::alchemy::ingredient_key_table().iter().map(|(k, _)| k.as_str()).collect()
}

/// A material's standing.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Standing {
    pub key: String,
    pub family: &'static str,
    pub tier: f64,
    pub value: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_index: Option<i64>,
}
/// `materialOf`: a material's family, tier and Marks value, or None for a key the Stores never hold. `herb_tier`
/// reads an herb's commonest tier (nodeLaw's).
pub fn material_of(key: &str, herb_tier: &dyn Fn(i64) -> Option<f64>) -> Option<Standing> {
    if let Some((g, t)) = herb_key_parts(key) {
        if !plant_group_templates(g).contains(&t) {
            return None;
        }
        let tier = herb_tier(t).filter(|x| *x != 0.0 && !x.is_nan())?;
        let group = PLANT_GROUPS.iter().find(|p| p.0 == g).map(|p| p.1);
        let value = HERB_VALUES.get((tier as usize).wrapping_sub(1)).copied().unwrap_or(f64::NAN);
        return Some(Standing { key: key.into(), family: "herbs", tier, value, group, template_index: Some(t) });
    }
    if FOOD_KEYS.contains(&key) {
        return Some(Standing {
            key: key.into(),
            family: "food",
            tier: 1.0,
            value: TIER_VALUES[0],
            group: None,
            template_index: None,
        });
    }
    let r = mined_material(key)?;
    Some(Standing {
        key: key.into(),
        family: r.family,
        tier: r.tier,
        value: r.value.unwrap_or_else(|| tier_value(r.tier)),
        group: r.group,
        template_index: Some(r.template_index),
    })
}
/// src/net/nodeLaw.js `material`: a material's standing with the herbs' own tiers.
pub fn material(key: &str) -> Option<Standing> {
    material_of(key, &herb_tier)
}
/// `professionOfFamily`: which track gathers a family.
pub fn profession_of_family(family: &str) -> Option<&'static str> {
    match family {
        "herbs" | "food" => Some("herbalism"),
        "metals" | "stone" | "gems" => Some("mining"),
        "wood" => Some("logging"),
        _ => None,
    }
}

/// A counter's good: its key, its Marks a unit, its counter.
#[derive(Clone, Debug, Serialize)]
pub struct Stock {
    pub key: String,
    pub marks: f64,
    pub counter: &'static str,
}
/// `STOCKS`: the smith's, the furnisher's, the Weavers' and the Apothecaries' goods, in that order.
pub fn stocks() -> &'static [Stock] {
    static S: OnceLock<Vec<Stock>> = OnceLock::new();
    S.get_or_init(|| {
        let r = rows();
        let twice = |m: &Material, counter| Stock { key: m.key.clone(), marks: 2.0 * tier_value(m.tier), counter };
        let mut out: Vec<Stock> =
            [&r.cured_leather, &r.planks[1], &r.planks[0], &r.charcoal].iter().map(|m| twice(m, "smith")).collect();
        out.push(twice(&r.cloths[0], "furnisher"));
        out.push(Stock { key: r.cloths[0].key.clone(), marks: 2.0, counter: "weavers" });
        out.push(Stock { key: r.cloths[1].key.clone(), marks: 3.0, counter: "weavers" });
        out.extend(r.reagents.iter().map(|m| Stock {
            key: m.key.clone(),
            marks: m.value.unwrap_or(0.0),
            counter: "apothecaries",
        }));
        out
    })
}
/// The goods of one counter, in its window's order.
pub fn stock_of_counter(counter: &str) -> Vec<&'static Stock> {
    stocks().iter().filter(|s| s.counter == counter).collect()
}
/// `stockOf`: the first counter's good of a key.
pub fn stock_of(key: &str) -> Option<&'static Stock> {
    stocks().iter().find(|s| s.key == key)
}
/// `COUNTER_ONLY`: Linen, Wool and the Apothecaries' sixteen.
pub fn counter_only() -> Vec<&'static str> {
    let r = rows();
    [r.cloths[0].key.as_str(), r.cloths[1].key.as_str()]
        .into_iter()
        .chain(r.reagents.iter().map(|m| m.key.as_str()))
        .collect()
}
/// `NO_PACK_FORM`: a siege work and Arcane Essence never leave the Stores.
pub const NO_PACK_FORM: [&str; 2] = ["work:ram", "essence:arcane"];
/// `withdrawable`.
pub fn withdrawable(key: &str) -> bool {
    !NO_PACK_FORM.contains(&key)
}
