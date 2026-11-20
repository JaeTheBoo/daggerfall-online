//! The Elite ascent (`egAscent.js`): the route a law-9 hall climbs, laid through the hall's closures.

use super::lay::Lay;
use super::room::{Climb, Well};

/// One course of the route: a box the road runs through.
#[derive(Clone, Debug, Default)]
pub struct Seg {
    pub x0: f64,
    pub x1: f64,
    pub z0: f64,
    pub z1: f64,
    pub y0: f64,
    pub y1: f64,
    pub broken: bool,
}

/// A part's volume, `b` as `[x0, y0, z0, x1, y1, z1]`.
#[derive(Clone, Debug, Default)]
pub struct Vol {
    pub b: [f64; 6],
}

/// One link of the route's graph.
#[derive(Clone, Debug, Default)]
pub struct ALink {
    pub a: usize,
    pub b: usize,
    pub kind: String,
    pub road: f64,
    pub len: f64,
    pub one: f64,
    pub climb: Option<f64>,
}

/// A room the ascent laid: its kind and its hero record.
#[derive(Clone, Debug)]
pub struct ARoom {
    pub k: &'static str,
    pub hero: serde_json::Value,
}

/// What the ascent lays besides the parts: the route and its volumes.
#[derive(Clone, Debug, Default)]
pub struct Asc {
    pub segs: Vec<Seg>,
    pub vols: Vec<Vol>,
    pub nodes: Vec<[f64; 3]>,
    pub links: Vec<ALink>,
    pub main: Vec<usize>,
    pub climbs: Vec<Climb>,
    pub voids: Vec<Well>,
    pub rooms: Vec<ARoom>,
}

/// Lays the ascent; `None` when no course stands.
pub fn eg_ascent_lay(_l: &mut Lay) -> Option<Asc> {
    None
}

/// `egAscentSane(spec)`: why the route is not sane, or "".
pub fn eg_ascent_sane(_spec: &serde_json::Value) -> String {
    String::new()
}
