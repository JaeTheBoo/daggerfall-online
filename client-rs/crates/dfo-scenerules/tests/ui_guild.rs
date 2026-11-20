//! The guild windows' words against the JS: conformance/fixtures/scenerules/ui_guild.json.

mod common;

use common::{check, f};
use dfo_scenerules::ui::guild::guild_request_nodes::{guild_asked_text, guild_send_why};
use dfo_scenerules::ui::guild::guild_shop_text::*;
use serde_json::json;

#[test]
fn ui_guild_matches_js() {
    check("ui_guild.json", 35, |name, a| match name {
        "ware" => json!([guild_ware_name(a[0].as_str().unwrap()), guild_ware_look(a[0].as_str().unwrap())]),
        "kind" => json!(guild_shop_kind_name(a[0].as_str().unwrap())),
        "payer" => json!(guild_ware_payer_text(a[0].as_str().unwrap())),
        "stock" => json!(guild_stock_text(&a[0], f(&a[1]))),
        "asked" => json!(guild_asked_text(f(&a[0]), f(&a[1]))),
        "sendWhy" => json!(guild_send_why(a[0].as_bool().unwrap(), a[1].as_str().unwrap(), f(&a[2]) as usize)),
        _ => panic!("unknown case {name}"),
    });
}
