//! Warm Ashes' raiders stood as ships of the sea (src/systems/naval/navalRaiders.js): a raider's class off its seed,
//! and which raiders a refresh stands and which of mine go.

use std::collections::{HashMap, HashSet};

use dfo_motor::jsmath::hypot2;

use crate::js::{mulberry32, to_int32, to_uint32};

pub const RAIDER_STAND_M: f64 = 1200.0;
pub const RAIDER_DROP_M: f64 = 1700.0;
pub const RAIDER_LEAD_S: f64 = 45.0;
pub const RAIDER_SHIPS_MAX: usize = 1;
const CLASS_SALT: u32 = 0x5ea1_c1a5;

/// The pirate classes in SHIP_CLASSES' order, not flagships (src/systems/naval/navalShips.js): id, `minLevel`, `weight`. The legends'
/// level (999) is past any captain's.
pub const PIRATE_RAIDERS: [(&str, f64, f64); 9] = [
    ("pirateSloop", 1.0, 5.0),
    ("pirateBrig", 4.0, 4.0),
    ("pirateGalley", 7.0, 2.0),
    ("legendWake", 999.0, 0.0),
    ("legendQueen", 999.0, 0.0),
    ("legendHunger", 999.0, 0.0),
    ("legendLantern", 999.0, 0.0),
    ("legendRegent", 999.0, 0.0),
    ("legendStarless", 999.0, 0.0),
];

/// A raider's class id (`raiderClassOf`): a pirate the player's level has met, drawn by weight off its seed - never
/// the flagship.
pub fn raider_class_of(seed: f64, level: f64) -> &'static str {
    let lv = f64::from(to_int32(level)).max(1.0);
    let pool: Vec<_> = PIRATE_RAIDERS.iter().filter(|c| c.1 <= lv).collect();
    let list = if pool.is_empty() { vec![&PIRATE_RAIDERS[0]] } else { pool };
    let total: f64 = list.iter().map(|c| c.2).sum();
    let mut x = mulberry32(to_uint32(seed) ^ CLASS_SALT)() * total;
    for c in &list {
        x -= c.2;
        if x < 0.0 {
            return c.0;
        }
    }
    list[list.len() - 1].0
}

/// A raider about the player, where it sails now.
#[derive(Debug, Clone, PartialEq)]
pub struct Raider {
    pub id: String,
    pub seed: f64,
    pub pos: [f64; 3],
}

/// One raider I stand: where she is, whether she fights, whether I fight on her deck.
#[derive(Debug, Clone, PartialEq)]
pub struct Stood {
    pub pos: [f64; 3],
    pub engaged: bool,
    pub boarding: bool,
}

/// `chaseYields(mine, theirs)` (src/systems/travel/travelBands.js): a chase two players share is kept by the lower id, as strings.
pub fn chase_yields(mine: &str, theirs: &str) -> bool {
    crate::js::units(theirs) < crate::js::units(mine)
}

fn flat(a: &[f64; 3], b: &[f64; 3]) -> f64 {
    hypot2(a[0] - b[0], a[2] - b[2])
}

/// THE PLAN of one refresh (`raiderPlan`): the raider ids to stand and the ids of mine to drop. `stood` is in the
/// JS Map's order; `peers` holds the seeds a peer's copy stands (SameValueZero); `held` a peer's id by raider id.
pub fn raider_plan(
    raiders: &[Raider],
    me: [f64; 3],
    my_id: &str,
    stood: &[(String, Stood)],
    peers: &[f64],
    spent: &HashSet<String>,
    held: &HashMap<String, String>,
) -> (Vec<String>, Vec<String>) {
    let mut drop = Vec::new();
    for (id, s) in stood {
        if let Some(owner) = held.get(id) {
            if !s.boarding && chase_yields(my_id, owner) {
                drop.push(id.clone());
                continue;
            }
        }
        if !s.engaged && flat(&s.pos, &me) > RAIDER_DROP_M {
            drop.push(id.clone());
        }
    }
    let keep = stood.iter().filter(|(id, _)| !drop.contains(id)).count();
    let mut cands: Vec<&Raider> = raiders
        .iter()
        .filter(|r| {
            !stood.iter().any(|(id, _)| *id == r.id)
                && !spent.contains(&r.id)
                && !held.contains_key(&r.id)
                && !peers.iter().any(|p| *p == r.seed || (p.is_nan() && r.seed.is_nan()))
                && flat(&r.pos, &me) <= RAIDER_STAND_M
        })
        .collect();
    dfo_js::sort_by(&mut cands, |a, b| flat(&a.pos, &me) - flat(&b.pos, &me));
    let stand = cands.iter().take(RAIDER_SHIPS_MAX.saturating_sub(keep)).map(|r| r.id.clone()).collect();
    (stand, drop)
}
