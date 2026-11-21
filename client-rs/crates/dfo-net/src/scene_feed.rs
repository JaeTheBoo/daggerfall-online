//! What the world frame stands beside the place, from the relay's words: the Starfall's sky (its cell's ledgers and
//! the hub's holds, `onStar`, as src/scenes/starfall/starfallHost.js keeps them), the Rocket's stage (the hub's live event,
//! `onEvent`, as src/world/rocketEvent.js createRocket takes it) and the Elite Breach circle the eye stands in (the breach's
//! words folded as src/net/eliteGates/egLink.js does, `onEg`, and the circle's halls as src/scenes/eliteGates/egCircleHost.js
//! draws them).
//!
//! The wire carries the ledgers, the holds, the stage and the breach. The rest is the scene's: the night's star sites
//! (src/systems/starfall/starfallSites.js scans the map's ground), each star's heart and whether its landing is known
//! (`pixelTranslation` and the ground under it), the Rocket's anchor (the scene origin's place in the world), and the
//! circle's lamps (src/world/eliteGates/egHall.js egCircleLights builds them with the hall). The app passes those in or
//! adds them to what this answers.

use std::collections::HashMap;

use dfo_events::elite::law::{eg_circle_of_hall, EG_SPEC};
use dfo_events::starfall::client::{star_clock_phase, star_held_key};
use dfo_events::starfall::law::{star_lost_at, star_streak_bearing, star_times, P_HELD, P_LOST};
use dfo_events::starfall::sites::StarSite;
use dfo_hosts::events::starfall::{beacon_fade, SkyPhase, StarInSky};
use dfo_loot::left::eg_hall::hall_of::eg_circle_specs;
use dfo_loot::left::eg_link::{eg_state_empty, fold_eg};
use dfo_scene::events::rocket::ROCKET_EVENT;
use serde_json::Value;

use crate::account::jsops::js_string;
use crate::js::{number, truthy};

/// A star of the night, by what keys it: its night `n`, its place `k` in the night and its world pixel (any of
/// Tamriel's).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StarKey {
    pub n: f64,
    pub k: f64,
    pub px: f64,
    pub py: f64,
}

impl From<&StarSite> for StarKey {
    fn from(s: &StarSite) -> Self {
        StarKey { n: s.n, k: s.k, px: s.px, py: s.py }
    }
}

/// The Elite Breach circle the eye stands in, as far as the wire says it: the breach's seed, the circle, its span
/// decree and its five halls' specs (`null` where the law lays none). Maps to dfo-app `world::frame::EliteCircle`
/// field for field; that type's `lamps` are egCircleLights', which the scene builds from the same three numbers.
#[derive(Clone, Debug, PartialEq)]
pub struct EliteRow {
    pub seed: u32,
    pub c: f64,
    pub geo: i32,
    pub specs: Vec<Value>,
}

/// The relay's words the world frame reads.
#[derive(Clone, Debug)]
pub struct SceneBook {
    /// starHeldKey -> the cell's last ledger word (`st`).
    ledgers: HashMap<String, Value>,
    /// starHeldKey -> the hub's hold of it: its moment (`at`) as the word carried it.
    held: HashMap<String, Value>,
    /// The hub's live event now (`{ kind, at }` or null).
    live: Value,
    /// The breach's state (src/net/eliteGates/egLink.js `state()`).
    eg: Value,
    /// The circle last answered, kept while its seed, number and decree stand.
    circle: Option<EliteRow>,
    // pkg-winrows-starclaim
    /// starHeldKey -> the hub's whole hold word (`hd`: its `top` and count `c`), for the hold's line.
    hold_words: HashMap<String, Value>,
}

impl Default for SceneBook {
    fn default() -> Self {
        SceneBook {
            ledgers: HashMap::new(),
            held: HashMap::new(),
            live: Value::Null,
            eg: eg_state_empty(),
            circle: None,
            // pkg-winrows-starclaim
            hold_words: HashMap::new(),
        }
    }
}

/// The world frame's relay rows at one instant ([`crate::intent::NetWorld::scene_rows_at`], and boxed through
/// `WorldSource::scene_rows`): the scene's words to read the stars, the Rocket and the Elite circle from (the scene
/// passes its own sites, hearts and anchor), and the foes' tells.
#[derive(Clone, Debug)]
pub struct SceneRows {
    pub scene: SceneBook,
    pub foes: Vec<crate::foe_feed::FoeTell>,
    /// The Gate's court frame, courts and telegraph shapes (`WorldScene.gate`).
    pub gate: Option<crate::gate_feed::GateFloorRow>,
    /// `SectionRows.siege` and `SectionRows.camps`; the dragon needs the scene's site (`NetWorld::sections`).
    pub siege: Vec<dfo_events::siege::link::SiegeNpc>,
    pub camps: Vec<crate::section_feed::CampRow>,
}

/// src/systems/starfall/starfallClient.js `starHeldKey(n, s, px, py)` over the word's raw fields (`${n}.${s}@${px},${py}`): a field that
/// is no number keys as its text, and so matches no star of the night.
fn key_of(n: Option<&Value>, s: Option<&Value>, px: Option<&Value>, py: Option<&Value>) -> String {
    let t = |v: Option<&Value>| js_string(&v.cloned());
    format!("{}.{}@{},{}", t(n), t(s), t(px), t(py))
}

/// `x ?? y`'s left side: a field there and not null.
fn present(v: Option<&Value>) -> Option<&Value> {
    v.filter(|v| !v.is_null())
}

impl SceneBook {
    /// A word the relay told (`relay::Event::Feature`) at local clock `now`, ms: whether it was one of the scene's.
    pub fn heard(&mut self, on: &str, args: &[Value], now: f64) -> bool {
        let w = args.first().unwrap_or(&Value::Null);
        match on {
            "onStar" => self.on_star(w),
            // src/scenes/world.js takes it from the hub's link alone; the relay's set_event is its one source here
            "onEvent" => self.live = w.clone(),
            "onEg" => self.eg = fold_eg(&self.eg, w, now),
            _ => return false,
        }
        true
    }

    /// src/scenes/starfall/starfallHost.js onStar: a hold (`hd`), the night's holds at a hello (`hds`, never over one heard), else (any
    /// other `k`, or none) a cell's ledger; the receipt (`rc`) is the rewards' and not the sky's. A falsy word is none.
    fn on_star(&mut self, w: &Value) {
        if !truthy(w) {
            return;
        }
        let key = || key_of(w.get("n"), w.get("s"), w.get("px"), w.get("py"));
        match w.get("k").and_then(Value::as_str) {
            Some("rc") => {}
            Some("hds") => {
                for row in w.get("l").and_then(Value::as_array).into_iter().flatten() {
                    let key = key_of(row.get(0), row.get(1), row.get(2), row.get(3));
                    self.held.entry(key).or_insert_with(|| row.get(4).cloned().unwrap_or(Value::Null));
                }
            }
            Some("hd") => {
                self.held.insert(key(), w.get("at").cloned().unwrap_or(Value::Null));
                // pkg-winrows-starclaim: starfallHost.js onStar keeps the hold's `{ top, c, at }`
                self.hold_words.insert(key(), w.clone());
            }
            _ => {
                self.ledgers.insert(key(), w.clone());
            }
        }
    }

    /// src/scenes/starfall/starfallHost.js skyOf's reading of one star at `t` (ms, the shared clock): its phase, times and bearing off the
    /// night's clock, and its beacon's fade and gold off its ledger and hold. `heart` and `known` are the scene's
    /// (`placeOf`). None while the star is not in the sky (before its omen, or gone).
    pub fn star(&self, s: StarKey, heart: [f64; 3], known: bool, t: f64) -> Option<StarInSky> {
        let phase = match star_clock_phase(s.n, s.k, t) {
            "omen" => SkyPhase::Omen,
            "streak" => SkyPhase::Streak,
            "fallen" => SkyPhase::Fallen,
            "after" => SkyPhase::After,
            _ => return None,
        };
        let times = star_times(s.n, s.k);
        let key = star_held_key(s.n, s.k, s.px, s.py);
        let led = self.ledgers.get(&key);
        let led_num = |f: &str| led.and_then(|l| l.get(f)).and_then(Value::as_f64);
        let hold = self.held.get(&key);
        let held = hold.is_some() || led_num("p") == Some(P_HELD);
        // `looks`: undecided while fallen, or after it inside the grace
        let undecided = phase == SkyPhase::Fallen || (phase == SkyPhase::After && t < star_lost_at(s.n, s.k));
        let lost = !held && (led_num("p") == Some(P_LOST) || !undecided);
        let fade = if matches!(phase, SkyPhase::Fallen | SkyPhase::After) {
            // `held.at ?? ledger.hd ?? t`, read as `t - x` reads it
            let raw = present(hold).or_else(|| present(led.and_then(|l| l.get("hd"))));
            let held_at = held.then(|| raw.map_or(t, |x| number(Some(x))));
            beacon_fade(t - times.fall_at, led_num("lt"), held_at, lost, t)
        } else {
            0.0
        };
        Some(StarInSky {
            phase,
            heart,
            omen_at: times.omen_at,
            streak_at: times.streak_at,
            fall_at: times.fall_at,
            bearing: star_streak_bearing(s.n, s.k),
            known,
            fade,
            held,
        })
    }

    // pkg-winrows-starclaim
    /// starfallHost.js onStar's `ledgers.get(key)`: a star's last cell ledger (`st`).
    pub fn star_ledger(&self, key: &str) -> Option<&Value> {
        self.ledgers.get(key)
    }

    /// starfallHost.js onStar's `held.get(key)`: the hub's hold word of a star, `None` before one (or for a hello's
    /// bare `hds` row, which carries no count).
    pub fn star_hold(&self, key: &str) -> Option<&Value> {
        self.hold_words.get(key)
    }

    // pkg-winrows-timers
    /// starfallHost.js timerRows' `decided(key)`: a star held (the hub's word) or its ledger held or lost.
    pub fn star_decided(&self, key: &str) -> bool {
        let p = self.ledgers.get(key).and_then(|l| l.get("p")).and_then(Value::as_f64);
        self.held.contains_key(key) || p == Some(P_HELD) || p == Some(P_LOST)
    }

    /// The Rocket's stage moment (ms, the relay's clock) while the hub's event is the Rocket: `Number(ev.at)`, NaN
    /// when the word carries none (rocketPhase reads that as the cycle's first moment). Its fade in and out over
    /// ROCKET_FADE_S is the frame's (createRocket `tick`).
    pub fn rocket_at(&self) -> Option<f64> {
        (self.live.get("kind").and_then(Value::as_str) == Some(ROCKET_EVENT)).then(|| number(self.live.get("at")))
    }

    /// The hub's live event as its last `onEvent` word carried it (`{ kind, at }`, or null when none is live).
    pub fn live(&self) -> &Value {
        &self.live
    }

    /// The breach's state as its words left it (src/net/eliteGates/egLink.js `state()`).
    pub fn eg_state(&self) -> &Value {
        &self.eg
    }

    /// src/scenes/eliteGates/egClient.js `gateOpen(h)`: whether a Rampart's portcullis in hall `h` stands open (its
    /// door open, or the company past it).
    pub fn eg_gate_open(&self, h: i64) -> bool {
        let at = number(self.eg.get("h"));
        let sg = self.eg.get("sg").and_then(Value::as_str);
        at > h as f64 || (at == h as f64 && matches!(sg, Some("closing" | "rest" | "end")))
    }

    /// The circle of the hall the breach stands in (`egCircleOfHall(h)`), with its halls as the circle host lays them
    /// (`egCircleSpecs(seed, c, geo)` under the build's law, as the host names none). None before the breach stands a
    /// hall. Whether the eye is inside it is the scene's (the place is an EG hall).
    // `!(h > 0)` keeps the JS's NaN reading: no hall
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    pub fn elite(&mut self) -> Option<EliteRow> {
        let s = &self.eg;
        let h = number(s.get("h"));
        // src/scenes/eliteGates/egClient.js spireFrame: `!E.b` and `!(E.h > 0)` stand no circle
        if !s.get("b").is_some_and(truthy) || !(h > 0.0) {
            return None;
        }
        let seed = dfo_js::to_uint32(number(s.get("seed")));
        let geo = dfo_js::to_int32(number(s.get("geo")));
        let c = eg_circle_of_hall(h);
        if let Some(row) = self.circle.as_ref().filter(|r| r.seed == seed && r.c == c && r.geo == geo) {
            return Some(row.clone());
        }
        let specs = eg_circle_specs(seed, c, geo, EG_SPEC).into_iter().map(|v| v.unwrap_or(Value::Null)).collect();
        let row = EliteRow { seed, c, geo, specs };
        self.circle = Some(row.clone());
        Some(row)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_portcullis_stands_open_behind_the_company_and_as_its_door_opens() {
        let mut b = SceneBook { eg: json!({ "h": 3, "sg": "fight" }), ..SceneBook::default() };
        assert!(b.eg_gate_open(2) && !b.eg_gate_open(3) && !b.eg_gate_open(4));
        b.eg = json!({ "h": 3, "sg": "rest" });
        assert!(b.eg_gate_open(3));
        assert!(!SceneBook::default().eg_gate_open(0), "no breach, no hall past");
    }

    #[test]
    fn the_scene_hears_only_its_own_words() {
        let mut b = SceneBook::default();
        assert!(!b.heard("onRaid", &[json!({"k": "st"})], 0.0));
        assert!(b.heard("onEvent", &[json!({"kind": "rocket", "at": 12}), json!({"live": true})], 0.0));
        assert_eq!(b.rocket_at(), Some(12.0));
        b.heard("onEvent", &[Value::Null], 0.0);
        assert_eq!(b.rocket_at(), None);
        // a hold at a hello never overwrites one heard
        b.heard("onStar", &[json!({"k": "hd", "n": 5, "s": 1, "px": -40, "py": 1200, "at": 77})], 0.0);
        b.heard("onStar", &[json!({"k": "hds", "l": [[5, 1, -40, 1200, 99]]})], 0.0);
        assert_eq!(b.held.get(&star_held_key(5.0, 1.0, -40.0, 1200.0)), Some(&json!(77)));
        assert!(b.elite().is_none(), "no breach yet");
    }

    #[test]
    fn a_star_word_keys_and_holds_as_the_js_reads_it_raw() {
        let mut b = SceneBook::default();
        // `05` keys as `05.1@..`, which no star of the night is
        b.heard("onStar", &[json!({"k": "hd", "n": "05", "s": 1, "px": -40, "py": 1200, "at": 77})], 0.0);
        assert!(!b.held.contains_key(&star_held_key(5.0, 1.0, -40.0, 1200.0)));
        assert!(b.held.contains_key("05.1@-40,1200"));
        // a word with no `k` is a ledger, as is a `k` that is no string
        b.heard("onStar", &[json!({"n": 5, "s": 2, "px": 1, "py": 2, "p": 1})], 0.0);
        b.heard("onStar", &[json!({"k": 7, "n": 5, "s": 3, "px": 1, "py": 2})], 0.0);
        assert!(b.ledgers.contains_key("5.2@1,2") && b.ledgers.contains_key("5.3@1,2"));
        b.heard("onStar", &[json!(0)], 0.0);
        assert_eq!(b.ledgers.len(), 2, "a falsy word is none");
    }
}
