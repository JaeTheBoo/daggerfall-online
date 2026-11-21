//! A staff event's spoils (`src/systems/staffEventSpoils.js` rollStaffSpoils, staffSpoilsList). The gold, the claims
//! test and the words are `dfo_events::staff::spoils`; `grantStaffSpoils` is the pool's (the caller's) grant around
//! `staff_spoils_list`.

use super::gate::{magic_or_better, spoils_base};
use super::{gold_of, level_of, over_items, seeded_rng, Entry, Mint, Piece};
use crate::rarity::Source;

/// Gold a level, before the seed's variation.
pub const STAFF_GOLD_PER_LEVEL: f64 = 100.0;
/// The tiers at least: every fighter's, the top fighters' more, and the first's.
pub const STAFF_EVERYONE: [&str; 1] = ["magic"];
pub const STAFF_TOP: [&str; 1] = ["rare"];
pub const STAFF_FIRST_LEGENDARY: f64 = 0.1;
pub const STAFF_FIRST_LEAST: &str = "rare";
/// The luck the event's source is read at.
pub const STAFF_LUCK: f64 = 50.0;

/// The event's source.
pub fn staff_source() -> Source {
    Source { kind: "pile".into(), tier: 16.0, ..Source::default() }
}

const ORDER: [&str; 3] = ["magic", "rare", "legendary"];

fn rank_of(t: &str) -> i32 {
    ORDER.iter().position(|o| *o == t).map_or(-1, |i| i as i32)
}

fn at_least(least: &'static str, r: &mut dyn FnMut() -> f64) -> &'static str {
    let got = magic_or_better(&staff_source(), STAFF_LUCK, r);
    if rank_of(got) >= rank_of(least) {
        got
    } else {
        least
    }
}

fn piece(m: Mint, lv: f64, tier: &str, r: &mut dyn FnMut() -> f64) -> Piece {
    let base = spoils_base(m, lv, r);
    m.graded(base, tier, r)
}

/// `rollStaffSpoils(seed, level, rank)`'s answer.
#[derive(Clone, Debug, PartialEq)]
pub struct StaffSpoils {
    pub gold: f64,
    pub pieces: Vec<Piece>,
}

/// `rollStaffSpoils(seed, level, rank)`: every fighter's piece, a top fighter's (`rank >= 1`) more, and the first's
/// (`rank === 1`) chance at a Legendary. Each piece's tier is drawn before its base.
pub fn roll_staff_spoils(m: Mint, seed: f64, level: f64, rank: f64) -> StaffSpoils {
    let mut dice = seeded_rng(seed);
    let r: &mut dyn FnMut() -> f64 = &mut dice;
    let lv = level_of(level);
    let gold = gold_of(STAFF_GOLD_PER_LEVEL, lv, r);
    let mut pieces = Vec::new();
    for least in STAFF_EVERYONE {
        let t = at_least(least, r);
        pieces.push(piece(m, lv, t, r));
    }
    if rank >= 1.0 {
        for least in STAFF_TOP {
            let t = at_least(least, r);
            pieces.push(piece(m, lv, t, r));
        }
    }
    if rank == 1.0 {
        let t = if r() < STAFF_FIRST_LEGENDARY { "legendary" } else { at_least(STAFF_FIRST_LEAST, r) };
        pieces.push(piece(m, lv, t, r));
    }
    over_items(&mut pieces, |items| {
        m.last_pass(items, r);
        m.ladder.technique_pass(items, r);
    });
    StaffSpoils { gold, pieces }
}

/// `staffSpoilsList(seed, level, rank)`: the pieces, then the gold.
pub fn staff_spoils_list(m: Mint, seed: f64, level: f64, rank: f64) -> Vec<Entry> {
    let s = roll_staff_spoils(m, seed, level, rank);
    let mut out: Vec<Entry> = s.pieces.into_iter().map(|p| Entry::item(p.item, &p.tier)).collect();
    out.push(Entry::gold(s.gold));
    out
}
