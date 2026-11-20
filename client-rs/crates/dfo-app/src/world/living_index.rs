//! Port of src/scenes/livingWorld/livingIndex.js: the living world's towns and dungeons, wherever the world's places
//! stand. The index reads the world's registry (dfo-travel `WorldPlaces`, through [`IndexWorld`]) and files each place
//! by the world's own key; every book it keeps is made again when the registry's generation moves.
//!
//! - A town is a place of a populated type: one record a place, made the first time anything asks for it.
//! - A dungeon is a place of a diver's kind (a labyrinth, a keep, a ruin, a graveyard).
//! - Near is a square of pixels about one, sorted by map id, kept by (pixel, reach).
//! - Two sides of the Bay's edge: near, an area's towns and a town's ends are the asker's own side's, and across the
//!   edge the other side's once the land past the Bay under the square is laid (`landed_in`).
//! - Past the Bay a square is its listed places and the roads' places in it (`places_in`), each found on the registry.
//! - A capital is one town to the living world, its centre: its other slices (its streets) are in no square.
//!
//! The index decides nothing: who travels and where is dfo-society's `lw_trips` law over what it answers.

use std::collections::HashMap;
use std::rc::Rc;

use dfo_society::lw_living_town::is_capital_place_id;
use dfo_society::lw_trips::{living_near_key, Town, LIVING_NEAR_KEPT};
use dfo_travel::route::in_ether;
use dfo_travel::world::{
    district_of_area, in_bay, in_world_grid, theatre_of_area, Place, BAY_H, BAY_THEATRE, BAY_W, DISTRICT_PX,
    WORLD_PIXEL_SPAN,
};

/// LIVING_SIDES: the side of the Bay's edge a trip keeps to (none: the Eltheric Ocean's box, off the world's grid).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LivingSide {
    None,
    Bay,
    Beyond,
}

/// `livingSide`: the side of the Bay's edge a pixel is on.
pub fn living_side(px: f64, py: f64) -> LivingSide {
    if in_bay(px, py) {
        LivingSide::Bay
    } else if in_world_grid(px, py) && !in_ether(px as i64, py as i64) {
        LivingSide::Beyond
    } else {
        LivingSide::None
    }
}

/// `capitalStreet`: a capital's slice but its centre (the centre's ordinal bits, 4..19, are nought).
pub fn capital_street(map_id: u32) -> bool {
    is_capital_place_id(f64::from(map_id)) && map_id & 0x7fff0 != 0
}

/// A square past the Bay's listed places are kept in bins this many pixels a side.
pub const BEYOND_BIN_PX: i64 = 64;

/// LIVING_DIVE_TYPES: MAPS location types DungeonLabyrinth, DungeonKeep, DungeonRuin, Graveyard.
pub const LIVING_DIVE_TYPES: [i32; 4] = [4, 7, 10, 12];

/// A town's or a dungeon's record: the roads' `Town`, and the climate's people under a town.
#[derive(Clone, Debug, PartialEq)]
pub struct LivingRec {
    pub town: Rc<Town>,
    pub people: Option<f64>,
    pub dungeon: bool,
}

/// The world's doors (the JS `o`): the registry, the populated types, the climate's people, and (where the land past
/// the Bay stands) the roads past the Bay's word. A door left at its default is the JS's absent `beyond`.
pub trait IndexWorld {
    /// The registry's generation (`places.generation()`).
    fn generation(&self) -> f64;
    fn all(&mut self) -> Vec<Place>;
    fn at(&mut self, px: i64, py: i64) -> Option<Place>;
    fn near(&mut self, px: i64, py: i64, r: i64) -> Vec<Place>;
    fn by_map_id(&mut self, id: f64) -> Option<Place>;
    fn in_area(&mut self, area: i64) -> Vec<Place>;
    fn populated(&self, kind: i32) -> bool;
    fn people_at(&self, px: i64, py: i64) -> Option<f64>;
    /// Whether the land past the Bay stands on this client (`beyond` given).
    fn has_beyond(&self) -> bool {
        false
    }
    /// The roads past the Bay's build: 0 before they are first laid.
    fn epoch(&self) -> f64 {
        0.0
    }
    /// The places the roads past the Bay rolled on x0 <= x < x1, y0 <= y < y1.
    fn places_in(&mut self, _x0: i64, _y0: i64, _x1: i64, _y1: i64) -> Vec<(i64, i64)> {
        Vec::new()
    }
    /// Whether the land past the Bay on a box is laid whole (absent: always).
    fn landed_in(&self, _x0: i64, _y0: i64, _x1: i64, _y1: i64) -> bool {
        true
    }
    /// A count that moves as each region lands.
    fn landed(&self) -> f64 {
        0.0
    }
}

fn town_of_place(p: &Place, blocks: f64, kind_dungeon: bool) -> Town {
    Town {
        map_id: f64::from(p.map_id),
        name: Some(p.name.clone()),
        px: Some(p.px as f64),
        py: Some(p.py as f64),
        kind: Some(f64::from(p.kind)),
        region: Some(p.region as f64),
        area: Some(p.area as f64),
        blocks,
        port: p.port && !kind_dungeon,
        w: (!kind_dungeon).then_some(p.w),
        h: (!kind_dungeon).then_some(p.h),
        dungeon_type: if kind_dungeon { p.dungeon_type.as_f64() } else { None },
        wild: false,
    }
}

type Bins = HashMap<i64, Vec<Place>>;

/// The index (`createLivingIndex`'s answer).
#[derive(Default)]
pub struct LivingIndex {
    gen: Option<f64>,
    epoch: f64,
    told: f64,
    stamp: f64,
    bins: Option<Bins>,
    bay_bins: Option<Bins>,
    town_by_id: HashMap<u32, Rc<LivingRec>>,
    dungeon_by_id: HashMap<u32, Rc<LivingRec>>,
    towns: Option<Vec<(i64, Rc<LivingRec>)>>,
    dungeons: Option<Vec<(i64, Rc<LivingRec>)>>,
    by_area: HashMap<i64, Vec<Rc<LivingRec>>>,
    by_port: Option<HashMap<u64, Rc<LivingRec>>>,
    towns_near_kept: HashMap<u64, Vec<Rc<LivingRec>>>,
    dungeons_near_kept: HashMap<u64, Vec<Rc<LivingRec>>>,
}

fn place_side(p: &Place) -> LivingSide {
    living_side(p.px as f64, p.py as f64)
}

fn bins_of(all: &[Place], side: LivingSide) -> Bins {
    let mut out: Bins = HashMap::new();
    for p in all {
        if place_side(p) != side || capital_street(p.map_id) {
            continue;
        }
        let k = p.py.div_euclid(BEYOND_BIN_PX) * 65536 + p.px.div_euclid(BEYOND_BIN_PX);
        out.entry(k).or_default().push(p.clone());
    }
    out
}

/// The binned places on x0 <= x < x1, y0 <= y < y1 into `got` (insertion order kept, as a JS Map keeps it).
fn from_bins(b: &Bins, got: &mut Vec<Place>, x0: i64, y0: i64, x1: i64, y1: i64) {
    for by in y0.div_euclid(BEYOND_BIN_PX)..=(y1 - 1).div_euclid(BEYOND_BIN_PX) {
        for bx in x0.div_euclid(BEYOND_BIN_PX)..=(x1 - 1).div_euclid(BEYOND_BIN_PX) {
            for p in b.get(&(by * 65536 + bx)).into_iter().flatten() {
                if p.px >= x0 && p.px < x1 && p.py >= y0 && p.py < y1 {
                    set_by_key(got, p.clone());
                }
            }
        }
    }
}

/// `got.set(p.key, p)`: a key seen again keeps its first place in the order, its value the last.
fn set_by_key(got: &mut Vec<Place>, p: Place) {
    match got.iter_mut().find(|q| q.key == p.key) {
        Some(q) => *q = p,
        None => got.push(p),
    }
}

impl LivingIndex {
    pub fn new() -> LivingIndex {
        LivingIndex::default()
    }

    fn fresh(&mut self, w: &dyn IndexWorld) {
        let (g, e, l) = (w.generation(), w.epoch(), w.landed());
        if self.gen == Some(g) && e == self.epoch && l == self.told {
            return;
        }
        if self.gen == Some(g) && e == self.epoch {
            // a region landed: the squares asked again, nothing known moved
            self.told = l;
            self.by_area.clear();
            self.towns_near_kept.clear();
            self.dungeons_near_kept.clear();
            return;
        }
        if self.gen != Some(g) {
            self.towns = None;
            self.dungeons = None;
            self.by_port = None;
            self.town_by_id.clear();
            self.dungeon_by_id.clear();
        }
        self.gen = Some(g);
        self.epoch = e;
        self.told = l;
        self.stamp += 1.0;
        self.bins = None;
        self.bay_bins = None;
        self.by_area.clear();
        self.towns_near_kept.clear();
        self.dungeons_near_kept.clear();
    }

    fn known(&self, w: &dyn IndexWorld, x0: i64, y0: i64, x1: i64, y1: i64) -> bool {
        w.has_beyond() && self.epoch != 0.0 && w.landed_in(x0, y0, x1, y1)
    }

    fn beyond_in(&mut self, w: &mut dyn IndexWorld, x0: i64, y0: i64, x1: i64, y1: i64) -> Vec<Place> {
        if !w.has_beyond() || !self.known(w, x0, y0, x1, y1) {
            return Vec::new();
        }
        if self.bins.is_none() {
            self.bins = Some(bins_of(&w.all(), LivingSide::Beyond));
        }
        let mut got = Vec::new();
        from_bins(self.bins.as_ref().expect("made above"), &mut got, x0, y0, x1, y1);
        for (x, y) in w.places_in(x0, y0, x1, y1) {
            if let Some(p) = w.at(x, y) {
                if place_side(&p) == LivingSide::Beyond && !capital_street(p.map_id) {
                    set_by_key(&mut got, p);
                }
            }
        }
        got
    }

    fn across_in(
        &mut self,
        w: &mut dyn IndexWorld,
        side: LivingSide,
        x0: i64,
        y0: i64,
        x1: i64,
        y1: i64,
    ) -> Vec<Place> {
        let (bw, bh) = (BAY_W as i64, BAY_H as i64);
        let bay = x0 < bw && x1 > 0 && y0 < bh && y1 > 0;
        let past = !(x0 >= 0 && y0 >= 0 && x1 <= bw && y1 <= bh);
        if !bay || !past || !w.has_beyond() {
            return Vec::new();
        }
        if side == LivingSide::Bay {
            return self.beyond_in(w, x0, y0, x1, y1);
        }
        if side != LivingSide::Beyond || !self.known(w, x0, y0, x1, y1) {
            return Vec::new();
        }
        if self.bay_bins.is_none() {
            self.bay_bins = Some(bins_of(&w.all(), LivingSide::Bay));
        }
        let mut got = Vec::new();
        from_bins(self.bay_bins.as_ref().expect("made above"), &mut got, x0, y0, x1, y1);
        got
    }

    fn town_of(&mut self, w: &dyn IndexWorld, p: Option<&Place>) -> Option<Rc<LivingRec>> {
        let p = p?;
        if !w.populated(p.kind) {
            return None;
        }
        let rec = self.town_by_id.entry(p.map_id).or_insert_with(|| {
            Rc::new(LivingRec {
                town: Rc::new(town_of_place(p, p.blocks, false)),
                people: w.people_at(p.px, p.py),
                dungeon: false,
            })
        });
        Some(rec.clone())
    }

    fn dungeon_of(&mut self, p: Option<&Place>) -> Option<Rc<LivingRec>> {
        let p = p?;
        if !LIVING_DIVE_TYPES.contains(&p.kind) {
            return None;
        }
        let rec = self.dungeon_by_id.entry(p.map_id).or_insert_with(|| {
            Rc::new(LivingRec { town: Rc::new(town_of_place(p, 1.0, true)), people: None, dungeon: true })
        });
        Some(rec.clone())
    }

    fn rec_of(&mut self, w: &dyn IndexWorld, dungeon: bool, p: &Place) -> Option<Rc<LivingRec>> {
        if dungeon {
            self.dungeon_of(Some(p))
        } else {
            self.town_of(w, Some(p))
        }
    }

    /// The stamp a reader keeping trips keeps them by: it moves with the registry and the roads past the Bay.
    pub fn generation(&mut self, w: &dyn IndexWorld) -> f64 {
        self.fresh(w);
        self.stamp
    }

    /// Every listed town, by its world pixel key, the registry's order.
    pub fn towns(&mut self, w: &mut dyn IndexWorld) -> Vec<(i64, Rc<LivingRec>)> {
        self.fresh(w);
        if self.towns.is_none() {
            let mut out = Vec::new();
            for p in w.all() {
                if let Some(t) = self.town_of(w, Some(&p)) {
                    out.push((p.key, t));
                }
            }
            self.towns = Some(out);
        }
        self.towns.clone().unwrap_or_default()
    }

    /// Every listed dungeon, by its world pixel key.
    pub fn dungeons(&mut self, w: &mut dyn IndexWorld) -> Vec<(i64, Rc<LivingRec>)> {
        self.fresh(w);
        if self.dungeons.is_none() {
            let mut out = Vec::new();
            for p in w.all() {
                if let Some(d) = self.dungeon_of(Some(&p)) {
                    out.push((p.key, d));
                }
            }
            self.dungeons = Some(out);
        }
        self.dungeons.clone().unwrap_or_default()
    }

    /// The town on a pixel.
    pub fn town_at(&mut self, w: &mut dyn IndexWorld, px: i64, py: i64) -> Option<Rc<LivingRec>> {
        self.fresh(w);
        let p = w.at(px, py);
        self.town_of(w, p.as_ref())
    }

    /// A town by its map id.
    pub fn town_of_id(&mut self, w: &mut dyn IndexWorld, id: f64) -> Option<Rc<LivingRec>> {
        self.fresh(w);
        if let Some(t) = Some(id)
            .filter(|v| v.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(v))
            .and_then(|v| self.town_by_id.get(&(v as u32)))
        {
            return Some(t.clone());
        }
        let p = w.by_map_id(id);
        self.town_of(w, p.as_ref())
    }

    /// A dungeon by its map id.
    pub fn dungeon_of_id(&mut self, w: &mut dyn IndexWorld, id: f64) -> Option<Rc<LivingRec>> {
        self.fresh(w);
        if let Some(d) = self.dungeon_by_id.get(&dfo_travel::js::to_uint32(id)) {
            return Some(d.clone());
        }
        let p = w.by_map_id(id);
        self.dungeon_of(p.as_ref())
    }

    /// An area's towns (a region's on the Bay, a province's district past it), the registry's order.
    pub fn towns_in(&mut self, w: &mut dyn IndexWorld, area: i64) -> Vec<Rc<LivingRec>> {
        self.fresh(w);
        if let Some(got) = self.by_area.get(&area) {
            return got.clone();
        }
        let mut got = Vec::new();
        if theatre_of_area(area as f64) == BAY_THEATRE {
            for p in w.in_area(area) {
                if let Some(t) = self.town_of(w, Some(&p)) {
                    got.push(t);
                }
            }
        } else if let Some((dx, dy)) = district_of_area(area as f64) {
            let (x0, y0) = (dx * DISTRICT_PX - WORLD_PIXEL_SPAN, dy * DISTRICT_PX - WORLD_PIXEL_SPAN);
            for p in self.beyond_in(w, x0, y0, x0 + DISTRICT_PX, y0 + DISTRICT_PX) {
                if p.area == area {
                    if let Some(t) = self.town_of(w, Some(&p)) {
                        got.push(t);
                    }
                }
            }
            got.sort_by(|a, b| a.town.map_id.total_cmp(&b.town.map_id));
        }
        self.by_area.insert(area, got.clone());
        got
    }

    fn near_of(&mut self, w: &mut dyn IndexWorld, dungeon: bool, px: i64, py: i64, r: i64) -> Vec<Rc<LivingRec>> {
        self.fresh(w);
        let side = living_side(px as f64, py as f64);
        let key = living_near_key(px as f64, py as f64, r as f64).to_bits();
        let kept = if dungeon { &self.dungeons_near_kept } else { &self.towns_near_kept };
        if let Some(got) = kept.get(&key) {
            return got.clone();
        }
        let mut got = Vec::new();
        let (x0, y0, x1, y1) = (px - r, py - r, px + r + 1, py + r + 1);
        match side {
            LivingSide::Bay => {
                for p in w.near(px, py, r) {
                    if place_side(&p) == LivingSide::Bay {
                        got.extend(self.rec_of(w, dungeon, &p));
                    }
                }
            }
            LivingSide::Beyond => {
                for p in self.beyond_in(w, x0, y0, x1, y1) {
                    got.extend(self.rec_of(w, dungeon, &p));
                }
            }
            LivingSide::None => {}
        }
        for p in self.across_in(w, side, x0, y0, x1, y1) {
            got.extend(self.rec_of(w, dungeon, &p));
        }
        got.sort_by(|a, b| a.town.map_id.total_cmp(&b.town.map_id));
        let kept = if dungeon { &mut self.dungeons_near_kept } else { &mut self.towns_near_kept };
        if kept.len() as f64 > LIVING_NEAR_KEPT {
            kept.clear();
        }
        kept.insert(key, got.clone());
        got
    }

    /// The towns within `r` pixels, sorted by map id.
    pub fn towns_near(&mut self, w: &mut dyn IndexWorld, px: i64, py: i64, r: i64) -> Vec<Rc<LivingRec>> {
        self.near_of(w, false, px, py, r)
    }

    /// The dungeons within `r` pixels, sorted by map id.
    pub fn dungeons_near(&mut self, w: &mut dyn IndexWorld, px: i64, py: i64, r: i64) -> Vec<Rc<LivingRec>> {
        self.near_of(w, true, px, py, r)
    }

    /// The town a port id names (the Bay's masked id, the world's key past it).
    pub fn town_of_port(&mut self, w: &mut dyn IndexWorld, port_id: f64) -> Option<Rc<LivingRec>> {
        let all = self.towns(w);
        if self.by_port.is_none() {
            let mut m = HashMap::new();
            for (_, t) in all {
                if t.town.port {
                    m.insert(port_id_of_town(&t.town).to_bits(), t.clone());
                }
            }
            self.by_port = Some(m);
        }
        self.by_port.as_ref().and_then(|m| m.get(&port_id.to_bits()).cloned())
    }
}

/// worldPorts.js `portIdOf` for a record (living_lanes.rs's, over its `LanePlace`).
fn port_id_of_town(t: &Town) -> f64 {
    struct P<'a>(&'a Town);
    impl super::living_lanes::LanePlace for P<'_> {
        fn map_id(&self) -> f64 {
            self.0.map_id
        }
        fn px(&self) -> i32 {
            self.0.px.unwrap_or(0.0) as i32
        }
        fn py(&self) -> i32 {
            self.0.py.unwrap_or(0.0) as i32
        }
    }
    super::living_lanes::port_id_of(&P(t))
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_travel::world::WorldPlaces;
    use serde_json::{json, Value};

    struct W {
        places: WorldPlaces,
        gen: f64,
        beyond: bool,
        landed: f64,
        rolled: Vec<(i64, i64)>,
    }

    impl IndexWorld for W {
        fn generation(&self) -> f64 {
            self.gen
        }
        fn all(&mut self) -> Vec<Place> {
            self.places.all()
        }
        fn at(&mut self, px: i64, py: i64) -> Option<Place> {
            self.places.at(px, py)
        }
        fn near(&mut self, px: i64, py: i64, r: i64) -> Vec<Place> {
            self.places.near(px, py, r)
        }
        fn by_map_id(&mut self, id: f64) -> Option<Place> {
            self.places.by_map_id(id)
        }
        fn in_area(&mut self, area: i64) -> Vec<Place> {
            self.places.in_area(area)
        }
        fn populated(&self, kind: i32) -> bool {
            kind <= 2 || kind == 5 || kind == 6
        }
        fn people_at(&self, px: i64, _py: i64) -> Option<f64> {
            Some((px % 3) as f64)
        }
        fn has_beyond(&self) -> bool {
            self.beyond
        }
        fn epoch(&self) -> f64 {
            if self.beyond {
                7.0
            } else {
                0.0
            }
        }
        fn places_in(&mut self, x0: i64, y0: i64, x1: i64, y1: i64) -> Vec<(i64, i64)> {
            self.rolled.iter().copied().filter(|&(x, y)| x >= x0 && x < x1 && y >= y0 && y < y1).collect()
        }
        fn landed_in(&self, _x0: i64, _y0: i64, x1: i64, _y1: i64) -> bool {
            x1 <= 1200
        }
        fn landed(&self) -> f64 {
            self.landed
        }
    }

    fn rec(t: Option<Rc<LivingRec>>) -> Value {
        t.map_or(Value::Null, |r| {
            let t = &r.town;
            json!([t.map_id, t.name, t.px, t.py, t.kind, t.region, t.area, r.people, t.blocks, t.w, t.h, t.port])
        })
    }
    fn drec(d: Option<Rc<LivingRec>>) -> Value {
        d.map_or(Value::Null, |r| {
            let t = &r.town;
            json!([t.map_id, t.px, t.py, t.kind, t.dungeon_type])
        })
    }
    fn ids(v: Vec<Rc<LivingRec>>) -> Value {
        json!(v.iter().map(|t| t.town.map_id).collect::<Vec<_>>())
    }
    /// The JS's numbers compared as numbers (an integer and a float of one value agree).
    fn same(a: &Value, b: &Value) -> bool {
        match (a, b) {
            (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
            (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)),
            _ => a == b,
        }
    }

    #[test]
    fn matches_the_js() {
        let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/portd-hosts/livingindex.json");
        let Ok(text) = std::fs::read_to_string(p) else { return };
        let fx: Value = serde_json::from_str(&text).unwrap();
        let rolled = fx["rolled"].as_array().unwrap().iter().map(|r| (r[0].as_i64().unwrap(), r[1].as_i64().unwrap()));
        for (name, beyond) in [("bayOnly", false), ("beyond", true)] {
            let want = &fx[name];
            let mut places = WorldPlaces::new(|_, _| -1);
            places.register("bay", fx["bay"].as_array().unwrap());
            places.register("far", fx["far"].as_array().unwrap());
            let mut w = W { places, gen: 2.0, beyond, landed: 0.0, rolled: rolled.clone().collect() };
            let mut ix = LivingIndex::new();
            let mut o = serde_json::Map::new();
            o.insert("gen0".into(), json!(ix.generation(&w)));
            let towns: Vec<Value> = ix.towns(&mut w).into_iter().map(|(k, t)| json!([k, rec(Some(t))])).collect();
            o.insert("towns".into(), json!(towns));
            let ds: Vec<Value> = ix.dungeons(&mut w).into_iter().map(|(k, d)| json!([k, drec(Some(d))])).collect();
            o.insert("dungeons".into(), json!(ds));
            let near: Vec<Value> =
                [(100, 100, 2), (999, 100, 3), (1002, 100, 3), (1009, 100, 2), (1299, 100, 2), (-5, -5, 1)]
                    .iter()
                    .map(|&(x, y, r)| json!([x, y, r, ids(ix.towns_near(&mut w, x, y, r))]))
                    .collect();
            o.insert("near".into(), json!(near));
            let dnear: Vec<Value> = [(100, 100, 2), (999, 100, 3), (1002, 100, 2)]
                .iter()
                .map(|&(x, y, r)| json!([x, y, r, ids(ix.dungeons_near(&mut w, x, y, r))]))
                .collect();
            o.insert("dnear".into(), json!(dnear));
            let areas: Vec<i64> = want["townsIn"].as_array().unwrap().iter().map(|a| a[0].as_i64().unwrap()).collect();
            let t_in: Vec<Value> = areas.iter().map(|&a| json!([a, ids(ix.towns_in(&mut w, a))])).collect();
            o.insert("townsIn".into(), json!(t_in));
            let at: Vec<Value> = [(100, 100), (100, 102), (1001, 100), (1011, 100), (5, 5)]
                .iter()
                .map(|&(x, y)| json!([x, y, rec(ix.town_at(&mut w, x, y))]))
                .collect();
            o.insert("at".into(), json!(at));
            let of_id: Vec<Value> = [11.0, 3001.0, 13.0, 99.0]
                .iter()
                .map(|&id| json!([id, rec(ix.town_of_id(&mut w, id)), drec(ix.dungeon_of_id(&mut w, id))]))
                .collect();
            o.insert("ofId".into(), json!(of_id));
            let port: Vec<Value> = want["port"]
                .as_array()
                .unwrap()
                .iter()
                .map(|c| {
                    let pid = c[1].as_f64().unwrap();
                    json!([c[0], pid, ix.town_of_port(&mut w, pid).map(|t| t.town.map_id)])
                })
                .collect();
            o.insert("port".into(), json!(port));
            w.landed += 1.0;
            o.insert("gen1".into(), json!(ix.generation(&w)));
            w.places.register(
                "extra",
                &[json!({ "mapId": 18, "name": "Late", "px": 101, "py": 99, "type": 1, "region": 17 })],
            );
            w.gen += 1.0;
            o.insert("gen2".into(), json!(ix.generation(&w)));
            o.insert("nearAfter".into(), ids(ix.towns_near(&mut w, 100, 100, 2)));
            for (k, v) in &o {
                assert!(same(v, &want[k]), "{name} {k}: {v} != {}", want[k]);
            }
        }
    }
}
