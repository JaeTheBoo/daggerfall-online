//! His host on the Burning Court (src/scenes/gate/gateHost.js `createGateHost`), as far as this screen shows it from
//! the court's state (dfo-net gate_feed's fold, the relay's `lg`): a wave's rising said once, each one gone played out
//! in words (drunk, felled, the Tithe-Imp caught or fled, the bearers crumbled), where each one stands for the
//! target bar and the hit frames, and the ward's and the tithe's glow. The shapes on the floor are the gate feed's
//! (`floor_of`); the sprites, the cues and the blows' verdicts on my feet are not stood here (see the report).

use std::collections::{HashMap, HashSet};

use dfo_events::gate::brain::{attack_by_id, host, host_at, profile_of, Move, COURT_CENTRE};
use dfo_events::gate::law::{gate_boss_of, GATE_BOSSES};
use dfo_hosts::events::gate_boss::WARD_COLOR;
use dfo_hosts::gate::host::{
    host_look_of, text, wave_line, HostLook, HOST_LATE_MS, HOST_LIGHT_RANGE, HOST_LIGHT_Y, TITHE_GOLD,
};
use serde_json::Value;

/// One of his host standing, as this screen sees it.
#[derive(Clone, Debug, PartialEq)]
pub struct HostBody {
    pub i: i64,
    pub look: HostLook,
    /// Its feet in the dungeon's frame, and its health as the relay last said it.
    pub feet: [f64; 3],
    pub hp: f64,
}

/// A glow one of them casts: where, how far, its colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HostLight {
    pub at: [f64; 3],
    pub range: f64,
    pub color: [f64; 3],
}

/// The host's memory between frames: the fight's day, the waves said, the gone seen, the crumbles said.
#[derive(Default)]
pub struct GateHost {
    day: Option<f64>,
    seen: HashMap<i64, HostLook>,
    waves_said: HashSet<String>,
    gone_seen: HashSet<String>,
    crumble_said: HashSet<String>,
    pub bodies: Vec<HostBody>,
    pub lights: Vec<HostLight>,
}

fn f(v: &Value, k: &str) -> f64 {
    v.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN)
}
fn move_of(v: Option<&Value>) -> Option<Move> {
    let m = v.filter(|m| m.is_object())?;
    Some(Move { x: f(m, "x"), z: f(m, "z"), tx: f(m, "tx"), tz: f(m, "tz"), v: f(m, "v"), at: f(m, "at") })
}
fn rows<'a>(s: &'a Value, k: &str) -> &'a [Value] {
    s.pointer(&format!("/lg/{k}")).and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

/// The court's fight's aspect (profileOf) and his name (gateCourt.js bossOf).
fn fight_of(s: &Value) -> (&'static str, &'static str) {
    let md: Option<Vec<&str>> =
        s.get("md").and_then(Value::as_array).map(|v| v.iter().filter_map(Value::as_str).collect());
    let sd = s.get("sd").is_some_and(|v| !v.is_null() && v != &Value::Bool(false) && v.as_f64() != Some(0.0));
    let aspect = profile_of(md.as_deref(), None, sd).aspect.id;
    let id = s.get("boss").and_then(Value::as_str);
    let boss = GATE_BOSSES.iter().find(|b| Some(b.id) == id).unwrap_or_else(|| gate_boss_of(f(s, "day")));
    (aspect, boss.name)
}

impl GateHost {
    /// Out of the court: every body put away and the fight forgotten.
    pub fn leave(&mut self) {
        *self = GateHost::default();
    }

    /// One frame of the court's state `s` at the relay's clock `t` (ms): answers the lines his host says now.
    pub fn frame(&mut self, s: &Value, t: f64) -> Vec<String> {
        let day = s.get("day").and_then(Value::as_f64);
        if day.is_none() || s.get("lg").is_none_or(Value::is_null) {
            if self.day.is_some() || !self.bodies.is_empty() {
                self.leave();
            }
            return Vec::new();
        }
        if day != self.day {
            self.leave();
            self.day = day;
        }
        let (aspect, boss) = fight_of(s);
        let fell = s.get("fell").is_some_and(|v| !v.is_null() && v != &Value::Bool(false));
        let wrath = s.get("wrath").is_some_and(|v| !v.is_null());
        let shield_until = f(s, "shieldUntil");
        let (mut out, mut bodies, mut lights) = (Vec::new(), Vec::new(), Vec::new());
        for a in rows(s, "ads") {
            let (i, k) = (f(a, "i") as i64, f(a, "k") as i64);
            let look = self.seen.entry(i).or_insert_with(|| host_look_of(k, aspect)).clone();
            let rose = f(a, "rose");
            if rose.is_finite() && t - rose <= HOST_LATE_MS && !fell && !wrath {
                let wave = format!("{k}@{rose}");
                if self.waves_said.insert(wave) {
                    // the Vanguard's waves are said by the court's own words
                    let vg = s.pointer("/vg/0").and_then(Value::as_f64);
                    out.extend(wave_line(vg, k, look.plural));
                }
            }
            let [x, z] = host_at(f(a, "x"), f(a, "z"), move_of(a.get("mv")).as_ref(), t);
            let at = [COURT_CENTRE[0] + x, COURT_CENTRE[1] + look.hover, COURT_CENTRE[2] + z];
            let (bearer, tithe) = (k == host::BEARER as i64, k == host::TITHE as i64);
            if (bearer && t < shield_until) || tithe {
                let c = if tithe { TITHE_GOLD } else { WARD_COLOR };
                #[allow(clippy::approx_constant)] // the JS's own 6.283, not TAU
                let seed = (i as f64 * 0.618_033_9) % 1.0 * 6.283;
                let g = 0.8 + 0.25 * (t / 180.0 + seed).sin();
                let at = [at[0], COURT_CENTRE[1] + HOST_LIGHT_Y, at[2]];
                lights.push(HostLight { at, range: HOST_LIGHT_RANGE, color: c.map(|v| v * g) });
            }
            bodies.push(HostBody { i, look, feet: at, hp: f(a, "h") });
        }
        let bearer = host::BEARER as f64;
        let gone = rows(s, "gone");
        let unseen = |g: &Value| format!("{}@{}", f(g, "i"), f(g, "at"));
        let mut left = rows(s, "ads").iter().filter(|a| f(a, "k") == bearer).count() as i64
            + (gone.iter())
                .filter(|g| f(g, "k") == bearer && f(g, "w") == 0.0 && !self.gone_seen.contains(&unseen(g)))
                .count() as i64;
        let wrath_gathers =
            s.pointer("/atk/a").and_then(Value::as_f64).and_then(attack_by_id).is_some_and(|a| a.key == "wrath");
        for g in gone {
            let key = unseen(g);
            if !self.gone_seen.insert(key) {
                continue;
            }
            let (k, w) = (f(g, "k"), f(g, "w"));
            if k == bearer && w == 0.0 {
                left -= 1;
            }
            let i = f(g, "i") as i64;
            let look = self.seen.remove(&i).unwrap_or_else(|| host_look_of(k as i64, aspect));
            if t - f(g, "at") > HOST_LATE_MS {
                continue;
            }
            let who = g.get("n").and_then(Value::as_str).unwrap_or("");
            if w == 1.0 {
                out.push(text::drunk(boss, look.name));
            } else if k == bearer && w == 0.0 {
                out.push(text::felled(who, left));
            } else if k == host::TITHE as f64 && !fell && !wrath {
                out.push(if w == 0.0 { text::tithe_caught(who) } else { text::TITHE_ESCAPED.into() });
            } else if k == bearer
                && w == 2.0
                && !fell
                && !wrath
                && !wrath_gathers
                && self.crumble_said.insert(f(g, "at").to_string())
            {
                out.push(text::CRUMBLED.into());
            }
        }
        let live: HashSet<i64> = bodies.iter().map(|b| b.i).collect();
        self.seen.retain(|i, _| live.contains(i));
        (self.bodies, self.lights) = (bodies, lights);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn court(ads: Value, gone: Value) -> Value {
        json!({ "day": 3, "lg": { "ads": ads, "gone": gone }, "shieldUntil": 5000 })
    }

    #[test]
    fn a_wave_is_said_once_as_it_rises_and_a_bearer_glows_under_his_ward() {
        let mut h = GateHost::default();
        let s = court(json!([{ "i": 1, "k": 2, "h": 50, "x": 3, "z": 4, "mv": null, "rose": 900 }]), json!([]));
        assert_eq!(h.frame(&s, 1000.0), vec![text::BEARERS.to_string()]);
        assert!(h.frame(&s, 1100.0).is_empty(), "said once");
        assert_eq!(h.bodies.len(), 1);
        assert_eq!(h.bodies[0].feet[0], COURT_CENTRE[0] + 3.0);
        assert_eq!(h.lights.len(), 1, "a bearer glows while his ward holds");
        h.frame(&s, 6000.0);
        assert!(h.lights.is_empty(), "his ward gone, the glow too");
    }

    #[test]
    fn the_gone_are_played_out_in_words_once() {
        let mut h = GateHost::default();
        let ads = json!([{ "i": 2, "k": 2, "h": 50, "x": 0, "z": 0, "rose": -5000 }]);
        let gone = json!([{ "i": 1, "k": 2, "w": 0, "n": "Mara", "at": 1000, "x": 0, "z": 0 }]);
        assert_eq!(h.frame(&court(ads, gone.clone()), 1500.0), vec![text::felled("Mara", 1)]);
        assert!(h.frame(&court(json!([]), gone), 1600.0).is_empty(), "seen once");
        let drunk = json!([{ "i": 9, "k": 0, "w": 1, "at": 2000, "x": 0, "z": 0 }]);
        let said = h.frame(&court(json!([]), drunk), 2100.0);
        assert!(said[0].ends_with("reaches Valkynaz Ruhn and heals him."), "{said:?}");
        let stale = json!([{ "i": 8, "k": 6, "w": 0, "at": 0, "x": 0, "z": 0 }]);
        assert!(h.frame(&court(json!([]), stale), 9000.0).is_empty(), "a stale word is not said");
    }

    #[test]
    fn no_fight_no_host() {
        let mut h = GateHost::default();
        h.frame(&court(json!([{ "i": 1, "k": 0, "x": 0, "z": 0 }]), json!([])), 0.0);
        assert!(h.frame(&json!({ "day": null }), 0.0).is_empty());
        assert!(h.bodies.is_empty());
    }
}
