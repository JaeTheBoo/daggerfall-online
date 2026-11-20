//! The player files' rules against the JS: conformance/fixtures/rulesf/a_player.json.

mod common;

use dfo_rulesf::player::{interaction_mode as im, move_scanner as ms, social_pick as sp};
use serde_json::{json, Value};

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}

#[test]
fn player_matches_js() {
    common::check("a_player.json", 30, |name, a| match name {
        "modes" => {
            let actions: serde_json::Map<String, Value> =
                im::MODE_ACTIONS.iter().map(|(k, v)| (k.to_string(), json!(v))).collect();
            json!([im::MODES, actions])
        }
        "interactionModeText" => json!(im::interaction_mode_text(s(&a[0]))),
        "nextInteractionMode" => json!(im::next_interaction_mode(s(&a[0]))),
        "modeSteps" => {
            let mut m = im::InteractionMode::default();
            json!(a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|st| match s(&st[0]) {
                    "get" => json!(m.get()),
                    "set" => json!(m.set(s(&st[1]))),
                    "ask" => json!(m.ask(s(&st[1]))),
                    "asks" => json!(m.asks(s(&st[1]))),
                    _ => json!(im::next_interaction_mode(m.get())),
                })
                .collect::<Vec<_>>())
        }
        "socialConsts" => json!([sp::SOCIAL_REACH, sp::PEER_KEY_PREFIX]),
        "openPeers" => {
            let peers = a[0].as_array().unwrap();
            let mates: Vec<Value> = a[1].as_array().cloned().unwrap_or_default();
            json!(sp::open_peers(peers, &|id| mates.contains(id)))
        }
        "peerIdOfKey" => json!(sp::peer_id_of_key(s(&a[0]))),
        "peerRayPick" => sp::peer_ray_pick(a[0].as_str(), a[1].as_f64().unwrap_or(f64::NAN), common::f(&a[2]))
            .map_or(Value::Null, |p| json!({"key": p.key, "distance": p.distance, "reach": p.reach})),
        "peerRelationText" => json!(sp::peer_relation_text(a[0].as_str(), a[1].as_str())),
        "scanner" => {
            assert_eq!(ms::head_hit_radius(2.0), 1.7);
            json!([ms::HEAD_HIT_RADIUS_FACTOR, ms::HEAD_PROBE_RANGE, ms::IN_FRONT_REACH])
        }
        _ => panic!("unknown case {name}"),
    });
}
