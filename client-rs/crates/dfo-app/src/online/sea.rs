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
/// is not the sea's or an act on the record with no realm session (`realm-needed`). `character` is the realm character
/// the boards are read for; `realm` the record's place (`{ id, lease, seq }`, realmSaves.js realmGoldAct's `at`). The
/// board's acts carry their region last (`region=N`).
// shortcut: realmGoldAct's checkpoint before the act and its retries of a lost answer (REALM_ACT_TRIES) are not
// made; the hosts ask again on their own clocks. Port them with the realm session's save.
pub fn sea_ask(verb: &str, args: &[String], character: Option<&str>, realm: Option<&Value>) -> Option<Ask> {
    let who = json!({ "character": character });
    let region = args.iter().find_map(|a| a.strip_prefix("region=")?.parse::<i64>().ok()).unwrap_or(0);
    match verb {
        "sea-season" => ar::account_sea_season_board(&who).ok(),
        "sea-bounty" => ar::account_sea_bounty_board(&who).ok(),
        // seaWreckHost.js asCaptain: her carry is an act on her record; asKiller's is not
        "sea-wreck" if args.get(1).is_some_and(|r| r == "captain") => {
            ar::account_sea_wreck_wreck(&json!({ "receipt": args.first()?, "realm": realm? })).ok()
        }
        "sea-wreck" => ar::account_sea_wreck_wreck(&json!({ "receipt": args.first()? })).ok(),
        // seaBountyHost.js post: [target, gold, rid, name]
        "sea-bounty-post" => ar::account_sea_bounty_post(&json!({
            "character": character, "realm": realm?, "region": region, "target": args.first()?,
            "gold": args.get(1)?.parse::<f64>().ok()?, "rid": args.get(2)?,
        }))
        .ok(),
        "sea-bounty-collect" => {
            ar::account_sea_bounty_collect(&json!({ "character": character, "realm": realm?, "region": region })).ok()
        }
        // seaWreckHost.js collectSeaPrizes, reclaimSeaPrizes
        "sea-prize-collect" => ar::account_sea_wreck_collect(&json!({ "character": character, "realm": realm? })).ok(),
        "sea-prize-reclaim" => ar::account_sea_wreck_reclaim(&json!({ "character": character, "realm": realm? })).ok(),
        _ => None,
    }
}

/// A prize collect's or reclaim's pieces (`data.items`) into the save's pack (seaWreckHost.js `addItem` each).
// shortcut: each piece is pushed whole; inventory.js addItem's stacking of like pieces is not run.
pub fn prizes_to_pack(save: &mut Value, reply: &Value) {
    let Some(items) = reply.pointer("/data/items").and_then(Value::as_array) else { return };
    if !save["items"].is_array() {
        save["items"] = json!([]);
    }
    if let Some(pack) = save["items"].as_array_mut() {
        pack.extend(items.iter().cloned());
    }
}

/// The save's ships (`ownedShip`, `lentShip`: the bank's ship numbers), None for none.
pub fn save_ships(save: Option<&Value>) -> (Option<f64>, Option<f64>) {
    let n = |k: &str| save.and_then(|s| s.get(k)).and_then(Value::as_f64);
    (n("ownedShip"), n("lentShip"))
}

/// The captain's stars from the save's captain ledger (`modData.Captain`: its `log` and `tree`), as
/// src/scenes/captainPageHost.js `openStars` hands them to the stars' window; None before the save is read.
pub fn captain_sky(save: Option<&Value>) -> Option<dfo_ui_desk::captain::CaptainSkyData> {
    use dfo_sysb::naval::captain_tree::{captain_of, held_stars};
    let cap = save?.pointer("/modData/Captain").cloned().unwrap_or(Value::Null);
    let c = captain_of(cap.get("log").unwrap_or(&Value::Null));
    // captainLedger.js restoreSaveData: the stars her log allows; an older save's (no tree) is the Helm's.
    let tree = cap.get("tree").cloned().unwrap_or_else(|| serde_json::json!(["helm"]));
    let info =
        dfo_ui_desk::captain::CaptainInfo { xp: c.xp, level: c.level as i64, points: c.points as i64, next: c.next };
    let held = held_stars(&tree, c.points).into_iter().map(String::from).collect();
    Some(crate::panels::desk::captain_data(info, held))
}

/// The Fleet page's ships from the save's fleet ledger (`modData.Fleet.ships`, src/systems/fleet.js
/// restoreFleetSaveData): her title, hull, worth, refits and laid-up port.
// shortcut: a ship afloat or packed is the naval world's and the pack's to say (fleetHost.js `whereIs`); online every
// titled ship reads laid up and every other lost, no refit offer is made and the designers offer nothing. Read the
// naval host's boats when that host runs online.
pub struct SaveFleet(pub Vec<dfo_ui_world::fleet::Ship>);

impl SaveFleet {
    pub fn of(save: Option<&Value>) -> Option<SaveFleet> {
        use dfo_sea::tables::HULL_NAMES;
        use dfo_ui_world::fleet::{Ship, Where, UPGRADE_LINES};
        const VARIANTS: [&str; 10] = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"];
        let ships = save?.pointer("/modData/Fleet/ships").and_then(Value::as_array);
        let ship = |s: &Value| -> Option<Ship> {
            let uid = s.get("uid")?.as_str()?.to_string();
            let hull = HULL_NAMES.get(usize::try_from(s.get("hull")?.as_u64()?).ok()?)?;
            let variant = s.get("variant").and_then(Value::as_u64).unwrap_or(0) as usize;
            let name = s.get("name").and_then(Value::as_str).filter(|n| !n.is_empty()).map(String::from);
            let label = name.clone().unwrap_or_else(|| format!("{hull} '{}'", VARIANTS.get(variant).unwrap_or(&"I")));
            let upgrades = UPGRADE_LINES
                .iter()
                .filter_map(|(id, _)| {
                    let t = s.pointer(&format!("/upgrades/{id}")).and_then(Value::as_u64).unwrap_or(0);
                    (t > 0).then(|| ((*id).to_string(), t as usize))
                })
                .collect();
            let titled = s.get("title").and_then(Value::as_bool).unwrap_or(false);
            Some(Ship {
                uid,
                label,
                named: name.is_some(),
                name,
                hull_name: (*hull).into(),
                value: s.get("value").and_then(Value::as_f64).unwrap_or(0.0),
                place: if titled { Where::LaidUp } else { Where::Lost },
                port: s.pointer("/port/name").and_then(Value::as_str).map(String::from),
                upgrades,
                plaque: s.get("plaque").and_then(Value::as_bool).unwrap_or(false),
                ..Default::default()
            })
        };
        Some(SaveFleet(ships.into_iter().flatten().filter_map(ship).collect()))
    }
}

impl dfo_ui_world::fleet::FleetState for SaveFleet {
    fn ships(&self) -> Vec<dfo_ui_world::fleet::Ship> {
        self.0.clone()
    }
    fn at_port(&self) -> bool {
        false
    }
    fn offer(&self, _uid: &str) -> Option<dfo_ui_world::fleet::RefitOffer> {
        None
    }
    fn flag_choices(&self, _uid: &str, _draft: &[(String, usize)]) -> Vec<dfo_ui_world::fleet::Choice> {
        Vec::new()
    }
    fn paint_choices(&self, _uid: &str, _draft: &[(String, usize)]) -> Vec<dfo_ui_world::fleet::Choice> {
        Vec::new()
    }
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
        let a = sea_ask("sea-season", &[], Some("c1"), None).expect("the season board");
        assert_eq!(a.path, "/v1/sea/season/board");
        assert_eq!(a.body, Some(json!({ "character": "c1" })));
        assert_eq!(sea_ask("sea-bounty", &[], Some("c1"), None).unwrap().path, "/v1/sea/bounty/board");
        let w = sea_ask("sea-wreck", &["RC".into(), "killer".into()], None, None).unwrap();
        assert_eq!((w.path.as_str(), w.body), ("/v1/sea/wreck", Some(json!({ "receipt": "RC" }))));
        assert!(sea_ask("sea-wreck", &[], None, None).is_none());
        assert!(sea_ask("bank", &[], None, None).is_none());
    }

    #[test]
    fn the_records_acts_carry_the_realm_and_none_go_without_it() {
        let at = json!({ "id": "c1", "lease": "l", "seq": 3 });
        let post = ["k9".to_string(), "500".into(), "sbabc12345".into(), "Vess".into(), "region=17".into()];
        assert!(sea_ask("sea-bounty-post", &post, Some("c1"), None).is_none(), "realm-needed");
        let p = sea_ask("sea-bounty-post", &post, Some("c1"), Some(&at)).expect("a post");
        assert_eq!(p.path, "/v1/sea/bounty/post");
        assert_eq!(
            p.body,
            Some(
                json!({ "character": "c1", "realm": at, "region": 17, "target": "k9", "gold": 500.0, "rid": "sbabc12345" })
            )
        );
        let c = sea_ask("sea-bounty-collect", &["region=2".into()], Some("c1"), Some(&at)).unwrap();
        assert_eq!(c.body, Some(json!({ "character": "c1", "realm": at, "region": 2 })));
        assert_eq!(sea_ask("sea-prize-collect", &[], Some("c1"), Some(&at)).unwrap().path, "/v1/sea/prize/collect");
        assert_eq!(sea_ask("sea-prize-reclaim", &[], Some("c1"), Some(&at)).unwrap().path, "/v1/sea/prize/reclaim");
        let cap = ["RC".to_string(), "captain".into()];
        assert!(sea_ask("sea-wreck", &cap, None, None).is_none());
        assert_eq!(
            sea_ask("sea-wreck", &cap, None, Some(&at)).unwrap().body,
            Some(json!({ "receipt": "RC", "realm": at }))
        );
        let mut save = json!({ "items": [{ "id": 1 }] });
        prizes_to_pack(&mut save, &json!({ "ok": true, "data": { "items": [{ "id": 2 }, { "id": 3 }] } }));
        assert_eq!(save["items"].as_array().map(Vec::len), Some(3));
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
