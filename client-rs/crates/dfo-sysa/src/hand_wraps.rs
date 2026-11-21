//! `src/systems/handWraps.js`: a weapon for the fists. Worn in a hand it fights as the bare hands do; what it adds is what
//! it carries, an enchantment and the loot ladder's lines. Cloth, so every mint is material 0.

use dfo_items::item::Item;
use dfo_loot::generate::Gen;
use serde_json::{json, Value};

/// `src/characters/handWrapsIds.js` HAND_WRAPS_TEMPLATE.
pub const HAND_WRAPS_TEMPLATE: i64 = 563;

/// `HAND_WRAPS_TEMPLATES`: the row in DFU's ItemTemplates.txt columns.
pub fn hand_wraps_templates() -> Value {
    json!([{
        "index": HAND_WRAPS_TEMPLATE, "name": "Hand Wraps", "baseWeight": 0.5, "hitPoints": 400, "basePrice": 30,
        "enchantmentPoints": 400, "rarity": 3, "drawOrderOrEffect": 100, "isBluntWeapon": false, "isOneHanded": true,
        "worldTextureArchive": 254, "worldTextureRecord": 41, "playerTextureArchive": 0, "playerTextureRecord": 0
    }])
}

/// The template's lore line.
pub const HAND_WRAPS_LORE: &str =
    "Strips of linen bound over the knuckles. They add nothing to a punch, but they hold an enchantment as a blade does.";

/// `isHandWraps(item)`.
pub fn is_hand_wraps(item: &Value) -> bool {
    item.get("templateIndex").and_then(Value::as_f64) == Some(HAND_WRAPS_TEMPLATE as f64)
}

/// `createHandWraps()`: cloth, material 0, its name and value set and its condition minted.
pub fn create_hand_wraps(gen: &Gen) -> Item {
    let mut it = Item::new("Weapons", HAND_WRAPS_TEMPLATE);
    for k in ["material", "flags", "variant", "message"] {
        it.set_num(k, 0.0);
    }
    it.set_num("stackCount", 1.0);
    let mut it = gen.set_item_fields(&it);
    gen.rules.mint_condition(&mut it);
    it
}
