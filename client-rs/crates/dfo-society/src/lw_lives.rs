//! The lives (`src/systems/livingWorld/lives.js`): who holds a traveller's place in their town, cycle by cycle. Each
//! slot rolls its fate once a cycle against its job's hazard; a counted death empties the place for `VACANT_CYCLES`,
//! then a newcomer holds it. A character's own turns (one spared or fallen beside them, one slain by a hand) are read
//! over the dice.
//!
//! CLIENT-DECIDES: the turns are the character's own record (src/systems/livingWorld/lives.js `roadHits`, `handDeath`); no server checks them.

use crate::lw_seed::lw_roll;
use std::collections::{HashMap, HashSet};

/// A slot's chance a cycle of dying on the road, by job.
pub const HAZARD: [(&str, f64); 6] = [
    ("merchant", 0.006),
    ("mercenary", 0.01),
    ("adventurer", 0.012),
    ("pilgrim", 0.006),
    ("courier", 0.004),
    ("pedlar", 0.004),
];
pub const ROAD_HAZARD: [(&str, f64); 6] = [
    ("carter", 0.003),
    ("hunter", 0.01),
    ("patrol", 0.008),
    ("noble", 0.004),
    ("retainer", 0.008),
    ("minstrel", 0.006),
];
/// The cycles a place stands empty after a death.
pub const VACANT_CYCLES: f64 = 3.0;
const FATE: f64 = 0x46415445 as f64;

/// `hazardOf(job)`.
pub fn hazard_of(job: &str) -> f64 {
    HAZARD.iter().chain(&ROAD_HAZARD).find(|(j, _)| *j == job).map_or(0.0, |(_, h)| *h)
}

/// A character's own turns of fate, keyed `<place>@<cycle>`; the hand deaths with their minute.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Turns {
    pub spared: HashSet<String>,
    pub fallen: HashSet<String>,
    pub slain: HashMap<String, f64>,
    pub died: HashMap<String, f64>,
    pub killed: HashMap<String, f64>,
}

/// The slot the dice are rolled for: the census's id, town, slot and job.
#[derive(Clone, Debug, PartialEq)]
pub struct Slot<'a> {
    pub id: &'a str,
    pub town: f64,
    pub slot: f64,
    pub job: &'a str,
}

/// `placeKeyOf(res)`: the census's id without a newcomer's `~<gen>`.
pub fn place_key_of(id: &str) -> &str {
    match id.rfind('~') {
        Some(i) if i + 1 < id.len() && id[i + 1..].bytes().all(|b| b.is_ascii_digit()) => &id[..i],
        _ => id,
    }
}

/// `turnKey(res, k)`.
pub fn turn_key(id: &str, k: f64) -> String {
    format!("{}@{}", place_key_of(id), dfo_sheet::js::number_to_string(k))
}

/// `handDeath(res, k, turns)`: the minute a hand took the slot's holder in cycle `k`, or none.
pub fn hand_death(res: &Slot, k: f64, turns: Option<&Turns>) -> Option<f64> {
    let t = turns?;
    let key = turn_key(res.id, k);
    t.slain.get(&key).or_else(|| t.died.get(&key)).or_else(|| t.killed.get(&key)).copied()
}

fn dice(res: &Slot, k: f64) -> bool {
    let h = hazard_of(res.job);
    h > 0.0 && lw_roll(&[res.town, res.slot, k, FATE]) < h
}

/// `roadHits(res, k, turns)`: does the road take the slot in cycle `k`.
pub fn road_hits(res: &Slot, k: f64, turns: Option<&Turns>) -> bool {
    let key = turn_key(res.id, k);
    if turns.is_some_and(|t| t.fallen.contains(&key)) {
        return true;
    }
    if turns.is_some_and(|t| t.spared.contains(&key)) {
        return false;
    }
    dice(res, k)
}

/// `fateHits(res, k, turns)`: does the holder die in cycle `k`, the road's fate or a hand's.
pub fn fate_hits(res: &Slot, k: f64, turns: Option<&Turns>) -> bool {
    hand_death(res, k, turns).is_some() || road_hits(res, k, turns)
}

fn quiet_before(res: &Slot, k: f64, turns: Option<&Turns>) -> bool {
    let mut j = k - VACANT_CYCLES;
    while j < k {
        if fate_hits(res, j, turns) {
            return false;
        }
        j += 1.0;
    }
    true
}

/// `deathCounted(res, k, turns)`.
pub fn death_counted(res: &Slot, k: f64, turns: Option<&Turns>) -> bool {
    if !fate_hits(res, k, turns) {
        return false;
    }
    turns.is_some_and(|t| t.fallen.contains(&turn_key(res.id, k)))
        || hand_death(res, k, turns).is_some()
        || quiet_before(res, k, turns)
}

/// The place in a cycle: vacant, or its holder (none the census's own; a number the cycle of the death the newcomer
/// came after); whether the road takes the holder (`dies`), the dice's own death (`diced`), and a hand's minute.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlaceAt {
    pub vacant: bool,
    pub holder: Option<f64>,
    pub dies: bool,
    pub diced: bool,
    pub since: Option<f64>,
    pub hand: Option<f64>,
}

/// `placeAt(res, k, turns)`.
pub fn place_at(res: &Slot, k: f64, turns: Option<&Turns>) -> PlaceAt {
    let mut last = None;
    let mut j = k - 1.0;
    while j >= 0.0 {
        if death_counted(res, j, turns) {
            last = Some(j);
            break;
        }
        j -= 1.0;
    }
    if let Some(l) = last {
        if k - l <= VACANT_CYCLES {
            return PlaceAt { vacant: true, holder: None, dies: false, diced: false, since: last, hand: None };
        }
    }
    let quiet = quiet_before(res, k, turns);
    let fallen = turns.is_some_and(|t| t.fallen.contains(&turn_key(res.id, k)));
    let dies = road_hits(res, k, turns) && (fallen || quiet);
    let diced = dice(res, k) && quiet;
    PlaceAt { vacant: false, holder: last, dies, diced, since: last, hand: hand_death(res, k, turns) }
}
