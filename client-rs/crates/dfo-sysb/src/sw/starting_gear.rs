//! The kit a new character sets out with: src/systems/startingGear.js (`assignStartingGear`'s DFU part,
//! `STARTING_WEAPON_BY_CLASS`, `STARTING_MATERIAL_BY_CLASS`, `STARTING_GOLD`).
//!
//! [`starting_kit`] answers the minted items in the order the JS adds them (each through dfo-loot's
//! `setItemFields` and the condition mint). The host then adds them to the pack, equips the shirt and the trousers
//! (the kit's first two clothes), runs the port's tail (`addSurvivalProvisions`: the survival kit or the campfire,
//! the wallet, the Portal Book, the lockpicks) and adds STARTING_GOLD to the purse. The rolls (the shirt's dye, the
//! trousers' cut, the arrows' stack) are the client's own: see the crate's CLIENT-DECIDES list.

use dfo_items::item::Item;
use dfo_loot::generate::{tables, Gen};
use serde_json::Value;

/// ItemHelper's StartingWeaponTypesByClass, in career order.
pub const STARTING_WEAPON_BY_CLASS: [i64; 18] =
    [116, 119, 119, 116, 124, 116, 116, 114, 119, 116, 116, 120, 115, 130, 127, 126, 118, 120];
/// StartingWeaponMaterialsByClass: 0 iron, 1 steel.
pub const STARTING_MATERIAL_BY_CLASS: [f64; 18] =
    [1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0];
/// The Archer's career index.
pub const ARCHER_CLASS_INDEX: usize = 13;
/// The Archer's arrows.
pub const ARCHER_ARROWS: f64 = 24.0;
/// The purse a new character sets out with.
pub const STARTING_GOLD: f64 = 100.0;

const SHORT_SHIRT_M: i64 = 165;
const CASUAL_PANTS_M: i64 = 151;
const SHORT_SHIRT_CLOSED_F: i64 = 206;
const CASUAL_PANTS_F: i64 = 190;
const SPELLBOOK: i64 = 132;
const TORCH: i64 = 247;
const CANDLE: i64 = 253;
const ARROW: i64 = 131;
const LONGSWORD: i64 = 120;
const BATTLE_AXE: i64 = 127;

/// Who sets out, and how.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KitAsk {
    /// `entity.gender === 'female'`.
    pub female: bool,
    /// The career index (CLASS00..17.CFG); clamped as `classIndex | 0` into the table.
    pub class_index: f64,
    /// A custom class: a plain iron longsword.
    pub is_custom: bool,
    /// The PlayerTorchFromItems setting: five torches and two candles.
    pub torches_from_items: bool,
}

/// `assignStartingGear`'s DFU part: the spellbook, the shirt and trousers, the class's weapon (the Archer's axe and
/// arrows), and the torches; minted, in the order the JS adds them.
pub fn starting_kit(gen: &Gen, ask: KitAsk, rolls: &mut dyn FnMut() -> f64) -> Vec<Item> {
    let mut out = Vec::new();
    let mut add = |it: Item| {
        let mut m = gen.set_item_fields(&it);
        gen.rules.mint_condition(&mut m);
        out.push(m);
    };
    add(Item::new("MiscItems", SPELLBOOK));
    let clothes = if ask.female { "WomensClothing" } else { "MensClothing" };
    let pants = if ask.female { CASUAL_PANTS_F } else { CASUAL_PANTS_M };
    let mut shirt = Item::new(clothes, if ask.female { SHORT_SHIRT_CLOSED_F } else { SHORT_SHIRT_M });
    shirt.set_num("variant", 0.0);
    let dyes = &tables().clothing_dyes;
    let dye = (rolls() * dyes.len() as f64).floor();
    shirt.set("dye", dyes.get(dye as usize).map_or(Value::Null, |d| crate::js::number(*d)));
    add(shirt);
    let variants = gen.rules.book.by_index(pants as f64).and_then(|t| t.variants).unwrap_or(1.0);
    let mut trousers = Item::new(clothes, pants);
    trousers.set_num("variant", (rolls() * variants).floor());
    add(trousers);
    if ask.is_custom {
        let mut w = Item::new("Weapons", LONGSWORD);
        w.set_num("material", 0.0);
        add(w);
    } else {
        let i = crate::js::to_int32(ask.class_index).clamp(0, STARTING_WEAPON_BY_CLASS.len() as i32 - 1) as usize;
        let mut w = Item::new("Weapons", STARTING_WEAPON_BY_CLASS[i]);
        w.set_num("material", STARTING_MATERIAL_BY_CLASS[i]);
        add(w);
        if i == ARCHER_CLASS_INDEX {
            let mut axe = Item::new("Weapons", BATTLE_AXE);
            axe.set_num("material", 1.0);
            add(axe);
            let mut arrows = gen.create_weapon(ARROW, 0.0, rolls);
            arrows.set_num("stackCount", ARCHER_ARROWS);
            add(arrows);
        }
    }
    if ask.torches_from_items {
        for _ in 0..5 {
            add(Item::new("UselessItems2", TORCH));
        }
        for _ in 0..2 {
            add(Item::new("UselessItems2", CANDLE));
        }
    }
    out
}
