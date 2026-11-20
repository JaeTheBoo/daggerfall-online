//! The open zone's fights on my side (src/net/wild/wildFight.js): my blows out as numbered `strike` and `spell` frames on
//! the `wild` frame for the relay to judge, my fall's worn offer, and the one piece I pick off a victim's body.
//!
//! CLIENT-DECIDES: a blow carries the damage my own sheet rolled (`d`, src/net/wild/wildFight.js `blow`; the host rolls it,
//! src/scenes/world.js), which the relay caps and judges but does not roll; and a fallen's game lists its own worn offer
//! (`offer_worn`, src/net/wild/wildFight.js `offerWorn`).

use serde_json::{Map, Value};

use super::js::is_int;

/// How long a body's offer stands at the killer's side, ms (src/net/wild/wildFight.js `WILD_BODY_MS`).
pub const WILD_BODY_MS: f64 = 10_000.0;

/// A victim's body I may take from (src/net/wild/wildFight.js's `bodies` entry).
#[derive(Debug, Clone, PartialEq)]
pub struct Body {
    /// The fall's remains id.
    pub s: String,
    /// The worn offer's records.
    pub items: Vec<Value>,
    /// The fallen's account as the relay stamped it.
    pub sub: Option<String>,
    /// The room that refereed the fall.
    pub room: Option<String>,
    /// When the referee called the fall, ms.
    pub at: f64,
    /// Picked already.
    pub picked: bool,
    /// Its offer came.
    pub offered: bool,
}

/// A victim's offer come (`onBody`'s argument): from whom, under which fall, its records and the fallen's account.
#[derive(Debug, Clone, PartialEq)]
pub struct BodyOffer {
    /// The fallen's peer id.
    pub from: String,
    /// The fall's remains id.
    pub s: String,
    /// The worn records.
    pub items: Vec<Value>,
    /// The fallen's account.
    pub sub: Option<String>,
}

/// The socket's send (`online.sendWild`): the frame and the room it goes to; true when it left.
pub type WildSend<'a> = &'a mut dyn FnMut(&Value, Option<&str>) -> bool;

/// My side of the zone's fights (src/net/wild/wildFight.js `createWildFight`).
#[derive(Debug, Clone, Default)]
pub struct WildFight {
    n: u64,
    bodies: Vec<(String, Body)>,
}

impl WildFight {
    /// No blow yet, no body.
    pub fn new() -> Self {
        Self::default()
    }

    /// One of my blows at a fair player (`blow`): `kind` 'strike' or 'spell', `body` the frame's fields; `can` may I
    /// fight now, `fair` is `to` fair. The blow's number when it left, 0 when not.
    // CLIENT-DECIDES: `body.d` is the damage my sheet rolled; server needs: roll it from the signed arms and sheet.
    pub fn blow(
        &mut self,
        to: &str,
        kind: &str,
        body: &Map<String, Value>,
        can: bool,
        fair: bool,
        send: WildSend,
    ) -> u64 {
        if (kind != "strike" && kind != "spell") || !can || !fair {
            return 0;
        }
        let k = self.n + 1;
        let mut frame = body.clone();
        frame.insert("k".into(), kind.into());
        frame.insert("to".into(), to.into());
        frame.insert("n".into(), k.into());
        if !send(&Value::Object(frame), None) {
            return 0;
        }
        self.n = k;
        k
    }

    /// My fall at `killer`'s hand: my worn gear's offer under the fall's remains id `s` (`offerWorn`). True when it left.
    // CLIENT-DECIDES: the fallen's own game lists what it wears; server needs: the offer built from the judged record.
    pub fn offer_worn(&mut self, killer: &str, s: &str, records: &[Value], send: WildSend) -> bool {
        let frame = serde_json::json!({ "k": "worn", "to": killer, "s": s, "items": records });
        send(&frame, None)
    }

    /// A victim's body I may take from now, or None (`body`).
    pub fn body(&self, peer: &str, now: f64) -> Option<&Body> {
        let (_, b) = self.bodies.iter().find(|(p, _)| p == peer)?;
        (b.offered && !b.picked && now - b.at <= WILD_BODY_MS).then_some(b)
    }

    /// Every body I may take from, by peer id (`bodies`).
    pub fn bodies(&self, now: f64) -> Vec<String> {
        self.bodies.iter().filter(|(p, _)| self.body(p, now).is_some()).map(|(p, _)| p.clone()).collect()
    }

    /// Pick worn piece `i` off `peer`'s body, once, to the room that refereed the fall (`pick`). True when it left.
    pub fn pick(&mut self, peer: &str, i: f64, now: f64, send: WildSend) -> bool {
        let Some(b) = self.body(peer, now) else { return false };
        if !(is_int(i) && i >= 0.0 && (i as usize) < b.items.len()) {
            return false;
        }
        let it = &b.items[i as usize];
        let t = it.get("templateIndex").and_then(Value::as_f64);
        let m = match it.get("material") {
            None | Some(Value::Null) => Some(0.0),
            Some(v) => v.as_f64(),
        };
        let mut frame = Map::new();
        frame.insert("k".into(), "pick".into());
        frame.insert("r".into(), b.s.clone().into());
        frame.insert("w".into(), (i as u64).into());
        if let (Some(t), Some(m)) = (t, m) {
            if is_int(t) && (0.0..65536.0).contains(&t) && is_int(m) && (0.0..65536.0).contains(&m) {
                frame.insert("t".into(), (t as u64).into());
                frame.insert("m".into(), (m as u64).into());
            }
        }
        let room = b.room.clone();
        if !send(&Value::Object(frame), room.as_deref()) {
            return false;
        }
        if let Some((_, b)) = self.bodies.iter_mut().find(|(p, _)| p == peer) {
            b.picked = true;
        }
        true
    }

    /// A fall of mine the referee called (`fell`): the fallen's offer awaited under remains id `r` from `room`.
    pub fn fell(&mut self, peer: &str, r: &str, room: Option<&str>, now: f64) {
        let body = Body {
            s: r.to_owned(),
            items: Vec::new(),
            sub: None,
            room: room.map(str::to_owned),
            at: now,
            picked: false,
            offered: false,
        };
        match self.bodies.iter_mut().find(|(p, _)| p == peer) {
            Some((_, b)) => *b = body,
            None => self.bodies.push((peer.to_owned(), body)),
        }
        if self.bodies.len() > 16 {
            self.bodies.remove(0);
        }
    }

    /// A directed wild frame from `peer` (`onFrame`): a fallen's worn offer, taken only from one the referee said fell
    /// by my hand, under that fall's id, once. The offer when taken (the host's `onBody`).
    pub fn on_frame(&mut self, peer: &str, d: &Value, sub: Option<&str>, now: f64) -> Option<BodyOffer> {
        if d.get("k").and_then(Value::as_str) != Some("worn") {
            return None;
        }
        let (_, b) = self.bodies.iter_mut().find(|(p, _)| p == peer)?;
        let same = matches!(d.get("s"), Some(Value::String(s)) if *s == b.s);
        if !same || b.offered || b.picked || now - b.at > WILD_BODY_MS {
            return None;
        }
        b.offered = true;
        b.items = d.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
        b.sub = sub.map(str::to_owned);
        Some(BodyOffer { from: peer.to_owned(), s: b.s.clone(), items: b.items.clone(), sub: b.sub.clone() })
    }

    /// The host's frame: a body past its time goes (`tick`).
    pub fn tick(&mut self, now: f64) {
        self.bodies.retain(|(_, b)| !(now - b.at > WILD_BODY_MS));
    }

    /// The player left the world: every body forgotten (`reset`).
    pub fn reset(&mut self) {
        self.bodies.clear();
    }
}
