//! Port of src/world/imperialHomes.js: a slice of the Imperial City's fabric homes for its living town - a building
//! `{ key, type, quality, faction }` and its one door, on the widest of its street fronts with open ground before it.

use super::fabric::{fabric_cell, fabric_closed_of, fabric_ground_in, outward_of, Plot};
use super::imperial::{IMPERIAL_CELLS, IMPERIAL_SPAN};
use super::imperial_city::{imperial_cell, imperial_closed, Cell, P2};
use super::mournhold::BLOCK_M;
use crate::dungeon::hash32;
use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

/// One plot with a street front in this many a home (a shop, a tavern).
pub const HOMES_EVERY: usize = 16;
/// A slice's homes, at the fewest and the most.
pub const HOMES_MIN: usize = 24;
pub const HOMES_MAX: usize = 160;
/// Of the homes, one in TAVERN_EVERY a tavern, else one in SHOP_EVERY a shop (its kind off its key), else a house.
pub const TAVERN_EVERY: u32 = 12;
pub const SHOP_EVERY: u32 = 5;
/// src/world/buildingNames.js BUILDING_TYPES, the ones a home takes.
pub const TAVERN: i32 = 15;
pub const HOUSE1: i32 = 17;
/// The shops a fabric's front keeps: GeneralStore, Alchemist, Armorer, WeaponSmith, PawnShop, ClothingStore,
/// GemStore, Bookseller.
pub const FABRIC_SHOPS: [i32; 8] = [9, 0, 2, 13, 12, 6, 8, 5];
/// How far out from its front a home's door stands, metres.
pub const DOOR_OUT: f64 = 0.8;
/// The lowest key a fabric's home takes: past every key of a Daggerfall block's buildings.
pub const FABRIC_HOME_KEY_MIN: u32 = 0x80000;

const B: f64 = BLOCK_M;
const HALF: f64 = (IMPERIAL_CELLS / 2) as f64;
/// How far inside its slice's edge a home's door stands, metres (a walker's grid cell and its step before the door).
const NAV_EDGE: f64 = 3.2;
const HOMES_KEEP: usize = 32;
/// A door: x, z and its normal, the city's metres.
type Door = (f64, f64, P2);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HomeBuilding {
    pub key: u32,
    pub kind: i32,
    pub quality: u32,
    pub faction_id: i32,
}
/// A home's door in the slice's location frame (metres east and north of its south-west corner), its normal out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HomeDoor {
    pub key: u32,
    pub x: f64,
    pub z: f64,
    pub nx: f64,
    pub nz: f64,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Homes {
    pub buildings: Vec<HomeBuilding>,
    pub doors: Vec<HomeDoor>,
}

thread_local! {
    /// The homes lately asked, by slice, oldest first (an LRU).
    static HOMES: RefCell<Vec<(i32, Rc<Homes>)>> = const { RefCell::new(Vec::new()) };
}

/// `fabricGroundAt(x, z)`: the fabric's ground at a point of the city.
pub fn fabric_ground_at(x: f64, z: f64) -> u8 {
    let l = fabric_cell((z / B + HALF).floor() as i32, (x / B + HALF).floor() as i32);
    fabric_ground_in(&l, x, z)
}

/// `fabricHomesIn(s)`: a slice's fabric homes (`s` = sy * IMPERIAL_SPAN + sx). The homes are the first candidates by
/// their keys' hash that have a door inside the slice's walkers' grid, then in their keys' order.
pub fn fabric_homes_in(s: i32) -> Rc<Homes> {
    if let Some(had) = HOMES.with(|h| {
        let mut h = h.borrow_mut();
        let i = h.iter().position(|(k, _)| *k == s)?;
        let e = h.remove(i);
        let out = e.1.clone();
        h.push(e);
        Some(out)
    }) {
        return had;
    }
    let (sx, sy) = (s % IMPERIAL_SPAN, s.div_euclid(IMPERIAL_SPAN));
    let ox = (f64::from(sx * 8) - HALF) * B;
    let oz = (f64::from(sy * 8 + 8) - HALF) * B;
    let candidates = home_candidates(s);
    let n = candidates
        .len()
        .min(HOMES_MIN.max(HOMES_MAX.min(dfo_js::round(candidates.len() as f64 / HOMES_EVERY as f64) as usize)));
    let mut order: Vec<(&Rc<Plot>, u32)> = candidates.iter().map(|p| (p, hash32(&[p.key, 0x686f6d65]))).collect();
    order.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.key.cmp(&b.0.key)));
    let mut chosen: Vec<(&Rc<Plot>, Door)> = Vec::new();
    for (p, _) in order {
        if chosen.len() >= n {
            break;
        }
        if let Some(door) = door_of(p) {
            let (dx, dz) = (door.0 - ox, oz - door.1);
            if dx > NAV_EDGE && dx < 8.0 * B - NAV_EDGE && dz > NAV_EDGE && dz < 8.0 * B - NAV_EDGE {
                chosen.push((p, door));
            }
        }
    }
    chosen.sort_by_key(|c| c.0.key);
    let mut out = Homes::default();
    for (p, (x, z, nrm)) in chosen {
        let key = p.key;
        let h = hash32(&[key, 0x74797065]);
        let kind = if h.is_multiple_of(TAVERN_EVERY) {
            TAVERN
        } else if h.is_multiple_of(SHOP_EVERY) {
            FABRIC_SHOPS[((h >> 8) % FABRIC_SHOPS.len() as u32) as usize]
        } else {
            HOUSE1 + ((h >> 4) % 4) as i32
        };
        out.buildings.push(HomeBuilding { key, kind, quality: 1 + ((h >> 12) % 20), faction_id: 0 });
        out.doors.push(HomeDoor { key, x: x - ox, z: oz - z, nx: nrm[0], nz: -nrm[1] });
    }
    let out = Rc::new(out);
    HOMES.with(|h| {
        let mut h = h.borrow_mut();
        h.push((s, out.clone()));
        if h.len() > HOMES_KEEP {
            h.remove(0);
        }
    });
    out
}

/// `homeCandidates(s)`: every plot of the slice's own cells with a street front, none of a court's back range, its
/// key past FABRIC_HOME_KEY_MIN, each once.
pub fn home_candidates(s: i32) -> Vec<Rc<Plot>> {
    let (sx, sy) = (s % IMPERIAL_SPAN, s.div_euclid(IMPERIAL_SPAN));
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for pr in 0..8 {
        for pc in 0..8 {
            let (r, c) = (sy * 8 + pr, sx * 8 + pc);
            if imperial_cell(r, c) != Some(Cell::Own) {
                continue;
            }
            for p in &fabric_cell(r, c).plots {
                if p.out == 0 || p.back || p.key < FABRIC_HOME_KEY_MIN || !seen.insert(p.key) {
                    continue;
                }
                out.push(p.clone());
            }
        }
    }
    out
}

/// `doorOf(p)`: the middle of the widest of a plot's street fronts (the first on a tie) whose ground DOOR_OUT before
/// it and a step further is open, as (x, z, normal) in the city's metres; None where no front has.
pub fn door_of(p: &Plot) -> Option<Door> {
    let mut fronts: Vec<usize> = (0..4).filter(|k| p.out & (1 << k) != 0).collect();
    fronts.sort_by(|&a, &b| p.sw[b].partial_cmp(&p.sw[a]).unwrap_or(std::cmp::Ordering::Equal).then(a.cmp(&b)));
    for e in fronts {
        let (a, b, nrm) = (p.q[e], p.q[(e + 1) & 3], outward_of(&p.q, e));
        let m = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
        let open = |d: f64| {
            let (x, z) = (m[0] + nrm[0] * d, m[1] + nrm[1] * d);
            !fabric_closed_of(fabric_ground_at(x, z)) && !imperial_closed(x, z)
        };
        if open(DOOR_OUT) && open(DOOR_OUT + 1.6) {
            return Some((m[0] + nrm[0] * DOOR_OUT, m[1] + nrm[1] * DOOR_OUT, nrm));
        }
    }
    None
}
