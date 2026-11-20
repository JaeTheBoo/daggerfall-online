//! The roads (`src/systems/livingWorld/trips.js`): where a town's travellers go, when, by which way, and where they
//! are at any minute. Pure over the host's world ([`TripWorld`]), a seed and the clock, so every reader sees the
//! same caravan at the same bend. A traveller lives in cycles of days: go or stay, pick a town of their job's kind,
//! walk by day, camp by night, stay, walk home; trains, companies, markets, the wild, dungeons and the sea follow
//! src/systems/livingWorld/trips.js. Answers that wait on a way still being planned are `None` where the JS answers `undefined`.

use crate::lw_census::{is_wide_place, Resident, Roster, CITY_COURT_BLOCKS};
use crate::lw_companies::{
    companies_of, company_of_place, holy_day_of, holy_depart_min, holy_draw, named_in, Company, COMPANY_DIVE_CHANCE,
};
use crate::lw_day_plan::{DAY_MIN, DAY_START_MIN};
use crate::lw_seed::{lw_rng, lw_seed, pick_weighted, roll_int, SeededRng};
use crate::lw_trouble::Encounter;
use crate::lw_ways::WayPlan;
use crate::town_js::{atan2, cos, hypot, order, pow, sin, text_order, u32_of};
use dfo_sheet::js::{max, min, number_to_string, to_int32};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::rc::Rc;

/// A map pixel in native units (MapsFile's `WORLD_MAP_TERRAIN_DIM`).
pub const NATIVE_PIXEL: f64 = 32768.0;
/// Native units a metre (src/systems/travel/travelDungeons.js).
pub const NATIVE_PER_M: f64 = 32768.0 / 819.2;
/// The native units of one RMB block.
pub const NATIVE_BLOCK: f64 = 4096.0;
/// The daylight a party walks in (hours of the day).
pub const WALK_FROM_H: f64 = 7.0;
pub const WALK_TO_H: f64 = 19.0;
/// The most sellswords a merchant hires for the road.
pub const HIRE_MAX: f64 = 3.0;
/// A carter's market town's size, and the hours it is in and out.
pub const MARKET_BLOCKS: i32 = 4;
pub const MARKET_IN_H: f64 = 12.0;
pub const MARKET_OUT_H: f64 = 13.5;
/// A hunter's tries for a dry point in the wild.
pub const WILD_TRIES: usize = 6;
/// A roadside tavern's location type, how near the way it stands (pixels), and how far ahead a party walks on to it.
pub const INN_TYPE: f64 = 6.0;
pub const INN_REACH_PX: f64 = 1.0;
pub const INN_AHEAD_N: f64 = NATIVE_PIXEL;
/// A patrol's round covers its towns' roads for these days, and a covered trip meets trouble this much as often.
pub const PATROL_COVER_DAYS: f64 = 2.0;
pub const PATROL_RISK: f64 = 0.5;
/// The farthest a traveller's home can be from a town and still be read for visitors or the roads (map pixels).
pub const TRIP_REACH_PX: f64 = 18.0;
/// How many `townsNear` answers a host keeps.
pub const LIVING_NEAR_KEPT: f64 = 8192.0;
/// An adventurer's share of dives, a wide diver's, the reach (pixels) and the minutes inside.
pub const DIVE_CHANCE: f64 = 0.55;
pub const WIDE_DIVE_CHANCE: f64 = 0.9;
pub const DIVE_RANGE_PX: [f64; 2] = [1.0, 8.0];
pub const DIVE_MIN: [f64; 2] = [240.0, 600.0];
/// A ship's pace against a walker's, and the hours of the morning tide.
pub const SEA_PACE_X: f64 = 3.0;
pub const SEA_TIDE_H: [f64; 2] = [6.0, 9.0];
/// The longest passage a traveller books, in the calendar's days.
pub const SEA_VOYAGE_DAYS: f64 = 74.0;
/// The calendar's walking pace (metres a clock minute).
pub const CALENDAR_MPM: f64 = 1.3 / 0.2;
/// A stop's ring of dry ground (native), and the step a stop is sounded along its way.
pub const STOP_RING_N: f64 = 200.0;
pub const DRY_STEP_N: f64 = 80.0;
/// A lane rounds a way's corner over this far either side of it (native).
pub const LANE_EASE_N: f64 = 400.0;
/// A Booming town's second market day, and a Destitute town's weeks between markets.
pub const MARKET_BOOM_DAY: f64 = 4.0;
pub const MARKET_DESTITUTE_WEEKS: f64 = 2.0;
/// A pilgrim reaches a holy day by this hour of its morning.
pub const HOLY_IN_H: f64 = 10.0;
/// How long a town talks of a trouble on the road (days).
pub const NEWS_DAYS: f64 = 3.0;
/// How much faster than its pace a party walks to make up a halt.
pub const HALT_CATCH_UP: f64 = 0.5;
/// How long the fallen lie on the road, and in the deep (minutes).
pub const REMAINS_MIN: f64 = DAY_MIN;
pub const DEEP_REMAINS_MIN: f64 = 3.0 * DAY_MIN;
/// `src/world/worldWide/worldGrid.js`: the world's grid's half-span and the number of its pixel keys.
pub const WORLD_PIXEL_SPAN: f64 = 8192.0;
pub const WORLD_PIXEL_KEYS: f64 = (2.0 * WORLD_PIXEL_SPAN) * (2.0 * WORLD_PIXEL_SPAN);

/// `TRIP_PACE` and `ROAD_PACE`: each job's pace on the road, times the street's.
pub fn trip_pace(job: &str) -> Option<f64> {
    Some(match job {
        "merchant" | "mercenary" => 0.85,
        "adventurer" => 1.05,
        "courier" => 1.3,
        "pilgrim" => 0.9,
        "sailor" => 1.0,
        "pedlar" => 0.95,
        "carter" => 0.8,
        "hunter" | "patrol" => 1.0,
        "noble" | "retainer" => 0.85,
        "minstrel" => 0.95,
        _ => return None,
    })
}

/// `CYCLE_DAYS` and `ROAD_CYCLE_DAYS`.
pub fn cycle_days(job: &str) -> Option<f64> {
    Some(match job {
        "merchant" | "adventurer" | "carter" => 7.0,
        "pilgrim" | "noble" => 20.0,
        "courier" => 5.0,
        "pedlar" | "patrol" | "minstrel" => 6.0,
        "hunter" => 4.0,
        _ => return None,
    })
}

/// `TRIP_CHANCE` and `ROAD_TRIP_CHANCE`.
pub fn trip_chance(job: &str) -> Option<f64> {
    Some(match job {
        "merchant" | "courier" => 0.9,
        "adventurer" => 0.7,
        "pilgrim" => 0.5,
        "pedlar" => 0.85,
        "carter" | "minstrel" => 0.8,
        "hunter" => 0.75,
        "patrol" => 0.95,
        "noble" => 0.6,
        _ => return None,
    })
}

/// `TRIP_RANGE_PX` and `ROAD_RANGE_PX`: (nearest, farthest) map pixels.
pub fn trip_range_px(job: &str) -> Option<[f64; 2]> {
    Some(match job {
        "merchant" => [3.0, 14.0],
        "adventurer" => [3.0, 12.0],
        "pilgrim" => [3.0, 18.0],
        "courier" => [4.0, 18.0],
        "pedlar" => [2.0, 6.0],
        "carter" => [1.0, 2.0],
        "hunter" => [1.0, 3.0],
        "patrol" => [3.0, 12.0],
        "noble" => [6.0, 18.0],
        "minstrel" => [3.0, 8.0],
        _ => return None,
    })
}

/// `STAY_DAYS` (the first table alone, as a passage by sea reads it).
pub fn stay_days(job: &str) -> Option<[f64; 2]> {
    Some(match job {
        "merchant" | "pilgrim" => [1.0, 2.0],
        "adventurer" => [1.0, 1.0],
        "courier" | "pedlar" => [0.0, 1.0],
        _ => return None,
    })
}

/// `STAY_DAYS` and `ROAD_STAY_DAYS`.
pub fn road_stay_days(job: &str) -> Option<[f64; 2]> {
    if let Some(s) = stay_days(job) {
        return Some(s);
    }
    Some(match job {
        "carter" | "hunter" => [0.0, 0.0],
        "patrol" => [0.0, 1.0],
        "noble" | "minstrel" => [1.0, 2.0],
        _ => return None,
    })
}

/// `SEA_CHANCE`: a port traveller's share of passages by sea.
pub fn sea_chance(job: &str) -> f64 {
    match job {
        "merchant" => 0.4,
        "pilgrim" => 0.3,
        "courier" => 0.35,
        "pedlar" => 0.2,
        "adventurer" => 0.15,
        _ => 0.0,
    }
}

/// A town, a dungeon or a hunter's wild as the roads read it (the host's MAPS row). `kind` is the row's location
/// type; `w`, `h` its RMB grid (none: unknown); `blocks` its cells (NaN when unknown, read as nought).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Town {
    pub map_id: f64,
    pub name: Option<String>,
    pub px: Option<f64>,
    pub py: Option<f64>,
    pub kind: Option<f64>,
    pub region: Option<f64>,
    pub area: Option<f64>,
    pub blocks: f64,
    pub port: bool,
    pub w: Option<f64>,
    pub h: Option<f64>,
    pub dungeon_type: Option<f64>,
    pub wild: bool,
}

impl Town {
    fn x(&self) -> f64 {
        self.px.unwrap_or(0.0)
    }
    fn y(&self) -> f64 {
        self.py.unwrap_or(0.0)
    }
    /// `t.blocks | 0`.
    pub fn block_count(&self) -> i32 {
        to_int32(self.blocks)
    }
}

fn dist_px(a: &Town, b: &Town) -> f64 {
    hypot(a.x() - b.x(), a.y() - b.y())
}

fn cheb_px(a: &Town, b: &Town) -> f64 {
    max((a.x() - b.x()).abs(), (a.y() - b.y()).abs())
}

/// `a || b` over a comparator's numbers (nought or NaN falls through).
pub(crate) fn or(a: f64, b: f64) -> f64 {
    if a == 0.0 || a.is_nan() {
        b
    } else {
        a
    }
}

/// The world's ground at a native point: true where it is dry.
pub type DryFn = Rc<dyn Fn(f64, f64) -> bool>;

/// A roadside tavern on a way, at `s` along it.
#[derive(Clone, Debug, PartialEq)]
pub struct Inn {
    pub s: f64,
    pub town: Rc<Town>,
}

/// A route as a walked line (native): its points, the distance to each, its length, each step's ground, the world's
/// ground where a party stops (none: all dry) and the inns on it.
#[derive(Clone)]
pub struct Way {
    pub pts: Vec<[f64; 2]>,
    pub cum: Vec<f64>,
    pub len: f64,
    pub kinds: Vec<String>,
    pub dry: Option<DryFn>,
    pub inns: Option<Vec<Inn>>,
    /// `dryStop`'s answers, kept (the same night is asked every read).
    stops: RefCell<HashMap<(i8, u64, u64, u64), f64>>,
}

impl fmt::Debug for Way {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_struct("Way").field("pts", &self.pts).field("len", &self.len).field("inns", &self.inns).finish()
    }
}

impl Way {
    /// A way of these points, steps and distances.
    pub fn new(pts: Vec<[f64; 2]>, cum: Vec<f64>, len: f64, kinds: Vec<String>) -> Way {
        Way { pts, cum, len, kinds, dry: None, inns: None, stops: RefCell::default() }
    }
    /// `noWay()`: a passage by sea's, with no road under it.
    pub fn none() -> Way {
        Way::new(Vec::new(), vec![0.0], 0.0, Vec::new())
    }
}

/// A point on a way and the world yaw it faces (0 +z, PI/2 +x).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WayPoint {
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
}

/// A party's hold where its trouble fell.
#[derive(Clone, Debug, PartialEq)]
pub struct Halt {
    pub t0: f64,
    pub t1: f64,
    pub fight_end: f64,
    pub s: f64,
    pub leg: &'static str,
}

/// One of a party gone: the road's (its trouble), the deep's (`inside`), the sea's (`at_sea`) or a hand's (`hand`).
#[derive(Clone, Debug, PartialEq)]
pub struct Fallen {
    pub res: Resident,
    pub t: f64,
    pub s: f64,
    pub inside: bool,
    pub hand: bool,
    pub at_sea: bool,
}

/// A passage by sea: its lane, its length (m), and the cycles a long one takes.
#[derive(Clone, Debug, PartialEq)]
pub struct Sea {
    pub key: String,
    pub len: f64,
    pub cycles: Option<f64>,
}

/// A trip. `k` its cycle; `enc`, `halt`, `fallen`, `turned` and `robbed` what its trouble made of it; `dive` its
/// hours in a dungeon; `sea` a passage; `market` a carter's day; `wild` a hunter's point; `company` the company
/// walking it (key, name); `holy` a holy day (day, id); `hired_by` the company a merchant's train took on.
#[derive(Clone, Debug)]
pub struct Trip {
    pub id: String,
    pub k: f64,
    pub kind: String,
    pub leader: Resident,
    pub party: Vec<Resident>,
    pub from: Rc<Town>,
    pub to: Rc<Town>,
    pub way: Rc<Way>,
    pub pace: f64,
    pub out_t0: f64,
    pub out_t1: f64,
    pub back_t0: f64,
    pub back_t1: f64,
    pub trim0: f64,
    pub trim1: f64,
    pub enc: Option<Rc<Encounter>>,
    pub halt: Option<Halt>,
    pub fallen: Vec<Fallen>,
    pub turned: bool,
    pub dive: Option<[f64; 2]>,
    pub sea: Option<Sea>,
    pub market: bool,
    pub wild: Option<[f64; 2]>,
    pub company: Option<(String, String)>,
    pub holy: Option<[f64; 2]>,
    pub hired_by: Option<String>,
    /// The minute it was robbed, and the band's key.
    pub robbed: Option<(f64, Option<String>)>,
}

impl Trip {
    #[allow(clippy::too_many_arguments)]
    fn plain(
        res: &Resident,
        k: f64,
        home: &Rc<Town>,
        to: Rc<Town>,
        way: Rc<Way>,
        pace: f64,
        t: [f64; 4],
        trim: [f64; 2],
    ) -> Trip {
        Trip {
            id: format!("{}:{}", res.id, number_to_string(k)),
            k,
            kind: res.job.clone(),
            leader: res.clone(),
            party: vec![res.clone()],
            from: home.clone(),
            to,
            way,
            pace,
            out_t0: t[0],
            out_t1: t[1],
            back_t0: t[2],
            back_t1: t[3],
            trim0: trim[0],
            trim1: trim[1],
            enc: None,
            halt: None,
            fallen: Vec::new(),
            turned: false,
            dive: None,
            sea: None,
            market: false,
            wild: None,
            company: None,
            holy: None,
            hired_by: None,
            robbed: None,
        }
    }
}

/// A sea lane from a port: the far port, its length (m), its key, and whether it runs past the Bay.
#[derive(Clone, Debug, PartialEq)]
pub struct Lane {
    pub to: Option<Rc<Town>>,
    pub len: f64,
    pub key: String,
    pub far: bool,
}

/// `lanesFrom`'s answer: the host keeps no lanes, the map is unread yet, or the lanes.
#[derive(Clone, Debug, PartialEq)]
pub enum Lanes {
    Absent,
    Waiting,
    Got(Vec<Lane>),
}

/// What the roads ask of the host (`TripWorld`). A method left at its default is the JS's absent callback.
pub trait TripWorld {
    /// The towns near a pixel (the game's own rows, populated).
    fn towns_near(&self, px: f64, py: f64, r: f64) -> Vec<Rc<Town>>;
    /// The planner's way between two towns: `None` while asked, `Some(None)` for none.
    fn route_of(&self, a: &Town, b: &Town) -> Option<Option<WayPlan>>;
    /// A town's travellers (src/systems/livingWorld/census.js travellerRoster).
    fn roster_of(&self, town: &Town) -> Rc<Roster>;
    /// Whether a town keeps a temple; `None` when the host has no temples to ask (holy days then never draw).
    fn temple_town(&self, _town: &Town) -> Option<bool> {
        None
    }
    /// Who holds a traveller's place in cycle `k` (`None`: it stands empty).
    fn holder_of(&self, res: &Resident, _k: f64) -> Option<Resident> {
        Some(res.clone())
    }
    /// Whether the host keeps dungeons for its adventurers to dive (the JS's `dungeonsNear` given).
    fn has_dungeons(&self) -> bool {
        false
    }
    /// The dungeons near a pixel.
    fn dungeons_near(&self, _px: f64, _py: f64, _r: f64) -> Vec<Rc<Town>> {
        Vec::new()
    }
    /// Whether the lives take a place's holder in cycle `k`.
    fn fated(&self, _res: &Resident, _k: f64) -> bool {
        false
    }
    /// Whether the host lays trouble on its trips at all.
    fn has_fate(&self) -> bool {
        false
    }
    /// The trip as its trouble left it; `None` while a way it reads is asked.
    fn fate(&self, trip: Trip, _book: &mut RoadBook) -> Option<Trip> {
        Some(trip)
    }
    /// A port's lanes.
    fn lanes_from(&self, _town: &Town) -> Lanes {
        Lanes::Absent
    }
    /// The world's ground at a native point; `None` when the host reads none (all dry).
    fn dry_at(&self) -> Option<DryFn> {
        None
    }
    /// A town's economy on a day (`Booming`, `Destitute`, ...), or none.
    fn market_band_of(&self, _town: &Town, _day: f64) -> Option<String> {
        None
    }
    /// Whether a town's trips wait on the land past the Bay still being laid.
    fn waiting(&self, _town: &Town) -> bool {
        false
    }
    /// Whether the land past the Bay stands (its far lanes' passages may span cycles).
    fn long_passages(&self) -> bool {
        false
    }
}

/// The trips' book (`o.memo` with `o.mpm`): each traveller's trip of a cycle, each way by its pair, and each town's
/// trips of a day, kept once known. A trip of a cycle never changes, so keeping it changes no answer.
#[derive(Debug, Default)]
pub struct RoadBook {
    pub mpm: f64,
    trips: HashMap<String, Option<Rc<Trip>>>,
    ways: HashMap<String, Option<Rc<Way>>>,
    days: HashMap<String, Vec<Rc<Trip>>>,
}

impl RoadBook {
    /// A book for a clock walking `mpm` metres a minute.
    pub fn new(mpm: f64) -> RoadBook {
        RoadBook { mpm, ..RoadBook::default() }
    }
}

/// `livingNearKey(px, py, r)`: the key a host keeps a `townsNear` answer by.
pub fn living_near_key(px: f64, py: f64, r: f64) -> f64 {
    r * WORLD_PIXEL_KEYS + world_pixel_key(px, py)
}

/// src/world/worldWide/worldGrid.js `worldPixelKey(px, py)`.
pub fn world_pixel_key(px: f64, py: f64) -> f64 {
    (py + WORLD_PIXEL_SPAN) * (2.0 * WORLD_PIXEL_SPAN) + (px + WORLD_PIXEL_SPAN)
}

/// `paceScale(mpm)`: how much slower a clock's walking pace is than the calendar's.
pub fn pace_scale(mpm: f64) -> f64 {
    max(1.0, CALENDAR_MPM / max(0.1, mpm))
}

/// `walkedMinutes(a, b)`: the minutes of daylight walking between two minutes.
pub fn walked_minutes(a: f64, b: f64) -> f64 {
    if !(b > a) {
        return 0.0;
    }
    let (from, to) = (WALK_FROM_H * 60.0, WALK_TO_H * 60.0);
    let mut total = 0.0;
    let mut day = (a / DAY_MIN).floor();
    while day * DAY_MIN < b {
        let lo = max(a, day * DAY_MIN + from);
        let hi = min(b, day * DAY_MIN + to);
        if hi > lo {
            total += hi - lo;
        }
        day += 1.0;
    }
    total
}

/// `whenWalked(a, minutes)`: the minute at which `minutes` of daylight walking from `a` are done.
pub fn when_walked(a: f64, minutes: f64) -> f64 {
    let mut left = max(0.0, minutes);
    let (from, to) = (WALK_FROM_H * 60.0, WALK_TO_H * 60.0);
    let mut day = (a / DAY_MIN).floor();
    let mut t = a;
    for _ in 0..4000 {
        let lo = max(t, day * DAY_MIN + from);
        let hi = day * DAY_MIN + to;
        if hi > lo {
            if hi - lo >= left {
                return lo + left;
            }
            left -= hi - lo;
        }
        t = (day + 1.0) * DAY_MIN;
        day += 1.0;
    }
    t
}

/// `wayOf(plan, dry)`: a planner's route as a walked line through its pixels' centres.
pub fn way_of(plan: &WayPlan, dry: Option<DryFn>) -> Way {
    let pts: Vec<[f64; 2]> = plan
        .pixels
        .iter()
        .map(|p| {
            [p[0] as f64 * NATIVE_PIXEL + NATIVE_PIXEL / 2.0, (499.0 - p[1] as f64) * NATIVE_PIXEL + NATIVE_PIXEL / 2.0]
        })
        .collect();
    let mut cum = vec![0.0];
    for i in 1..pts.len() {
        cum.push(cum[i - 1] + hypot(pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1]));
    }
    let len = *cum.last().unwrap_or(&0.0);
    let mut way = Way::new(pts, cum, len, plan.kinds.clone());
    way.dry = dry;
    way
}

/// `nativeDry(dry)`: a native point's ground through a reader of a map pixel's (the pixel, and the point's fraction
/// east and north across it).
pub fn native_dry(dry: Rc<dyn Fn(f64, f64, f64, f64) -> bool>) -> DryFn {
    Rc::new(move |nx, nz| {
        let (gx, gz) = (nx / NATIVE_PIXEL, nz / NATIVE_PIXEL);
        let (px, pz) = (gx.floor(), gz.floor());
        dry(px, 499.0 - pz, gx - px, gz - pz)
    })
}

/// `dryStop(way, s, dir, lo, hi)`: the first place at or past `s` going `dir`, within [`lo`, `hi`], where a stop
/// stands dry (its middle and a ring about it); none, the leg's end. With no ground to read, `s`.
pub fn dry_stop(way: &Way, s: f64, dir: f64, lo: f64, hi: f64) -> f64 {
    let Some(dry) = &way.dry else { return s };
    let key = (if dir > 0.0 { 1 } else { -1 }, (s + 0.0).to_bits(), (lo + 0.0).to_bits(), (hi + 0.0).to_bits());
    if let Some(known) = way.stops.borrow().get(&key) {
        return *known;
    }
    let mut found = if dir > 0.0 { hi } else { lo };
    let mut at = s;
    while at >= lo && at <= hi {
        let p = way_at(way, at);
        let mut ok = dry(p.x, p.z);
        let mut i = 0.0;
        while ok && i < 8.0 {
            let a = (i * std::f64::consts::PI) / 4.0;
            ok = dry(p.x + sin(a) * STOP_RING_N, p.z + cos(a) * STOP_RING_N);
            i += 1.0;
        }
        if ok {
            found = at;
            break;
        }
        at += dir * DRY_STEP_N;
    }
    way.stops.borrow_mut().insert(key, found);
    found
}

/// The last minute walking ended at or before `t`.
fn last_dusk(t: f64) -> f64 {
    let d = (t / DAY_MIN).floor() * DAY_MIN + WALK_TO_H * 60.0;
    if d <= t {
        d
    } else {
        d - DAY_MIN
    }
}

/// `wayAt(way, s)`: the point `s` native units along a way, and the way it faces.
pub fn way_at(way: &Way, s: f64) -> WayPoint {
    let (pts, cum) = (&way.pts, &way.cum);
    match pts.len() {
        0 => return WayPoint { x: 0.0, z: 0.0, yaw: 0.0 },
        1 => return WayPoint { x: pts[0][0], z: pts[0][1], yaw: 0.0 },
        _ => {}
    }
    // a hand-built way with too few running lengths stands at its start rather than panic
    if cum.len() < pts.len() {
        return WayPoint { x: pts[0][0], z: pts[0][1], yaw: 0.0 };
    }
    let d = max(0.0, min(way.len, s));
    let mut i = 1;
    while i < pts.len() - 1 && cum[i] < d {
        i += 1;
    }
    let (a, b) = (pts[i - 1], pts[i]);
    let seg = cum[i] - cum[i - 1];
    let k = if seg > 0.0 { (d - cum[i - 1]) / seg } else { 0.0 };
    WayPoint { x: a[0] + (b[0] - a[0]) * k, z: a[1] + (b[1] - a[1]) * k, yaw: atan2(b[0] - a[0], b[1] - a[1]) }
}

/// `laneAt(way, s, side)`: the point `side` native units to the right of a way's direction at `s` (rounded about a
/// corner within `LANE_EASE_N` of it), and the way it faces there.
pub fn lane_at(way: &Way, s: f64, side: f64) -> WayPoint {
    let (pts, cum) = (&way.pts, &way.cum);
    let p = way_at(way, s);
    let (mut x, mut z, mut fx, mut fz) = (p.x, p.z, sin(p.yaw), cos(p.yaw));
    if pts.len() >= 3 && cum.len() >= pts.len() {
        let d = max(0.0, min(way.len, s));
        let mut i = 1;
        while i < pts.len() - 1 && cum[i] < d {
            i += 1;
        }
        let ease = |j: usize| min(LANE_EASE_N, min((cum[j] - cum[j - 1]) / 2.0, (cum[j + 1] - cum[j]) / 2.0));
        let j = if i < pts.len() - 1 && cum[i] - d < ease(i) {
            i
        } else if i > 1 && d - cum[i - 1] < ease(i - 1) {
            i - 1
        } else {
            0
        };
        if j > 0 {
            let (e, v) = (ease(j), pts[j]);
            let ia = or(hypot(v[0] - pts[j - 1][0], v[1] - pts[j - 1][1]), 1.0);
            let ib = or(hypot(pts[j + 1][0] - v[0], pts[j + 1][1] - v[1]), 1.0);
            let (ux, uz) = ((v[0] - pts[j - 1][0]) / ia, (v[1] - pts[j - 1][1]) / ia);
            let (wx, wz) = ((pts[j + 1][0] - v[0]) / ib, (pts[j + 1][1] - v[1]) / ib);
            let t = (d - (cum[j] - e)) / (2.0 * e);
            let u = 1.0 - t;
            x = v[0] - e * ux * u * u + e * wx * t * t;
            z = v[1] - e * uz * u * u + e * wz * t * t;
            fx = ux * u + wx * t;
            fz = uz * u + wz * t;
            let n = or(hypot(fx, fz), 1.0);
            fx /= n;
            fz /= n;
        }
    }
    WayPoint { x: x + fz * side, z: z - fx * side, yaw: atan2(fx, fz) }
}

/// `townTrim(town)`: a town's half-width on the ground (native).
pub fn town_trim(town: &Town) -> f64 {
    ((max(1.0, f64::from(town.block_count()))).sqrt().ceil() * NATIVE_BLOCK) / 2.0 + NATIVE_BLOCK / 2.0
}

/// `townExit(town, way, fromEnd)`: how far along `way` it leaves `town`'s grid box (from its last point when
/// `from_end`); a town of no known shape, `townTrim`.
pub fn town_exit(town: &Town, way: &Way, from_end: bool) -> f64 {
    let (w, h) = (town.w.unwrap_or(0.0), town.h.unwrap_or(0.0));
    let pts = &way.pts;
    if !(w > 0.0 && h > 0.0) || pts.len() < 2 {
        return town_trim(town);
    }
    let ex = (w * NATIVE_BLOCK) / 2.0 + NATIVE_BLOCK / 2.0;
    let ez = (h * NATIVE_BLOCK) / 2.0 + NATIVE_BLOCK / 2.0;
    let at = |i: usize| pts[if from_end { pts.len() - 1 - i } else { i }];
    let [cx, cz] = at(0);
    let mut run = 0.0;
    for i in 1..pts.len() {
        let (a, b) = (at(i - 1), at(i));
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let seg = hypot(dx, dz);
        if (b[0] - cx).abs() > ex || (b[1] - cz).abs() > ez {
            let mut t = 1.0;
            if dx != 0.0 && !dx.is_nan() {
                t = min(t, ((if dx > 0.0 { ex } else { -ex }) - (a[0] - cx)) / dx);
            }
            if dz != 0.0 && !dz.is_nan() {
                t = min(t, ((if dz > 0.0 { ez } else { -ez }) - (a[1] - cz)) / dz);
            }
            return run + max(0.0, t) * seg;
        }
        run += seg;
    }
    run
}

/// `wayTrims(home, to, way)`: the trims at each end, held to 0.4 of the way each where they would meet.
pub fn way_trims(home: &Town, to: Option<&Town>, way: &Way) -> [f64; 2] {
    let t0 = town_exit(home, way, false);
    let t1 = to.map_or(0.0, |t| town_exit(t, way, true));
    if t0 + t1 < way.len {
        return [t0, t1];
    }
    [min(t0, way.len * 0.4), if to.is_some() { min(t1, way.len * 0.4) } else { 0.0 }]
}

/// A traveller's cycle: its number, first day and length (days).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cycle {
    pub k: f64,
    pub start: f64,
    pub len: f64,
}

/// `cycleOf(res, day, scale)`.
pub fn cycle_of(res: &Resident, day: f64, scale: f64) -> Cycle {
    let len = max(2.0, dfo_sheet::js::round(cycle_days(&res.job).unwrap_or(8.0) * scale));
    let phase = f64::from(lw_seed(&[f64::from(res.town), res.slot, 0x6379 as f64])) % len;
    let k = ((day + phase) / len).floor();
    Cycle { k, start: k * len - phase, len }
}

fn area_or_region(t: &Town) -> Option<f64> {
    t.area.or(t.region)
}

/// `roadBound(job, home, t)`: a patrol keeps its area, a noble goes to a court, a minstrel to a tavern's town.
pub fn road_bound(job: &str, home: &Town, t: &Town) -> bool {
    match job {
        "patrol" => area_or_region(home).is_none() || area_or_region(t) == area_or_region(home),
        "noble" => t.kind == Some(0.0) && f64::from(t.block_count()) >= CITY_COURT_BLOCKS,
        "minstrel" => t.block_count() >= MARKET_BLOCKS,
        _ => true,
    }
}

fn by_slot<'a>(roster: &'a Roster, job: &str) -> Vec<&'a Resident> {
    let mut v: Vec<&Resident> = roster.list.iter().filter(|r| r.job == job).collect();
    dfo_js::sort_by(&mut v, |a, b| (order(a.slot - b.slot)) as i8 as f64);
    v
}

/// `leaderOf(res, roster)`: the one a traveller rides with (a sellsword's contract merchant, a patrol's first, a
/// retainer's noble, a company's first), or none.
pub fn leader_of(res: &Resident, roster: &Roster) -> Option<Resident> {
    match res.job.as_str() {
        "mercenary" => contract_of(res, roster),
        "patrol" => {
            let first = by_slot(roster, "patrol").first().copied()?;
            (first.slot != res.slot).then(|| first.clone())
        }
        "adventurer" => {
            let c = company_of_place(res, roster)?;
            let first = c.places.first()?;
            (first.slot != res.slot).then(|| first.clone())
        }
        "retainer" => {
            let nobles = by_slot(roster, "noble");
            let i = by_slot(roster, "retainer").iter().position(|r| r.slot == res.slot)?;
            nobles.get(i % nobles.len().max(1)).map(|n| (*n).clone())
        }
        _ => None,
    }
}

/// `contractOf(res, roster)`: the merchant whose contract a sellsword's place is under.
pub fn contract_of(res: &Resident, roster: &Roster) -> Option<Resident> {
    let merchants = by_slot(roster, "merchant");
    let i = by_slot(roster, "mercenary").iter().position(|r| r.slot == res.slot)?;
    merchants.get(i % merchants.len().max(1)).map(|m| (*m).clone())
}

/// `marketDay(town, day, band)`: a market town's market day (Booming twice a week, Destitute once a fortnight).
pub fn market_day(town: &Town, day: f64, band: Option<&str>) -> bool {
    let s = day + f64::from(lw_seed(&[f64::from(u32_of(town.map_id)), 0x6d6b74 as f64]) % 7);
    if band == Some("Destitute") {
        return s % 7.0 == 0.0 && (s / 7.0).floor() % MARKET_DESTITUTE_WEEKS == 0.0;
    }
    s % 7.0 == 0.0 || (band == Some("Booming") && s % 7.0 == MARKET_BOOM_DAY)
}

/// A trip's own cycle frame: its start, length, pace and draws.
struct Frame<'r> {
    start: f64,
    len: f64,
    pace: f64,
    rng: &'r mut SeededRng,
}

/// `marketTrip`: a carter's day to the nearest market town in reach on its market day.
fn market_trip(
    res: &Resident,
    home: &Rc<Town>,
    k: f64,
    world: &dyn TripWorld,
    f: Frame,
    book: &mut RoadBook,
) -> Option<Option<Trip>> {
    let r_max = 2.0;
    let mut near: Vec<Rc<Town>> = world
        .towns_near(home.x(), home.y(), r_max)
        .into_iter()
        .filter(|t| {
            t.map_id != home.map_id
                && t.block_count() >= MARKET_BLOCKS
                && matches!(t.kind, None | Some(0.0) | Some(2.0))
        })
        .collect();
    dfo_js::sort_by(&mut near, |a, b| {
        (order(or(dist_px(a, home) - dist_px(b, home), a.map_id - b.map_id))) as i8 as f64
    });
    let leave = ((5.0 + f.rng.next_f64()) * 60.0).floor();
    for to in near {
        let mut day = -1.0;
        let mut d = f.start;
        while d < f.start + f.len {
            if market_day(&to, d, world.market_band_of(&to, d).as_deref()) {
                day = d;
                break;
            }
            d += 1.0;
        }
        if day < 0.0 {
            continue;
        }
        let Some(way) = way_between(home, &to, world, book, false)? else { continue };
        let [trim0, trim1] = way_trims(home, Some(&to), &way);
        let walk = max(0.0, way.len - trim0 - trim1) / f.pace;
        let out_t0 = day * DAY_MIN + leave;
        let out_t1 = when_walked(out_t0, walk);
        if out_t1 > day * DAY_MIN + MARKET_IN_H * 60.0 {
            continue;
        }
        let back_t0 = day * DAY_MIN + MARKET_OUT_H * 60.0;
        let back_t1 = when_walked(back_t0, walk);
        if back_t1 > day * DAY_MIN + WALK_TO_H * 60.0 {
            continue;
        }
        let mut trip = Trip::plain(res, k, home, to, way, f.pace, [out_t0, out_t1, back_t0, back_t1], [trim0, trim1]);
        trip.market = true;
        return Some(Some(trip));
    }
    Some(None)
}

/// `wildTrip`: a hunter's night in the wild, at the first dry point of a few seeded tries off every town.
fn wild_trip(res: &Resident, home: &Rc<Town>, k: f64, world: &dyn TripWorld, f: Frame) -> Option<Trip> {
    let hx = (home.x() + 0.5) * NATIVE_PIXEL;
    let hz = (499.0 - home.y() + 0.5) * NATIVE_PIXEL;
    let [r_min, r_max] = [1.0, 3.0];
    let dry_at = world.dry_at();
    for _ in 0..WILD_TRIES {
        let ang = f.rng.next_f64() * std::f64::consts::PI * 2.0;
        let d = (r_min + f.rng.next_f64() * (r_max - r_min)) * NATIVE_PIXEL;
        let (wx, wz) = (hx + sin(ang) * d, hz + cos(ang) * d);
        let ppx = (wx / NATIVE_PIXEL).floor();
        let ppy = 499.0 - (wz / NATIVE_PIXEL).floor();
        if !world.towns_near(ppx, ppy, 0.0).is_empty() {
            continue;
        }
        let mut dry = true;
        let mut j = 1.0;
        while dry && j <= 4.0 {
            dry = dry_at.as_ref().is_none_or(|f| f(hx + ((wx - hx) * j) / 4.0, hz + ((wz - hz) * j) / 4.0));
            j += 1.0;
        }
        if !dry {
            continue;
        }
        let mut way = Way::new(vec![[hx, hz], [wx, wz]], vec![0.0, d], d, vec!["open".into()]);
        way.dry = dry_at.clone();
        let [trim0, trim1] = way_trims(home, None, &way);
        let walk = max(0.0, d - trim0) / f.pace;
        let est_days = 3.0;
        if est_days > f.len - 1.0 {
            return None;
        }
        let day_offset = (f.rng.next_f64() * (f.len - est_days)).floor();
        let out_t0 = (f.start + day_offset) * DAY_MIN + ((6.0 + f.rng.next_f64()) * 60.0).floor();
        let out_t1 = when_walked(out_t0, walk);
        let back_t0 = ((out_t1 / DAY_MIN).floor() + 1.0) * DAY_MIN + ((8.0 + f.rng.next_f64() * 2.0) * 60.0).floor();
        let back_t1 = when_walked(back_t0, walk);
        if back_t1 > (f.start + f.len) * DAY_MIN + DAY_START_MIN {
            return None;
        }
        let to = Town {
            map_id: -1.0,
            name: Some("the wild".into()),
            px: Some(ppx),
            py: Some(ppy),
            blocks: 1.0,
            wild: true,
            ..Town::default()
        };
        let mut trip = Trip::plain(
            res,
            k,
            home,
            Rc::new(to),
            Rc::new(way),
            f.pace,
            [out_t0, out_t1, back_t0, back_t1],
            [trim0, trim1],
        );
        trip.wild = Some([wx, wz]);
        return Some(trip);
    }
    None
}

/// `innsAlong(way, plan, world, home, to)`: each roadside tavern within `INN_REACH_PX` of the route's pixels (but its
/// two ends), where the way comes nearest it.
pub fn inns_along(mut way: Way, plan: &WayPlan, world: &dyn TripWorld, home: &Town, to: &Town) -> Way {
    let mut found: Vec<Inn> = Vec::new();
    for (i, p) in plan.pixels.iter().enumerate() {
        for t in world.towns_near(p[0] as f64, p[1] as f64, INN_REACH_PX) {
            if t.kind != Some(INN_TYPE)
                || t.map_id == home.map_id
                || t.map_id == to.map_id
                || found.iter().any(|f| f.town.map_id == t.map_id)
            {
                continue;
            }
            found.push(Inn { s: way.cum.get(i).copied().unwrap_or(0.0), town: t });
        }
    }
    if !found.is_empty() {
        dfo_js::sort_by(&mut found, |a, b| (order(or(a.s - b.s, a.town.map_id - b.town.map_id))) as i8 as f64);
        way.inns = Some(found);
    }
    way
}

/// `nightStop(way, s, dir, lo, hi)`: an inn ahead within `INN_AHEAD_N`, else the first dry ground on.
pub fn night_stop(way: &Way, s: f64, dir: f64, lo: f64, hi: f64) -> f64 {
    match inn_ahead(way, s, dir, lo, hi) {
        Some(inn) => inn.s,
        None => dry_stop(way, s, dir, lo, hi),
    }
}

/// `innAhead(way, s, dir, lo, hi)`: the nearest inn ahead of `s` within `INN_AHEAD_N`, between `lo` and `hi`.
pub fn inn_ahead(way: &Way, s: f64, dir: f64, lo: f64, hi: f64) -> Option<&Inn> {
    let mut best: Option<&Inn> = None;
    for inn in way.inns.iter().flatten() {
        let ahead = dir * (inn.s - s);
        if ahead < 0.0 || ahead > INN_AHEAD_N || inn.s < lo || inn.s > hi {
            continue;
        }
        if best.is_none_or(|b| ahead < dir * (b.s - s)) {
            best = Some(inn);
        }
    }
    best
}

/// `ownTrip(res, home, k, world, o)`: the trip a traveller makes in cycle `k` on their own choice (no caravan yet):
/// `Some(None)` for none, `None` while a way it needs is asked.
pub fn own_trip(
    res: &Resident,
    home: &Rc<Town>,
    k: f64,
    world: &dyn TripWorld,
    book: &mut RoadBook,
) -> Option<Option<Trip>> {
    let mpm = book.mpm;
    let chance = trip_chance(&res.job);
    if !chance.is_some_and(|c| c > 0.0) {
        return Some(None);
    }
    let chance = chance.unwrap_or(0.0);
    if world.waiting(home) {
        return None;
    }
    let roster = world.roster_of(home);
    if (res.job == "patrol" || res.job == "adventurer") && leader_of(res, &roster).is_some() {
        return Some(None);
    }
    if voyage_over(res, home, k, world, book)?.is_some() {
        return Some(None);
    }
    let company = if res.job == "adventurer" { company_of_place(res, &roster) } else { None };
    let riders: Vec<Resident> = if let Some(c) = &company {
        c.places.iter().skip(1).cloned().collect()
    } else if res.job == "patrol" {
        roster.list.iter().filter(|r| r.job == "patrol" && r.slot != res.slot).cloned().collect()
    } else if res.job == "noble" {
        roster
            .list
            .iter()
            .filter(|r| r.job == "retainer" && leader_of(r, &roster).is_some_and(|l| l.slot == res.slot))
            .cloned()
            .collect()
    } else {
        Vec::new()
    };
    let scale = pace_scale(mpm);
    let len = max(2.0, dfo_sheet::js::round(cycle_days(&res.job).unwrap_or(8.0) * scale));
    let phase = f64::from(lw_seed(&[f64::from(res.town), res.slot, 0x6379 as f64])) % len;
    let start = k * len - phase;
    let mut rng = lw_rng(&[f64::from(res.town), res.slot, k, 0x74726970u32 as f64]);
    let goes = rng.next_f64() < chance || world.fated(res, k) || riders.iter().any(|p| world.fated(p, k));
    let holy_cycle = res.job == "pilgrim" && world.temple_town(home).is_some();
    if !goes && !holy_cycle {
        return Some(None);
    }
    let pace = trip_pace(&res.job).unwrap_or(1.0) * mpm * NATIVE_PER_M;
    if res.job == "carter" {
        return market_trip(res, home, k, world, Frame { start, len, pace, rng: &mut rng }, book);
    }
    if res.job == "hunter" {
        return Some(wild_trip(res, home, k, world, Frame { start, len, pace, rng: &mut rng }));
    }
    if res.job == "adventurer" && world.has_dungeons() {
        let mut drng = lw_rng(&[f64::from(res.town), res.slot, k, 0x64697665u32 as f64]);
        let share = if is_wide_place(res.slot, Some(&roster)) {
            WIDE_DIVE_CHANCE
        } else if company.is_some() {
            COMPANY_DIVE_CHANCE
        } else {
            DIVE_CHANCE
        };
        if drng.next_f64() < share {
            if let Some(dive) = dive_trip(res, home, k, world, Frame { start, len, pace, rng: &mut drng }, book)? {
                return Some(Some(dive));
            }
        }
    }
    if holy_cycle {
        if let Some(holy) = holy_trip(res, home, k, world, start, len, pace, book)? {
            return Some(Some(holy));
        }
        if !goes {
            return Some(None);
        }
    }
    let sea_share = sea_chance(&res.job);
    if home.port && world.lanes_from(home) != Lanes::Absent && sea_share > 0.0 {
        let mut srng = lw_rng(&[f64::from(res.town), res.slot, k, 0x736561 as f64]);
        if srng.next_f64() < sea_share {
            let room = voyage_room(res, home, k, world, &riders, scale);
            let f = Frame { start, len, pace, rng: &mut srng };
            if let Some(sea) = sea_trip(res, home, k, world, f, mpm, room)? {
                return Some(Some(sea));
            }
        }
    }
    let Some(order_of) = road_order(&mut rng, home, &res.job, world) else { return Some(None) };
    let [s_lo, s_hi] = road_stay_days(&res.job).unwrap_or([1.0, 1.0]);
    let stay = roll_int(&mut rng, s_lo, s_hi);
    let depart_h = if res.job == "adventurer" { 6.0 + rng.next_f64() * 2.0 } else { 7.0 + rng.next_f64() * 2.0 };
    let offset_roll = rng.next_f64();
    for to in order_of {
        let Some(way) = way_between(home, &to, world, book, true)? else { continue };
        let [trim0, trim1] = way_trims(home, Some(&to), &way);
        let walk = max(0.0, way.len - trim0 - trim1) / pace;
        let est_days = 2.0 * (walk / ((WALK_TO_H - WALK_FROM_H) * 60.0)).ceil() + stay + 1.0;
        if est_days > len - 1.0 {
            continue;
        }
        let day_offset = (offset_roll * (len - est_days)).floor();
        let out_t0 = (start + day_offset) * DAY_MIN + (depart_h * 60.0).floor();
        let out_t1 = when_walked(out_t0, walk);
        let arrive_day = (out_t1 / DAY_MIN).floor();
        let morning = |d: f64| {
            d * DAY_MIN + 7.0 * 60.0 + f64::from(lw_seed(&[f64::from(res.town), res.slot, k, 0x6261 as f64]) % 120)
        };
        let back_t0 = max(
            out_t1 + 60.0,
            if stay > 0.0 {
                morning(arrive_day + stay)
            } else if out_t1 - arrive_day * DAY_MIN < 12.0 * 60.0 {
                out_t1 + 120.0
            } else {
                morning(arrive_day + 1.0)
            },
        );
        let back_t1 = when_walked(back_t0, walk);
        if back_t1 > (start + len) * DAY_MIN + DAY_START_MIN {
            continue;
        }
        return Some(Some(Trip::plain(
            res,
            k,
            home,
            to,
            way,
            pace,
            [out_t0, out_t1, back_t0, back_t1],
            [trim0, trim1],
        )));
    }
    Some(None)
}

/// A town's road choices for a job: the towns it may go to, their weights in the order `pickWeighted` reads them,
/// and the towns the farthest first.
#[derive(Clone, Debug)]
pub struct RoadChoices {
    pub picks: Vec<(Rc<Town>, f64)>,
    pub total: f64,
    pub far_first: Vec<(Rc<Town>, f64)>,
}

/// Is `k` a JS array index (an integer-like key an object walks first, ascending)?
fn array_index(k: &str) -> Option<u32> {
    k.parse::<u32>().ok().filter(|n| *n != u32::MAX && n.to_string() == k)
}

/// An object's keys in the order the JS walks them: integer-like keys ascending, then the rest as first written; a
/// key written twice keeps its first place and its last value.
pub fn js_key_order<T>(pairs: Vec<(String, T)>) -> Vec<(String, T)> {
    let mut out: Vec<(String, T)> = Vec::new();
    for (k, v) in pairs {
        match out.iter_mut().find(|(x, _)| *x == k) {
            Some(e) => e.1 = v,
            None => out.push((k, v)),
        }
    }
    out.sort_by_key(|(k, _)| array_index(k).map_or((1, 0), |n| (0, n)));
    out
}

/// `roadChoices(home, job, world)`. Pure: the host's book of them changes no answer, so none is kept here.
pub fn road_choices(home: &Town, job: &str, world: &dyn TripWorld) -> Option<RoadChoices> {
    let [r_min, r_max] = trip_range_px(job).unwrap_or([3.0, 12.0]);
    let near: Vec<Rc<Town>> = world
        .towns_near(home.x(), home.y(), r_max)
        .into_iter()
        .filter(|t| t.map_id != home.map_id && cheb_px(t, home) >= r_min)
        .filter(|t| road_bound(job, home, t))
        .collect();
    if near.is_empty() {
        return None;
    }
    let mut weights: Vec<(String, (f64, Rc<Town>))> = Vec::new();
    for t in &near {
        let d = dist_px(t, home);
        let size = pow(max(1.0, f64::from(t.block_count())), 0.7);
        let mut w = match job {
            "merchant" => size / (1.0 + d / 8.0),
            "pilgrim" => ((if world.temple_town(t) == Some(true) { 6.0 } else { 0.2 }) * size) / (1.0 + d / 12.0),
            _ => 1.0 / (1.0 + d / 10.0),
        };
        if job == "adventurer" {
            w = size / (1.0 + d / 6.0);
        } else if job == "patrol" || job == "noble" || job == "minstrel" {
            w = size / (1.0 + d / 8.0);
        }
        let key = number_to_string(t.map_id);
        // the first town of each key answers it
        let town = weights.iter().find(|(k, _)| *k == key).map_or_else(|| t.clone(), |(_, (_, x))| x.clone());
        weights.push((key, (w, town)));
    }
    let mut picks = Vec::new();
    let mut total = 0.0;
    for (_, (w, t)) in js_key_order(weights) {
        if w > 0.0 {
            total += w;
            picks.push((t, w));
        }
    }
    let mut far_first: Vec<(Rc<Town>, f64)> = near.iter().map(|t| (t.clone(), dist_px(t, home))).collect();
    dfo_js::sort_by(&mut far_first, |a, b| (order(or(b.1 - a.1, a.0.map_id - b.0.map_id))) as i8 as f64);
    Some(RoadChoices { picks, total, far_first })
}

/// `pickChoice(rng, choices)`: `pickWeighted` over kept choices (no draw when no weight is above nought).
fn pick_choice(rng: &mut SeededRng, c: &RoadChoices) -> Option<Rc<Town>> {
    if !(c.total > 0.0) {
        return None;
    }
    let mut r = rng.next_f64() * c.total;
    let mut last = None;
    for (t, w) in &c.picks {
        last = Some(t.clone());
        r -= w;
        if r < 0.0 {
            return Some(t.clone());
        }
    }
    last
}

/// `roadOrder(rng, home, job, world)`: the pick, then the towns nearer than it, the farthest first.
pub fn road_order(rng: &mut SeededRng, home: &Town, job: &str, world: &dyn TripWorld) -> Option<Vec<Rc<Town>>> {
    let choices = road_choices(home, job, world)?;
    let first = pick_choice(rng, &choices)?;
    let d0 = dist_px(&first, home);
    let mut out = vec![first.clone()];
    out.extend(choices.far_first.iter().filter(|(t, d)| !Rc::ptr_eq(t, &first) && *d < d0).map(|(t, _)| t.clone()));
    Some(out)
}

/// `templesNear(home, world)`: the temple towns in a pilgrim's reach, the nearer first.
pub fn temples_near(home: &Town, world: &dyn TripWorld) -> Vec<Rc<Town>> {
    let [r_min, r_max] = [3.0, 18.0];
    let mut v: Vec<Rc<Town>> = world
        .towns_near(home.x(), home.y(), r_max)
        .into_iter()
        .filter(|t| t.map_id != home.map_id && cheb_px(t, home) >= r_min && world.temple_town(t) == Some(true))
        .collect();
    dfo_js::sort_by(&mut v, |a, b| (order(or(dist_px(a, home) - dist_px(b, home), a.map_id - b.map_id))) as i8 as f64);
    v
}

/// `holyTrip`: a pilgrimage to the first temple town in reach keeping its region's holy day inside the cycle.
#[allow(clippy::too_many_arguments)]
fn holy_trip(
    res: &Resident,
    home: &Rc<Town>,
    k: f64,
    world: &dyn TripWorld,
    start: f64,
    len: f64,
    pace: f64,
    book: &mut RoadBook,
) -> Option<Option<Trip>> {
    if !holy_draw(res, k) {
        return Some(None);
    }
    let temples = temples_near(home, world);
    let regions: Vec<Option<f64>> = temples.iter().map(|t| t.region).collect();
    let Some(holy) = holy_day_of(&regions, start, len) else { return Some(None) };
    let Some(to) = temples.get(holy.town).cloned() else { return Some(None) };
    let Some(way) = way_between(home, &to, world, book, true)? else { return Some(None) };
    let [trim0, trim1] = way_trims(home, Some(&to), &way);
    let walk = max(0.0, way.len - trim0 - trim1) / pace;
    let by = holy.day * DAY_MIN + HOLY_IN_H * 60.0;
    let mut out_day = holy.day - (walk / ((WALK_TO_H - WALK_FROM_H) * 60.0)).ceil();
    let mut out_t0 = out_day * DAY_MIN + holy_depart_min(home.map_id, holy.day);
    let mut out_t1 = when_walked(out_t0, walk);
    let mut i = 0;
    while i < 2 && out_t1 > by {
        out_day -= 1.0;
        out_t0 = out_day * DAY_MIN + holy_depart_min(home.map_id, holy.day);
        out_t1 = when_walked(out_t0, walk);
        i += 1;
    }
    if out_t1 > by {
        return Some(None);
    }
    let back_t0 = (holy.day + 1.0) * DAY_MIN
        + 7.0 * 60.0
        + f64::from(lw_seed(&[f64::from(u32_of(home.map_id)), holy.day, 0x6261 as f64]) % 120);
    let back_t1 = when_walked(back_t0, walk);
    if out_t0 < start * DAY_MIN || back_t1 > (start + len) * DAY_MIN + DAY_START_MIN {
        return Some(None);
    }
    let mut trip = Trip::plain(res, k, home, to, way, pace, [out_t0, out_t1, back_t0, back_t1], [trim0, trim1]);
    trip.holy = Some([holy.day, holy.id]);
    Some(Some(trip))
}

/// `seaTrip`: a passage by sea to a port a lane runs to (a far lane's inside as many whole cycles as it needs, `room`
/// at most).
fn sea_trip(
    res: &Resident,
    home: &Rc<Town>,
    k: f64,
    world: &dyn TripWorld,
    f: Frame,
    mpm: f64,
    room: f64,
) -> Option<Option<Trip>> {
    let all = match world.lanes_from(home) {
        Lanes::Waiting | Lanes::Absent => return None,
        Lanes::Got(l) => l,
    };
    let lanes: Vec<(Lane, Rc<Town>)> = all
        .into_iter()
        .filter_map(|l| {
            let to = l.to.clone()?;
            (to.map_id != home.map_id && l.len > 0.0).then_some((l, to))
        })
        .collect();
    if lanes.is_empty() {
        return Some(None);
    }
    let mut weights: Vec<(String, f64)> = Vec::new();
    for (l, to) in &lanes {
        let size = pow(max(1.0, f64::from(to.block_count())), 0.7);
        let temple = if res.job == "pilgrim" {
            if world.temple_town(to) == Some(true) {
                6.0
            } else {
                0.2
            }
        } else {
            1.0
        };
        weights.push((l.key.clone(), (temple * size) / (1.0 + l.len / 10000.0)));
    }
    let weights = js_key_order(weights);
    let Some(pick) = pick_weighted(f.rng, &weights).cloned() else { return Some(None) };
    let Some(fi) = lanes.iter().position(|(l, _)| l.key == pick) else { return Some(None) };
    let first_len = lanes[fi].0.len;
    let mut rest: Vec<usize> = (0..lanes.len()).filter(|&i| i != fi && lanes[i].0.len < first_len).collect();
    dfo_js::sort_by(&mut rest, |&a, &b| {
        ({
            let d = lanes[b].0.len - lanes[a].0.len;
            if or(d, 0.0) != 0.0 {
                order(d)
            } else {
                text_order(&lanes[a].0.key, &lanes[b].0.key)
            }
        }) as i8 as f64
    });
    let [s_lo, s_hi] = stay_days(&res.job).unwrap_or([1.0, 1.0]);
    let stay = roll_int(f.rng, s_lo, s_hi);
    let tide_min = ((SEA_TIDE_H[0] + f.rng.next_f64() * (SEA_TIDE_H[1] - SEA_TIDE_H[0])) * 60.0).floor();
    let offset_roll = f.rng.next_f64();
    let cycle_end = (f.start + f.len) * DAY_MIN + DAY_START_MIN;
    for i in std::iter::once(fi).chain(rest) {
        let (l, to) = &lanes[i];
        let cross = (l.len / (max(0.1, mpm) * SEA_PACE_X)).ceil();
        let span = ((2.0 * cross) / DAY_MIN).ceil() + max(1.0, stay) + 1.0;
        let c = if l.far { max(1.0, (span / f.len).ceil()) } else { 1.0 };
        if c > room {
            continue;
        }
        let out_t0 = (f.start + (offset_roll * max(0.0, c * f.len - span)).floor()) * DAY_MIN + tide_min;
        let out_t1 = out_t0 + cross;
        let back_t0 = max(out_t1 + 60.0, ((out_t1 / DAY_MIN).floor() + max(1.0, stay)) * DAY_MIN + tide_min);
        let back_t1 = back_t0 + cross;
        if back_t1 > cycle_end + (c - 1.0) * f.len * DAY_MIN {
            continue;
        }
        let mut trip = Trip::plain(
            res,
            k,
            home,
            to.clone(),
            Rc::new(Way::none()),
            f.pace,
            [out_t0, out_t1, back_t0, back_t1],
            [0.0, 0.0],
        );
        trip.sea = Some(Sea { key: l.key.clone(), len: l.len, cycles: (c > 1.0).then_some(c) });
        return Some(Some(trip));
    }
    Some(None)
}

/// `voyageBlock(res, home, k, world, scale)`: a traveller's block of long passages about cycle `k` (its first cycle,
/// how many it holds).
pub fn voyage_block(res: &Resident, home: &Town, k: f64, world: &dyn TripWorld, scale: f64) -> (f64, f64) {
    let m = if world.long_passages() && home.port && sea_chance(&res.job) > 0.0 {
        max(1.0, ((SEA_VOYAGE_DAYS * scale) / cycle_of(res, 0.0, scale).len).ceil())
    } else {
        1.0
    };
    if m <= 1.0 {
        return (k, 1.0);
    }
    let ph = f64::from(lw_seed(&[f64::from(res.town), res.slot, 0x766f79 as f64])) % m;
    (k - ((((k + ph) % m) + m) % m), m)
}

/// `seaRolled(res, k)`: did a place's cycle roll its passage by sea?
pub fn sea_rolled(res: &Resident, k: f64) -> bool {
    let share = sea_chance(&res.job);
    share > 0.0 && lw_rng(&[f64::from(res.town), res.slot, k, 0x736561 as f64]).next_f64() < share
}

fn deal_of(roster: &Roster) -> (Vec<Resident>, Vec<Resident>) {
    let m = by_slot(roster, "merchant").into_iter().cloned().collect();
    let s = by_slot(roster, "mercenary").into_iter().cloned().collect();
    (m, s)
}

/// `voyageRoom(res, home, k, world, riders, scale)`: the cycles a passage set out on in cycle `k` may take.
pub fn voyage_room(res: &Resident, home: &Town, k: f64, world: &dyn TripWorld, riders: &[Resident], scale: f64) -> f64 {
    let (k0, m) = voyage_block(res, home, k, world, scale);
    if m <= 1.0 || k0 != k {
        return 1.0;
    }
    let roster = world.roster_of(home);
    let mut crew: Vec<Resident> = vec![res.clone()];
    crew.extend(riders.iter().cloned());
    if res.job == "merchant" {
        let (_, sellswords) = deal_of(&roster);
        crew.extend(sellswords.into_iter().filter(|sw| contract_of(sw, &roster).is_some_and(|c| c.slot == res.slot)));
    }
    let doomed = |j: f64| crew.iter().any(|p| world.fated(p, j));
    if doomed(k) {
        return 1.0;
    }
    let mut room = 1.0;
    while room < m && !doomed(k + room) {
        room += 1.0;
    }
    room
}

/// `voyageOver(res, home, k, world, o)`: the long passage a traveller is away on in cycle `k`: `Some(None)` for none.
pub fn voyage_over(
    res: &Resident,
    home: &Rc<Town>,
    k: f64,
    world: &dyn TripWorld,
    book: &mut RoadBook,
) -> Option<Option<Rc<Trip>>> {
    let (k0, m) = voyage_block(res, home, k, world, pace_scale(book.mpm));
    if m <= 1.0 || k0 == k || !sea_rolled(res, k0) {
        return Some(None);
    }
    let roster = world.roster_of(home);
    let place = roster.list.iter().find(|r| r.slot == res.slot).cloned().unwrap_or_else(|| res.clone());
    let Some(holder) = world.holder_of(&place, k0) else { return Some(None) };
    let trip = memo_trip(&holder, home, k0, world, book)?;
    Some(trip.filter(|t| t.sea.as_ref().and_then(|s| s.cycles).is_some_and(|c| c != 0.0 && k < k0 + c)))
}

/// `cyclesAbout(res, home, k, world, scale)`: the cycles whose trips may stand on a day of cycle `k`.
pub fn cycles_about(res: &Resident, home: &Town, k: f64, world: &dyn TripWorld, scale: f64) -> Vec<f64> {
    let mut ks = vec![k - 1.0, k];
    for j in [k, k - 1.0] {
        let (k0, m) = voyage_block(res, home, j, world, scale);
        if m > 1.0 && k0 < k - 1.0 && !ks.contains(&k0) && sea_rolled(res, k0) {
            ks.insert(0, k0);
        }
    }
    ks
}

/// `diveTrip`: an adventurer's trip to a dungeon in reach, its hours inside in place of a stay.
fn dive_trip(
    res: &Resident,
    home: &Rc<Town>,
    k: f64,
    world: &dyn TripWorld,
    f: Frame,
    book: &mut RoadBook,
) -> Option<Option<Trip>> {
    let [r_min, r_max] = DIVE_RANGE_PX;
    let near: Vec<Rc<Town>> =
        world.dungeons_near(home.x(), home.y(), r_max).into_iter().filter(|d| cheb_px(d, home) >= r_min).collect();
    if near.is_empty() {
        return Some(None);
    }
    let dist = |d: &Town| dist_px(d, home);
    let weights =
        js_key_order(near.iter().map(|d| (number_to_string(d.map_id), 1.0 / (1.0 + dist(d) / 4.0))).collect());
    let Some(pick) = pick_weighted(f.rng, &weights).cloned() else { return Some(None) };
    let Some(first) = near.iter().find(|d| number_to_string(d.map_id) == pick).cloned() else { return Some(None) };
    let mut rest: Vec<Rc<Town>> =
        near.iter().filter(|d| !Rc::ptr_eq(d, &first) && dist(d) < dist(&first)).cloned().collect();
    dfo_js::sort_by(&mut rest, |a, b| (order(or(dist(b) - dist(a), a.map_id - b.map_id))) as i8 as f64);
    let inside = roll_int(f.rng, DIVE_MIN[0], DIVE_MIN[1]);
    let depart_h = 6.0 + f.rng.next_f64() * 2.0;
    let offset_roll = f.rng.next_f64();
    for to in std::iter::once(first).chain(rest) {
        let Some(way) = way_between(home, &to, world, book, false)? else { continue };
        let [trim0, trim1] = way_trims(home, Some(&to), &way);
        let walk = max(0.0, way.len - trim0 - trim1) / f.pace;
        let est_days = 2.0 * (walk / ((WALK_TO_H - WALK_FROM_H) * 60.0)).ceil() + (inside / DAY_MIN).ceil() + 1.0;
        if est_days > f.len - 1.0 {
            continue;
        }
        let day_offset = (offset_roll * (f.len - est_days)).floor();
        let out_t0 = (f.start + day_offset) * DAY_MIN + (depart_h * 60.0).floor();
        let out_t1 = when_walked(out_t0, walk);
        let back_t0 = out_t1 + inside;
        let back_t1 = when_walked(back_t0, walk);
        if !(back_t1 <= (f.start + f.len) * DAY_MIN + DAY_START_MIN) {
            continue;
        }
        let mut trip = Trip::plain(res, k, home, to, way, f.pace, [out_t0, out_t1, back_t0, back_t1], [trim0, trim1]);
        trip.dive = Some([out_t1, back_t0]);
        return Some(Some(trip));
    }
    Some(None)
}

/// `memoTrip(res, town, k, world, o)`: a traveller's own trip of a cycle, kept in the book.
pub fn memo_trip(
    res: &Resident,
    town: &Rc<Town>,
    k: f64,
    world: &dyn TripWorld,
    book: &mut RoadBook,
) -> Option<Option<Rc<Trip>>> {
    let key = format!("{}:{}", res.id, number_to_string(k));
    if let Some(t) = book.trips.get(&key) {
        return Some(t.clone());
    }
    let trip = own_trip(res, town, k, world, book)?.map(Rc::new);
    book.trips.insert(key, trip.clone());
    Some(trip)
}

/// `wayBetween(home, to, world, memo, inns)`: the way a trip walks between two towns, kept by the pair (`way:` with its
/// inns, `line:` without): `Some(None)` for no road, `None` while the planner is asked.
pub fn way_between(
    home: &Town,
    to: &Town,
    world: &dyn TripWorld,
    book: &mut RoadBook,
    inns: bool,
) -> Option<Option<Rc<Way>>> {
    let key = format!(
        "{}:{}>{}",
        if inns { "way" } else { "line" },
        number_to_string(home.map_id),
        number_to_string(to.map_id)
    );
    if let Some(w) = book.ways.get(&key) {
        return Some(w.clone());
    }
    let plan = world.route_of(home, to)?;
    let way = plan.filter(|p| p.pixels.len() >= 2).map(|p| {
        let w = way_of(&p, world.dry_at());
        Rc::new(if inns { inns_along(w, &p, world, home, to) } else { w })
    });
    book.ways.insert(key, way.clone());
    Some(way)
}

/// `placeCycle(res, roster, day, scale)`: the cycle a traveller's place lives by (a rider's, its leader's).
pub fn place_cycle(res: &Resident, roster: &Roster, day: f64, scale: f64) -> f64 {
    let m = leader_of(res, roster);
    cycle_of(m.as_ref().unwrap_or(res), day, scale).k
}

/// `setsOut(res, town, k, world, o)`: does the holder of a place set out at all in its cycle `k`?
pub fn sets_out(res: &Resident, town: &Rc<Town>, k: f64, world: &dyn TripWorld, book: &mut RoadBook) -> Option<bool> {
    let mut who = res.clone();
    let roster = world.roster_of(town);
    let leader = leader_of(res, &roster);
    if res.job == "mercenary" || leader.is_some() {
        let Some(m) = leader else { return Some(false) };
        let Some(held) = world.holder_of(&m, k) else { return Some(false) };
        who = held;
    }
    Some(memo_trip(&who, town, k, world, book)?.is_some())
}

/// `townTrips(town, t, world, o)`: the town's parties on the road or away about minute `t`, caravans made and
/// trouble laid; `None` while a way is asked.
pub fn town_trips(town: &Rc<Town>, t: f64, world: &dyn TripWorld, book: &mut RoadBook) -> Option<Vec<Rc<Trip>>> {
    let scale = pace_scale(book.mpm);
    let day = (t / DAY_MIN).floor();
    let roster = world.roster_of(town);
    let key = format!("town:{}:{}", number_to_string(town.map_id), number_to_string(day));
    let cands = match book.days.get(&key) {
        Some(c) => c.clone(),
        None => {
            let mut pending = false;
            let mut cands = Vec::new();
            for res in &roster.list {
                if !trip_chance(&res.job).is_some_and(|c| c > 0.0) {
                    continue;
                }
                let cyc = cycle_of(res, day, scale);
                for k in cycles_about(res, town, cyc.k, world, scale) {
                    let Some(holder) = world.holder_of(res, k) else { continue };
                    match memo_trip(&holder, town, k, world, book) {
                        None => pending = true,
                        Some(Some(trip)) => cands.push(trip),
                        Some(None) => {}
                    }
                }
            }
            if pending {
                return None;
            }
            book.days.insert(key, cands.clone());
            cands
        }
    };
    let trips: Vec<Rc<Trip>> =
        cands.into_iter().filter(|tr| tr.back_t1 > t - DAY_MIN && tr.out_t0 < t + DAY_MIN).collect();
    let made = form_caravans(town, &trips, &roster, scale, world, book)?;
    if !world.has_fate() {
        return Some(made.into_iter().map(Rc::new).collect());
    }
    let mut out = Vec::new();
    for tr in made {
        out.push(Rc::new(world.fate(tr, book)?));
    }
    Some(out)
}

/// `townTripsSteps`: the same trips; the JS's yields between travellers only slice the work over frames.
pub fn town_trips_steps(town: &Rc<Town>, t: f64, world: &dyn TripWorld, book: &mut RoadBook) -> Option<Vec<Rc<Trip>>> {
    town_trips(town, t, world, book)
}

/// The jobs that ride in a merchant's train when they set out with it for the same town.
const JOINS: [&str; 3] = ["pilgrim", "courier", "pedlar"];

/// `formCaravans`'s reading of a town's trips (the places, their holders, their trips through the book).
struct Caravans<'a> {
    town: &'a Town,
    home: Rc<Town>,
    world: &'a dyn TripWorld,
    book: &'a mut RoadBook,
    scale: f64,
    pending: bool,
    merchants: Vec<Resident>,
    sellswords: Vec<Resident>,
    companies: Vec<Company>,
    pilgrims: Vec<Resident>,
}

fn day_of(tr: &Trip) -> f64 {
    (tr.out_t0 / DAY_MIN).floor()
}

impl Caravans<'_> {
    fn held(&self, r: &Resident, k: f64) -> Option<Resident> {
        self.world.holder_of(r, k)
    }

    fn trip_of(&mut self, res: &Resident, k: f64) -> Option<Rc<Trip>> {
        match memo_trip(res, &self.home, k, self.world, self.book) {
            None => {
                self.pending = true;
                None
            }
            Some(t) => t,
        }
    }

    /// A place's own trip of the cycle holding day `d`, through whoever holds it then.
    fn place_trip(&mut self, r: &Resident, d: f64) -> Option<Rc<Trip>> {
        let k = cycle_of(r, d, self.scale).k;
        let h = self.held(r, k)?;
        self.trip_of(&h, k)
    }

    /// The merchant's trip a joiner's rides in.
    fn train_of(&mut self, j: &Trip) -> Option<Rc<Trip>> {
        let d = day_of(j);
        for m in self.merchants.clone() {
            if let Some(mt) = self.place_trip(&m, d) {
                let long = |t: &Trip| t.sea.as_ref().and_then(|s| s.cycles).is_some_and(|c| c != 0.0);
                if mt.to.map_id == j.to.map_id && day_of(&mt) == d && !long(&mt) && !long(j) {
                    return Some(mt);
                }
            }
        }
        None
    }

    /// A merchant's trip's sellswords: its contract's first `want` places, and any whose holder the road takes.
    fn hired_of(&self, tr: &Trip) -> Vec<Resident> {
        let Some(mi) = self.merchants.iter().position(|m| m.slot == tr.leader.slot) else { return Vec::new() };
        let seed =
            lw_seed(&[f64::from(tr.leader.town), tr.leader.slot, f64::from(to_int32(tr.out_t0)), 0x68697265u32 as f64]);
        let want = f64::from(to_int32(SeededRng::new(seed).next_f64() * (HIRE_MAX + 1.0)));
        let k = tr.k;
        let n = self.merchants.len();
        self.sellswords
            .iter()
            .enumerate()
            .filter(|(i, _)| i % n == mi)
            .enumerate()
            .filter_map(|(i, (_, sw))| {
                let h = self.held(sw, k)?;
                ((i as f64) < want || self.world.fated(&h, k)).then_some(h)
            })
            .collect()
    }

    fn members_of(&self, c: &Company, tr: &Trip) -> Vec<Resident> {
        let mut out = vec![tr.leader.clone()];
        out.extend(c.places.iter().skip(1).filter_map(|p| self.held(p, tr.k)));
        out
    }

    /// The merchant's train a company's trip could be hired on.
    fn train_for(&mut self, ct: &Trip) -> Option<Rc<Trip>> {
        if ct.dive.is_some() || ct.sea.is_some() {
            return None;
        }
        let d = day_of(ct);
        for m in self.merchants.clone() {
            if let Some(mt) = self.place_trip(&m, d) {
                if mt.sea.is_none() && mt.to.map_id == ct.to.map_id && day_of(&mt) == d && self.hired_of(&mt).is_empty()
                {
                    return Some(mt);
                }
            }
        }
        None
    }

    /// The merchant's train a company's trip is hired on: one company to a train, the first in the deal's order.
    fn hire_of(&mut self, ct: &Trip) -> Option<Rc<Trip>> {
        let mt = self.train_for(ct)?;
        let d = day_of(ct);
        for c in self.companies.clone() {
            let Some(first) = c.places.first() else { continue };
            let Some(t) = self.place_trip(first, d) else { continue };
            if self.train_for(&t).is_some_and(|x| x.id == mt.id) {
                return (first.slot == ct.leader.slot).then_some(mt);
            }
        }
        None
    }

    /// The band a pilgrim's trip walks in: its members' trips, the leader's first.
    fn band_of(&mut self, pt: &Trip) -> Vec<Rc<Trip>> {
        let d = day_of(pt);
        let mut out = Vec::new();
        for r in self.pilgrims.clone() {
            let Some(t) = self.place_trip(&r, d) else { continue };
            if t.kind == "pilgrim"
                && t.sea.is_none()
                && t.to.map_id == pt.to.map_id
                && day_of(&t) == d
                && self.train_of(&t).is_none()
            {
                out.push(t);
            }
        }
        out
    }
}

/// `formCaravans(town, trips, roster, tripOf, scale, holderOf, fated)`: the caravans of a town's window of trips, each
/// a law of the trips alone. `None` while a trip it reads waits on a way.
pub fn form_caravans(
    town: &Rc<Town>,
    trips: &[Rc<Trip>],
    roster: &Roster,
    scale: f64,
    world: &dyn TripWorld,
    book: &mut RoadBook,
) -> Option<Vec<Trip>> {
    let (merchants, sellswords) = deal_of(roster);
    let mut c = Caravans {
        town,
        home: town.clone(),
        world,
        book,
        scale,
        pending: false,
        merchants,
        sellswords,
        companies: companies_of(roster),
        pilgrims: by_slot(roster, "pilgrim").into_iter().cloned().collect(),
    };
    let mut out: Vec<Trip> = Vec::new();
    for tr in trips {
        match tr.kind.as_str() {
            "merchant" => {
                let hired = c.hired_of(tr);
                let d = day_of(tr);
                let mut joined: Vec<Resident> = Vec::new();
                for r in &roster.list {
                    if !JOINS.contains(&r.job.as_str()) {
                        continue;
                    }
                    let Some(jt) = c.place_trip(r, d) else { continue };
                    if jt.to.map_id == tr.to.map_id
                        && day_of(&jt) == d
                        && c.train_of(&jt).is_some_and(|x| x.id == tr.id)
                    {
                        joined.push(jt.leader.clone());
                    }
                }
                let mut hired_by = None;
                if hired.is_empty() {
                    for co in c.companies.clone() {
                        let Some(first) = co.places.first() else { continue };
                        let Some(ct) = c.place_trip(first, d) else { continue };
                        if c.hire_of(&ct).is_some_and(|x| x.id == tr.id) {
                            joined.extend(c.members_of(&co, &ct));
                            hired_by = Some(co.key.clone());
                            break;
                        }
                    }
                }
                let mut t = (**tr).clone();
                t.party = std::iter::once(tr.leader.clone()).chain(hired).chain(joined).collect();
                if hired_by.is_some() {
                    t.hired_by = hired_by;
                }
                out.push(t);
            }
            "patrol" | "noble" => {
                let mut riders: Vec<&Resident> = roster
                    .list
                    .iter()
                    .filter(|r| {
                        r.slot != tr.leader.slot && leader_of(r, roster).is_some_and(|l| l.slot == tr.leader.slot)
                    })
                    .collect();
                dfo_js::sort_by(&mut riders, |a, b| (order(a.slot - b.slot)) as i8 as f64);
                let mut t = (**tr).clone();
                t.party =
                    std::iter::once(tr.leader.clone()).chain(riders.iter().filter_map(|r| c.held(r, tr.k))).collect();
                out.push(t);
            }
            "adventurer" => {
                let co =
                    c.companies.iter().find(|x| x.places.first().is_some_and(|p| p.slot == tr.leader.slot)).cloned();
                match co {
                    None => out.push((**tr).clone()),
                    Some(co) => {
                        if c.hire_of(tr).is_none() {
                            let named = named_in(&co, c.town.name.as_deref().unwrap_or(""));
                            let mut t = (**tr).clone();
                            t.party = c.members_of(&co, tr);
                            t.company = Some((co.key.clone(), named.name));
                            out.push(t);
                        }
                    }
                }
            }
            "pilgrim" => {
                if c.train_of(tr).is_some() {
                    continue;
                }
                let band = c.band_of(tr);
                if band.len() < 2 {
                    out.push((**tr).clone());
                } else if band[0].id == tr.id {
                    let mut t = (**tr).clone();
                    t.party = band.iter().map(|b| b.leader.clone()).collect();
                    out.push(t);
                }
            }
            kind => {
                if !(JOINS.contains(&kind) && c.train_of(tr).is_some()) {
                    out.push((**tr).clone());
                }
            }
        }
    }
    (!c.pending).then_some(out)
}

/// `placeName(to)`: the name a trip's end goes by in a town's talk (`''` for none and for the wild).
pub fn place_name(to: &Town) -> String {
    if to.map_id < 0.0 {
        String::new()
    } else {
        to.name.clone().unwrap_or_default()
    }
}

/// One item of a town's news of the road.
#[derive(Clone, Debug, PartialEq)]
pub struct RoadNews {
    pub id: String,
    pub enc: String,
    pub kind: String,
    pub who: String,
    pub foe: Option<f64>,
    pub band: Option<String>,
    pub place: String,
    pub t: f64,
    pub dive: bool,
    pub sea: bool,
}

/// `newsOf(trips, t)`: what a town knows of its parties' troubles at minute `t`, newest first.
pub fn news_of(trips: &[Rc<Trip>], t: f64) -> Vec<RoadNews> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for tr in trips {
        let Some(enc) = &tr.enc else { continue };
        if !seen.insert(tr.id.clone()) {
            continue;
        }
        let known = tr.back_t1;
        if !(known <= t && t - known < NEWS_DAYS * DAY_MIN) {
            continue;
        }
        let fell: Vec<&Fallen> = tr.fallen.iter().filter(|f| !f.hand).collect();
        let who = fell.first().map_or(&tr.leader, |f| &f.res);
        out.push(RoadNews {
            id: tr.id.clone(),
            enc: enc.id.clone(),
            kind: if fell.is_empty() { enc.kind.to_string() } else { "fell".into() },
            who: who.name.clone(),
            foe: enc.foes.first().copied(),
            band: enc.band_name.clone(),
            place: place_name(&tr.to),
            t: known,
            dive: tr.dive.is_some(),
            sea: tr.sea.is_some(),
        });
    }
    dfo_js::sort_by(&mut out, |a, b| (order(b.t - a.t)) as i8 as f64);
    out
}

/// Where a party is: `home`, `out`, `stay`, `back` or `sea`; on the road its place, the way it walks, whether it is
/// camped, `s` along its way, a halt (and its fight), and the inn it lodges at.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PartyAt {
    pub phase: &'static str,
    pub x: Option<f64>,
    pub z: Option<f64>,
    pub yaw: Option<f64>,
    pub camp: Option<bool>,
    pub s: Option<f64>,
    pub halt: Option<bool>,
    pub fight: Option<bool>,
    pub inn: Option<Rc<Town>>,
}

fn daylight(m: f64) -> bool {
    let h = (((m % DAY_MIN) + DAY_MIN) % DAY_MIN) / 60.0;
    h >= WALK_FROM_H && h < WALK_TO_H
}

/// `partyAt(trip, t)`: where a party is at minute `t`.
pub fn party_at(trip: &Trip, t: f64) -> PartyAt {
    let way = &*trip.way;
    let (pace, trim0, trim1) = (trip.pace, trip.trim0, trip.trim1);
    let walk = max(0.0, way.len - trim0 - trim1);
    let only = |phase| PartyAt { phase, ..PartyAt::default() };
    if t < trip.out_t0 || t >= trip.back_t1 {
        return only("home");
    }
    if trip.sea.is_some() {
        return only(if t < trip.out_t1 || t >= trip.back_t0 { "sea" } else { "stay" });
    }
    let light = if daylight(trip.out_t0) { trip.out_t0 } else { when_walked(trip.out_t0, 0.0) };
    if t < light {
        return only("home");
    }
    let h = trip.halt.as_ref();
    let placed = |phase: &'static str, s: f64| {
        let p = way_at(way, s);
        PartyAt {
            phase,
            x: Some(p.x),
            z: Some(p.z),
            yaw: Some(if phase == "back" { p.yaw + std::f64::consts::PI } else { p.yaw }),
            camp: Some(!daylight(t)),
            s: Some(s),
            ..PartyAt::default()
        }
    };
    if let Some(h) = h {
        if t >= h.t0 && t < h.t1 {
            return PartyAt { halt: Some(true), fight: Some(t < h.fight_end), ..placed(h.leg, h.s) };
        }
    }
    let walked = |phase: &'static str, leg_t0: f64, s_at: &dyn Fn(f64) -> f64| -> PartyAt {
        let s = s_at(t);
        if way.dry.is_none() && way.inns.is_none() {
            return placed(phase, s);
        }
        let dir = if phase == "out" { 1.0 } else { -1.0 };
        let (lo, hi) = (trim0, way.len - trim1);
        let mut fall = if daylight(leg_t0) { last_dusk(leg_t0) + DAY_MIN } else { leg_t0 };
        if t < fall {
            return placed(phase, s);
        }
        let mut at = s_at(fall);
        let mut camp = night_stop(way, at, dir, lo, hi);
        let held = |a: f64, b: f64| match h {
            Some(h) if h.leg == phase => max(0.0, min(b, h.t1) - max(a, h.t0)),
            _ => 0.0,
        };
        let mut next = last_dusk(fall) + DAY_MIN;
        while next <= t {
            let gone = next - fall - held(fall, next);
            let on = if pace * gone >= (camp - at).abs() { camp } else { at + dir * pace * gone };
            let w = s_at(next);
            at = if dir * (w - on) >= 0.0 { w } else { on };
            fall = next;
            camp = night_stop(way, at, dir, lo, hi);
            next += DAY_MIN;
        }
        let gone = t - fall - held(fall, t);
        let reached = pace * gone >= (camp - at).abs();
        let there = if reached { camp } else { at + dir * pace * gone };
        if daylight(t) && dir * (s - there) >= 0.0 {
            return PartyAt { camp: Some(false), ..placed(phase, s) };
        }
        let inn = if reached { way.inns.iter().flatten().find(|i| i.s == camp).map(|i| i.town.clone()) } else { None };
        PartyAt { camp: Some(reached), inn, ..placed(phase, there) }
    };
    if let Some(h) = h {
        if trip.turned && t >= h.t1 {
            return walked("back", h.t1, &|m| max(trim0, h.s - min(h.s - trim0, pace * walked_minutes(h.t1, m))));
        }
    }
    let lag = |leg: &str, m: f64| match h {
        Some(h) if h.leg == leg && m >= h.t0 => {
            max(0.0, pace * walked_minutes(h.t0, h.t1) - HALT_CATCH_UP * pace * walked_minutes(h.t1, m))
        }
        _ => 0.0,
    };
    let s_out = |m: f64| max(trim0, trim0 + min(walk, pace * walked_minutes(trip.out_t0, m)) - lag("out", m));
    if t < trip.out_t1 {
        return walked("out", light, &s_out);
    }
    if t < trip.back_t0 && trip.wild.is_some() {
        let end = way.len - trim1;
        let s1 = match h {
            Some(h) if h.leg == "out" && h.t1 >= trip.out_t1 => h.s,
            _ => s_out(trip.out_t1),
        };
        let on = |m: f64| {
            if m < trip.out_t1 {
                s_out(m)
            } else {
                min(end, s1 + (1.0 + HALT_CATCH_UP) * pace * walked_minutes(trip.out_t1, m))
            }
        };
        if end - s1 > 1.0 && on(t) < end {
            return walked("out", light, &on);
        }
    }
    if t < trip.back_t0 {
        return if trip.wild.is_some() {
            PartyAt { camp: Some(true), ..placed("out", way.len - trim1) }
        } else {
            only("stay")
        };
    }
    walked("back", trip.back_t0, &|m| {
        min(way.len - trim1, way.len - trim1 - min(walk, pace * walked_minutes(trip.back_t0, m)) + lag("back", m))
    })
}

/// `handsOn(trip, handOf)`: each member a hand took before the trip was done, gone from that minute.
pub fn hands_on(trip: &Trip, hand_of: &dyn Fn(&Resident) -> Option<f64>) -> Trip {
    let mut out = trip.clone();
    for m in &trip.party {
        if let Some(t) = hand_of(m) {
            if t < trip.back_t1 {
                out.fallen.push(Fallen { res: m.clone(), t, s: 0.0, inside: false, hand: true, at_sea: false });
            }
        }
    }
    out
}

/// `membersAt(trip, t)`: the party less the fallen by then.
pub fn members_at(trip: &Trip, t: f64) -> Vec<Resident> {
    trip.party.iter().filter(|m| !trip.fallen.iter().any(|f| f.res.id == m.id && f.t <= t)).cloned().collect()
}

/// `leavingYaw(trip)`: the way a trip leaves its home toward.
pub fn leaving_yaw(trip: &Trip) -> f64 {
    way_at(&trip.way, trip.trim0 + 1.0).yaw
}

/// `arrivingYaw(trip)`: the way a trip comes into the town it goes to from.
pub fn arriving_yaw(trip: &Trip) -> f64 {
    way_at(&trip.way, trip.way.len - trip.trim1 - 1.0).yaw + std::f64::consts::PI
}

/// A home town's away window for a resident.
#[derive(Clone, Debug, PartialEq)]
pub struct Away {
    pub t0: f64,
    pub t1: f64,
    pub yaw: f64,
    pub armed: bool,
    pub dock: bool,
}

/// `awayOf(res, trips)`: a resident's away windows, the earliest first.
pub fn away_of(res: &Resident, trips: &[Rc<Trip>]) -> Vec<Away> {
    let mut out = Vec::new();
    for tr in trips {
        if !tr.party.iter().any(|p| p.id == res.id) {
            continue;
        }
        let fell = tr.fallen.iter().any(|f| f.res.id == res.id);
        let t0 = if tr.sea.is_some() { tr.out_t0 } else { when_walked(tr.out_t0, 0.0) };
        out.push(Away {
            t0,
            t1: if fell { f64::INFINITY } else { tr.back_t1 },
            yaw: leaving_yaw(tr),
            armed: res.cls.is_some(),
            dock: tr.sea.is_some(),
        });
    }
    dfo_js::sort_by(&mut out, |a, b| (order(a.t0 - b.t0)) as i8 as f64);
    out
}

/// A visitor or an inn's guest: who, their trip, in and out, the way they come in, and whether by the dock.
#[derive(Clone, Debug)]
pub struct Visitor {
    pub res: Resident,
    pub trip: Rc<Trip>,
    pub in_t: f64,
    pub out_t: f64,
    pub yaw: f64,
    pub dock: bool,
}

/// `visitorsOf(town, day, world, o)`: the parties staying in a town on `day`.
pub fn visitors_of(town: &Town, day: f64, world: &dyn TripWorld, book: &mut RoadBook) -> Option<Vec<Visitor>> {
    if world.waiting(town) {
        return None;
    }
    let d0 = day * DAY_MIN + DAY_START_MIN;
    let d1 = d0 + DAY_MIN;
    let mut out = Vec::new();
    let mut pending = false;
    let mut homes = world.towns_near(town.x(), town.y(), TRIP_REACH_PX);
    let lanes = if town.port { world.lanes_from(town) } else { Lanes::Got(Vec::new()) };
    if matches!(lanes, Lanes::Absent | Lanes::Waiting) {
        pending = true;
    }
    if let Lanes::Got(lanes) = lanes {
        for l in lanes {
            if let Some(to) = l.to {
                if !homes.iter().any(|h| h.map_id == to.map_id) {
                    homes.push(to);
                }
            }
        }
    }
    for from in homes {
        if from.map_id == town.map_id {
            continue;
        }
        let Some(trips) = town_trips(&from, d0 + DAY_MIN / 2.0, world, book) else {
            pending = true;
            continue;
        };
        for tr in trips {
            if tr.to.map_id != town.map_id || tr.turned || !(tr.out_t1 < d1 && tr.back_t0 > d0) {
                continue;
            }
            for res in members_at(&tr, tr.out_t1) {
                out.push(Visitor {
                    res,
                    trip: tr.clone(),
                    in_t: tr.out_t1,
                    out_t: tr.back_t0,
                    yaw: arriving_yaw(&tr),
                    dock: tr.sea.is_some(),
                });
            }
        }
    }
    (!pending).then_some(out)
}

/// The first whole minute in (`a`, `b`] at which `ok` holds.
fn first_minute(a: f64, b: f64, ok: &dyn Fn(f64) -> bool) -> f64 {
    let (mut lo, mut hi) = (a.floor(), b.ceil());
    while hi - lo > 1.0 {
        let m = ((lo + hi) / 2.0).floor();
        if ok(m) {
            hi = m;
        } else {
            lo = m;
        }
    }
    hi
}

/// `innGuestsOf(inn, day, world, o)`: the parties lodged at a roadside inn the night before `day` or its own night.
pub fn inn_guests_of(inn: &Town, day: f64, world: &dyn TripWorld, book: &mut RoadBook) -> Option<Vec<Visitor>> {
    if world.waiting(inn) {
        return None;
    }
    let d0 = day * DAY_MIN + DAY_START_MIN;
    let d1 = d0 + DAY_MIN;
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let mut pending = false;
    for from in world.towns_near(inn.x(), inn.y(), TRIP_REACH_PX) {
        for d in [day - 1.0, day] {
            let Some(trips) = town_trips(&from, d * DAY_MIN + 23.0 * 60.0, world, book) else {
                pending = true;
                break;
            };
            let dusk = d * DAY_MIN + WALK_TO_H * 60.0;
            let dawn = (d + 1.0) * DAY_MIN + WALK_FROM_H * 60.0;
            for tr in trips {
                let lodged = |m: f64| party_at(&tr, m).inn.is_some_and(|i| i.map_id == inn.map_id);
                if tr.sea.is_some()
                    || !(tr.out_t0 < dawn && tr.back_t1 > dusk)
                    || !tr.way.inns.iter().flatten().any(|i| i.town.map_id == inn.map_id)
                {
                    continue;
                }
                let mut at = None;
                let mut in_t = -1.0;
                let mut m = dusk;
                while m < dawn {
                    let p = party_at(&tr, m);
                    if p.inn.as_ref().is_some_and(|i| i.map_id == inn.map_id) {
                        in_t = if m > dusk { first_minute(m - 15.0, m, &lodged) } else { m };
                        at = Some(p);
                        break;
                    }
                    let night_halt = tr.halt.as_ref().is_some_and(|h| h.t0 > m && h.t0 < dawn);
                    if p.camp == Some(true) && p.halt != Some(true) && !night_halt {
                        break;
                    }
                    m += 15.0;
                }
                let Some(at) = at else { continue };
                let mut out_t = dawn;
                while out_t < tr.back_t1 && out_t < dawn + DAY_MIN && lodged(out_t) {
                    out_t += 15.0;
                }
                if out_t > dawn {
                    out_t = first_minute(out_t - 15.0, out_t, &|x| !lodged(x));
                }
                if !(in_t < d1 && out_t > d0) {
                    continue;
                }
                let yaw = at.yaw.unwrap_or(0.0) + std::f64::consts::PI;
                for res in members_at(&tr, in_t) {
                    if !seen.insert(res.id.clone()) {
                        continue;
                    }
                    out.push(Visitor { res, trip: tr.clone(), in_t, out_t, yaw, dock: false });
                }
            }
        }
    }
    (!pending).then_some(out)
}

/// `patrolCover(trip, world, o)`: does a patrol's round from or to either end of the trip walk within
/// `PATROL_COVER_DAYS` before it set out or while it walks? `None` while a round it needs waits and none covers it.
pub fn patrol_cover(trip: &Trip, world: &dyn TripWorld, book: &mut RoadBook) -> Option<bool> {
    if trip.to.map_id < 0.0 {
        return Some(false);
    }
    let ends = [trip.from.map_id, trip.to.map_id];
    let lo = trip.out_t0 - PATROL_COVER_DAYS * DAY_MIN;
    let hi = trip.back_t1;
    let scale = pace_scale(book.mpm);
    let reach = 12.0;
    let mut asked: Vec<f64> = Vec::new();
    let mut pending = false;
    for end in [&trip.from, &trip.to] {
        for town in world.towns_near(end.x(), end.y(), reach) {
            if asked.contains(&town.map_id) {
                continue;
            }
            asked.push(town.map_id);
            if town.kind != Some(0.0) || f64::from(town.block_count()) < CITY_COURT_BLOCKS {
                continue;
            }
            let roster = world.roster_of(&town);
            let Some(first) =
                roster.list.iter().find(|r| r.job == "patrol" && leader_of(r, &roster).is_none()).cloned()
            else {
                continue;
            };
            let k1 = cycle_of(&first, (hi / DAY_MIN).floor(), scale).k;
            let mut kk = cycle_of(&first, (lo / DAY_MIN).floor(), scale).k - 1.0;
            while kk <= k1 {
                let pt = match world.holder_of(&first, kk) {
                    Some(holder) => memo_trip(&holder, &town, kk, world, book),
                    None => Some(None),
                };
                match pt {
                    None => pending = true,
                    Some(Some(pt)) => {
                        if pt.out_t0 < hi
                            && pt.back_t1 > lo
                            && (ends.contains(&pt.from.map_id) || ends.contains(&pt.to.map_id))
                        {
                            return Some(true);
                        }
                    }
                    Some(None) => {}
                }
                kk += 1.0;
            }
        }
    }
    (!pending).then_some(false)
}

/// A party on the road near a pixel.
#[derive(Clone, Debug)]
pub struct PartyNear {
    pub trip: Rc<Trip>,
    pub at: PartyAt,
}

/// `partiesNear(px, py, t, world, o, rPx)`: the parties on the road within `r_px` of a pixel, and whether any town's
/// trips wait on a way.
pub fn parties_near(
    px: f64,
    py: f64,
    t: f64,
    world: &dyn TripWorld,
    book: &mut RoadBook,
    r_px: f64,
) -> (Vec<PartyNear>, bool) {
    let mut parties = Vec::new();
    let mut pending = false;
    for town in world.towns_near(px, py, r_px + TRIP_REACH_PX) {
        match parties_of_town(&town, px, py, t, world, book, r_px) {
            None => pending = true,
            Some(got) => parties.extend(got),
        }
    }
    (parties, pending)
}

fn pixel_of(x: f64, z: f64) -> (f64, f64) {
    ((x / NATIVE_PIXEL).floor(), 499.0 - (z / NATIVE_PIXEL).floor())
}

/// `partiesOfTown(town, px, py, t, world, o, rPx)`: one town's share of `partiesNear`.
pub fn parties_of_town(
    town: &Rc<Town>,
    px: f64,
    py: f64,
    t: f64,
    world: &dyn TripWorld,
    book: &mut RoadBook,
    r_px: f64,
) -> Option<Vec<PartyNear>> {
    let trips = town_trips(town, t, world, book)?;
    let mut out = Vec::new();
    for trip in trips {
        let at = party_at(&trip, t);
        if at.phase != "out" && at.phase != "back" {
            continue;
        }
        let (ppx, ppy) = pixel_of(at.x.unwrap_or(f64::NAN), at.z.unwrap_or(f64::NAN));
        if max((ppx - px).abs(), (ppy - py).abs()) <= r_px {
            out.push(PartyNear { trip, at });
        }
    }
    Some(out)
}

/// One of the fallen lying on the road, or in the deep.
#[derive(Clone, Debug)]
pub struct Remains {
    pub key: String,
    pub res: Resident,
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
    pub t: f64,
    pub trip: Rc<Trip>,
}

/// `remainsNear(px, py, t, world, o, rPx)`: the road's dead near a pixel at minute `t`.
pub fn remains_near(
    px: f64,
    py: f64,
    t: f64,
    world: &dyn TripWorld,
    book: &mut RoadBook,
    r_px: f64,
) -> (Vec<Remains>, bool) {
    let mut out = Vec::new();
    let mut pending = false;
    for town in world.towns_near(px, py, r_px + TRIP_REACH_PX) {
        match remains_of_town(&town, px, py, t, world, book, r_px) {
            None => pending = true,
            Some(got) => out.extend(got),
        }
    }
    (out, pending)
}

/// `remainsOfTown(town, px, py, t, world, o, rPx)`: one town's share of `remainsNear`.
pub fn remains_of_town(
    town: &Rc<Town>,
    px: f64,
    py: f64,
    t: f64,
    world: &dyn TripWorld,
    book: &mut RoadBook,
    r_px: f64,
) -> Option<Vec<Remains>> {
    let trips = town_trips(town, t, world, book)?;
    let mut out = Vec::new();
    for trip in trips {
        let fell: Vec<&Fallen> = trip.fallen.iter().filter(|f| !f.hand).collect();
        let n = fell.len() as f64;
        for (i, f) in fell.iter().enumerate() {
            if f.inside || f.at_sea || !(f.t <= t && t < f.t + REMAINS_MIN) {
                continue;
            }
            let p = way_at(&trip.way, f.s);
            let (ppx, ppy) = pixel_of(p.x, p.z);
            if max((ppx - px).abs(), (ppy - py).abs()) > r_px {
                continue;
            }
            let side = (i as f64 - (n - 1.0) / 2.0) * 60.0;
            out.push(Remains {
                key: format!("rem:{}", f.res.id),
                res: f.res.clone(),
                x: p.x + cos(p.yaw) * side,
                z: p.z - sin(p.yaw) * side,
                yaw: p.yaw,
                t: f.t,
                trip: trip.clone(),
            });
        }
    }
    Some(out)
}

/// `fallenIn(dungeon, t, world, o)`: the dead of the dives into a dungeon lying there at minute `t`, the oldest first.
pub fn fallen_in(dungeon: &Town, t: f64, world: &dyn TripWorld, book: &mut RoadBook) -> (Vec<Remains>, bool) {
    if world.waiting(dungeon) {
        return (Vec::new(), true);
    }
    let mut found: Vec<Remains> = Vec::new();
    let mut pending = false;
    for town in world.towns_near(dungeon.x(), dungeon.y(), TRIP_REACH_PX) {
        let mut back = 0.0;
        while back * DAY_MIN <= DEEP_REMAINS_MIN + DAY_MIN {
            let Some(trips) = town_trips(&town, t - back * DAY_MIN, world, book) else {
                pending = true;
                break;
            };
            for trip in trips {
                if trip.dive.is_none() || trip.to.map_id != dungeon.map_id {
                    continue;
                }
                for f in &trip.fallen {
                    if !f.inside || f.hand || !(f.t <= t && t < f.t + DEEP_REMAINS_MIN) {
                        continue;
                    }
                    let key = format!("deep:{}:{}", f.res.id, trip.id);
                    if !found.iter().any(|r| r.key == key) {
                        found.push(Remains {
                            key,
                            res: f.res.clone(),
                            x: 0.0,
                            z: 0.0,
                            yaw: 0.0,
                            t: f.t,
                            trip: trip.clone(),
                        });
                    }
                }
            }
            back += 1.0;
        }
    }
    dfo_js::sort_by(&mut found, |a, b| {
        ({
            let d = a.t - b.t;
            if or(d, 0.0) != 0.0 {
                order(d)
            } else {
                text_order(&a.key, &b.key)
            }
        }) as i8 as f64
    });
    (found, pending)
}

/// A diving party and its members now.
#[derive(Clone, Debug)]
pub struct Divers {
    pub trip: Rc<Trip>,
    pub members: Vec<Resident>,
}

/// `diversAt(dungeon, t, world, o)`: the parties inside a dungeon at minute `t`.
pub fn divers_at(dungeon: &Town, t: f64, world: &dyn TripWorld, book: &mut RoadBook) -> (Vec<Divers>, bool) {
    if world.waiting(dungeon) {
        return (Vec::new(), true);
    }
    let mut out = Vec::new();
    let mut pending = false;
    for town in world.towns_near(dungeon.x(), dungeon.y(), TRIP_REACH_PX) {
        let Some(trips) = town_trips(&town, t, world, book) else {
            pending = true;
            continue;
        };
        for trip in trips {
            let Some([d0, _]) = trip.dive else { continue };
            if trip.to.map_id != dungeon.map_id || !(d0 <= t && t < trip.back_t0) {
                continue;
            }
            let members = members_at(&trip, t);
            if !members.is_empty() {
                out.push(Divers { trip, members });
            }
        }
    }
    (out, pending)
}

/// `divesIn(dungeon, t0, t1, world, o)`: the dives whose hours inside touch `t0`..`t1`, each once, the oldest first.
pub fn dives_in(dungeon: &Town, t0: f64, t1: f64, world: &dyn TripWorld, book: &mut RoadBook) -> (Vec<Rc<Trip>>, bool) {
    if world.waiting(dungeon) {
        return (Vec::new(), true);
    }
    let mut found: Vec<Rc<Trip>> = Vec::new();
    let mut pending = false;
    for town in world.towns_near(dungeon.x(), dungeon.y(), TRIP_REACH_PX) {
        let mut back = 0.0;
        while t1 - back * DAY_MIN >= t0 - DAY_MIN {
            let Some(trips) = town_trips(&town, t1 - back * DAY_MIN, world, book) else {
                pending = true;
                break;
            };
            for trip in trips {
                let Some([a, b]) = trip.dive else { continue };
                if trip.to.map_id != dungeon.map_id || !(a < t1 && b > t0) || found.iter().any(|f| f.id == trip.id) {
                    continue;
                }
                if trip.turned {
                    continue;
                }
                found.push(trip);
            }
            back += 1.0;
        }
    }
    dfo_js::sort_by(&mut found, |a, b| {
        ({
            let d = a.dive.map_or(f64::NAN, |d| d[0]) - b.dive.map_or(f64::NAN, |d| d[0]);
            if or(d, 0.0) != 0.0 {
                order(d)
            } else {
                text_order(&a.id, &b.id)
            }
        }) as i8 as f64
    });
    (found, pending)
}
