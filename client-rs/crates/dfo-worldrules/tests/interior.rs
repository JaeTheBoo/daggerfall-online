//! A building's room keys and the container rules against the JS: conformance/fixtures/wrules/interior.json.

mod common;

use common::{check, f, num, tagged};
use dfo_worldrules::interior as i;
use serde_json::{json, Value};

/// A JS number argument (tagged ones included); none for anything that is not a number.
fn jsnum(v: &Value) -> Option<f64> {
    tagged(v).or_else(|| v.as_f64())
}

fn key_of(it: &Value) -> Option<String> {
    it["k"].as_str().map(str::to_string)
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array().map_or(Vec::new(), |a| a.iter().filter_map(|s| s.as_str().map(str::to_string)).collect())
}

#[test]
fn interior_matches_js() {
    check("interior.json", 860, |name, a| match name {
        "interiorLocationKey" => json!(i::interior_location_key(f(&a[0]), f(&a[1]), a[2].as_str())),
        "layoutRoomKey" => num(i::layout_room_key(f(&a[0]), a[1].as_str())),
        "interiorLootKeyOf" => json!(a[0].as_str().and_then(i::interior_loot_key_of)),
        "withoutCarried" => {
            let items = a[0].as_array().unwrap();
            let carried = (!a[1].is_null()).then(|| i::Carried {
                keys: strings(&a[1]["keys"]),
                stowed: strings(&a[1]["stowed"]),
                key_of: &key_of,
            });
            json!(i::without_carried(items, carried.as_ref(), a[2].as_bool().unwrap()))
        }
        "applyShelfDay" => {
            let (d, today, own) = (jsnum(&a[0]), jsnum(&a[1]), jsnum(&a[2]));
            if i::record_day_lands(d, today) {
                json!({ "landed": 1, "day": num(i::landed_stocked_date(own, d.unwrap())) })
            } else {
                json!({ "landed": 0, "day": own.map_or(Value::Null, num) })
            }
        }
        "recordDay" => num(i::record_day(jsnum(&a[0]))),
        "isSeat" => json!(i::is_seat(a[0].as_str(), a[1].as_str())),
        "hostWord" => json!(i::host_word(a[0].as_str(), a[1].as_str())),
        "stateWordCount" => json!(i::state_word_count(a[0].as_u64().unwrap() as usize)),
        "claimWordCount" => {
            json!(i::claim_word_count(a[0].as_u64().unwrap() as usize, a[1].as_u64().unwrap() as usize))
        }
        "lootListFits" => json!(i::loot_list_fits(a[0].as_u64().unwrap() as usize)),
        "roomConsts" => json!([
            i::LOOT_LIST_MAX,
            num(i::ROOM_PUT_RESAY_MS),
            i::ROOM_CLAIMS_MAX,
            i::ROOM_ANSWERS_KEPT,
            num(i::birth_cross_ms())
        ]),
        _ => panic!("unknown case {name}"),
    });
}

#[test]
fn the_cupboard_law_s_own_decisions() {
    assert!(i::is_seat(None, Some("me")));
    assert!(i::is_seat(Some("me"), Some("me")));
    assert!(!i::is_seat(Some("you"), Some("me")));
    assert!(!i::is_seat(Some("you"), None));
    assert!(i::host_word(None, Some("seat")));
    assert!(i::host_word(Some("seat"), Some("seat")));
    assert!(!i::host_word(Some("peer"), Some("seat")));
    assert!(!i::host_word(Some("peer"), None));
    assert_eq!(i::state_word_count(0), 1);
    assert_eq!(i::state_word_count(32), 1);
    assert_eq!(i::state_word_count(33), 2);
    assert_eq!(i::claim_word_count(0, 0), 0);
    assert_eq!(i::claim_word_count(1, 40), 2);
    assert_eq!(i::claim_word_count(64, 3), 2);
}
