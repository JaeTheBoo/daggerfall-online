//! The net files' page-side rules against the JS: conformance/fixtures/rulesf/a_net.json.

mod common;

use dfo_rulesf::net::{
    gs_bash_law, gs_place_uses, gs_trip_law, gs_wear, legal_law, maul_proof, private_interior, sea, watch_receipt,
};
use serde_json::{json, Value};

fn pair(v: &Value) -> [f64; 2] {
    [common::f(&v[0]), common::f(&v[1])]
}

fn line(v: &Value) -> Vec<[f64; 2]> {
    v.as_array().unwrap().iter().map(pair).collect()
}

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}

#[test]
fn net_matches_js() {
    common::check("a_net.json", 300, |name, a| match name {
        "watchConsts" => {
            json!([watch_receipt::WATCH_RECEIPT_V, watch_receipt::WATCH_TICK_MS, watch_receipt::WATCH_MOVED_MS])
        }
        "watchDue" => json!(watch_receipt::watch_due(common::f(&a[0]), common::f(&a[1]), common::f(&a[2]))),
        "maulKind" => json!(maul_proof::MAUL_COLOSSUS_KIND),
        "colossusKillTag" => json!(maul_proof::colossus_kill_tag(common::f(&a[0]), common::f(&a[1]))),
        "colossusOfKillTag" => {
            maul_proof::colossus_of_kill_tag(s(&a[0])).map_or(Value::Null, |(px, py)| json!({"px": px, "py": py}))
        }
        "readGsKit" => gs_wear::read_gs_kit(&a[0]).map_or(Value::Null, |k| {
            json!(k.into_iter().map(|(id, items)| json!({"id": id, "items": items})).collect::<Vec<_>>())
        }),
        "tripConsts" => json!([gs_trip_law::TRIP_AHEAD_M, gs_trip_law::JOURNEY_LANE_M]),
        "foeFloorOf" => json!(gs_trip_law::foe_floor_of(common::f(&a[0]), a[1] == json!(true))),
        "offLineM" => common::num(gs_trip_law::off_line_m(pair(&a[0]), &line(&a[1]))),
        "lineHeading" => json!(gs_trip_law::line_heading(pair(&a[0]), &line(&a[1]))),
        "legal" => json!([
            legal_law::TERMS_VERSION,
            legal_law::PRIVACY_VERSION,
            legal_law::TERMS_URL,
            legal_law::PRIVACY_URL,
            {"terms": legal_law::ACCEPTED.0, "privacy": legal_law::ACCEPTED.1}
        ]),
        "legalVersionOk" => json!(legal_law::legal_version_ok(s(&a[0]))),
        "bashConsts" => json!([gs_bash_law::BASH_NOTICE_CHANCE, gs_bash_law::BASH_LOCK_BASE]),
        "bashRolled" => {
            let mut rolls = a[3].as_array().unwrap().iter().map(common::f);
            let (open, crime) =
                gs_bash_law::bash_rolled(common::f(&a[0]), a[1] == json!(true), a[2] == json!(true), &mut || {
                    rolls.next().unwrap()
                });
            json!({"open": open, "crime": crime})
        }
        "isPlaceCode" => json!(a[0].as_f64().is_some_and(gs_place_uses::is_place_code)),
        "caravanRoomOf" => json!(private_interior::caravan_room_of(s(&a[0]))),
        "privateInteriorPrefix" => json!(private_interior::private_interior_prefix(s(&a[0]), s(&a[1]))),
        "privateInteriorRoom" => {
            json!(private_interior::private_interior_room(s(&a[0]), common::f(&a[1]), common::f(&a[2])))
        }
        "privateBoatRoom" => json!(private_interior::private_boat_room(s(&a[0]), common::f(&a[1]))),
        "privateInteriorMatches" => {
            json!(private_interior::private_interior_matches(s(&a[0]), common::f(&a[1]), common::f(&a[2])))
        }
        "seaPrizeTook" => json!(sea::sea_prize_law::sea_prize_took(a[0].as_array().unwrap())),
        _ => panic!("unknown case {name}"),
    });
}
