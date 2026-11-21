//! The watch's ask in a town raid against the JS (conformance/dfo-rulesu/b_raid.mjs).
mod common;

use common::check;
use dfo_items::js::truthy;
use dfo_powers::forms::{Curse, FormsEntity, LycanthropyCurse};
use serde_json::{json, Value};

use dfo_rulesu::raid_watch::raid_defenders_allowed;

/// The entity as liveLycanthropy reads its effects: the first lycanthropy override not ended.
fn entity(e: &Value) -> FormsEntity {
    let live = e.get("activeEffects").and_then(Value::as_array).and_then(|fx| {
        fx.iter().find(|a| a["kind"] == "racialOverride" && a["racial"] == "lycanthropy" && !truthy(a.get("ended")))
    });
    FormsEntity {
        curse: live.map(|a| {
            Curse::Lycanthropy(LycanthropyCurse {
                is_transformed: truthy(a.get("isTransformed")),
                ..Default::default()
            })
        }),
        ..Default::default()
    }
}

#[test]
fn the_watch_asks_as_the_js() {
    check("b_raid.json", 70, |name, a| match name {
        "defendersAllowed" => json!(raid_defenders_allowed(truthy(a[0].get("crimeCommitted")), &entity(&a[0]))),
        _ => panic!("unknown case {name}"),
    });
}
