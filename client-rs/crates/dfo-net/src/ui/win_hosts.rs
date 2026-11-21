//! The window hosts' own asks on the wire (pkg-winrows-reach): the presses dfo-app's hosts make for the JS's
//! `src/scenes/*Host.js` (`homes`, `marketPieces`, `mentor`, `orderHouse`, `craftWrit`), each routed where the JS's
//! host sends it. A host step the JS keeps on this client (the save's own lists, the mentor law) is
//! [`UiRoute::Local`]; the account service's requests are built by [`crate::account_routes`].

use serde_json::{json, Value};

use super::args::{n, s, Args};
use super::systems::account;
use super::UiRoute;
use crate::account_routes as ar;

fn num(v: Option<&str>) -> Option<Value> {
    v.and_then(|t| t.parse::<f64>().ok()).map(n)
}

/// The route for a host's `screen`/`verb`, or None when `screen` is not one of these hosts. `character` is the
/// character playing (`characterIdOf(playerEntity)`).
pub fn route(screen: &str, verb: &str, a: &Args, character: Option<&str>) -> Option<UiRoute> {
    use UiRoute::{Local, Refused};
    let ch = || character.map_or(Value::Null, s);
    let r = match (screen, verb) {
        // homesBootHost.js:holdDeeds -> onlineHomes.js:holdRealmDeeds: one holdDeed per deed (dfo-app's
        // homes_boot::hold_deeds asks each), so the boot's own word stays here.
        ("homes", "holdDeeds") => Local("homesBootHost.js holdDeeds: each realm deed asked as its own holdDeed"),
        // onlineHomes.js:holdDeed -> accountClient.js accountHomes.deed: POST /v1/homes/deed.
        ("homes", "holdDeed") => match (num(a.at(0)), num(a.at(1)), num(a.at(2))) {
            (Some(region), Some(map), Some(key)) => {
                let layout = a.at(3).filter(|l| !l.is_empty() && *l != "null").map_or(Value::Null, s);
                account(ar::account_homes_deed(
                    &json!({ "mapId": map, "buildingKey": key, "region": region, "character": ch(), "layout": layout }),
                ))
            }
            _ => Refused,
        },
        // homesBootHost.js:sweepGone -> homesApi.mine(): POST /v1/homes/mine.
        ("homes", "sweepGone") => account(ar::account_homes_mine()),
        // automapToggle's town asks: onlineHomes.js ensure / traders (the homes book's own reads).
        ("homes", "ensure" | "traders") => Local("onlineHomes.js ensure / traders: the homes book reads the town"),

        // marketPiecesHost.js:marketTake / marketPutBack: the save's own pack or home list, nothing sent.
        ("marketPieces", "take" | "putBack") => {
            Local("marketPiecesHost.js marketTake / marketPutBack: the piece out of or back into the save")
        }

        // mentorHost.js:frame -> mentorMode.js refreshMentor / refreshPupil: the law runs on this client.
        ("mentor", "word") => Local("mentorHost.js frame: refreshMentor and refreshPupil on this client"),

        // orderHouseHost.js:holdGrantedHouse -> world.js:holdGrantedDeed -> onlineHomes.holdDeed: POST /v1/homes/deed
        // with the location. shortcut: never through a realm home (realmGoldAct), upgrade when the realm session is
        // routed.
        ("orderHouse", "hold") => match (num(a.at(0)), num(a.at(1)), num(a.at(2))) {
            (Some(region), Some(map), Some(key)) => account(ar::account_homes_deed(&json!({
                "mapId": map, "buildingKey": key, "region": region, "character": ch(),
                "location": a.at(3).unwrap_or(""),
            }))),
            _ => Refused,
        },
        // knightlyGifts.js:claimHouse: the order's flag on the save's membership.
        ("orderHouse", "claimHouse") => Local("knightlyGifts.js claimHouse: the house flag on the save's membership"),

        // craftWritHost.js:deliver -> profBook.js:craftDeliver -> accountProf.craftWrit: POST /v1/writs/craft.
        // shortcut: the request id is the writ's own (`craft|<id>`), not profBook's idFor queue; no realm.
        ("craftWrit", "deliver") => match a.at(0) {
            Some(id) if character.is_some() => {
                let pieces: Vec<Value> = (1..a.len()).filter_map(|i| a.at(i)).map(s).collect();
                let pieces = if pieces.is_empty() { Value::Null } else { Value::Array(pieces) };
                account(ar::account_prof_craft_writ(&ch(), &s(id), &s(&format!("craft|{id}")), &Value::Null, &pieces))
            }
            _ => Refused,
        },
        ("craftWrit", "held") => Local("craftWritHost.js held: the pack's count, on this client"),

        // pkg-winrows-leftovers: townEconHost.js `seats` (world.js seatBook -> accountSeats.list) and `patronsIn`
        // (chapterSheet.js refresh -> accountRoll.list).
        ("townEcon", "seats") => account(ar::account_seats_list()),
        ("townEcon", "chapters") => account(ar::account_roll_list()),
        ("townEcon", _) => Refused,
        // pkg-winrows-leftovers: vendorHost.js openHomeVendorWindow `read` -> marketBook.vendorStock ->
        // accountMarket.vendor: POST /v1/market/vendor, `vendor` the trader's `{ map, id }` as JSON.
        ("vendor", "stock") => match a.at(0).and_then(|v| serde_json::from_str::<Value>(v).ok()) {
            Some(v @ Value::Object(_)) => account(ar::account_market_vendor(&v)),
            _ => Refused,
        },
        // pkg-winrows-econroute
        // townEconHost.js `accountTowns(...)` as the book's door (townEconBook.js createTownEconBook `door`):
        // econ -> POST /v1/towns/econ.
        ("town", "econ") if a.is_empty() => account(ar::account_towns_econ()),
        // door.witness(town, receipt) -> POST /v1/towns/witness, the town as townEconHost.js witness builds it.
        ("town", "witness") => match (num(a.at(0)), num(a.at(1)), num(a.at(2)), num(a.at(3)), num(a.at(4)), a.at(5)) {
            (Some(map), Some(px), Some(py), Some(region), Some(location), Some(receipt)) if a.len() == 6 => {
                let town = json!({ "map": map, "px": px, "py": py, "region": region, "location": location });
                account(ar::account_towns_witness(&town, &s(receipt)))
            }
            _ => Refused,
        },
        // door.watch(receipts, sea) -> POST /v1/towns/watch; both lists come as JSON text.
        ("town", "watch") => match (a.at(0).map(serde_json::from_str::<Value>), a.at(1)) {
            (Some(Ok(r @ Value::Array(_))), sea) if a.len() <= 2 => {
                let sea = sea.and_then(|t| serde_json::from_str::<Value>(t).ok()).unwrap_or_else(|| json!([]));
                account(ar::account_towns_watch(&r, &sea))
            }
            _ => Refused,
        },
        ("town", "econ") => Refused,
        // pkg-winrows-econroute end
        // pkg-winrows-decor: worldModes.js loadHomeDecor -> accountDecor.list: POST /v1/homes/decor (no seat, no yard).
        ("homes", "decor") => match (num(a.at(0)), num(a.at(1))) {
            (Some(map), Some(key)) => account(ar::account_decor_list(&map, &key, &json!(false), &json!(false))),
            _ => Refused,
        },
        ("homes" | "marketPieces" | "mentor" | "orderHouse" | "craftWrit", _) => Refused,
        _ => return None,
    };
    Some(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn go(screen: &str, verb: &str, args: &[&str]) -> UiRoute {
        let v: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        route(screen, verb, &Args::new(&v), Some("c1")).unwrap()
    }

    #[test]
    fn every_host_ask_has_its_route() {
        assert!(matches!(go("homes", "sweepGone", &[]), UiRoute::Account(_)));
        assert!(matches!(go("homes", "holdDeed", &["3", "77", "9", ""]), UiRoute::Account(_)));
        assert!(matches!(go("homes", "decor", &["7", "300"]), UiRoute::Account(_)));
        assert_eq!(go("homes", "decor", &["x"]), UiRoute::Refused);
        assert!(matches!(go("homes", "holdDeeds", &[]), UiRoute::Local(_)));
        assert!(matches!(go("marketPieces", "take", &["pv", "pack"]), UiRoute::Local(_)));
        assert!(matches!(go("mentor", "word", &[]), UiRoute::Local(_)));
        assert!(matches!(go("orderHouse", "hold", &["3", "77", "9", "Town"]), UiRoute::Account(_)));
        assert!(matches!(go("craftWrit", "deliver", &["w1", "p1"]), UiRoute::Account(_)));
        assert_eq!(go("orderHouse", "hold", &["x"]), UiRoute::Refused);
        // pkg-winrows-leftovers
        assert!(matches!(go("townEcon", "seats", &[]), UiRoute::Account(_)));
        assert!(matches!(go("townEcon", "chapters", &[]), UiRoute::Account(_)));
        assert!(matches!(go("vendor", "stock", &[r#"{"map":7,"id":"p1"}"#]), UiRoute::Account(_)));
        assert_eq!(go("vendor", "stock", &["x"]), UiRoute::Refused);
        assert!(route("other", "x", &Args::new(&[]), None).is_none());
    }

    // pkg-winrows-econroute
    #[test]
    fn the_town_book_door_is_routed() {
        assert!(matches!(go("town", "econ", &[]), UiRoute::Account(_)));
        assert!(matches!(go("town", "witness", &["12", "300", "301", "17", "4", "rcpt"]), UiRoute::Account(_)));
        assert_eq!(go("town", "witness", &["12", "300", "301"]), UiRoute::Refused);
        assert!(matches!(go("town", "watch", &["[\"a\",\"b\"]", "[]"]), UiRoute::Account(_)));
        assert_eq!(go("town", "watch", &["nope"]), UiRoute::Refused);
        // the whole route, through hosts.rs
        let mut books = crate::ui::UiBooks::default();
        let ask = |v: &str, args: &[&str]| dfo_intent::UiAsk {
            screen: "town".into(),
            verb: v.into(),
            args: args.iter().map(|s| s.to_string()).collect(),
        };
        assert!(matches!(crate::ui::route(&ask("econ", &[]), &mut books), UiRoute::Account(_)));
        assert!(matches!(crate::ui::route(&ask("strike", &["12"]), &mut books), UiRoute::Account(_)));
    }
}
