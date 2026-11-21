//! Port of src/scenes/naval/passageQuay.js: a booked ship comes in to her port's quay. Within BRING_IN_M of her port's
//! harbour, a berth free, her master ends the journey and her crew warp her along the water's way to the berth, where
//! the quays' docking makes her fast. A hull across her way holds her, as does a step that would lay her over land;
//! held TOW_FOUL_S by a still one (or land), or TOW_WAIT_S in all, the quay is given up and the landfall stands.
//!
//! The docking law (`dockFor`, `madeFast`, `warpStep`) and the hull's geometry are dfo-sysb's `naval::quays` and
//! `naval::ship_life`. The world's doors (the harbours, the water, the berths' holders, her pose, the hulls ahead and
//! the water grid's way) are [`QuayWorld`]. It moves only her own boat's pose, as Come Sail Away's warp seam does.

use std::collections::{HashMap, HashSet};

use dfo_sea::gunnery::hull_build;
use dfo_sysb::js::jsmath::{atan2, cos, hypot2 as hypot, sin};
use dfo_sysb::naval::passage::charter_record;
use dfo_sysb::naval::quays::{dock_for, made_fast, warp_step, Berth, DockBerth};
use dfo_sysb::naval::sea_clearance::HULL_LEAD_MIN_MPS;
use dfo_sysb::naval::ship_life::{alongside, footprint_clear};
use serde_json::Value;

use super::passage::Uid;

/// Within this of her port's harbour mouth (m), a free berth known there: her master brings her in.
pub const BRING_IN_M: f64 = 700.0;
/// Her way coming in (m/s), down to TOW_SLOW within TOW_EASE_M of her berth; her head comes round at TOW_TURN.
pub const TOW_WAY: f64 = 4.0;
pub const TOW_SLOW: f64 = 1.5;
pub const TOW_EASE_M: f64 = 60.0;
pub const TOW_TURN: f64 = 14.0 * (std::f64::consts::PI / 180.0);
/// A point of her way reached within this (m).
pub const TOW_REACH_M: f64 = 10.0;
/// Her way's last point: this far out from her place alongside (m), inside the quays' DOCK_REACH_M.
pub const TOW_LEAD_M: f64 = 20.0;
/// A hull this near ahead (m) holds her; held this long (s) by one lying still, the quay is given up.
pub const TOW_FOUL_M: f64 = 25.0;
pub const TOW_FOUL_S: f64 = 40.0;
/// A hull under way ahead is clearing her way: she waits on it, the wait bounded at this in all (s).
pub const TOW_WAIT_S: f64 = 120.0;
/// A harbour whose berth the water gives her no way to is asked again only after this (s).
pub const TOW_RETRY_S: f64 = 10.0;
/// Her way is planned this far clear of land past her beam (m), and she makes way only with her head within TOW_SWING.
pub const TOW_CLEAR_M: f64 = 3.0;
pub const TOW_SWING: f64 = 10.0 * (std::f64::consts::PI / 180.0);

const PI: f64 = std::f64::consts::PI;

/// mat4.js `wrapAngle`.
fn wrap_angle(a: f64) -> f64 {
    let mut r = a % (2.0 * PI);
    if r > PI {
        r -= 2.0 * PI;
    }
    if r <= -PI {
        r += 2.0 * PI;
    }
    r
}

/// A berth as the harbour book keeps it: its place, yaw and shore normal, and its approach out on the water.
#[derive(Clone, Debug, PartialEq)]
pub struct QuayBerth {
    pub pos: [f64; 2],
    pub yaw: f64,
    pub normal: [f64; 2],
    pub approach: [f64; 2],
}

/// A harbour of the book (`host.harbours`): its key, its town's name, its mouth, its berths (the town's nearest
/// first) and the hull its quays were laid for.
#[derive(Clone, Debug, PartialEq)]
pub struct QuayHarbour {
    pub key: String,
    pub name: String,
    pub mouth: [f64; 2],
    pub berths: Vec<QuayBerth>,
    pub hull: Option<i64>,
}

/// A hull ahead of her stem: how far (m) and her way (m/s).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ahead {
    pub d: f64,
    pub way: f64,
}

/// The world's doors (the JS `host`).
pub trait QuayWorld {
    fn harbours(&self) -> Vec<QuayHarbour>;
    fn harbour(&self, key: &str) -> Option<QuayHarbour> {
        self.harbours().into_iter().find(|h| h.key == key)
    }
    /// Water deep enough for `hull` here.
    fn is_water(&self, x: f64, z: f64, hull: i64) -> bool;
    fn dock_free(&self, key: &str, i: usize, boat: Uid) -> bool;
    /// A ship coming in to the berth goes to another (the quays' own).
    fn put_off(&mut self, key: &str, i: usize);
    /// Her root `[x, y, z]` and her yaw.
    fn boat_pose(&self, boat: Uid) -> ([f64; 3], f64);
    fn ahead(&self, p: [f64; 3], dx: f64, dz: f64, far: f64) -> Ahead;
    fn enabled(&self) -> bool;
    fn now(&self) -> f64;
    /// shipLife.js createWaterGrid({ isWater, hull }).path(from, to) over `water`: the way's points, or `None`.
    // shortcut: dfo-sysb does not port createWaterGrid yet, so the host plans the way; move it here once it does.
    fn water_path(
        &self,
        from: [f64; 2],
        to: [f64; 2],
        hull: i64,
        water: &dyn Fn(f64, f64, i64) -> bool,
    ) -> Option<Vec<[f64; 2]>>;
}

/// `beamWater`: water all round a point out to her beam and TOW_CLEAR_M, so a way's leg and corners keep her sides
/// off the land.
pub fn beam_water(is_water: &dyn Fn(f64, f64, i64) -> bool, hull: i64, x: f64, z: f64, h: i64) -> bool {
    let r = hull_build(hull).half_width + TOW_CLEAR_M;
    is_water(x, z, h)
        && (0..8).all(|k| {
            let a = (k as f64 / 8.0) * 2.0 * PI;
            is_water(x + sin(a) * r, z + cos(a) * r, h)
        })
}

/// The boat to bring in: her uid, her charter as saved, and her hull.
#[derive(Clone, Debug, PartialEq)]
pub struct QuayBoat {
    pub uid: Uid,
    pub charter: Value,
    pub hull: i64,
}

#[derive(Clone, Debug)]
struct Tow {
    boat: QuayBoat,
    key: String,
    i: usize,
    path: Vec<[f64; 2]>,
    idx: usize,
    foul: f64,
    held: f64,
    fast: bool,
    gave_up: bool,
}

/// One step's answer: her place `[x, z]` and head.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Warp {
    pub pos: [f64; 2],
    pub yaw: f64,
}

/// `createPassageQuay`'s answer.
#[derive(Default)]
pub struct PassageQuay {
    tow: Option<Tow>,
    refused: HashSet<String>,
    no_way: HashMap<String, f64>,
}

impl PassageQuay {
    pub fn new() -> PassageQuay {
        PassageQuay::default()
    }

    /// Her port's harbour near her, its mouth within BRING_IN_M, and the first of its berths free for her.
    fn berth_for(&self, w: &dyn QuayWorld, boat: Uid, to: &str, at: [f64; 3]) -> Option<(QuayHarbour, usize)> {
        for h in w.harbours() {
            if h.berths.is_empty() || h.name != to || self.refused.contains(&h.key) {
                continue;
            }
            if w.now() - self.no_way.get(&h.key).copied().unwrap_or(f64::NEG_INFINITY) < TOW_RETRY_S {
                continue;
            }
            if hypot(h.mouth[0] - at[0], h.mouth[1] - at[2]) > BRING_IN_M {
                continue;
            }
            if let Some(i) = (0..h.berths.len()).find(|&k| w.dock_free(&h.key, k, boat)) {
                return Some((h, i));
            }
        }
        None
    }

    /// `begin`: a voyage under way within reach of her port's harbour: her way in planned, the berth taken for her,
    /// and the tow begun. True when it began.
    pub fn begin(&mut self, w: &mut dyn QuayWorld, boat: &QuayBoat) -> bool {
        let Some(rec) = charter_record(&boat.charter) else { return false };
        if !w.enabled() || self.tow.as_ref().is_some_and(|t| t.boat.uid == boat.uid) {
            return false;
        }
        let to = rec.pointer("/to/name").and_then(Value::as_str).unwrap_or("").to_string();
        let (at, _) = w.boat_pose(boat.uid);
        let Some((h, i)) = self.berth_for(w, boat.uid, &to, at) else { return false };
        let b = &h.berths[i];
        let side = alongside(b.pos, b.normal, boat.hull, h.hull.unwrap_or(dfo_sysb::naval::ship_life::BERTH_HULL));
        let end = [side[0] + b.normal[0] * TOW_LEAD_M, side[1] + b.normal[1] * TOW_LEAD_M];
        let hull = boat.hull;
        let (a_path, c_path) = {
            let wr: &dyn QuayWorld = w;
            let water = |x: f64, z: f64, hh: i64| wr.is_water(x, z, hh);
            let beam = |x: f64, z: f64, hh: i64| beam_water(&water, hull, x, z, hh);
            let a = wr.water_path([at[0], at[2]], b.approach, hull, &beam);
            let c = a.as_ref().and_then(|_| wr.water_path(b.approach, end, hull, &beam));
            (a, c)
        };
        let (Some(ap), Some(cp)) = (a_path, c_path) else {
            self.no_way.insert(h.key.clone(), w.now());
            return false;
        };
        let mut path = ap;
        path.extend(cp.into_iter().skip(1));
        self.tow = Some(Tow {
            boat: boat.clone(),
            key: h.key.clone(),
            i,
            path,
            idx: 0,
            foul: 0.0,
            held: 0.0,
            fast: false,
            gave_up: false,
        });
        w.put_off(&h.key, i);
        true
    }

    /// The tow, one step of Come Sail Away's warp seam: her place and head, or `None` where she is not the boat
    /// brought in (the seam's own law then).
    pub fn step(&mut self, w: &dyn QuayWorld, boat: Uid, dt: f64) -> Option<Warp> {
        if !self.tow.as_ref().is_some_and(|t| t.boat.uid == boat) || !w.enabled() {
            return None;
        }
        let (p, yaw) = w.boat_pose(boat);
        let tow = self.tow.as_mut().expect("checked above");
        let h = w.harbour(&tow.key);
        let Some((h, b)) = h.and_then(|h| h.berths.get(tow.i).cloned().map(|b| (h, b))) else {
            self.tow = None;
            return None;
        };
        let hull = tow.boat.hull;
        let berth = Berth { pos: b.pos, yaw: b.yaw, normal: b.normal };
        let dock = dock_for(
            p,
            yaw,
            hull,
            &[DockBerth {
                key: tow.key.clone(),
                index: tow.i as f64,
                berth,
                hull: h.hull,
                name: Some(h.name.clone()),
                free: true,
            }],
        );
        if let Some(d) = dock.as_ref().filter(|_| tow.fast || tow.idx + 1 >= tow.path.len()) {
            if made_fast(yaw, Some(d)) {
                tow.fast = true;
            }
            let (pos, y) = warp_step([p[0], p[2]], yaw, d, dt);
            return Some(Warp { pos, yaw: y });
        }
        if tow.fast {
            // moved off her berth: the quay's work is done
            self.tow = None;
            return None;
        }
        while tow.idx + 1 < tow.path.len()
            && hypot(tow.path[tow.idx][0] - p[0], tow.path[tow.idx][1] - p[2]) <= TOW_REACH_M
        {
            tow.idx += 1;
        }
        let q = tow.path[tow.idx];
        let (dx, dz) = (q[0] - p[0], q[1] - p[2]);
        let d = hypot(dx, dz);
        // her way's end reached and the dock not yet in reach of her head: warped round onto the berth's line
        let there = tow.idx + 1 >= tow.path.len() && d <= TOW_REACH_M;
        let line = if wrap_angle(b.yaw - yaw).abs() <= PI / 2.0 { b.yaw } else { wrap_angle(b.yaw + PI) };
        let want = if there {
            line
        } else if d > 1e-6 {
            atan2(dx, dz)
        } else {
            yaw
        };
        let turn = (-TOW_TURN * dt).max((TOW_TURN * dt).min(wrap_angle(want - yaw)));
        let head = wrap_angle(yaw + turn);
        let (fx, fz) = (sin(head), cos(head));
        let bow = hull_build(hull).bow_z;
        let ahead = w.ahead([p[0] + fx * bow, p[1], p[2] + fz * bow], fx, fz, TOW_FOUL_M);
        if ahead.d < TOW_FOUL_M {
            return self.held(p, head, dt, ahead.way >= HULL_LEAD_MIN_MPS);
        }
        let left = hypot(b.pos[0] - p[0], b.pos[1] - p[2]);
        let way = if left > TOW_EASE_M { TOW_WAY } else { TOW_SLOW + (TOW_WAY - TOW_SLOW) * (left / TOW_EASE_M) };
        // warped along her way, never along her head, and only once her head lies near it
        let s = if there {
            d.min(TOW_SLOW * dt)
        } else if wrap_angle(want - head).abs() <= TOW_SWING {
            d.min(way * dt)
        } else {
            0.0
        };
        let k = if d > 1e-6 { s / d } else { 0.0 };
        let next = Warp { pos: [p[0] + dx * k, p[2] + dz * k], yaw: head };
        // never laid over land: a step that would be is held (her turn alone where it fits), unless she lies over
        // land already, when she is warped on as her way goes
        let water = |x: f64, z: f64, hh: i64| w.is_water(x, z, hh);
        let fits = |q: [f64; 2], y: f64| footprint_clear(q, y, hull, &water);
        if !fits(next.pos, head) && fits([p[0], p[2]], yaw) {
            let y = if fits([p[0], p[2]], head) { head } else { yaw };
            return self.held(p, y, dt, false);
        }
        let tow = self.tow.as_mut().expect("still towing");
        tow.foul = 0.0;
        tow.held = 0.0;
        Some(next)
    }

    /// Held where she lies, her head `y`; a hull under way (`clearing`) runs the wait's clock alone.
    fn held(&mut self, p: [f64; 3], y: f64, dt: f64, clearing: bool) -> Option<Warp> {
        let tow = self.tow.as_mut()?;
        if !clearing {
            tow.foul += dt;
        }
        tow.held += dt;
        if tow.foul >= TOW_FOUL_S || tow.held >= TOW_WAIT_S {
            self.refused.insert(tow.key.clone());
            tow.gave_up = true;
            return None;
        }
        Some(Warp { pos: [p[0], p[2]], yaw: y })
    }

    /// Where her quay stands: "in" while she is brought in, "fast" made fast, "foul" her way in given up (said once,
    /// then `None`: the landfall's), else `None`.
    pub fn state(&mut self, boat: Uid) -> Option<&'static str> {
        let tow = self.tow.as_ref().filter(|t| t.boat.uid == boat)?;
        if tow.gave_up {
            self.tow = None;
            return Some("foul");
        }
        Some(if tow.fast { "fast" } else { "in" })
    }

    /// The world moved (the floating origin): her way with it.
    pub fn offset(&mut self, o: [f64; 3]) {
        for q in self.tow.iter_mut().flat_map(|t| t.path.iter_mut()) {
            q[0] += o[0];
            q[1] += o[2];
        }
    }

    /// Her passage over (her boat named), or the sea cleared (`None`): no tow.
    pub fn forget(&mut self, boat: Option<Uid>) {
        if boat.is_some_and(|b| !self.tow.as_ref().is_some_and(|t| t.boat.uid == b)) {
            return;
        }
        self.tow = None;
        self.refused.clear();
        self.no_way.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    type Leg = ([f64; 2], [f64; 2], Vec<[f64; 2]>);

    struct W {
        pose: ([f64; 3], f64),
        t: f64,
        ahead_at: f64,
        legs: Vec<Leg>,
        put_off: Vec<(String, usize)>,
    }

    impl QuayWorld for W {
        fn harbours(&self) -> Vec<QuayHarbour> {
            vec![QuayHarbour {
                key: "h1".into(),
                name: "Wayrest".into(),
                mouth: [0.0, 300.0],
                hull: Some(4),
                berths: vec![QuayBerth { pos: [0.0, 400.0], yaw: 0.0, normal: [-1.0, 0.0], approach: [-40.0, 360.0] }],
            }]
        }
        fn is_water(&self, _x: f64, _z: f64, _hull: i64) -> bool {
            true
        }
        fn dock_free(&self, _key: &str, _i: usize, _boat: Uid) -> bool {
            true
        }
        fn put_off(&mut self, key: &str, i: usize) {
            self.put_off.push((key.to_string(), i));
        }
        fn boat_pose(&self, _boat: Uid) -> ([f64; 3], f64) {
            self.pose
        }
        fn ahead(&self, p: [f64; 3], _dx: f64, _dz: f64, _far: f64) -> Ahead {
            if self.ahead_at > 0.0 && p[2] > self.ahead_at {
                Ahead { d: 10.0, way: 0.0 }
            } else {
                Ahead { d: f64::INFINITY, way: 0.0 }
            }
        }
        fn enabled(&self) -> bool {
            true
        }
        fn now(&self) -> f64 {
            self.t
        }
        fn water_path(
            &self,
            from: [f64; 2],
            to: [f64; 2],
            _hull: i64,
            water: &dyn Fn(f64, f64, i64) -> bool,
        ) -> Option<Vec<[f64; 2]>> {
            assert!(water(from[0], from[1], 1), "the beam's water is open water here");
            self.legs.iter().find(|(a, b, _)| *a == from && *b == to).map(|l| l.2.clone())
        }
    }

    fn pt(v: &Value) -> [f64; 2] {
        [v[0].as_f64().unwrap(), v[1].as_f64().unwrap()]
    }

    #[test]
    fn matches_the_js() {
        let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/portd-hosts/passagequay.json");
        let Ok(text) = std::fs::read_to_string(p) else { return };
        let fx: Value = serde_json::from_str(&text).unwrap();
        let legs: Vec<_> = fx["legs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| (pt(&l[0]), pt(&l[1]), l[2].as_array().unwrap().iter().map(pt).collect()))
            .collect();
        for (name, ahead_at) in [("clear", 0.0), ("foul", 200.0)] {
            let want = &fx[name];
            let mut w = W { pose: ([0.0; 3], 0.0), t: 0.0, ahead_at, legs: legs.clone(), put_off: Vec::new() };
            let boat = QuayBoat { uid: 5, hull: 1, charter: json!({ "to": { "name": "Wayrest", "px": 1, "py": 2 } }) };
            let mut q = PassageQuay::new();
            assert_eq!(q.begin(&mut w, &boat), want["began"].as_bool().unwrap(), "{name}");
            assert_eq!(w.put_off, vec![("h1".to_string(), 0)]);
            let steps = want["steps"].as_array().unwrap();
            for (i, s) in steps.iter().enumerate() {
                let got = q.step(&w, 5, 0.5);
                w.t += 0.5;
                let st = q.state(5);
                assert_eq!(st, s[1].as_str(), "{name} step {i} state");
                match (got, s[0].as_array()) {
                    (None, None) => {}
                    (Some(g), Some(e)) => {
                        let e: Vec<f64> = e.iter().map(|v| v.as_f64().unwrap()).collect();
                        for (a, b) in [g.pos[0], g.pos[1], g.yaw].iter().zip(&e) {
                            assert!((a - b).abs() < 1e-9, "{name} step {i}: {g:?} vs {e:?}");
                        }
                        w.pose = ([g.pos[0], 0.0, g.pos[1]], g.yaw);
                    }
                    (g, e) => panic!("{name} step {i}: {g:?} vs {e:?}"),
                }
            }
        }
    }
}
