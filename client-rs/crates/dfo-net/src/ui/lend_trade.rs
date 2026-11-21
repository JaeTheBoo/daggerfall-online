//! The trade panels' realm acts through the character's home (pkg-panels-trade): the Work tab's commission fill
//! (src/net/writBook.js fulfil through src/net/marketBook.js realmPieceAct), a trader's buy (src/scenes/vendorHost.js
//! vendorBuy -> marketBook.js buy's gold buy) and a piece put up at a trader (vendorHost.js vendorPut -> marketBook.js
//! postGood). Each is src/systems/realmSaves.js realmGoldAct over the home's session (src/systems/realmHome.js
//! `transact` -> lendOnce): the home lends its lease (`lend` -> `lent`), the account door is asked with
//! `realm: { id, lease, seq }`, and the lease goes back (`acted` -> `back`). Sans-IO: the driver sends the frames and the
//! asks these answer, and hands back the home's frames and the service's answer.
// shortcut: one lend asked once (no LEND_ASKS retry on `busy`, no REALM_ACT_TRIES on a transient word), and the piece is
// not taken out of the device's save inside the hold (realmPieceAct's take/putBack): the home's next change or the next
// join carries the record's; upgrade when the client keeps its pack's pieces against the record.

use serde_json::{json, Value};

use super::Ask;
use crate::js::stringify;

/// What a home frame meant for the act on its way.
#[derive(Debug, Clone, PartialEq)]
pub enum LendStep {
    /// The lease is lent: ask the account door with this request (the record's place in its body's `realm`).
    Call(Box<Ask>),
    /// The home would not lend (`no`), in its word.
    Refused(String),
    /// The lease is back; the act is over.
    Back,
}

#[derive(Debug, Clone)]
struct Lent {
    n: i64,
    ask: Ask,
    /// The record's sequence the lease was lent at, once lent.
    seq: Option<i64>,
    /// Whether the door was asked.
    called: bool,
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
        self.on = Some(Lent { n, ask, seq: None, called: false });
        Ok(stringify(&json!({ "t": "lend", "n": n })))
    }

    /// A text frame from the home: what it means for the lend on its way, if anything.
    pub fn heard(&mut self, text: &str) -> Option<LendStep> {
        let f: Value = serde_json::from_str(text).ok()?;
        let on = self.on.as_mut()?;
        if f["n"].as_i64() != Some(on.n) && f["t"] != "lost" {
            return None;
        }
        match f["t"].as_str()? {
            "lent" if !on.called => {
                let (Some(lease), Some(seq)) = (f["lease"].as_str(), f["seq"].as_i64()) else {
                    self.on = None;
                    return Some(LendStep::Refused("offline".into()));
                };
                on.seq = Some(seq);
                on.called = true;
                let mut ask = on.ask.clone();
                let mut body = ask.body.take().unwrap_or_else(|| json!({}));
                body["realm"] = json!({ "id": self.id, "lease": lease, "seq": seq });
                ask.body = Some(body);
                Some(LendStep::Call(Box::new(ask)))
            }
            "no" if !on.called => {
                self.on = None;
                Some(LendStep::Refused(crate::realm_session::home_word(f["why"].as_str())))
            }
            "back" | "no" | "lost" => {
                self.on = None;
                Some(LendStep::Back)
            }
            _ => None,
        }
    }

    /// The service's answer to the lent ask: the `acted` frame that gives the lease back, at the sequence the record
    /// stands at (realmGoldAct: `data.realm.seq` on a yes, else where it was lent). None for another ask.
    pub fn answered(&mut self, ask: &Ask, answer: &Value) -> Option<String> {
        let on = self.on.as_ref().filter(|o| o.called && o.ask.path == ask.path)?;
        let lent = on.seq.unwrap_or(0);
        let ok = answer["ok"] == json!(true);
        let seq = answer["data"]["realm"]["seq"].as_i64().filter(|s| ok && *s > lent).unwrap_or(lent);
        Some(stringify(&json!({ "t": "acted", "n": on.n, "seq": seq })))
    }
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
            let rid = b.rids.fresh('k')?;
            // shortcut: `hubs` is empty (marketHubs() is not on the client); upgrade with the region's hubs.
            ar::account_market_buy(&json!({ "character": c, "region": row["region"], "listing": id, "units": 1,
                "max": row["price"], "hubs": {}, "currency": "gold", "vendor": data.map_or(Value::Null, |d| d["vendor"].clone()),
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
        let Some(LendStep::Call(c)) = l.heard(r#"{"t":"lent","n":1000001,"lease":"L","seq":4}"#) else { panic!() };
        assert_eq!(c.body.as_ref().unwrap()["realm"], json!({ "id": "c1", "lease": "L", "seq": 4 }));
        let acted = l.answered(&c, &json!({ "ok": true, "data": { "realm": { "seq": 5 } } })).unwrap();
        assert_eq!(acted, r#"{"t":"acted","n":1000001,"seq":5}"#);
        assert_eq!(l.heard(r#"{"t":"back","n":1000001,"seq":5}"#), Some(LendStep::Back));
        assert!(!l.busy());
    }
}
