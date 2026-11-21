//! Roleplay & Realism: Items' kits (`src/systems/roleplayRealismItems/rriKits.js`): what a new character's skills hand
//! out, a shop shelf's stocking, a bandage's use. Minting is the item crate's: a kit answers each item's order, and
//! draws from `rolls` only for its own choices. The JS interleaves the mint's own draws (createWeapon's, a worn item's
//! condition, a random potion's): a caller that must follow the JS's stream mints each order as it comes.
//!
//! CLIENT-DECIDES: a new character's kit and gold are rolled on the page (`assignSkillItems` src/systems/roleplayRealismItems/rriKits.js:154,
//! `assignSkillEquipment` :290 - the `Range(5, Luck)` gold, :320); a bandage's heal is applied here (`useBandage`
//! :370). The server would mint the start kit and judge a bandage's use.

use super::rri::{
    alchemist_potion_count, alchemist_potions_on, shelf_bandage_stack, store_quality_item_condition, store_quality_on,
    CondItem,
};
use super::ModSwitches;
use crate::dex::enums::skill;

/// `KIT`'s template indices.
pub mod kit {
    /// One of the table above, as the JS names it.
    pub const SPELLBOOK: i64 = 132;
    /// One of the table above, as the JS names it.
    pub const TORCH: i64 = 247;
    /// One of the table above, as the JS names it.
    pub const CANDLE: i64 = 253;
    /// One of the table above, as the JS names it.
    pub const CUIRASS: i64 = 102;
    /// One of the table above, as the JS names it.
    pub const GAUNTLETS: i64 = 103;
    /// One of the table above, as the JS names it.
    pub const GREAVES: i64 = 104;
    /// One of the table above, as the JS names it.
    pub const RIGHT_PAULDRON: i64 = 106;
    /// One of the table above, as the JS names it.
    pub const HELM: i64 = 107;
    /// One of the table above, as the JS names it.
    pub const BOOTS: i64 = 108;
    /// One of the table above, as the JS names it.
    pub const MENS_SHOES: i64 = 147;
    /// One of the table above, as the JS names it.
    pub const MENS_CASUAL_PANTS: i64 = 151;
    /// One of the table above, as the JS names it.
    pub const MENS_CASUAL_CLOAK: i64 = 154;
    /// One of the table above, as the JS names it.
    pub const MENS_KHAJIIT_SUIT: i64 = 156;
    /// One of the table above, as the JS names it.
    pub const MENS_FORMAL_TUNIC: i64 = 159;
    /// One of the table above, as the JS names it.
    pub const MENS_LOINCLOTH: i64 = 162;
    /// One of the table above, as the JS names it.
    pub const MENS_SHORT_SHIRT: i64 = 165;
    /// One of the table above, as the JS names it.
    pub const WOMENS_SHOES: i64 = 186;
    /// One of the table above, as the JS names it.
    pub const WOMENS_CASUAL_PANTS: i64 = 190;
    /// One of the table above, as the JS names it.
    pub const WOMENS_CASUAL_CLOAK: i64 = 191;
    /// One of the table above, as the JS names it.
    pub const WOMENS_KHAJIIT_SUIT: i64 = 193;
    /// One of the table above, as the JS names it.
    pub const WOMENS_EVENING_GOWN: i64 = 195;
    /// One of the table above, as the JS names it.
    pub const WOMENS_LOINCLOTH: i64 = 199;
    /// One of the table above, as the JS names it.
    pub const WOMENS_SHORT_SHIRT_CLOSED: i64 = 206;
}

// shortcut: private copy of src/characters/weapons.js:WEAPONS and WEAPON_MATERIALS, src/systems/armorMaterials.js:ARMOR_MATERIAL,
// src/systems/specialAdvantages.js:MATERIAL_BITS and the bandage's template, dedupe at merge.
mod w {
    /// One of the table above, as the JS names it.
    pub const DAGGER: i64 = 113;
    /// One of the table above, as the JS names it.
    pub const TANTO: i64 = 114;
    /// One of the table above, as the JS names it.
    pub const SHORTSWORD: i64 = 116;
    /// One of the table above, as the JS names it.
    pub const BROADSWORD: i64 = 118;
    /// One of the table above, as the JS names it.
    pub const SABER: i64 = 119;
    /// One of the table above, as the JS names it.
    pub const MACE: i64 = 124;
    /// One of the table above, as the JS names it.
    pub const FLAIL: i64 = 125;
    /// One of the table above, as the JS names it.
    pub const WARHAMMER: i64 = 126;
    /// One of the table above, as the JS names it.
    pub const BATTLE_AXE: i64 = 127;
    /// One of the table above, as the JS names it.
    pub const WAR_AXE: i64 = 128;
    /// One of the table above, as the JS names it.
    pub const SHORT_BOW: i64 = 129;
    /// One of the table above, as the JS names it.
    pub const ARROW: i64 = 131;
}
const IRON: i64 = 0;
const STEEL: i64 = 1;
const LEATHER: i64 = 0;
const CHAIN: i64 = 256;
const BANDAGE: i64 = 249;

/// One item a kit hands out.
#[derive(Clone, Debug, PartialEq)]
pub enum KitOrder {
    /// `createWeapon(template, material)`; `stack` a pile's count; `worn` handed over worn (30-75%).
    Weapon {
        template: i64,
        material: i64,
        stack: Option<f64>,
        worn: bool,
    },
    /// `armor(template, material)` (its variant RandomizeArmorVariant's), handed over worn.
    Armor {
        template: i64,
        material: i64,
    },
    /// A garment: its variant (`None` rolls `Range(0, variants)`), its dye; `worn` handed over worn, `equip` put on.
    Clothing {
        female: bool,
        template: i64,
        variant: Option<f64>,
        dye: i64,
        worn: bool,
        equip: bool,
    },
    /// A mint of `group`'s template (MiscItems, UselessItems2), `stack` its count.
    Item {
        group: &'static str,
        template: i64,
        stack: Option<f64>,
    },
    RandomPotion,
    /// `createRandomOfGroup(group)` (Gems, CreatureIngredients1, PlantIngredients1).
    RandomOf(&'static str),
    RandomBook,
    Gold(f64),
}

/// The career's reads.
#[derive(Clone, Debug, PartialEq)]
pub struct KitCareer {
    /// The JS record's `luck`.
    pub luck: Option<f64>,
    /// The JS record's `forbiddenMaterials`.
    pub forbidden_materials: f64,
    /// The JS record's `weaponArmorShields`.
    pub weapon_armor_shields: f64,
    /// The JS record's `primarySkills`.
    pub primary_skills: Vec<f64>,
    /// The JS record's `majorSkills`.
    pub major_skills: Vec<f64>,
}

fn range(rolls: &mut dyn FnMut() -> f64, lo: f64, hi: f64) -> f64 {
    lo + (rolls() * (hi - lo)).floor()
}

fn dice100(chance: f64, rolls: &mut dyn FnMut() -> f64) -> bool {
    1.0 + (rolls() * 100.0).floor() <= chance
}

fn bits(x: f64) -> u32 {
    crate::js::to_uint32(x)
}

/// `assignSkillItems(entity, skill, rolls)`: the orders one skill hands out.
pub fn assign_skill_items(
    career: &KitCareer,
    female: bool,
    sk: f64,
    new_weapons: bool,
    rolls: &mut dyn FnMut() -> f64,
) -> Vec<KitOrder> {
    let luck = career.luck.unwrap_or(50.0);
    let upgrade = dice100((luck / if luck < 56.0 { 2.0 } else { 1.0 }).trunc(), rolls);
    let mat_forbidden = |b: u32| bits(career.forbidden_materials) & b == b;
    let armor_forbidden = |b: u32| (bits(career.weapon_armor_shields) >> 6) & 7 & b == b;
    let weapon_material = if (upgrade && !mat_forbidden(2)) || mat_forbidden(1) { STEEL } else { IRON };
    let armor_material = if (upgrade && !armor_forbidden(2)) || armor_forbidden(1) { CHAIN } else { LEATHER };
    let weapon = |template, worn| KitOrder::Weapon { template, material: weapon_material, stack: None, worn };
    let armor = |template| KitOrder::Armor { template, material: armor_material };
    let cloth = |m: i64, f: i64| KitOrder::Clothing {
        female,
        template: if female { f } else { m },
        variant: None,
        dye: 0,
        worn: true,
        equip: false,
    };
    let pick = |list: &[i64], rolls: &mut dyn FnMut() -> f64| {
        list[range(rolls, 0.0, list.len() as f64).max(0.0) as usize % list.len()]
    };
    let is = |name| skill(name) as f64 == sk;
    if is("Archery") {
        return vec![
            weapon(w::SHORT_BOW, true),
            KitOrder::Weapon { template: w::ARROW, material: IRON, stack: Some(30.0), worn: false },
        ];
    }
    if is("Axe") {
        let list: &[i64] = if new_weapons { &[w::BATTLE_AXE, w::WAR_AXE, 513] } else { &[w::BATTLE_AXE, w::WAR_AXE] };
        return vec![weapon(pick(list, rolls), true)];
    }
    if is("BluntWeapon") {
        let list: &[i64] =
            if new_weapons { &[w::MACE, w::FLAIL, w::WARHAMMER, 514] } else { &[w::MACE, w::FLAIL, w::WARHAMMER] };
        return vec![weapon(pick(list, rolls), true)];
    }
    let one = |o| vec![o];
    match () {
        _ if is("Backstabbing") => one(armor(kit::RIGHT_PAULDRON)),
        _ if is("Climbing") => one(armor(kit::HELM)),
        _ if is("CriticalStrike") => one(armor(kit::GREAVES)),
        _ if is("Dodging") => one(cloth(kit::MENS_CASUAL_CLOAK, kit::WOMENS_CASUAL_CLOAK)),
        _ if is("Etiquette") => one(cloth(kit::MENS_FORMAL_TUNIC, kit::WOMENS_EVENING_GOWN)),
        _ if is("HandToHand") => one(armor(kit::GAUNTLETS)),
        _ if is("Jumping") => one(armor(kit::BOOTS)),
        _ if is("Lockpicking") => one(KitOrder::RandomPotion),
        _ if is("LongBlade") => one(weapon(if dice100(50.0, rolls) { w::SABER } else { w::BROADSWORD }, true)),
        _ if is("Medical") => one(KitOrder::Item { group: "UselessItems2", template: BANDAGE, stack: Some(4.0) }),
        _ if is("Mercantile") => one(KitOrder::Gold(range(rolls, luck, luck * 4.0))),
        _ if is("Pickpocket") => one(KitOrder::RandomOf("Gems")),
        _ if is("Running") => one(cloth(kit::MENS_SHOES, kit::WOMENS_SHOES)),
        _ if is("ShortBlade") => one(weapon(if dice100(50.0, rolls) { w::SHORTSWORD } else { w::TANTO }, true)),
        _ if is("Stealth") => one(cloth(kit::MENS_KHAJIIT_SUIT, kit::WOMENS_KHAJIIT_SUIT)),
        _ if is("Streetwise") => one(armor(kit::CUIRASS)),
        _ if is("Swimming") => {
            let mut c = cloth(kit::MENS_LOINCLOTH, kit::WOMENS_LOINCLOTH);
            if let KitOrder::Clothing { worn, .. } = &mut c {
                *worn = false;
            }
            one(c)
        }
        _ if ["Daedric", "Dragonish", "Giantish", "Harpy", "Impish", "Orcish"].iter().any(|n| is(n)) => {
            let mut v = vec![KitOrder::RandomBook];
            v.extend(std::iter::repeat_n(KitOrder::RandomOf("CreatureIngredients1"), 4));
            v
        }
        _ if ["Centaurian", "Nymph", "Spriggan"].iter().any(|n| is(n)) => {
            let mut v = vec![KitOrder::RandomBook];
            v.extend(std::iter::repeat_n(KitOrder::RandomOf("PlantIngredients1"), 4));
            v
        }
        _ => Vec::new(),
    }
}

/// `assignSkillEquipment(entity, { rolls, torchesFromItems })`' own orders, in the JS's order: each primary then major
/// skill's items, the shirt and pants (put on), the spellbook, `Range(5, Luck)` gold, an iron dagger, six torches and
/// four candles. The questions' dagger's wear and the survival provisions are other modules' (src/systems/conditionRepair.js,
/// src/systems/startingGear.js).
pub fn assign_skill_equipment(
    career: &KitCareer,
    female: bool,
    new_weapons: bool,
    torches_from_items: bool,
    rolls: &mut dyn FnMut() -> f64,
) -> Vec<KitOrder> {
    let mut out = Vec::new();
    for s in career.primary_skills.iter().chain(&career.major_skills) {
        out.extend(assign_skill_items(career, female, *s, new_weapons, rolls));
    }
    let dye = range(rolls, 0.0, 10.0);
    let (shirt, pants) = if female {
        (kit::WOMENS_SHORT_SHIRT_CLOSED, kit::WOMENS_CASUAL_PANTS)
    } else {
        (kit::MENS_SHORT_SHIRT, kit::MENS_CASUAL_PANTS)
    };
    out.push(KitOrder::Clothing {
        female,
        template: shirt,
        variant: Some(0.0),
        dye: dye as i64,
        worn: true,
        equip: true,
    });
    out.push(KitOrder::Clothing { female, template: pants, variant: None, dye: 0, worn: true, equip: true });
    out.push(KitOrder::Item { group: "MiscItems", template: kit::SPELLBOOK, stack: None });
    out.push(KitOrder::Gold(range(rolls, 5.0, career.luck.unwrap_or(50.0))));
    out.push(KitOrder::Weapon { template: w::DAGGER, material: IRON, stack: None, worn: false });
    if torches_from_items {
        out.extend(std::iter::repeat_n(
            KitOrder::Item { group: "UselessItems2", template: kit::TORCH, stack: None },
            6,
        ));
        out.extend(std::iter::repeat_n(
            KitOrder::Item { group: "UselessItems2", template: kit::CANDLE, stack: None },
            4,
        ));
    }
    out
}

/// `LOOT_CONTAINER_TYPES.ShopShelves` (src/systems/sceneCache.js).
pub const SHOP_SHELVES: f64 = 4.0;
/// `BUILDING_TYPES.Alchemist` (src/world/buildingNames.js).
pub const ALCHEMIST: f64 = 0.0;

/// A shelf item as the stocking reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct ShelfItem {
    /// The JS record's `cond`.
    pub cond: CondItem,
    /// The JS record's `template`.
    pub template: Option<f64>,
    /// The JS record's `stackCount`.
    pub stack_count: Option<f64>,
}

/// `onShopShelfStocked(items, { buildingType, quality, containerType })`: the first bandage's stack, the condition
/// by the store's quality, and how many potions an alchemist adds (each minted by the caller, at twice its value).
pub fn on_shop_shelf_stocked(
    rri: &ModSwitches,
    items: &mut [ShelfItem],
    building_type: f64,
    quality: f64,
    container: f64,
    rolls: &mut dyn FnMut() -> f64,
) -> usize {
    if container != SHOP_SHELVES {
        return 0;
    }
    if rri.module("bandaging") {
        if let Some(b) =
            items.iter_mut().find(|i| i.cond.group == "UselessItems2" && i.template == Some(BANDAGE as f64))
        {
            b.stack_count = Some(shelf_bandage_stack(quality, rolls));
        }
    }
    if store_quality_on(rri) {
        let mut conds: Vec<CondItem> = items.iter().map(|i| i.cond.clone()).collect();
        store_quality_item_condition(&mut conds, quality, rolls);
        for (i, c) in items.iter_mut().zip(conds) {
            i.cond = c;
        }
    }
    if alchemist_potions_on(rri) && building_type == ALCHEMIST {
        return alchemist_potion_count(quality, rolls) as usize;
    }
    0
}

/// `useBandage`'s answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bandaged {
    /// The JS record's `healed`.
    pub healed: f64,
    /// The stack's count after (0: the record removed).
    pub stack_after: f64,
    /// The JS record's `healthAfter`.
    pub health_after: f64,
}

/// `useBandage(item, collection, { entity })`: `None` with bandaging off (the ladder's turn). With no collection or
/// entity (`held` false), nothing healed. A bandage not in the collection heals and stays. Medical is tallied once by
/// the caller.
pub fn use_bandage(
    rri: &ModSwitches,
    held: bool,
    in_collection: bool,
    stack: Option<f64>,
    medical: f64,
    max_health: Option<f64>,
    health: Option<f64>,
) -> Option<Bandaged> {
    if !rri.module("bandaging") {
        return None;
    }
    let st = stack.unwrap_or(1.0);
    if !held {
        return Some(Bandaged { healed: 0.0, stack_after: st, health_after: health.unwrap_or(0.0) });
    }
    let heal = super::rri::bandage_heal(medical, max_health.unwrap_or(0.0));
    let stack_after = match (in_collection, st > 1.0) {
        (false, _) => st,
        (true, true) => st - 1.0,
        (true, false) => 0.0,
    };
    let top = max_health.or(health).unwrap_or(0.0);
    Some(Bandaged { healed: heal, stack_after, health_after: top.min(health.unwrap_or(0.0) + heal) })
}
