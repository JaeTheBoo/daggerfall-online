//! The delve arc's three readers in a dungeon (src/scenes/dungeonContext.js `senseLookRound`/`senseFrame`,
//! `echoFrame`, `wayOutMark`): the look round lights what the plaque would name round the eye for a few seconds, the
//! chain's echo says a mover a press set going out of sight and lights it once found, and the way out points the
//! compass back along the walked trail. The rules are dfo-realm's (`dungeon::sense`, `dungeon::echo`) and dfo-sysb's
//! (`sw::way_out`); Enhanced skin only, each behind its own settings row.
//!
//! The press's list, the action objects, the plays heard and the held map's trail come in an [`ArcFeed`]: dfo-app has
//! no action system or trail record yet, so the client hands an empty feed and nothing lights (the seams are in the
//! report).

use std::time::Instant;

use dfo_motor::collider::Collider;
use dfo_realm::dungeon::echo::{
    box_middle, echo_line, echo_moved, is_echo_mover, EchoBook, ECHO_FIND_M, ECHO_LOOK_S, ECHO_NEAR_M, ECHO_PREF,
};
use dfo_realm::dungeon::sense::{
    box_distance, in_plain_sight, sense_card, sense_finds, sense_flat, sense_marks, sense_round, sense_secrets,
    sense_tier, SenseFind, SenseMark, SensePulse, SENSE_M, SENSE_MAX, SENSE_PREF,
};
use dfo_realm::dungeon::{aabb, Aabb, Raycast};
use dfo_sysb::sw::way_out::{step_hit_cuts, Portal, WayOut, WAY_PREF, WAY_STEP_END_M};
use serde_json::{json, Value};

/// What the look round, the echo and the way out read this frame.
#[derive(Clone, Debug, Default)]
pub struct ArcFeed {
    /// The press's own list (`dungeonActivationTargets`): `{ key, aabb: { min, max }, title }`, the plaque's title.
    pub targets: Vec<Value>,
    /// The action objects (`actions.objects`): `{ key, kind, state, moveState, special, triggerFlag, aabb }`.
    pub objects: Vec<Value>,
    /// The keys a chain moves (`actions.chainTargets()`).
    pub chain_targets: Vec<String>,
    /// The cascade's plays heard since the last frame (`onPlayed`'s ActionObject), each with its state before.
    pub played: Vec<(Value, String)>,
    /// How many times Info mode was asked for (`interactionModeAsks('info')`): a change is a look round.
    pub info_asks: u64,
    /// The held map's walked trail (cell keys) and its walked steps, once the way in is found.
    pub trail: Option<(Vec<String>, Vec<Option<Portal>>)>,
    /// The way in (the start marker).
    pub way_in: Option<[f64; 3]>,
}

/// What the arc hands the client this frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ArcOut {
    /// The glow's marks: the echo's found first, then the look round's.
    pub marks: Vec<SenseMark>,
    /// The compass's way out ([x, z]), None at the way in or switched off.
    pub way: Option<[f64; 2]>,
    /// Where a chain moved something out of sight, not yet found (the held map's `echoes`).
    pub echoes: Vec<[f64; 3]>,
    /// The echo's line, said once a press.
    pub lines: Vec<String>,
}

/// The motor's collider as the rules' ray.
// shortcut: the motor's collider holds the place's meshes only (no door or mover by key), so `skip` is not read; read
// it once the action objects stand in the collider.
struct Ray<'a>(&'a Collider);

impl Raycast for Ray<'_> {
    fn raycast_hit(&self, origin: [f64; 3], dir: [f64; 3], len: f64, _skip: Option<&str>) -> Option<f64> {
        Some(self.0.raycast(origin, dir, len, false)).filter(|d| d.is_finite() && *d < len)
    }
}

fn hypot3(x: f64, y: f64, z: f64) -> f64 {
    (x * x + y * y + z * z).sqrt()
}

fn box_of(o: &Value) -> Option<Aabb> {
    aabb(o.get("aabb"))
}

/// The delve arc's readers in one dungeon.
pub struct DelveArc {
    collider: Collider,
    sense: SensePulse,
    echo: SensePulse,
    book: EchoBook,
    way: WayOut,
    info_asks: u64,
    echo_look: f64,
    way_t: f64,
    way_at: Option<[f64; 2]>,
}

impl DelveArc {
    /// The arc over this dungeon's collider.
    pub fn new(collider: Collider) -> Self {
        DelveArc {
            collider,
            sense: SensePulse::default(),
            echo: SensePulse::default(),
            book: EchoBook::default(),
            way: WayOut::default(),
            info_asks: 0,
            echo_look: f64::NEG_INFINITY,
            way_t: f64::NEG_INFINITY,
            way_at: None,
        }
    }

    /// `senseLookRound`: answers how many it lit. `tier` is the `dungeon-sense` row's.
    fn look_round(&mut self, feed: &ArcFeed, eye: [f64; 3], t: f64, tier: &str) -> usize {
        let ray = Ray(&self.collider);
        let targets = Value::Array(feed.targets.clone());
        let name_of = |key: &str| {
            let t = feed.targets.iter().find(|t| t.get("key").and_then(Value::as_str) == Some(key))?;
            t.get("title").and_then(Value::as_str).map(str::to_owned)
        };
        let object = |key: &str| feed.objects.iter().find(|o| o.get("key").and_then(Value::as_str) == Some(key));
        let sees = |tg: &Value| {
            let (Some(b), key) = (box_of(tg), tg.get("key").and_then(Value::as_str).unwrap_or("")) else {
                return false;
            };
            let o = object(key);
            in_plain_sight(&ray, eye, &b, o.is_some().then_some(key), sense_flat(Some(tg), o))
        };
        let eye_v = json!(eye);
        let finds = sense_finds(Some(&targets), Some(&eye_v), &name_of, &sees, SENSE_M, SENSE_MAX);
        let secrets = if tier == "secrets" {
            let sees = |o: &Value, b: &Aabb| {
                in_plain_sight(&ray, eye, b, o.get("key").and_then(Value::as_str), sense_flat(None, Some(o)))
            };
            sense_secrets(&feed.objects, &feed.chain_targets, Some(&eye_v), &box_of, &sees, SENSE_M, SENSE_MAX)
        } else {
            Vec::new()
        };
        self.sense.pulse(t, &sense_round(&finds, &secrets, SENSE_MAX))
    }

    /// `echoFrame`: the plays heard said once a press and put in the book; the book's found movers lit.
    fn echo_frame(&mut self, feed: &ArcFeed, eye: [f64; 3], t: f64, on: bool) -> Option<String> {
        let mut line = None;
        let ray = Ray(&self.collider);
        if on {
            for (o, before) in &feed.played {
                if !is_echo_mover(Some(o)) || !echo_moved(Some(o), before) {
                    continue;
                }
                let Some(b) = box_of(o) else { continue };
                let at = box_middle(&b);
                if hypot3(at[0] - eye[0], at[1] - eye[1], at[2] - eye[2]) <= ECHO_NEAR_M {
                    continue;
                }
                let key = o.get("key").and_then(Value::as_str).unwrap_or("");
                if in_plain_sight(&ray, eye, &b, Some(key), sense_flat(None, Some(o))) {
                    continue;
                }
                self.book.add(key, at);
                line = line.or_else(|| Some(echo_line(Some(o), eye, at)));
            }
        }
        if !on || self.book.size() == 0 || t - self.echo_look < ECHO_LOOK_S {
            return line;
        }
        self.echo_look = t;
        let object = |key: &str| feed.objects.iter().find(|o| o.get("key").and_then(Value::as_str) == Some(key));
        let found = self.book.take(&mut |key, _| {
            let o = object(key);
            let Some(b) = o.and_then(box_of) else { return true };
            box_distance(&b, eye) <= ECHO_FIND_M && in_plain_sight(&ray, eye, &b, Some(key), sense_flat(None, o))
        });
        let lit: Vec<SenseFind> = (found.iter())
            .filter_map(|(key, _)| {
                let b = object(key).and_then(box_of)?;
                Some(SenseFind { key: key.clone(), kind: "secret", d: box_distance(&b, eye), card: sense_card(&b) })
            })
            .collect();
        if !lit.is_empty() {
            self.echo.pulse(t, &lit);
        }
        line
    }

    /// `wayOutMark`: the compass's way out, a few times a second.
    fn way_mark(&mut self, feed: &ArcFeed, feet: [f64; 3], eye: [f64; 3], t: f64) -> Option<[f64; 2]> {
        let (Some((trail, steps)), Some(way_in)) = (&feed.trail, feed.way_in) else {
            self.way_at = None;
            return None;
        };
        if t - self.way_t < 0.25 {
            return self.way_at;
        }
        self.way_t = t;
        let c = &self.collider;
        let mut sees = |p: &[f64; 3]| {
            let (dx, dy, dz) = (p[0] - eye[0], p[1] + 1.0 - eye[1], p[2] - eye[2]);
            let len = hypot3(dx, dy, dz);
            len.is_nan() || len <= 1e-3 || c.raycast(eye, [dx / len, dy / len, dz / len], len, false) >= len - 0.1
        };
        // wayStepClear: a waist-high ray between two trail cells; a wall at either end is the cell's own
        let mut clear = |p: &[f64; 3], q: &[f64; 3]| {
            let a = [p[0], p[1] + 0.9, p[2]];
            let (dx, dy, dz) = (q[0] - p[0], q[1] - p[1], q[2] - p[2]);
            let len = hypot3(dx, dy, dz);
            len.is_nan()
                || len <= 1e-3
                || !step_hit_cuts(c.raycast(a, [dx / len, dy / len, dz / len], len, false), len, WAY_STEP_END_M)
        };
        let start = Instant::now();
        let mut clock = || start.elapsed().as_secs_f64() * 1000.0;
        self.way_at = self.way.aim(trail, steps, Some(way_in), Some(feet), &mut sees, t, Some(&mut clear), &mut clock);
        self.way_at
    }

    /// One frame (`senseFrame` then `wayOutMark`): `t` the clock (s), `enhanced` the skin, `pref` a settings row's text
    /// (None unset).
    pub fn frame(
        &mut self,
        feed: &ArcFeed,
        eye: [f64; 3],
        feet: [f64; 3],
        t: f64,
        enhanced: bool,
        pref: &dyn Fn(&str) -> Option<String>,
    ) -> ArcOut {
        if feed.info_asks != self.info_asks {
            self.info_asks = feed.info_asks;
            let tier = sense_tier(pref(SENSE_PREF).map(Value::String).as_ref());
            if enhanced && tier != "off" {
                self.look_round(feed, eye, t, tier);
            }
        }
        let off = |key: &str| pref(key).as_deref() == Some("false");
        let echoes_on = enhanced && !off(ECHO_PREF);
        let lines = self.echo_frame(feed, eye, t, echoes_on).into_iter().collect();
        let (a, b) = (self.sense.lit(t), self.echo.lit(t));
        let echo = if b { self.echo.marks(t) } else { Vec::new() };
        let sense = if a { self.sense.marks(t) } else { Vec::new() };
        let marks = sense_marks(&echo, &sense, &|m: &SenseMark| m.key.as_str(), SENSE_MAX);
        let way = if enhanced && !off(WAY_PREF) {
            self.way_mark(feed, feet, eye, t)
        } else {
            self.way_at = None;
            None
        };
        ArcOut { marks, way, echoes: if echoes_on { self.book.points() } else { Vec::new() }, lines }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lever(key: &str, at: [f64; 3], state: &str) -> Value {
        let (lo, hi) = ([at[0] - 0.5, at[1], at[2] - 0.5], [at[0] + 0.5, at[1] + 1.0, at[2] + 0.5]);
        json!({ "key": key, "kind": "action", "state": state, "aabb": { "min": lo, "max": hi }, "title": "Lever" })
    }

    fn on(_: &str) -> Option<String> {
        None
    }

    #[test]
    fn an_info_ask_lights_what_the_plaque_names_and_it_fades() {
        let mut arc = DelveArc::new(Collider::new());
        let feed =
            ArcFeed { targets: vec![lever("act:1", [0.0, 0.0, 3.0], "start")], info_asks: 1, ..Default::default() };
        let out = arc.frame(&feed, [0.0, 1.6, 0.0], [0.0; 3], 10.0, true, &on);
        assert_eq!(out.marks.len(), 1);
        assert_eq!(out.marks[0].key, "sense:act:1");
        // the same ask count is no new round; the hold runs out
        let out = arc.frame(&feed, [0.0, 1.6, 0.0], [0.0; 3], 30.0, true, &on);
        assert!(out.marks.is_empty());
        // the classic skin looks round for nothing
        let mut arc = DelveArc::new(Collider::new());
        assert!(arc.frame(&feed, [0.0, 1.6, 0.0], [0.0; 3], 10.0, false, &on).marks.is_empty());
    }

    #[test]
    fn a_far_mover_is_said_once_and_found_in_sight() {
        let mut arc = DelveArc::new(Collider::new());
        let far = lever("act:9", [0.0, 0.0, 10.0], "end");
        // heard moving from "start" with no wall: in plain sight, not said
        let feed = ArcFeed { played: vec![(far.clone(), "start|".into())], ..Default::default() };
        let out = arc.frame(&feed, [0.0, 1.6, 0.0], [0.0; 3], 1.0, true, &on);
        assert!(out.lines.is_empty() && out.echoes.is_empty(), "a mover in plain sight is no echo");
        // switched off, nothing is heard
        let off = |k: &str| (k == ECHO_PREF).then(|| "false".to_string());
        let out = arc.frame(&feed, [0.0, 1.6, 0.0], [0.0; 3], 2.0, true, &off);
        assert!(out.lines.is_empty() && out.echoes.is_empty());
        // a wall at z = 5 between the eye and the mover: said once, kept in the book, found when the eye passes it
        let mut wall = Collider::new();
        let quad = [-20.0, -5.0, 5.0, 20.0, -5.0, 5.0, 20.0, 20.0, 5.0, -20.0, 20.0, 5.0];
        let id = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
        wall.add_mesh("w", &quad, &[0, 1, 2, 0, 2, 3], &id, None);
        let mut arc = DelveArc::new(wall);
        // the book's mover is looked for among the objects; one gone from them counts as found
        let feed = ArcFeed { objects: vec![far.clone()], ..feed };
        let out = arc.frame(&feed, [0.0, 1.6, 0.0], [0.0; 3], 1.0, true, &on);
        assert_eq!(out.lines.len(), 1, "{:?}", out.lines);
        assert!(out.lines[0].starts_with("Stone grinds somewhere"));
        assert_eq!(out.echoes.len(), 1);
        let objects = vec![far.clone()];
        let past = ArcFeed { objects, ..Default::default() };
        let out = arc.frame(&past, [0.0, 1.6, 8.0], [0.0, 0.0, 8.0], 2.0, true, &on);
        assert!(out.echoes.is_empty() && out.marks.iter().any(|m| m.key == "sense:act:9"), "found and lit");
    }

    #[test]
    fn the_way_out_needs_the_trail_and_points_none_at_the_way_in() {
        let mut arc = DelveArc::new(Collider::new());
        let out = arc.frame(&ArcFeed::default(), [0.0, 1.6, 0.0], [0.0; 3], 1.0, true, &on);
        assert_eq!(out.way, None, "no trail, no way out");
        let feed =
            ArcFeed { trail: Some((vec!["0,0,0".into()], vec![])), way_in: Some([0.0; 3]), ..Default::default() };
        let out = arc.frame(&feed, [0.0, 1.6, 0.0], [0.0; 3], 2.0, true, &on);
        assert_eq!(out.way, None, "standing at the way in");
    }
}
