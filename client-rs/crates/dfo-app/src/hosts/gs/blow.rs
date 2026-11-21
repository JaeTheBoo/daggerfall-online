//! The page's half of a blow's verdict from the game server (src/scenes/gsBlowHost.js). On a foe the server rolls,
//! the page's swing rolls nothing: it keeps what the swing reached, numbers the `hit` frame it sends (`q`), and plays
//! the server's `blow` frame as the hit or the miss. A run of refused blows says one line. A shaft's verdict comes by
//! its shot's number (`sh`), a spell's by its cast (`sp`).

use std::collections::VecDeque;

use dfo_combat::terms::{Presses, TechniqueBlow};
use dfo_sysa::gs_words::GS_BLOW_REFUSED_TEXT;
use dfo_wire::gs::down::Down;
use dfo_wire::gs::{SHOT_MATERIAL_MAX, SHOT_TEMPLATE_MAX};
use serde_json::{json, Map, Value};

/// How long a swing waits for its verdict before it is forgotten, ms.
pub const SERVED_SWING_KEPT_MS: f64 = 5000.0;
/// The most a swing's number runs to before it starts over (the wire's bound on `q`).
pub const SERVED_SWING_NUMBERS: u32 = 0xffff;
/// The shots whose verdicts may still come: the newest this many.
pub const SERVED_SHOTS_KEPT: usize = 64;

/// `wireKey`: a foe's name on the wire, `x5` a held foe or rest's encounter by the room's number, `l3` a layout foe.
pub fn wire_key(i: u64, xs: bool) -> String {
    format!("{}{i}", if xs { 'x' } else { 'l' })
}

/// A verdict to play on the foe it names.
#[derive(Clone, Debug, PartialEq)]
pub struct Played {
    /// The foe's wire name.
    pub key: String,
    /// The server's number; a miss at none.
    pub d: f64,
    /// It came by a shaft or a spell, not a swing.
    pub shaft: bool,
    pub spell: bool,
    /// The server spent the blade's dose (`pz`).
    pub dose_spent: bool,
    /// The swing's blade as it was kept (`s.blade`: its templateIndex, material, uid), None bare or by a shaft.
    pub blade: Option<Value>,
    /// The struck foe's feet as the swing reached it, where the hit is heard (`foe.ai.feet`).
    pub feet: Option<[f64; 3]>,
    /// The struck foe's kind, as the swing reached it.
    pub mobile: Option<u16>,
}

/// What a `blow` frame does.
#[derive(Clone, Debug, PartialEq)]
pub enum Verdict {
    Played(Played),
    /// The first refusal of a run says this line.
    Said(&'static str),
    /// A refusal past the first: nothing plays.
    Quiet,
}

struct Swing {
    key: String,
    q: Option<u32>,
    at: f64,
    hand: SwingHand,
}

/// What the swing struck with, for its terms (src/net/gsSwingTerms.js `gsSwingTerms(weapon, way)`): the machine's way
/// at the hit, the technique's blow (its id and its press's key) and whether the off hand of a pair struck.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SwingHand {
    pub way: Option<String>,
    pub technique: Option<(String, u64)>,
    pub off_strike: bool,
    /// The blade in the swinging hand (`s.blade`), None for a bare hand.
    pub blade: Option<Value>,
    /// The struck foe's feet at the swing.
    pub feet: Option<[f64; 3]>,
    /// The struck foe's kind (its ENEMY_BASICS row: a zero-damage blow's parry ring).
    pub mobile: Option<u16>,
}

fn count(v: Option<f64>) -> bool {
    v.is_some_and(|n| n >= 0.0 && n.fract() == 0.0)
}

/// src/net/gsWire.js `hitHand`: what a melee `hit` names of the blade in the hand: `bh` 1 bare, `w` its template and
/// material (and `u` its id) where both are in the wire's bounds, nothing for one out of them.
pub fn hit_hand(blade: Option<&Value>) -> Map<String, Value> {
    let mut m = Map::new();
    let Some(b) = blade else {
        m.insert("bh".into(), json!(1));
        return m;
    };
    let t = b.get("templateIndex").and_then(Value::as_f64);
    let mat = b.get("material").map_or(Some(0.0), Value::as_f64);
    if !count(t) || t > Some(SHOT_TEMPLATE_MAX) || !count(mat) || mat > Some(SHOT_MATERIAL_MAX) {
        return m;
    }
    m.insert("w".into(), json!([t, mat]));
    let id = b.get("uid").and_then(Value::as_str);
    if let Some(u) = id.filter(|u| u.len() == 16 && u.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c)))
    {
        m.insert("u".into(), json!(u));
    }
    m
}

/// The swings and shots waiting on their verdicts.
#[derive(Default)]
pub struct Blows {
    swings: VecDeque<Swing>,
    shots: VecDeque<u32>,
    numbered: u32,
    refusals: u32,
    presses: Presses,
}

impl Blows {
    fn forget(&mut self, now: f64) {
        while self.swings.front().is_some_and(|s| now - s.at >= SERVED_SWING_KEPT_MS) {
            self.swings.pop_front();
        }
    }

    /// `keepServedSwing`: one swing reached foe `key`, a foe the server rolls; kept until its verdict comes.
    pub fn keep(&mut self, key: String, now: f64, hand: SwingHand) {
        self.forget(now);
        self.swings.push_back(Swing { key, q: None, at: now, hand });
    }

    /// `sendServedSwing`: the `hit` frame `hit` as it goes up, carrying the number of the oldest swing that waits
    /// on its foe. `went` answers whether the socket took it; a frame refused numbers no swing.
    pub fn send(&mut self, mut hit: Value, went: &mut dyn FnMut(&Value) -> bool) -> bool {
        let i = hit.get("i").and_then(Value::as_u64).unwrap_or(0);
        let key = wire_key(i, hit.get("xs").and_then(Value::as_u64) == Some(1));
        let Some(at) = self.swings.iter().position(|s| s.q.is_none() && s.key == key) else { return went(&hit) };
        let q = self.numbered % SERVED_SWING_NUMBERS + 1;
        let h = &self.swings[at].hand;
        if let Some(hit) = hit.as_object_mut() {
            hit.extend(hit_hand(h.blade.as_ref()));
        }
        let blow = h.technique.as_ref().map(|(id, press)| TechniqueBlow { id: Some(id.as_str()), press: *press });
        let terms = self.presses.swing_terms(h.way.as_deref(), blow.as_ref(), h.off_strike).to_value();
        if let (Some(hit), Value::Object(terms)) = (hit.as_object_mut(), terms) {
            hit.extend(terms);
        }
        hit["q"] = json!(q);
        if !went(&hit) {
            return false;
        }
        self.numbered = q;
        self.swings[at].q = Some(q);
        true
    }

    /// `sendServedShot`: shot `n` went up; its shaft's verdict may come.
    pub fn shot(&mut self, n: u32) {
        self.shots.retain(|s| *s != n);
        self.shots.push_back(n);
        if self.shots.len() > SERVED_SHOTS_KEPT {
            self.shots.pop_front();
        }
    }

    /// `landServedBlow`: the server's `blow` frame, read and played. None where no swing or shot of this page waits.
    pub fn verdict(&mut self, frame: &Value, now: f64) -> Option<Verdict> {
        let Ok(Down::Blow(b)) = Down::from_value(frame) else { return None };
        self.forget(now);
        let key = wire_key(b.i, b.xs == Some(1));
        let played = |shaft, spell| Played {
            key: key.clone(),
            d: b.d,
            shaft,
            spell,
            dose_spent: false,
            blade: None,
            feet: None,
            mobile: None,
        };
        if b.sp.is_some() {
            return Some(Verdict::Played(played(false, true)));
        }
        if let Some(n) = b.sh {
            return self.shots.contains(&n).then(|| Verdict::Played(played(true, false)));
        }
        let at = self.swings.iter().position(|s| s.q.is_some() && s.q == b.q)?;
        let kept = self.swings.remove(at)?;
        if b.no == Some(1) {
            self.refusals += 1;
            return Some(if self.refusals == 1 { Verdict::Said(GS_BLOW_REFUSED_TEXT) } else { Verdict::Quiet });
        }
        self.refusals = 0;
        Some(Verdict::Played(Played {
            dose_spent: b.pz == Some(1),
            blade: kept.hand.blade,
            feet: kept.hand.feet,
            mobile: kept.hand.mobile,
            ..played(false, false)
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_numbered_swing_plays_its_verdict_and_a_run_of_refusals_says_once() {
        let mut b = Blows::default();
        let mut sent = Vec::new();
        let hand = SwingHand {
            way: Some("StrikeDown".into()),
            technique: Some(("cleave".into(), 7)),
            off_strike: true,
            ..SwingHand::default()
        };
        b.keep(wire_key(5, true), 0.0, hand);
        assert!(b.send(json!({ "t": "hit", "i": 5, "xs": 1 }), &mut |f| {
            sent.push(f.clone());
            true
        }));
        assert_eq!(sent[0]["q"], 1);
        // a technique's blow is its lead hand's: no off hand, and its press numbered once
        assert_eq!(
            (&sent[0]["sw"], &sent[0]["tc"], &sent[0]["tu"], sent[0].get("oh")),
            (&json!(2), &json!("cleave"), &json!(1), None)
        );
        let v = b.verdict(&json!({ "t": "blow", "i": 5, "xs": 1, "d": 8, "q": 1, "pz": 1 }), 10.0);
        assert!(matches!(v, Some(Verdict::Played(Played { d, dose_spent: true, .. })) if d == 8.0));
        assert_eq!(b.verdict(&json!({ "t": "blow", "i": 5, "xs": 1, "d": 8, "q": 1 }), 10.0), None, "once");
        for q in [2, 3] {
            b.keep(wire_key(5, true), 20.0, SwingHand::default());
            b.send(json!({ "t": "hit", "i": 5, "xs": 1 }), &mut |_| true);
            let v = b.verdict(&json!({ "t": "blow", "i": 5, "xs": 1, "d": 0, "q": q, "no": 1 }), 20.0);
            assert_eq!(v, Some(if q == 2 { Verdict::Said(GS_BLOW_REFUSED_TEXT) } else { Verdict::Quiet }));
        }
    }

    #[test]
    fn a_shaft_plays_by_its_shot_and_a_lapsed_swing_is_forgotten() {
        let mut b = Blows::default();
        b.shot(7);
        assert!(b.verdict(&json!({ "t": "blow", "i": 2, "d": 3, "sh": 7 }), 0.0).is_some());
        assert!(b.verdict(&json!({ "t": "blow", "i": 2, "d": 3, "sh": 8 }), 0.0).is_none());
        b.keep(wire_key(2, false), 0.0, SwingHand { off_strike: true, ..SwingHand::default() });
        let mut sent = Value::Null;
        b.send(json!({ "t": "hit", "i": 2 }), &mut |f| {
            sent = f.clone();
            true
        });
        assert_eq!(sent, json!({ "t": "hit", "i": 2, "bh": 1, "oh": 1, "q": 1 }));
        b.keep(wire_key(2, false), 0.0, SwingHand::default());
        b.send(json!({ "t": "hit", "i": 2 }), &mut |_| true);
        assert!(b.verdict(&json!({ "t": "blow", "i": 2, "d": 3, "q": 2 }), SERVED_SWING_KEPT_MS).is_none());
    }

    #[test]
    fn the_hand_names_its_blade_within_the_wires_bounds() {
        assert_eq!(Value::Object(hit_hand(None)), json!({ "bh": 1 }));
        let b = json!({ "templateIndex": 120, "material": 3, "uid": "00000000abcdef12" });
        assert_eq!(Value::Object(hit_hand(Some(&b))), json!({ "w": [120.0, 3.0], "u": "00000000abcdef12" }));
        assert!(hit_hand(Some(&json!({ "templateIndex": 1200 }))).is_empty());
    }
}
