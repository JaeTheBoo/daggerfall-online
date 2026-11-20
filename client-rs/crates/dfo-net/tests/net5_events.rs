//! The HUD's one-off events held to the JS: `conformance/net5/events.mjs` ran the chat log and the bubble's law, the
//! pickup cards, a claim's silver cards, the honour keys and the acquire watch over a pack (fixtures/net5/events).
//! NetWorld and `hud_events` are fed the same lines, takes, answers and packs and must word them the same.

use dfo_intent::{Event, LootArrival, Pickup, WorldSource};
use dfo_items::rri::Rri;
use dfo_items::{Item, ItemRules};
use dfo_loot::rarity::Ladder;
use dfo_net::hud_events::{self, AcquireWatch};
use dfo_net::intent::NetWorld;
use dfo_net::relay;
use serde_json::{json, Value};
use std::path::PathBuf;

fn fixture() -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/net5/events/events.json");
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run node conformance/run-all.mjs net5)", p.display()));
    serde_json::from_str(&text).expect("fixture is JSON")
}

fn item(v: &Value) -> Item {
    Item::from_value(v).expect("an item")
}

#[test]
fn a_line_said_by_somebody_else_stands_over_them() {
    let f = fixture();
    for b in f["bubbles"].as_array().unwrap() {
        let mut w = NetWorld::new();
        w.heard_relay(&relay::Event::Chat(b["relay"].clone()));
        let said: Vec<_> = w
            .drain_events()
            .into_iter()
            .filter_map(|e| match e {
                Event::Said { id, text } => Some((id, text)),
                _ => None,
            })
            .collect();
        let want = b["said"].as_str().map(|t| (b["relay"]["id"].as_str().unwrap().to_string(), t.to_string()));
        assert_eq!(said.into_iter().next(), want, "{}", b["relay"]);
    }
}

#[test]
fn a_take_and_a_claim_are_the_pickup_bands_cards() {
    let f = fixture();
    let rules = ItemRules::new(Rri::default());
    let ladder = Ladder::new(&rules);
    for p in f["pickups"].as_array().unwrap() {
        let mut w = NetWorld::new();
        w.heard_take(&ladder, &[(item(&p["item"]), p["count"].as_f64().unwrap())]);
        let got: Vec<Pickup> = w
            .drain_events()
            .into_iter()
            .flat_map(|e| match e {
                Event::Pickup(c) => c,
                _ => vec![],
            })
            .collect();
        let want: Vec<Pickup> = p["card"]
            .as_object()
            .map(|c| Pickup {
                name: c["name"].as_str().unwrap().into(),
                rarity: c["rarity"].as_str().map(Into::into),
                count: c["count"].as_u64().unwrap() as u32,
                gold: c["gold"].as_bool().unwrap(),
            })
            .into_iter()
            .collect();
        assert_eq!(got, want, "{}", p["item"]);
    }
    let keys = &f["honour"]["sd"];
    let sd = (keys["title"].as_str().unwrap(), keys["aura"].as_str().unwrap());
    for c in f["claims"].as_array().unwrap() {
        let mut w = NetWorld::new();
        w.heard_claim(&c["data"], Some(sd));
        let ev = w.drain_events();
        let counts: Vec<u64> = ev
            .iter()
            .flat_map(|e| match e {
                Event::Pickup(c) => c.iter().map(|p| u64::from(p.count)).collect(),
                _ => vec![],
            })
            .collect();
        let want: Vec<u64> = c["cards"].as_array().unwrap().iter().map(|x| x["count"].as_u64().unwrap()).collect();
        assert_eq!(counts, want, "{}", c["data"]);
        let honours: Vec<_> = ev.into_iter().filter(|e| matches!(e, Event::Honour { .. })).collect();
        let mut want = vec![];
        if c["data"]["titleNew"] == json!(true) {
            want.push(Event::Honour { aura: false, key: sd.0.into() });
        }
        if c["data"]["auraNew"] == json!(true) {
            want.push(Event::Honour { aura: true, key: sd.1.into() });
        }
        assert_eq!(honours, want);
    }
    assert_eq!(f["honour"]["serpent"], json!({"title": "coilbreaker", "aura": "maelstrom"}));
}

#[test]
fn a_new_rare_in_the_pack_is_a_loot_banner() {
    let f = fixture();
    let rules = ItemRules::new(Rri::default());
    let ladder = Ladder::new(&rules);
    let mut watch = AcquireWatch::new();
    for fr in f["frames"].as_array().unwrap() {
        let mut lists: Vec<Vec<Item>> =
            fr["lists"].as_array().unwrap().iter().map(|l| l.as_array().unwrap().iter().map(item).collect()).collect();
        let mut refs: Vec<&mut Vec<Item>> = lists.iter_mut().collect();
        let got = watch.observe(&ladder, &mut refs, false, true);
        let got: Vec<LootArrival> = match got {
            Some(Event::Loot(a)) => a,
            _ => vec![],
        };
        let want = fr["arrivals"].as_array().unwrap();
        assert_eq!(got.len(), want.len(), "{}", fr["what"]);
        for (g, w) in got.iter().zip(want) {
            assert_eq!(
                (g.tier.as_str(), g.name.as_str(), g.kicker.as_str(), g.sub.as_str(), u64::from(g.count)),
                (
                    w["tier"].as_str().unwrap(),
                    w["name"].as_str().unwrap(),
                    w["kicker"].as_str().unwrap(),
                    w["sub"].as_str().unwrap(),
                    w["count"].as_u64().unwrap()
                ),
                "{}",
                fr["what"]
            );
        }
    }
}
