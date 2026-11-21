//! The trade panels' realm acts through the character's home (pkg-panels-trade): the Work tab's commission fill
//! (src/net/writBook.js fulfil through src/net/marketBook.js realmPieceAct), a trader's buy (src/scenes/vendorHost.js
//! vendorBuy -> marketBook.js buy's gold buy) and a piece put up at a trader (vendorHost.js vendorPut -> marketBook.js
//! postGood). Each is src/systems/realmSaves.js realmGoldAct over the home's session (src/systems/realmHome.js
//! `transact` -> lendOnce): the home lends its lease (`lend` -> `lent`), the account door is asked with
//! `realm: { id, lease, seq }`, and the lease goes back (`acted` -> `back`). Sans-IO: the driver sends the frames and the
//! asks these answer, and hands back the home's frames and the service's answer.
// realmHome.js lendOnce asks the lend again on `busy` (LEND_ASKS, ACT_RETRY_MS apart) and realmSaves.js realmGoldAct
// asks the door again on a transient word (REALM_ACT_TRIES, REALM_ACT_RETRY_MS more each time) under the same lease.
// The piece an act moves is held out of the device's save by the driver while the lease is out (realmPieceAct's
// take/putBack), and given back on a refusal (dfo-app online/driver.rs trade_held).

use serde_json::{json, Value};

use super::Ask;
use crate::js::stringify;

/// realmHome.js LEND_ASKS.
pub const LEND_ASKS: u32 = 3;
/// realmHome.js ACT_RETRY_MS.
pub const ACT_RETRY_MS: f64 = 1_000.0;
/// realmSaves.js REALM_ACT_TRIES.
pub const REALM_ACT_TRIES: u32 = 4;
/// realmSaves.js REALM_ACT_RETRY_MS.
pub const REALM_ACT_RETRY_MS: f64 = 1_000.0;
/// realmSaves.js REALM_ACT_TRANSIENT.
pub const REALM_ACT_TRANSIENT: [&str; 3] = ["offline", "server", "rate"];
/// The market's collect: its answer IS the piece (realmGoldAct `needsAnswer`).
pub const COLLECT_PATH: &str = "/v1/market/collect";

/// What a home frame, an answer or the clock meant for the act on its way.
#[derive(Debug, Clone, PartialEq)]
pub enum LendStep {
    /// The lease is lent: ask the account door with this request (the record's place in its body's `realm`).
    Call(Box<Ask>),
    /// The home would not lend (`no`), in its word.
    Refused(String),
    /// The lease is back; the act is over.
    Back,
    /// A frame for the home (a lend asked again, or the `acted` that gives the lease back).
    Send(String),
    /// The act's outcome (realmGoldAct's answer): the request and its answer. `unknown` answers mean nothing moved
    /// that this page knows of.
    Settled(Box<(Ask, Value)>),
    /// Heard, and waiting on the clock.
    Wait,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Due {
    Lend,
    Call,
}

#[derive(Debug, Clone)]
struct Lent {
    n: i64,
    ask: Ask,
    /// The record's sequence the lease was lent at, and the lease, once lent.
    seq: Option<i64>,
    lease: Option<String>,
    /// Whether the door was asked.
    called: bool,
    lends: u32,
    calls: u32,
    due: Option<(f64, Due)>,
}

impl Lent {
    fn call(&self, id: &str) -> Ask {
        let mut ask = self.ask.clone();
        let mut body = ask.body.take().unwrap_or_else(|| json!({}));
        body["realm"] = json!({ "id": id, "lease": self.lease, "seq": self.seq });
        ask.body = Some(body);
        ask
    }
}

/// The lends this page asks of the home for the trade panels' acts.
#[derive(Debug, Default, Clone)]
pub struct TradeLend {
    /// The character the home holds (its id, `at.id`).
    pub id: String,
    n: i64,
    on: Option<Lent>,
}

impl TradeLend {
    /// Whether an act is on its way (realmHome.js `holding`).
    pub fn busy(&self) -> bool {
        self.on.is_some()
    }

    /// The `lend` frame for `ask` (lendOnce `link.send({ t: 'lend', n })`), or the `busy` word while another is out.
    pub fn ask(&mut self, ask: Ask) -> Result<String, &'static str> {
        if self.on.is_some() {
            return Err("busy");
        }
        // CLIENT-DECIDES: the lend numbers run high so they never meet the home session's own (realm_session.rs).
        self.n += 1;
        let n = 1_000_000 + self.n;
        self.on = Some(Lent { n, ask, seq: None, lease: None, called: false, lends: 1, calls: 0, due: None });
        Ok(stringify(&json!({ "t": "lend", "n": n })))
    }

    /// A text frame from the home at `now` (ms): what it means for the lend on its way, if anything.
    pub fn heard(&mut self, text: &str, now: f64) -> Option<LendStep> {
        let f: Value = serde_json::from_str(text).ok()?;
        let id = self.id.clone();
        let on = self.on.as_mut()?;
        if f["n"].as_i64() != Some(on.n) && f["t"] != "lost" {
            return None;
        }
        match f["t"].as_str()? {
            "lent" if !on.called => {
                let (Some(lease), Some(seq)) = (f["lease"].as_str(), f["seq"].as_i64()) else {
                    let ask = on.ask.clone();
                    self.on = None;
                    return Some(LendStep::Settled(Box::new((ask, json!({ "ok": false, "error": "offline" })))));
                };
                on.seq = Some(seq);
                on.lease = Some(lease.to_string());
                on.called = true;
                on.calls = 1;
                Some(LendStep::Call(Box::new(on.call(&id))))
            }
            // lendOnce: a home lending to another ask says `busy`; the lend is asked again, ACT_RETRY_MS on
            // CLIENT-DECIDES: no jitter on the wait (the JS's 0.75..1.25).
            "no" if !on.called && f["why"] == "busy" && on.lends < LEND_ASKS => {
                on.lends += 1;
                on.due = Some((now + ACT_RETRY_MS, Due::Lend));
                Some(LendStep::Wait)
            }
            "no" if !on.called => {
                let ask = on.ask.clone();
                self.on = None;
                let why = crate::realm_session::home_word(f["why"].as_str());
                Some(LendStep::Settled(Box::new((ask, json!({ "ok": false, "error": why, "refused": true })))))
            }
            "back" | "no" | "lost" => {
                self.on = None;
                Some(LendStep::Back)
            }
            _ => None,
        }
    }

    /// The clock at `now` (ms): a lend or a door asked again once its wait is over.
    pub fn tick(&mut self, now: f64) -> Option<LendStep> {
        let id = self.id.clone();
        let on = self.on.as_mut()?;
        let (at, due) = on.due?;
        if now < at {
            return None;
        }
        on.due = None;
        Some(match due {
            Due::Lend => LendStep::Send(stringify(&json!({ "t": "lend", "n": on.n }))),
            Due::Call => LendStep::Call(Box::new(on.call(&id))),
        })
    }

    /// The service's answer to the lent ask at `now`: a transient word asks again under the same lease; else the
    /// `acted` frame that gives the lease back at the sequence the record stands at (realmGoldAct: `data.realm.seq` on
    /// a yes, else where it was lent), then the outcome. Empty for another ask.
    pub fn answered(&mut self, ask: &Ask, answer: &Value, now: f64) -> Vec<LendStep> {
        let Some(on) = self.on.as_mut().filter(|o| o.called && o.ask.path == ask.path && o.due.is_none()) else {
            return Vec::new();
        };
        let lent = on.seq.unwrap_or(0);
        let ok = answer["ok"] == json!(true);
        let err = answer["error"].as_str().unwrap_or("");
        let needs = on.ask.path == COLLECT_PATH;
        let mut out = answer.clone();
        if !ok {
            if err == "seq" {
                // realmGoldAct: one on from where it was lent, asked before, is this act landed; else only a join reads it
                let landed = on.calls > 1 && answer["seq"].as_i64() == Some(lent + 1) && !needs;
                out = if landed {
                    json!({ "ok": true, "landed": true, "data": { "realm": { "seq": lent + 1 } } })
                } else {
                    json!({ "ok": false, "error": "offline", "unknown": true })
                };
            } else if REALM_ACT_TRANSIENT.contains(&err) {
                if on.calls < REALM_ACT_TRIES {
                    on.due = Some((now + REALM_ACT_RETRY_MS * f64::from(on.calls), Due::Call));
                    on.calls += 1;
                    return vec![LendStep::Wait];
                }
                out = json!({ "ok": false, "error": "offline", "unknown": true });
            }
        }
        let good = out["ok"] == json!(true);
        let seq = out["data"]["realm"]["seq"].as_i64().filter(|s| good && *s > lent).unwrap_or(lent);
        vec![
            LendStep::Send(stringify(&json!({ "t": "acted", "n": on.n, "seq": seq }))),
            LendStep::Settled(Box::new((on.ask.clone(), out))),
        ]
    }
}

/// marketBook.js collectGood: the collect of a piece the service put on the road for this character (bought, or come
/// back off a trader), asked under the lease, `landed` said (`door.collect(me, delivery, rid, at, { landed: true })`).
pub fn collect_ask(b: &mut super::social::SocialBooks, delivery: &str) -> Option<Ask> {
    let c = b.character.clone()?;
    let rid = b.rids.fresh('k')?;
    crate::account_routes::account_market_collect(
        &json!(c),
        &json!(delivery),
        &json!(rid),
        &Value::Null,
        &json!({ "landed": true }),
    )
    .ok()
}

/// The trade panels' presses that are realm acts, as the account request each makes (its body without `realm`), or
/// None for any other press. `Some(None)` for one of them that cannot be asked (a missing field, no character).
pub fn realm_act(
    ask: &dfo_intent::UiAsk,
    b: &mut super::social::SocialBooks,
    vendors: Option<&Value>,
) -> Option<Option<Ask>> {
    use crate::account_routes as ar;
    let arg = |i: usize| ask.args.get(i).map(String::as_str);
    let ch = b.character.clone();
    Some(match (ask.screen.as_str(), ask.verb.as_str()) {
        // writBook.js fulfil({ region, commission, provenance, wear }, piece): `{ character, ...req, rid: mintWritRid() }`
        ("guildwork", "Fill") => {
            let (Some(c), Some(region), Some(id), Some(prov)) = (ch, b.region, arg(0), arg(1)) else {
                return Some(None);
            };
            let wear = arg(2).and_then(|w| w.parse::<f64>().ok()).unwrap_or(0.0);
            let rid = b.rids.fresh('w')?;
            ar::account_writs_fulfil(&json!({ "character": c, "region": region, "commission": id,
                "provenance": prov, "wear": wear, "rid": rid }))
            .ok()
        }
        // vendorHost.js vendorBuy: buy({ region, listing, units: 1, max: price, hubs, currency: 'gold', vendor })
        ("vendors", "Buy") => {
            let (Some(c), Some(id)) = (ch, arg(0)) else { return Some(None) };
            let data = vendors.map(|v| &v["data"]);
            let row = data.and_then(|d| d["rows"].as_array()).and_then(|r| r.iter().find(|r| r["id"] == json!(id)));
            let Some(row) = row else { return Some(None) };
            // the stall's trader; a row of the region's traders carries its own (marketVendors' `vendor`)
            let vendor = data.map(|d| &d["vendor"]).filter(|v| !v.is_null()).unwrap_or(&row["vendor"]).clone();
            let rid = b.rids.fresh('k')?;
            // vendorBuy: `const hub = marketHubs()[row.region]`, the hubs as they stand (SocialBooks::market_hubs)
            let key = crate::js::stringify(&row["region"]);
            let hubs = match b.market_hubs.get(&key) {
                Some(h) if !h.is_null() => json!({ key: h }),
                _ => json!({}),
            };
            ar::account_market_buy(&json!({ "character": c, "region": row["region"], "listing": id, "units": 1,
                "max": row["price"], "hubs": hubs, "currency": "gold", "vendor": vendor,
                "rid": rid }))
            .ok()
        }
        // vendorHost.js vendorPut: list({ region, kind: 'item', item, pick, price, hubs: {}, currency: 'gold', vendor })
        // args: pick, price, the piece's wire record (JSON).
        ("vendors", "Put") => {
            let (Some(c), Some(pick), Some(price), Some(item)) = (
                ch,
                arg(0).and_then(|p| p.parse::<i64>().ok()),
                arg(1).and_then(|p| p.parse::<i64>().ok()),
                arg(2).and_then(|i| serde_json::from_str::<Value>(i).ok()),
            ) else {
                return Some(None);
            };
            let vendor = vendors.map_or(Value::Null, |v| v["data"]["vendor"].clone());
            let rid = b.rids.fresh('k')?;
            ar::account_market_list(&json!({ "character": c, "region": b.region.unwrap_or(0), "kind": "item",
                "item": item, "pick": pick, "price": price, "hubs": {}, "currency": "gold", "vendor": vendor, "rid": rid }))
            .ok()
        }
        // marketTab.js listForm `item`: marketBook list({ region, kind: 'item', item, pick, price, hubs: { [region]: hub },
        // currency: 'gold' }, null, good) -> postGood, the piece out of the pack inside the hold
        ("market", "ListGood") => {
            let a = super::args::Args::new(&ask.args);
            let (Some(c), Some(region), Some(pick), Some(price), Some(item)) = (
                ch,
                b.region,
                a.i64("pick", 0),
                a.i64("price", 1),
                a.field("item", 2).and_then(|i| serde_json::from_str::<Value>(i).ok()),
            ) else {
                return Some(None);
            };
            let key = region.to_string();
            let hubs = match b.market_hubs.get(&key) {
                Some(h) if !h.is_null() => json!({ key: h }),
                _ => json!({}),
            };
            let rid = b.rids.fresh('k')?;
            ar::account_market_list(&json!({ "character": c, "region": region, "kind": "item", "item": item,
                "pick": pick, "price": price, "hubs": hubs, "currency": "gold", "rid": rid }))
            .ok()
        }
        // marketTab.js listForm `piece` / `auction`: marketBook list({ region, kind: 'piece', provenance, wear, price, hubs,
        // board }) or auction({ region, provenance, wear, opening, hubs, board }) -> postPiece (realmPieceAct)
        ("market", "ListPiece") => {
            let a = super::args::Args::new(&ask.args);
            let (Some(c), Some(region), Some(pv), Some(wear), Some(price)) =
                (ch, b.region, a.field("provenance", 0), a.i64("wear", 1), a.i64("price", 2))
            else {
                return Some(None);
            };
            let auction = a.bool("auction", 3).unwrap_or(false);
            let mut m = json!({ "character": c, "region": region, "provenance": pv, "wear": wear,
                "hubs": b.market_hubs.clone() });
            if let Some(at) = b.market_board {
                m["board"] = json!(at);
            }
            let rid = b.rids.fresh('k')?;
            m["rid"] = json!(rid);
            if auction {
                m["opening"] = json!(price);
                ar::account_market_auction(&m).ok()
            } else {
                m["kind"] = json!("piece");
                m["price"] = json!(price);
                ar::account_market_list(&m).ok()
            }
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lend_carries_the_record_and_gives_it_back() {
        let mut l = TradeLend { id: "c1".into(), ..Default::default() };
        let mut a = Ask::new(
            "accountWrits.fulfil",
            "POST",
            "/v1/writs/fulfil".into(),
            crate::account::door::Door::Session { wait_ms: None },
        );
        a.body = Some(json!({ "commission": "x" }));
        let f = l.ask(a.clone()).unwrap();
        assert_eq!(f, r#"{"t":"lend","n":1000001}"#);
        assert!(l.ask(a.clone()).is_err());
        assert_eq!(l.heard(r#"{"t":"no","n":1000001,"why":"busy"}"#, 0.0), Some(LendStep::Wait));
        assert_eq!(l.tick(500.0), None);
        assert_eq!(l.tick(1000.0), Some(LendStep::Send(f.clone())));
        let Some(LendStep::Call(c)) = l.heard(r#"{"t":"lent","n":1000001,"lease":"L","seq":4}"#, 1000.0) else {
            panic!()
        };
        assert_eq!(c.body.as_ref().unwrap()["realm"], json!({ "id": "c1", "lease": "L", "seq": 4 }));
        assert_eq!(l.answered(&c, &json!({ "ok": false, "error": "rate" }), 1000.0), vec![LendStep::Wait]);
        assert!(matches!(l.tick(2000.0), Some(LendStep::Call(_))));
        let got = l.answered(&c, &json!({ "ok": true, "data": { "realm": { "seq": 5 } } }), 2000.0);
        assert_eq!(got[0], LendStep::Send(r#"{"t":"acted","n":1000001,"seq":5}"#.into()));
        assert!(matches!(&got[1], LendStep::Settled(s) if s.1["ok"] == json!(true)));
        assert_eq!(l.heard(r#"{"t":"back","n":1000001,"seq":5}"#, 2000.0), Some(LendStep::Back));
        assert!(!l.busy());
    }

    #[test]
    fn the_list_forms_pieces_are_realm_acts() {
        let mut b =
            super::super::social::SocialBooks { character: Some("c1".into()), region: Some(17), ..Default::default() };
        let ask = |verb: &str, args: &[&str]| dfo_intent::UiAsk {
            screen: "market".into(),
            verb: verb.into(),
            args: args.iter().map(|a| a.to_string()).collect(),
        };
        let good = realm_act(&ask("ListGood", &["pick=2", "price=40", r#"item={"id":7}"#]), &mut b, None);
        let body = good.unwrap().unwrap().body.unwrap();
        assert_eq!(
            (body["kind"].clone(), body["pick"].clone(), body["item"]["id"].clone()),
            (json!("item"), json!(2), json!(7))
        );
        assert_eq!(body["currency"], json!("gold"));
        let auc =
            realm_act(&ask("ListPiece", &["provenance=pv", "wear=90", "price=500", "auction=true"]), &mut b, None);
        let a = auc.unwrap().unwrap();
        assert!(a.path.ends_with("/auction") && a.body.as_ref().unwrap()["opening"] == json!(500));
        let piece =
            realm_act(&ask("ListPiece", &["provenance=pv", "wear=90", "price=5", "auction=false"]), &mut b, None);
        assert_eq!(piece.unwrap().unwrap().body.unwrap()["kind"], json!("piece"));
        assert!(matches!(realm_act(&ask("ListPiece", &["wear=1"]), &mut b, None), Some(None)));
    }
}
