//! The sheet music's template row (`src/systems/musicSheetRow.js`): a custom row after the port's own keepsakes,
//! drawn as DFU's parchment.

/// The sheet's template.
pub const MUSIC_SHEET_TEMPLATE: f64 = 1830.0;
/// Its group.
pub const MUSIC_SHEET_GROUP: &str = "UselessItems2";

/// `MUSIC_SHEET_ROW`, as the template table registers it.
pub fn music_sheet_row() -> serde_json::Value {
    serde_json::json!({
        "index": MUSIC_SHEET_TEMPLATE, "name": "Sheet music", "baseWeight": 0.1, "hitPoints": 100,
        "capacityOrTarget": 0, "basePrice": 25, "enchantmentPoints": 0, "rarity": 10, "variants": 0,
        "drawOrderOrEffect": 0, "isBluntWeapon": false, "isLiquid": false, "isOneHanded": false,
        "isIngredient": false, "worldTextureArchive": 209, "worldTextureRecord": 8, "playerTextureArchive": 0,
        "playerTextureRecord": 0, "stackable": false,
    })
}
