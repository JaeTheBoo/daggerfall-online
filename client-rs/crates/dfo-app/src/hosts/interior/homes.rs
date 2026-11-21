//! src/systems/online/onlineHomes.js createOnlineHomes: each town's homes as the account service last answered,
//! asked again once its answer is older than HOME_TOWN_TTL_MS, and after a failure on homeRetryMs's wait. The door's
//! words (homeLockedLine, homeOwnerLines, homeEntryLine) are onlineHomes.js's.
//! CLIENT-DECIDES: nothing here claims or changes a home; the service answers every ask.

use std::collections::{HashMap, HashSet};

use dfo_net::account_routes::{account_homes_entry, account_homes_town, Ask};
use dfo_realm::online::homes::{home_building_key_ok, home_map_id_ok, home_retry_ms, HOME_TOWN_TTL_MS};
use serde_json::{json, Value};

/// src/net/homeLaw.js HOME_ENTRIES, and onlineHomes.js HOME_ENTRY_WORDS.
pub const HOME_ENTRIES: [(&str, &str); 4] =
    [("private", "Only me"), ("party", "My party"), ("public", "Anyone"), ("guild", "My guild")];
/// The keyed boxes' hosts: the owner's menu, and who may enter.
pub const MENU: &str = "home-door";
pub const ENTRY: &str = "home-entry";

/// The towns heard, the asks out, and the lines the answers say.
#[derive(Default)]
pub struct Homes {
    towns: HashMap<u32, (f64, HashMap<u64, Value>)>,
    asking: HashSet<u32>,
    failed: HashMap<u32, (f64, f64)>,
    /// The account asks to send (the driver sends them and hands each answer to [`Homes::heard`]).
    pub asks: Vec<Ask>,
    /// The character playing (`character()`): its tenancies ride the town's answer, and `own` is read against it.
    pub character: Option<String>,
    /// Lines for the HUD.
    pub says: Vec<String>,
    /// A room's placed pieces as the service last listed them: its town, its building key, the pieces
    /// (decorLaw.js decorPieceOf over `data.pieces`, as homeDecorShownHere lets them stand).
    pub decor: Option<(u32, u64, Vec<Value>)>,
}

fn entry_word(entry: &str) -> &'static str {
    HOME_ENTRIES.iter().find(|(e, _)| *e == entry).map_or(HOME_ENTRIES[0].1, |(_, w)| w)
}

/// `homeEntryLine`.
pub fn home_entry_line(entry: &str) -> String {
    format!("Who may enter: {}.", entry_word(entry))
}
/// `homeLockedLine`.
pub fn home_locked_line(home: &Value) -> String {
    match home["hall"]["name"].as_str() {
        Some(name) => format!("This is the hall of {name}. Its doors open to its members."),
        None => format!("This is {}'s home. The door is locked.", home["owner"].as_str().unwrap_or_default()),
    }
}
/// `homeOwnerLines`.
pub fn home_owner_lines(home: &Value) -> Vec<String> {
    vec!["This is your home.".into(), home_entry_line(home["entry"].as_str().unwrap_or_default())]
}

/// A town row as `ensure` keeps it (its loose record, the entry put in HOME_ENTRIES), or None for a row it drops.
fn row_of(h: &Value) -> Option<(u64, Value)> {
    if !home_building_key_ok(h.get("buildingKey")) || !h["owner"].is_string() {
        return None;
    }
    let mut r = h.clone();
    if !HOME_ENTRIES.iter().any(|(e, _)| h["entry"] == *e) {
        r["entry"] = json!(HOME_ENTRIES[0].0);
    }
    Some((h["buildingKey"].as_f64()? as u64, r))
}

impl Homes {
    /// `ensure`: ask for a town unless its answer is fresh, one ask in flight a town; whether the town is known.
    pub fn ensure(&mut self, map_id: u32, now_ms: f64, force: bool) -> bool {
        if !home_map_id_ok(Some(&json!(map_id))) {
            return false;
        }
        let had = self.towns.get(&map_id).map(|t| t.0);
        if !force && had.is_some_and(|at| now_ms - at < HOME_TOWN_TTL_MS) {
            return true;
        }
        if self.asking.contains(&map_id) {
            return had.is_some();
        }
        if let Some((at, n)) = self.failed.get(&map_id) {
            if !force && now_ms - at < home_retry_ms(*n) {
                return had.is_some();
            }
        }
        let who = self.character.as_ref().map_or(Value::Null, |c| json!(c));
        if let Ok(a) = account_homes_town(&json!(map_id), &who) {
            self.asks.push(a);
            self.asking.insert(map_id);
        }
        had.is_some()
    }

    /// `known`.
    #[cfg(test)]
    pub fn known(&self, map_id: u32) -> bool {
        self.towns.contains_key(&map_id)
    }

    /// `homeAt`: the home a building is, `own` read against the character playing; a deed held for it is none.
    pub fn home_at(&self, map_id: u32, key: u64) -> Option<Value> {
        let row = self.towns.get(&map_id)?.1.get(&key)?;
        let (mine, deed) = (row["mine"] == true, row["deed"] == true);
        if mine && deed && self.character.is_some() && row["character"].as_str() == self.character.as_deref() {
            return None;
        }
        let mut h = row.clone();
        h["own"] = json!(mine && !deed);
        Some(h)
    }

    /// worldModes.js's room list ask (accountDecor.list): the pieces placed in a home's room.
    pub fn list_decor(&mut self, map_id: u32, key: u64) {
        if let Ok(a) =
            dfo_net::account_routes::account_decor_list(&json!(map_id), &json!(key), &json!(false), &json!(false))
        {
            self.asks.push(a);
        }
    }

    /// openHomeEntryMenu's pick: who may walk in, asked of the service.
    pub fn set_entry(&mut self, map_id: u32, key: u64, entry: &str) {
        if let Ok(a) = account_homes_entry(&json!(map_id), &json!(key), &json!(entry)) {
            self.asks.push(a);
        }
    }

    /// An account answer: a town's homes, or an entry set (its line said, and the town asked again).
    pub fn heard(&mut self, ask: &Ask, v: &Value, now_ms: f64) {
        let Some(map_id) = ask.body.as_ref().and_then(|b| b["mapId"].as_u64()).map(|m| m as u32) else { return };
        match ask.route {
            "accountDecor.list" => {
                let Some(list) = v["data"]["pieces"].as_array().filter(|_| v["ok"] == true) else { return };
                let key = ask.body.as_ref().and_then(|b| b["buildingKey"].as_u64()).unwrap_or(0);
                // homeDecorShownHere: a home voted down stands its hired trader alone, but to its insiders
                let seen = self.home_at(map_id, key).map(|h| dfo_seats::home_vote::HomeSeen {
                    mine: h["mine"] == true,
                    member: h["member"] == true,
                    insider: h["insider"] == true,
                    score: h["score"].clone(),
                });
                let shown = dfo_seats::home_vote::home_decor_shown(seen.as_ref());
                let pieces = list.iter().filter_map(|p| dfo_tail::decor::law::decor_piece_of(Some(p)));
                let pieces =
                    pieces.filter(|p| shown || dfo_seats::home_vote::decor_stays_shunned(p["station"].as_str()));
                self.decor = Some((map_id, key, pieces.collect()));
            }
            "accountHomes.town" => {
                self.asking.remove(&map_id);
                let list = if v["ok"] == true { v["data"]["homes"].as_array() } else { None };
                let Some(list) = list else {
                    let n = self.failed.get(&map_id).map_or(0.0, |f| f.1) + 1.0;
                    self.failed.insert(map_id, (now_ms, n));
                    return;
                };
                self.towns.insert(map_id, (now_ms, list.iter().filter_map(row_of).collect()));
                self.failed.remove(&map_id);
            }
            "accountHomes.entry" => {
                if v["ok"] == true {
                    let entry = ask.body.as_ref().and_then(|b| b["entry"].as_str()).unwrap_or_default();
                    self.says.push(home_entry_line(entry));
                } else {
                    let e = v["error"].as_str().unwrap_or("server");
                    self.says.push(dfo_net::account::account_refusal_text(e).into());
                }
                self.ensure(map_id, now_ms, true);
            }
            _ => {}
        }
    }
}

/// What a home's door does with a press, before Daggerfall's lock ladder.
#[derive(Clone, Debug, PartialEq)]
pub enum Rung {
    /// No home's word: the ladder, opened where the home lets this player in (`homeOpen`).
    Ladder { open: bool },
    /// A home that shuts this player out: its line.
    Locked(String),
    /// The owner's menu at their own door (Info).
    Menu(crate::hosts::windows::HostBox),
}

/// The press a door asks of [`door_rung`].
pub struct DoorAsk {
    pub map_id: u32,
    pub key: u64,
    pub building_type: f64,
    pub faction_id: f64,
    pub info: bool,
    pub steal: bool,
    pub is_bash: bool,
    pub now_ms: f64,
    /// The party's names (`host.partyNames`).
    pub party: Vec<String>,
}

/// worldModes.js activateStaticDoor's home rungs (homeDoorAnswer, homeLockedLine, homeDoorPrompt's owner menu).
/// A town not heard yet falls through to the ladder (the JS waits HOME_ASK_WAIT_MS first; the ask still goes out).
pub fn door_rung(homes: &mut Homes, a: &DoorAsk) -> Rung {
    use dfo_realm::online::homes::{hall_managed, home_candidate, home_door_answer, home_door_prompt, Door, Press};
    let bd = json!({ "buildingKey": a.key, "buildingType": a.building_type, "factionId": a.faction_id });
    if !home_candidate(&bd) {
        return Rung::Ladder { open: false };
    }
    homes.ensure(a.map_id, a.now_ms, false);
    let home = homes.home_at(a.map_id, a.key);
    let may = home.as_ref().is_some_and(|h| {
        let d = dfo_seats::home::HomeDoor {
            hall: h["hall"].is_object(),
            member: h["member"] == true,
            mine: h["mine"] == true,
            entry: h["entry"].as_str().unwrap_or_default().into(),
            owner: h["owner"].as_str().unwrap_or_default().into(),
            tenant: h["tenant"].as_f64().unwrap_or(f64::NAN),
            guildmate: h["guildmate"] == true,
        };
        dfo_seats::home::home_may_enter(Some(&d), &a.party, (a.now_ms / 1000.0).floor())
    });
    // shortcut: no quest machine stands in the client, so the quest rung (questSiteHere) is never met
    let door = home_door_answer(home.as_ref(), may, false);
    if door == Door::Locked {
        return Rung::Locked(home_locked_line(home.as_ref().unwrap_or(&Value::Null)));
    }
    let mode = if a.info {
        "info"
    } else if a.steal {
        "steal"
    } else {
        "grab"
    };
    // shortcut: the house's online price (homeOfferPrice) is not read, so no offer is asked
    let p = Press {
        door,
        mode,
        price: 0.0,
        declined: false,
        asked: false,
        is_bash: a.is_bash,
        hall_menu: hall_managed(home.as_ref()),
    };
    if home_door_prompt(p) == Some("menu") {
        let lines = home_owner_lines(home.as_ref().unwrap_or(&Value::Null));
        let options = [("KeyG", "G - go in"), ("KeyW", "W - who may enter"), ("Escape", "Esc - close")];
        let options = options.iter().map(|(c, l)| ((*c).into(), (*l).into())).collect();
        return Rung::Menu(crate::hosts::windows::HostBox { screen: MENU, lines, options });
    }
    Rung::Ladder { open: door != Door::None }
}

/// openHomeEntryMenu's box: who may enter, the current word, a digit a choice.
pub fn entry_box(current: &str) -> crate::hosts::windows::HostBox {
    let mut options: Vec<(String, String)> = HOME_ENTRIES
        .iter()
        .enumerate()
        .map(|(i, (_, w))| (format!("Digit{}", i + 1), format!("{} - {w}", i + 1)))
        .collect();
    options.push(("Escape".into(), "Esc - close".into()));
    let lines = vec!["Who may enter your home?".into(), home_entry_line(current)];
    crate::hosts::windows::HostBox { screen: ENTRY, lines, options }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask_for(homes: &mut Homes, map_id: u32) -> Ask {
        assert!(!homes.ensure(map_id, 0.0, false));
        homes.asks.pop().expect("a town ask")
    }

    #[test]
    fn a_town_heard_names_its_homes_and_their_doors() {
        let mut h = Homes { character: Some("c1".into()), ..Default::default() };
        // a town past the Bay counts as any other
        let a = ask_for(&mut h, 1_500_123);
        assert_eq!(a.route, "accountHomes.town");
        let homes = json!([
            { "buildingKey": 77, "owner": "Ana", "entry": "bogus" },
            { "buildingKey": 78, "owner": "Me", "mine": true, "entry": "public" },
        ]);
        h.heard(&a, &json!({ "ok": true, "data": { "homes": homes } }), 1.0);
        assert!(h.known(1_500_123) && h.ensure(1_500_123, 2.0, false) && h.asks.is_empty());
        let ana = h.home_at(1_500_123, 77).expect("a home");
        assert_eq!((ana["entry"].as_str(), ana["own"].as_bool()), (Some("private"), Some(false)));
        let ask = |key, info| DoorAsk {
            map_id: 1_500_123,
            key,
            building_type: 17.0,
            faction_id: 0.0,
            info,
            steal: false,
            is_bash: false,
            now_ms: 2.0,
            party: vec![],
        };
        assert_eq!(door_rung(&mut h, &ask(77, false)), Rung::Locked("This is Ana's home. The door is locked.".into()));
        assert!(matches!(door_rung(&mut h, &ask(78, true)), Rung::Menu(b) if b.lines[1] == "Who may enter: Anyone."));
        assert_eq!(door_rung(&mut h, &ask(78, false)), Rung::Ladder { open: true });
        assert_eq!(door_rung(&mut h, &ask(79, false)), Rung::Ladder { open: false });
    }

    #[test]
    fn a_rooms_pieces_are_read_and_a_shunned_home_keeps_its_trader_alone() {
        let mut h = Homes::default();
        let a = ask_for(&mut h, 7);
        let homes = json!([{ "buildingKey": 77, "owner": "Ana", "score": -50 }]);
        h.heard(&a, &json!({ "ok": true, "data": { "homes": homes } }), 0.0);
        h.list_decor(7, 77);
        let list = h.asks.pop().expect("a list ask");
        assert_eq!(list.route, "accountDecor.list");
        let piece = |id: &str, station: Value| json!({ "id": id, "model": 41000, "pos": [1.0, 0.0, 2.0], "rot": [0, 0, 0], "scale": 1, "paid": 0, "station": station });
        let pieces = json!([piece("a", Value::Null), piece("t", json!("vendor"))]);
        h.heard(&list, &json!({ "ok": true, "data": { "pieces": pieces } }), 0.0);
        let (map, key, got) = h.decor.take().expect("the room's pieces");
        assert_eq!((map, key, got.len(), got[0]["id"].as_str()), (7, 77, 1, Some("t")));
    }

    #[test]
    fn an_unanswered_town_waits_before_it_is_asked_again() {
        let mut h = Homes::default();
        let a = ask_for(&mut h, 42);
        h.heard(&a, &json!({ "ok": false, "error": "server" }), 0.0);
        assert!(!h.ensure(42, 5_000.0, false) && h.asks.is_empty());
        assert!(!h.ensure(42, 10_000.0, false) && h.asks.len() == 1);
    }
}
