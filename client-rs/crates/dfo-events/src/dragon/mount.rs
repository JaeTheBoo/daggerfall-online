//! The tamed dragon as a pack item (`src/systems/dragon/dragonMount.js`): its template row, its item, and the tests the
//! pack, the stable and the item law ask of one. Registering the row with the item tables is the host's.

use serde_json::{json, Value};

pub const DRAGON_MOUNT_TEMPLATE: f64 = 1820.0;
pub const DRAGON_MOUNT_GROUP: &str = "Transportation";
pub const DRAGON_MOUNT_ONLINE: bool = true;
/// The dragon's archive (`src/characters/dwarvenDragonId.js`): the brass, and the Aetherbright's.
pub const DWARVEN_DRAGON_ARCHIVE: f64 = 1800.0;
pub const AETHERBRIGHT_ARCHIVE: f64 = 1801.0;
/// Its pack picture: the dragon's idle front.
pub const DRAGON_MOUNT_ICON: [f64; 2] = [DWARVEN_DRAGON_ARCHIVE, 15.0];

/// `DRAGON_ID_RE`: `dg` and sixteen hex digits.
pub fn dragon_id_ok(id: &str) -> bool {
    id.len() == 18
        && id.starts_with("dg")
        && id.bytes().skip(2).all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// `dragonArchiveOf`: 1 the Aetherbright, anything else the brass.
pub fn dragon_archive_of(look: f64) -> f64 {
    if look == 1.0 {
        AETHERBRIGHT_ARCHIVE
    } else {
        DWARVEN_DRAGON_ARCHIVE
    }
}

/// `DRAGON_MOUNT_ROW`: its template row.
pub fn dragon_mount_row() -> Value {
    json!({
        "index": DRAGON_MOUNT_TEMPLATE, "name": "Dwarven Dragon", "baseWeight": 0, "hitPoints": 100,
        "capacityOrTarget": 0, "basePrice": 0, "enchantmentPoints": 0, "rarity": 20, "variants": 0,
        "drawOrderOrEffect": 0, "isBluntWeapon": false, "isLiquid": false, "isOneHanded": false,
        "isIngredient": false, "worldTextureArchive": DRAGON_MOUNT_ICON[0], "worldTextureRecord": DRAGON_MOUNT_ICON[1],
        "playerTextureArchive": 0, "playerTextureRecord": 0, "stackable": false, "hasNoEncumbrance": true,
        "isNotRepairable": true, "bound": true, "packOnly": true,
    })
}

/// `newDragonMount`: the tamed dragon `{ id, look }` as the pack holds it.
pub fn new_dragon_mount(id: &str, look: f64) -> Value {
    let mut v = json!({ "group": DRAGON_MOUNT_GROUP, "templateIndex": DRAGON_MOUNT_TEMPLATE, "dragonId": id });
    if look == 1.0 {
        v["dragonLook"] = json!(1);
    }
    v
}
/// `isDragonMount`.
pub fn is_dragon_mount(it: &Value) -> bool {
    it.get("templateIndex").and_then(Value::as_f64) == Some(DRAGON_MOUNT_TEMPLATE)
}
/// `dragonMountOf`: the first dragon in a list.
pub fn dragon_mount_of(items: &[Value]) -> Option<&Value> {
    items.iter().find(|it| is_dragon_mount(it))
}
/// `hasDragon`.
pub fn has_dragon(items: &[Value]) -> bool {
    dragon_mount_of(items).is_some()
}
fn dragon_id(it: &Value) -> Option<&str> {
    it.get("dragonId").and_then(Value::as_str).filter(|id| dragon_id_ok(id))
}
/// `dragonSeedOf`: its tame id's last four hex digits, 1..65535; 0 for anything else.
pub fn dragon_seed_of(it: &Value) -> f64 {
    match dragon_id(it).filter(|_| is_dragon_mount(it)) {
        Some(id) => f64::from(u32::from_str_radix(&id[id.len() - 4..], 16).unwrap_or(0)).max(1.0),
        None => 0.0,
    }
}
/// `dragonLookOfItem`: 1 the Aetherbright, else the brass.
pub fn dragon_look_of_item(it: &Value) -> f64 {
    if it.get("dragonLook").and_then(Value::as_f64) == Some(1.0) {
        1.0
    } else {
        0.0
    }
}
/// The item's own picture: its look's archive, the icon's record.
pub fn dragon_mount_image(it: &Value) -> (f64, f64) {
    (dragon_archive_of(dragon_look_of_item(it)), DRAGON_MOUNT_ICON[1])
}
/// `dragonMountWellFormed`: its own template, a tame's id, and no look but the Aetherbright's.
pub fn dragon_mount_well_formed(it: &Value) -> bool {
    is_dragon_mount(it) && dragon_id(it).is_some() && it.get("dragonLook").is_none_or(|l| l.as_f64() == Some(1.0))
}
