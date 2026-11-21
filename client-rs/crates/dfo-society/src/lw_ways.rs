//! The road a town's travellers walk to another town (`src/systems/livingWorld/ways.js`): the Travel Options planner
//! (src/systems/travel/travelRoute.js `planRoute`, another group's) on the roads the world draws.
//!
//! A pair of towns is asked once, in one direction (the lower map id first), and the other way is its reverse, so a
//! party walks out and home on one line and every client walks it alike. A different network is a different road:
//! the book is cleared when the network it planned on changes, and `generation` moves with it. A few pairs are asked
//! a frame, and more while the frame's asking is cheap. A pair past the Bay, or across its edge, is the
//! [`BeyondPlanner`]'s.

use crate::lw_beyond_ways::in_bay;
use dfo_sheet::js::number_to_string;
use std::collections::HashMap;

/// New pairs asked a frame, at the least.
pub const WAYS_PER_FRAME: f64 = 2.0;
/// More pairs past them while the frame's asking has taken under this many milliseconds.
pub const WAYS_MS_PER_FRAME: f64 = 2.0;
/// Never more than this many pairs a frame, whatever the clock reads.
pub const WAYS_MAX_PER_FRAME: f64 = 32.0;

/// A way: the world pixels it walks, each step's kind, and its cost when the planner gives one.
#[derive(Clone, Debug, PartialEq)]
pub struct WayPlan {
    pub pixels: Vec<[i64; 2]>,
    pub kinds: Vec<String>,
    pub cost: Option<f64>,
}

/// A town as the ways see it: its map id and its world pixel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WayTown {
    pub map_id: f64,
    pub px: i64,
    pub py: i64,
}

/// The Bay's half of what the way book reads: the host's.
pub trait WayWorld {
    /// The drawn network's identity, `None` until it is built.
    fn roads(&mut self) -> Option<u64>;
    /// `planRoute` from pixel `a` to `b` on the drawn network and the game's ground; `None` for no way.
    fn plan(&mut self, a: [i64; 2], b: [i64; 2]) -> Option<WayPlan>;
    /// The clock the frame's asking is timed by (milliseconds).
    fn now(&mut self) -> f64;
    /// The land's pieces fetched for a new network (src/systems/travel/landPiecesKept.js): a token for the fetch begun, which the
    /// host hands back to [`WayBook::kept`] when it settles; `None` for none.
    fn keep(&mut self, _net: u64) -> Option<u64> {
        None
    }
}

/// The ways past the Bay (a [`crate::lw_beyond_ways::BeyondWays`] over its ground), and the build of the roads
/// past the Bay they are asked on.
pub trait BeyondPlanner {
    /// The build of the roads past the Bay: 0 while a region is still to land.
    fn epoch(&mut self) -> f64;
    /// The way from `a` to `b`: `Some(plan)`, `Some(None)` for none, `None` while it waits.
    fn plan(&mut self, a: [i64; 2], b: [i64; 2], cross: bool) -> Option<Option<WayPlan>>;
    fn frame(&mut self) {}
    fn clear(&mut self) {}
}

/// `createWayBook(deps)`: the ways asked, kept by pair.
#[derive(Clone, Debug, Default)]
pub struct WayBook {
    book: HashMap<String, Option<WayPlan>>,
    far: HashMap<String, Option<WayPlan>>,
    far_at: f64,
    edge: HashMap<String, Option<WayPlan>>,
    edge_net: Option<u64>,
    budget: f64,
    asked: f64,
    spent: f64,
    spend_ms: f64,
    net: Option<u64>,
    generation: u64,
    keeping: Option<u64>,
}

/// The kept way of the lower id's town to the other's, the reverse when `flip`.
fn turned(way: Option<WayPlan>, flip: bool) -> Option<WayPlan> {
    match way {
        Some(w) if flip => {
            let mut pixels = w.pixels;
            let mut kinds = w.kinds;
            pixels.reverse();
            kinds.reverse();
            Some(WayPlan { pixels, kinds, cost: None })
        }
        w => w,
    }
}

fn pair_key(p: &WayTown, q: &WayTown) -> String {
    format!("{}>{}", number_to_string(p.map_id), number_to_string(q.map_id))
}

impl WayBook {
    pub fn new() -> Self {
        WayBook { budget: WAYS_PER_FRAME, spend_ms: WAYS_MS_PER_FRAME, ..Default::default() }
    }

    /// A pair past the Bay, or across its edge (`cross`).
    fn far_way_of(
        &mut self,
        world: &mut dyn WayWorld,
        beyond: &mut dyn BeyondPlanner,
        (p, q): (&WayTown, &WayTown),
        flip: bool,
        cross: bool,
    ) -> Option<Option<WayPlan>> {
        let epoch = beyond.epoch();
        if !(epoch != 0.0 && !epoch.is_nan()) {
            return None; // a region still to land: no way is the one every client will walk yet
        }
        if epoch != self.far_at {
            if self.far_at != 0.0 && !self.far_at.is_nan() {
                self.far.clear();
                self.edge.clear();
                beyond.clear();
                self.generation += 1;
            }
            self.far_at = epoch;
        }
        let raw = if cross { world.roads() } else { None };
        if cross && raw.is_none() {
            return None;
        }
        if raw.is_some() && raw != self.edge_net {
            if self.edge_net.is_some() {
                self.edge.clear();
                self.generation += 1;
            }
            self.edge_net = raw;
        }
        let key = pair_key(p, q);
        let kept = if cross { self.edge.get(&key) } else { self.far.get(&key) }.cloned();
        let way = match kept {
            Some(w) => w,
            None => {
                if self.budget <= 0.0 && (self.spent >= self.spend_ms || self.asked >= WAYS_MAX_PER_FRAME) {
                    return None;
                }
                let t0 = world.now();
                let way = beyond.plan([p.px, p.py], [q.px, q.py], cross)?; // its ground still being read
                self.budget -= 1.0;
                self.asked += 1.0;
                self.spent += world.now() - t0;
                if cross { &mut self.edge } else { &mut self.far }.insert(key, way.clone());
                way
            }
        };
        Some(turned(way, flip))
    }

    /// `wayOf(a, b)`: the way from town `a` to town `b`: `Some(plan)`, `Some(None)` for none, `None` while it waits
    /// (the network not built yet, the land's pieces being fetched, or the frame's asking spent).
    pub fn way_of(
        &mut self,
        world: &mut dyn WayWorld,
        beyond: Option<&mut dyn BeyondPlanner>,
        a: &WayTown,
        b: &WayTown,
    ) -> Option<Option<WayPlan>> {
        let (past_a, past_b) = (!in_bay(a.px, a.py), !in_bay(b.px, b.py));
        let flip = a.map_id > b.map_id;
        let ends = if flip { (b, a) } else { (a, b) };
        match beyond {
            None if past_a != past_b => return Some(None), // across the Bay's edge with no land past it
            Some(beyond) if past_a || past_b => return self.far_way_of(world, beyond, ends, flip, past_a != past_b),
            _ => {}
        }
        let raw = world.roads()?;
        if Some(raw) != self.net {
            if self.net.is_some() {
                self.book.clear();
                self.generation += 1;
            }
            self.net = Some(raw);
            self.keeping = world.keep(raw);
        }
        if self.keeping.is_some() {
            return None;
        }
        let (p, q) = ends;
        let key = pair_key(p, q);
        let way = match self.book.get(&key) {
            Some(w) => w.clone(),
            None => {
                if self.budget <= 0.0 && !(self.spent < self.spend_ms && self.asked < WAYS_MAX_PER_FRAME) {
                    return None;
                }
                self.budget -= 1.0;
                self.asked += 1.0;
                let t0 = world.now();
                let way = world.plan([p.px, p.py], [q.px, q.py]);
                self.spent += world.now() - t0;
                self.book.insert(key, way.clone());
                way
            }
        };
        Some(turned(way, flip))
    }

    /// `frame(n, ms)`: a new frame: `n` pairs at the least, and more while the asking has taken under `ms`; and the
    /// ground past the Bay's reading renewed.
    pub fn frame(&mut self, n: f64, ms: f64, beyond: Option<&mut dyn BeyondPlanner>) {
        self.budget = n;
        self.asked = 0.0;
        self.spent = 0.0;
        self.spend_ms = ms;
        if let Some(b) = beyond {
            b.frame();
        }
    }

    /// The land's pieces fetch `token` settled: the ways no longer wait on it (a later fetch's token is kept).
    pub fn kept(&mut self, token: u64) {
        if self.keeping == Some(token) {
            self.keeping = None;
        }
    }

    /// Bumped each time the network changed under the book.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// The ways kept.
    pub fn size(&self) -> usize {
        self.book.len() + self.far.len() + self.edge.len()
    }

    /// The land's pieces fetch the ways wait on.
    pub fn keeping(&self) -> Option<u64> {
        self.keeping
    }
}
