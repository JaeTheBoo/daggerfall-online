//! The new panes' presses on the wire (see [`super`]): the classic bank's ledger, the potion maker, the teleport
//! popup, the guild window's Ranks page, the skin card, the tutorials pane, a house's own door, the transport window,
//! the world's ask box and the wait page.
//!
//! The guild's ranks and a house's offer are the account's requests and are built here. The bank's amounts are realm
//! acts (src/ui/bankActAsk.js), and the rest are the JS's own steps on this client: those route to [`UiRoute::Local`].

use dfo_scenerules::ui::guild::guild_ranks_page::guild_powers_changed;
use dfo_society::guild_law::{guild_rank_names_of, GUILD_POWERS_EDITABLE, GUILD_RANKS_MIN, GUILD_RANK_NAMES};
use serde_json::{json, Map, Value};

use super::args::Args;
use super::systems::account;
use super::UiRoute;
use crate::account_routes as ar;
use crate::js::{number, stringify, truthy};

/// What the pane routes read beyond the press: the rows the panes were built from, which
/// [`crate::intent::NetWorld::guild_ranks`] and [`crate::intent::NetWorld::home_door`] keep as they build them.
#[derive(Debug, Default)]
pub struct PaneBooks {
    /// The guild's view the Ranks page was last built from (the account's guild answer: `ranks`, `powers`, the
    /// reader's `rank`): a save reads its rank count, its powers and whether the reader may save at all.
    pub guild: Option<Value>,
    /// The guild book had an act out when the page was built (`g.busy`): every save waits.
    pub guild_busy: bool,
    /// The door the world opened (map, building) and the town's homes answer for it: an answer sends the ids it
    /// holds as it holds them (`home.giving`, `home.offer.id`).
    pub home: Option<(i64, i64, Value)>,
}

/// src/ui/homeTransferWindow.js `PRICE_MAX`: the most gold a house is offered for.
const PRICE_MAX: f64 = 100_000_000.0;

const BANK_ACT: &str =
    "bankActAsk.js bankAsk: a realm act through the home (doAct), the window's own transaction offline";

/// The route for `screen`'s `verb`, or None when `screen` is not one of these panes. `character` is the character
/// playing (`characterIdOf(playerEntity)`).
pub fn route(screen: &str, verb: &str, a: &Args, books: &PaneBooks, character: Option<&str>) -> Option<UiRoute> {
    use UiRoute::{Local, Window};
    let r = match (screen, verb) {
        ("bankledger", "Button" | "Commit" | "Answer") => Local(BANK_ACT),
        ("bankledger", "None" | "Click" | "Close") => Window,

        // pkg-worldhosts-passes: the coven's popup (covenWindow.js): Talk opens the witch's talk on this client
        ("coven", "talk") => Local("covenWindow.js onTalk: popupTalkToStaticNpc, the met witch's talk"),
        ("coven", "summon") => UiRoute::Unported(
            "covenWindow.js onSummon: the summoning flow (summonAsk.js summonCalled: the prince of the day, the cost and \
             the quests asked with the `summon` act) is not ported",
        ),
        ("coven", "quest") => UiRoute::Unported(
            "covenWindow.js onQuest: questBridge.offerCovenQuest and its offer boxes are not ported",
        ),
        ("coven", "exit") => Window,
        // pkg-worldhosts-passes end

        ("potion", "Mix") => Local("potionMakerWindow.js mix: the cauldron mixed on this client"),
        ("potion", "None" | "Click" | "Close" | "Recipes" | "Add" | "Remove" | "Pick") => Window,

        ("teleport", "Teleport") => Local("travelMapWindow.js activateTeleportationTravel: the teleport to the pick"),
        ("teleport", "None" | "No" | "Close") => Window,

        ("guild", "renameRanks") => rename_ranks(a, books, character),
        ("guild", "setPowers") => set_powers(a, books, character),

        ("skin", "setModSetting") => Local("the mod's setting, kept on this device (modSettings.js)"),
        ("tutorials", "markSeen" | "setPopups" | "forgetSeen") => {
            Local("systems/tutorials.js: the pages read and the popups' switch, kept on this device")
        }

        // the accept's wallet check is the driver's, which holds the save (homeTransferWindow.js send)
        ("homeTransfer", "offer" | "cancel" | "decline" | "accept") => transfer(verb, a, books, character),

        ("transport", "Mode") => {
            Local("mountRig.js onMode: the mode set on this client (the horse, cart, ship or dragon)")
        }
        ("transport", "Close") => Window,

        ("askbox", "Yes" | "No" | "OK") => Local("the box's asker: its own answer to Yes, No or OK"),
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

/// src/ui/guild/guildRanksPage.js `namesOf(v)`: the guild's own rank names, else the defaults.
fn names_of(v: &Value) -> Value {
    match v.get("ranks").and_then(Value::as_array) {
        Some(r) if r.len() as i64 >= GUILD_RANKS_MIN => Value::Array(r.clone()),
        _ => Value::Array(GUILD_RANK_NAMES.iter().map(|n| json!(n)).collect()),
    }
}

/// src/ui/guild/guildRanksPage.js `holders(v, p, n)`: the ranks beside the guildmaster that hold `p` in the view's table, as the
/// table lists them.
fn holders(v: &Value, p: &str, n: usize) -> Value {
    let held = v.pointer(&format!("/powers/{p}")).and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
    Value::Array(
        held.iter()
            .filter(|r| {
                let r = number(Some(r));
                r > 0.0 && r < n as f64
            })
            .cloned()
            .collect(),
    )
}

/// The Ranks page as it was drawn for the press: the guild's view, when the reader may edit it (the controls are the
/// master's alone, `guildMay(me, 'renameRanks')`) and no act is out (`g.busy`). None: no save is there to press.
fn ranks_page(books: &PaneBooks) -> Option<&Value> {
    let v = books.guild.as_ref()?;
    (!books.guild_busy && crate::pane_feed::guild_may(v.get("rank"), "renameRanks", v.get("powers"))).then_some(v)
}

/// src/ui/guild/guildRanksPage.js's Save ranks, then src/net/guild/guildBook.js renameRanks: the names as the page holds them, sent only while the
/// button is enabled (the law takes them and they differ from the guild's own); else nothing leaves the page.
fn rename_ranks(a: &Args, books: &PaneBooks, character: Option<&str>) -> UiRoute {
    let names = Value::Array((0..a.len()).filter_map(|i| a.at(i)).map(|n| Value::String(n.into())).collect());
    let Some(c) = character else { return UiRoute::Refused };
    let Some(v) = ranks_page(books) else { return UiRoute::Window };
    if guild_rank_names_of(&names).is_none() || stringify(&names) == stringify(&names_of(v)) {
        return UiRoute::Window;
    }
    account(ar::account_guilds_ranks(&json!(c), &names))
}

/// src/ui/guild/guildRanksPage.js's Save permissions: the whole grid (`power=1,2` each; a power left out holds none), sent only while
/// it differs from the view's table, cut to what differs from the defaults for the guild's rank count
/// (`guildPowersChanged(d.powers, n)`), then src/net/guild/guildBook.js setPowers. No arguments is Use the defaults (`setPowers({})`),
/// which waits only on an act out. A disabled button sends nothing.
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
    let Some(v) = ranks_page(books) else { return UiRoute::Window };
    let n = names_of(v).as_array().map_or(0, Vec::len);
    let powers = if grid.is_empty() {
        Map::new()
    } else {
        let none = Value::Array(vec![]);
        let held = |p: &str| stringify(grid.get(p).unwrap_or(&none)) == stringify(&holders(v, p, n));
        if GUILD_POWERS_EDITABLE.iter().all(|p| held(p)) {
            return UiRoute::Window;
        }
        guild_powers_changed(&Value::Object(grid), n as i64)
    };
    account(ar::account_guilds_powers(&json!(c), &Value::Object(powers)))
}

/// `String.prototype.trim`: JS white space and line ends (U+FEFF among them, U+0085 not).
fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}')
}

/// The id a door's answer sends (`giving` for a withdraw, `offer.id` for an accept or a decline), as the town's homes
/// answer holds it, when the press is at the door [`PaneBooks::home`] keeps.
fn door_id(books: &PaneBooks, op: &str, map_id: i64, building: i64) -> Option<Value> {
    let (_, _, home) = books.home.as_ref().filter(|(m, b, _)| (*m, *b) == (map_id, building))?;
    let id = if op == "cancel" { home.get("giving") } else { home.pointer("/offer/id") };
    id.filter(|i| truthy(i)).cloned()
}

/// src/ui/homeTransferWindow.js send through src/systems/online/onlineHomes.js transfer: the act's body and the character playing. An offer is
/// the window's questions' answers: the name trimmed and asked again (nothing sent) unless it is an account name, the
/// price whole gold from 0 to PRICE_MAX, and the goods left only with the furnishings (they are asked only then).
fn transfer(op: &str, a: &Args, books: &PaneBooks, character: Option<&str>) -> UiRoute {
    let int = |i: usize| a.at(i).and_then(|s| s.parse::<i64>().ok());
    let (Some(map_id), Some(building)) = (int(0), int(1)) else { return UiRoute::Refused };
    let who = character.map_or(Value::Null, |c| json!(c));
    let body = if op == "offer" {
        let flag = |i: usize| a.at(i).and_then(|s| s.parse::<bool>().ok());
        let (Some(to), Some(raw_price), Some(keep_decor), Some(keep_items)) = (a.at(2), a.at(3), flag(4), flag(5))
        else {
            return UiRoute::Refused;
        };
        let to = js_trim(to);
        if !(3..=16).contains(&to.len()) || !to.bytes().all(|b| b.is_ascii_alphanumeric()) {
            return UiRoute::Window;
        }
        // Math.max(0, Math.min(PRICE_MAX, Math.floor(Number(raw) || 0)))
        let raw = number(Some(&Value::String(raw_price.into())));
        let price = if raw.is_nan() { 0.0 } else { raw.floor().clamp(0.0, PRICE_MAX) };
        json!({ "op": op, "mapId": map_id, "buildingKey": building, "to": to, "price": price as i64,
            "keepDecor": keep_decor, "keepItems": keep_decor && keep_items, "character": who })
    } else {
        let Some(id) = door_id(books, op, map_id, building).or_else(|| a.at(2).map(|s| json!(s))) else {
            return UiRoute::Refused;
        };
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

    fn guild(v: Value, busy: bool) -> PaneBooks {
        PaneBooks { guild: Some(v), guild_busy: busy, home: None }
    }

    #[test]
    fn ranks_go_to_the_account_cut_to_their_changes() {
        let b = guild(json!({"rank": 0, "ranks": ["A", "B", "C", "D", "E", "F"]}), false);
        let (path, v) = body(r("guild", "renameRanks", &["Lord", "Knight", "Squire", "Page"], &b, Some("c1")));
        assert_eq!(path, "/v1/guilds/ranks");
        assert_eq!(v, json!({"character": "c1", "ranks": ["Lord", "Knight", "Squire", "Page"]}));
        assert_eq!(r("guild", "renameRanks", &["A", "A", "B", "C"], &b, Some("c1")), UiRoute::Window, "two the same");
        assert_eq!(r("guild", "renameRanks", &["A", "B", "C", "D"], &b, None), UiRoute::Refused);
        // six ranks: rank 5 keeps its power, and the default is the six ranks' (deposit 1..5)
        let (_, v) = body(r("guild", "setPowers", &["invite=1", "withdraw=1,5", "deposit=1,2,3"], &b, Some("c1")));
        assert_eq!(v["powers"]["withdraw"], json!([1, 5]));
        assert_eq!(v["powers"]["deposit"], json!([1, 2, 3]));
        assert!(v["powers"].get("invite").is_none(), "the default kept out");
        let (_, v) = body(r("guild", "setPowers", &[], &b, Some("c1")));
        assert_eq!(v["powers"], json!({}));
    }

    #[test]
    fn a_save_the_page_has_disabled_sends_nothing() {
        let v = json!({"rank": 0, "ranks": ["A", "B", "C", "D"], "powers": {"invite": [1]}});
        let b = guild(v.clone(), false);
        assert_eq!(r("guild", "renameRanks", &["A", "B", "C", "D"], &b, Some("c1")), UiRoute::Window, "unchanged");
        assert_eq!(r("guild", "setPowers", &["invite=1"], &b, Some("c1")), UiRoute::Window, "unchanged");
        assert!(matches!(r("guild", "setPowers", &["invite=1,2"], &b, Some("c1")), UiRoute::Account(_)));
        // an act out: every save waits, the defaults' too
        let busy = guild(v, true);
        assert_eq!(r("guild", "renameRanks", &["W", "X", "Y", "Z"], &busy, Some("c1")), UiRoute::Window);
        assert_eq!(r("guild", "setPowers", &[], &busy, Some("c1")), UiRoute::Window);
        // a reader who may not edit has no save, nor has a page never built
        let member = guild(json!({"rank": 2, "ranks": ["A", "B", "C", "D"]}), false);
        assert_eq!(r("guild", "renameRanks", &["W", "X", "Y", "Z"], &member, Some("c1")), UiRoute::Window);
        assert_eq!(r("guild", "setPowers", &["invite=1,2"], &member, Some("c1")), UiRoute::Window);
        assert_eq!(r("guild", "setPowers", &["invite=1,2"], &PaneBooks::default(), Some("c1")), UiRoute::Window);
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
        assert_eq!(body(r("homeTransfer", "accept", &["7", "3", "o1", "5"], &b, None)).1["op"], json!("accept"));
        assert_eq!(r("homeTransfer", "offer", &["7"], &b, None), UiRoute::Refused);
        assert_eq!(r("wait", "Nope", &[], &b, None), UiRoute::Refused);
        assert!(route("chat", "Send", &Args::new(&[]), &b, None).is_none());
    }

    #[test]
    fn a_house_offer_is_what_the_windows_questions_let_through() {
        let b = PaneBooks::default();
        let offer = |to: &str, price: &str, decor: &str, goods: &str| {
            r("homeTransfer", "offer", &["7", "3", to, price, decor, goods], &b, Some("c1"))
        };
        assert_eq!(body(offer("bob", "-5", "true", "false")).1["price"], json!(0));
        assert_eq!(body(offer("bob", "200000000", "true", "false")).1["price"], json!(100_000_000));
        assert_eq!(body(offer("bob", "12.9", "true", "false")).1["price"], json!(12));
        assert_eq!(body(offer("bob", "lots", "true", "false")).1["price"], json!(0));
        assert_eq!(body(offer(" bob ", "1", "true", "false")).1["to"], json!("bob"));
        assert_eq!(offer("a b!", "1", "true", "false"), UiRoute::Window, "no account name: asked again");
        assert_eq!(offer("\u{85}bob", "1", "true", "false"), UiRoute::Window, "U+0085 is no JS white space");
        assert_eq!(offer("bo", "1", "true", "false"), UiRoute::Window);
        assert_eq!(
            body(offer("bob", "1", "false", "true")).1["keepItems"],
            json!(false),
            "goods only with furnishings"
        );
        // `=5` is no door
        assert_eq!(r("homeTransfer", "cancel", &["=5", "3", "o1"], &b, None), UiRoute::Refused);
    }

    #[test]
    fn a_door_answer_sends_the_ids_the_door_holds() {
        let home = json!({"giving": 7, "offer": {"id": 5, "price": 1}});
        let b = PaneBooks { home: Some((7, 3, home)), ..PaneBooks::default() };
        assert_eq!(body(r("homeTransfer", "cancel", &["7", "3", "7"], &b, None)).1["id"], json!(7));
        assert_eq!(body(r("homeTransfer", "decline", &["7", "3", "5"], &b, None)).1["id"], json!(5));
        // another door: the press's own id
        assert_eq!(body(r("homeTransfer", "decline", &["8", "3", "o9"], &b, None)).1["id"], json!("o9"));
    }
}
