//! Trouble on the road (`src/systems/livingWorld/trouble.js`): what a party meets between two towns, and what comes
//! of it. At most one encounter a trip, its chance the walk's (weighed by the ground), certain for a party carrying a
//! fated death. The foes are the land's (the host's [`TroubleWorld::foes_of`]) or an outlaw band's; the end is the
//! party's strength against theirs, the lives' dice, and the character's own turn of the fight.
//!
//! CLIENT-DECIDES: the hold-up's outcome (`robbed`, src/systems/livingWorld/trouble.js:169) and who falls are rolled on the client from the
//! trip's seed; no server checks them.

use crate::lw_census::Resident;
use crate::lw_day_plan::DAY_MIN;
use crate::lw_outlaws::BandTrouble;
use crate::lw_seed::{lw_rng, text_seed, SeededRng};
use crate::lw_trips::{
    dry_stop, inn_ahead, party_at, way_at, when_walked, Fallen, Halt, Trip, NATIVE_PIXEL, PATROL_RISK, WALK_TO_H,
};
use dfo_sheet::js::{max, min};
use std::rc::Rc;

/// A day's walking's chance of trouble, on middling ground.
pub const RISK_PER_DAY: f64 = 0.09;
/// A trip's chance of trouble is never more than this.
pub const RISK_MAX: f64 = 0.55;
/// Of the encounters on a leg that spans a night, the share that fall on the camp.
pub const CAMP_SHARE: f64 = 0.3;
/// A party under this share of a band's strength yields to it.
pub const ROB_RATIO: f64 = 0.6;
/// The most foes an encounter is.
pub const FOES_MAX: f64 = 6.0;
const TROU: f64 = 0x54524f55u32 as f64;

/// `GROUND_RISK`: the ground a way crosses, weighing its risk.
pub fn ground_risk(kind: &str) -> Option<f64> {
    Some(match kind {
        "road" => 0.6,
        "track" => 0.9,
        "open" => 1.4,
        _ => return None,
    })
}

/// `HALT_MIN`: the party held where it fell (minutes), by the end.
pub fn halt_min(shape: &str) -> f64 {
    match shape {
        "driven" => 25.0,
        "won" => 60.0,
        "fled" => 15.0,
        "fell" => 45.0,
        "robbed" => 30.0,
        _ => f64::NAN,
    }
}

/// `FIGHT_MIN`: the fight's own minutes of the halt.
pub fn fight_min(shape: &str) -> f64 {
    match shape {
        "driven" => 10.0,
        "won" => 25.0,
        "fled" => 8.0,
        "fell" => 20.0,
        "robbed" => 10.0,
        _ => f64::NAN,
    }
}

/// `strengthOf(res)`: a member's weight in a fight.
pub fn strength_of(res: &Resident) -> f64 {
    if res.cls.is_some() {
        4.0 + 1.5 * res.level
    } else if res.job == "merchant" {
        1.5
    } else {
        1.0
    }
}

/// `foeStrength(level)`: a foe's weight.
pub fn foe_strength(level: f64) -> f64 {
    1.0 + 0.6 * max(1.0, level)
}

/// A trip's encounter. `leg` is `out`, `back`, `dive` or `sea`; `kind` how it ended for the party (`driven`, `won`,
/// `fled`, `fell`, `robbed`), `shape` the dice's (the halt's length); `dead` the ids the lives take.
#[derive(Clone, Debug, PartialEq)]
pub struct Encounter {
    pub id: String,
    pub leg: &'static str,
    pub camp: bool,
    pub t0: f64,
    pub t1: f64,
    pub fight_end: f64,
    pub s: f64,
    pub x: f64,
    pub z: f64,
    pub px: f64,
    pub py: f64,
    pub foes: Vec<f64>,
    pub level: f64,
    pub kind: &'static str,
    pub shape: Option<&'static str>,
    pub dead: Vec<String>,
    pub band: Option<String>,
    pub band_name: Option<String>,
    pub inside: bool,
    pub at_sea: bool,
}

/// What `foesOf` is asked: the place's climate (or a dungeon's type), the minute, the level and the group's size.
#[derive(Clone, Debug, PartialEq)]
pub struct FoeAsk {
    pub climate_index: f64,
    pub px: Option<f64>,
    pub py: Option<f64>,
    pub dungeon_type: Option<f64>,
    pub minute: f64,
    pub level: f64,
    pub size: f64,
}

/// What the trouble asks of the host (`TroubleWorld`). A method left at its default is the JS's absent callback.
pub trait TroubleWorld {
    /// The climate index of a map pixel.
    fn climate_at(&self, px: f64, py: f64) -> f64;
    /// The land's group there (mobile types), drawing on `rolls`; `None` for none.
    fn foes_of(&self, q: &FoeAsk, rolls: &mut SeededRng) -> Option<Vec<f64>>;
    /// A foe's level; `None` when the host says nothing (the party's level).
    fn foe_level(&self, _kind: f64, _level: f64) -> Option<f64> {
        None
    }
    /// Whether the lives take this member on this trip (the character's turns read).
    fn dies(&self, _res: &Resident, _trip: &Trip) -> bool {
        false
    }
    /// The lives' own dice for this member, the character's turns aside (the JS's `diced ?? dies`).
    fn diced(&self, res: &Resident, trip: &Trip) -> bool {
        self.dies(res, trip)
    }
    /// The character's own turn of an encounter: `won`, `lost` or none.
    fn turn_of(&self, _enc_id: &str) -> Option<&'static str> {
        None
    }
    /// Whether a patrol keeps the trip's road.
    fn covered(&self, _trip: &Trip) -> bool {
        false
    }
    /// An outlaw band's trouble there, or none.
    fn band_at(&self, _trip: &Trip, _px: f64, _py: f64, _t: f64) -> Option<BandTrouble> {
        None
    }
}

fn level_of(trip: &Trip) -> f64 {
    trip.party.iter().filter(|m| m.cls.is_some()).fold(max(1.0, 2.0), |a, m| max(a, m.level))
}

/// `troubleOf(trip, world)`: the trouble a trip meets, or none.
pub fn trouble_of(trip: &Trip, world: &dyn TroubleWorld) -> Option<Encounter> {
    if trip.sea.is_some() {
        return sea_trouble(trip, world);
    }
    let walk = max(0.0, trip.way.len - trip.trim0 - trip.trim1);
    if !(walk > 0.0) || !(trip.pace > 0.0) {
        return None;
    }
    let walk_min = walk / trip.pace;
    let days = max(1.0, (walk_min / 720.0).ceil());
    let fated: Vec<String> = trip.party.iter().filter(|m| world.diced(m, trip)).map(|m| m.id.clone()).collect();
    let dead: Vec<String> = trip.party.iter().filter(|m| world.dies(m, trip)).map(|m| m.id.clone()).collect();
    if trip.dive.is_some() && (!fated.is_empty() || !dead.is_empty()) {
        return Some(dive_trouble(trip, &dead, world, &fated));
    }
    let mut rng = lw_rng(&[f64::from(text_seed(&trip.id)), TROU]);
    let kinds = &trip.way.kinds;
    let ground = if kinds.is_empty() {
        1.0
    } else {
        kinds.iter().fold(0.0, |a, k| a + ground_risk(k).unwrap_or(1.0)) / kinds.len() as f64
    };
    let risk = min(RISK_MAX, RISK_PER_DAY * 2.0 * days * ground) * if world.covered(trip) { PATROL_RISK } else { 1.0 };
    let u = rng.next_f64();
    if fated.is_empty() && dead.is_empty() && u >= risk {
        return None;
    }
    let leg = if rng.next_f64() < (if fated.is_empty() { 0.5 } else { 0.7 }) { "out" } else { "back" };
    let leg_start = if leg == "out" { trip.out_t0 } else { trip.back_t0 };
    let mut wm = (0.15 + 0.7 * rng.next_f64()) * walk_min;
    let mut t0 = when_walked(leg_start, wm);
    let mut camp = false;
    let (walk_wm, walk_t0) = (wm, t0);
    let first_light = when_walked(leg_start, 0.0);
    let day_end = (first_light / DAY_MIN).floor() * DAY_MIN + WALK_TO_H * 60.0;
    let first_day = max(0.0, day_end - first_light);
    if rng.next_f64() < CAMP_SHARE && first_day > 0.0 && first_day < walk_min {
        wm = first_day;
        t0 = day_end + 4.0 * 60.0;
        camp = true;
    }
    let along = |wm: f64| {
        if leg == "out" {
            trip.trim0 + trip.pace * wm
        } else {
            trip.way.len - trip.trim1 - trip.pace * wm
        }
    };
    let mut s = along(wm);
    let dir = if leg == "out" { 1.0 } else { -1.0 };
    if camp && inn_ahead(&trip.way, s, dir, trip.trim0, trip.way.len - trip.trim1).is_some() {
        wm = walk_wm;
        t0 = walk_t0;
        camp = false;
        s = along(wm);
    }
    if !camp && party_at(trip, t0).inn.is_some() {
        let end = if leg == "out" { trip.out_t1 } else { trip.back_t1 };
        t0 = t0.ceil();
        while t0 < end && party_at(trip, t0).inn.is_some() {
            t0 += 1.0;
        }
        s = party_at(trip, t0).s.unwrap_or(s);
    }
    if trip.way.dry.is_some() {
        let end = if leg == "out" { trip.out_t1 } else { trip.back_t1 };
        let dry = dry_stop(&trip.way, s, dir, trip.trim0, trip.way.len - trip.trim1);
        if dry != s {
            s = dry;
            t0 = t0.ceil();
            while t0 < end {
                let a = party_at(trip, t0);
                if a.s.is_some_and(|x| dir * (x - s) >= 0.0) {
                    break;
                }
                t0 += 1.0;
            }
            t0 = min(t0, end);
        }
    }
    let p = way_at(&trip.way, s);
    let px = (p.x / NATIVE_PIXEL).floor();
    let py = 499.0 - (p.z / NATIVE_PIXEL).floor();
    let level = level_of(trip);
    let n = trip.party.len() as f64;
    let size = if fated.is_empty() {
        min(FOES_MAX, 1.0 + (rng.next_f64() * (n + 1.0)).floor())
    } else {
        min(FOES_MAX, n + 2.0)
    };
    let outlaws = world.band_at(trip, px, py, t0);
    let foes = match &outlaws {
        Some(o) => o.foes.clone(),
        None => {
            let q = FoeAsk {
                climate_index: world.climate_at(px, py),
                px: Some(px),
                py: Some(py),
                dungeon_type: None,
                minute: t0,
                level,
                size,
            };
            world.foes_of(&q, &mut rng).unwrap_or_default()
        }
    };
    let foe_lv = outlaws.as_ref().map_or(level, |o| o.level);
    if foes.is_empty() && fated.is_empty() && dead.is_empty() {
        return None;
    }
    let shape: &'static str = if !fated.is_empty() {
        if fated.contains(&trip.leader.id) {
            "fell"
        } else {
            "won"
        }
    } else {
        let s_p = trip.party.iter().fold(0.0, |a, m| a + strength_of(m));
        let s_f = foes.iter().fold(0.0, |a, f| {
            a + foe_strength(if outlaws.is_some() { foe_lv } else { world.foe_level(*f, level).unwrap_or(level) })
        });
        let p_win = s_p / (s_p + s_f);
        if outlaws.is_some() && s_p < ROB_RATIO * s_f {
            "robbed"
        } else {
            let r = rng.next_f64();
            if r < 0.55 * p_win {
                "driven"
            } else if r < p_win {
                "won"
            } else {
                "fled"
            }
        }
    };
    let mut kind = if dead.contains(&trip.leader.id) {
        "fell"
    } else if shape == "fell" {
        "won"
    } else {
        shape
    };
    let id = format!("{}:e", trip.id);
    match world.turn_of(&id) {
        Some("won") if kind != "fell" => kind = "won",
        Some("lost") if kind == "driven" || kind == "won" => kind = "fled",
        _ => {}
    }
    Some(Encounter {
        id,
        leg,
        camp,
        t0,
        t1: t0 + halt_min(shape),
        fight_end: t0 + fight_min(shape),
        s,
        x: p.x,
        z: p.z,
        px,
        py,
        foes,
        level: foe_lv,
        kind,
        shape: Some(shape),
        dead,
        band: outlaws.as_ref().map(|o| o.band.key.clone()),
        band_name: outlaws.as_ref().map(|o| o.band.name.clone()),
        inside: false,
        at_sea: false,
    })
}

/// `diveTrouble(trip, dead, world, fated)`: a dive's fated death met inside, at a seeded hour of its time there.
pub fn dive_trouble(trip: &Trip, dead: &[String], world: &dyn TroubleWorld, fated: &[String]) -> Encounter {
    let [d0, d1] = trip.dive.unwrap_or([f64::NAN, f64::NAN]);
    let mut rng = lw_rng(&[f64::from(text_seed(&trip.id)), TROU, 0x64656570 as f64]);
    let t0 = d0 + (d1 - d0) * (0.2 + 0.6 * rng.next_f64());
    let s = trip.way.len - trip.trim1;
    let p = way_at(&trip.way, s);
    let level = level_of(trip);
    let q = FoeAsk {
        climate_index: -1.0,
        px: None,
        py: None,
        dungeon_type: Some(trip.to.dungeon_type.unwrap_or(0.0)),
        minute: t0,
        level,
        size: min(FOES_MAX, trip.party.len() as f64 + 2.0),
    };
    let foes = world.foes_of(&q, &mut rng).unwrap_or_default();
    let shape = if fated.contains(&trip.leader.id) { "fell" } else { "won" };
    let kind = if dead.contains(&trip.leader.id) { "fell" } else { "won" };
    Encounter {
        id: format!("{}:e", trip.id),
        leg: "dive",
        camp: false,
        t0,
        t1: t0 + halt_min(shape),
        fight_end: t0 + fight_min(shape),
        s,
        x: p.x,
        z: p.z,
        px: (p.x / NATIVE_PIXEL).floor(),
        py: 499.0 - (p.z / NATIVE_PIXEL).floor(),
        foes,
        level,
        kind,
        shape: Some(shape),
        dead: dead.to_vec(),
        band: None,
        band_name: None,
        inside: true,
        at_sea: false,
    }
}

/// `seaTrouble(trip, world)`: a passenger the lives take is lost at sea at a seeded hour of a crossing.
pub fn sea_trouble(trip: &Trip, world: &dyn TroubleWorld) -> Option<Encounter> {
    let dead: Vec<String> = trip.party.iter().filter(|m| world.dies(m, trip)).map(|m| m.id.clone()).collect();
    if dead.is_empty() {
        return None;
    }
    let mut rng = lw_rng(&[f64::from(text_seed(&trip.id)), TROU, 0x736561 as f64]);
    let out = rng.next_f64() < 0.6;
    let (a, b) = if out { (trip.out_t0, trip.out_t1) } else { (trip.back_t0, trip.back_t1) };
    let t0 = a + (b - a) * (0.2 + 0.6 * rng.next_f64());
    Some(Encounter {
        id: format!("{}:e", trip.id),
        leg: "sea",
        camp: false,
        t0,
        t1: t0,
        fight_end: t0,
        s: 0.0,
        x: 0.0,
        z: 0.0,
        px: -1.0,
        py: -1.0,
        foes: Vec::new(),
        level: 1.0,
        kind: "fell",
        shape: None,
        dead,
        band: None,
        band_name: None,
        inside: false,
        at_sea: true,
    })
}

/// `troubledTrip(trip, enc)`: the trip as its trouble left it - the encounter, the halt, the fallen, and (fled or
/// fell on the way out) turned home from where it stood.
pub fn troubled_trip(trip: &Trip, enc: Option<Encounter>) -> Trip {
    let Some(enc) = enc else { return trip.clone() };
    let by_id = |id: &String| trip.party.iter().find(|m| m.id == *id).cloned();
    let mut out = trip.clone();
    let fall = |t: f64, s: f64, inside: bool, at_sea: bool| -> Vec<Fallen> {
        enc.dead
            .iter()
            .filter_map(|id| by_id(id).map(|res| Fallen { res, t, s, inside, hand: false, at_sea }))
            .collect()
    };
    if enc.leg == "sea" {
        out.fallen = fall(enc.t0, 0.0, false, true);
        out.turned = false;
        out.enc = Some(Rc::new(enc));
        return out;
    }
    let shape = enc.shape.unwrap_or(enc.kind);
    let fall_at = enc.t0 + fight_min(shape) * 0.6;
    if enc.leg == "dive" {
        out.fallen = fall(fall_at, enc.s, true, false);
        out.turned = false;
        if shape != "fell" {
            out.enc = Some(Rc::new(enc));
            return out;
        }
        let walk = max(0.0, trip.way.len - trip.trim0 - trip.trim1) / trip.pace;
        let back_t0 = min(trip.back_t0, enc.t1);
        out.back_t0 = back_t0;
        out.back_t1 = when_walked(back_t0, walk);
        out.dive = Some([trip.dive.map_or(f64::NAN, |d| d[0]), back_t0]);
        out.enc = Some(Rc::new(enc));
        return out;
    }
    out.fallen = fall(fall_at, enc.s, false, false);
    out.halt = Some(Halt { t0: enc.t0, t1: enc.t1, fight_end: enc.fight_end, s: enc.s, leg: enc.leg });
    let turned = enc.leg == "out" && (enc.kind == "fled" || enc.kind == "fell");
    out.turned = turned;
    let robbed = (enc.kind == "robbed").then(|| (enc.t0, enc.band.clone()));
    if !turned {
        if enc.leg == "out" && enc.t1 > trip.out_t1 {
            out.out_t1 = min(enc.t1, trip.back_t0);
        } else if enc.leg == "back" && enc.t1 > trip.back_t1 {
            out.back_t1 = enc.t1;
        }
        if robbed.is_some() {
            out.robbed = robbed;
        }
        out.enc = Some(Rc::new(enc));
        return out;
    }
    let home = max(0.0, enc.s - trip.trim0) / trip.pace;
    out.out_t1 = enc.t0;
    out.back_t0 = enc.t1;
    out.back_t1 = when_walked(enc.t1, home);
    out.enc = Some(Rc::new(enc));
    out
}
