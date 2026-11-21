//! `src/scenes/seasonHost.js` `laneSites`: a theatre's Brass Fissures past the Bay (dfo-trades `pass::world`
//! `theatre_fissures`), an area's drawn once the roads past the Bay are laid over its box (`landedIn`), so every machine
//! keeps off the same roads. A theatre's areas are asked again as the roads' layer moves (its version, or every
//! SEASON_LANES_ASK_MS), one theatre's draw a moment (SEASON_LANE_DRAW_MS); everything is drawn again for a new stage,
//! scan, Bay network or roads' build.
//!
//! The host's `stageSites` is the Bay's fissures, then each warm theatre's ([`crate::event_theatres`]) from here, in
//! that order. Scans and road networks are named by the host's identity numbers (the JS compares the objects).

use dfo_trades::pass::world::{area_box, theatre_fissures, Fissure, OnRoad, TheatreScan};

/// `SEASON_LANES_ASK_MS`: a theatre's areas are asked again this often while the roads' version holds.
pub const SEASON_LANES_ASK_MS: f64 = 5000.0;
/// `SEASON_LANE_DRAW_MS`: one theatre's fissures are drawn at a time, this long before the next's.
pub const SEASON_LANE_DRAW_MS: f64 = 16.0;

/// The roads past the Bay's host (src/scenes/tamrielRoadsHost.js): `build`, and whether a box's roads are laid whole.
pub trait PastRoads {
    fn build(&self) -> f64;
    fn landed_in(&self, x0: i64, y0: i64, x1: i64, y1: i64) -> bool;
}

/// What a stage's ask carries: the stage, the scan, the Bay network and the roads (`R`, None with no host), and the clock.
pub struct LaneAsk<'a> {
    pub n: i64,
    pub stage: i64,
    pub scan: &'a TheatreScan,
    pub scan_id: u64,
    pub roads: Option<OnRoad<'a>>,
    pub roads_id: u64,
    pub past: Option<&'a dyn PastRoads>,
    pub roads_version: f64,
    pub now: f64,
}

#[derive(Clone, Debug)]
struct Lane {
    key: String,
    sc: u64,
    rn: u64,
    build: f64,
    asked: String,
    todo: Vec<(i64, Option<[i64; 4]>)>,
    areas: Vec<(i64, Vec<Fissure>)>,
    list: Vec<Fissure>,
}

/// The lanes' fissures, lane by lane, and when a theatre's were last drawn.
#[derive(Clone, Debug)]
pub struct LaneSites {
    lanes: Vec<(i64, Lane)>,
    drew_at: f64,
}

impl Default for LaneSites {
    fn default() -> Self {
        LaneSites { lanes: Vec::new(), drew_at: f64::NEG_INFINITY }
    }
}

impl LaneSites {
    /// `laneSites(lane, sc, at, rn)`: the lane's fissures as drawn so far.
    pub fn sites(&mut self, lane: i64, a: &LaneAsk) -> &[Fissure] {
        let key = format!("{}.{}", a.n, a.stage);
        let build = a.past.map_or(0.0, |r| r.build());
        let i = match self.lanes.iter().position(|(l, _)| *l == lane) {
            Some(i) => i,
            None => {
                self.lanes.push((lane, fresh(a, &key, build)));
                self.lanes.len() - 1
            }
        };
        let l = &mut self.lanes[i].1;
        if l.key != key || l.sc != a.scan_id || l.rn != a.roads_id || l.build != build {
            *l = fresh(a, &key, build);
        }
        let stamp =
            format!("{}:{}", dfo_js::num_str(a.roads_version), dfo_js::num_str((a.now / SEASON_LANES_ASK_MS).floor()));
        if l.todo.is_empty() || l.asked == stamp || a.now - self.drew_at < SEASON_LANE_DRAW_MS {
            return &self.lanes[i].1.list;
        }
        l.asked = stamp;
        let laid: Vec<i64> = l
            .todo
            .iter()
            .filter(|(_, b)| b.is_some_and(|b| a.past.is_some_and(|r| r.landed_in(b[0], b[1], b[2], b[3]))))
            .map(|(x, _)| *x)
            .collect();
        if laid.is_empty() {
            return &self.lanes[i].1.list;
        }
        self.drew_at = a.now;
        for x in &laid {
            match l.areas.iter_mut().find(|(k, _)| k == x) {
                Some(e) => e.1.clear(),
                None => l.areas.push((*x, Vec::new())),
            }
        }
        for f in theatre_fissures(a.n, a.stage, a.scan, a.roads, &|x| laid.contains(&x)) {
            if let Some(e) = l.areas.iter_mut().find(|(k, _)| *k == f.area) {
                e.1.push(f);
            }
        }
        l.todo.retain(|(x, _)| !laid.contains(x));
        let mut order: Vec<i64> = l.areas.iter().map(|(k, _)| *k).collect();
        dfo_js::sort_by(&mut order, |x, y| (*x - *y) as f64);
        l.list = order
            .iter()
            .flat_map(|k| l.areas.iter().find(|(x, _)| x == k).map(|e| e.1.clone()).unwrap_or_default())
            .collect();
        &self.lanes[i].1.list
    }
}

fn fresh(a: &LaneAsk, key: &str, build: f64) -> Lane {
    Lane {
        key: key.into(),
        sc: a.scan_id,
        rn: a.roads_id,
        build,
        asked: String::new(),
        todo: a.scan.by_area.iter().map(|(x, _)| (*x, area_box(a.scan, *x))).collect(),
        areas: Vec::new(),
        list: Vec::new(),
    }
}
