//! The town watch (src/systems/wagon/wagonWarden.js, and src/scenes/wagon/wagonWardenHost.js's book): a parked
//! wagon's stamp, where a throw lands, the offline road clock and a thrown team's record. The throw's show
//! (src/scenes/wagon/wagonWardenShow.js) and the guard's walk to the wagon are drawn, not here.

use dfo_motor::jsmath::sqrt;
use dfo_travel::js::{self, JsMath};
use dfo_wire::relay::limits::{WARDEN_LAND_REACH, WARDEN_ROAD_MS, WARDEN_TOWN_MAX};
use serde::Serialize;
use serde_json::Value;

use crate::upkeep::item::jnum;

pub const WARDEN_VENDOR: &str = "WagonWarden";
/// A city, a hamlet, a village (MapsFile's location types).
pub const WARDEN_TOWN_TYPES: [f64; 3] = [0.0, 1.0, 2.0];
pub fn is_warden_town(location_type: f64) -> bool {
    WARDEN_TOWN_TYPES.contains(&location_type)
}
pub const WARDEN_LAND_PAST: f64 = 40.0;
pub const WARDEN_LAND_SCATTER: f64 = 12.0;
pub const WARDEN_ROAD_SHARE: f64 = 1.0 / 3.0;
pub const WARDEN_FOOT_STEPS: usize = 3;
pub const WARDEN_SAME_NATIVES: f64 = 400.0;
pub const WARDEN_HORSE_BY_NATIVES: f64 = 480.0;
/// The walk grid's road weight (src/world/city/cityNavigation.js ROAD_WEIGHT) and its cell (NAV_CELL, metres).
pub const ROAD_WEIGHT: f64 = 15.0;
pub const NAV_CELL: f64 = 1.6;

/// Whether a horse at `horse` goes with a wagon at `wagon` ([x, z] natives).
pub fn horse_thrown_with(wagon: Option<[f64; 2]>, horse: Option<[f64; 2]>) -> bool {
    match (wagon, horse) {
        (Some(w), Some(h)) => {
            (h[0] - w[0]).abs() <= WARDEN_HORSE_BY_NATIVES && (h[1] - w[1]).abs() <= WARDEN_HORSE_BY_NATIVES
        }
        _ => false,
    }
}
pub fn thrown_text(town: &str) -> String {
    format!("The town watch has thrown your wagon out of {}!", if town.is_empty() { "town" } else { town })
}
pub const FETCH_TEXT: &str = "It lies past the edge of town. Walk out to it, or summon it.";

/// The share of a wagon's footprint on the town's road: a WARDEN_FOOT_STEPS square of samples over its box (`at` its
/// middle, `forward` its facing, `half` its half-size across and along, the location frame); off the grid is no road.
pub fn footprint_road_share(
    weight_at: &dyn Fn(i64, i64) -> f64,
    width: f64,
    height: f64,
    cell: f64,
    at: [f64; 2],
    forward: [f64; 2],
    half: [f64; 2],
) -> f64 {
    let fl = sqrt(forward[0] * forward[0] + forward[1] * forward[1]);
    let fl = if fl == 0.0 || fl.is_nan() { 1.0 } else { fl };
    let (fx, fz) = (forward[0] / fl, forward[1] / fl);
    let n = WARDEN_FOOT_STEPS;
    let mut road = 0.0;
    for i in 0..n {
        for j in 0..n {
            let step = |k: usize| if n > 1 { (k as f64 / (n - 1) as f64) * 2.0 - 1.0 } else { 0.0 };
            let (u, v) = (step(i), step(j));
            let x = at[0] + u * half[0] * fz + v * half[1] * fx;
            let z = at[1] - u * half[0] * fx + v * half[1] * fz;
            let (gx, gy) = ((x / cell).floor(), (z / cell).floor());
            if gx >= 0.0 && gy >= 0.0 && gx < width && gy < height && weight_at(gx as i64, gy as i64) == ROAD_WEIGHT {
                road += 1.0;
            }
        }
    }
    road / (n * n) as f64
}
/// Where a throw may land, straight out through each edge of the town's `rect` [x0, z0, x1, z1], the nearest first
/// (ties west, east, south, north), strayed along the edge by `stray` in [-1, 1].
pub fn landings_of(rect: [f64; 4], at: [f64; 2], stray: f64) -> Vec<[f64; 2]> {
    let [x0, z0, x1, z1] = rect;
    let d = [at[0] - x0, x1 - at[0], at[1] - z0, z1 - at[1]];
    let s = (-1.0_f64).js_max(1.0_f64.js_min(if stray.is_finite() { stray } else { 0.0 })) * WARDEN_LAND_SCATTER;
    let along = |v: f64, lo: f64, hi: f64| lo.js_max(hi.js_min(v + s));
    let out = [
        [x0 - WARDEN_LAND_PAST, along(at[1], z0, z1)],
        [x1 + WARDEN_LAND_PAST, along(at[1], z0, z1)],
        [along(at[0], x0, x1), z0 - WARDEN_LAND_PAST],
        [along(at[0], x0, x1), z1 + WARDEN_LAND_PAST],
    ];
    let mut idx = [0usize, 1, 2, 3];
    dfo_js::sort_by(&mut idx, |&i, &j| {
        let c = d[i] - d[j];
        if c == 0.0 || c.is_nan() {
            i as f64 - j as f64
        } else {
            c
        }
    });
    idx.iter().map(|&i| out[i]).collect()
}
pub fn landing_of(rect: [f64; 4], at: [f64; 2], stray: f64) -> [f64; 2] {
    landings_of(rect, at, stray)[0]
}
/// A wagon's stray off its anchor's natives, in [-1, 1].
pub fn stray_of(anchor: [f64; 2]) -> f64 {
    let a = js::to_int32(anchor[0]).wrapping_mul(73856093);
    let b = js::to_int32(anchor[1]).wrapping_mul(19349663);
    let mut h = (a ^ b) as u32;
    h = ((h ^ (h >> 15)) as i32).wrapping_mul(0x2c1b3c6d) as u32;
    h ^= h >> 12;
    (f64::from(h) / 4294967295.0) * 2.0 - 1.0
}

/// THE STAMP of a parked wagon: its anchor (natives), when it came to stand (wall ms), its town's map id, whether it
/// stands on a road, and where a throw lands.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Stamp {
    pub a: [f64; 2],
    pub at: f64,
    pub tw: Option<f64>,
    pub rd: bool,
    pub ly: Option<[f64; 2]>,
}
pub fn warden_stamp(a: [f64; 2], at: f64, tw: Option<f64>, rd: bool, ly: Option<[f64; 2]>) -> Stamp {
    let town = tw.is_some_and(|t| js::is_integer(t) && t >= 0.0 && t <= WARDEN_TOWN_MAX as f64) && ly.is_some();
    Stamp { a, at, tw: if town { tw } else { None }, rd: town && rd, ly: if town { ly } else { None } }
}
fn pt(v: Option<&Value>) -> Option<[f64; 2]> {
    let a = v?.as_array().filter(|a| a.len() == 2)?;
    Some([a[0].as_f64()?, a[1].as_f64()?])
}
/// A stamp read back from a save, or None.
pub fn valid_warden_stamp(s: &Value) -> Option<Stamp> {
    let a = pt(s.get("a"))?;
    let at = s.get("at")?.as_f64()?;
    let tw = s.get("tw").and_then(Value::as_f64).filter(|&t| js::is_integer(t));
    Some(warden_stamp(a, at, tw, s.get("rd") == Some(&Value::Bool(true)), pt(s.get("ly"))))
}
pub fn stamp_fits(stamp: Option<&Stamp>, anchor: Option<[f64; 2]>) -> bool {
    matches!((stamp, anchor), (Some(s), Some(a)) if s.a[0] == a[0] && s.a[1] == a[1])
}
/// The park word's watch fields `{ ly, tw, rd? }`, or None (no stamp of it, no town, a landing past the reach).
pub fn warden_word_of(stamp: Option<&Stamp>, anchor: [f64; 2]) -> Option<Value> {
    let s = stamp.filter(|_| stamp_fits(stamp, Some(anchor)))?;
    let (tw, ly) = (s.tw?, s.ly?);
    let reach = WARDEN_LAND_REACH as f64;
    if (ly[0] - anchor[0]).abs() > reach || (ly[1] - anchor[1]).abs() > reach {
        return None;
    }
    let mut m = serde_json::Map::new();
    m.insert("ly".into(), Value::Array(vec![jnum(ly[0]), jnum(ly[1])]));
    m.insert("tw".into(), jnum(tw));
    if s.rd {
        m.insert("rd".into(), Value::from(1));
    }
    Some(Value::Object(m))
}
/// OFFLINE: whether the watch throws my wagon parked at `anchor` at `now`: on a road in a town, WARDEN_ROAD_MS since.
pub fn offline_due(stamp: Option<&Stamp>, anchor: [f64; 2], now: f64) -> bool {
    stamp_fits(stamp, Some(anchor))
        && stamp.is_some_and(|s| s.rd && s.ly.is_some() && now - s.at >= WARDEN_ROAD_MS as f64)
}
/// src/net/wire.js parkSpotOf: a record's wagon spot, else its horse's.
pub fn park_spot_of(r: &Value) -> Option<[f64; 2]> {
    let n = |v: &Value| v.as_f64().unwrap_or(f64::NAN);
    if let Some(w) = r.get("w").and_then(Value::as_array) {
        return Some([w.get(1).map_or(f64::NAN, n), w.get(3).map_or(f64::NAN, n)]);
    }
    let h = r.get("h").and_then(Value::as_array)?;
    Some([h.first().map_or(f64::NAN, n), h.get(2).map_or(f64::NAN, n)])
}
/// A thrown team's park record: the wagon moved by the throw, its horse with it when it stands by it.
pub fn thrown_record(r: &Value) -> Value {
    let (Some(w), Some(from), Some(to)) = (r.get("w").and_then(Value::as_array), park_spot_of(r), pt(r.get("ly")))
    else {
        return r.clone();
    };
    let (dx, dz) = (to[0] - from[0], to[1] - from[1]);
    let mut out = r.clone();
    let shift = |a: &[Value], i: usize, d: f64| {
        let mut a = a.to_vec();
        if let Some(x) = a.get_mut(i) {
            *x = jnum(x.as_f64().unwrap_or(f64::NAN) + d);
        }
        a
    };
    let mut nw = shift(w, 1, dx);
    nw = shift(&nw, 3, dz);
    out["w"] = Value::Array(nw);
    if let Some(h) = r.get("h").and_then(Value::as_array) {
        let n = |i: usize| h.get(i).and_then(Value::as_f64).unwrap_or(f64::NAN);
        if horse_thrown_with(Some(from), Some([n(0), n(2)])) {
            let nh = shift(&shift(h, 0, dx), 2, dz);
            out["h"] = Value::Array(nh);
        }
    }
    out
}
/// Where a save's anchor goes when the watch threw its team from `from` to `to`, or None when it is not the team thrown.
pub fn thrown_to(anchor: [f64; 2], from: [f64; 2], to: [f64; 2]) -> Option<[f64; 2]> {
    if (anchor[0] - from[0]).abs() > WARDEN_SAME_NATIVES || (anchor[1] - from[1]).abs() > WARDEN_SAME_NATIVES {
        return None;
    }
    Some([anchor[0] + to[0] - from[0], anchor[1] + to[1] - from[1]])
}

// ---- the host's book (src/scenes/wagon/wagonWardenHost.js) ----

/// What stands under a scene point: nothing built, built ground no watch keeps, or a kept town (its map id, its walk
/// grid's size, the point in its frame and that frame's corner in the scene).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TownAt {
    NotBuilt,
    NoWatch,
    Town { town: f64, width: f64, height: f64, local: [f64; 2], origin: [f64; 2] },
}
/// The world the book reads: the town under a scene point, its walk grid, the pose frame both ways, and the wire's
/// map pixel and cell of a point in natives.
pub trait WardenWorld {
    fn town_at(&self, x: f64, z: f64) -> TownAt;
    fn weight_at(&self, gx: i64, gy: i64) -> f64;
    fn to_scene(&self, wire: [f64; 3]) -> [f64; 3];
    fn to_wire(&self, scene: [f64; 3]) -> [f64; 3];
    fn map_pixel_of_wire(&self, x: f64, z: f64) -> [f64; 2];
    fn cell_room_of_wire(&self, x: f64, z: f64) -> String;
}
/// A throw of my team the cell said.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Yeet {
    pub at: f64,
    pub from: [f64; 2],
    pub to: [f64; 2],
}
/// My parked wagon as the book reads it: its anchor (natives), its heading's x and z, its box [x0,y0,z0,x1,y1,z1].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MyPark {
    pub anchor: [f64; 2],
    pub heading: [f64; 2],
    pub bounds: Option<[f64; 6]>,
}

/// The book: my wagon's stamp and the cell's throws of my team not yet taken.
#[derive(Clone, Debug, Default)]
pub struct WardenBook {
    pub stamp: Option<Stamp>,
    pending: Vec<Yeet>,
}
impl WardenBook {
    /// The stamp of my wagon parked at `p`, off the town under it; None while its ground or its parts are not in.
    pub fn stamp_at(world: &dyn WardenWorld, p: &MyPark, now: f64) -> Option<Stamp> {
        let a = p.anchor;
        let at = world.to_scene([a[0], 0.0, a[1]]);
        let (town, width, height, local, origin) = match world.town_at(at[0], at[2]) {
            TownAt::NotBuilt => return None,
            TownAt::NoWatch => return Some(warden_stamp(a, now, None, false, None)),
            TownAt::Town { town, width, height, local, origin } => (town, width, height, local, origin),
        };
        let b = p.bounds?;
        let fl = sqrt(p.heading[0] * p.heading[0] + p.heading[1] * p.heading[1]);
        let fl = if fl == 0.0 || fl.is_nan() { 1.0 } else { fl };
        let (fx, fz) = (p.heading[0] / fl, p.heading[1] / fl);
        let (cx, cz) = ((b[0] + b[3]) / 2.0, (b[2] + b[5]) / 2.0);
        let mid = [local[0] + cx * fz + cz * fx, local[1] - cx * fx + cz * fz];
        let share = footprint_road_share(
            &|gx, gy| world.weight_at(gx, gy),
            width,
            height,
            NAV_CELL,
            mid,
            [fx, fz],
            [(b[3] - b[0]) / 2.0, (b[5] - b[2]) / 2.0],
        );
        let lands: Vec<[f64; 2]> = landings_of([0.0, 0.0, width * NAV_CELL, height * NAV_CELL], mid, stray_of(a))
            .into_iter()
            .map(|l| {
                let w = world.to_wire([l[0] + origin[0], 0.0, l[1] + origin[1]]);
                [js::round(w[0]), js::round(w[2])]
            })
            .collect();
        let px = world.map_pixel_of_wire(a[0], a[1]);
        let cell = world.cell_room_of_wire(a[0], a[1]);
        let ly = lands
            .iter()
            .find(|l| world.map_pixel_of_wire(l[0], l[1]) == px)
            .or_else(|| lands.iter().find(|l| world.cell_room_of_wire(l[0], l[1]) == cell))
            .or(lands.first())
            .copied();
        Some(warden_stamp(a, now, Some(town), share >= WARDEN_ROAD_SHARE, ly))
    }
    /// One street frame: the throws to take now (the cell's, then offline the road clock's), my stamp kept.
    pub fn tick(
        &mut self,
        world: &dyn WardenWorld,
        mine: Option<&MyPark>,
        online: bool,
        now: f64,
    ) -> Vec<([f64; 2], [f64; 2])> {
        let mut out: Vec<_> = self.pending.drain(..).map(|y| (y.from, y.to)).collect();
        let Some(p) = mine else { return out };
        if !stamp_fits(self.stamp.as_ref(), Some(p.anchor)) {
            if let Some(s) = Self::stamp_at(world, p, now) {
                self.stamp = Some(s);
            }
        }
        if !online && offline_due(self.stamp.as_ref(), p.anchor, now) {
            if let Some(ly) = self.stamp.as_ref().and_then(|s| s.ly) {
                out.push((p.anchor, ly));
            }
        }
        out
    }
    pub fn word(&self, anchor: [f64; 2]) -> Option<Value> {
        warden_word_of(self.stamp.as_ref(), anchor)
    }
    /// The cell threw my team: kept for the next street frame; another character's (`k` not mine) or one already kept
    /// is not.
    pub fn on_park_yeet(&mut self, y: Yeet, k: Option<&str>, my_key: Option<&str>) -> bool {
        if let (Some(k), Some(m)) = (k.filter(|k| !k.is_empty()), my_key.filter(|m| !m.is_empty())) {
            if k != m {
                return false;
            }
        }
        if self.pending.iter().any(|p| p.at == y.at && p.from == y.from) {
            return false;
        }
        self.pending.push(y);
        true
    }
    pub fn get_save_data(&self) -> Option<Stamp> {
        self.stamp.clone()
    }
    pub fn restore_save_data(&mut self, rec: &Value) {
        self.stamp = valid_warden_stamp(rec);
        self.pending.clear();
    }
}
