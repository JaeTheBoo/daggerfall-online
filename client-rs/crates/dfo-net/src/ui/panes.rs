//! The new panes' presses on the wire (see [`super`]): the classic bank's ledger, the potion maker, the teleport
//! popup, the guild window's Ranks page, the skin card, the tutorials pane, a house's own door, the transport window,
//! the world's ask box and the wait page.
//!
//! The guild's ranks and a house's offer are the account's requests and are built here. The bank's amounts are realm
//! acts (bankActAsk.js), and the rest are the JS's own steps on this client: those route to [`UiRoute::Local`].

use dfo_scenerules::ui::guild::guild_ranks_page::guild_powers_changed;
use dfo_society::guild_law::{guild_rank_names_of, GUILD_RANKS_MIN};
use serde_json::{json, Map, Value};

use super::args::Args;
use super::systems::account;
use super::UiRoute;
use crate::account_routes as ar;

/// What the pane routes read beyond the press.
#[derive(Debug, Default)]
pub struct PaneBooks {
    /// How many ranks the guild's view names (guildRanksPage.js `namesOf(v).length`): a powers save keeps only what
    /// differs from that many ranks' defaults.
    pub guild_ranks: usize,
}

const BANK_ACT: &str =
    "bankActAsk.js bankAsk: a realm act through the home (doAct), the window's own transaction offline";

/// The route for `screen`'s `verb`, or None when `screen` is not one of these panes. `character` is the character
/// playing (`characterIdOf(playerEntity)`).
pub fn route(screen: &str, verb: &str, a: &Args, books: &PaneBooks, character: Option<&str>) -> Option<UiRoute> {
    use UiRoute::{Local, Window};
    let r = match (screen, verb) {
        ("bankledger", "Button" | "Commit" | "Answer") => Local(BANK_ACT),
        ("bankledger", "None" | "Click" | "Close") => Window,

        ("potion", "Mix") => Local("potionMakerWindow.js mix: the cauldron mixed on this client"),
        ("potion", "None" | "Click" | "Close" | "Recipes" | "Add" | "Remove" | "Pick") => Window,

        ("teleport", "Teleport") => Local("travelMapWindow.js activateTeleportationTravel: the teleport to the pick"),
        ("teleport", "None" | "No" | "Close") => Window,

        ("guild", "renameRanks") => rename_ranks(a, character),
        ("guild", "setPowers") => set_powers(a, books, character),

        ("skin", "setModSetting") => Local("the mod's setting, kept on this device (modSettings.js)"),
        ("tutorials", "markSeen" | "setPopups" | "forgetSeen") => {
            Local("systems/tutorials.js: the pages read and the popups' switch, kept on this device")
        }

        ("homeTransfer", "offer" | "cancel" | "decline") => transfer(verb, a, character),
        ("homeTransfer", "accept") => {
            Local("homeTransferWindow.js send: the accept goes as a realm act, its price held from the wallet")
        }

        ("transport", "Mode") => {
            Local("mountRig.js onMode: the mode set on this client (the horse, cart, ship or dragon)")
        }
        ("transport", "Close") => Window,

        ("askbox", "Yes" | "No") => Local("the box's asker: its own answer to Yes or No"),
        ("wait", "Done" | "Stopped") => Local("foragingWait.js onClosed: the wait's end"),

        (
            "bankledger" | "potion" | "teleport" | "guild" | "skin" | "tutorials" | "homeTransfer" | "transport"
            | "askbox" | "wait",
            _,
        ) => UiRoute::Refused,
        _ => return None,
    };
    Some(r)
}

/// guildBook.js renameRanks: the names as the page holds them, sent once the guild law takes them (the page keeps a
/// refused list and says why).
fn rename_ranks(a: &Args, character: Option<&str>) -> UiRoute {
    let names: Vec<Value> = (0..a.len()).filter_map(|i| a.at(i)).map(|n| Value::String(n.into())).collect();
    let Some(c) = character else { return UiRoute::Refused };
    if guild_rank_names_of(&Value::Array(names.clone())).is_none() {
        return UiRoute::Window;
    }
    account(ar::account_guilds_ranks(&json!(c), &Value::Array(names)))
}

/// guildRanksPage.js's save: the whole grid (`power=1,2` each) cut to what differs from the defaults
/// (`guildPowersChanged`), then guildBook.js setPowers. No arguments is Back to defaults (`setPowers({})`).
fn set_powers(a: &Args, books: &PaneBooks, character: Option<&str>) -> UiRoute {
    let Some(c) = character else { return UiRoute::Refused };
    let mut grid = Map::new();
    for i in 0..a.len() {
        let Some((p, ranks)) = a.at(i).and_then(|s| s.split_once('=')) else { return UiRoute::Refused };
        let mut list = Vec::new();
        for r in ranks.split(',').filter(|r| !r.is_empty()) {
            let Ok(r) = r.parse::<i64>() else { return UiRoute::Refused };
            list.push(json!(r));
        }
        grid.insert(p.to_string(), Value::Array(list));
    }
    let powers = if grid.is_empty() {
        Map::new()
    } else {
        let n = if books.guild_ranks == 0 { GUILD_RANKS_MIN } else { books.guild_ranks as i64 };
        guild_powers_changed(&Value::Object(grid), n)
    };
    account(ar::account_guilds_powers(&json!(c), &Value::Object(powers)))
}

/// homeTransferWindow.js send through onlineHomes.js transfer: the act's body and the character playing.
fn transfer(op: &str, a: &Args, character: Option<&str>) -> UiRoute {
    let (Some(map_id), Some(building)) = (a.i64("", 0), a.i64("", 1)) else { return UiRoute::Refused };
    let who = character.map_or(Value::Null, |c| json!(c));
    let body = if op == "offer" {
        let (Some(to), Some(price), Some(keep_decor), Some(keep_items)) =
            (a.at(2), a.i64("", 3), a.bool("", 4), a.bool("", 5))
        else {
            return UiRoute::Refused;
        };
        json!({ "op": op, "mapId": map_id, "buildingKey": building, "to": to, "price": price,
            "keepDecor": keep_decor, "keepItems": keep_items, "character": who })
    } else {
        let Some(id) = a.at(2) else { return UiRoute::Refused };
        json!({ "op": op, "id": id, "mapId": map_id, "buildingKey": building, "character": who })
    };
    account(ar::account_homes_transfer(&body))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(screen: &str, verb: &str, args: &[&str], books: &PaneBooks, c: Option<&str>) -> UiRoute {
        let all: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        route(screen, verb, &Args::new(&all), books, c).unwrap()
    }

    fn body(u: UiRoute) -> (String, Value) {
        match u {
            UiRoute::Account(a) => (a.path, a.body.unwrap_or(Value::Null)),
            other => panic!("not an account route: {other:?}"),
        }
    }

    #[test]
    fn ranks_go_to_the_account_cut_to_their_changes() {
        let b = PaneBooks { guild_ranks: 5 };
        let (path, v) = body(r("guild", "renameRanks", &["Lord", "Knight", "Squire", "Page"], &b, Some("c1")));
        assert_eq!(path, "/v1/guilds/ranks");
        assert_eq!(v, json!({"character": "c1", "ranks": ["Lord", "Knight", "Squire", "Page"]}));
        assert_eq!(r("guild", "renameRanks", &["A", "A", "B", "C"], &b, Some("c1")), UiRoute::Window, "two the same");
        assert_eq!(r("guild", "renameRanks", &["A", "B", "C", "D"], &b, None), UiRoute::Refused);
        let (_, v) = body(r("guild", "setPowers", &["invite=1", "remove=1", "withdraw=1,3"], &b, Some("c1")));
        assert_eq!(v["powers"]["withdraw"], json!([1, 3]));
        assert!(v["powers"].get("invite").is_none(), "the default kept out");
        let (_, v) = body(r("guild", "setPowers", &[], &b, Some("c1")));
        assert_eq!(v["powers"], json!({}));
    }

    #[test]
    fn a_house_offer_carries_its_door_and_the_character() {
        let b = PaneBooks::default();
        let (path, v) = body(r("homeTransfer", "offer", &["7", "3", "bob", "100", "true", "false"], &b, Some("c1")));
        assert_eq!(path, "/v1/homes/transfer");
        assert_eq!(
            v,
            json!({"op": "offer", "mapId": 7, "buildingKey": 3, "to": "bob", "price": 100, "keepDecor": true,
                "keepItems": false, "character": "c1"})
        );
        let (_, v) = body(r("homeTransfer", "cancel", &["7", "3", "o1"], &b, None));
        assert_eq!(v, json!({"op": "cancel", "id": "o1", "mapId": 7, "buildingKey": 3, "character": null}));
        assert!(matches!(r("homeTransfer", "accept", &["7", "3", "o1", "5"], &b, None), UiRoute::Local(_)));
        assert_eq!(r("homeTransfer", "offer", &["7"], &b, None), UiRoute::Refused);
        assert_eq!(r("wait", "Nope", &[], &b, None), UiRoute::Refused);
        assert!(route("chat", "Send", &Args::new(&[]), &b, None).is_none());
    }
}
