//! The account service's answers to this list's asks (dfo-net `NetWorld::take_host_answers`), each handed to the host
//! that asked as the JS's promise does: the open zone's drop and seizure (src/scenes/wildDropHost.js `wildDropTaken`,
//! src/scenes/wildSeizeHost.js), the escrows list, reclaims and collects (src/scenes/wildEscrowHost.js) and the Aurum
//! coffer's claim (src/scenes/aurumCacheHost.js). The pack's changes are the online driver's; nothing here decides.

use dfo_arena::wild::text;
use serde_json::Value;

use super::wild_escrow::Answer;
use super::witches::Offering;
use super::{HostOut, Scenes3Hosts};

/// systems/item/letterOfCredit.js LETTER_OF_CREDIT_TEMPLATE.
const LETTER: i64 = dfo_sysb::sw::wallet_item::LETTER_OF_CREDIT_TEMPLATE as i64;

/// The answer as a reclaim's or a collect's (`realmGoldAct`'s result: a thrown call is the transport's `offline`).
fn act_answer(a: &Value) -> Answer {
    let error = a.get("error").and_then(Value::as_str).map(str::to_owned);
    Answer {
        ok: a.get("ok") == Some(&Value::Bool(true)),
        unknown: a.get("unknown") == Some(&Value::Bool(true)),
        wait: a.get("wait").and_then(Value::as_f64),
        threw: false,
        error,
    }
}

/// The item's name as the service sent it.
// shortcut: the record's own `name` (or a short word) stands for itemLongName, which needs the item tables' namer;
// name it with dfo-items' namer once the app holds one.
fn item_name(item: &Value) -> Option<String> {
    item.get("name").and_then(Value::as_str).filter(|n| !n.is_empty()).map(str::to_owned)
}

/// wildEscrowHost.js wildCollected's line: the policy's or the last roll's gold, its letter, or the piece.
fn collected_line(d: &Value) -> Option<String> {
    let item = d.get("item").filter(|i| i.is_object())?;
    if d.get("again") == Some(&Value::Bool(true)) {
        return None;
    }
    let last = d.get("last").is_some_and(|l| !l.is_null() && l != &Value::Bool(false));
    let n = |k: &str| item.get(k).and_then(Value::as_f64).unwrap_or(0.0);
    Some(if dfo_quest::save::is_gold_pieces(item) {
        let count = item.get("stackCount").and_then(Value::as_f64).unwrap_or(1.0);
        if last {
            text::last_gold(count)
        } else {
            text::policy_gold(count)
        }
    } else if item.get("templateIndex").and_then(Value::as_i64) == Some(LETTER) {
        if last {
            text::last_letter(n("value"))
        } else {
            text::policy_letter(n("value"))
        }
    } else {
        text::collected(&item_name(item).unwrap_or_else(|| "a piece".into()))
    })
}

impl Scenes3Hosts {
    /// One answer to one of this list's asks: `route` the ask's, `body` what it sent. Whether it was this list's.
    pub fn answered(&mut self, route: &str, body: &Value, a: &Value, now: f64, out: &mut HostOut) -> bool {
        let ok = a.get("ok") == Some(&Value::Bool(true));
        let data = a.get("data").unwrap_or(&Value::Null);
        let s = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).map(str::to_owned);
        match route {
            // my own fall's drop (an act on my record): a piece my killer claimed is held in escrow until they collect it
            "accountWild.fall" if body.get("realm").is_some() => {
                let held = data.get("wi").and_then(Value::as_i64) == Some(0);
                if let (true, Some(r)) = (held, data.pointer("/escrow/r").and_then(Value::as_str)) {
                    let back = data.pointer("/escrow/back").and_then(Value::as_f64);
                    // shortcut: the killer's name (the death screen's) and the claimed piece's are not held by the app;
                    // the note says them unnamed until the death screen stands.
                    self.wild_escrow.held(r, back, None, None, true, now, out);
                }
            }
            // a seizure's answer: items laid, or the error asked again on the seizure's clock
            "accountWild.fall" => {
                let deposit = ok
                    && data.get("order").is_some_and(|o| !o.is_null())
                    && data.get("items").and_then(Value::as_array).is_some_and(|i| !i.is_empty());
                let receipt = body.get("receipt").map(|r| r.as_str().map_or_else(|| r.to_string(), str::to_owned));
                if let Some(rc) = receipt {
                    self.wild_seize.answered_receipt(&rc, deposit, s(a, "error").as_deref(), now);
                }
            }
            "accountWild.escrows" if ok => {
                for e in data.get("escrows").and_then(Value::as_array).into_iter().flatten() {
                    let (r, back) = (s(e, "r").unwrap_or_default(), e.get("back").and_then(Value::as_f64));
                    self.wild_escrow.held(&r, back, None, None, false, now, out);
                }
            }
            "accountWild.escrows" => self.wild_escrow.list_failed(),
            "accountWild.reclaim" => {
                let back = data.get("item").and_then(item_name);
                let r = s(body, "r").unwrap_or_default();
                self.wild_escrow.reclaimed(&r, &act_answer(a), back.as_deref(), now, out);
            }
            "accountWild.collect" => {
                let receipt = s(body, "receipt").unwrap_or_default();
                let line = if ok { collected_line(data) } else { None };
                self.wild_escrow.collected_receipt(&receipt, &act_answer(a), line, now, out);
            }
            "accountAurumCache.claim" => self.aurum.answer(a, out),
            // witchesHost.js townOfferings: the town's offerings as the service says them (null on a failed ask)
            "accountFestival.town" => {
                let Some(map_id) = body.get("mapId").and_then(Value::as_i64) else { return true };
                let list = data.get("offerings").and_then(Value::as_array).filter(|_| ok).map(|l| {
                    let offering = |o: &Value| {
                        let key = format!("witch:{map_id}:{}", o.get("buildingKey")?.as_i64()?);
                        let owner = s(o, "owner").unwrap_or_default();
                        Some(Offering { key, owner, mine: o.get("mine") == Some(&Value::Bool(true)) })
                    };
                    l.iter().filter_map(offering).collect()
                });
                self.witches.heard(map_id, list);
            }
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::super::ask;
    use super::super::tests::frame_at;
    use super::*;
    use serde_json::json;

    fn hosts() -> Scenes3Hosts {
        Scenes3Hosts::new(dfo_render::wgpu::TextureFormat::Bgra8UnormSrgb, None)
    }

    #[test]
    fn a_towns_offerings_answered_are_held_by_their_key() {
        let mut h = hosts();
        let mut out = HostOut::default();
        let town = json!({ "ok": true, "data": { "mapId": 7, "offerings": [
            { "buildingKey": 3, "owner": "Ann", "mine": false, "stock": 2 }, { "owner": "broken" }] } });
        assert!(h.answered("accountFestival.town", &json!({ "mapId": 7 }), &town, 0.0, &mut out));
        assert!(h.witches.activate("witch:7:3", true, false, None, &mut out), "the offering is known");
        assert_eq!(out.says.len(), 1, "its owner named");
    }

    #[test]
    fn an_escrow_listed_is_asked_back_and_its_answer_said() {
        let mut h = hosts();
        let mut out = HostOut::default();
        let list = json!({ "ok": true, "data": { "escrows": [{ "r": "e1", "back": 0 }] } });
        assert!(h.answered("accountWild.escrows", &json!({}), &list, 0.0, &mut out));
        h.wild_escrow.frame(&frame_at(1000.0), true, true, &mut out);
        assert!(out.intents.contains(&ask("wild", "reclaim", vec!["e1".into()])));
        let back = json!({ "ok": true, "data": { "item": { "name": "Steel Longsword" } } });
        h.answered("accountWild.reclaim", &json!({ "r": "e1" }), &back, 1000.0, &mut out);
        assert_eq!(out.says.last(), Some(&text::held_back(Some("Steel Longsword"))));
    }

    #[test]
    fn a_collect_is_answered_by_its_receipt_and_says_its_gold() {
        let mut h = hosts();
        let mut out = HostOut::default();
        h.wild_escrow.collect_heard("cr1", "k1");
        let gold = json!({ "group": "Currency", "templateIndex": dfo_quest::save::GOLD_TEMPLATE, "stackCount": 40 });
        let a = json!({ "ok": true, "data": { "item": gold } });
        h.answered("accountWild.collect", &json!({ "receipt": "cr1" }), &a, 0.0, &mut out);
        assert_eq!(out.says, vec![text::policy_gold(40.0)]);
        h.wild_escrow.frame(&frame_at(10_000.0), true, true, &mut out);
        assert!(!out.intents.contains(&ask("wild", "collect", vec!["cr1".into()])), "done: not asked again");
    }

    #[test]
    fn my_drop_held_in_escrow_is_noted_and_other_routes_are_not_this_lists() {
        let mut h = hosts();
        let mut out = HostOut::default();
        let a = json!({ "ok": true, "data": { "wi": 0, "escrow": { "r": "e2", "back": 120 } } });
        h.answered("accountWild.fall", &json!({ "receipt": {}, "realm": {} }), &a, 0.0, &mut out);
        assert_eq!(out.says.len(), 1, "the held note");
        assert!(!h.answered("accountQuestlines.claim", &json!({}), &a, 0.0, &mut out));
    }
}
