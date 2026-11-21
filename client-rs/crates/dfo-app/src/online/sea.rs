//! The sea's hosts online (hosts/combat/sea.rs): their account reads and carries put on the wire, the answers handed
//! back, and the referee's sea words (a wreck's signed receipt) kept for them. src/scenes/seaSeasonHost.js,
//! seaBountyHost.js and seaWreckHost.js each call their own account door; here the driver sends the same request.

use std::collections::BTreeMap;

use dfo_net::account_routes as ar;
use dfo_net::ui::Ask;
use dfo_scene::naval::flag::{flown_flag, Flag, RawFlag};
use serde_json::{json, Value};

/// A sea host's press answered: its verb, its words and the service's reply (`{ ok, error, data }`).
#[derive(Clone, Debug, PartialEq)]
pub struct SeaAnswer {
    pub verb: String,
    pub args: Vec<String>,
    pub reply: Value,
}

/// What the wire said for the sea's hosts since they last read it.
#[derive(Debug, Default)]
pub struct SeaWire {
    /// Wreck receipts signed by the referee (`wref` `{k: 'wc', rc}`, seaBroadsides.js `hear`).
    pub receipts: Vec<Value>,
    /// The account's answers to the sea hosts' asks, oldest first.
    pub answers: Vec<SeaAnswer>,
}

impl SeaWire {
    /// A referee word (`onWildRef`'s first argument): a wreck's receipt is kept for the wreck host.
    pub fn heard_ref(&mut self, g: &Value) {
        if g.get("k").and_then(Value::as_str) == Some("wc") {
            if let Some(rc) = g.get("rc").filter(|rc| !rc.is_null()) {
                self.receipts.push(rc.clone());
            }
        }
    }
}

/// The account request a sea host's ask makes (`screen` "account"), as its JS door sends it, or None for an ask that
/// is not the sea's. `character` is the realm character the boards are read for.
// shortcut: a captain's carry is sent as a killer's (`wreck({ receipt })`), without the realm record's gold act
// (realmSaves.js realmGoldAct); carry the record when the realm saves are ported.
pub fn sea_ask(verb: &str, args: &[String], character: Option<&str>) -> Option<Ask> {
    let who = json!({ "character": character });
    match verb {
        "sea-season" => ar::account_sea_season_board(&who).ok(),
        "sea-bounty" => ar::account_sea_bounty_board(&who).ok(),
        "sea-wreck" => ar::account_sea_wreck_wreck(&json!({ "receipt": args.first()? })).ok(),
        _ => None,
    }
}

/// The save's ships (`ownedShip`, `lentShip`: the bank's ship numbers), None for none.
pub fn save_ships(save: Option<&Value>) -> (Option<f64>, Option<f64>) {
    let n = |k: &str| save.and_then(|s| s.get(k)).and_then(Value::as_f64);
    (n("ownedShip"), n("lentShip"))
}

/// The colours the Fleet's ledger gives my ships, by ship number (the save's `modData.Fleet.ships`, each `colours`
/// read as systems/fleet.js restoreFleetSaveData does, flown as shipFlagHost.js `mineOf` flies them).
// shortcut: no guild arms reach the online build, so a guild flag flies its own cloth (flownFlag with no arms); pass
// the guild's arms when the guild view is fed online.
pub fn fleet_colours(save: &Value) -> BTreeMap<String, Flag> {
    let ships = save.pointer("/modData/Fleet/ships").and_then(Value::as_array);
    (ships.into_iter().flatten())
        .filter_map(|s| {
            let uid = s.get("uid").and_then(Value::as_u64).filter(|u| *u > 0)?;
            let c = s.get("colours").filter(|c| c.is_object())?;
            let word = |k: &str| c.get(k).and_then(Value::as_str).map(str::to_owned);
            let raw = RawFlag {
                shape: word("shape"),
                field: word("field"),
                division: word("division"),
                field2: word("field2"),
                border: word("border"),
                device: word("device"),
                charge: word("charge"),
                guild: c.get("guild").and_then(Value::as_bool),
            };
            Some((uid.to_string(), flown_flag(&raw, None)?))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_sea_ask_goes_to_its_own_door_and_other_asks_to_none() {
        let a = sea_ask("sea-season", &[], Some("c1")).expect("the season board");
        assert_eq!(a.path, "/v1/sea/season/board");
        assert_eq!(a.body, Some(json!({ "character": "c1" })));
        assert_eq!(sea_ask("sea-bounty", &[], Some("c1")).unwrap().path, "/v1/sea/bounty/board");
        let w = sea_ask("sea-wreck", &["RC".into(), "killer".into()], None).unwrap();
        assert_eq!((w.path.as_str(), w.body), ("/v1/sea/wreck", Some(json!({ "receipt": "RC" }))));
        assert!(sea_ask("sea-wreck", &[], None).is_none());
        assert!(sea_ask("bank", &[], None).is_none());
    }

    #[test]
    fn only_a_signed_wreck_is_kept_from_the_referees_words() {
        let mut w = SeaWire::default();
        w.heard_ref(&json!({ "k": "hp", "rc": "x" }));
        w.heard_ref(&json!({ "k": "wc", "r": "r1", "rc": "RC1" }));
        w.heard_ref(&json!({ "k": "wc" }));
        assert_eq!(w.receipts, vec![json!("RC1")]);
    }

    #[test]
    fn the_ledgers_colours_fly_by_ship_number_and_a_ship_without_flies_none() {
        let save = json!({ "modData": { "Fleet": { "ships": [
            { "uid": 7, "hull": 1, "colours": { "shape": "swallowtail", "field": "crimson" } },
            { "uid": 8, "hull": 1, "colours": null },
            { "uid": 0, "hull": 1, "colours": { "field": "azure" } },
        ] } } });
        let c = fleet_colours(&save);
        assert_eq!(c.keys().collect::<Vec<_>>(), vec!["7"]);
        assert_eq!(c["7"].field, "crimson");
        assert!(fleet_colours(&json!({})).is_empty());
    }
}
