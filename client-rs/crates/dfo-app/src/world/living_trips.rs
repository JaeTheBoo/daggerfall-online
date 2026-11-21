//! Port of src/scenes/livingWorld/livingTrips.js: the trips' world as the world host stands it. The trips themselves
//! are dfo-society's law (`lw_trips`); this is what they read: the towns (the [`LivingIndex`] over the world's
//! registry), the way between two towns (dfo-society's `WayBook`, past the Bay its `BeyondWays`), each town's
//! travellers, its temple, its dungeons near, the dry ground, and whether the land past the Bay about a town is still
//! being laid (a town past the Bay waits for it, and wakes as the regions about it land).
//!
//! A capital is one town: its streets send no traveller.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use dfo_society::lw_beyond_ways::{BeyondGround, BeyondWays, BEYOND_FAR_PX};
use dfo_society::lw_census::Roster;
use dfo_society::lw_trips::{DryFn, Town, TripWorld, INN_REACH_PX, TRIP_REACH_PX};
use dfo_society::lw_ways::{BeyondPlanner, WayBook, WayPlan, WayTown, WayWorld};
use dfo_travel::world::{district_of_area, Place, DISTRICT_PX, WORLD_PIXEL_SPAN};

use super::living_index::{capital_street, living_side, IndexWorld, LivingIndex, LivingRec, LivingSide};

/// outlaws.js HIDEOUT_OFF_PX's far end.
const HIDEOUT_OFF_FAR_PX: i64 = 2;
/// What a place's trips read lies within this many pixels of it: its towns near, the ways to them and the inns along.
pub const LIVING_WAKE_PX: i64 = TRIP_REACH_PX as i64 + BEYOND_FAR_PX + INN_REACH_PX as i64;
/// What an area's bands read lies within this many pixels of its district.
pub const LIVING_AREA_WAKE_PX: i64 = BEYOND_FAR_PX + HIDEOUT_OFF_FAR_PX + 1;
/// The trips' memo is cleared past this many entries.
pub const MEMO_KEPT: usize = 40000;

/// MAPS location type ReligionTemple.
const RELIGION_TEMPLE: f64 = 5.0;

/// The host's doors past the index and the Bay's ways: a town's travellers (census.js travellerRoster over the
/// host's census world), the dry ground, a market town's band. Of its `IndexWorld` the trips read the registry, the
/// roads past the Bay's build (`epoch`) and their places (`places_in`); whether land is laid is the ground's.
pub trait TripsHost: IndexWorld + WayWorld {
    fn roster(&self, town: &LivingRec) -> Roster;
    /// trips.js nativeDry over world/dryGround.js; `None` when the host reads no ground.
    fn dry_at(&self) -> Option<DryFn> {
        None
    }
    fn market_band_of(&self, _town: &Town, _day: f64) -> Option<String> {
        None
    }
}

/// The ways past the Bay asked on its ground (`beyond` of the way book).
struct Beyond<'a> {
    ways: &'a mut BeyondWays,
    ground: &'a mut dyn BeyondGround,
    epoch: f64,
}

impl BeyondPlanner for Beyond<'_> {
    fn epoch(&mut self) -> f64 {
        self.epoch
    }
    fn plan(&mut self, a: [i64; 2], b: [i64; 2], cross: bool) -> Option<Option<WayPlan>> {
        self.ways.plan(self.ground, a, b, cross)
    }
    fn frame(&mut self) {
        self.ways.frame(None);
    }
    fn clear(&mut self) {
        self.ways.clear();
    }
}

/// The index's world as the trips stand it: the host's registry, and the land past the Bay's word from its ground
/// (`beyond` only where the ground stands, its regions landed counted here).
struct Door<'a, H: TripsHost, G: BeyondGround> {
    h: &'a mut H,
    g: Option<&'a G>,
    landed: f64,
}

impl<H: TripsHost, G: BeyondGround> IndexWorld for Door<'_, H, G> {
    fn generation(&self) -> f64 {
        self.h.generation()
    }
    fn all(&mut self) -> Vec<Place> {
        self.h.all()
    }
    fn at(&mut self, px: i64, py: i64) -> Option<Place> {
        self.h.at(px, py)
    }
    fn near(&mut self, px: i64, py: i64, r: i64) -> Vec<Place> {
        self.h.near(px, py, r)
    }
    fn by_map_id(&mut self, id: f64) -> Option<Place> {
        self.h.by_map_id(id)
    }
    fn in_area(&mut self, area: i64) -> Vec<Place> {
        self.h.in_area(area)
    }
    fn populated(&self, kind: i32) -> bool {
        self.h.populated(kind)
    }
    fn people_at(&self, px: i64, py: i64) -> Option<f64> {
        self.h.people_at(px, py)
    }
    fn has_beyond(&self) -> bool {
        self.g.is_some()
    }
    fn epoch(&self) -> f64 {
        self.h.epoch()
    }
    fn places_in(&mut self, x0: i64, y0: i64, x1: i64, y1: i64) -> Vec<(i64, i64)> {
        self.h.places_in(x0, y0, x1, y1)
    }
    fn landed_in(&self, x0: i64, y0: i64, x1: i64, y1: i64) -> bool {
        self.g.is_some_and(|g| g.landed_in(x0, y0, x1, y1))
    }
    fn landed(&self) -> f64 {
        self.landed
    }
}

fn way_town(t: &Town) -> WayTown {
    WayTown { map_id: t.map_id, px: t.px.unwrap_or(0.0) as i64, py: t.py.unwrap_or(0.0) as i64 }
}

/// Each record's roster, by the record (kept alive beside it so its address is not reused).
type Rosters = HashMap<*const LivingRec, (Rc<LivingRec>, Rc<Roster>)>;

/// `createLivingTrips`: `ground` is the land past the Bay's (None where it does not stand on this client).
pub struct LivingTrips<H: TripsHost, G: BeyondGround> {
    pub host: RefCell<H>,
    pub index: RefCell<LivingIndex>,
    pub ways: RefCell<WayBook>,
    pub beyond: RefCell<BeyondWays>,
    ground: Option<RefCell<G>>,
    rosters: RefCell<Rosters>,
    landed: Cell<f64>,
    seen: Cell<(u64, f64)>,
}

impl<H: TripsHost, G: BeyondGround> LivingTrips<H, G> {
    pub fn new(host: H, ground: Option<G>) -> Self {
        LivingTrips {
            host: RefCell::new(host),
            index: RefCell::new(LivingIndex::new()),
            ways: RefCell::new(WayBook::new()),
            beyond: RefCell::new(BeyondWays::default()),
            ground: ground.map(RefCell::new),
            rosters: RefCell::new(HashMap::new()),
            landed: Cell::new(0.0),
            seen: Cell::new((0, 0.0)),
        }
    }

    /// The index asked through the host and the ground.
    fn with_index<R>(&self, f: impl FnOnce(&mut LivingIndex, &mut dyn IndexWorld) -> R) -> R {
        let mut h = self.host.borrow_mut();
        let g = self.ground.as_ref().map(|g| g.borrow());
        let mut door = Door { h: &mut *h, g: g.as_deref(), landed: self.landed.get() };
        f(&mut self.index.borrow_mut(), &mut door)
    }

    fn landed_in(&self, x0: i64, y0: i64, x1: i64, y1: i64) -> bool {
        self.ground.as_ref().is_some_and(|g| g.borrow().landed_in(x0, y0, x1, y1))
    }

    /// `landedAbout`: the land past the Bay within LIVING_WAKE_PX of a pixel laid whole.
    pub fn landed_about(&self, px: i64, py: i64) -> bool {
        let r = LIVING_WAKE_PX;
        self.landed_in(px - r, py - r, px + r + 1, py + r + 1)
    }

    /// `onRegion`: a region of the land past the Bay landed; the index's squares are asked again and the planner's
    /// tiles there read again.
    pub fn region_landed(&self, x0: i64, y0: i64, x1: i64, y1: i64) {
        self.landed.set(self.landed.get() + 1.0);
        self.beyond.borrow_mut().drop_region(x0, y0, x1, y1);
    }

    /// The towns of an area (the bands' legs).
    pub fn towns_in(&self, area: f64) -> Vec<Rc<Town>> {
        self.with_index(|i, w| i.towns_in(w, area as i64)).into_iter().map(|r| r.town.clone()).collect()
    }

    /// `waitingArea`: a province's district while the land past the Bay under its bands is laid.
    pub fn waiting_area(&self, area: f64) -> bool {
        if self.ground.is_none() {
            return false;
        }
        let Some((dx, dy)) = district_of_area(area) else { return false };
        let r = LIVING_AREA_WAKE_PX;
        let (x0, y0) = (dx * DISTRICT_PX - WORLD_PIXEL_SPAN - r, dy * DISTRICT_PX - WORLD_PIXEL_SPAN - r);
        !self.landed_in(x0, y0, x0 + DISTRICT_PX + 2 * r, y0 + DISTRICT_PX + 2 * r)
    }

    /// The index's stamp (its towns near move with the registry and the roads past the Bay).
    pub fn generation(&self) -> f64 {
        self.with_index(|i, w| i.generation(w))
    }

    /// `memoFresh`: whether the trips' memo must be cleared (past its bound, the network moved, or the places did);
    /// the caller clears its `RoadBook` and `TripBook` on true.
    pub fn memo_fresh(&self, memo_size: usize) -> bool {
        let now = (self.ways.borrow().generation(), self.generation());
        if memo_size > MEMO_KEPT || now != self.seen.get() {
            self.seen.set(now);
            return true;
        }
        false
    }

    /// The new frame: the way book's asking renewed (and the planner past the Bay's).
    pub fn frame(&self, n: f64, ms: f64) {
        let epoch = self.host.borrow().epoch();
        let (mut ways, mut beyond) = (self.ways.borrow_mut(), self.beyond.borrow_mut());
        match &self.ground {
            Some(g) => {
                let mut g = g.borrow_mut();
                let mut b = Beyond { ways: &mut beyond, ground: &mut *g, epoch };
                ways.frame(n, ms, Some(&mut b));
            }
            None => ways.frame(n, ms, None),
        }
    }
}

impl<H: TripsHost, G: BeyondGround> TripWorld for LivingTrips<H, G> {
    fn towns_near(&self, px: f64, py: f64, r: f64) -> Vec<Rc<Town>> {
        let got = self.with_index(|i, w| i.towns_near(w, px as i64, py as i64, r as i64));
        got.into_iter().map(|t| t.town.clone()).collect()
    }

    fn route_of(&self, a: &Town, b: &Town) -> Option<Option<WayPlan>> {
        let mut h = self.host.borrow_mut();
        let epoch = h.epoch();
        let (mut ways, mut beyond) = (self.ways.borrow_mut(), self.beyond.borrow_mut());
        let (wa, wb) = (way_town(a), way_town(b));
        match &self.ground {
            Some(g) => {
                let mut g = g.borrow_mut();
                let mut planner = Beyond { ways: &mut beyond, ground: &mut *g, epoch };
                ways.way_of(&mut *h, Some(&mut planner), &wa, &wb)
            }
            None => ways.way_of(&mut *h, None, &wa, &wb),
        }
    }

    fn roster_of(&self, town: &Town) -> Rc<Roster> {
        // by the town's record: a new generation is a new record, so a roster made off an older one is made again
        let rec = self.with_index(|i, w| i.town_of_id(w, town.map_id));
        let Some(rec) = rec else { return Rc::new(Roster { list: Vec::new(), wide_from: 0.0 }) };
        let ptr = Rc::as_ptr(&rec);
        if let Some((_, r)) = self.rosters.borrow().get(&ptr) {
            return r.clone();
        }
        let roster = if capital_street(rec.town.map_id as u32) {
            Roster { list: Vec::new(), wide_from: 0.0 }
        } else {
            self.host.borrow().roster(&rec)
        };
        let r = Rc::new(roster);
        self.rosters.borrow_mut().insert(ptr, (rec, r.clone()));
        r
    }

    fn temple_town(&self, town: &Town) -> Option<bool> {
        Some(town.kind == Some(RELIGION_TEMPLE) || town.blocks >= 9.0)
    }

    fn has_dungeons(&self) -> bool {
        true
    }

    fn dungeons_near(&self, px: f64, py: f64, r: f64) -> Vec<Rc<Town>> {
        let got = self.with_index(|i, w| i.dungeons_near(w, px as i64, py as i64, r as i64));
        got.into_iter().map(|t| t.town.clone()).collect()
    }

    fn dry_at(&self) -> Option<DryFn> {
        self.host.borrow().dry_at()
    }

    fn market_band_of(&self, town: &Town, day: f64) -> Option<String> {
        self.host.borrow().market_band_of(town, day)
    }

    fn waiting(&self, town: &Town) -> bool {
        let (x, y) = (town.px.unwrap_or(0.0), town.py.unwrap_or(0.0));
        self.ground.is_some() && living_side(x, y) != LivingSide::None && !self.landed_about(x as i64, y as i64)
    }

    fn long_passages(&self) -> bool {
        self.ground.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wake_reaches_match_the_js() {
        // livingTrips.js: TRIP_REACH_PX + BEYOND_FAR_PX + INN_REACH_PX, and BEYOND_FAR_PX + HIDEOUT_OFF_PX[1] + 1
        assert_eq!(LIVING_WAKE_PX, 80);
        assert_eq!(LIVING_AREA_WAKE_PX, 64);
    }
}
