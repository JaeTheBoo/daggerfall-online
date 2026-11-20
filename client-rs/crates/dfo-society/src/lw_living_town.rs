//! The living town (`src/systems/livingWorld/livingTown.js`): the residents on the street. Every resident has their
//! day (`lw_day_plan`); four times a second the town reads each one's entry at the clock's minute, and those outdoors
//! within `LIVING_RANGE` of the player are wanted on the street, the nearest first, to the street's cap. A walk is the
//! grid's path walked at the day's pace; a stay at a spot is a place about it, in a circle with the others met there
//! or a place of their own. The town also answers who is inside a building, who lodges at a tavern, a gate's halts,
//! the patrons' errands and what the town says (`lw_living_talk`).
//!
//! The scene is the host's: the town takes the player's feet and the camera in, and gives each body's placement out
//! (`Row::body`). Everything the JS host hands the town comes through [`LivingHost`].
//!
//! This file keeps the town's state, its plans and its people; `lw_living_street` lays the street each frame and
//! `lw_living_talk` holds its words and deeds.

use crate::lw_census::{
    is_home, quarter_census, town_census, watch_shift_size, CensusWorld, LwBuilding, LwTown, Resident,
};
use crate::lw_day_plan::{
    day_plan, walk_minutes, Away, Errand, PlanOptions, DAY_MIN, DAY_START_MIN, GUILD_DAY_OFFSETS, OUTDOOR,
};
use crate::lw_keepsake::CarriedItem;
use crate::lw_lives::place_key_of;
use crate::lw_meetups::{Circle, StandKeep, ALONE_FAR_M};
use crate::lw_patrons::{patron_of, patron_visits, Told, PATRON_DELAY_DAYS};
use crate::lw_places::{
    exit_toward, harbour_dock, street_geometry, town_places, Door, Nav, PlaceBuilding, Places, PlacesOptions, Spot,
    SpotId, Street, STAND_REACH_M,
};
use crate::lw_relations_full::RelationsFull;
use crate::lw_seed::{lw_seed, text_seed};
use crate::lw_stir::{gate_word, Incident};
use crate::lw_town_paths::{NavGrid, PathBook};
use crate::town_js::{hypot, u32_of};
use crate::town_tables::{building as bt, NAV_CELL};
use dfo_sheet::js::{max, min, number_to_string};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// A resident as the town holds them: one object for one person, so the street can tell "the same one" as the JS
/// does (a holder made again is another).
pub type Res = Rc<Resident>;
/// A spot's id in the town's own list of every spot it plans over (its own places and each quarter's).
pub type Gid = usize;

// ─── THE OUTSIDE LAWS IT READS ──────────────────────────────────────────────────────────────────────────────────────

/// mobilePerson.js `PERSON_MOVE_SPEED`: a walker's pace (m/s).
pub const PERSON_MOVE_SPEED: f64 = 1.3;
/// townPopulation.js: DFU's recycle distance, its visible pop range and its people per 16 blocks.
pub const POP_RECYCLE_DISTANCE: f64 = 150.0;
pub const POP_VISIBLE_RANGE: f64 = 120.0;
pub const POP_PER_16_BLOCKS: f64 = 24.0;
/// capitalLane.js `CAPITAL_LANE`.
pub const CAPITAL_LANE: u32 = 0x341;

/// townPopulation.js `maxPopulationFor(totalBlocks)`.
pub fn max_population_for(blocks: f64) -> f64 {
    max(1.0, min(4.0, (blocks / 16.0).floor())) * POP_PER_16_BLOCKS
}

/// townPopulation.js `popAllowChange(dx, dz, viewYaw)`: a body may come on or go only beyond the visible range or
/// behind the player.
pub fn pop_allow_change(dx: f64, dz: f64, view_yaw: f64) -> bool {
    hypot(dx, dz) > POP_VISIBLE_RANGE
        || !(dx * crate::town_js::sin(view_yaw) + dz * crate::town_js::cos(view_yaw) > 0.0)
}

/// capitalLane.js `isCapitalPlaceId(id)`: a capital's slice.
pub fn is_capital_place_id(id: f64) -> bool {
    let u = u32_of(id);
    ((u >> 20) & 0xfff) == CAPITAL_LANE && (u & 0x80000) != 0
}

/// guildFactions.js `DIVINES`: each god by its temple's faction.
pub const DIVINES: [(&str, f64); 8] = [
    ("Akatosh", 26.0),
    ("Arkay", 21.0),
    ("Dibella", 29.0),
    ("Julianos", 27.0),
    ("Kynareth", 35.0),
    ("Mara", 24.0),
    ("Stendarr", 33.0),
    ("Zenithar", 22.0),
];

/// A temple's god by its faction.
pub fn god_of(faction: f64) -> Option<&'static str> {
    DIVINES.iter().find(|(_, f)| *f == faction).map(|(g, _)| *g)
}

// ─── ITS OWN LAWS ───────────────────────────────────────────────────────────────────────────────────────────────────

/// A visiting crew's day is planned again only when its arrival moved this far (the clock's minutes).
pub const CREW_REPLAN_MIN: f64 = 5.0;
/// The census read this often (real seconds).
pub const LIVING_TICK_S: f64 = 0.25;
/// How far a resident is stood from the player (m).
pub const LIVING_RANGE: f64 = POP_RECYCLE_DISTANCE;
/// A great town's street: so many a block, to so many.
pub const STREET_PER_BLOCK: f64 = 3.0;
pub const STREET_MAX: f64 = 160.0;
pub const PATHS_PER_FRAME: f64 = 4.0;
pub const WALK_FAST: f64 = 1.6;
pub const CATCH_UP: f64 = 0.35;
pub const SNAP_M: f64 = 30.0;
pub const RUN_MIN_M: f64 = 4.0;
pub const JOIN_M: f64 = 4.0;
pub const JOIN_SPAN_M: f64 = 30.0;
pub const DOOR_POP_MIN: f64 = 2.0;
pub const PANIC_M: f64 = 10.0;
pub const FLEE_SPEED: f64 = PERSON_MOVE_SPEED * 2.0;
pub const FLEE_WARY_M: f64 = PANIC_M * 2.0;
pub const FLEE_HOLD_S: f64 = 4.0;
pub const FLEE_FAR_M: f64 = 20.0;
pub const PAIR_SIDE_M: f64 = 0.9;
pub const PAIR_BEHIND_M: f64 = 1.2;
pub const GREET_RANGE: f64 = 3.2;
pub const LINE_RANGE: f64 = 24.0;
pub const GREET_REST_MIN: f64 = 90.0;
pub const ARRIVAL_JUMP_MIN: f64 = 15.0;
pub const ARRIVAL_STEP_M: f64 = 40.0;
pub const ARRIVAL_PATHS_PER_FRAME: f64 = 32.0;
pub const PATH_CELLS: f64 = 8000.0;
pub const ARRIVAL_PATH_CELLS: f64 = 24000.0;
pub const ARRIVAL_SHOW_S: f64 = 1.5;
pub const CENSUS_PATHS: f64 = 4.0;
pub const WALK_STRAY_M: f64 = 48.0;
pub const FILE_MIN: f64 = 0.25;
pub const FILE_M: f64 = 1.2;
pub const DODGE_AHEAD_M: f64 = 2.4;
pub const DODGE_SIDES: [f64; 7] = [0.0, 0.45, -0.45, 0.9, -0.9, 1.35, -1.35];
pub const DODGE_SPEED: f64 = 1.0;
pub const DODGE_SETTLE_M: f64 = 0.6;
pub(crate) const SPACE_EPS: f64 = 1e-6;
pub const TALK_PULL_M: f64 = ALONE_FAR_M;
pub const GREET_S: f64 = 3.4;
pub const LINE_HEAD_M: f64 = 2.1;
pub const LIVING_REFUSAL: &str = "{a} turns away from you.";
pub const WITNESS_M: f64 = LINE_RANGE;
pub const DEED_KNOWN_MIN: f64 = 60.0;
/// The path book's walks kept (townPaths.js's default).
const PATHS_KEPT: usize = 768;

/// `livingStreetCap(blocks)`: the most a town stands on its street.
pub fn living_street_cap(blocks: f64) -> f64 {
    if blocks < crate::lw_census::CROWD_FROM_BLOCKS {
        return max_population_for(blocks);
    }
    let b = f64::from(dfo_sheet::js::to_int32(blocks));
    max(max_population_for(blocks), min(STREET_MAX, STREET_PER_BLOCK * max(1.0, b)))
}

/// AUDIT LEGACY II B2: whose household a resident is of - their own (`household`, the host's word for one living
/// here beyond the census) else their census house; none for none.
pub fn household_key_of(res: &Resident, household: Option<String>) -> Option<String> {
    household.or_else(|| res.home.map(|h| format!("H{}", number_to_string(h))))
}

// ─── WHAT THE HOST HANDS IN ─────────────────────────────────────────────────────────────────────────────────────────

/// A traveller's window away on the roads: out by the exit facing `yaw`, `armed` geared at home, `dock` by sea.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AwayWin {
    pub t0: f64,
    pub t1: f64,
    pub yaw: f64,
    pub armed: bool,
    pub dock: bool,
}

/// A visitor's trip: the town it came from and the party it came with.
#[derive(Clone, Debug, Default)]
pub struct TripWord {
    pub from_name: Option<String>,
    pub party: Vec<Res>,
}

/// A party of another town staying here: in from `in_t` to `out_t` by the exit facing `yaw` (`dock`: off a ship).
#[derive(Clone, Debug)]
pub struct VisitorWord {
    pub res: Res,
    pub in_t: f64,
    pub out_t: f64,
    pub yaw: f64,
    pub trip: Option<TripWord>,
    pub dock: bool,
}

/// The roads' word on the town for a day (`tripsOf`): who of it is away when, who of elsewhere stays here, who
/// holds each traveller's place, the town's news of the road and the towns its talk names.
#[derive(Clone, Debug, Default)]
pub struct RoadsWord {
    pub away: HashMap<String, Vec<AwayWin>>,
    pub visitors: Vec<VisitorWord>,
    pub holders: Option<HashMap<String, Option<Res>>>,
    pub news: Option<Vec<Value>>,
    pub places: Option<Vec<String>>,
}

/// A hand of a packet lying here, ashore from `in_t` to `out_t`; `berth` its lane's key and place.
#[derive(Clone, Debug)]
pub struct CrewHand {
    pub res: Res,
    pub in_t: f64,
    pub out_t: f64,
    pub berth: Option<(String, f64)>,
}

/// A guild's chapter here as the chapter sheet says it now.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chapter {
    pub band: Option<String>,
    pub name: String,
    pub event: Option<String>,
    pub shut: bool,
}

/// The patrons' word: its version, the sales told and the public traders' doors.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PatronsWord {
    pub v: f64,
    pub told: Vec<Told>,
    pub traders: Vec<f64>,
}

/// A class sprite's look once its art is in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArmLook {
    pub mobile_type: i32,
    pub archive: i32,
}

/// A still picture's art once loaded.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlatLook {
    pub archive: i32,
    pub record: i32,
    pub frame_count: f64,
}

/// A town as a deed's news is told in it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DeedTown {
    pub map_id: f64,
    pub region: Option<f64>,
    pub area: Option<f64>,
}

/// What the scene and the world hand the town (livingTown.js's `o`). Every hook has the JS's "not given" as its
/// default.
pub trait LivingHost {
    /// The sky's minute.
    fn clock(&self) -> f64;
    /// The clock's minutes a real second now (a journey's scale in it).
    fn rate(&self) -> f64;
    /// The ground under a body (the walker's `groundY`).
    fn ground_y(&self, _x: f64, _z: f64) -> f64 {
        0.0
    }
    fn suppress_spawns(&self) -> bool {
        false
    }
    fn relations(&self) -> Option<&RelationsFull> {
        None
    }
    fn relations_mut(&mut self) -> Option<&mut RelationsFull> {
        None
    }
    fn player_name(&self) -> Option<String> {
        None
    }
    fn weather(&self) -> Option<String> {
        None
    }
    /// The visits whose word is carried in on a roads' day (none while it is worked).
    fn carried_of(&self, _day: f64) -> Option<Vec<crate::lw_carried::Visit>> {
        None
    }
    /// Whether the town reads the roads at all (`tripsOf` given).
    fn has_trips(&self) -> bool {
        false
    }
    /// The roads' word for a day; none while its ways are still being asked.
    fn trips_of(&mut self, _day: f64) -> Option<RoadsWord> {
        None
    }
    /// A resident's class sprite (`cls` the class asked) once its art is in.
    fn arm_of(&self, _res: &Resident, _cls: i32) -> Option<ArmLook> {
        None
    }
    fn flat_of(&self, _archive: i32, _record: i32) -> Option<FlatLook> {
        None
    }
    /// Where one of its sailors is: "home", "sea" or "abroad".
    fn ashore(&self, _res: &Resident) -> Option<&'static str> {
        None
    }
    fn crews(&self) -> Vec<CrewHand> {
        Vec::new()
    }
    fn harbour(&self) -> Option<(f64, f64)> {
        None
    }
    /// Who holds a townsperson's place on a day: outer none when the host keeps no lives.
    fn holder_of(&self, _res: &Resident, _day: f64) -> Option<Option<Res>> {
        None
    }
    fn dead_at(&self, _res: &Resident, _t: f64) -> bool {
        false
    }
    fn slay(&mut self, _res: &Resident, _t: f64, _seen: bool) {}
    fn killed(&mut self, _res: &Resident, _t: f64) {}
    /// A clear line between two points of the location's frame (none given: always).
    fn sees(&self, _from: [f64; 3], _to: [f64; 3]) -> bool {
        true
    }
    /// The player's standing with a region's law: its number and whether its watch knows them.
    fn legal_standing(&self, _region: Option<f64>) -> Option<(f64, bool)> {
        None
    }
    fn keepsakes(&self) -> Vec<CarriedItem> {
        Vec::new()
    }
    fn take_keepsake(&mut self, _index: usize) {}
    /// Those living here beyond the census: the same list (one `Rc`) while nothing about them changed.
    fn extra_people(&self, _day: f64) -> Option<Rc<Vec<Res>>> {
        None
    }
    /// The household one beyond the census is of.
    fn household_of(&self, _res: &Resident) -> Option<String> {
        None
    }
    fn family_news(&self, _t: f64) -> Vec<Value> {
        Vec::new()
    }
    /// Whether a chapter sheet is read at all (`chapterOf` given).
    fn has_chapters(&self) -> bool {
        false
    }
    fn chapter_of(&self, _faction: f64) -> Option<Chapter> {
        None
    }
    fn econ_band_of(&self) -> Option<String> {
        None
    }
    /// The hostile monsters about, [x, z] in the location's frame.
    fn dangers(&self) -> Option<Vec<[f64; 2]>> {
        None
    }
    fn patrons_of(&self) -> Option<PatronsWord> {
        None
    }
    /// The street's politeness gate.
    fn wants_to_stop(&self, _body: &Body) -> bool {
        false
    }
    /// Where another town lies, for the deeds its visitors carry in.
    fn town_place(&self, _map_id: f64) -> DeedTown {
        DeedTown::default()
    }
}

// ─── THE BODIES ─────────────────────────────────────────────────────────────────────────────────────────────────────

/// A body on the street (the scene's ResidentWalker as far as the town sets it).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Body {
    pub pos: [f64; 3],
    pub yaw: f64,
    pub moving: bool,
    pub pace: f64,
    pub archive: i32,
    pub own_archive: i32,
    pub class_archive: i32,
    pub guard: bool,
    pub gender: i32,
    pub name: String,
    pub face: f64,
    pub talk_seed: u32,
    pub cls: Option<i32>,
    pub armed: bool,
    pub still_look: Option<FlatLook>,
    pub still_role: Option<&'static str>,
    pub attending: bool,
    pub living: Option<String>,
    pub pickpocket_attempted: bool,
}

impl Body {
    /// `makePerson(archive, guard)`.
    pub fn new(archive: i32, guard: bool) -> Body {
        Body { archive, own_archive: archive, class_archive: archive, guard, pace: 1.0, ..Body::default() }
    }
    /// `setIdentity(archive, guard)`: their own outfit.
    pub fn set_identity(&mut self, archive: i32, guard: bool) {
        self.archive = archive;
        self.guard = guard;
        self.own_archive = archive;
        self.class_archive = archive;
        self.armed = false;
        self.cls = None;
        self.still_look = None;
        self.still_role = None;
    }
    /// `arm(look)`: into a class's gear, or out of it.
    pub fn arm(&mut self, look: Option<ArmLook>) {
        if let Some(l) = look {
            self.class_archive = l.archive;
            self.cls = Some(l.mobile_type);
            self.armed = true;
        } else if self.armed {
            self.class_archive = self.own_archive;
            self.cls = None;
            self.armed = false;
        }
        if self.still_look.is_none() {
            self.archive = self.class_archive;
        }
    }
    /// `still(look, role)`: standing as a still picture, or themselves again.
    pub fn still(&mut self, look: Option<FlatLook>, role: Option<&'static str>) {
        self.still_role = if look.is_some() { role } else { None };
        if let Some(l) = look {
            self.still_look = Some(l);
            self.archive = l.archive;
        } else if self.still_look.is_some() {
            self.still_look = None;
            self.archive = self.class_archive;
        }
    }
}

/// Running from a monster: what frightened them, the seconds they keep clear after, where it began.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flee {
    pub at: [f64; 2],
    pub left: f64,
    pub from: [f64; 2],
}

/// A seat of the street: its body and the resident it stands for.
#[derive(Clone, Debug, Default)]
pub struct Row {
    pub body: Body,
    pub active: bool,
    pub schedule_enable: bool,
    pub schedule_recycle: bool,
    pub visible: bool,
    pub res: Option<Res>,
    pub arrival: bool,
    pub paused: bool,
    pub flee: Option<Flee>,
    pub side: f64,
    pub halt: bool,
}

// ─── THE DAY AS THE TOWN KEEPS IT ───────────────────────────────────────────────────────────────────────────────────

/// One entry of a resident's day, its spots in the town's own list; `uid` is the entry itself (the JS's object).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LEntry {
    pub kind: &'static str,
    pub at: Option<Gid>,
    pub t0: f64,
    pub t1: f64,
    pub from: Option<Gid>,
    pub to: Option<Gid>,
    pub armed: Option<bool>,
    pub duty: Option<bool>,
    pub pair: Option<Option<u8>>,
    pub uid: u64,
}

impl LEntry {
    pub fn outdoor(&self) -> bool {
        OUTDOOR.contains(&self.kind)
    }
    pub fn duty(&self) -> bool {
        self.duty == Some(true)
    }
    /// `e.pair` as a number, none for none or null.
    pub fn pair_num(&self) -> Option<f64> {
        self.pair.flatten().map(f64::from)
    }
}

pub type Plan = Rc<Vec<LEntry>>;

/// `isOutdoor(e)`.
pub fn outdoor(e: Option<&LEntry>) -> bool {
    e.is_some_and(LEntry::outdoor)
}

/// `entryAt(plan, t)`.
pub fn entry_at(plan: &[LEntry], t: f64) -> Option<usize> {
    let i = plan.partition_point(|e| e.t0 <= t).checked_sub(1)?;
    (t < plan[i].t1).then_some(i)
}

/// The entry a resident is in at a minute, with the one before and the one after.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct At {
    pub e: LEntry,
    pub prev: Option<LEntry>,
    pub next: Option<LEntry>,
    pub i: usize,
}

/// A day's cache entry, with the day kept beside it (LW-DAWN: one deep).
#[derive(Debug)]
pub(crate) struct Kept<T> {
    pub day: f64,
    pub val: T,
    pub other: Option<Box<Kept<T>>>,
}

/// `swapDay`: brings the day kept beside the entry to the front, the entry beside it in turn; false when it is not
/// `day`'s.
pub(crate) fn swap_day<T>(slot: &mut Option<Box<Kept<T>>>, day: f64) -> bool {
    let Some(cur) = slot.as_mut() else { return false };
    if cur.other.as_ref().map(|o| o.day) != Some(day) {
        return false;
    }
    let Some(mut o) = cur.other.take() else { return false };
    o.other = slot.take();
    *slot = Some(o);
    true
}

/// `besideDay`: what a new entry for `day` keeps beside it.
pub(crate) fn beside_day<T>(cur: Option<Box<Kept<T>>>, day: f64) -> Option<Box<Kept<T>>> {
    let mut o = match cur {
        None => None,
        Some(c) if c.day != day => Some(c),
        Some(mut c) => c.other.take(),
    };
    if let Some(o) = o.as_mut() {
        o.other = None;
    }
    o
}

#[derive(Debug)]
pub(crate) struct PlanVal {
    pub plan: Plan,
    pub roads: bool,
    pub in_t: Option<f64>,
    pub home: Option<f64>,
    pub sheet: String,
    pub pv: Option<f64>,
    pub pe: Option<String>,
    pub pb: Option<String>,
}

/// The roads' word as the town keeps it for a day; `gen` is the word itself (a new read is another).
#[derive(Debug)]
pub struct Roads {
    pub day: f64,
    pub gen: u64,
    pub word: RoadsWord,
    pub visitor_ix: HashMap<String, usize>,
    pub visitors: Vec<Res>,
}

impl Roads {
    pub fn visitor(&self, id: &str) -> Option<&VisitorWord> {
        self.visitor_ix.get(id).and_then(|i| self.word.visitors.get(*i))
    }
}

#[derive(Debug)]
pub(crate) struct PeopleVal {
    pub roads: Option<u64>,
    pub extra: Option<Rc<Vec<Res>>>,
    pub list: Rc<Vec<Res>>,
}

/// A walk of the day by where it leaves from: its minute, whose, and the entry.
#[derive(Clone, Debug)]
pub(crate) struct Departure {
    pub t0: f64,
    pub id: String,
    pub uid: u64,
}

#[derive(Debug)]
pub(crate) struct Departures {
    pub gen: u64,
    pub from: HashMap<String, Vec<Departure>>,
}

/// A patron's errand: the door, from when, for how long.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Errand3 {
    pub at: Option<Gid>,
    pub from: f64,
    pub dur: f64,
}

#[derive(Debug)]
pub(crate) struct PatronDay {
    pub v: f64,
    pub by: Rc<HashMap<String, Option<Res>>>,
    pub by_res: HashMap<String, (Vec<Errand3>, String)>,
    pub browse: Vec<Gid>,
    pub browse_sig: String,
}

/// A gate's day: the watch's posts at it, the round each party's word holds, the parties a halt would strand.
#[derive(Debug, Default)]
pub(crate) struct Gate {
    pub posts: Vec<(f64, f64)>,
    pub held: Vec<(f64, f64)>,
    pub short: Vec<f64>,
}

impl Gate {
    pub fn keeps(&self, in_t: f64, halt: f64) -> bool {
        self.posts.iter().any(|(t0, t1)| *t0 <= in_t && *t1 >= in_t + halt)
    }
}

#[derive(Debug)]
pub(crate) struct GateKeep {
    pub roads: Option<u64>,
    pub rate: f64,
    pub by: HashMap<String, Rc<Gate>>,
}

/// One incident as the street keeps it: `uid` the incident itself (the JS's object).
#[derive(Debug)]
pub struct Inc {
    pub uid: u64,
    pub inc: Incident,
    /// Its two's residents, in its own order.
    pub who: Vec<Res>,
}

/// A day's incidents at each spot, in the order the spots were met.
#[derive(Debug)]
pub(crate) struct StirDay {
    pub sig: u32,
    pub rate: f64,
    pub gen: u64,
    pub first_uid: u64,
    pub by: Vec<(String, Vec<Rc<Inc>>)>,
    pub spots: HashMap<String, Gid>,
}

impl StirDay {
    pub fn at(&self, key: &str) -> Option<&Vec<Rc<Inc>>> {
        self.by.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }
}

/// What keeps a unit of the street whole: a circle, an incident's two, or one alone.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Unit {
    Circle(String, usize),
    Stir(String),
    Alone(usize),
}

/// One's place in this beat's circle at a spot.
#[derive(Clone, Debug)]
pub(crate) struct InCircle {
    pub circle: Rc<Circle>,
    pub unit: Unit,
    pub place: crate::lw_meetups::Stand,
    pub spot: Gid,
}

/// One of an incident this beat.
#[derive(Clone, Debug)]
pub(crate) struct InStir {
    pub inc: Rc<Inc>,
    pub spot: Gid,
    pub other: String,
    pub keeps: String,
}

/// A place at a spot this beat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct AloneAt {
    pub spot: Gid,
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
}

/// A cutpurse's run, held where it ended.
#[derive(Clone, Debug)]
pub(crate) struct RanTo {
    pub spot: Gid,
    pub e: LEntry,
    pub walk: Option<LEntry>,
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
    pub until: f64,
    pub line: Option<([i64; 2], [i64; 2])>,
    pub join: Option<f64>,
}

/// A cutpurse's way off.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Way {
    pub dx: f64,
    pub dz: f64,
    pub len: f64,
}

/// The chapter sheet as read this clock minute.
#[derive(Clone, Debug, Default)]
pub(crate) struct Stamp {
    pub t: f64,
    pub s: String,
    pub bands: Vec<(f64, String)>,
}

/// A word to the player standing.
#[derive(Clone, Debug)]
pub(crate) struct Greeting {
    pub row: usize,
    pub text: String,
    pub until: f64,
}

// ─── THE TOWN ───────────────────────────────────────────────────────────────────────────────────────────────────────

/// The living town (livingTown.js `LivingTown`).
pub struct LivingTown {
    pub(crate) grid: Box<dyn NavGrid>,
    pub(crate) nav: Nav,
    pub host: Box<dyn LivingHost>,
    pub town: LwTown,
    pub town_name: Option<String>,
    pub region_name: Option<String>,
    pub mpm: f64,
    pub(crate) buildings: Vec<LwBuilding>,
    pub places: Places,
    /// Every spot the town plans over: its own places' first, each quarter's after, a harbour's dock last.
    pub(crate) spots: Vec<Spot>,
    /// Each places' spots in the town's list (0 the town's, q + 1 a quarter's), aliases included.
    pub(crate) gid_of: Vec<Vec<Gid>>,
    /// The places each spot belongs to, and its id there.
    pub(crate) spot_home: Vec<(usize, SpotId)>,
    pub(crate) alias: HashMap<(usize, Gid), SpotId>,
    pub(crate) keep: StandKeep,
    pub residents: Vec<Res>,
    pub(crate) residents_plain: Vec<Resident>,
    pub(crate) watch_size: f64,
    pub max_population: f64,
    pub pool: Vec<Row>,
    pub(crate) plans: HashMap<String, Box<Kept<PlanVal>>>,
    pub(crate) paths: PathBook,
    pub(crate) timer: f64,
    pub(crate) taken: HashMap<String, f64>,
    pub(crate) lent: HashSet<String>,
    pub(crate) peer_lent: HashSet<String>,
    pub(crate) lag: HashMap<String, f64>,
    pub(crate) in_circle: HashMap<String, InCircle>,
    pub(crate) circled: HashMap<String, Vec<(f64, f64)>>,
    pub(crate) holding: Vec<(String, AloneAt)>,
    pub(crate) in_stir: Vec<(String, InStir)>,
    pub(crate) alone_at: HashMap<String, AloneAt>,
    pub(crate) plan_gen: u64,
    pub(crate) departures: Option<Box<Kept<Departures>>>,
    pub(crate) greeted: HashMap<String, (f64, bool)>,
    pub(crate) scripts: crate::lw_meetups::ExchangeMemo,
    pub(crate) stir_days: HashMap<i64, Rc<StirDay>>,
    pub(crate) gate_keep: HashMap<i64, GateKeep>,
    pub(crate) stir_at: HashMap<String, (Rc<Inc>, f64, f64)>,
    pub(crate) stir_voice: HashMap<String, Rc<Inc>>,
    pub(crate) chase_ways: HashMap<u64, Option<Way>>,
    pub(crate) ran_to: HashMap<String, RanTo>,
    pub(crate) greetings: Vec<Greeting>,
    pub(crate) patron_days: HashMap<i64, Rc<PatronDay>>,
    pub(crate) holders: HashMap<i64, Holders>,
    pub now: f64,
    pub(crate) ticking: bool,
    pub(crate) roads_miss: Option<f64>,
    pub real_now: f64,
    pub(crate) last_clock: Option<f64>,
    pub(crate) last_player: Option<[f64; 3]>,
    pub(crate) arriving: bool,
    pub(crate) arrival_until: f64,
    pub(crate) on_street: bool,
    pub(crate) roads: Option<Box<Kept<Rc<Roads>>>>,
    pub(crate) roads_gen: u64,
    pub(crate) people: Option<Box<Kept<PeopleVal>>>,
    pub(crate) homes: Option<Vec<f64>>,
    pub(crate) crew_of: Vec<CrewHand>,
    pub(crate) harbour_dock: Option<Gid>,
    pub(crate) harbour_miss: Option<String>,
    pub(crate) stamp: Option<Stamp>,
    pub(crate) uid: u64,
}

/// The street a body stands on, over a town's places.
pub(crate) fn street_of<'a>(nav: &Nav, places: &'a Places) -> Street<'a> {
    street_geometry(nav, places, STAND_REACH_M)
}

impl crate::lw_meetups::Street for Street<'_> {
    fn holds(&self, x: f64, z: f64) -> bool {
        Street::holds(self, x, z)
    }
    fn reach(&self, ax: f64, az: f64, bx: f64, bz: f64) -> f64 {
        Street::reach(self, ax, az, bx, bz)
    }
    fn clear(&self, ax: f64, az: f64, bx: f64, bz: f64) -> bool {
        Street::clear(self, ax, az, bx, bz)
    }
}

/// The town's places read off its navgrid: a capital's slice is a town of quarters (`livingTownPlaces`).
pub fn living_town_places(nav: &Nav, town: &LwTown, doors: &[Door], buildings: &[LwBuilding]) -> Places {
    let b: Vec<PlaceBuilding> =
        buildings.iter().map(|b| PlaceBuilding { key: b.key, kind: b.kind, faction_id: b.faction_id }).collect();
    let o = PlacesOptions { quarters: is_capital_place_id(town.map_id), ..PlacesOptions::default() };
    town_places(nav, doors, &b, o)
}

/// The places' navgrid read off the path grid (a cell walkable where its weight is).
pub fn nav_of(grid: &dyn NavGrid) -> Nav {
    let (w, h) = (grid.width(), grid.height());
    let mut walk = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            walk.push(grid.weight_at(x as i64, y as i64) > 0.0);
        }
    }
    Nav { width: w, height: h, walk }
}

/// The town's chapters: the factions of its guild halls (and temples with `temples`), each once, in order.
pub fn town_chapters(places: &Places, buildings: &[LwBuilding], temples: bool) -> Vec<f64> {
    let mut out: Vec<f64> = Vec::new();
    for b in buildings {
        let Some(t) = places.types.get(b.key) else { continue };
        if t != bt::GUILD_HALL && !(temples && t == bt::TEMPLE) {
            continue;
        }
        let f = places.factions.get(b.key).unwrap_or(0.0);
        if f != 0.0 && !f.is_nan() && !out.contains(&f) {
            out.push(f);
        }
    }
    out.sort_by(|a, b| crate::town_js::order(a - b));
    out
}

/// The construction's inputs (livingTown.js's `o` beyond the host's hooks).
pub struct TownInput<'a> {
    pub grid: Box<dyn NavGrid>,
    pub town: LwTown,
    pub buildings: Vec<LwBuilding>,
    pub doors: Vec<Door>,
    pub places: Option<Places>,
    pub mpm: f64,
    pub town_name: Option<String>,
    pub region_name: Option<String>,
    pub world: &'a dyn CensusWorld,
}

impl LivingTown {
    /// `new LivingTown(nav, o)`.
    pub fn new(i: TownInput, host: Box<dyn LivingHost>) -> LivingTown {
        let nav = nav_of(&*i.grid);
        let places = i.places.unwrap_or_else(|| living_town_places(&nav, &i.town, &i.doors, &i.buildings));
        let mut spots = Vec::new();
        let mut gid_of = Vec::new();
        let mut spot_home = Vec::new();
        let mut add = |pi: usize, p: &Places| {
            let ids: Vec<Gid> = (0..p.spots.len()).map(|k| spots.len() + k).collect();
            for (k, s) in p.spots.iter().enumerate() {
                spots.push(s.clone());
                spot_home.push((pi, k));
            }
            gid_of.push(ids);
        };
        add(0, &places);
        for (q, p) in places.quarters.iter().flatten().enumerate() {
            add(q + 1, p);
        }
        let residents: Vec<Resident> = match &places.quarters {
            Some(qs) => {
                let opens: Vec<Vec<f64>> = qs.iter().map(|q| q.doors.iter().map(|(k, _)| *k).collect()).collect();
                quarter_census(i.world, &i.town, &i.buildings, &opens)
            }
            None => {
                let keys: Vec<f64> = places.doors.iter().map(|(k, _)| *k).collect();
                town_census(i.world, &i.town, &i.buildings, Some(keys.as_slice()))
            }
        };
        let paths = PathBook::new(&*i.grid, PATHS_KEPT);
        LivingTown {
            watch_size: watch_shift_size(&i.town),
            max_population: living_street_cap(i.town.blocks),
            grid: i.grid,
            nav,
            host,
            town: i.town,
            town_name: i.town_name,
            region_name: i.region_name,
            mpm: i.mpm,
            buildings: i.buildings,
            places,
            spots,
            gid_of,
            spot_home,
            alias: HashMap::new(),
            keep: StandKeep::default(),
            residents: residents.iter().cloned().map(Rc::new).collect(),
            residents_plain: residents,
            pool: Vec::new(),
            plans: HashMap::new(),
            paths,
            timer: f64::INFINITY,
            taken: HashMap::new(),
            lent: HashSet::new(),
            peer_lent: HashSet::new(),
            lag: HashMap::new(),
            in_circle: HashMap::new(),
            circled: HashMap::new(),
            holding: Vec::new(),
            in_stir: Vec::new(),
            alone_at: HashMap::new(),
            plan_gen: 0,
            departures: None,
            greeted: HashMap::new(),
            scripts: HashMap::new(),
            stir_days: HashMap::new(),
            gate_keep: HashMap::new(),
            stir_at: HashMap::new(),
            stir_voice: HashMap::new(),
            chase_ways: HashMap::new(),
            ran_to: HashMap::new(),
            greetings: Vec::new(),
            patron_days: HashMap::new(),
            holders: HashMap::new(),
            now: 0.0,
            ticking: false,
            roads_miss: None,
            real_now: 0.0,
            last_clock: None,
            last_player: None,
            arriving: false,
            arrival_until: f64::NEG_INFINITY,
            on_street: false,
            roads: None,
            roads_gen: 0,
            people: None,
            homes: None,
            crew_of: Vec::new(),
            harbour_dock: None,
            harbour_miss: None,
            stamp: None,
            uid: 0,
        }
    }

    // ── spots ──

    /// A spot of the town's list (a blank one for an id it never gave).
    pub fn spot(&self, g: Gid) -> &Spot {
        static BLANK: std::sync::OnceLock<Spot> = std::sync::OnceLock::new();
        self.spots.get(g).unwrap_or_else(|| {
            BLANK.get_or_init(|| Spot {
                key: String::new(),
                kind: "",
                cell: [0, 0],
                x: 0.0,
                z: 0.0,
                yaw: 0.0,
                building: None,
                side: None,
            })
        })
    }

    /// The places a plan is made over: 0 the town's, q + 1 a quarter's.
    pub(crate) fn pl(&self, pi: usize) -> &Places {
        match pi {
            0 => &self.places,
            q => self.places.quarters.as_ref().and_then(|qs| qs.get(q - 1)).unwrap_or(&self.places),
        }
    }

    /// The town's spot for an id of one of its places.
    pub(crate) fn gid(&self, pi: usize, id: SpotId) -> Option<Gid> {
        self.gid_of.get(pi).and_then(|v| v.get(id)).copied()
    }

    /// A spot as places `pi` names it: its own, or the town's lent it (a town spot in a quarter's plan).
    pub(crate) fn local(&mut self, pi: usize, g: Gid) -> SpotId {
        if let Some(&(home, id)) = self.spot_home.get(g) {
            if home == pi {
                return id;
            }
        }
        if let Some(&id) = self.alias.get(&(pi, g)) {
            return id;
        }
        let spot = self.spot(g).clone();
        let id = match (pi, self.places.quarters.as_mut()) {
            (q, Some(qs)) if q > 0 && q <= qs.len() => {
                qs[q - 1].spots.push(spot);
                qs[q - 1].spots.len() - 1
            }
            _ => {
                self.places.spots.push(spot);
                self.places.spots.len() - 1
            }
        };
        if let Some(v) = self.gid_of.get_mut(pi) {
            v.push(g);
        }
        self.alias.insert((pi, g), id);
        id
    }

    /// The town's own door for a building key.
    pub fn door_gid(&self, key: f64) -> Option<Gid> {
        self.places.door(key).and_then(|s| self.gid(0, s))
    }

    /// `_placesFor(spot)`: the places a day is planned over - a town of quarters' the quarter `spot` stands in.
    pub(crate) fn places_for(&self, spot: Option<Gid>) -> usize {
        match (&self.places.quarters, spot) {
            (Some(qs), Some(g)) => {
                let q = self.places.quarter_at(self.spot(g).cell);
                if q < qs.len() {
                    q + 1
                } else {
                    1
                }
            }
            (Some(_), None) => 1,
            (None, _) => 0,
        }
    }

    pub(crate) fn next_uid(&mut self) -> u64 {
        self.uid += 1;
        self.uid
    }

    /// A plan of places `pi` in the town's own terms.
    fn adopt(&mut self, pi: usize, plan: Vec<crate::lw_day_plan::Entry>) -> Plan {
        let g = |s: Option<SpotId>| s.and_then(|s| self.gid(pi, s));
        let mut out = Vec::with_capacity(plan.len());
        for e in &plan {
            out.push(LEntry {
                kind: e.kind,
                at: g(e.at),
                t0: e.t0,
                t1: e.t1,
                from: g(e.from),
                to: g(e.to),
                armed: e.armed,
                duty: e.duty,
                pair: e.pair,
                uid: 0,
            });
        }
        for e in &mut out {
            self.uid += 1;
            e.uid = self.uid;
        }
        Rc::new(out)
    }

    // ── the dock, the crews ──

    /// `dockSpot()`: the town's dock - a Ship building's, else the street nearest its harbour's berth, else none.
    pub fn dock_spot(&mut self) -> Option<Gid> {
        if let Some(&d) = self.places.dock.first() {
            return self.gid(0, d);
        }
        if self.harbour_dock.is_some() {
            return self.harbour_dock;
        }
        let (hx, hz) = self.host.harbour()?;
        let berth =
            format!("{},{}", number_to_string((hx / NAV_CELL).floor()), number_to_string((hz / NAV_CELL).floor()));
        if self.harbour_miss.as_deref() == Some(berth.as_str()) {
            return None;
        }
        match harbour_dock(&self.nav, &self.places, hx, hz) {
            Some(spot) => {
                let g = self.spots.len();
                self.places.spots.push(spot.clone());
                let id = self.places.spots.len() - 1;
                self.spots.push(spot);
                self.spot_home.push((0, id));
                self.gid_of[0].push(g);
                self.places.dock.push(id);
                self.harbour_dock = Some(g);
                self.plans.clear();
            }
            None => self.harbour_miss = Some(berth),
        }
        self.harbour_dock
    }

    /// A sailor at sea, or ashore at the far port, is in no street of this town.
    pub(crate) fn gone(&self, res: &Resident) -> bool {
        matches!(self.host.ashore(res), Some("sea") | Some("abroad"))
    }

    /// The crews ashore here, read afresh.
    pub(crate) fn crews_now(&mut self) -> Vec<Res> {
        self.crew_of = self.host.crews();
        self.crew_of.iter().map(|c| c.res.clone()).collect()
    }

    pub(crate) fn crew(&self, id: &str) -> Option<&CrewHand> {
        self.crew_of.iter().find(|c| c.res.id == id)
    }

    /// The living day `t` falls in.
    pub fn day_of(&self, t: f64) -> f64 {
        ((t - DAY_START_MIN) / DAY_MIN).floor()
    }

    // ── the chapters ──

    /// The halls' chapters' bands as the sheet says them, read once a clock minute.
    pub(crate) fn chapter_read(&mut self) -> &Stamp {
        let t = self.host.clock().floor();
        if self.stamp.as_ref().map(|s| s.t) != Some(t) {
            let mut bands = Vec::new();
            for f in town_chapters(&self.places, &self.buildings, false) {
                let c = self.host.chapter_of(f);
                let b = c.and_then(|c| if c.shut { Some("shut".to_string()) } else { c.band });
                if let Some(b) = b.filter(|b| !b.is_empty()) {
                    bands.push((f, b));
                }
            }
            let s = bands.iter().map(|(f, b)| format!("{}:{b}", number_to_string(*f))).collect::<Vec<_>>().join(",");
            self.stamp = Some(Stamp { t, s, bands });
        }
        self.stamp.get_or_insert_with(Stamp::default)
    }

    pub(crate) fn chapter_stamp(&mut self) -> String {
        if self.host.has_chapters() {
            self.chapter_read().s.clone()
        } else {
            String::new()
        }
    }

    /// The clock's minutes a real second at the walking pace's own rate.
    pub fn base_rate(&self) -> f64 {
        PERSON_MOVE_SPEED / max(1e-6, self.mpm)
    }

    // ── the plans ──

    /// `planOf(res, day)`: a resident's day - a traveller's bent round its trips, a visitor's round its stay.
    pub fn plan_of(&mut self, res: &Res, day: f64) -> Plan {
        if let Some(e) = self.plans.remove(&res.id) {
            let mut slot = Some(e);
            if slot.as_ref().is_some_and(|e| e.day != day) {
                swap_day(&mut slot, day);
            }
            if let Some(e) = slot {
                self.plans.insert(res.id.clone(), e);
            }
        }
        let crew = self.crew(&res.id).cloned();
        let sheet = self.chapter_stamp();
        let fresh = match self.plans.get(&res.id) {
            None => true,
            Some(e) => {
                e.day != day
                    || e.val.home != res.home
                    || e.val.sheet != sheet
                    || crew
                        .as_ref()
                        .is_some_and(|c| !((e.val.in_t.unwrap_or(f64::NEG_INFINITY) - c.in_t).abs() <= CREW_REPLAN_MIN))
            }
        };
        let fresh = fresh || self.patrons_moved(res, day);
        if !fresh {
            if let Some(e) = self.plans.get(&res.id) {
                return e.val.plan.clone();
            }
        }
        let other = beside_day(self.plans.remove(&res.id), day);
        let roads = self.roads_of(day);
        let visit = roads.as_ref().and_then(|r| r.visitor(&res.id).cloned());
        let band_of = self.bands_now();
        let band = |f: f64| band_of.as_ref().and_then(|b| b.iter().find(|(k, _)| *k == f).map(|(_, v)| v.clone()));
        let band_of_ref: Option<&dyn Fn(f64) -> Option<String>> = if band_of.is_some() { Some(&band) } else { None };
        let d0 = day * DAY_MIN + DAY_START_MIN;
        let (val, plan) = if let Some(crew) = crew {
            let dock = self.dock_spot().or_else(|| self.places.square.and_then(|s| self.gid(0, s)));
            let lodging = self.lodging(res);
            let pi = self.places_for(lodging);
            let exit = dock.map(|g| self.local(pi, g));
            let home = lodging.map(|g| self.local(pi, g));
            let away = [
                Away { t0: d0 - DAY_MIN, t1: crew.in_t, exit, armed: false, halt: 0.0 },
                Away { t0: crew.out_t, t1: d0 + 2.0 * DAY_MIN, exit, armed: false, halt: 0.0 },
            ];
            let o = PlanOptions {
                mpm: self.mpm,
                visitor: true,
                home,
                away: &away,
                band_of: band_of_ref,
                ..PlanOptions::default()
            };
            let plan = day_plan(res, self.pl(pi), day, &o);
            let plan = self.adopt(pi, plan);
            let val = PlanVal {
                plan: plan.clone(),
                roads: true,
                in_t: Some(crew.in_t),
                home: res.home,
                sheet,
                pv: None,
                pe: None,
                pb: None,
            };
            (val, plan)
        } else if let Some(visit) = visit {
            let lodging = self.lodging(res);
            let pi = self.places_for(lodging);
            let toward = exit_toward(self.pl(pi), visit.yaw).and_then(|s| self.gid(pi, s));
            let exit = if visit.dock { self.dock_spot().or(toward) } else { toward };
            let halt = if visit.dock { 0.0 } else { self.gate_halt(exit, visit.in_t, day) };
            let ex = exit.map(|g| self.local(pi, g));
            let home = lodging.map(|g| self.local(pi, g));
            let away = [
                Away { t0: d0 - DAY_MIN, t1: visit.in_t, exit: ex, armed: false, halt },
                Away { t0: visit.out_t, t1: d0 + 2.0 * DAY_MIN, exit: ex, armed: false, halt: 0.0 },
            ];
            let o = PlanOptions {
                mpm: self.mpm,
                visitor: true,
                home,
                away: &away,
                band_of: band_of_ref,
                ..PlanOptions::default()
            };
            let plan = day_plan(res, self.pl(pi), day, &o);
            let plan = self.adopt(pi, plan);
            let val = PlanVal {
                plan: plan.clone(),
                roads: true,
                in_t: None,
                home: res.home,
                sheet,
                pv: None,
                pe: None,
                pb: None,
            };
            (val, plan)
        } else {
            let pi = self.places_for(res.home.and_then(|h| self.door_gid(h)));
            let wins = roads.as_ref().and_then(|r| r.word.away.get(&res.id).cloned()).unwrap_or_default();
            let mut away = Vec::with_capacity(wins.len());
            for w in &wins {
                let toward = exit_toward(self.pl(pi), w.yaw).and_then(|s| self.gid(pi, s));
                let exit = if w.dock { self.dock_spot().or(toward) } else { toward };
                away.push(Away {
                    t0: w.t0,
                    t1: w.t1,
                    exit: exit.map(|g| self.local(pi, g)),
                    armed: w.armed,
                    halt: 0.0,
                });
            }
            let (errands, browse) = self.patrons_for(res, day, pi);
            let errands: Vec<Errand> = errands
                .iter()
                .map(|e| Errand { at: e.at.map(|g| self.local(pi, g)), from: e.from, dur: e.dur })
                .collect();
            let browse: Vec<SpotId> = browse.iter().map(|g| self.local(pi, *g)).collect();
            let o = PlanOptions {
                mpm: self.mpm,
                away: &away,
                watch: self.watch_size,
                band_of: band_of_ref,
                errands: &errands,
                browse: &browse,
                ..PlanOptions::default()
            };
            let plan = day_plan(res, self.pl(pi), day, &o);
            let plan = self.adopt(pi, plan);
            let (pv, pe, pb) = self.patron_sign(res, day);
            let val = PlanVal {
                plan: plan.clone(),
                roads: roads.is_some(),
                in_t: None,
                home: res.home,
                sheet,
                pv: Some(pv),
                pe: Some(pe),
                pb: Some(pb),
            };
            (val, plan)
        };
        self.plan_gen += 1;
        self.plans.insert(res.id.clone(), Box::new(Kept { day, val, other }));
        plan
    }

    /// The chapters' bands a plan is made under, none with no sheet.
    fn bands_now(&mut self) -> Option<Vec<(f64, String)>> {
        if self.host.has_chapters() {
            Some(self.chapter_read().bands.clone())
        } else {
            None
        }
    }

    /// AUDIT LW-II-2 W5: a plan made on an older patrons' word whose own errands or doors moved since.
    fn patrons_moved(&mut self, res: &Res, day: f64) -> bool {
        let pv_now = self.patron_v();
        let ask = match self.plans.get(&res.id) {
            Some(e) => e.val.pb.is_some() && e.val.pv != Some(pv_now),
            None => false,
        };
        if !ask {
            return false;
        }
        let (pv, pe, pb) = self.patron_sign(res, day);
        let Some(e) = self.plans.get_mut(&res.id) else { return false };
        if e.val.pe.as_deref() != Some(pe.as_str()) || e.val.pb.as_deref() != Some(pb.as_str()) {
            return true;
        }
        e.val.pv = Some(pv);
        false
    }

    /// The patrons' word's version.
    pub(crate) fn patron_v(&self) -> f64 {
        self.host.patrons_of().map_or(0.0, |p| p.v)
    }

    /// A resident's patron errands on `day` and the browsers' doors, those of places `pi`.
    pub(crate) fn patrons_for(&mut self, res: &Resident, day: f64, pi: usize) -> (Vec<Errand3>, Vec<Gid>) {
        let Some(d) = self.patron_day_of(day) else { return (Vec::new(), Vec::new()) };
        let in_p = |s: Option<Gid>| pi == 0 || s.is_none() || self.places_for(s) == pi;
        let errands =
            d.by_res.get(&res.id).map(|(e, _)| e.iter().copied().filter(|e| in_p(e.at)).collect()).unwrap_or_default();
        let browse = d.browse.iter().copied().filter(|g| in_p(Some(*g))).collect();
        (errands, browse)
    }

    /// The patrons' word on `day`, kept while the word and the households stand.
    pub(crate) fn patron_day_of(&mut self, day: f64) -> Option<Rc<PatronDay>> {
        let p = self.host.patrons_of()?;
        let by = self.households_of(day);
        let k = day as i64;
        if let Some(d) = self.patron_days.get(&k) {
            if d.v == p.v && Rc::ptr_eq(&d.by, &by) {
                return Some(d.clone());
            }
        }
        let mut by_res: HashMap<String, (Vec<Errand3>, String)> = HashMap::new();
        for v in patron_visits(&p.told, day, &self.residents_plain) {
            let Some(Some(res)) = by.get(&v.res_id) else { continue };
            let x = by_res.entry(res.id.clone()).or_insert_with(|| (Vec::new(), String::new()));
            x.0.push(Errand3 { at: self.door_gid(v.door), from: v.from, dur: v.dur });
            x.1 += &format!("{}:{}:{};", number_to_string(v.door), number_to_string(v.from), number_to_string(v.dur));
        }
        let browse: Vec<Gid> = p.traders.iter().filter_map(|k| self.door_gid(*k)).collect();
        let browse_sig = browse.iter().map(|g| self.spot(*g).key.clone()).collect::<Vec<_>>().join(",");
        let d = Rc::new(PatronDay { v: p.v, by, by_res, browse, browse_sig });
        self.patron_days.insert(k, d.clone());
        self.patron_days.retain(|x, _| !(*x < k - 1 || *x > k + 1));
        Some(d)
    }

    /// What a resident's plan of `day` reads of the patrons' word.
    pub(crate) fn patron_sign(&mut self, res: &Resident, day: f64) -> (f64, String, String) {
        let d = self.patron_day_of(day);
        let pe = d.as_ref().and_then(|d| d.by_res.get(&res.id)).map(|(_, s)| s.clone()).unwrap_or_default();
        let pb = d.as_ref().map(|d| d.browse_sig.clone()).unwrap_or_default();
        (self.patron_v(), pe, pb)
    }

    /// The households' places on `day` and who holds each that day on this reader (null: vacant).
    pub(crate) fn households_of(&mut self, day: f64) -> Rc<HashMap<String, Option<Res>>> {
        let extra = self.host.extra_people(day);
        let k = day as i64;
        if let Some((e, by)) = self.holders.get(&k) {
            if same_rc(e, &extra) {
                return by.clone();
            }
        }
        let mut by = HashMap::new();
        for r in &self.residents {
            if r.roll != 'h' || r.guard {
                continue;
            }
            let x = match self.host.holder_of(r, day) {
                None => Some(r.clone()),
                Some(x) => x,
            };
            let v = match x {
                Some(x) if x.id == r.id => Some(r.clone()),
                Some(x) => Some(Rc::new(Resident { home: r.home, ..(*x).clone() })),
                None => extra.as_ref().and_then(|e| e.iter().find(|m| place_key_of(&m.id) == r.id).cloned()),
            };
            by.insert(r.id.clone(), v);
        }
        let by = Rc::new(by);
        if self.holders.len() > 40 {
            self.holders.clear();
        }
        self.holders.insert(k, (extra, by.clone()));
        by
    }

    /// `_roadsOf(day)`: the roads' word for a day, kept (none while its ways are being asked).
    pub(crate) fn roads_of(&mut self, day: f64) -> Option<Rc<Roads>> {
        if !self.host.has_trips() {
            return None;
        }
        if let Some(r) = &self.roads {
            if r.day == day {
                return Some(r.val.clone());
            }
        }
        if swap_day(&mut self.roads, day) {
            return self.roads.as_ref().map(|r| r.val.clone());
        }
        if self.roads_miss == Some(day) {
            return None;
        }
        let Some(got) = self.host.trips_of(day) else {
            if self.ticking {
                self.roads_miss = Some(day);
            }
            return None;
        };
        self.roads_gen += 1;
        let visitor_ix = got.visitors.iter().enumerate().map(|(i, v)| (v.res.id.clone(), i)).collect();
        let visitors = got.visitors.iter().map(|v| v.res.clone()).collect();
        let roads = Rc::new(Roads { day, gen: self.roads_gen, word: got, visitor_ix, visitors });
        let other = beside_day(self.roads.take(), day);
        self.roads = Some(Box::new(Kept { day, val: roads.clone(), other }));
        self.people = None;
        let ids: Vec<String> = self.plans.keys().cloned().collect();
        for id in ids {
            let Some(mut e) = self.plans.remove(&id) else { continue };
            if e.day == day && !e.val.roads {
                if let Some(o) = e.other.take() {
                    self.plans.insert(id, o);
                }
                continue;
            }
            if e.other.as_ref().is_some_and(|o| o.day == day && !o.val.roads) {
                e.other = None;
            }
            self.plans.insert(id, e);
        }
        Some(roads)
    }

    /// The roads' word the town holds now (no asking).
    pub(crate) fn roads_now(&self) -> Option<Rc<Roads>> {
        self.roads.as_ref().map(|r| r.val.clone())
    }

    /// `lodgersAt(key, day)`: who lodges at a tavern today, in the order of their ids.
    pub fn lodgers_at(&mut self, key: f64, day: f64) -> Vec<Res> {
        if self.places.types.get(key) != Some(bt::TAVERN) {
            return Vec::new();
        }
        let roads = self.roads_of(day);
        let mut all: Vec<Res> = self.people_of(day).to_vec();
        all.extend(self.crews_now());
        let mut out = Vec::new();
        for res in all {
            if res.work == Some(key) {
                continue;
            }
            let lodger = self.crew(&res.id).is_some() || roads.as_ref().is_some_and(|r| r.visitor(&res.id).is_some());
            let lodged = if lodger { self.lodging(&res) } else { res.home.and_then(|h| self.door_gid(h)) };
            if lodged.and_then(|g| self.spot(g).building) == Some(key) {
                out.push(res);
            }
        }
        out.sort_by(|a, b| a.id.cmp(&b.id));
        out
    }

    /// How long a stranger come in at `exit` at `in_t` halts there.
    pub(crate) fn gate_halt(&mut self, exit: Option<Gid>, in_t: f64, day: f64) -> f64 {
        let Some(exit) = exit else { return 0.0 };
        let key = self.spot(exit).key.clone();
        if key.is_empty() || !self.places.exits.iter().any(|s| self.gid(0, *s) == Some(exit)) {
            return 0.0;
        }
        let gate = self.gate_of(exit, day);
        let Some(w) = gate_word(&key, day, in_t, self.base_rate()) else { return 0.0 };
        if !gate.keeps(in_t, w.halt) || gate.short.contains(&in_t) {
            return 0.0;
        }
        match gate.held.iter().find(|(r, _)| *r == w.round) {
            None => w.halt,
            Some((_, by)) if *by == in_t => w.halt,
            Some(_) => 0.0,
        }
    }

    /// A gate's day, kept for the day's roads at the clock's rate.
    pub(crate) fn gate_of(&mut self, exit: Gid, day: f64) -> Rc<Gate> {
        let roads = self.roads_of(day);
        let rate = self.base_rate();
        let k = day as i64;
        let rg = roads.as_ref().map(|r| r.gen);
        let stale = self.gate_keep.get(&k).is_none_or(|g| g.roads != rg || g.rate != rate);
        if stale {
            self.gate_keep.insert(k, GateKeep { roads: rg, rate, by: HashMap::new() });
            self.gate_keep.retain(|d, _| !(*d < k - 1 || *d > k + 1));
        }
        let key = self.spot(exit).key.clone();
        if let Some(g) = self.gate_keep.get(&k).and_then(|g| g.by.get(&key)) {
            return g.clone();
        }
        let guards: Vec<Res> = self
            .people_of(day)
            .iter()
            .filter(|g| g.job == "guard" && !roads.as_ref().is_some_and(|r| r.visitor(&g.id).is_some()))
            .cloned()
            .collect();
        let mut posts = Vec::new();
        for g in &guards {
            for e in self.plan_of(g, day).iter() {
                if e.kind == "post" && e.duty() && e.at.is_some_and(|a| self.spot(a).key == key) {
                    posts.push((e.t0, e.t1));
                }
            }
        }
        let mut gate = Gate { posts, ..Gate::default() };
        let mut parties: Vec<(f64, Vec<VisitorWord>)> = Vec::new();
        if let Some(r) = &roads {
            for v in &r.word.visitors {
                if v.dock || exit_toward(&self.places, v.yaw).and_then(|s| self.gid(0, s)) != Some(exit) {
                    continue;
                }
                match parties.iter_mut().find(|(t, _)| *t == v.in_t) {
                    Some((_, l)) => l.push(v.clone()),
                    None => parties.push((v.in_t, vec![v.clone()])),
                }
            }
        }
        parties.sort_by(|a, b| crate::town_js::order(a.0 - b.0));
        for (in_t, party) in &parties {
            let Some(w) = gate_word(&key, day, *in_t, rate) else { continue };
            if gate.held.iter().any(|(r, _)| *r == w.round) || !gate.keeps(*in_t, w.halt) {
                continue;
            }
            let strands = party.iter().any(|v| {
                let lodging = self.lodging(&v.res);
                let walk = walk_minutes(Some(self.spot(exit)), lodging.map(|g| self.spot(g)), self.mpm);
                !(in_t + w.halt + walk < v.out_t)
            });
            if strands {
                gate.short.push(*in_t);
                continue;
            }
            gate.held.push((w.round, *in_t));
        }
        let gate = Rc::new(gate);
        if let Some(g) = self.gate_keep.get_mut(&k) {
            g.by.insert(key, gate.clone());
        }
        gate
    }

    /// A stranger's own town by name, where the roads know it.
    pub(crate) fn home_of(&self, id: &str) -> Option<String> {
        let roads = self.roads_now()?;
        roads.visitor(id)?.trip.as_ref()?.from_name.clone().filter(|n| !n.is_empty())
    }

    /// A visitor's lodging: one of the town's taverns, by their id (none: the square).
    pub(crate) fn lodging(&self, res: &Resident) -> Option<Gid> {
        let taverns: Vec<Gid> = self
            .places
            .doors
            .iter()
            .filter(|(k, _)| self.places.types.get(*k) == Some(bt::TAVERN))
            .filter_map(|(_, s)| self.gid(0, *s))
            .collect();
        if taverns.is_empty() {
            return self.places.square.and_then(|s| self.gid(0, s));
        }
        let i = lw_seed(&[f64::from(text_seed(&res.id)), f64::from(0x6c6f6467_u32)]) as usize % taverns.len();
        taverns.get(i).copied()
    }

    /// `peopleOf(day)`: everyone the town reads today.
    pub fn people_of(&mut self, day: f64) -> Rc<Vec<Res>> {
        let roads = self.roads_of(day);
        let extra = self.host.extra_people(day);
        if self.people.as_ref().is_some_and(|p| p.day != day) {
            swap_day(&mut self.people, day);
        }
        let rg = roads.as_ref().map(|r| r.gen);
        if let Some(p) = &self.people {
            if p.day == day && p.val.roads == rg && same_rc(&p.val.extra, &extra) {
                return p.val.list.clone();
            }
        }
        let holders = roads.as_ref().and_then(|r| r.word.holders.as_ref());
        let mut list: Vec<Res> = Vec::with_capacity(self.residents.len());
        for r in &self.residents {
            let x = match holders.and_then(|h| h.get(&r.id)) {
                Some(x) => x.clone(),
                None if r.roll != 't' => match self.host.holder_of(r, day) {
                    None => Some(r.clone()),
                    Some(x) => x,
                },
                None => Some(r.clone()),
            };
            match x {
                Some(x) if x.id == r.id => list.push(r.clone()),
                Some(x) => list.push(Rc::new(Resident { home: r.home, ..(*x).clone() })),
                None => {}
            }
        }
        if let Some(r) = &roads {
            list.extend(r.visitors.iter().cloned());
        }
        if let Some(e) = &extra {
            list.extend(e.iter().cloned());
        }
        let list = Rc::new(list);
        let other = beside_day(self.people.take(), day);
        self.people = Some(Box::new(Kept { day, val: PeopleVal { roads: rg, extra, list: list.clone() }, other }));
        list
    }

    /// `homeFor(seed)`: a house lent to a household from beyond the census, the same for the same seed (0 none).
    pub fn home_for(&mut self, seed: &str) -> f64 {
        if self.homes.is_none() {
            let mut h: Vec<f64> = self
                .places
                .doors
                .iter()
                .map(|(k, _)| *k)
                .filter(|k| self.places.types.get(*k).is_some_and(is_home))
                .collect();
            h.sort_by(|a, b| crate::town_js::order(a - b));
            self.homes = Some(h);
        }
        let homes = self.homes.as_deref().unwrap_or_default();
        if homes.is_empty() {
            return 0.0;
        }
        homes[lw_seed(&[f64::from(text_seed(seed)), f64::from(0x686f6d65_u32)]) as usize % homes.len()]
    }

    /// `entryOf(res, t)`: the entry a resident is in at minute `t`, with the one before and after.
    pub fn entry_of(&mut self, res: &Res, t: f64) -> Option<At> {
        let plan = self.plan_of(res, self.day_of(t));
        let i = entry_at(&plan, t)?;
        Some(At {
            e: plan[i],
            prev: i.checked_sub(1).and_then(|j| plan.get(j)).copied(),
            next: plan.get(i + 1).copied(),
            i,
        })
    }

    /// `insideAt(key, t)`: who is inside building `key` at minute `t`, in the order of their ids.
    pub fn inside_at(&mut self, key: f64, t: f64) -> Vec<(Res, LEntry)> {
        let day = self.day_of(t);
        let house = is_home(self.places.types.get(key).unwrap_or(-1.0));
        let mut all: Vec<Res> = self.people_of(day).to_vec();
        all.extend(self.crews_now());
        let mut out = Vec::new();
        for res in all {
            if self.taken.get(&res.id) == Some(&day) || self.away(&res) || self.gone(&res) || self.host.dead_at(&res, t)
            {
                continue;
            }
            let at = self.entry_of(&res, t);
            let at_b = |g: Option<Gid>, me: &Self| g.and_then(|g| me.spot(g).building);
            let early = match &at {
                Some(a) if a.e.kind == "walk" => match a.next {
                    Some(n) if !n.outdoor() && n.kind != "walk" && at_b(n.at, self) == Some(key) => {
                        self.where_at(&res, t, false).is_none()
                    }
                    _ => false,
                },
                _ => false,
            };
            let e = if early { at.and_then(|a| a.next) } else { at.map(|a| a.e) };
            let Some(e) = e else { continue };
            if e.kind == "walk" || e.outdoor() || at_b(e.at, self) != Some(key) {
                continue;
            }
            if e.kind == "sleep" || (e.kind == "work" && !house && res.work == Some(key)) {
                continue;
            }
            if self.where_at(&res, t, false).is_some() {
                continue;
            }
            out.push((res, e));
        }
        out.sort_by(|a, b| a.0.id.cmp(&b.0.id));
        out
    }

    // ── the rows ──

    pub(crate) fn row_of(&self, res: &Res) -> Option<usize> {
        self.pool.iter().position(|r| r.res.as_ref().is_some_and(|x| Rc::ptr_eq(x, res)))
    }

    pub(crate) fn free_row(&mut self) -> Option<usize> {
        if let Some(i) = self.pool.iter().position(|r| !r.active && r.res.is_none()) {
            return Some(i);
        }
        if self.pool.len() as f64 >= self.max_population {
            return None;
        }
        let archive = self.residents.first().map_or(0, |r| r.archive);
        self.pool.push(Row { body: Body::new(archive, false), ..Row::default() });
        Some(self.pool.len() - 1)
    }

    /// A body becomes a resident: their outfit, their name, their face, their talk seed.
    pub(crate) fn dress(&mut self, i: usize, res: &Res) {
        let Some(row) = self.pool.get_mut(i) else { return };
        let p = &mut row.body;
        p.set_identity(res.archive, res.guard);
        p.gender = res.gender;
        p.name = res.name.clone();
        p.face = res.face;
        p.talk_seed = lw_seed(&[f64::from(text_seed(&res.id)), f64::from(0x74616c6b_u32)]) & 0x7fffffff;
        p.pickpocket_attempted = false;
        p.living = Some(res.id.clone());
        row.res = Some(res.clone());
    }

    pub(crate) fn free(&mut self, i: usize) {
        let Some(row) = self.pool.get_mut(i) else { return };
        row.active = false;
        row.schedule_enable = false;
        row.schedule_recycle = false;
        row.visible = false;
        row.arrival = false;
        row.paused = false;
        row.flee = None;
        row.side = 0.0;
        row.halt = false;
        if let Some(r) = row.res.take() {
            self.lag.remove(&r.id);
        }
        row.body.living = None;
    }

    pub(crate) fn take(&mut self, res: &Resident) {
        let d = self.day_of(self.now);
        self.taken.insert(res.id.clone(), d);
    }

    /// With the watch: a guard of it stands for them, this player's or another's.
    pub(crate) fn away(&self, res: &Resident) -> bool {
        self.lent.contains(&res.id) || self.peer_lent.contains(&res.id)
    }

    /// `lend(res)`: a resident lent to the watch - off the street while it stands, never taken for the day.
    pub fn lend(&mut self, res: &Resident) {
        self.lent.insert(res.id.clone());
        self.taken.remove(&res.id);
        for i in 0..self.pool.len() {
            if self.pool[i].res.as_ref().is_some_and(|r| r.id == res.id) {
                self.free(i);
            }
        }
    }

    /// `residentOf(id)`: today's resident by id - one of its people, a visitor, a crew's hand ashore - or none.
    pub fn resident_of(&mut self, id: &str) -> Option<Res> {
        let day = self.day_of(self.live_minute());
        let found = self.people_of(day).iter().find(|r| r.id == id).cloned();
        found.or_else(|| self.crew(id).map(|c| c.res.clone()))
    }

    /// `back(res)`: the guard gone with no body - the resident back to their day.
    pub fn back(&mut self, res: &Resident) {
        self.lent.remove(&res.id);
    }

    /// `peerLend(ids)`: the residents another player's watch stands for here.
    pub fn peer_lend(&mut self, ids: HashSet<String>) {
        let any = !ids.is_empty();
        self.peer_lent = ids;
        if any {
            for i in 0..self.pool.len() {
                if self.pool[i].res.as_ref().is_some_and(|r| self.peer_lent.contains(&r.id)) {
                    self.free(i);
                }
            }
        }
    }

    /// The clock's minute now: the street's own while it stands, the clock's own when it does not.
    pub(crate) fn live_minute(&self) -> f64 {
        self.host.clock()
    }

    /// Whether the street is still being stood after an arrival.
    pub(crate) fn standing(&self) -> bool {
        self.real_now <= self.arrival_until
    }

    /// `retire(row)`: a body taken off the street - its resident gone for the day.
    pub fn retire(&mut self, row: usize) -> bool {
        let Some(r) = self.pool.get(row) else { return false };
        if let Some(res) = r.res.clone() {
            self.take(&res);
        }
        self.free(row);
        true
    }

    /// A building's type by its key, or -1.
    pub fn type_of(&self, key: f64) -> f64 {
        self.places.types.get(key).unwrap_or(-1.0)
    }

    /// The meetings' beat on the town's clock: a round and a line, in its minutes.
    pub fn talk_beat(&self) -> (f64, f64) {
        (crate::lw_meetups::ROUND_S * self.base_rate(), crate::lw_meetups::line_minutes(self.base_rate()))
    }

    /// `patronOfSale(seed, t)`: the buyer a sale names - who holds the household's place it is dealt to that day.
    pub fn patron_of_sale(&mut self, seed: f64, t: f64) -> Option<Res> {
        let i = patron_of(seed, &self.residents_plain)?;
        let id = self.residents_plain.get(i)?.id.clone();
        let by = self.households_of(self.day_of(t) + PATRON_DELAY_DAYS);
        by.get(&id).cloned().flatten()
    }

    /// The days of the week a chapter's or the trade's news is told on, from its own first.
    pub(crate) fn told_today(&self, t: f64, w: u32, days: u32) -> bool {
        let d = ((self.day_of(t) % 7.0) + 7.0) % 7.0;
        GUILD_DAY_OFFSETS.iter().take(days as usize).any(|o| d == (f64::from(w) + o) % 7.0)
    }
}

/// Two kept lists the same one (both none, or one `Rc`).
pub(crate) fn same_rc<T>(a: &Option<Rc<T>>, b: &Option<Rc<T>>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => Rc::ptr_eq(a, b),
        _ => false,
    }
}

/// `walkGap(e, p)`: the gap from `p` to the box a walk's two ends make.
pub fn walk_gap(a: (f64, f64), b: (f64, f64), p: [f64; 3]) -> f64 {
    let gx = max(max(min(a.0, b.0) - p[0], 0.0), p[0] - max(a.0, b.0));
    let gz = max(max(min(a.1, b.1) - p[2], 0.0), p[2] - max(a.1, b.1));
    hypot(gx, gz)
}

/// `walkNear(e, t, p)`: how far from `p` one on a walk not searched yet would be at minute `t`, walked straight.
pub fn walk_near(a: (f64, f64), b: (f64, f64), t0: f64, t1: f64, t: f64, p: [f64; 3]) -> f64 {
    let f = max(0.0, min(1.0, (t - t0) / max(1e-6, t1 - t0)));
    hypot(a.0 + (b.0 - a.0) * f - p[0], a.1 + (b.1 - a.1) * f - p[2])
}

/// `keepUnits(wanted, circleOf, cap)`: who the street keeps - a unit as near as its nearest one (a circle
/// `TALK_PULL_M` nearer), nearest first, while the whole of it fits the cap.
pub fn keep_units(wanted: &[(Res, f64)], unit_of: &dyn Fn(&Resident) -> Option<Unit>, cap: f64) -> Vec<Res> {
    let mut units: Vec<(Unit, Vec<Res>, f64)> = Vec::new();
    for (res, d) in wanted {
        let c = unit_of(res);
        let d = if c.is_some() { d - TALK_PULL_M } else { *d };
        let key = c.unwrap_or(Unit::Alone(Rc::as_ptr(res) as usize));
        match units.iter_mut().find(|u| u.0 == key) {
            Some(u) => {
                u.1.push(res.clone());
                u.2 = min(u.2, d);
            }
            None => units.push((key, vec![res.clone()], d)),
        }
    }
    units.sort_by(|a, b| {
        let d = a.2 - b.2;
        if d != 0.0 && !d.is_nan() {
            crate::town_js::order(d)
        } else if a.1[0].id < b.1[0].id {
            std::cmp::Ordering::Less
        } else {
            std::cmp::Ordering::Greater
        }
    });
    let mut keep: Vec<Res> = Vec::new();
    for (_, res, _) in units {
        if (keep.len() + res.len()) as f64 <= cap {
            keep.extend(res);
        }
    }
    keep
}

/// A day's extra people and who holds each life.
pub(crate) type Holders = (Option<Rc<Vec<Res>>>, Rc<HashMap<String, Option<Res>>>);
