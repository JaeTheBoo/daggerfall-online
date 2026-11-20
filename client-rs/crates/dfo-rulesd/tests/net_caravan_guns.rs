//! src/net/caravanVisitLink.js's reads and src/characters/thunderlockIds.js against the JS:
//! conformance/fixtures/rulesd/net_caravan_guns.json.

mod common;

use dfo_rulesd::characters::thunderlock_ids as t;
use dfo_rulesd::net::caravan_visit_link as c;
use serde_json::{json, Value};

#[test]
fn caravan_and_guns() {
    common::check("net_caravan_guns.json", 100, |name, args| match name {
        "caravanStands" => {
            let at: Option<Vec<f64>> = args[1].as_array().map(|a| a.iter().map(common::f).collect());
            json!(c::caravan_stands(&args[0], at.as_deref()))
        }
        "caravanRecordOf" => c::caravan_record_of(&args[0]),
        "isGunTemplate" => json!(t::is_gun_template(args[0].as_f64())),
        "orbArchiveFor" => json!(t::orb_archive_for(args[0].as_f64())),
        "consts" => json!([
            t::THUNDERLOCK_TEMPLATE,
            t::PELLET_TEMPLATE,
            t::PISTOLET_TEMPLATE,
            t::THUNDERLOCK_ARCHIVE,
            t::PELLET_ARCHIVE,
            t::PISTOLET_ARCHIVE,
            t::PISTOLET_SPAN.0,
            t::PISTOLET_SPAN.1,
            t::ORB_ARCHIVE,
            t::ORB_RECORD,
            t::ORB_SCALE
        ]),
        _ => Value::String(format!("unported {name}")),
    });
}
