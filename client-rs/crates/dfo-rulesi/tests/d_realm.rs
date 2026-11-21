//! A character crossing into the realm against the JS (conformance/dfo-rulesi/d_realm.mjs).
mod common;

use common::{check, f};
use serde_json::{json, Value};

use dfo_rulesi::realm_level::{
    cross_deeds, cross_leveling, online_level_anchor, online_level_convert, realm_level_at_load, reclaim_customs_deeds,
};

#[test]
fn realm_conforms() {
    check("d_realm.json", 390, |name, a| {
        let mut s = a[0].clone();
        match name {
            "crossLeveling" => json!({ "r": cross_leveling(&mut s), "snap": s }),
            "convert" => json!({ "r": online_level_convert(&mut s), "snap": s }),
            "anchor" => {
                online_level_anchor(&mut s, f(&a[1]));
                json!({ "snap": s })
            }
            "atLoad" => json!({ "r": realm_level_at_load(&mut s, a[1].as_bool().unwrap()), "snap": s }),
            "crossDeeds" => json!({ "r": cross_deeds(&mut s), "snap": s }),
            "reclaim" => {
                let b = reclaim_customs_deeds(&mut s, &a[1]);
                json!({ "back": { "houses": b.houses, "ship": b.ship, "pieces": b.pieces }, "realm": s })
            }
            o => panic!("unknown case {o}: {}", Value::Null),
        }
    });
}
