//! `src/systems/createItem.js` (with its rows, src/systems/createItemRows.js): the Create Item spell - the picker's rows, the
//! temporary piece it mints and its lifetime, and which conjured pieces have expired. CLIENT-DECIDES: offline the
//! client mints the conjured piece into its own pack.
//!
//! Full paths of the JS this module ports: `src/systems/item/armorVariant.js`.

use dfo_items::inventory::{is_summoned, ARROW_TEMPLATE};
use dfo_items::item::Item;
use dfo_loot::generate::Gen;
use serde_json::Value;

/// How a row mints its piece.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RowKind {
    Armor,
    Weapon,
    Robes,
}

/// One row of the picker: its English label, its kind, template and material.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CreateRow {
    pub label: &'static str,
    pub kind: RowKind,
    pub template_index: i64,
    pub material: f64,
}

const LEATHER: f64 = 0x0000 as f64;
const CHAIN: f64 = 0x0100 as f64;
const STEEL: f64 = 0x0201 as f64;
/// WeaponMaterialTypes.Steel: the weapons' enum, not the armour's.
const WEAPON_STEEL: f64 = 1.0;
pub const MENS_PLAIN_ROBES: i64 = 163;
pub const WOMENS_PLAIN_ROBES: i64 = 200;
/// `DYE_COLORS.Blue`, the clothing ctor's default dye.
const DYE_BLUE: f64 = 0.0;

const fn a(label: &'static str, t: i64, m: f64) -> CreateRow {
    CreateRow { label, kind: RowKind::Armor, template_index: t, material: m }
}
const fn w(label: &'static str, t: i64) -> CreateRow {
    CreateRow { label, kind: RowKind::Weapon, template_index: t, material: WEAPON_STEEL }
}

/// `CREATE_ITEM_ROWS`: CreateItemSelection in order (the picker's order, and what the remembered index points into).
pub const CREATE_ITEM_ROWS: [CreateRow; 29] = [
    a("Leather Cuirass", 102, LEATHER),
    a("Leather Gauntlets", 103, LEATHER),
    a("Leather Greaves", 104, LEATHER),
    a("Leather Left Pauldron", 105, LEATHER),
    a("Leather Right Pauldron", 106, LEATHER),
    a("Leather Helm", 107, LEATHER),
    a("Leather Boots", 108, LEATHER),
    a("Chain Cuirass", 102, CHAIN),
    a("Chain Gauntlets", 103, CHAIN),
    a("Chain Greaves", 104, CHAIN),
    a("Chain Left Pauldron", 105, CHAIN),
    a("Chain Right Pauldron", 106, CHAIN),
    a("Chain Helm", 107, CHAIN),
    a("Chain Boots", 108, CHAIN),
    a("Steel Cuirass", 102, STEEL),
    a("Steel Gauntlets", 103, STEEL),
    a("Steel Greaves", 104, STEEL),
    a("Steel Left Pauldron", 105, STEEL),
    a("Steel Right Pauldron", 106, STEEL),
    a("Steel Helm", 107, STEEL),
    a("Steel Boots", 108, STEEL),
    a("Steel Buckler", 109, STEEL),
    w("Steel Dagger", 113),
    w("Steel Longsword", 120),
    w("Steel Staff", 115),
    w("Short Bow", 129),
    w("Arrows", ARROW_TEMPLATE),
    w("Steel Battle Axe", 127),
    CreateRow { label: "Robes", kind: RowKind::Robes, template_index: -1, material: 0.0 },
];

/// The picker's remembered row (`lastCreateItemIndex`): one for the whole run, shared by every host.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LastCreateItem(pub i32);
impl LastCreateItem {
    /// `setLastCreateItemIndex(i)`: `i | 0`.
    pub fn set(&mut self, i: f64) {
        self.0 = crate::js::to_int32(i);
    }
}

/// `createItemLabels()` in English: the rows' labels.
pub fn create_item_labels() -> Vec<&'static str> {
    CREATE_ITEM_ROWS.iter().map(|r| r.label).collect()
}

/// src/systems/item/armorVariant.js randomizeArmorVariant: a variant of the armour template in the material, drawn on `rolls`.
fn randomize_armor_variant(gen: &Gen, t: i64, m: f64, rolls: &mut dyn FnMut() -> f64) -> f64 {
    let mut range = |lo: f64, hi: f64| lo + (rolls() * (hi - lo)).floor();
    let plate = m >= 0x0200 as f64;
    match t {
        102 if plate => range(1.0, 4.0),
        104 if m == LEATHER => range(0.0, 2.0),
        104 if plate => range(2.0, 6.0),
        105 | 106 if plate => range(1.0, 4.0),
        108 if plate => range(1.0, 3.0),
        107 => range(0.0, gen.rules.book.by_index(107.0).and_then(|t| t.variants).unwrap_or(0.0)),
        _ => 0.0,
    }
}

/// `createTempItem(index, { gender, nowMinutes, rounds, rolls })`: the conjured piece, its lifetime stamped
/// (`nowMinutes + rounds`); None for an index outside the table.
pub fn create_temp_item(
    gen: &Gen,
    index: f64,
    female: bool,
    now_minutes: f64,
    rounds: f64,
    rolls: &mut dyn FnMut() -> f64,
) -> Option<Item> {
    let row = (index >= 0.0 && index.fract() == 0.0).then(|| CREATE_ITEM_ROWS.get(index as usize)).flatten()?;
    let mut item = match row.kind {
        RowKind::Armor => {
            let mut it = Item::new("Armor", row.template_index);
            it.set_num("material", row.material);
            it.set_num("variant", randomize_armor_variant(gen, row.template_index, row.material, rolls));
            let mut it = gen.set_item_fields(&it);
            gen.rules.mint_condition(&mut it);
            it
        }
        RowKind::Weapon => {
            let mut it = gen.create_weapon(row.template_index, row.material, rolls);
            let v = gen.rules.item_base_value(&it);
            it.set_num("value", v);
            it
        }
        RowKind::Robes => {
            let t = if female { WOMENS_PLAIN_ROBES } else { MENS_PLAIN_ROBES };
            let tpl = gen.rules.book.by_index(t as f64);
            let variants = tpl.and_then(|t| t.variants).unwrap_or(0.0);
            let mut it = Item::new(if female { "WomensClothing" } else { "MensClothing" }, t);
            it.set_num("variant", (rolls() * variants).floor());
            it.set_num("dye", DYE_BLUE);
            it.set("name", tpl.and_then(|t| t.name.clone()).map_or(Value::Null, Value::from));
            gen.rules.mint_condition(&mut it);
            let v = gen.rules.item_base_value(&it);
            it.set_num("value", v);
            it
        }
    };
    item.set_num("timeForItemToDisappear", now_minutes + rounds);
    Some(item)
}

/// `grantCreatedItem(entity, index, opts)`: minted and added to the pack by the ordinary stacking add. Answers the
/// piece made.
pub fn grant_created_item(
    gen: &Gen,
    items: &mut Vec<Item>,
    index: f64,
    female: bool,
    now_minutes: f64,
    rounds: f64,
    rolls: &mut dyn FnMut() -> f64,
) -> Option<Item> {
    let item = create_temp_item(gen, index, female, now_minutes, rounds, rolls)?;
    gen.rules.add_item(items, item.clone(), false);
    Some(item)
}

/// `removeExpiredItems(entity, nowMinutes)`'s choice: the pack's indexes of the conjured pieces past their time. The
/// caller unequips each (src/systems/equip.js unequipSlot restores the armour table) and removes it.
pub fn expired_items(items: &[Item], now_minutes: f64) -> Vec<usize> {
    items
        .iter()
        .enumerate()
        .filter(|(_, it)| is_summoned(it) && it.num("timeForItemToDisappear").is_some_and(|t| t < now_minutes))
        .map(|(i, _)| i)
        .collect()
}

/// Internal_Strings "cannotRemoveItem": a summoned piece cannot leave the pack.
pub const CANNOT_REMOVE_ITEM_TEXT: &str = "You cannot remove this item.";
