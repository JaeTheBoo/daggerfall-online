//! A captain: one step of a sea ship sailed by the client that stands her (`src/systems/naval/navalAI.js`
//! `stepCaptain` and every private rule it reaches). She keeps off the land and other hulls, picks who she fights, runs,
//! boards, and lays her guns. Bit for bit with the JS.
//!
//! The client decides (`src/systems/naval/navalAI.js` `stepCaptain`): the client that stands a ship (see `wire::claim_beats`) sails her,
//! picks her enemy, and draws her lay error from its own `random`. To own it the game server would run the captains
//! and say each ship's pose, mode and volleys; the readers would then fly the volleys from the word.
//!
//! The world is handed in ([`World`]): the water test, the law's notoriety, the draw, and what else is at sea. The
//! ship's hurt ([`Damage`]) is read, never changed here. Not ported: a ship's errand (`src/systems/naval/shipLife.js` `stepErrand`,
//! `moor`); a ship here has none and keeps the cruise.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use dfo_motor::jsmath::{asin, atan2, cos, exp, hypot, sin, sqrt, tan};

use crate::ballistics::{range_at, SHOT_GRAVITY};
use crate::damage::{HOLED_BONUS, SHIP_TOUGHNESS, WATERLINE_BAND};
use crate::gunnery::{
    aim_solution, battery_of, gun_of, hull_build, load_of, natural_shot, quat_of_yaw, ship_battery_weight, shot_gun,
    shot_id, Lay, Pose, Solution,
};
use crate::helm::{
    drift, forward_of_yaw, helm, hull_length, max_turn_rate, move_ship, off_run_of, steerage, turn_radius,
    turn_rate_at, velocity_of, wind_factor, wind_share, wrap_angle, SeaShip, CLOSE_HAULED, DECEL, HULL_HELM, OARS_TURN,
    STEER_PEAK_V, TURN_FLOOR, TURN_TAU,
};
use crate::js::Mulberry32;

const PI: f64 = std::f64::consts::PI;
const DEG: f64 = PI / 180.0;

pub const LOOKAHEAD_S: f64 = 22.0;
pub const LOOKAHEAD_MIN: f64 = 70.0;
pub const SCAN_STEP: f64 = 6.0;
pub const SCAN_MARGIN: f64 = 4.0;
pub const AVOID_SWINGS: [f64; 11] = [25.0, -25.0, 50.0, -50.0, 80.0, -80.0, 115.0, -115.0, 150.0, -150.0, 180.0];
pub const AVOID_HOLD_S: f64 = 3.0;
pub const NAV_EVERY_S: f64 = 0.25;
pub const BEAR_DEG: f64 = 13.0;
pub const BOW_BEAR: f64 = 11.0;
pub const RUN_OUT_S: f64 = 1.3;
pub const RUN_OUT_DEG: f64 = 30.0;
pub const BOW_RUN_OUT: f64 = 24.0;
pub const RUN_IN_DEG: f64 = 45.0;
pub const RUN_OUT_WAIT_S: f64 = 2.5;
pub const RUN_IN_S: f64 = 2.0;
pub const RUN_OUT_REACH: f64 = 0.92;
pub const POINT_BLANK: f64 = 0.4;
pub const TRACK_TAU: f64 = 0.5;
pub const TRACK_JUMP: f64 = 20.0;
pub const FIRE_EXTENT_K: f64 = 0.35;
pub const FIRE_EXTENT_SKILL: f64 = 0.65;
pub const NO_BEAR_S: f64 = 90.0;
pub const LAY_ERR: f64 = 0.9;
pub const AIM_FREEBOARD: f64 = 0.4;
pub const FRIEND_CLEAR: f64 = 6.0;
pub const ENGAGE_RANGE: f64 = 750.0;
pub const DISENGAGE: f64 = 1.35;
pub const CHASE_AWAY: f64 = 0.5;
pub const ABAFT_DEG: f64 = 110.0;
pub const CHASE_SHEER: f64 = 1.4;
pub const CHASE_MARGIN: f64 = 0.3;
pub const CHASE_MARK_S: f64 = 2.0;
pub const FLEE_RANGE: f64 = 320.0;
pub const CHASE_GIVE_UP_S: f64 = 150.0;
pub const CHASE_GAIN: f64 = 0.1;
pub const SPARE_S: f64 = 300.0;
pub const PIRATE_RUNS_AT: f64 = 0.3;
pub const GRAPPLE_RANGE: f64 = 28.0;
pub const GRAPPLE_GAP: f64 = 12.0;
pub const GRAPPLE_HULL: f64 = 0.35;
pub const GRAPPLE_STILL: f64 = 1.2;
pub const GRAPPLE_STILL_S: f64 = 15.0;
pub const GRAPPLE_CREW: f64 = 6.0;
/// BOARD_SAILS: the least sail coming alongside, and how far short of the berth she would stop.
pub const BOARD_SAILS_MIN: f64 = 0.3;
pub const BOARD_SAILS_FROM: f64 = 15.0;
pub const SWEEP_RANGE: f64 = 250.0;
pub const SWEEP_WAY: f64 = 1.4;
pub const ROUTE_STEP: f64 = 10.0;
pub const ROUTE_EVERY_S: f64 = 1.0;
pub const ROUTE_RETRY_S: f64 = 5.0;
pub const ROUTE_TURN: f64 = 15.0;
pub const ROUTE_DISTS: [f64; 7] = [60.0, 120.0, 200.0, 320.0, 480.0, 700.0, 1000.0];
pub const ROUTE_SWITCH: f64 = 1.2;
pub const ROUTE_SLIP: f64 = 50.0;
pub const WRECK_SPARE_S: f64 = 30.0;
pub const NAVY_HUNTS: f64 = 50.0;
pub const PROVOKED_S: f64 = 300.0;
pub const BOLD_SHARE: f64 = 0.25;
pub const WARY_ODDS: f64 = 1.25;
pub const PLAYER_GUN_SKILL: f64 = 0.6;
pub const DUEL_RANGE: f64 = 110.0;
pub const TURN_PER_VOLLEY: f64 = 90.0;
pub const HEAR_GUNS_M: f64 = 1600.0;
pub const HEAR_S: f64 = 40.0;
pub const AID_PRIORITY: f64 = 0.5;
pub const GUNS_SEEN_S: f64 = 20.0;
pub const RUN_ON_S: f64 = 60.0;
const TEMPER_SALT: u32 = 0x7e3a9e1d;
pub const TACK_MIN_S: f64 = 12.0;
pub const TACK_FLIP: f64 = 35.0;
pub const AVOID_SHIP_RANGE: f64 = 250.0;
pub const AVOID_SHIP_S: f64 = 25.0;
pub const AVOID_SHIP_CLEAR: f64 = 15.0;
pub const AVOID_SHIP_SWING: f64 = 60.0;
pub const AVOID_HEAD_ON: f64 = 22.5;
pub const TARGET_VEL_TAU: f64 = 1.0;
pub const PURSUIT_LEAD_S: f64 = 20.0;
pub const RANGE_BEND: f64 = 30.0;
pub const PRESENT_SAILS: f64 = 0.6;
pub const PRESENT_GAIN: f64 = 0.08;
pub const BEAR_COST_S: f64 = 1.0;
pub const SIDE_HOLD_S: f64 = 8.0;
pub const BOXED_SAILS: f64 = 0.3;
pub const FLEE_SPREAD: f64 = 60.0;
pub const WAYPOINT_DIST: [f64; 2] = [900.0, 2300.0];
pub const WAYPOINT_REACHED: f64 = 120.0;
pub const WAYPOINT_SOUND: f64 = 60.0;
pub const WAYPOINT_TRIES: usize = 12;
pub const CLOSE_FROM: f64 = 1.8;
pub const PRESENT_WITHIN: f64 = 0.92;
pub const BOW_SWING: f64 = 60.0;
pub const LAY_MIN_STEP: f64 = 1.0;
pub const GRAPE_CLOSE_M: f64 = 120.0;
pub const GRAPE_KEEP: f64 = 1.5;
/// `src/systems/naval/shipWatch.js`: by night a lit ship is seen this far, a dark one this far (m).
pub const NIGHT_LIT_SIGHT: f64 = 650.0;
pub const NIGHT_DARK_SIGHT: f64 = 220.0;
/// `src/systems/naval/navalBoarding.js` BERTH_GAP: the water between two hulls lying alongside (m).
pub const BERTH_GAP: f64 = 2.2;
/// `src/systems/naval/navalDamage.js` STRUCK_AT: the hull share a ship strikes at.
pub const STRUCK_AT: f64 = 0.25;
/// `src/systems/naval/navalGunnery.js`: the reload's figures.
pub const RELOAD_UNDERMANNED: f64 = 0.8;
pub const RELOAD_SINGLEHANDED: f64 = 1.4;
pub const BARREL_DROP_S: f64 = 1.2;
/// `src/systems/naval/shotKinds.js` SHOT_SWITCH: a loaded battery drawn and loaded again takes this share of the new load's reload.
pub const SHOT_SWITCH: f64 = 0.5;
/// `src/systems/naval/navalShips.js` BARREL.stock: the barrels a ship sails with.
pub const BARREL_STOCK: f64 = 4.0;
/// `src/systems/naval/etherShips.js` LEGEND_RELOAD_K: a `gunnery` legend's quicker guns.
pub const LEGEND_RELOAD_K: f64 = 0.7;

const LARGE_BOAT: i64 = 1;
const LARGE_GALLEY: i64 = 3;
const ROWBOAT: i64 = 0;

fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}
fn min(a: f64, b: f64) -> f64 {
    dfo_motor::jsmath::min(a, b)
}
fn max(a: f64, b: f64) -> f64 {
    dfo_motor::jsmath::max(a, b)
}
fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}
fn h2(a: f64, b: f64) -> f64 {
    hypot(&[a, b])
}
fn heading_to(from: [f64; 3], to: [f64; 3]) -> f64 {
    atan2(to[0] - from[0], to[2] - from[2])
}
/// A JS `Number.isFinite` on an optional number.
fn finite(x: Option<f64>) -> Option<f64> {
    x.filter(|v| v.is_finite())
}

/// A ship class's row (`src/systems/naval/navalShips.js` SHIP_CLASSES): the fields a captain reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShipClass {
    pub id: &'static str,
    pub faction: &'static str,
    pub hull: i64,
    pub hull_hp: f64,
    pub crew: f64,
    pub speed: f64,
    pub turn: f64,
    pub skill: f64,
    pub range: f64,
    pub flagship: bool,
    pub tactic: &'static str,
    /// Her guns' reload scale: a `gunnery` legend's LEGEND_RELOAD_K (`src/systems/naval/etherShips.js` legendOfClass), else 1.
    pub reload_k: f64,
}

const fn class(
    id: &'static str,
    faction: &'static str,
    hull: i64,
    n: [f64; 6],
    flagship: bool,
    tactic: &'static str,
    reload_k: f64,
) -> ShipClass {
    ShipClass {
        id,
        faction,
        hull,
        hull_hp: n[0],
        crew: n[1],
        speed: n[2],
        turn: n[3],
        skill: n[4],
        range: n[5],
        flagship,
        tactic,
        reload_k,
    }
}

/// SHIP_CLASSES in the JS's order: hull points (toughened), crew, way, turn, skill, range.
pub const SHIP_CLASSES: [ShipClass; 17] = [
    class("pirateSloop", "pirate", 1, [264.0, 10.0, 4.6, 16.0, 0.45, 50.0], false, "broadside", 1.0),
    class("pirateBrig", "pirate", 2, [605.0, 22.0, 7.6, 9.0, 0.55, 95.0], false, "broadside", 1.0),
    class("pirateGalley", "pirate", 3, [707.0, 40.0, 6.6, 8.0, 0.5, 80.0], false, "bow", 1.0),
    class("pirateFlagship", "pirate", 4, [1030.0, 34.0, 6.4, 6.0, 0.7, 110.0], true, "broadside", 1.0),
    class("merchantCoaster", "merchant", 1, [216.0, 5.0, 4.0, 13.0, 0.25, 60.0], false, "broadside", 1.0),
    class("merchantGalleon", "merchant", 2, [538.0, 14.0, 6.5, 8.0, 0.3, 110.0], false, "broadside", 1.0),
    class("merchantCarrack", "merchant", 4, [806.0, 18.0, 5.4, 5.0, 0.3, 120.0], false, "broadside", 1.0),
    class("navyCutter", "navy", 2, [672.0, 26.0, 8.0, 10.0, 0.75, 90.0], false, "broadside", 1.0),
    class("navyGalley", "navy", 3, [832.0, 60.0, 6.8, 9.0, 0.7, 70.0], false, "bow", 1.0),
    class("legendWake", "pirate", 2, [1210.0, 34.0, 9.4, 12.0, 0.85, 95.0], false, "broadside", 1.0),
    class("legendQueen", "pirate", 4, [2150.0, 48.0, 6.6, 6.0, 0.8, 115.0], false, "broadside", 1.0),
    class("legendHunger", "pirate", 3, [1664.0, 120.0, 7.2, 9.0, 0.75, 75.0], false, "bow", 1.0),
    class("legendLantern", "pirate", 2, [1344.0, 40.0, 8.8, 11.0, 0.9, 100.0], false, "broadside", 1.0),
    class("legendRegent", "pirate", 4, [2867.0, 60.0, 6.8, 6.0, 0.95, 125.0], false, "broadside", LEGEND_RELOAD_K),
    class("legendStarless", "pirate", 4, [3226.0, 70.0, 7.4, 7.0, 0.92, 120.0], false, "broadside", 1.0),
    class("fishingSkiff", "merchant", 0, [77.0, 2.0, 1.8, 24.0, 0.1, 50.0], false, "broadside", 1.0),
    class("fishingSmack", "merchant", 1, [192.0, 4.0, 3.6, 14.0, 0.15, 50.0], false, "broadside", 1.0),
];

/// A class by its id (`classById`).
pub fn class_by_id(id: &str) -> Option<&'static ShipClass> {
    SHIP_CLASSES.iter().find(|c| c.id == id)
}

/// The rest of a hull's build a captain reads (`src/systems/naval/navalShips.js` HULL_BUILDS): her hull points, her freeboard's top
/// over the sea, and her rig as one band of height (`rigBand`; none for a hull with no rig).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HullMore {
    pub hull_hp: f64,
    pub top: f64,
    pub rig: Option<[f64; 2]>,
}

/// By hull: Rowboat, Large Boat, Small Ship, Large Galley, Carrack.
pub const HULL_MORE: [HullMore; 5] = [
    HullMore { hull_hp: 96.0, top: 0.78, rig: None },
    HullMore { hull_hp: 240.0, top: 2.59, rig: Some([2.72, 8.87]) },
    HullMore { hull_hp: 672.0, top: 12.3, rig: Some([12.3, 17.915543308384244]) },
    HullMore { hull_hp: 832.0, top: 14.09, rig: Some([17.0, 36.9]) },
    HullMore { hull_hp: 896.0, top: 11.55, rig: Some([11.55, 20.91]) },
];

/// A hull's more; an unknown hull reads the Rowboat's, as `hullBuild` does.
pub fn hull_more(hull: i64) -> &'static HullMore {
    usize::try_from(hull).ok().and_then(|h| HULL_MORE.get(h)).unwrap_or(&HULL_MORE[0])
}

/// The reload of a battery (`reloadSeconds`): its load's, slower as her men fall; 0 for no gun.
pub fn reload_seconds(gun_kind: &str, crew_share: f64, crewed: bool, shot: Option<&str>) -> f64 {
    let Some(row) = gun_of(gun_kind) else { return 0.0 };
    if gun_kind == "barrel" {
        return BARREL_DROP_S;
    }
    let g = shot_gun(gun_kind, row, load_of(gun_kind, shot));
    if !crewed {
        return g.reload * RELOAD_SINGLEHANDED;
    }
    g.reload * (1.0 + RELOAD_UNDERMANNED * (1.0 - clamp(crew_share, 0.0, 1.0)))
}

const SIDES: [&str; 4] = ["starboard", "port", "bow", "stern"];
fn side_ix(side: &str) -> usize {
    SIDES.iter().position(|s| *s == side).unwrap_or(3)
}
/// The load group of a side (`loadGroupOf`): the broadsides, the bow, the stern.
fn group_ix(side: &str) -> usize {
    match side {
        "starboard" | "port" => 0,
        "bow" => 1,
        _ => 2,
    }
}

/// One ship's gun deck (`src/systems/naval/navalGunnery.js` createGunDeck), crewed: each battery's clock, the barrels, the brace, and
/// each load group's load (`None` its bores' own).
#[derive(Debug, Clone, PartialEq)]
pub struct GunDeck {
    pub hull: i64,
    pub clocks: [f64; 4],
    pub length: [f64; 4],
    pub barrels: f64,
    pub braced: bool,
    pub loads: [Option<&'static str>; 3],
    /// `reloadScale()`: the legend's quicker guns.
    pub reload_scale: f64,
}

impl GunDeck {
    pub fn new(hull: i64, reload_scale: f64) -> Self {
        GunDeck {
            hull,
            clocks: [0.0; 4],
            length: [1.0; 4],
            barrels: BARREL_STOCK,
            braced: false,
            loads: [None; 3],
            reload_scale,
        }
    }
    fn scale_now(&self) -> f64 {
        let v = if self.reload_scale.is_nan() || self.reload_scale == 0.0 { 1.0 } else { self.reload_scale };
        max(0.5, min(1.5, v))
    }
    /// The seconds left on a battery.
    pub fn left(&self, side: &str) -> f64 {
        self.clocks[side_ix(side)]
    }
    /// The load `side` fires (`None`: no guns there, or the barrels).
    pub fn load(&self, side: &str) -> Option<&'static str> {
        let (gun, _) = battery_of(self.hull, side)?;
        load_of(gun, self.loads[group_ix(side)])
    }
    /// Whether a battery can fire.
    pub fn ready(&self, side: &str) -> bool {
        let Some((gun, _)) = battery_of(self.hull, side) else { return false };
        if self.braced || self.clocks[side_ix(side)] > 0.0 {
            return false;
        }
        gun != "barrel" || self.barrels > 0.0
    }
    /// A battery fired: its reload starts.
    pub fn fired(&mut self, side: &str, crew_share: f64) {
        let Some((gun, _)) = battery_of(self.hull, side) else { return };
        let s = reload_seconds(gun, crew_share, true, self.load(side))
            * if gun == "barrel" { 1.0 } else { self.scale_now() };
        let i = side_ix(side);
        self.clocks[i] = s;
        self.length[i] = if s == 0.0 || s.is_nan() { 1.0 } else { s };
        if gun == "barrel" {
            self.barrels = max(0.0, self.barrels - 1.0);
        }
    }
    /// Load `side`'s group with `shot` (`setLoad`); false when nothing changed.
    pub fn set_load(&mut self, side: &str, shot: &str, crew_share: f64) -> bool {
        let group = group_ix(side);
        let sides: &[&str] = if group == 0 {
            &["starboard", "port"]
        } else if group == 1 {
            &["bow"]
        } else {
            &["stern"]
        };
        let armed: Vec<(&str, &'static str)> = sides
            .iter()
            .filter_map(|x| battery_of(self.hull, x).filter(|b| b.0 != "barrel").map(|b| (*x, b.0)))
            .collect();
        if armed.is_empty() {
            return false;
        }
        let next = shot_id(shot);
        if armed.iter().all(|(x, _)| self.load(x) == Some(next)) {
            return false;
        }
        for (x, gun) in &armed {
            let was = reload_seconds(gun, crew_share, true, self.load(x));
            let now = reload_seconds(gun, crew_share, true, Some(next));
            let i = side_ix(x);
            if self.clocks[i] > 0.0 {
                let k = now / if was == 0.0 || was.is_nan() { 1.0 } else { was };
                self.clocks[i] *= k;
                self.length[i] *= k;
            } else {
                let t = SHOT_SWITCH * now * self.scale_now();
                self.clocks[i] = t;
                self.length[i] = if t == 0.0 || t.is_nan() { 1.0 } else { t };
            }
        }
        self.loads[group] = if armed.iter().all(|(_, g)| natural_shot(g) == next) { None } else { Some(next) };
        true
    }
    /// The clocks run, but not while the crew holds on.
    pub fn step(&mut self, dt: f64) {
        if self.braced {
            return;
        }
        for c in &mut self.clocks {
            if *c > 0.0 {
                *c = max(0.0, *c - max(0.0, dt));
            }
        }
    }
}

/// A ship's hurt as the captain reads it (`src/systems/naval/navalDamage.js` createShipDamage): her state, her hull and men, and the way
/// her canvas left allows (`wayShare`).
#[derive(Debug, Clone, PartialEq)]
pub struct Damage {
    pub state: String,
    pub hull: f64,
    pub max_hull: f64,
    pub crew: f64,
    pub max_crew: f64,
    pub way_share: f64,
}

impl Damage {
    pub fn hull_share(&self) -> f64 {
        self.hull / self.max_hull
    }
    pub fn crew_share(&self) -> f64 {
        if self.max_crew > 0.0 {
            self.crew / self.max_crew
        } else {
            1.0
        }
    }
}

/// A ship's measure, what one ship is sized against another by (`fightingPower`'s answer).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FighterMeasure {
    pub hull: i64,
    pub hull_hp: f64,
    pub hull_share: f64,
    pub crew_share: f64,
    pub crew: f64,
    pub strikes: bool,
    pub skill: f64,
    pub range: f64,
    pub turn: f64,
    pub crewed: bool,
    pub tactic: &'static str,
    pub player: bool,
}

/// What `fightingPower` is asked: its defaults are [`FighterSpec::new`]'s.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FighterSpec {
    pub hull: i64,
    pub hull_hp: f64,
    pub hull_share: f64,
    pub crew_share: f64,
    pub crew: f64,
    pub strikes: bool,
    pub skill: f64,
    pub range: Option<f64>,
    pub turn: Option<f64>,
    pub crewed: bool,
    pub tactic: Option<&'static str>,
    pub player: bool,
}

impl FighterSpec {
    pub fn new(hull: i64, hull_hp: f64) -> Self {
        FighterSpec {
            hull,
            hull_hp,
            hull_share: 1.0,
            crew_share: 1.0,
            crew: 0.0,
            strikes: false,
            skill: PLAYER_GUN_SKILL,
            range: None,
            turn: None,
            crewed: true,
            tactic: None,
            player: false,
        }
    }
}

/// A ship's fighting power (`fightingPower`).
pub fn fighting_power(o: FighterSpec) -> FighterMeasure {
    FighterMeasure {
        hull: o.hull,
        hull_hp: max(0.0, o.hull_hp),
        hull_share: clamp(o.hull_share, 0.0, 1.0),
        crew_share: clamp(o.crew_share, 0.0, 1.0),
        crew: max(0.0, o.crew),
        strikes: o.strikes,
        skill: o.skill,
        range: o.range.unwrap_or_else(|| range_of_hull(o.hull)),
        turn: o.turn.unwrap_or_else(|| turn_of_hull(o.hull)),
        crewed: o.crewed,
        tactic: o.tactic.unwrap_or(if o.hull == LARGE_GALLEY { "bow" } else { "broadside" }),
        player: o.player,
    }
}

/// The nearest range any captain of a hull fights at (`rangeOfHull`).
pub fn range_of_hull(hull: i64) -> f64 {
    let on: Vec<f64> = SHIP_CLASSES.iter().filter(|c| c.hull == hull).map(|c| c.range).collect();
    let all: Vec<f64> = if on.is_empty() { SHIP_CLASSES.iter().map(|c| c.range).collect() } else { on };
    all.into_iter().fold(f64::INFINITY, min)
}

/// A hull's own turn at the steerage's peak (`turnOfHull`).
pub fn turn_of_hull(hull: i64) -> f64 {
    let helm = usize::try_from(hull).ok().and_then(|h| HULL_HELM.get(h)).copied().unwrap_or(1.0);
    max(if hull == LARGE_GALLEY { OARS_TURN } else { TURN_FLOOR }, helm * steerage(STEER_PEAK_V))
}

/// A class's power fresh from port (`classPower`).
pub fn class_power(cls: &ShipClass) -> FighterMeasure {
    let probe = sea_ship_of(cls, [0.0; 3], 0.0);
    fighting_power(FighterSpec {
        crew: cls.crew,
        strikes: cls.crew > 0.0,
        skill: cls.skill,
        range: Some(cls.range),
        turn: Some(turn_rate_at(&probe, cls.speed) / DEG),
        tactic: Some(cls.tactic),
        ..FighterSpec::new(cls.hull, cls.hull_hp)
    })
}

/// A hit share's key: the gun, its muzzles' height, the crew's skill (as bits) and the hull it strikes.
type HitKey = (&'static str, u64, u64, i64);

thread_local! {
    static LAY_MIN: RefCell<HashMap<(i64, &'static str, i64), f64>> = RefCell::new(HashMap::new());
    static HIT_SHARE: RefCell<HashMap<HitKey, f64>> = RefCell::new(HashMap::new());
}

/// The time `a` needs to make `b` strike (s): her hull or her last man, whichever her fire does first (`strikeTime`).
pub fn strike_time(a: &FighterMeasure, b: &FighterMeasure) -> f64 {
    let sides: &[&'static str] = if a.tactic == "bow" { &["bow", "starboard"] } else { &["starboard"] };
    let (mut hull, mut men) = (0.0, 0.0);
    for side in sides {
        let Some((gun, muzzles)) = battery_of(a.hull, side) else { continue };
        if lay_min(a.hull, side, b.hull) > b.range {
            continue;
        }
        let Some(g) = gun_of(gun) else { continue };
        let balls = muzzles.len() as f64
            / sides.len() as f64
            / (reload_seconds(gun, a.crew_share, a.crewed, None) + TURN_PER_VOLLEY / max(1.0, a.turn));
        let hits = balls * hit_share(gun, &muzzles, a.skill, b.hull);
        let w = ship_battery_weight(a.hull, side, a.player);
        hull += hits * g.hull * w * (1.0 + HOLED_BONUS * min(1.0, WATERLINE_BAND / hull_more(b.hull).top));
        men += (hits * g.crew) / SHIP_TOUGHNESS;
    }
    let by_hull = if hull > 0.0 { (b.hull_hp * max(0.0, b.hull_share - STRUCK_AT)) / hull } else { f64::INFINITY };
    let by_men = if b.strikes && men > 0.0 { b.crew / men } else { f64::INFINITY };
    min(by_hull, by_men)
}

/// `a`'s odds against `b` (`odds`): how many times sooner she makes `b` strike than `b` her.
pub fn odds(a: &FighterMeasure, b: &FighterMeasure) -> f64 {
    let mine = strike_time(a, b);
    let theirs = strike_time(b, a);
    if mine == theirs {
        return 1.0;
    }
    if mine == 0.0 || theirs == f64::INFINITY {
        f64::INFINITY
    } else {
        theirs / mine
    }
}

/// The share of a battery's balls that strike a hull at DUEL_RANGE (`hitShare`), kept once reckoned.
pub fn hit_share(gun: &'static str, muzzles: &[[f64; 3]], skill: f64, target_hull: i64) -> f64 {
    let my = muzzles.first().map_or(f64::NAN, |m| m[1]);
    let key = (gun, my.to_bits(), skill.to_bits(), target_hull);
    if let Some(s) = HIT_SHARE.with(|m| m.borrow().get(&key).copied()) {
        return s;
    }
    let Some(g) = gun_of(gun) else { return 0.0 };
    let b = hull_build(target_hull);
    let more = hull_more(target_hull);
    let k = clamp(1.5 - skill, 0.4, 1.5);
    let r = DUEL_RANGE;
    let t = r / g.speed;
    let aim_y = more.top * AIM_FREEBOARD;
    let fall = max(0.02, (0.5 * SHOT_GRAVITY * t + (my - aim_y) / t) / g.speed);
    let deep = more.top / fall + 2.0 * b.half_width;
    let err = r * h2(0.5 * LAY_ERR * (1.0 - skill), tan(g.pitch_spread * k * DEG) / fall);
    let half_len = (b.bow_z - b.aft_z) / 2.0;
    let across = r * tan(g.yaw_spread * k * DEG) + half_len * (FIRE_EXTENT_K + FIRE_EXTENT_SKILL * (1.0 - skill));
    let s = min(1.0, deep / (2.0 * err)) * min(1.0, half_len / across);
    HIT_SHARE.with(|m| m.borrow_mut().insert(key, s));
    s
}

/// A battery's dead zone on a hull (`layMin`): the shortest range its lay passes through her; kept once sounded.
pub fn lay_min(hull: i64, side: &'static str, target_hull: i64) -> f64 {
    let key = (hull, side, target_hull);
    if let Some(m) = LAY_MIN.with(|c| c.borrow().get(&key).copied()) {
        return m;
    }
    let mut m = 0.0;
    if let Some((gun, muzzles)) = battery_of(hull, side).filter(|b| b.0 != "barrel") {
        let more = hull_more(target_hull);
        let rig = if gun == "chain" { more.rig } else { None };
        let band = rig.unwrap_or([0.0, more.top]);
        let aim_y = match rig {
            Some(r) => (r[0] + r[1]) / 2.0,
            None => more.top * AIM_FREEBOARD,
        };
        if let (Some(g), Some(m0)) = (gun_of(gun), muzzles.first()) {
            let reach = range_at(g.max_el * DEG, g.speed, m0[1], SHOT_GRAVITY);
            let dir = match side {
                "starboard" => [1.0, 0.0],
                "port" => [-1.0, 0.0],
                "bow" => [0.0, 1.0],
                _ => [0.0, -1.0],
            };
            let pose = Pose { position: [0.0; 3], rotation: quat_of_yaw(0.0), velocity: Some([0.0; 3]), hull };
            m = reach;
            let mut r = LAY_MIN_STEP;
            while r < reach {
                let at = [dir[0] * r, 0.0, dir[1] * r];
                let lay = Lay { target: Some(at), target_y: Some(aim_y), ..Lay::default() };
                if aim_solution(&pose, side, 0.0, &lay).is_some_and(|sol| lay_passes(&sol, at, band)) {
                    m = r;
                    break;
                }
                r += LAY_MIN_STEP;
            }
        }
    }
    LAY_MIN.with(|c| c.borrow_mut().insert(key, m));
    m
}

/// Whether a lay's middle gun passes through the height band where it comes abreast of `at` (`layPasses`).
pub fn lay_passes(solution: &Solution, at: [f64; 3], band: [f64; 2]) -> bool {
    let Some(&(p0, v0)) = solution.launches.get(solution.launches.len() >> 1) else { return false };
    let along = v0[0] * solution.dir[0] + v0[2] * solution.dir[2];
    let x = (at[0] - p0[0]) * solution.dir[0] + (at[2] - p0[2]) * solution.dir[2];
    if !(along > 1e-6) || !(x > 0.0) {
        return false;
    }
    let t = x / along;
    let y = p0[1] + v0[1] * t - 0.5 * SHOT_GRAVITY * t * t;
    y >= band[0] - 0.25 && y <= band[1]
}

/// A battery's reach from her deck (`batteryReach`): 0 for none, or a barrel.
pub fn battery_reach(cap: &Captain, side: &str, sea_y: f64) -> f64 {
    let Some((gun, muzzles)) = battery_of(cap.ship.hull, side) else { return 0.0 };
    if gun == "barrel" {
        return 0.0;
    }
    let (Some(row), Some(m0)) = (gun_of(gun), muzzles.first()) else { return 0.0 };
    let g = shot_gun(gun, row, cap.guns.load(side));
    range_at(g.max_el * DEG, g.speed, m0[1] + (cap.ship.pos[1] - sea_y), SHOT_GRAVITY)
}

/// A captain's temper off her class and seed (`temperOf`).
pub fn temper_of(cls: &ShipClass, seed: u32, bold: f64) -> &'static str {
    if cls.faction == "merchant" {
        return "peaceful";
    }
    if cls.faction == "navy" {
        return "dutiful";
    }
    if cls.flagship {
        return "bold";
    }
    if Mulberry32::new(seed ^ TEMPER_SALT).next_f64() < bold {
        "bold"
    } else {
        "wary"
    }
}

/// How far a lookout sees by night (`src/systems/naval/shipWatch.js` nightSight).
pub fn night_sight(range: f64, night: bool, lit: bool) -> f64 {
    if !night {
        return range;
    }
    min(range, if lit { NIGHT_LIT_SIGHT } else { NIGHT_DARK_SIGHT })
}

/// The open water between two hulls on the flat (`hullGap`, `src/systems/naval/navalShips.js` flatHull and flatGap).
pub fn hull_gap(
    a_pos: [f64; 3],
    a_yaw: f64,
    a_hull: Option<i64>,
    b_pos: [f64; 3],
    b_yaw: Option<f64>,
    b_hull: Option<i64>,
) -> f64 {
    let flat = |pos: [f64; 3], yaw: f64, hull: i64| {
        let b = hull_build(hull);
        let f = [sin(yaw), cos(yaw)];
        let mid = (b.bow_z + b.aft_z) / 2.0;
        ([pos[0] + f[0] * mid, pos[2] + f[1] * mid], f, [f[1], -f[0]], (b.bow_z - b.aft_z) / 2.0, b.half_width)
    };
    let a = flat(a_pos, a_yaw, a_hull.unwrap_or(LARGE_BOAT));
    let b = flat(b_pos, b_yaw.unwrap_or(0.0), b_hull.unwrap_or(LARGE_BOAT));
    let d = [b.0[0] - a.0[0], b.0[1] - a.0[1]];
    let mut gap = f64::NEG_INFINITY;
    for u in [a.1, a.2, b.1, b.2] {
        let ra = a.3 * (a.1[0] * u[0] + a.1[1] * u[1]).abs() + a.4 * (a.2[0] * u[0] + a.2[1] * u[1]).abs();
        let rb = b.3 * (b.1[0] * u[0] + b.1[1] * u[1]).abs() + b.4 * (b.2[0] * u[0] + b.2[1] * u[1]).abs();
        gap = max(gap, (d[0] * u[0] + d[1] * u[1]).abs() - ra - rb);
    }
    gap
}

/// Whether a course is clear (`courseClear`): soundings every `step` m from `from` out to `dist` (twice as far apart
/// past `near`), each on the line and `half` m either side.
#[allow(clippy::too_many_arguments)]
pub fn course_clear(
    pos: [f64; 3],
    yaw: f64,
    dist: f64,
    is_water: &dyn Fn(f64, f64) -> bool,
    half: f64,
    from: f64,
    near: f64,
    step: f64,
) -> bool {
    if !dist.is_finite() || !from.is_finite() || !(step > 0.0) {
        return false;
    }
    let f = forward_of_yaw(yaw);
    let r = [f[2], 0.0, -f[0]];
    let mut s = max(0.0, from);
    loop {
        let x = pos[0] + f[0] * s;
        let z = pos[2] + f[2] * s;
        if !is_water(x, z) || !is_water(x + r[0] * half, z + r[2] * half) || !is_water(x - r[0] * half, z - r[2] * half)
        {
            return false;
        }
        if s >= dist {
            return true;
        }
        s = min(dist, s + if s < near { step } else { step * 2.0 });
    }
}

/// The bearing of a point off a ship's bow (+ starboard) and its distance on the flat (`bearingTo`).
pub fn bearing_to(ship: &SeaShip, p: [f64; 3]) -> (f64, f64) {
    let dx = p[0] - ship.pos[0];
    let dz = p[2] - ship.pos[2];
    (wrap_angle(atan2(dx, dz) - ship.yaw), h2(dx, dz))
}

/// Where to lay for a moving enemy: its position after the flight (`leadPoint`).
pub fn lead_point(from: [f64; 3], target: [f64; 3], rel: [f64; 3], speed: f64) -> [f64; 3] {
    let mut p = target;
    for _ in 0..3 {
        let d = h2(p[0] - from[0], p[2] - from[2]);
        let t = d / max(1.0, speed * 0.97);
        p = [target[0] + rel[0] * t, target[1], target[2] + rel[2] * t];
    }
    p
}

/// The course that meets a target (`intercept`): `(heading, point)`.
pub fn intercept(from: [f64; 3], speed: f64, target: [f64; 3], vel: Option<[f64; 3]>) -> (f64, [f64; 3]) {
    let p = [target[0] - from[0], target[2] - from[2]];
    let v = vel.map_or([0.0, 0.0], |v| [v[0], v[2]]);
    let s = max(0.5, speed);
    let a = v[0] * v[0] + v[1] * v[1] - s * s;
    let b = 2.0 * (p[0] * v[0] + p[1] * v[1]);
    let c = p[0] * p[0] + p[1] * p[1];
    let mut t = None;
    if a.abs() < 1e-9 {
        if b < 0.0 {
            t = Some(-c / b);
        }
    } else {
        let disc = b * b - 4.0 * a * c;
        if disc >= 0.0 {
            let q = sqrt(disc);
            let roots: Vec<f64> =
                [(-b - q) / (2.0 * a), (-b + q) / (2.0 * a)].into_iter().filter(|r| *r > 0.0).collect();
            if !roots.is_empty() {
                t = Some(roots.into_iter().fold(f64::INFINITY, min));
            }
        }
    }
    let t = t.unwrap_or_else(|| min(PURSUIT_LEAD_S, sqrt(c) / s));
    let point = [target[0] + v[0] * t, target[1], target[2] + v[1] * t];
    (heading_to(from, point), point)
}

/// The heading nearest `want` a ship can sail (`sailable`).
pub fn sailable(hull: i64, want: f64, wind: Option<[f64; 3]>) -> f64 {
    let w = wind.unwrap_or([0.0; 3]);
    let wl = h2(w[0], w[2]);
    if hull == ROWBOAT {
        return want;
    }
    if hull == LARGE_GALLEY || wl < 1e-6 || off_run_of(want, wind) <= CLOSE_HAULED * DEG {
        return want;
    }
    let eye = wrap_angle(atan2(w[0], w[2]) + PI);
    wrap_angle(eye + (if wrap_angle(want - eye) >= 0.0 { 1.0 } else { -1.0 }) * (180.0 - CLOSE_HAULED) * DEG)
}

/// A hull's reach for passing clear (`passReach`).
fn pass_reach(hull: i64) -> f64 {
    let b = hull_build(hull);
    0.5 * (b.half_width + (b.bow_z - b.aft_z) / 2.0)
}

/// Running: the fastest point of sail within FLEE_SPREAD of dead away from `from` (`fleeCourse`).
fn flee_course(ship: &SeaShip, from: [f64; 3], wind: Option<[f64; 3]>) -> Plan {
    let away = heading_to(from, ship.pos);
    let (mut best, mut best_v) = (away, f64::NEG_INFINITY);
    let mut k = -FLEE_SPREAD;
    while k <= FLEE_SPREAD {
        let h = wrap_angle(away + k * DEG);
        let v = wind_factor(off_run_of(h, wind)) * cos(k * DEG);
        if v > best_v + 1e-9 {
            best_v = v;
            best = h;
        }
        k += 15.0;
    }
    Plan::new(best, None, 1.0)
}

/// One gunfire heard (`world.gunfire`).
#[derive(Debug, Clone, PartialEq)]
pub struct Gunfire {
    pub pos: [f64; 3],
    pub at: f64,
    pub by: String,
}

/// A contact's `power` word: a measure, or a bare number (an older word's), read off her hull as she stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PowerWord {
    Measure(FighterMeasure),
    Number,
}

/// What a contact's own captain shows the others (`contact.ship`, the live ship in the JS): taken just before the
/// step that reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct ShipView {
    pub id: String,
    pub faction: &'static str,
    pub temper: &'static str,
    pub crown: Option<String>,
    pub provoked: HashMap<String, f64>,
    pub mode: &'static str,
    pub target: Option<String>,
    pub power: FighterMeasure,
    pub hull_share: f64,
}

/// A contact at sea (`world.contacts`): a player's boat (`player`) or a ship.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Contact {
    pub id: String,
    pub player: bool,
    pub faction: Option<String>,
    pub pos: [f64; 3],
    pub vel: Option<[f64; 3]>,
    pub speed: Option<f64>,
    pub yaw: Option<f64>,
    pub hull: Option<i64>,
    pub hull_share: Option<f64>,
    pub crippled: bool,
    pub peer: bool,
    pub boarders: Option<bool>,
    pub lit: bool,
    pub gone: bool,
    pub struck: bool,
    pub struck_to: Option<String>,
    /// A peer's own notoriety (the JS's `contact.notoriety(crown)`, here one number for every crown).
    pub notoriety: Option<f64>,
    pub power: Option<PowerWord>,
    pub ship: Option<ShipView>,
}

/// The world a captain steps in.
pub struct World<'a> {
    pub now: f64,
    pub dt: f64,
    pub sea_y: f64,
    /// Where the wind blows to, its length the strength.
    pub wind: Option<[f64; 3]>,
    pub night: bool,
    pub contacts: &'a [Contact],
    pub gunfire: &'a [Gunfire],
    /// `world.boarders`: `Some(false)` the Boarders setting off.
    pub boarders: Option<bool>,
    /// `isWater(x, z, hull)`.
    pub is_water: &'a dyn Fn(f64, f64, i64) -> bool,
    /// The player's notoriety in a crown's waters.
    pub notoriety: &'a dyn Fn(Option<&str>) -> f64,
    /// A draw in [0, 1).
    pub random: &'a mut dyn FnMut() -> f64,
}

/// One volley a captain fires.
#[derive(Debug, Clone, PartialEq)]
pub struct CaptainVolley {
    pub side: &'static str,
    pub solution: Solution,
}

/// What one step answers (`{ volleys, barrels, grapple, runOuts }`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CaptainOut {
    pub volleys: Vec<CaptainVolley>,
    pub barrels: Vec<Solution>,
    pub grapple: Option<String>,
    pub run_outs: Vec<&'static str>,
}

/// A course a captain plans this step.
#[derive(Debug, Clone, PartialEq)]
struct Plan {
    want: f64,
    goal: Option<[f64; 3]>,
    sails: f64,
    sweeps: Option<f64>,
    sailable: bool,
    track: bool,
    berthing: bool,
}

impl Plan {
    fn new(want: f64, goal: Option<[f64; 3]>, sails: f64) -> Self {
        Plan { want, goal, sails, sweeps: None, sailable: false, track: false, berthing: false }
    }
}

/// The side she presents and when she weighed it (`ship.present`).
#[derive(Debug, Clone, PartialEq)]
pub struct Present {
    pub side: &'static str,
    pub at: f64,
    pub lays: bool,
}

/// The chase's tally (`ship.chase`): its marks `(clock, distance)`.
#[derive(Debug, Clone, PartialEq)]
pub struct Chase {
    pub id: String,
    pub since: f64,
    pub marks: Vec<(f64, f64)>,
}

/// Her way round the land to a berth (`ship.route`).
#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub goal: [f64; 3],
    pub wp: Option<[f64; 3]>,
    pub at: f64,
    pub lost: bool,
}

/// Where she runs on from by night (`ship.runOn`).
#[derive(Debug, Clone, PartialEq)]
pub struct RunOn {
    pub id: String,
    pub pos: [f64; 3],
    pub until: f64,
}

/// A sea ship's captain and her state (`createSeaShip`): her helm in [`SeaShip`], the rest here.
#[derive(Debug, Clone, PartialEq)]
pub struct Captain {
    pub id: String,
    pub cls: &'static ShipClass,
    /// `names.crown`: the crown whose waters a navy keeps.
    pub crown: Option<String>,
    pub temper: &'static str,
    pub ship: SeaShip,
    pub damage: Damage,
    pub guns: GunDeck,
    pub sails_want: f64,
    pub clock: f64,
    pub mode: &'static str,
    pub target: Option<String>,
    pub waypoint: Option<[f64; 2]>,
    pub lashed: Option<String>,
    pub heard: Option<Gunfire>,
    pub run_on: Option<RunOn>,
    /// A raider's own lookout (m) and her course (`[x, z]`).
    pub sight: Option<f64>,
    pub course: Option<[f64; 2]>,
    pub provoked: HashMap<String, f64>,
    pub still_for: HashMap<String, f64>,
    pub spare: HashMap<String, f64>,
    /// The lookout's swing off the land (degrees) and how long the course she swung from has sounded clear.
    pub avoid_swing: f64,
    pub avoid_clear_for: f64,
    /// The tack she beats on: `(side, since)`.
    pub tack: Option<(f64, f64)>,
    pub chase: Option<Chase>,
    /// The enemy's way smoothed: `(id, v)`.
    pub tvel: Option<(String, [f64; 3])>,
    pub present: Option<Present>,
    /// The wreck she watches: `(id, since)`.
    pub wreck: Option<(String, f64)>,
    pub berth_side: f64,
    /// A boarding's tally: `(id, since, best)`.
    pub approach: Option<(String, f64, f64)>,
    pub route: Option<Route>,
    pub want_prev: Option<f64>,
    pub want_rate: f64,
    pub run_out: HashMap<&'static str, f64>,
    pub run_in: HashMap<&'static str, f64>,
    pub boarded: bool,
    pub adrift: bool,
    pub last_fire: f64,
}

fn sea_ship_of(cls: &ShipClass, pos: [f64; 3], yaw: f64) -> SeaShip {
    SeaShip {
        hull: cls.hull,
        cls_speed: cls.speed,
        cls_turn: cls.turn,
        pos,
        yaw: wrap_angle(yaw),
        speed: 0.0,
        turn_now: 0.0,
        sails: 1.0,
        heel: 0.0,
        yaw_rate: 0.0,
        heel_vel: 0.0,
        sweeps: 0.0,
        aground: 0.0,
        turn_way: None,
        avoid_heading: None,
        avoid_dir: 0.0,
        avoid_at: f64::NEG_INFINITY,
        way_share: 1.0,
    }
}

/// The lookout's reach for a ship (`lookout`): `(from, near, dist, half)`.
fn lookout(ship: &SeaShip) -> (f64, f64, f64, f64) {
    let b = hull_build(ship.hull);
    let r_turn = turn_radius(ship);
    (
        b.bow_z * 0.5,
        b.bow_z + r_turn,
        b.bow_z + r_turn + max(LOOKAHEAD_MIN, ship.speed * LOOKAHEAD_S),
        b.half_width + SCAN_MARGIN,
    )
}

fn sound_course(ship: &SeaShip, yaw: f64, is_water: &dyn Fn(f64, f64) -> bool) -> bool {
    let (from, near, dist, half) = lookout(ship);
    course_clear(ship.pos, yaw, dist, is_water, half, from, near, SCAN_STEP)
}

/// The open water either side of her (`roomEither`): `(right, left)`.
fn room_either(ship: &SeaShip, is_water: &dyn Fn(f64, f64) -> bool) -> (u32, u32) {
    let (from, near, _, half) = lookout(ship);
    let count = |side: f64| {
        [45.0, 90.0, 135.0]
            .iter()
            .filter(|k| {
                course_clear(
                    ship.pos,
                    wrap_angle(ship.yaw + side * *k * DEG),
                    near,
                    is_water,
                    half,
                    from,
                    f64::INFINITY,
                    SCAN_STEP,
                )
            })
            .count() as u32
    };
    (count(1.0), count(-1.0))
}

fn pace_of(ship: &SeaShip, wind: Option<[f64; 3]>) -> f64 {
    let w = wind.unwrap_or([0.0; 3]);
    ship.cls_speed * wind_share(h2(w[0], w[2])) * ship.way_share
}

fn way_of(ship: &SeaShip) -> f64 {
    hull_build(ship.hull).sail_way
}

/// The players a crown's ship does not take for enemies (`standsBy`).
type Aids = Option<HashSet<String>>;

/// Whether a contact is a ship fighting one of `ids` (`fightsAny`).
pub fn fights_any(c: &Contact, ids: &HashSet<String>) -> bool {
    !c.player
        && c.ship.as_ref().is_some_and(|s| {
            s.target.as_ref().is_some_and(|t| ids.contains(t)) && (s.mode == "engage" || s.mode == "board")
        })
}

impl Captain {
    /// A new ship at sea (`createSeaShip`): her temper her seed's unless one is named. `None` for no such class.
    pub fn new(id: &str, seed: u32, class_id: &str, pos: [f64; 3], yaw: f64, temper: Option<&str>) -> Option<Self> {
        let cls = class_by_id(class_id)?;
        let temper = match temper {
            Some("peaceful") => "peaceful",
            Some("dutiful") => "dutiful",
            Some("bold") => "bold",
            Some("wary") => "wary",
            _ => temper_of(cls, seed, BOLD_SHARE),
        };
        let crew = max(0.0, cls.crew);
        let max_hull = max(1.0, cls.hull_hp);
        Some(Captain {
            id: id.to_string(),
            cls,
            crown: None,
            temper,
            ship: sea_ship_of(cls, pos, yaw),
            damage: Damage { state: "afloat".into(), hull: max_hull, max_hull, crew, max_crew: crew, way_share: 1.0 },
            guns: GunDeck::new(cls.hull, cls.reload_k),
            sails_want: 1.0,
            clock: 0.0,
            mode: "cruise",
            target: None,
            waypoint: None,
            lashed: None,
            heard: None,
            run_on: None,
            sight: None,
            course: None,
            provoked: HashMap::new(),
            still_for: HashMap::new(),
            spare: HashMap::new(),
            avoid_swing: 0.0,
            avoid_clear_for: 0.0,
            tack: None,
            chase: None,
            tvel: None,
            present: None,
            wreck: None,
            berth_side: 0.0,
            approach: None,
            route: None,
            want_prev: None,
            want_rate: 0.0,
            run_out: HashMap::new(),
            run_in: HashMap::new(),
            boarded: false,
            adrift: false,
            last_fire: f64::NEG_INFINITY,
        })
    }

    /// Her hurt set; her way follows her canvas.
    pub fn set_damage(&mut self, d: Damage) {
        self.ship.way_share = d.way_share;
        self.damage = d;
    }

    /// A blow from `by` at `now` (`provoke`).
    pub fn provoke(&mut self, by: &str, now: f64) {
        self.provoked.insert(by.to_string(), now);
    }

    /// Her own fighting power as she stands (`shipPower`).
    pub fn power(&self) -> FighterMeasure {
        fighting_power(FighterSpec {
            hull_share: self.damage.hull_share(),
            crew_share: self.damage.crew_share(),
            crew: self.damage.crew,
            strikes: self.damage.max_crew > 0.0,
            skill: self.cls.skill,
            range: Some(self.cls.range),
            turn: Some(turn_rate_at(&self.ship, self.cls.speed) / DEG),
            tactic: Some(self.cls.tactic),
            ..FighterSpec::new(self.ship.hull, self.damage.max_hull)
        })
    }

    /// What she shows the others as their contact's `ship`.
    pub fn view(&self) -> ShipView {
        ShipView {
            id: self.id.clone(),
            faction: self.cls.faction,
            temper: self.temper,
            crown: self.crown.clone(),
            provoked: self.provoked.clone(),
            mode: self.mode,
            target: self.target.clone(),
            power: self.power(),
            hull_share: self.damage.hull_share(),
        }
    }

    /// Whether she takes `c` for an enemy (`hostile`).
    pub fn hostile(&self, c: &Contact, world: &World) -> bool {
        let quarry = Quarry {
            id: &c.id,
            player: c.player,
            faction: c.faction.as_deref(),
            notoriety: c.notoriety,
            hull_share: c.hull_share.or(c.ship.as_ref().map(|s| s.hull_share)).unwrap_or(1.0),
            crippled: c.crippled,
            size_up: &|| size_up(c),
        };
        let asker = Asker {
            faction: self.cls.faction,
            temper: self.temper,
            crown: self.crown.as_deref(),
            provoked: &self.provoked,
            power: &|| self.power(),
        };
        hostile_by(&asker, &quarry, world.notoriety, world.now)
    }

    /// One step of a captain (`stepCaptain`): the ship moved, and her volleys, barrels, grapple and run-outs answered.
    pub fn step(&mut self, world: &mut World) -> CaptainOut {
        let mut out = CaptainOut::default();
        let dt = max(0.0, world.dt);
        self.clock += dt;
        let st = self.damage.state.clone();
        let hull = self.ship.hull;
        let iw = world.is_water;
        let is_water = move |x: f64, z: f64| iw(x, z, hull);
        self.guns.step(dt);
        if st != "afloat" || self.boarded {
            self.run_out.clear();
            self.target = None;
            self.berth_side = 0.0;
            self.present = None;
            self.chase = None;
            self.approach = None;
            self.route = None;
        }
        if st == "sinking" || st == "sunk" {
            self.ship.speed = max(0.0, self.ship.speed - DECEL * dt);
            self.ship.sails = max(0.0, self.ship.sails - dt * 0.5);
            let yaw = self.ship.yaw;
            helm(&mut self.ship, yaw, dt, world.wind, 0.0, 0.0);
            move_ship(&mut self.ship, dt, None);
            return out;
        }
        if st == "struck" || st == "prize" || self.boarded {
            self.mode = if st == "prize" {
                "prize"
            } else if self.boarded {
                "boarded"
            } else {
                "struck"
            };
            self.ship.sails = max(0.0, self.ship.sails - dt * 0.5);
            self.ship.speed = max(0.0, self.ship.speed - DECEL * 0.6 * dt);
            let yaw = self.ship.yaw;
            helm(&mut self.ship, yaw, dt, world.wind, 0.0, 0.0);
            move_ship(&mut self.ship, dt, Some(&is_water));
            if self.adrift && st == "prize" {
                drift(&mut self.ship, dt, world.wind, &is_water);
            }
            return out;
        }
        if let Some(id) = self.lashed.clone() {
            self.mode = "board";
            self.target = Some(id);
            self.run_out.clear();
            self.ship.sweeps = 0.0;
            self.ship.sails = max(0.0, self.ship.sails - dt * 0.5);
            self.ship.speed = max(0.0, self.ship.speed - DECEL * 2.0 * dt);
            let yaw = self.ship.yaw;
            helm(&mut self.ship, yaw, dt, world.wind, 0.0, 0.0);
            move_ship(&mut self.ship, dt, Some(&is_water));
            return out;
        }

        let contacts = world.contacts;
        let sight = self.sight.unwrap_or(ENGAGE_RANGE);
        let (mut enemy, mut enemy_d): (Option<&Contact>, f64) = (None, f64::INFINITY);
        let (mut threat, mut threat_d): (Option<&Contact>, f64) = (None, f64::INFINITY);
        let (mut prize, mut prize_d): (Option<&Contact>, f64) = (None, f64::INFINITY);
        let aids = self.stands_by(world);
        let flashed: Option<HashSet<&str>> = if world.night {
            Some(world.gunfire.iter().filter(|g| world.now - g.at <= GUNS_SEEN_S).map(|g| g.by.as_str()).collect())
        } else {
            None
        };
        for c in contacts {
            if c.id == self.id || c.gone {
                continue;
            }
            let (_, dist) = bearing_to(&self.ship, c.pos);
            let spared = self.spare.get(&c.id).copied().unwrap_or(f64::NEG_INFINITY) > self.clock;
            if c.struck {
                if c.struck_to.as_deref() == Some(self.id.as_str()) && dist < prize_d && !spared {
                    prize = Some(c);
                    prize_d = dist;
                }
                continue;
            }
            let held = self.target.as_deref() == Some(c.id.as_str()) && (self.mode == "engage" || self.mode == "board");
            let lit = c.lit || flashed.as_ref().is_some_and(|f| f.contains(c.id.as_str()));
            let see = night_sight(sight, world.night, lit);
            if dist < (if held { see * DISENGAGE } else { see }) && self.hostile(c, world) && !spared {
                let aid = aids.as_ref().is_some_and(|ids| fights_any(c, ids));
                let rank = (if held { dist * 0.8 } else { dist }) * if aid { AID_PRIORITY } else { 1.0 };
                if rank < enemy_d {
                    enemy = Some(c);
                    enemy_d = rank;
                }
            }
            if dist < threat_d && dist < night_sight(FLEE_RANGE, world.night, lit) && self.threatens(c, world) {
                threat = Some(c);
                threat_d = dist;
            }
        }
        if let Some(e) = enemy {
            enemy_d = bearing_to(&self.ship, e.pos).1;
        }
        for c in contacts {
            if !c.player {
                continue;
            }
            let was = self.still_for.get(&c.id).copied().unwrap_or(0.0);
            self.still_for.insert(c.id.clone(), if c.speed.unwrap_or(0.0) < GRAPPLE_STILL { was + dt } else { 0.0 });
        }
        enemy = self.chase_or_give_up(enemy, enemy_d);
        if enemy.is_none() {
            enemy_d = f64::INFINITY;
        }
        let boards = enemy.is_some_and(|e| self.boards_her(e, world));
        enemy = self.leave_the_wreck(enemy, boards);
        if enemy.is_none() {
            enemy_d = f64::INFINITY;
        }

        let pirate = self.cls.faction == "pirate";
        let runs = (self.cls.faction == "merchant" && (threat.is_some() || enemy.is_some()))
            || (pirate
                && !self.cls.flagship
                && self.damage.hull_share() < PIRATE_RUNS_AT
                && (threat.is_some() || enemy.is_some()))
            || (pirate && self.temper == "wary" && threat.is_some_and(|t| self.outgunned_by(t)));
        if self.run_on.as_ref().is_some_and(|r| !(world.night && world.now < r.until)) {
            self.run_on = None;
        }
        let plan;
        if runs {
            let Some(from) = threat.or(enemy) else { return out };
            self.mode = "flee";
            self.target = Some(from.id.clone());
            self.run_on = Some(RunOn { id: from.id.clone(), pos: from.pos, until: world.now + RUN_ON_S });
            plan = flee_course(&self.ship, from.pos, world.wind);
        } else if let (Some(r), None) = (self.run_on.clone(), enemy) {
            self.mode = "flee";
            self.target = Some(r.id.clone());
            plan = flee_course(&self.ship, r.pos, world.wind);
        } else if let (Some(e), false) = (enemy, self.cls.faction == "merchant") {
            self.track_target(e, dt);
            self.target = Some(e.id.clone());
            if boards {
                self.mode = "board";
                plan = match self.board_course(e, world.wind, &is_water) {
                    Some(p) => p,
                    None => {
                        enemy = None;
                        self.give_up(&e.id)
                    }
                };
            } else {
                self.mode = "engage";
                self.berth_side = 0.0;
                plan = self.engage_course(e, enemy_d, world, &is_water);
            }
        } else if let (Some(p), true, false) = (prize, self.damage.crew > 0.0, self.cls.faction == "merchant") {
            self.mode = "board";
            self.target = Some(p.id.clone());
            plan = match self.board_course(p, world.wind, &is_water) {
                Some(pl) => pl,
                None => {
                    prize = None;
                    self.give_up(&p.id)
                }
            };
        } else {
            self.target = None;
            self.berth_side = 0.0;
            self.heard = if self.cls.faction == "navy" { self.heard_guns(world) } else { None };
            if let Some(h) = &self.heard {
                self.mode = "answer";
                plan = Plan::new(heading_to(self.ship.pos, h.pos), Some([h.pos[0], 0.0, h.pos[2]]), 1.0);
            } else {
                self.mode = "cruise";
                let want = self.cruise_course(world.wind, &is_water, &mut *world.random);
                let goal = match (self.course, self.waypoint) {
                    (Some(c), _) => Some([c[0], 0.0, c[1]]),
                    (None, Some(w)) => Some([w[0], 0.0, w[1]]),
                    _ => None,
                };
                plan = Plan::new(want, goal, 1.0);
            }
        }
        if self.mode != "board" {
            self.approach = None;
            self.route = None;
        }
        self.ship.sweeps = plan.sweeps.unwrap_or(0.0);
        if self.ship.hull == ROWBOAT {
            self.ship.sweeps = max(self.ship.sweeps, self.cls.speed * plan.sails * self.damage.way_share);
        }
        let mut want = if plan.sailable { plan.want } else { self.tack_course(plan.want, plan.goal, world.wind) };
        let except = if self.mode == "board" { self.target.clone() } else { None };
        want = self.traffic_course(want, contacts, except.as_deref());
        if !plan.berthing {
            want = self.avoid_land(want, &is_water, world.wind);
        }

        self.sails_want = if self.ship.avoid_heading.is_some() { min(plan.sails, BOXED_SAILS) } else { plan.sails };
        self.ship.sails =
            clamp(self.ship.sails + clamp(self.sails_want - self.ship.sails, -0.5 * dt, 0.4 * dt), 0.0, 1.0);
        let lead = if plan.track {
            self.track_rate(want, dt)
        } else {
            self.want_prev = None;
            self.want_rate = 0.0;
            0.0
        };
        helm(&mut self.ship, want, dt, world.wind, 1.0, lead);
        move_ship(&mut self.ship, dt, Some(&is_water));

        self.captain_loads(enemy);
        if !self.guns.braced && !enemy.is_some_and(|e| e.crippled && e.player) {
            let foe = enemy.or(if self.cls.faction == "merchant" { threat } else { None });
            let broadsides = self.mode != "board" || self.guns.load("starboard") == Some("grape");
            self.gunnery(world, foe, &mut out, broadsides);
        } else {
            self.run_out.clear();
        }

        if self.mode == "board" {
            if let Some(q) = enemy.or(prize) {
                let close = match (q.hull, finite(q.yaw)) {
                    (Some(h), Some(y)) => {
                        hull_gap(self.ship.pos, self.ship.yaw, Some(self.ship.hull), q.pos, Some(y), Some(h))
                            <= GRAPPLE_GAP
                    }
                    _ => bearing_to(&self.ship, q.pos).1 <= GRAPPLE_RANGE,
                };
                if close {
                    out.grapple = Some(q.id.clone());
                }
            }
        }
        out
    }

    /// Whether a contact would take HER (the threat test): a ship by her own captain's table, a player who struck her.
    fn threatens(&self, c: &Contact, world: &World) -> bool {
        if c.player {
            return self.provoked.get(&c.id).copied().unwrap_or(f64::NEG_INFINITY) > world.now - PROVOKED_S;
        }
        let Some(other) = &c.ship else { return false };
        let me = self.power();
        let quarry = Quarry {
            id: &self.id,
            player: false,
            faction: Some(self.cls.faction),
            notoriety: None,
            hull_share: self.damage.hull_share(),
            crippled: false,
            size_up: &|| Some(me),
        };
        let asker = Asker {
            faction: other.faction,
            temper: other.temper,
            crown: other.crown.as_deref(),
            provoked: &other.provoked,
            power: &|| other.power,
        };
        hostile_by(&asker, &quarry, world.notoriety, world.now)
    }

    /// Whether a threat outguns her (`outguns`).
    fn outgunned_by(&self, threat: &Contact) -> bool {
        size_up(threat).is_some_and(|theirs| odds(&theirs, &self.power()) > 1.0)
    }

    fn stands_by(&self, world: &World) -> Aids {
        if self.cls.faction != "navy" {
            return None;
        }
        let mut ids: Aids = None;
        for c in world.contacts {
            if c.player && !self.hostile(c, world) {
                ids.get_or_insert_with(HashSet::new).insert(c.id.clone());
            }
        }
        ids
    }

    fn heard_guns(&self, world: &World) -> Option<Gunfire> {
        let near = night_sight(self.sight.unwrap_or(ENGAGE_RANGE), world.night, false) * 0.5;
        let (mut best, mut best_d) = (None, f64::INFINITY);
        for g in world.gunfire {
            if g.by == self.id || !(world.now - g.at <= HEAR_S) {
                continue;
            }
            let d = h2(g.pos[0] - self.ship.pos[0], g.pos[2] - self.ship.pos[2]);
            if d > HEAR_GUNS_M || d < near || d >= best_d {
                continue;
            }
            best = Some(g.clone());
            best_d = d;
        }
        best
    }

    fn boards_her(&self, enemy: &Contact, world: &World) -> bool {
        let off = if enemy.peer { enemy.boarders == Some(false) } else { world.boarders == Some(false) };
        if self.cls.faction != "pirate" || !enemy.player || off {
            return false;
        }
        if self.damage.crew < GRAPPLE_CREW || self.damage.hull_share() < PIRATE_RUNS_AT {
            return false;
        }
        enemy.crippled
            || enemy.hull_share.unwrap_or(1.0) < GRAPPLE_HULL
            || self.still_for.get(&enemy.id).copied().unwrap_or(0.0) >= GRAPPLE_STILL_S
    }

    fn leave_the_wreck<'c>(&mut self, enemy: Option<&'c Contact>, boards: bool) -> Option<&'c Contact> {
        let e = match enemy {
            Some(e) if !boards && e.crippled && e.player => e,
            _ => {
                if enemy.is_none_or(|e| self.wreck.as_ref().map(|w| w.0.as_str()) != Some(e.id.as_str())) {
                    self.wreck = None;
                }
                return enemy;
            }
        };
        if self.wreck.as_ref().map(|w| w.0.as_str()) != Some(e.id.as_str()) {
            self.wreck = Some((e.id.clone(), self.clock));
        }
        if self.wreck.as_ref().is_some_and(|w| self.clock - w.1 < WRECK_SPARE_S) {
            return enemy;
        }
        self.spare.insert(e.id.clone(), self.clock + SPARE_S);
        self.wreck = None;
        None
    }

    fn chase_or_give_up<'c>(&mut self, enemy: Option<&'c Contact>, d: f64) -> Option<&'c Contact> {
        let Some(e) = enemy else {
            self.chase = None;
            return None;
        };
        let clock = self.clock;
        let range = self.cls.range;
        if self.chase.as_ref().map(|c| c.id.as_str()) != Some(e.id.as_str()) {
            self.chase = Some(Chase { id: e.id.clone(), since: clock, marks: vec![] });
        }
        let c = self.chase.as_mut()?;
        if c.marks.last().is_none_or(|m| clock - m.0 >= CHASE_MARK_S) {
            c.marks.push((clock, d));
        }
        while c.marks.len() > 1 && clock - c.marks[0].0 > CHASE_GIVE_UP_S {
            c.marks.remove(0);
        }
        let far = c.marks.iter().fold(d, |m, k| max(m, k.1));
        if d < far * (1.0 - CHASE_GAIN) || d <= range * CLOSE_FROM {
            c.since = clock;
        }
        if clock - c.since > CHASE_GIVE_UP_S && d > range * CLOSE_FROM {
            self.spare.insert(e.id.clone(), clock + SPARE_S);
            self.chase = None;
            return None;
        }
        enemy
    }

    fn track_target(&mut self, enemy: &Contact, dt: f64) {
        let v = enemy.vel.unwrap_or([0.0; 3]);
        match &mut self.tvel {
            Some((id, tv)) if *id == enemy.id => {
                let k = 1.0 - exp(-dt / TARGET_VEL_TAU);
                tv[0] += (v[0] - tv[0]) * k;
                tv[2] += (v[2] - tv[2]) * k;
            }
            _ => self.tvel = Some((enemy.id.clone(), [v[0], 0.0, v[2]])),
        }
    }

    fn track_rate(&mut self, want: f64, dt: f64) -> f64 {
        let Some(prev) = self.want_prev.filter(|_| dt > 0.0) else {
            self.want_prev = Some(want);
            self.want_rate = 0.0;
            return 0.0;
        };
        let step = wrap_angle(want - prev);
        self.want_prev = Some(want);
        if step.abs() > TRACK_JUMP * DEG {
            self.want_rate = 0.0;
            return 0.0;
        }
        self.want_rate += (step / dt - self.want_rate) * (1.0 - exp(-dt / TRACK_TAU));
        self.want_rate
    }

    /// A course no nearer the wind's eye than close-hauled (`tackCourse`).
    fn tack_course(&mut self, want: f64, goal: Option<[f64; 3]>, wind: Option<[f64; 3]>) -> f64 {
        let w = wind.unwrap_or([0.0; 3]);
        let wl = h2(w[0], w[2]);
        let hull = self.ship.hull;
        if hull == ROWBOAT || hull == LARGE_GALLEY || wl < 1e-6 || off_run_of(want, wind) <= CLOSE_HAULED * DEG {
            self.tack = None;
            return want;
        }
        let eye = wrap_angle(atan2(w[0], w[2]) + PI);
        let pos = self.ship.pos;
        let g = goal.unwrap_or([pos[0] + sin(want) * 1000.0, 0.0, pos[2] + cos(want) * 1000.0]);
        let a = wrap_angle(heading_to(pos, g) - eye);
        let flip = TACK_FLIP * DEG;
        match self.tack {
            None => {
                let side = if a.abs() > flip {
                    sign(a)
                } else if wrap_angle(self.ship.yaw - eye) >= 0.0 {
                    1.0
                } else {
                    -1.0
                };
                self.tack = Some((side, self.clock));
            }
            Some((side, since)) => {
                if self.clock - since >= TACK_MIN_S && ((side > 0.0 && a < -flip) || (side < 0.0 && a > flip)) {
                    self.tack = Some((-side, self.clock));
                }
            }
        }
        let side = self.tack.map_or(0.0, |t| t.0);
        wrap_angle(eye + side * (180.0 - CLOSE_HAULED) * DEG)
    }

    /// `want` bent clear of the hulls about her (`trafficCourse`).
    fn traffic_course(&self, want: f64, contacts: &[Contact], except: Option<&str>) -> f64 {
        let ship = &self.ship;
        let my = velocity_of(ship);
        let mine = pass_reach(ship.hull);
        let mut bend = 0.0;
        for c in contacts {
            let Some(ch) = c.hull else { continue };
            if c.id == self.id || Some(c.id.as_str()) == except || c.gone {
                continue;
            }
            let p = [c.pos[0] - ship.pos[0], c.pos[2] - ship.pos[2]];
            if h2(p[0], p[1]) > AVOID_SHIP_RANGE {
                continue;
            }
            let cv = c.vel.unwrap_or([0.0; 3]);
            let v = [cv[0] - my[0], cv[2] - my[2]];
            let vv = v[0] * v[0] + v[1] * v[1];
            let tca = if vv > 1e-6 { max(0.0, -(p[0] * v[0] + p[1] * v[1]) / vv) } else { 0.0 };
            if tca > AVOID_SHIP_S {
                continue;
            }
            let dca = h2(p[0] + v[0] * tca, p[1] + v[1] * tca);
            let reach = mine + pass_reach(ch) + AVOID_SHIP_CLEAR;
            if dca >= reach {
                continue;
            }
            let urgency = (1.0 - dca / reach) * (1.0 - tca / AVOID_SHIP_S);
            let brg = wrap_angle(atan2(p[0], p[1]) - ship.yaw);
            let side = wrap_angle(atan2(p[0] + v[0] * tca, p[1] + v[1] * tca) - ship.yaw);
            let dir = if brg.abs() < AVOID_HEAD_ON * DEG {
                1.0
            } else if side > 0.0 {
                -1.0
            } else {
                1.0
            };
            bend += dir * urgency * AVOID_SHIP_SWING * DEG;
        }
        wrap_angle(want + clamp(bend, -AVOID_SHIP_SWING * DEG, AVOID_SHIP_SWING * DEG))
    }

    /// The course nearest `want` that is clear of the land (`avoidLand`).
    fn avoid_land(&mut self, want: f64, is_water: &dyn Fn(f64, f64) -> bool, wind: Option<[f64; 3]>) -> f64 {
        if self.clock - self.ship.avoid_at < NAV_EVERY_S {
            return self.ship.avoid_heading.unwrap_or_else(|| wrap_angle(want + self.avoid_swing * DEG));
        }
        let since = if self.ship.avoid_at.is_finite() { self.clock - self.ship.avoid_at } else { 0.0 };
        self.ship.avoid_at = self.clock;
        let out = self.avoid_land_sounded(want, is_water, wind, since);
        let turn = wrap_angle(out - self.ship.yaw);
        let dir = self.ship.avoid_dir;
        if turn.abs() > 120.0 * DEG && (dir == 0.0 || dir.is_nan()) {
            let (right, left) = room_either(&self.ship, is_water);
            self.ship.avoid_dir = if right == left {
                0.0
            } else if right > left {
                1.0
            } else {
                -1.0
            };
        } else if turn.abs() <= 120.0 * DEG {
            self.ship.avoid_dir = 0.0;
        }
        out
    }

    fn avoid_land_sounded(
        &mut self,
        want: f64,
        is_water: &dyn Fn(f64, f64) -> bool,
        wind: Option<[f64; 3]>,
        since: f64,
    ) -> f64 {
        let want_clear = sound_course(&self.ship, want, is_water);
        if self.ship.avoid_heading.is_none() && self.avoid_swing == 0.0 {
            if want_clear {
                return want;
            }
        } else {
            self.avoid_clear_for = if want_clear { self.avoid_clear_for + since } else { 0.0 };
            if self.avoid_clear_for >= AVOID_HOLD_S {
                self.avoid_swing = 0.0;
                self.ship.avoid_heading = None;
                self.avoid_clear_for = 0.0;
                return want;
            }
            if self.ship.avoid_heading.is_none()
                && sound_course(&self.ship, wrap_angle(want + self.avoid_swing * DEG), is_water)
            {
                return wrap_angle(want + self.avoid_swing * DEG);
            }
            if want_clear {
                self.avoid_swing = 0.0;
                self.ship.avoid_heading = None;
                self.avoid_clear_for = 0.0;
                return want;
            }
        }
        for any in [false, true] {
            for s in AVOID_SWINGS {
                let y = wrap_angle(want + s * DEG);
                if !any && wind.is_some() && sailable(self.ship.hull, y, wind) != y {
                    continue;
                }
                if sound_course(&self.ship, y, is_water) {
                    self.avoid_swing = s;
                    self.ship.avoid_heading = None;
                    self.avoid_clear_for = 0.0;
                    return y;
                }
            }
        }
        let (right, left) = room_either(&self.ship, is_water);
        let side = if right >= left { 1.0 } else { -1.0 };
        self.avoid_swing = 0.0;
        self.avoid_clear_for = 0.0;
        let h = wrap_angle(self.ship.yaw + side * (PI - 1e-3));
        self.ship.avoid_heading = Some(h);
        h
    }

    /// A cruise: toward a waypoint, or a raider's own course (`cruiseCourse`).
    fn cruise_course(
        &mut self,
        wind: Option<[f64; 3]>,
        is_water: &dyn Fn(f64, f64) -> bool,
        r: &mut dyn FnMut() -> f64,
    ) -> f64 {
        let pos = self.ship.pos;
        if let Some(c) = self.course {
            return atan2(c[0] - pos[0], c[1] - pos[2]);
        }
        let stale = match self.waypoint {
            None => true,
            Some(wp) => h2(wp[0] - pos[0], wp[1] - pos[2]) < WAYPOINT_REACHED || !is_water(wp[0], wp[1]),
        };
        if stale {
            self.waypoint = None;
            for _ in 0..WAYPOINT_TRIES {
                let a = r() * PI * 2.0;
                let dist = WAYPOINT_DIST[0] + r() * (WAYPOINT_DIST[1] - WAYPOINT_DIST[0]);
                if self.ship.hull != LARGE_GALLEY && off_run_of(a, wind) > CLOSE_HAULED * DEG {
                    continue;
                }
                let p = [pos[0] + sin(a) * dist, pos[2] + cos(a) * dist];
                let mut clear = true;
                let mut s = WAYPOINT_SOUND;
                while s < dist && clear {
                    clear = is_water(pos[0] + sin(a) * s, pos[2] + cos(a) * s);
                    s += WAYPOINT_SOUND;
                }
                if clear && is_water(p[0], p[1]) {
                    self.waypoint = Some(p);
                    break;
                }
            }
            if self.waypoint.is_none() {
                let a = wrap_angle(self.ship.yaw + PI);
                let mut s = 0.0;
                while s + WAYPOINT_SOUND <= WAYPOINT_DIST[0]
                    && is_water(pos[0] + sin(a) * (s + WAYPOINT_SOUND), pos[2] + cos(a) * (s + WAYPOINT_SOUND))
                {
                    s += WAYPOINT_SOUND;
                }
                if s >= WAYPOINT_REACHED * 2.0 {
                    self.waypoint = Some([pos[0] + sin(a) * s, pos[2] + cos(a) * s]);
                }
            }
        }
        match self.waypoint {
            None => self.ship.yaw,
            Some(wp) => atan2(wp[0] - pos[0], wp[1] - pos[2]),
        }
    }

    /// A boarding given up: the one she would board left be SPARE_S, her course held this step (`giveUp`).
    fn give_up(&mut self, id: &str) -> Plan {
        self.spare.insert(id.to_string(), self.clock + SPARE_S);
        self.mode = "cruise";
        self.target = None;
        self.berth_side = 0.0;
        self.approach = None;
        self.route = None;
        Plan::new(self.ship.yaw, None, 1.0)
    }

    /// The boarding's tally (`boardingGivenUp`).
    fn boarding_given_up(&mut self, id: &str, way: f64) -> bool {
        match &mut self.approach {
            Some((aid, since, best)) if aid == id => {
                if way < *best * (1.0 - CHASE_GAIN) {
                    *best = way;
                    *since = self.clock;
                }
                self.clock - *since > CHASE_GIVE_UP_S
            }
            _ => {
                self.approach = Some((id.to_string(), self.clock, way));
                false
            }
        }
    }

    /// Whether she can lie at a berth (`berthOpen`).
    fn berth_open(
        &self,
        berth: [f64; 3],
        f: [f64; 3],
        r: [f64; 3],
        side: f64,
        is_water: &dyn Fn(f64, f64) -> bool,
    ) -> bool {
        let b = hull_build(self.ship.hull);
        for z in [b.bow_z, 0.0, b.aft_z] {
            for x in [0.0, b.half_width + SCAN_MARGIN] {
                if !is_water(berth[0] + f[0] * z + r[0] * side * x, berth[2] + f[2] * z + r[2] * side * x) {
                    return false;
                }
            }
        }
        true
    }

    /// A leg sounded clear for her hull (`legClear`).
    fn leg_clear(&self, a: [f64; 3], b: [f64; 3], is_water: &dyn Fn(f64, f64) -> bool) -> bool {
        let d = h2(b[0] - a[0], b[2] - a[2]);
        d < 1.0
            || course_clear(
                a,
                heading_to(a, b),
                d,
                is_water,
                hull_build(self.ship.hull).half_width + SCAN_MARGIN,
                0.0,
                f64::INFINITY,
                ROUTE_STEP,
            )
    }

    /// Her way to `goal` round the land (`routeTo`).
    fn route_to(&mut self, goal: [f64; 3], is_water: &dyn Fn(f64, f64) -> bool) -> Option<[f64; 3]> {
        if let Some(r) = &self.route {
            if h2(r.goal[0] - goal[0], r.goal[2] - goal[2]) < ROUTE_SLIP
                && self.clock - r.at < if r.lost { ROUTE_RETRY_S } else { ROUTE_EVERY_S }
            {
                return r.wp;
            }
        }
        let open = self.leg_clear(self.ship.pos, goal, is_water);
        let was = self.route.as_ref().and_then(|r| r.wp);
        let wp = if open { None } else { self.way_round(goal, is_water, was) };
        self.route = Some(Route { goal: [goal[0], 0.0, goal[2]], wp, at: self.clock, lost: !open && wp.is_none() });
        wp
    }

    /// The shortest way round to `goal` by one waypoint (`wayRound`).
    fn way_round(
        &self,
        goal: [f64; 3],
        is_water: &dyn Fn(f64, f64) -> bool,
        was: Option<[f64; 3]>,
    ) -> Option<[f64; 3]> {
        let pos = self.ship.pos;
        let toward = heading_to(pos, goal);
        let side_of = |p: [f64; 3]| sign(sin(heading_to(pos, p) - toward));
        let keep = was.map_or(0.0, side_of);
        let cost_of = |p: [f64; 3]| h2(p[0] - pos[0], p[2] - pos[2]) + h2(goal[0] - p[0], goal[2] - p[2]);
        let mut ways: Vec<([f64; 3], f64)> = was.map(|w| (w, cost_of(w))).into_iter().collect();
        for (o, from) in [(pos, toward), (goal, toward + PI)] {
            for dist in ROUTE_DISTS {
                let mut k = -180.0 + ROUTE_TURN;
                while k <= 180.0 {
                    let a = from + k * DEG;
                    let p = [o[0] + sin(a) * dist, 0.0, o[2] + cos(a) * dist];
                    let cost = cost_of(p);
                    let keeps = keep != 0.0 && !keep.is_nan();
                    ways.push((p, if keeps && side_of(p) != keep { cost * ROUTE_SWITCH } else { cost }));
                    k += ROUTE_TURN;
                }
            }
        }
        dfo_js::sort_by(&mut ways, |x, y| x.1 - y.1);
        ways.into_iter()
            .map(|w| w.0)
            .find(|p| is_water(p[0], p[2]) && self.leg_clear(*p, goal, is_water) && self.leg_clear(pos, *p, is_water))
    }

    /// Alongside to board (`boardCourse`); `None` a boarding given up.
    fn board_course(
        &mut self,
        enemy: &Contact,
        wind: Option<[f64; 3]>,
        is_water: &dyn Fn(f64, f64) -> bool,
    ) -> Option<Plan> {
        let v = enemy.vel.unwrap_or([0.0; 3]);
        let e_yaw = match finite(enemy.yaw) {
            Some(y) => y,
            None if h2(v[0], v[2]) > 0.3 => atan2(v[0], v[2]),
            None => self.ship.yaw,
        };
        let f = forward_of_yaw(e_yaw);
        let r = [f[2], 0.0, -f[0]];
        let pos = self.ship.pos;
        if self.berth_side == 0.0 || self.berth_side.is_nan() {
            self.berth_side =
                if (pos[0] - enemy.pos[0]) * r[0] + (pos[2] - enemy.pos[2]) * r[2] >= 0.0 { 1.0 } else { -1.0 };
        }
        let gap =
            hull_build(self.ship.hull).half_width + hull_build(enemy.hull.unwrap_or(LARGE_BOAT)).half_width + BERTH_GAP;
        let berth_on = |side: f64| [enemy.pos[0] + r[0] * side * gap, 0.0, enemy.pos[2] + r[2] * side * gap];
        let bs = self.berth_side;
        if !self.berth_open(berth_on(bs), f, r, bs, is_water) && self.berth_open(berth_on(-bs), f, r, -bs, is_water) {
            self.berth_side = -bs;
        }
        let berth = berth_on(self.berth_side);
        let wp = self.route_to(berth, is_water);
        let d = match wp {
            Some(wp) => h2(wp[0] - pos[0], wp[2] - pos[2]) + h2(berth[0] - wp[0], berth[2] - wp[2]),
            None => h2(berth[0] - pos[0], berth[2] - pos[2]),
        };
        if self.boarding_given_up(&enemy.id, d) {
            return None;
        }
        let along = max(0.0, v[0] * f[0] + v[2] * f[2]);
        let pace = sqrt(2.0 * DECEL * way_of(&self.ship) * max(0.0, d - BOARD_SAILS_FROM)) + along;
        let best = max(0.5, pace_of(&self.ship, wind));
        let sails = clamp(pace / best, BOARD_SAILS_MIN, 1.0);
        let still = h2(v[0], v[2]) < GRAPPLE_STILL;
        let sweeps = if still && d <= SWEEP_RANGE { min(SWEEP_WAY, pace) } else { 0.0 };
        let plan = |want: f64, goal: [f64; 3], berthing: bool| Plan {
            want,
            goal: Some(goal),
            sails,
            sweeps: Some(sweeps),
            sailable: sweeps > 0.0,
            track: false,
            berthing,
        };
        if let Some(wp) = wp {
            return Some(plan(heading_to(pos, wp), wp, false));
        }
        let berthing = still
            && !self.route.as_ref().is_some_and(|r| r.lost)
            && self.berth_open(berth, f, r, self.berth_side, is_water)
            && d <= lookout(&self.ship).2;
        if d < 8.0 {
            return Some(plan(e_yaw, berth, berthing));
        }
        let lead = if still { 0.0 } else { min(60.0, d) * 0.8 };
        let ahead = min(10.0, d / max(1.0, self.ship.speed));
        let aim = [berth[0] - f[0] * lead + v[0] * ahead, 0.0, berth[2] - f[2] * lead + v[2] * ahead];
        Some(plan(heading_to(pos, aim), aim, berthing))
    }

    /// The lead her bow battery lays for, or `None` (`chaserLead`).
    fn chaser_lead(&self, enemy: &Contact, rel: [f64; 3], eh: i64, sea_y: f64) -> Option<[f64; 3]> {
        let (gun, _) = battery_of(self.ship.hull, "bow")?;
        if gun == "barrel" || !self.guns.ready("bow") {
            return None;
        }
        let lead = lead_point(self.ship.pos, enemy.pos, rel, gun_of(gun)?.speed);
        let ld = h2(lead[0] - self.ship.pos[0], lead[2] - self.ship.pos[2]);
        (ld <= battery_reach(self, "bow", sea_y) * RUN_OUT_REACH && ld >= lay_min(self.ship.hull, "bow", eh))
            .then_some(lead)
    }

    /// The fire's window (degrees off a battery's line) for a volley at `at` (`fireWindow`).
    pub fn fire_window(&self, enemy: &Contact, at: [f64; 3], gun: &str, bear: f64) -> f64 {
        let ship = &self.ship;
        let b = hull_build(enemy.hull.unwrap_or(LARGE_BOAT));
        let los = atan2(at[0] - ship.pos[0], at[2] - ship.pos[2]);
        let dist = max(1.0, h2(at[0] - ship.pos[0], at[2] - ship.pos[2]));
        let v = enemy.vel.unwrap_or([0.0; 3]);
        let eyaw = match finite(enemy.yaw) {
            Some(y) => Some(y),
            None if h2(v[0], v[2]) > 0.3 => Some(atan2(v[0], v[2])),
            None => None,
        };
        let half_len = (b.bow_z - b.aft_z) / 2.0;
        let extent = match eyaw {
            None => ((half_len + b.half_width) * 2.0) / PI,
            Some(y) => half_len * sin(y - los).abs() + b.half_width * cos(y - los).abs(),
        };
        let miss = extent * (FIRE_EXTENT_K + FIRE_EXTENT_SKILL * (1.0 - self.cls.skill));
        let spread = gun_of(gun).map_or(1.0, |g| g.yaw_spread) * clamp(1.5 - self.cls.skill, 0.4, 1.5);
        min(bear, max(spread, asin(min(1.0, miss / dist)) / DEG))
    }

    /// The seconds until the lead's bearing comes within `window` degrees of `want` (`bearsWithin`).
    pub fn bears_within(&self, lead: [f64; 3], enemy: &Contact, want: f64, window: f64) -> f64 {
        let ship = &self.ship;
        let dx = lead[0] - ship.pos[0];
        let dz = lead[2] - ship.pos[2];
        let d2 = dx * dx + dz * dz;
        if d2 < 1.0 {
            return 0.0;
        }
        let err = wrap_angle(atan2(dx, dz) - ship.yaw - want * DEG) / DEG;
        if err.abs() <= window {
            return 0.0;
        }
        let v = match &self.tvel {
            Some((id, v)) if *id == enemy.id => *v,
            _ => enemy.vel.unwrap_or([0.0; 3]),
        };
        let my = velocity_of(ship);
        let rx = v[0] - my[0];
        let rz = v[2] - my[2];
        let rate = ((dz * rx - dx * rz) / d2 - ship.yaw_rate) / DEG;
        if sign(rate) == sign(err) || rate.abs() < 1e-6 {
            return f64::INFINITY;
        }
        (err.abs() - window) / rate.abs()
    }

    /// Whether a friend lies across a battery's line of fire (`lineFoul`).
    fn line_foul(&self, muzzles: &[[f64; 3]], lead: [f64; 3], enemy: &Contact, world: &World) -> bool {
        let ship = &self.ship;
        let f = forward_of_yaw(ship.yaw);
        let rr = [f[2], 0.0, -f[0]];
        let Some(m) = muzzles.get(muzzles.len() >> 1) else { return false };
        let a = [ship.pos[0] + rr[0] * m[0] + f[0] * m[2], 0.0, ship.pos[2] + rr[2] * m[0] + f[2] * m[2]];
        let len = h2(lead[0] - a[0], lead[2] - a[2]);
        if len < 1e-6 {
            return false;
        }
        let over = hull_length(enemy.hull.unwrap_or(LARGE_BOAT)) / 2.0;
        let b = [a[0] + ((lead[0] - a[0]) / len) * (len + over), 0.0, a[2] + ((lead[2] - a[2]) / len) * (len + over)];
        for c in world.contacts {
            if c.id == self.id || c.id == enemy.id || c.gone || self.hostile(c, world) {
                continue;
            }
            let hb = hull_build(c.hull.unwrap_or(LARGE_BOAT));
            let yaw = finite(c.yaw).unwrap_or(0.0);
            let cf = [sin(yaw), cos(yaw)];
            let cr = [cf[1], -cf[0]];
            let mid = (hb.bow_z + hb.aft_z) / 2.0;
            let cc = [c.pos[0] + cf[0] * mid, c.pos[2] + cf[1] * mid];
            let hl = (hb.bow_z - hb.aft_z) / 2.0 + FRIEND_CLEAR;
            let hw = hb.half_width + FRIEND_CLEAR;
            let to = |p: [f64; 3]| {
                let d = [p[0] - cc[0], p[2] - cc[1]];
                [d[0] * cr[0] + d[1] * cr[1], d[0] * cf[0] + d[1] * cf[1]]
            };
            let (pa, pb) = (to(a), to(b));
            let (mut t0, mut t1, mut crosses) = (0.0, 1.0, true);
            for (i, h) in [(0, hw), (1, hl)] {
                let d = pb[i] - pa[i];
                if d.abs() < 1e-9 {
                    if pa[i].abs() > h {
                        crosses = false;
                        break;
                    }
                    continue;
                }
                let mut u = (-h - pa[i]) / d;
                let mut w = (h - pa[i]) / d;
                if u > w {
                    std::mem::swap(&mut u, &mut w);
                }
                t0 = max(t0, u);
                t1 = min(t1, w);
                if t0 > t1 {
                    crosses = false;
                    break;
                }
            }
            if crosses {
                return true;
            }
        }
        false
    }

    /// A captain's loads (`captainLoads`): grape for a pirate who boards, her bores' own once the fight is done.
    pub fn captain_loads(&mut self, enemy: Option<&Contact>) {
        let pos = self.ship.pos;
        let d = enemy.map_or(f64::INFINITY, |e| h2(e.pos[0] - pos[0], e.pos[2] - pos[2]));
        let boards = self.cls.faction == "pirate" && self.mode == "board";
        let done = !(self.mode == "engage" || self.mode == "board")
            || (self.mode == "engage" && d > GRAPE_CLOSE_M * GRAPE_KEEP);
        let crew_share = self.damage.crew_share();
        for side in ["starboard", "bow"] {
            let Some((gun, _)) = battery_of(self.ship.hull, side) else { continue };
            if gun == "barrel" {
                continue;
            }
            if boards {
                self.guns.set_load(side, "grape", crew_share);
            } else if done {
                self.guns.set_load(side, natural_shot(gun), crew_share);
            }
        }
    }

    /// The engagement course (`engageCourse`).
    fn engage_course(&mut self, enemy: &Contact, d: f64, world: &World, is_water: &dyn Fn(f64, f64) -> bool) -> Plan {
        let hull = self.ship.hull;
        let pos = self.ship.pos;
        let eh = enemy.hull.unwrap_or(LARGE_BOAT);
        let dead_zone = lay_min(hull, "starboard", eh);
        let range =
            max(max(self.cls.range, dead_zone), if self.cls.tactic == "bow" { lay_min(hull, "bow", eh) } else { 0.0 });
        let reach = battery_reach(self, "starboard", world.sea_y);
        let vel = self.tvel.as_ref().map(|t| t.1).or(enemy.vel).unwrap_or([0.0; 3]);
        let own = pace_of(&self.ship, world.wind);
        if d > max(range * CLOSE_FROM, reach) {
            let (heading, point) = intercept(pos, own, enemy.pos, Some(vel));
            self.present = None;
            return Plan::new(heading, Some(point), 1.0);
        }
        let (bearing, _) = bearing_to(&self.ship, enemy.pos);
        let my = velocity_of(&self.ship);
        let rel = [vel[0] - my[0], 0.0, vel[2] - my[2]];
        let away = (vel[0] * (enemy.pos[0] - pos[0]) + vel[2] * (enemy.pos[2] - pos[2])) / max(1e-6, d);
        let ev = h2(vel[0], vel[2]);
        if ev > 0.3 {
            let e_yaw = atan2(vel[0], vel[2]);
            let off_bow = wrap_angle(heading_to(enemy.pos, pos) - e_yaw).abs();
            let flees = enemy.ship.as_ref().is_some_and(|s| s.mode == "flee");
            if ((flees && away > 0.0) || away > CHASE_AWAY * own) && off_bow > ABAFT_DEG * DEG {
                let f = forward_of_yaw(e_yaw);
                let r = [f[2], 0.0, -f[0]];
                let on_side =
                    if (pos[0] - enemy.pos[0]) * r[0] + (pos[2] - enemy.pos[2]) * r[2] >= 0.0 { 1.0 } else { -1.0 };
                let out = if d > range * CHASE_SHEER { 0.0 } else { range };
                self.present = None;
                let chasers =
                    if out != 0.0 && !out.is_nan() { None } else { self.chaser_lead(enemy, rel, eh, world.sea_y) };
                if let Some(c) = chasers {
                    return Plan::new(heading_to(pos, c), Some(c), 1.0);
                }
                let berth = [enemy.pos[0] + r[0] * on_side * out, enemy.pos[1], enemy.pos[2] + r[2] * on_side * out];
                let (heading, point) = intercept(pos, own, berth, Some(vel));
                return Plan::new(heading, Some(point), 1.0);
            }
        }
        let bow_reach = battery_reach(self, "bow", world.sea_y);
        if self.cls.tactic == "bow"
            && self.guns.ready("bow")
            && d <= bow_reach * PRESENT_WITHIN
            && bearing.abs() <= BOW_SWING * DEG
        {
            if let Some(g) = battery_of(hull, "bow").and_then(|b| gun_of(b.0)) {
                let lead = lead_point(pos, enemy.pos, rel, g.speed);
                if h2(lead[0] - pos[0], lead[2] - pos[2]) >= lay_min(hull, "bow", eh) {
                    self.present = None;
                    return Plan::new(heading_to(pos, lead), Some(lead), 1.0);
                }
            }
        }
        let speed_of = |side: &str| battery_of(hull, side).and_then(|b| gun_of(b.0)).map_or(f64::NAN, |g| g.speed);
        let close_in = if away > 0.0 {
            asin(clamp((away + CHASE_MARGIN * own) / max(0.5, self.ship.speed), 0.0, 1.0))
        } else {
            0.0
        };
        let sides: Vec<&'static str> = ["starboard", "port"]
            .into_iter()
            .filter(|s| battery_of(hull, s).is_some_and(|b| b.0 != "barrel"))
            .collect();
        if sides.is_empty() {
            self.present = None;
            return Plan::new(heading_to(pos, enemy.pos), Some(enemy.pos), 1.0);
        }
        let held_ok = self.present.as_ref().is_some_and(|p| sides.contains(&p.side));
        if !held_ok || self.present.as_ref().is_some_and(|p| self.clock - p.at >= NAV_EVERY_S) {
            let rate = max(max_turn_rate(&self.ship), TURN_FLOOR * DEG);
            let (from, near, _, half) = lookout(&self.ship);
            let mut cost: Vec<f64> = vec![];
            for side in &sides {
                let ideal = self.heading_for(side, enemy, rel, d, range, dead_zone, reach, away, close_in);
                let h = sailable(hull, ideal, world.wind);
                let turn_s = wrap_angle(h - self.ship.yaw).abs() / rate;
                let off = wrap_angle(ideal - h).abs() / DEG;
                let gun = battery_of(hull, side).map_or("", |b| b.0);
                let lead = lead_point(pos, enemy.pos, rel, speed_of(side));
                let no_bear = if off > self.fire_window(enemy, lead, gun, BEAR_DEG) { NO_BEAR_S } else { 0.0 };
                let foul =
                    if course_clear(pos, h, near, is_water, half, from, f64::INFINITY, SCAN_STEP) { 0.0 } else { 1e4 };
                cost.push(max(turn_s, self.guns.left(side)) + off * BEAR_COST_S + no_bear + foul);
            }
            let held = if held_ok { self.present.as_ref().map(|p| p.side) } else { None };
            let ix = |s: &str| sides.iter().position(|x| *x == s).unwrap_or(0);
            let hold = |s: &str| match held {
                Some(h) if h == s => 0.0,
                Some(_) => SIDE_HOLD_S,
                None => 0.0,
            };
            let mut best = held.unwrap_or(sides[0]);
            for side in &sides {
                if cost[ix(side)] + hold(side) < cost[ix(best)] + hold(best) {
                    best = side;
                }
            }
            let lays = Some(best) == held && self.present.as_ref().is_some_and(|p| p.lays);
            self.present = Some(Present { side: best, at: self.clock, lays });
        }
        let side = self.present.as_ref().map_or("starboard", |p| p.side);
        let ideal = self.heading_for(side, enemy, rel, d, range, dead_zone, reach, away, close_in);
        let lays = self.bend_of(side, enemy, rel, d, range, dead_zone, reach, away, close_in) == 0.0;
        if let Some(p) = &mut self.present {
            p.lays = lays;
        }
        let want = sailable(hull, ideal, world.wind);
        let gun = battery_of(hull, side).map_or("", |b| b.0);
        let lead = lead_point(pos, enemy.pos, rel, speed_of(side));
        let presented = self.guns.ready(side)
            && d <= reach * PRESENT_WITHIN
            && wrap_angle(want - self.ship.yaw).abs() < 30.0 * DEG
            && wrap_angle(ideal - want).abs() / DEG <= self.fire_window(enemy, lead, gun, BEAR_DEG);
        let mut plan = Plan::new(want, None, 1.0);
        plan.sailable = true;
        plan.track = true;
        if !presented {
            return plan;
        }
        let f = forward_of_yaw(self.ship.yaw);
        let pace =
            vel[0] * f[0] + vel[2] * f[2] + PRESENT_GAIN * ((lead[0] - pos[0]) * f[0] + (lead[2] - pos[2]) * f[2]);
        let best = max(0.5, pace_of(&self.ship, world.wind) * wind_factor(off_run_of(self.ship.yaw, world.wind)));
        plan.sails = clamp(pace / best, PRESENT_SAILS, 1.0);
        plan
    }

    /// Whether a loaded side holds the lead in reach once round to it and run out (`engageCourse`'s `holdsLead`).
    #[allow(clippy::too_many_arguments)]
    fn holds_lead(&self, side: &str, enemy: &Contact, rel: [f64; 3], reach: f64, away: f64) -> bool {
        let pos = self.ship.pos;
        let speed = battery_of(self.ship.hull, side).and_then(|b| gun_of(b.0)).map_or(f64::NAN, |g| g.speed);
        let l = lead_point(pos, enemy.pos, rel, speed);
        let ld = h2(l[0] - pos[0], l[2] - pos[2]);
        if self.present.as_ref().is_some_and(|p| p.side == side && p.lays) {
            return ld <= reach * RUN_OUT_REACH;
        }
        let abeam = wrap_angle(heading_to(pos, l) - (if side == "starboard" { 1.0 } else { -1.0 }) * 90.0 * DEG);
        let tau = usize::try_from(self.ship.hull).ok().and_then(|h| TURN_TAU.get(h)).copied().unwrap_or(1.0);
        let round = wrap_angle(abeam - self.ship.yaw).abs() / max(max_turn_rate(&self.ship), TURN_FLOOR * DEG)
            + 4.0 * tau
            + RUN_OUT_S;
        ld + max(0.0, away) * round <= reach * RUN_OUT_REACH
    }

    /// The bend off the beam a side lays at (`engageCourse`'s `bendOf`).
    #[allow(clippy::too_many_arguments)]
    fn bend_of(
        &self,
        side: &str,
        enemy: &Contact,
        rel: [f64; 3],
        d: f64,
        range: f64,
        dead_zone: f64,
        reach: f64,
        away: f64,
        close_in: f64,
    ) -> f64 {
        if self.guns.ready(side)
            && d <= reach * PRESENT_WITHIN
            && d >= max(range * POINT_BLANK, dead_zone)
            && self.holds_lead(side, enemy, rel, reach, away)
        {
            return 0.0;
        }
        if d < dead_zone {
            return -2.0 * RANGE_BEND * DEG;
        }
        let b = clamp((d - range) / range, -1.0, 1.0) * RANGE_BEND * DEG;
        if d > range {
            max(b, close_in)
        } else {
            b
        }
    }

    /// The heading that lays a side's lead abeam, bent (`engageCourse`'s `headingFor`).
    #[allow(clippy::too_many_arguments)]
    fn heading_for(
        &self,
        side: &str,
        enemy: &Contact,
        rel: [f64; 3],
        d: f64,
        range: f64,
        dead_zone: f64,
        reach: f64,
        away: f64,
        close_in: f64,
    ) -> f64 {
        let pos = self.ship.pos;
        let speed = battery_of(self.ship.hull, side).and_then(|b| gun_of(b.0)).map_or(f64::NAN, |g| g.speed);
        let lead = lead_point(pos, enemy.pos, rel, speed);
        let s = if side == "starboard" { 1.0 } else { -1.0 };
        let bend = self.bend_of(side, enemy, rel, d, range, dead_zone, reach, away, close_in);
        wrap_angle(heading_to(pos, lead) - s * (90.0 * DEG - bend))
    }

    /// The guns of one step (`gunnery`).
    fn gunnery(&mut self, world: &mut World, enemy: Option<&Contact>, out: &mut CaptainOut, broadsides: bool) {
        let Some(enemy) = enemy else {
            self.run_out.clear();
            return;
        };
        let (bearing, dist) = bearing_to(&self.ship, enemy.pos);
        let deg = bearing / DEG;
        let pose = Pose {
            position: self.ship.pos,
            rotation: quat_of_yaw(self.ship.yaw),
            velocity: Some(velocity_of(&self.ship)),
            hull: self.ship.hull,
        };
        let my = velocity_of(&self.ship);
        let ev = enemy.vel.unwrap_or([0.0; 3]);
        let rel = [ev[0] - my[0], 0.0, ev[2] - my[2]];
        self.battery(world, enemy, out, &pose, rel, broadsides, "starboard", 90.0, RUN_OUT_DEG, BEAR_DEG);
        self.battery(world, enemy, out, &pose, rel, broadsides, "port", -90.0, RUN_OUT_DEG, BEAR_DEG);
        self.battery(world, enemy, out, &pose, rel, broadsides, "bow", 0.0, BOW_RUN_OUT, BOW_BEAR);
        let barrel = battery_of(self.ship.hull, "stern").is_some_and(|b| b.0 == "barrel");
        if deg.abs() > 160.0 && dist < 45.0 && self.guns.ready("stern") && barrel {
            if let Some(solution) = aim_solution(&pose, "stern", world.sea_y, &Lay::default()) {
                out.barrels.push(solution);
                let cs = self.damage.crew_share();
                self.guns.fired("stern", cs);
            }
        }
    }

    /// One battery of `gunnery`: run out as it bears, fired once out and laid through her.
    #[allow(clippy::too_many_arguments)]
    fn battery(
        &mut self,
        world: &mut World,
        enemy: &Contact,
        out: &mut CaptainOut,
        pose: &Pose,
        rel: [f64; 3],
        broadsides: bool,
        side: &'static str,
        bearing_want: f64,
        arc: f64,
        bear: f64,
    ) {
        let bat = battery_of(self.ship.hull, side);
        let Some((gun, muzzles)) =
            bat.filter(|b| b.0 != "barrel" && (broadsides || !(side == "starboard" || side == "port")))
        else {
            self.run_out.remove(side);
            return;
        };
        let Some(row) = gun_of(gun) else { return };
        let sea_y = world.sea_y;
        let shot = self.guns.load(side);
        let g = shot_gun(gun, row, shot);
        let lead = lead_point(self.ship.pos, enemy.pos, rel, g.speed);
        let (to_bearing, to_dist) = bearing_to(&self.ship, lead);
        let err = wrap_angle(to_bearing - bearing_want * DEG).abs() / DEG;
        let loaded = self.guns.ready(side);
        let reach = battery_reach(self, side, sea_y);
        let in_reach = to_dist <= reach * 1.02;
        let more = hull_more(enemy.hull.unwrap_or(LARGE_BOAT));
        let rig = if shot == Some("chain") { more.rig.map(|r| [sea_y + r[0], sea_y + r[1]]) } else { None };
        let band = rig.unwrap_or([sea_y, sea_y + more.top]);
        let aim_y = match rig {
            Some(r) => (r[0] + r[1]) / 2.0,
            None => sea_y + more.top * AIM_FREEBOARD,
        };
        let pos = self.ship.pos;
        let lay = |k: f64| {
            let l = Lay {
                target: Some([pos[0] + (lead[0] - pos[0]) * k, lead[1], pos[2] + (lead[2] - pos[2]) * k]),
                target_y: Some(aim_y),
                shot: shot.map(str::to_string),
                ..Lay::default()
            };
            aim_solution(pose, side, sea_y, &l)
        };
        let clear = !self.line_foul(&muzzles, lead, enemy, world);
        let strikes = || lay(1.0).is_some_and(|sol| lay_passes(&sol, lead, band));
        let window = self.fire_window(enemy, lead, gun, bear);
        let Some(since) = self.run_out.get(side).copied() else {
            if self.run_in.get(side).copied().unwrap_or(f64::NEG_INFINITY) > self.clock - RUN_IN_S {
                return;
            }
            let soon = err <= window
                || self.bears_within(lead, enemy, if side == "bow" { 0.0 } else { bearing_want }, window) <= RUN_OUT_S;
            if loaded && to_dist <= reach * RUN_OUT_REACH && err <= arc && soon && clear && strikes() {
                self.run_out.insert(side, self.clock);
                out.run_outs.push(side);
            }
            return;
        };
        if !loaded || !in_reach || err > RUN_IN_DEG || !clear || self.clock - since > RUN_OUT_S + RUN_OUT_WAIT_S {
            self.run_out.remove(side);
            self.run_in.insert(side, self.clock);
            return;
        }
        if self.clock - since < RUN_OUT_S || err > window {
            return;
        }
        if !strikes() {
            return;
        }
        let k = 1.0 + ((world.random)() - 0.5) * LAY_ERR * (1.0 - self.cls.skill);
        let Some(solution) = lay(k) else { return };
        out.volleys.push(CaptainVolley { side, solution });
        let cs = self.damage.crew_share();
        self.guns.fired(side, cs);
        self.run_out.remove(side);
        self.last_fire = world.now;
    }
}

/// Who asks `hostile`: her faction, temper, crown, the blows she remembers and her power.
struct Asker<'a> {
    faction: &'a str,
    temper: &'a str,
    crown: Option<&'a str>,
    provoked: &'a HashMap<String, f64>,
    power: &'a dyn Fn() -> FighterMeasure,
}

/// Who she is asked of: `hull_share` already read as the JS reads it (her word's, else her ship's, else whole).
struct Quarry<'a> {
    id: &'a str,
    player: bool,
    faction: Option<&'a str>,
    notoriety: Option<f64>,
    hull_share: f64,
    crippled: bool,
    size_up: &'a dyn Fn() -> Option<FighterMeasure>,
}

/// `hostile` and `takesPrize`.
fn hostile_by(ship: &Asker, c: &Quarry, notoriety: &dyn Fn(Option<&str>) -> f64, now: f64) -> bool {
    if ship.provoked.get(c.id).copied().unwrap_or(f64::NEG_INFINITY) > now - PROVOKED_S {
        return true;
    }
    let f = ship.faction;
    let takes_prize = || {
        if ship.temper != "wary" {
            return true;
        }
        if c.crippled || c.hull_share < GRAPPLE_HULL {
            return true;
        }
        (c.size_up)().is_some_and(|theirs| odds(&(ship.power)(), &theirs) >= WARY_ODDS)
    };
    if c.player {
        if f == "pirate" {
            return takes_prize();
        }
        if f == "navy" {
            let n = match c.notoriety {
                Some(n) => n,
                None => notoriety(ship.crown),
            };
            return n >= NAVY_HUNTS;
        }
        return false;
    }
    let g = c.faction;
    if f == "pirate" {
        return (g == Some("merchant") || g == Some("navy")) && takes_prize();
    }
    if f == "navy" {
        return g == Some("pirate");
    }
    false
}

/// A contact sized up (`sizeUp`): its `power` word, else her own ship's; `None` when she cannot be.
fn size_up(c: &Contact) -> Option<FighterMeasure> {
    match c.power {
        Some(PowerWord::Measure(m)) => Some(m),
        Some(PowerWord::Number) => c.hull.map(|hull| {
            fighting_power(FighterSpec {
                hull_share: c.hull_share.unwrap_or(1.0),
                player: true,
                ..FighterSpec::new(hull, hull_more(hull).hull_hp)
            })
        }),
        None => c.ship.as_ref().map(|s| s.power),
    }
}
