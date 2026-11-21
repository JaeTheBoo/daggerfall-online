//! The app's scene hosts' requests on the wire (see [`super`]): the open zone's drop, seizure, escrows and collects
//! (src/scenes/wildDropHost.js, wildSeizeHost.js, wildEscrowHost.js over src/net/accountClient.js accountWild), the
//! Aurum coffer's claim (src/scenes/aurumCacheHost.js), the questlines' claims (src/systems/questlines/qlLineRunner.js
//! `ask`) and the Delve's words to the dungeon's room (src/scenes/delve/delveHost.js `sendDelveWord`).
//!
//! A host's press carries what it asks (a receipt, a key, a room); the realm record's place (`at`, the session's
//! `{ id, lease, seq }`) is added here for the acts on the record. The service and the room decide every outcome.

use serde_json::{json, Map, Value};

use super::args::Args;
use super::systems::account;
use super::UiRoute;
use crate::account_routes as ar;

/// What the host routes read beyond the press.
#[derive(Debug, Default)]
pub struct HostBooks {
    /// The realm session's place on the record (src/systems/realmSaves.js `session.transact`'s `at`: `{ id, lease, seq }`),
    /// None before a join. The record's next sequence is read off each act's answer ([`HostBooks::heard_realm`]).
    pub realm: Option<Value>,
}

impl HostBooks {
    /// The realm join's answer (`/v1/realm/join`'s data): the record's place kept.
    pub fn joined(&mut self, data: &Value) {
        let id = data.get("id").and_then(Value::as_str);
        self.realm = id.map(|id| json!({ "id": id, "lease": data["lease"].clone(), "seq": data["seq"].clone() }));
    }

    /// realmGoldAct's `seq: r.data?.realm?.seq ?? at.seq`: an act's answer that moved the record moves its place.
    pub fn heard_realm(&mut self, answer: &Value) {
        let seq = answer.pointer("/data/realm/seq").filter(|s| s.is_number());
        if let (Some(at), Some(seq)) = (self.realm.as_mut(), seq) {
            at["seq"] = seq.clone();
        }
    }
}

/// The account routes whose answers go back to the app's scene hosts ([`crate::intent::NetWorld::take_host_answers`]).
pub const HOST_ANSWERS: [&str; 7] = [
    "accountWild.fall",
    "accountWild.escrows",
    "accountWild.reclaim",
    "accountWild.collect",
    "accountAurumCache.claim",
    "accountQuestlines.claim",
    "accountGuilds.arms",
];

/// systems/wild/wildDeath.js wildFallWords: the words this game applies to a drop (WILD_FALL_PACKS, WILD_FALL_LETTERS).
const FALL_WORDS: (i64, i64) = (1, 1);

/// The JS keeps the living world's caravans and the tamed dragon's keep on its own page: no request leaves for them.
const CARAVAN: &str = "caravanHost.js: the living world's escort, run on the JS page (no wire send)";
const DRAGON: &str = "dragonKeepHost.js: the keep's law, run on the JS page (no wire send)";

/// A room claim's frame as the app builds it: `t` "claim", its word naming a layout body (`corpse:N`) and one claim.
fn claim_frame_ok(f: &Value) -> bool {
    let w = &f["w"];
    let corpse = w["k"].as_str().and_then(|k| k.strip_prefix("corpse:"));
    f["t"] == "claim"
        && corpse.is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        && w["q"].as_array().is_some_and(|q| q.len() == 1 && q[0]["id"].is_string())
}

/// The route for `screen`'s `verb`, or None when `screen` is not one of the app's scene hosts'.
pub fn route(screen: &str, verb: &str, a: &Args, books: &HostBooks) -> Option<UiRoute> {
    let r = match (screen, verb) {
        ("wild", _) => wild(verb, a, books),
        ("aurum", "claim") => match a.at(0) {
            // shortcut: no cache proof (src/net/cacheProof.js cacheProofFor) is kept in the app; the service then asks
            // the dungeon's own proof. Send it once the app keeps the proof the dungeon's walk earns.
            Some(id) => account(ar::account_aurum_cache_claim(&json!(id), &Value::Null, &Value::Null)),
            None => UiRoute::Refused,
        },
        ("aurum", "kept") => UiRoute::Local("aurumCacheHost.js keepId: this week's note on the device"),
        ("quest", "claim") => match a.at(0).and_then(|b| serde_json::from_str::<Value>(b).ok()) {
            Some(body) if body.is_object() => account(ar::account_questlines_claim(&body)),
            _ => UiRoute::Refused,
        },
        ("delve", "word") => match a.at(0).and_then(|w| serde_json::from_str::<Value>(w).ok()) {
            Some(word) if word.is_object() => UiRoute::RelaySend { send: "send_delve", arg: word },
            _ => UiRoute::Refused,
        },
        // roomLootHost.js: a take on a layout body (`corpse:N`, the server's container) leaves as the claim frame the
        // app built off its room state (gsBodyHost.js claim): the game server judges it
        ("room", "claim") => match a.at(0).and_then(|f| serde_json::from_str::<Value>(f).ok()) {
            Some(f) if claim_frame_ok(&f) => UiRoute::Gs(f),
            _ => UiRoute::Refused,
        },
        // guildArmsBook.js _askNow: the tags whose arms the armlets want, as a JSON list
        ("guildarms", "ask") => match a.at(0).and_then(|t| serde_json::from_str::<Value>(t).ok()) {
            Some(tags) if tags.is_array() => account(ar::account_guilds_arms(&tags)),
            _ => UiRoute::Refused,
        },
        // witchesHost.js townOfferings: the town under me asked for its Hearth Offerings (festivalClient.js `town`)
        ("festival", "offerings") => match a.at(0).and_then(|m| m.parse::<i64>().ok()) {
            Some(map_id) => account(ar::account_festival_town(&json!(map_id))),
            None => UiRoute::Refused,
        },
        ("caravan", _) => UiRoute::Unported(CARAVAN),
        ("dragon", _) => UiRoute::Unported(DRAGON),
        ("aurum" | "quest" | "delve" | "room" | "guildarms", _) => UiRoute::Refused,
        _ => return None,
    };
    Some(r)
}

/// The open zone's asks (src/net/accountClient.js accountWild). An act on the record waits for a realm session, as
/// the JS's `realmSession` gate does.
// shortcut: one asking per press (realmGoldAct retries a lost answer up to REALM_ACT_TRIES and checkpoints the save
// around it); the hosts ask again on their own clocks. Port the act's retry with the realm session's save.
fn wild(verb: &str, a: &Args, b: &HostBooks) -> UiRoute {
    let at = b.realm.clone();
    let receipt = |i| a.at(i).map(|r| serde_json::from_str::<Value>(r).unwrap_or_else(|_| json!(r)));
    let collect = |o: &mut Map<String, Value>, i| {
        if a.at(i) == Some("1") {
            o.insert("collect".into(), json!(1));
        }
    };
    match (verb, at) {
        // wildDropHost.js wildTakeDrop: my own fall's drop, against the relay's receipt, in the room my remains lie in
        ("drop", Some(at)) => match (receipt(0), a.at(1)) {
            (Some(rc), Some(room)) => {
                let mut o = Map::new();
                o.insert("receipt".into(), rc);
                o.insert("realm".into(), at);
                o.insert("room".into(), json!(room));
                collect(&mut o, 2);
                o.insert("packs".into(), json!(FALL_WORDS.0));
                o.insert("letters".into(), json!(FALL_WORDS.1));
                account(ar::account_wild_fall(&Value::Object(o)))
            }
            _ => UiRoute::Refused,
        },
        // wildSeizeHost.js: a fall I won whose fallen let the grace go by (not an act on my record)
        ("fall", _) => match (receipt(0), a.at(1)) {
            (Some(rc), Some(room)) => {
                let mut o = Map::new();
                o.insert("receipt".into(), rc);
                o.insert("room".into(), json!(room));
                collect(&mut o, 2);
                account(ar::account_wild_fall(&Value::Object(o)))
            }
            _ => UiRoute::Refused,
        },
        ("escrows", Some(at)) => account(ar::account_wild_escrows(&json!({ "character": at["id"] }))),
        ("reclaim", Some(at)) => match a.at(0) {
            Some(r) => account(ar::account_wild_reclaim(&json!({ "r": r, "realm": at }))),
            None => UiRoute::Refused,
        },
        // `free`: the weight the pack has left (entityMaxEncumbrance - carriedWeight), which the service reads to pay a
        // policy's gold as coin or as a letter; sent when the host passes it
        ("collect", Some(at)) => match a.at(0) {
            Some(cr) => {
                let mut o = json!({ "receipt": cr, "realm": at });
                if let Some(free) = a.f64("free", 1) {
                    o["free"] = json!(free);
                }
                account(ar::account_wild_collect(&o))
            }
            None => UiRoute::Refused,
        },
        ("drop" | "escrows" | "reclaim" | "collect", None) => UiRoute::Window,
        _ => UiRoute::Refused,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(screen: &str, verb: &str, args: &[&str], b: &HostBooks) -> UiRoute {
        let all: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        route(screen, verb, &Args::new(&all), b).unwrap()
    }

    fn body(route: UiRoute) -> (String, Value) {
        match route {
            UiRoute::Account(a) => (a.path, a.body.unwrap_or(Value::Null)),
            other => panic!("not an account ask: {other:?}"),
        }
    }

    fn joined() -> HostBooks {
        let mut b = HostBooks::default();
        b.joined(&json!({ "id": "char-14", "lease": "l-1", "seq": 3 }));
        b
    }

    #[test]
    fn my_drop_is_an_act_on_the_record_and_waits_for_a_session() {
        let rc = r#"{"r":"k1","s":"sig"}"#;
        assert_eq!(r("wild", "drop", &[rc, "w1"], &HostBooks::default()), UiRoute::Window, "no realm session");
        let (path, b) = body(r("wild", "drop", &[rc, "w1"], &joined()));
        assert_eq!(path, "/v1/wild/fall");
        assert_eq!(
            b,
            json!({ "receipt": { "r": "k1", "s": "sig" }, "realm": { "id": "char-14", "lease": "l-1", "seq": 3 },
                "room": "w1", "packs": 1, "letters": 1 })
        );
    }

    #[test]
    fn a_seizure_names_its_room_and_the_collect_where_signed() {
        let (path, b) = body(r("wild", "fall", &["rc1", "w2", "1", "4.5", "0", "2"], &HostBooks::default()));
        assert_eq!(path, "/v1/wild/fall");
        assert_eq!(b, json!({ "receipt": "rc1", "room": "w2", "collect": 1 }));
        let (_, b) = body(r("wild", "fall", &["rc1", "w2", "0"], &HostBooks::default()));
        assert_eq!(b, json!({ "receipt": "rc1", "room": "w2" }));
    }

    #[test]
    fn escrows_reclaims_and_collects_carry_the_records_place() {
        let b = joined();
        assert_eq!(body(r("wild", "escrows", &[], &b)), ("/v1/wild/escrows".into(), json!({ "character": "char-14" })));
        let (path, v) = body(r("wild", "reclaim", &["e1"], &b));
        assert_eq!((path.as_str(), &v["r"], &v["realm"]["seq"]), ("/v1/wild/reclaim", &json!("e1"), &json!(3)));
        let (path, v) = body(r("wild", "collect", &["cr1", "free=12.5"], &b));
        assert_eq!(path, "/v1/wild/collect");
        assert_eq!((&v["receipt"], &v["free"]), (&json!("cr1"), &json!(12.5)));
    }

    #[test]
    fn a_towns_offerings_are_asked_by_its_map_id() {
        let b = HostBooks::default();
        assert_eq!(
            body(r("festival", "offerings", &["2051"], &b)),
            ("/v1/festival/town".into(), json!({ "mapId": 2051 }))
        );
        assert_eq!(r("festival", "offerings", &["x"], &b), UiRoute::Refused);
    }

    #[test]
    fn the_records_place_moves_with_each_answer() {
        let mut b = joined();
        b.heard_realm(&json!({ "ok": true, "data": { "realm": { "seq": 4 } } }));
        assert_eq!(b.realm.as_ref().unwrap()["seq"], 4);
        b.heard_realm(&json!({ "ok": true, "data": {} }));
        assert_eq!(b.realm.as_ref().unwrap()["seq"], 4, "unsaid, it did not move");
    }

    #[test]
    fn the_coffer_the_claims_and_the_delve_word() {
        let b = HostBooks::default();
        assert_eq!(body(r("aurum", "claim", &["d:1"], &b)), ("/v1/aurum/cache".into(), json!({ "id": "d:1" })));
        let claim = r#"{"line":"l1","step":0,"phase":"open"}"#;
        let (path, v) = body(r("quest", "claim", &[claim], &b));
        assert_eq!((path.as_str(), v), ("/v1/ql/claim", json!({ "line": "l1", "step": 0, "phase": "open" })));
        assert_eq!(r("quest", "claim", &["not json"], &b), UiRoute::Refused);
        let w = json!({ "k": "pl", "h": 7, "e": 0, "s": [] });
        assert_eq!(r("delve", "word", &[&w.to_string()], &b), UiRoute::RelaySend { send: "send_delve", arg: w });
        let claim =
            json!({ "t": "claim", "w": { "k": "corpse:3", "g": 1, "q": [{ "id": "me:s:1", "p": 0, "n": 1 }] } });
        assert_eq!(r("room", "claim", &[&claim.to_string()], &b), UiRoute::Gs(claim));
        let enc = json!({ "t": "claim", "w": { "k": "enc:3", "q": [{ "id": "me:s:1" }] } });
        assert_eq!(r("room", "claim", &[&enc.to_string()], &b), UiRoute::Refused, "only a layout body's");
        assert!(matches!(r("caravan", "hire", &["t1"], &b), UiRoute::Unported(_)));
        assert!(matches!(r("dragon", "ride", &[], &b), UiRoute::Unported(_)));
        assert!(route("bank", "x", &Args::new(&[]), &b).is_none());
    }
}
