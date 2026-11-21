//! Mora's set's price on my spells, against the JS (conformance/dfo-rulesn/h_set_cast.mjs).
mod common;

use common::{check, f, num};
use dfo_items::sigils::SigilSession;
use dfo_items::{Item, ItemRules};
use dfo_rulesn::set_cast::set_cast_cost;
use dfo_tail::sigil::sets::awake_tiers;

#[test]
fn set_cast_cost_matches_js() {
    let rules = ItemRules::default();
    check("h_set_cast.json", 200, |_, a| {
        let slots: Vec<Option<Item>> = a[0]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s.as_str().map(|t| Item::from_value(&serde_json::from_str(t).unwrap()).unwrap()))
            .collect();
        let session = SigilSession { online: a[1] == true, renown: a[2].as_i64(), dueling: a[3] == true };
        let tiers = awake_tiers(&rules, &slots, a[4] == true, &session);
        num(set_cast_cost(tiers.as_ref(), f(&a[5])))
    });
}
