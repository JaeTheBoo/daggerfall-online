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
        // fleet.js restoreFleetSaveData: the ledger read as it may be (a ship's number is a number)
        let mut fleet = dfo_rulesn::fleet::Fleet::default();
        fleet.restore(save?.pointer("/modData/Fleet").unwrap_or(&Value::Null));
        let ship = |r: &dfo_rulesn::fleet::ShipRecord| -> Option<Ship> {
            let hull = HULL_NAMES.get(r.hull as usize)?;
            let name = Some(r.name.clone()).filter(|n| !n.is_empty());
            let label = name
                .clone()
                .unwrap_or_else(|| format!("{hull} '{}'", VARIANTS.get(r.variant as usize).unwrap_or(&"I")));
            let upgrades = (UPGRADE_LINES.iter().zip(r.upgrades))
                .filter(|(_, t)| *t > 0.0)
                .map(|((id, _), t)| ((*id).to_string(), t as usize))
                .collect();
            Some(Ship {
                uid: (r.uid as u64).to_string(),
                label,
                named: name.is_some(),
                name,
                hull_name: (*hull).into(),
                value: if r.value.is_finite() { r.value } else { 0.0 },
                place: if fleet.book().contains(&r.uid) { Where::LaidUp } else { Where::Lost },
                port: r.port.as_ref().map(|p| p.name.clone()),
                upgrades,
                plaque: r.plaque,
                // figurehead.js figureheadHull: the port's three ships and the Large Galley take a carving
                carvable: (1.0..=4.0).contains(&r.hull),
                ..Default::default()
            })
        };
        Some(SaveFleet(fleet.fleet_ships().iter().filter_map(ship).collect()))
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

/// A Fleet ledger record's number as the page keys her (systems/fleet.js isUid: a whole number above 0; an older
/// record's string kept as it is).
fn ship_uid(s: &Value) -> Option<String> {
    match s.get("uid")? {
        Value::Number(n) => n.as_u64().filter(|u| *u > 0).map(|u| u.to_string()),
        Value::String(t) if !t.is_empty() => Some(t.clone()),
        _ => None,
    }
}

/// The carving each ship of the Fleet's ledger wears (`figurehead`, figurehead.js figureheadOf: 0 none), by number.
/// Each of my ships' carving and the paint it takes, by her number (fleetHost.js model `figurehead`, `carvingPaint`:
/// figurehead.js liveryCarvingPaint, her livery's accent on a hull that takes one, else 0, gilt as built).
pub fn fleet_carvings(save: &Value) -> BTreeMap<String, (usize, i64)> {
    let ships = save.pointer("/modData/Fleet/ships").and_then(Value::as_array);
    let paint = |s: &Value| {
        let hull = s.get("hull").and_then(Value::as_i64).unwrap_or(-1);
        let accent = s.pointer("/livery/accent").and_then(Value::as_f64).unwrap_or(0.0) as i64 & 15;
        let takes = dfo_sea::marks::livery_parts_of(hull).contains(&"accent");
        if takes && accent as f64 <= dfo_sea::marks::PAINT_MAX {
            accent
        } else {
            0
        }
    };
    (ships.into_iter().flatten())
        .filter_map(|s| {
            let n = s.get("figurehead").and_then(Value::as_u64).unwrap_or(0) as usize;
            Some((ship_uid(s)?, (n, paint(s))))
        })
        .collect()
}

/// fleetHost.js act `figurehead` on the save's Fleet ledger: her carving stood at her stem (0 takes it down), free,
/// wherever she lies. Answers the line the page says and whether it was done.
pub fn carve_figurehead(save: &mut Value, uid: &str, n: usize) -> (bool, &'static str) {
    use dfo_scene::ships::figurehead::CARVING_IDS;
    let ships = save.pointer_mut("/modData/Fleet/ships").and_then(Value::as_array_mut);
    let Some(rec) = ships.into_iter().flatten().find(|s| ship_uid(s).as_deref() == Some(uid)) else {
        return (false, "Unknown figurehead.");
    };
    if !rec.get("hull").and_then(Value::as_u64).is_some_and(|h| (1..=4).contains(&h)) {
        return (false, "This ship has no stem for a figurehead.");
    }
    if n > CARVING_IDS.len() {
        return (false, "Unknown figurehead.");
    }
    rec["figurehead"] = json!(n);
    (true, if n > 0 { "Figurehead carved. Other players will see it." } else { "Figurehead removed." })
}

/// deckPlanDoor.js openDeck's record: her hull, her label (fleet.js shipLabel: her name, else her hull's) and her
/// fittings as set (`deck`, through deckFittings.js fittingsOf). None for no ship of that number.
pub fn fleet_ship_deck(
    save: &Value,
    uid: &str,
) -> Option<(i64, String, Vec<dfo_scene::naval::deck_fittings::Fitting>)> {
    let ships = save.pointer("/modData/Fleet/ships").and_then(Value::as_array)?;
    let rec = ships.iter().find(|s| ship_uid(s).as_deref() == Some(uid))?;
    let hull = rec.get("hull").and_then(Value::as_i64)?;
    let label = SaveFleet::of(Some(save))?.0.into_iter().find(|s| s.uid == uid).map(|s| s.label)?;
    Some((hull, label, raw_fittings(rec.get("deck").unwrap_or(&Value::Null))))
}

/// A deck list as the record or the plan gives it (`[{ m, x, z, yaw }]`), through deckFittings.js fittingsOf.
fn raw_fittings(v: &Value) -> Vec<dfo_scene::naval::deck_fittings::Fitting> {
    use dfo_scene::naval::deck_fittings::{fittings_of, RawFitting};
    let raw: Vec<RawFitting> = (v.as_array().into_iter().flatten())
        .map(|f| RawFitting {
            m: f.get("m").and_then(Value::as_u64).and_then(|m| u32::try_from(m).ok()),
            x: f.get("x").and_then(Value::as_f64).unwrap_or(f64::NAN),
            z: f.get("z").and_then(Value::as_f64).unwrap_or(f64::NAN),
            yaw: f.get("yaw").and_then(Value::as_i64),
        })
        .collect();
    fittings_of(&raw)
}

/// fleetHost.js act `deck` on the save's Fleet ledger (fleet.js setShipFittings): her fittings set, each "m x z yaw"
/// (the plan's save), through fittingsOf. Answers the line the page says and whether it was done.
pub fn set_ship_deck(save: &mut Value, uid: &str, list: &[String]) -> (bool, String) {
    const BAD: &str = "Those fittings can't be placed on this ship.";
    let mut raw = Vec::new();
    for f in list {
        let n: Vec<f64> = f.split_whitespace().filter_map(|n| n.parse().ok()).collect();
        let [m, x, z, yaw] = n.as_slice() else { return (false, BAD.into()) };
        raw.push(json!({ "m": *m as u64, "x": x, "z": z, "yaw": *yaw as i64 }));
    }
    let deck = raw_fittings(&Value::Array(raw));
    let ships = save.pointer_mut("/modData/Fleet/ships").and_then(Value::as_array_mut);
    let Some(rec) = ships.into_iter().flatten().find(|s| ship_uid(s).as_deref() == Some(uid)) else {
        return (false, BAD.into());
    };
    let n = deck.len();
    rec["deck"] = Value::Array(deck.iter().map(|f| json!({ "m": f.m, "x": f.x, "z": f.z, "yaw": f.yaw })).collect());
    match n {
        0 => (true, "Deck cleared.".into()),
        1 => (true, "Deck layout saved: 1 fitting.".into()),
        n => (true, format!("Deck layout saved: {n} fittings.")),
    }
}

/// The colours the Fleet's ledger gives my ships, by ship number (the save's `modData.Fleet.ships`, each `colours`
/// read as systems/fleet.js restoreFleetSaveData does, flown as shipFlagHost.js `mineOf` flies them): a guild flag
/// flies `arms` (the character's guild's heraldry, `guildArms`) while there are any, else its own cloth.
pub fn fleet_colours(save: &Value, arms: Option<&dfo_intent::GuildArms>) -> BTreeMap<String, Flag> {
    let arms = arms.map(|a| dfo_scene::naval::flag::Arms {
        field: a.field.clone(),
        border: a.border.clone(),
        device: a.device.clone(),
        division: a.division.clone(),
        field2: a.field2.clone(),
        charge: a.charge.clone(),
    });
    let ships = save.pointer("/modData/Fleet/ships").and_then(Value::as_array);
    (ships.into_iter().flatten())
        .filter_map(|s| {
            let uid = ship_uid(s)?;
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
            Some((uid, flown_flag(&raw, arms.as_ref())?))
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
        let c = fleet_colours(&save, None);
        assert_eq!(c.keys().collect::<Vec<_>>(), vec!["7"]);
        assert_eq!(c["7"].field, "crimson");
        assert!(fleet_colours(&json!({}), None).is_empty());
    }

    #[test]
    fn a_guild_flag_flies_the_guilds_arms_while_it_has_any() {
        let save = json!({ "modData": { "Fleet": { "ships": [
            { "uid": 7, "hull": 1, "colours": { "shape": "swallowtail", "field": "crimson", "guild": true } },
            { "uid": 9, "hull": 1, "colours": { "field": "crimson" } },
        ] } } });
        let arms = dfo_intent::GuildArms {
            field: "azure".into(),
            border: "gold".into(),
            device: "dragon".into(),
            ..Default::default()
        };
        let c = fleet_colours(&save, Some(&arms));
        assert_eq!(c["7"].field, "azure", "the guild's field on the guild's flag");
        assert_eq!(c["7"].shape, "swallowtail", "in the flag's own shape");
        assert_eq!(c["9"].field, "crimson", "a flag not the guild's keeps its cloth");
        assert_eq!(fleet_colours(&save, None)["7"].field, "crimson", "no arms: its own cloth");
    }

    #[test]
    fn a_ship_numbered_by_the_ledger_is_listed_and_carved_at_her_stem() {
        use dfo_ui_world::fleet::FleetState;
        let mut save = json!({ "modData": { "Fleet": { "ships": [
            { "uid": 7, "hull": 2, "title": true, "livery": { "accent": 5 } },
            { "uid": 8, "hull": 0 },
        ] } } });
        let f = SaveFleet::of(Some(&save)).expect("a ledger");
        let ships = f.ships();
        assert_eq!(ships.iter().map(|s| s.uid.as_str()).collect::<Vec<_>>(), vec!["7", "8"]);
        assert!(ships[0].carvable && !ships[1].carvable, "the rowboat's stem takes none");
        assert_eq!(carve_figurehead(&mut save, "7", 3), (true, "Figurehead carved. Other players will see it."));
        assert_eq!(fleet_carvings(&save).get("7"), Some(&(3, 5)), "her accent paints it");
        assert!(!carve_figurehead(&mut save, "8", 1).0);
        assert!(!carve_figurehead(&mut save, "7", 99).0);
        assert_eq!(carve_figurehead(&mut save, "7", 0), (true, "Figurehead removed."));
        assert_eq!(fleet_carvings(&save).get("7"), Some(&(0, 5)));
        assert_eq!(fleet_carvings(&save).get("8"), Some(&(0, 0)), "the rowboat takes no accent");
    }

    #[test]
    fn a_deck_layout_is_kept_on_her_record_through_the_fittings_door() {
        let mut save = json!({ "modData": { "Fleet": { "ships": [{ "uid": 7, "hull": 2, "name": "Gull" }] } } });
        let list = vec!["41815 0.5 -1 3".to_string(), "41820 0.6 -1 0".to_string()];
        assert_eq!(set_ship_deck(&mut save, "7", &list), (true, "Deck layout saved: 1 fitting.".into()), "too close");
        let (hull, name, deck) = fleet_ship_deck(&save, "7").expect("her record");
        assert_eq!((hull, name.as_str()), (2, "Gull"));
        assert_eq!(deck, vec![dfo_scene::naval::deck_fittings::Fitting { m: 41815, x: 0.5, z: -1.0, yaw: 3 }]);
        assert_eq!(set_ship_deck(&mut save, "7", &[]), (true, "Deck cleared.".into()));
        assert!(!set_ship_deck(&mut save, "9", &[]).0, "no such ship");
        assert!(!set_ship_deck(&mut save, "7", &["1 2".into()]).0, "no fitting");
    }
}
