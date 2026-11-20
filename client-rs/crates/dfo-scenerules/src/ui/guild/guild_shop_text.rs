//! The guild shop's words (`src/ui/guild/guildShopText.js`): each ware's name and look, a kind's name, who pays, and
//! what the guild's stock holds.

use serde_json::{json, Value};

use crate::js::t;

/// `guildWareName(key)`.
pub fn guild_ware_name(key: &str) -> String {
    let (k, en) = match key {
        "insigniaarmlet" => ("insigniaarmlet", "Insignia Armlet"),
        "guildcrest" => ("guildcrest", "Guild Crest"),
        "guildsails" => ("guildsails", "Guild Sailcloth"),
        "banker" => ("banker", "Guild Banker"),
        "standard" => ("standard", "Heraldic Standard"),
        "crestplaque" => ("crestplaque", "Crest Plaque"),
        "throne" => ("throne", "Guildmaster's Seat"),
        "wartable" => ("wartable", "War Table"),
        "weaponrack" => ("weaponrack", "Weapon Rack"),
        "brazier" => ("brazier", "Guild Brazier"),
        _ => ("unknown", "a ware"),
    };
    t(&format!("guild.shop.ware.{k}"), en, &json!({}))
}

/// `guildWareLook(key)`: what the ware is; empty for an unknown key.
pub fn guild_ware_look(key: &str) -> String {
    let en = match key {
        "insigniaarmlet" => {
            "Your guild's arms on a gilded band round one upper arm. An Aura Armory piece for the arms slot."
        }
        "guildcrest" => "Your guild's arms in your portrait, where other players see your face.",
        "guildsails" => "Patterned sails for every ship on your account, with your guild's arms on them.",
        "banker" => "A banker's counter for the hall. Members press it to open the guild vault.",
        "standard" => "A tall pole with the guild's banner, for the hall.",
        "crestplaque" => "The guild's arms on a wooden shield for the hall's wall.",
        "throne" => "A high-backed seat with the guild's arms on its back. One to a guild.",
        "wartable" => "A long table with a map of Tamriel and markers on it.",
        "weaponrack" => "A rack of swords and spears under the guild's arms.",
        "brazier" => "An iron brazier that burns and lights the hall.",
        _ => return String::new(),
    };
    t(&format!("guild.shop.look.{key}"), en, &json!({}))
}

/// `guildShopKindName(kind)`: empty for an unknown kind.
pub fn guild_shop_kind_name(kind: &str) -> String {
    let en = match kind {
        "armory" => "Aura Armory",
        "icon" => "Portrait",
        "sails" => "Ships",
        "furniture" => "Hall furniture",
        _ => return String::new(),
    };
    t(&format!("guild.shop.kind.{kind}"), en, &json!({}))
}

/// `guildWarePayerText(payer)`: the guild's treasury, else the player's own silver.
pub fn guild_ware_payer_text(payer: &str) -> String {
    if payer == "guild" {
        t("guild.shop.payer.guild", "From the silver treasury", &json!({}))
    } else {
        t("guild.shop.payer.account", "From your own silver", &json!({}))
    }
}

/// `guildStockText(entry, left)`: how many of a ware the guild still has to set down (Infinity where unread).
/// `entry` is the furniture entry; its `guild` names the ware.
pub fn guild_stock_text(entry: &Value, left: f64) -> String {
    if left == f64::INFINITY {
        t("guild.shop.stock.unread", "From the guild's stock", &json!({}))
    } else if left > 0.0 {
        t("guild.shop.stock.left", "From the guild's stock: {n} left", &json!({ "n": left }))
    } else {
        let name = guild_ware_name(entry.get("guild").and_then(Value::as_str).unwrap_or(""));
        t(
            "guild.shop.stock.none",
            "Every {name} the guild owns is set down. Buy another on the guild's Shop page.",
            &json!({ "name": name }),
        )
    }
}
