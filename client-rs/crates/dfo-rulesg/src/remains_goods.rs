//! What a fallen diver carried (`// src/scenes/livingWorld/remainsGoods.js`): their class's loot table at their level,
//! a weapon and a piece of armour, their purse and their keepsake, on dice seeded by their key so the same goods are
//! laid each time.
//!
//! Display and wiring stay the host's: the corpse picture and the class's loot key (travellerSprites.js classLookOf,
//! dfo-mobiles) and the dungeon's laying. [`remains_served_goods`] lays the home's served roll (site_served).
//!
//! CLIENT-DECIDES: src/scenes/livingWorld/remainsGoods.js:31 `own`: the page rolls the remains' goods on its own dice.
//! Under a character's home the home's roll is served first (siteServed.js); elsewhere the server would roll them
//! from the resident and the key.

use serde_json::{json, Value};

use dfo_items::Item;
use dfo_loot::generate::{Gen, LootOpts, Who};
use dfo_society::lw_keepsake::mint_keepsake;
use dfo_society::lw_seed::{lw_rng, text_seed};

/// The goods' dice salt ('good').
pub const GOODS_SALT: u32 = 0x676f_6f64;

/// A fallen resident as the goods read them.
#[derive(Clone, Debug, PartialEq)]
pub struct FallenResident {
    pub id: String,
    pub name: String,
    pub cls: i64,
    pub level: f64,
    pub female: bool,
    pub town: f64,
    pub home: Option<f64>,
}

/// The level the goods are rolled at (`Math.max(1, res.level | 0)`).
pub fn remains_level(level: f64) -> f64 {
    dfo_motor::jsmath::max(1.0, f64::from(dfo_js::to_int32(level)))
}

/// What a fallen resident carried (`own`). `loot_table_key` their class look's loot key (None: '-').
pub fn remains_goods(gen: &Gen, res: &FallenResident, loot_table_key: Option<&str>, key: &str) -> Vec<Item> {
    let level = remains_level(res.level);
    let mut rng = lw_rng(&[f64::from(text_seed(key)), f64::from(GOODS_SALT)]);
    let mut rolls = || rng.next_f64();
    let table = gen.enemy_loot_table_key(res.cls, loot_table_key.unwrap_or("-"));
    let mut items = gen.generate_items(&table, Who { level, female: res.female }, &mut rolls, LootOpts::default());
    let weapon = gen.create_random_weapon(level, &mut rolls);
    let armor = gen.create_random_armor(level, &mut rolls);
    for raw in [weapon, armor] {
        if !gen.rules.is_ammunition(&raw) {
            let mut it = gen.set_item_fields(&raw);
            gen.rules.mint_condition(&mut it);
            items.push(it);
        }
    }
    items.push(gen.gold_stack(5.0 + (rolls() * 20.0 * level).floor()));
    items.push(keepsake_item(gen, res));
    items
}

/// What a fallen resident's remains lay (`livingRemainsLay`'s `remainsServed(res, key, () => own(...))`): under a
/// character's home the home's roll, else [`remains_goods`].
pub fn remains_served_goods(
    gen: &Gen,
    home: crate::site_served::SpoilHome,
    res: &FallenResident,
    loot_table_key: Option<&str>,
    key: &str,
) -> crate::site_served::SiteLay {
    let terms = crate::site_served::RemainsResident {
        id: Some(&res.id),
        name: Some(&res.name),
        cls: res.cls as f64,
        female: res.female,
        town: res.town,
        home: res.home,
    };
    crate::site_served::remains_served(gen, home, &terms, key, || {
        remains_goods(gen, res, loot_table_key, key).iter().map(Item::to_value).collect()
    })
}

/// A fallen resident's keepsake as an item (keepsake.js mintKeepsake).
fn keepsake_item(gen: &Gen, res: &FallenResident) -> Item {
    let k = mint_keepsake(&res.id, &res.name, res.town, res.home);
    let mut base = Item(serde_json::Map::new());
    for (f, v) in [
        ("group", json!(k.group)),
        ("templateIndex", json!(k.template_index)),
        ("material", json!(0)),
        ("flags", json!(0)),
        ("variant", json!(0)),
        ("message", json!(0)),
        ("stackCount", json!(1)),
    ] {
        base.set(f, v);
    }
    let mut it = gen.set_item_fields(&base);
    gen.rules.mint_condition(&mut it);
    it.set("name", Value::String(k.name));
    let l = k.living_keepsake;
    it.set("livingKeepsake", json!({ "id": l.id, "name": l.name, "town": l.town, "home": l.home }));
    it
}
