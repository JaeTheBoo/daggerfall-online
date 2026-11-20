//! What a room's key says, held to the JS: `conformance/net.rooms.mjs` asked the real predicates about keys of every
//! kind (fixtures/net/rooms.json), past the Bay's cells and near-misses included.

use dfo_net::rooms;
use serde_json::Value;
use std::path::PathBuf;

#[test]
fn room_keys_read_as_the_js_reads_them() {
    let p =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/net/rooms.json");
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run node conformance/run-all.mjs)", p.display()));
    let f: Value = serde_json::from_str(&text).expect("fixture is JSON");
    for a in f["answers"].as_array().unwrap() {
        let key = a["key"].as_str().unwrap();
        for (name, want) in a["is"].as_object().unwrap() {
            let pred = rooms::by_name(name).unwrap_or_else(|| panic!("no predicate {name}"));
            assert_eq!(pred(key), want.as_bool().unwrap(), "{name}({key:?})");
        }
        assert_eq!(
            rooms::bus_of(key).as_deref(),
            a["busOf"].as_str(),
            "busOf({key:?})"
        );
        assert_eq!(
            rooms::channel_of(key),
            a["channelOf"].as_str().unwrap(),
            "channelOf({key:?})"
        );
        assert_eq!(
            rooms::is_private_interior(key),
            a["privateInterior"].as_bool().unwrap(),
            "privateInteriorOf({key:?})"
        );
    }
    for u in f["relayUrls"].as_array().unwrap() {
        let url = u["url"].as_str().unwrap();
        assert_eq!(
            rooms::relay_url(url).as_deref(),
            u["out"].as_str(),
            "relayUrl({url:?})"
        );
    }
}
