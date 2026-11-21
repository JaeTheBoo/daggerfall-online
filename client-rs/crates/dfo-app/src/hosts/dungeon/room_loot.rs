//! A dungeon room's shared containers, the claims side (src/scenes/roomLootHost.js `createRoomLoot`, its
//! `roomClaimTick`): this player's takes and puts the host has not answered, lapsed, said again and given up on the
//! frame, and a verdict's line as it lands. The rules are dfo-scenerules' (`room_claim_tick`, `room_verdict_line`).
//! A layout body (`corpse:N`, the server's container) keeps the room's state as the server's words say it
//! (`mergeRoomWord`) over the base the loot lane holds, composed as its list (`composeRoomView`); a take on it is
//! claimed of the server (gsBodyHost.js's claim frame), which judges it. This client judges no room container.

use std::collections::BTreeMap;

use dfo_intent::{Intent, UiAsk};
use dfo_net::gs_hosts::loot::{LootBase, LootLane};
use dfo_rulesi::room_claims::{compose_room_view, merge_room_word, Pending, RoomState, Seen};
use dfo_scenerules::scenes::top::room_loot_host::{room_claim_tick, room_lapsed_text, room_verdict_line, Mine};
use serde_json::{json, Value};

/// A layout body as the room's words say it: its state and the base the lane holds for its generation.
struct Held {
    state: RoomState,
    base: Option<LootBase>,
}

/// Whether `k` is a layout body's container (`corpse:N`).
fn layout_key(k: &str) -> bool {
    k.strip_prefix("corpse:").is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// What the claims' frame hands the client.
#[derive(Debug, Default, PartialEq)]
pub struct RoomOut {
    /// Lines over the middle of the screen.
    pub lines: Vec<String>,
    /// The containers whose words go to the room again now (`roomSayNow`).
    pub say: Vec<String>,
    /// The containers to compose again (a lapse puts the piece back).
    pub compose: Vec<String>,
}

/// The room loot host's claims.
#[derive(Default)]
pub struct RoomLoot {
    mine: Vec<Mine>,
    /// The containers this client judges (it holds the room's seat).
    judged: Vec<String>,
    /// The layout body the corpse window shows (`corpse:N`).
    pub shown: Option<String>,
    /// The layout bodies' states, by container.
    held: BTreeMap<String, Held>,
    /// My claims in flight: id, container, where the take stood and its count.
    inflight: Vec<(String, String, Seen, f64)>,
    /// My relay id (a claim's id names its claimer), set by the client; the page's stamp and its claims' count.
    pub self_id: Option<String>,
    stamp: String,
    claim_n: u64,
}

impl RoomLoot {
    /// A take (`claim`) or put said to the room at `now`.
    pub fn said(&mut self, id: &str, canon: &str, claim: bool, now: f64) {
        let m =
            Mine { id: id.into(), canon: canon.into(), claim, at: now, said_at: now, lapsed: false, refused: false };
        self.mine.push(m);
    }

    /// Whether this client judges `canon` (the room's seat is its own).
    // shortcut: the room's seat is never this client's while the game server judges the room; the seat's word is not
    // fed, so nothing calls this.
    #[allow(dead_code)]
    pub fn judge(&mut self, canon: &str, on: bool) {
        self.judged.retain(|c| c != canon);
        if on {
            self.judged.push(canon.into());
        }
    }

    /// A verdict on claim `id`: `g` > 0 a grant; the line said for a refusal (none where a sibling was granted).
    pub fn verdict(&mut self, id: &str, g: f64, won_sibling: bool, refusal: Option<&str>) -> Option<String> {
        self.inflight.retain(|c| c.0 != id);
        let at = self.mine.iter().position(|m| m.id == id)?;
        let m = self.mine.remove(at);
        if m.claim {
            room_verdict_line(g, won_sibling, refusal)
        } else {
            None
        }
    }

    /// `roomClaimTick(nowMs)`: `due` the containers roomSettle moved this frame.
    pub fn frame(&mut self, now: f64, due: &[String]) -> RoomOut {
        let judged = &self.judged;
        let tick = room_claim_tick(&mut self.mine, now, &|c| judged.iter().any(|j| j == c), due);
        // a lapsed take is back on its list (the server's verdict may still land it)
        let mine = &self.mine;
        self.inflight.retain(|c| mine.iter().any(|m| m.id == c.0 && !m.lapsed));
        RoomOut {
            lines: tick.lapsed.iter().map(|_| room_lapsed_text()).collect(),
            say: tick.resay,
            compose: tick.lapsed,
        }
    }

    /// The corpse window's presses (`corpse open <key>`, `take <row> <n>`, `close`) over a dungeon layout body
    /// (`corpse:N`), which the room's claims serve, not the game server's bodies. `window_free`: the corpse window is
    /// over no other body. A take leaves as a `room claim` request (its container, row and count); the seat judges it
    /// (judgeRoomClaim), never this client. Whether the press was this door's.
    pub fn door(&mut self, a: &UiAsk, window_free: bool, now: f64, out: &mut Vec<Intent>) -> bool {
        match (a.verb.as_str(), a.args.first()) {
            ("open", Some(k)) if layout_key(k) && window_free => self.shown = Some(k.clone()),
            ("take", _) => {
                let Some(canon) = self.shown.clone() else { return false };
                let row = a.args.first().and_then(|r| r.parse::<usize>().ok());
                let n = a.args.get(1).and_then(|n| n.parse::<f64>().ok()).unwrap_or(1.0);
                let Some(row) = row.filter(|_| n > 0.0 && n.is_finite()) else { return true };
                // a row the composed list does not hold (the room's word not heard yet) asks nothing
                let Some(at) = self.list(&canon).and_then(|(_, seen)| seen.into_iter().nth(row).flatten()) else {
                    return true;
                };
                let left = match &at {
                    Seen::Place { n, .. } | Seen::Stored { n, .. } => *n,
                };
                let n = n.trunc().max(1.0).min(left);
                if self.stamp.is_empty() {
                    // src/net/wire.js mintSharedStamp: the clock at the first claim, so two pages' claim ids differ
                    self.stamp = format!("{:x}-{:08x}", now.to_bits() >> 12, (now * 7919.0) as u64 & 0xffff_ffff);
                }
                self.claim_n += 1;
                let id = format!("{}:{}:{}", self.self_id.as_deref().unwrap_or("self"), self.stamp, self.claim_n);
                let Some(frame) = self.claim_frame(&canon, &id, &at, n) else { return true };
                out.push(crate::hosts::combat::ask("room", "claim", vec![frame.to_string()]));
                self.said(&id, &canon, true, now);
                self.inflight.push((id, canon, at, n));
            }
            ("close", _) if self.shown.is_some() => self.shown = None,
            _ => return false,
        }
        true
    }

    /// Claims in flight.
    #[cfg(test)]
    pub fn open(&self) -> usize {
        self.mine.len()
    }

    /// The server's words on its containers (a `loot` frame's `l`): each layout body's merged into its state
    /// (`mergeRoomWord`), its base the lane's of the same generation.
    pub fn hear(&mut self, words: &[Value], lane: Option<&LootLane>) {
        for w in words {
            let Some(k) = w.get("k").and_then(Value::as_str).filter(|k| layout_key(k)) else { continue };
            let was = self.held.remove(k);
            let (base, prev) = was.map_or((None, None), |h| (h.base, Some(h.state)));
            let (Some(state), _) = merge_room_word(prev, w) else { continue };
            let lane_base = lane.and_then(|l| l.bases.get(k)).filter(|b| b.g == state.terms.g).cloned();
            let base = lane_base.or(base.filter(|b| b.g == state.terms.g));
            self.held.insert(k.to_owned(), Held { state, base });
        }
        // a base the lane laid after the word
        for (k, h) in self.held.iter_mut().filter(|(_, h)| h.base.is_none()) {
            h.base = lane.and_then(|l| l.bases.get(k)).filter(|b| b.g == h.state.terms.g).cloned();
        }
    }

    /// A layout body's list (`composeRoomView`: the base places left, then the stored pieces, each less my takes in
    /// flight) and where each row stands; None before the room's word and its base are heard.
    pub fn list(&self, canon: &str) -> Option<(Vec<Value>, Vec<Option<Seen>>)> {
        let h = self.held.get(canon)?;
        let base = h.base.as_ref()?;
        let mut pend = Pending::default();
        for (_, _, at, n) in self.inflight.iter().filter(|c| c.1 == canon) {
            match at {
                Seen::Place { p, .. } => pend.places.push((*p, *n)),
                Seen::Stored { sp, .. } => pend.stored.push((sp.clone(), *n)),
            }
        }
        let mut items = base.items.clone();
        Some(compose_room_view(&mut items, &base.full, &h.state, &[], Some(&pend)))
    }

    /// gsBodyHost.js's claim frame: the container's terms as the server minted them, and the one claim.
    fn claim_frame(&self, canon: &str, id: &str, at: &Seen, n: f64) -> Option<Value> {
        let h = self.held.get(canon)?;
        let t = &h.state.terms;
        let mut claim = json!({ "id": id, "n": n, "tm": t.tm });
        match at {
            Seen::Place { p, .. } => claim["p"] = json!(p),
            Seen::Stored { sp, .. } => claim["sp"] = json!(sp),
        }
        let hash = h.base.as_ref().map(|b| b.h.clone());
        let mut w = json!({ "k": canon, "g": t.g, "lv": t.lv, "tm": t.tm, "h": hash, "q": [claim] });
        if let Some(fighters) = t.n.filter(|n| *n > 1.0) {
            w["n"] = json!(fighters);
        }
        Some(json!({ "t": "claim", "w": w }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unanswered_take_is_said_again_then_lapses_with_its_line() {
        let mut r = RoomLoot::default();
        r.said("c1", "corpse:3", true, 0.0);
        assert_eq!(r.frame(1000.0, &[]), RoomOut::default());
        assert_eq!(r.frame(1600.0, &[]).say, vec!["corpse:3".to_string()]);
        let out = r.frame(4000.0, &[]);
        assert_eq!((out.lines.len(), out.compose), (1, vec!["corpse:3".to_string()]));
        assert!(r.frame(5000.0, &[]).lines.is_empty(), "lapsed once");
        assert_eq!(r.verdict("c1", 0.0, false, None).as_deref(), Some("Someone took that first."));
        assert_eq!(r.open(), 0);
    }

    #[test]
    fn a_container_this_client_judges_is_never_said_again() {
        let mut r = RoomLoot::default();
        r.judge("loot:1", true);
        r.said("p1", "loot:1", false, 0.0);
        assert!(r.frame(2000.0, &[]).say.is_empty());
        assert_eq!(r.verdict("p1", 1.0, false, None), None);
    }

    #[test]
    fn the_corpse_window_over_a_layout_body_asks_the_room_for_its_takes() {
        let press = |verb: &str, args: &[&str]| UiAsk {
            screen: "corpse".into(),
            verb: verb.into(),
            args: args.iter().map(|a| a.to_string()).collect(),
        };
        let (mut r, mut out) = (RoomLoot::default(), Vec::new());
        r.self_id = Some("me".into());
        assert!(!r.door(&press("open", &["foeCorpse:4"]), true, 0.0, &mut out), "the game server's body");
        assert!(!r.door(&press("open", &["corpse:3"]), false, 0.0, &mut out), "the window is over another body");
        assert!(!r.door(&press("take", &["0", "1"]), true, 0.0, &mut out));
        assert!(r.door(&press("open", &["corpse:3"]), true, 0.0, &mut out));
        assert!(r.door(&press("take", &["1", "1"]), true, 0.0, &mut out));
        assert!(out.is_empty(), "no word heard, no list, no claim");
        let mut lane = LootLane {
            key: "dg".into(),
            served: true,
            bonus: Default::default(),
            asked: Default::default(),
            uids: Default::default(),
            whys: Default::default(),
            fresh: Default::default(),
            bases: Default::default(),
        };
        let items = vec![json!({ "name": "a" }), json!({ "name": "gold", "stackCount": 5 })];
        lane.bases.insert("corpse:3".into(), LootBase { g: 1.0, h: "hh".into(), items, full: vec![None, Some(5.0)] });
        r.hear(&[json!({ "k": "corpse:3", "g": 1, "lv": 4, "tm": 100 })], Some(&lane));
        assert_eq!(r.list("corpse:3").map(|l| l.0.len()), Some(2));
        assert!(r.door(&press("take", &["1", "9"]), true, 0.0, &mut out));
        let frame = json!({ "t": "claim", "w": { "k": "corpse:3", "g": 1.0, "lv": 4.0, "tm": 100.0, "h": "hh",
            "q": [{ "id": "me:7e8-00000000:1", "p": 1.0, "n": 5.0, "tm": 100.0 }] } });
        let mut said = frame.clone();
        let id = format!("me:{}:1", r.stamp);
        said["w"]["q"][0]["id"] = json!(id);
        let sent: Vec<Value> = (out.iter())
            .filter_map(|i| match i {
                Intent::Ui(a) if a.screen == "room" && a.verb == "claim" => serde_json::from_str(&a.args[0]).ok(),
                _ => None,
            })
            .collect();
        assert_eq!(sent, vec![said]);
        assert_eq!(r.list("corpse:3").map(|l| l.0.len()), Some(1), "the take is off the list until its verdict");
        assert_eq!(r.verdict(&id, 5.0, false, None), None);
        assert_eq!(r.list("corpse:3").map(|l| l.0.len()), Some(2), "the server's word says what is left");
        assert!(r.door(&press("close", &[]), true, 0.0, &mut out));
        assert_eq!(r.shown, None);
    }
}
