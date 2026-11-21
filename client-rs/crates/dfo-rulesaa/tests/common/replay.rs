//! The watch's trace replayed: the JS's dice, sight asks, stands and disabled walkers, in its order, as a WatchHost.
use dfo_motor::jsmath::floor;
use dfo_rulesaa::roster::{Target, Watch, Watchman};
use dfo_rulesaa::spawn::{EnterExit, Person, Stand, WatchHost};
use dfo_rulesd::systems::quest::scene_mount::RingHit;
use serde_json::Value;

use super::f;

pub fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

fn same(x: f64, w: &Value) -> bool {
    x.to_bits() == f(w).to_bits() || (x.is_nan() && f(w).is_nan())
}

/// The JS trace as a host.
pub struct Replay<'a> {
    pub ev: &'a [Value],
    pub at: usize,
    pub fov: f64,
}

impl Replay<'_> {
    fn next(&mut self, kind: &str) -> &Value {
        let e = self.ev.get(self.at).unwrap_or_else(|| panic!("trace ended, wanted {kind} at {}", self.at));
        assert!(e[0] == kind, "event {}: wanted {kind}, the JS had {e}", self.at);
        self.at += 1;
        e
    }
    fn ask(&mut self, kind: &str, eye: [f64; 3], dir: [f64; 3], dist: f64) -> f64 {
        let e = self.next(kind).clone();
        assert!(
            (0..3).all(|k| same(eye[k], &e[1][k]) && same(dir[k], &e[2][k])) && same(dist, &e[3]),
            "{kind} ask {e}"
        );
        f(&e[4])
    }
    /// Every event of the trace was asked for.
    pub fn done(&self) {
        assert_eq!(self.at, self.ev.len(), "events left: {:?}", &self.ev[self.at..]);
    }
}

impl WatchHost for Replay<'_> {
    fn rand(&mut self) -> f64 {
        f(&self.next("r")[1])
    }
    fn stand(&mut self, s: &Stand) -> Option<f64> {
        while self.ev.get(self.at).is_some_and(|e| e[0] != "stood") {
            self.at += 1;
        }
        let e = self.next("stood").clone();
        let want = [s.pos[0], s.pos[1] + 0.1, s.pos[2]];
        assert!((0..3).all(|k| same(want[k], &e[1][k])), "stood at {want:?}, the JS {e}");
        assert!(same(s.yaw, &e[2]) && e[3] == s.defender, "stood facing {} defender {}, the JS {e}", s.yaw, s.defender);
        if let Some(i) = s.from {
            let d = self.next("dis");
            assert_eq!(f(&d[1]) as usize, i, "disabled walker");
        }
        Some(f(&e[4]))
    }
    fn swept(&self) -> bool {
        false
    }
    fn fov_degrees(&self) -> f64 {
        self.fov
    }
    fn ring_ray(&mut self, o: [f64; 3], d: [f64; 3], max: f64) -> Option<RingHit> {
        let (mut dist, mut normal) =
            if d[0] > 0.6 && d[1].abs() < 0.5 { (30.0, Some([-1.0, 0.0, 0.0])) } else { (f64::INFINITY, None) };
        if d[1] < -0.999 && d[0].abs() < 1e-6 && d[2].abs() < 1e-6 {
            let drop = o[1] - floor(o[0] / 10.0) * 0.5;
            if drop >= 0.0 && drop <= max && drop < dist {
                dist = drop;
                normal = Some([0.0, 1.0, 0.0]);
            }
        }
        if !dist.is_finite() || dist > max {
            return None;
        }
        Some(RingHit {
            point: [o[0] + d[0] * dist, o[1] + d[1] * dist, o[2] + d[2] * dist],
            normal: normal.unwrap_or([-d[0], -d[1], -d[2]]),
            distance: dist,
        })
    }
    fn sphere_overlaps(&mut self, p: [f64; 3], _r: f64) -> bool {
        p[2] > 40.0
    }
    fn raycast(&mut self, eye: [f64; 3], dir: [f64; 3], dist: f64) -> f64 {
        self.ask("ray", eye, dir, dist)
    }
    fn cover(&mut self, eye: [f64; 3], dir: [f64; 3], dist: f64) -> f64 {
        self.ask("cover", eye, dir, dist)
    }
    fn walk(&mut self, s: &mut [f64; 3], dx: f64, dz: f64, _h: f64) -> Option<bool> {
        s[0] += dx;
        s[2] += dz;
        Some(s[0] <= 3.0 || s[0].is_nan())
    }
}

/// The roster as the fixture writes it.
pub fn roster(v: &Value) -> Watch {
    let guards = v
        .as_array()
        .unwrap()
        .iter()
        .map(|g| Watchman {
            feet: v3(&g["feet"]),
            height: f(&g["height"]),
            dead: g["dead"] == true,
            corpse: g["corpse"] == true,
            defender: g["defender"] == true,
            leaving: g["leaving"] == true,
            beset: g["beset"] == true,
            raid_bearer: g["bearer"] == true,
            hunter: g["hunter"] == true,
            fleeing: g["fleeing"] == true,
            hostile: g["hostile"] == true,
            ally: g["ally"] == true,
            flee_left: f(&g["fleeLeft"]),
            target: Target::None,
        })
        .collect();
    Watch { guards, ..Watch::default() }
}

/// The roster's flags the JS shows, to compare.
pub fn shown(w: &Watch) -> Value {
    use super::num;
    w.guards
        .iter()
        .map(|g| {
            serde_json::json!({ "feet": [num(g.feet[0]), num(g.feet[1]), num(g.feet[2])], "height": num(g.height), "dead": g.dead,
                "corpse": g.corpse, "defender": g.defender, "leaving": g.leaving, "beset": g.beset, "bearer": g.raid_bearer,
                "hunter": g.hunter, "fleeing": g.fleeing, "hostile": g.hostile, "ally": g.ally, "fleeLeft": num(g.flee_left) })
        })
        .collect()
}

pub fn pool(v: &Value) -> Vec<Person> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|p| Person { pos: v3(&p["pos"]), fwd_yaw: f(&p["fwdYaw"]), guard: p["guard"] == true })
        .collect()
}

pub fn ee(v: &Value) -> Option<EnterExit> {
    v.as_object().map(|o| EnterExit {
        inside_dungeon: o.get("isPlayerInsideDungeon") == Some(&Value::Bool(true)),
        inside: o.get("isPlayerInside") == Some(&Value::Bool(true)),
        open_shop: o.get("insideOpenShop") == Some(&Value::Bool(true)),
        tavern: o.get("insideTavern") == Some(&Value::Bool(true)),
        residence: o.get("insideResidence") == Some(&Value::Bool(true)),
    })
}
