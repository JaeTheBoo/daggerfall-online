//! The law book's page half and the lone sleep's pure part against the JS: conformance/fixtures/rulesc/net_realm_f.json.

mod common;
mod netkit;

use dfo_rulesc::net::lone_sleep::{self as ls, LoneState};
use dfo_rulesc::net::realm::law_book as lb;
use netkit::{a, b, f};
use serde_json::{json, Value};

#[test]
fn realm_f() {
    common::check("net_realm_f.json", 1500, |name, args| {
        let args = &netkit::untag(args);
        match name {
            "consts" => json!({
                "law": [lb::LAW_CRIMES, lb::TRIED_CRIMES, lb::LAW_MAPS],
                "lone": [ls::LONE_RELAY_MIN, ls::LONE_POSE_MS, ls::LONE_HOLD_MS, ls::LONE_FIGHT_KEYS, ls::LONE_HOLD, ls::LONE_SAY, ls::LONE_GO],
            }),
            "lawBookOf" => json!(lb::law_book_of(a(args, 0))),
            "lawMapsOk" => json!(lb::law_maps_ok(a(args, 0))),
            "lawMapOf" => json!(lb::law_map_of(a(args, 0))),
            "lawSeatOk" => json!(lb::law_seat_ok(a(args, 0))),
            "lawCrimeOk" => json!(lb::law_crime_ok(a(args, 0))),
            "loneSupported" => json!(ls::lone_supported(a(args, 0))),
            "aloneNow" => json!(ls::alone_now(b(args, 0), f(args, 1), f(args, 2), b(args, 3), b(args, 4))),
            "loneNow" => {
                let l = &args[0];
                let t = |k: &str| l[k].as_bool().unwrap_or(false);
                json!(ls::lone_now(&LoneState {
                    alone: t("alone"),
                    ok: t("ok"),
                    presence: t("presence"),
                    cell: t("cell"),
                    open: t("open"),
                    zone: t("zone"),
                    now: common::f(&l["now"]),
                    hold_until: common::f(&l["holdUntil"]),
                }))
            }
            "fightMoved" => json!(ls::fight_moved(a(args, 0), a(args, 1))),
            _ => Value::String(format!("unported {name}")),
        }
    });
}
