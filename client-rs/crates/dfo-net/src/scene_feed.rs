//! What the world frame stands beside the place, from the relay's words: the Starfall's sky (its cell's ledgers and
//! the hub's holds, `onStar`, as scenes/starfall/starfallHost.js keeps them), the Rocket's stage (the hub's live event,
//! `onEvent`, as world/rocketEvent.js createRocket takes it) and the Elite Breach circle the eye stands in (the breach's
//! words folded as net/eliteGates/egLink.js does, `onEg`, and the circle's halls as scenes/eliteGates/egCircleHost.js
//! draws them).
//!
//! The wire carries the ledgers, the holds, the stage and the breach. The rest is the scene's: the night's star sites
//! (systems/starfall/starfallSites.js scans the map's ground), each star's heart and whether its landing is known
//! (`pixelTranslation` and the ground under it), the Rocket's anchor (the scene origin's place in the world), and the
//! circle's lamps (world/eliteGates/egHall.js egCircleLights builds them with the hall). The app passes those in or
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

use crate::js::number;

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
#[derive(Debug)]
pub struct SceneBook {
    /// starHeldKey -> the cell's last ledger word (`st`).
    ledgers: HashMap<String, Value>,
    /// starHeldKey -> the hub's hold of it: its moment (`at`), when it is a number.
    held: HashMap<String, Option<f64>>,
    /// The hub's live event now (`{ kind, at }` or null).
    live: Value,
    /// The breach's state (egLink.js `state()`).
    eg: Value,
    /// The circle last answered, kept while its seed, number and decree stand.
    circle: Option<EliteRow>,
}

impl Default for SceneBook {
    fn default() -> Self {
        SceneBook {
            ledgers: HashMap::new(),
            held: HashMap::new(),
            live: Value::Null,
            eg: eg_state_empty(),
            circle: None,
        }
    }
}

fn key_of(w: &Value, n: &str, s: &str, px: &str, py: &str) -> String {
    star_held_key(number(w.get(n)), number(w.get(s)), number(w.get(px)), number(w.get(py)))
}

impl SceneBook {
    /// A word the relay told (`relay::Event::Feature`) at local clock `now`, ms: whether it was one of the scene's.
    pub fn heard(&mut self, on: &str, args: &[Value], now: f64) -> bool {
        let w = args.first().unwrap_or(&Value::Null);
        match on {
            "onStar" => self.on_star(w),
            "onEvent" => self.live = w.clone(),
            "onEg" => self.eg = fold_eg(&self.eg, w, now),
            _ => return false,
        }
        true
    }

    /// starfallHost.js onStar: a hold (`hd`), the night's holds at a hello (`hds`, never over one heard), else a
    /// cell's ledger; the receipt (`rc`) is the rewards' and not the sky's.
    fn on_star(&mut self, w: &Value) {
        match w.get("k").and_then(Value::as_str) {
            None => {}
            Some("rc") => {}
            Some("hds") => {
                for row in w.get("l").and_then(Value::as_array).into_iter().flatten() {
                    let a = |i: usize| number(row.get(i));
                    let key = star_held_key(a(0), a(1), a(2), a(3));
                    self.held.entry(key).or_insert_with(|| row.get(4).and_then(Value::as_f64));
                }
            }
            Some("hd") => {
                let at = w.get("at").and_then(Value::as_f64);
                self.held.insert(key_of(w, "n", "s", "px", "py"), at);
            }
            Some(_) => {
                self.ledgers.insert(key_of(w, "n", "s", "px", "py"), w.clone());
            }
        }
    }

    /// starfallHost.js skyOf's reading of one star at `t` (ms, the shared clock): its phase, times and bearing off the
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
            let held_at = held.then(|| hold.copied().flatten().or_else(|| led_num("hd")).unwrap_or(t));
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

    /// The Rocket's stage moment (ms, the relay's clock) while the hub's event is the Rocket: `Number(ev.at)`, NaN
    /// when the word carries none (rocketPhase reads that as the cycle's first moment). Its fade in and out over
    /// ROCKET_FADE_S is the frame's (createRocket `tick`).
    pub fn rocket_at(&self) -> Option<f64> {
        (self.live.get("kind").and_then(Value::as_str) == Some(ROCKET_EVENT)).then(|| number(self.live.get("at")))
    }

    /// The breach's state as its words left it (egLink.js `state()`).
    pub fn eg_state(&self) -> &Value {
        &self.eg
    }

    /// The circle of the hall the breach stands in (`egCircleOfHall(h)`), with its halls as the circle host lays them
    /// (`egCircleSpecs(seed, c, geo)` under the build's law, as the host names none). None before the breach stands a
    /// hall. Whether the eye is inside it is the scene's (the place is an EG hall).
    // `!(h > 0)` keeps the JS's NaN reading: no hall
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    pub fn elite(&mut self) -> Option<EliteRow> {
        let s = &self.eg;
        let h = number(s.get("h"));
        if !s.get("b").is_some_and(Value::is_string) || !(h > 0.0) {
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
        assert_eq!(b.held.get(&star_held_key(5.0, 1.0, -40.0, 1200.0)), Some(&Some(77.0)));
        assert!(b.elite().is_none(), "no breach yet");
    }
}
