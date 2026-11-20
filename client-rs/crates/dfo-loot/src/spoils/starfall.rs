//! A fallen star's spoils (`src/systems/starfall/starSpoils.js`). The gold and glass counts, keys and words are
//! `dfo_events::starfall::spoils`; the Heart-Star test is `dfo_events::starfall::night::heart_star`.

use dfo_events::starfall::night::heart_star;
use dfo_items::Item;

use super::gate::{magic_or_better, spoils_base};
use super::kit::{roll_starspun_piece, starglass};
use super::raid::{raid_spoils_source, RAID_SPOILS_LUCK};
use super::{gold_of, level_of, seeded_rng, Entry, Mint, Piece};
use crate::shared::js;

/// Gold a level, before the seed's variation.
pub const STAR_SPOILS_GOLD_PER_LEVEL: f64 = 60.0;
/// The most Starfall Glass a star pays (twice that for the Heart-Star).
pub const STARGLASS_MAX: f64 = 3.0;

/// `rollStarSpoils(seed, level, n, k)`'s answer.
#[derive(Clone, Debug, PartialEq)]
pub struct StarSpoils {
    pub gold: f64,
    pub starglass: Item,
    pub pieces: Vec<Piece>,
}

/// `rollStarSpoils(seed, level, n, k)`: gold, Starfall Glass and one Magic-or-better piece; the Heart-Star (night `n`,
/// star `k`) pays twice and always carries a Starspun piece.
pub fn roll_star_spoils(m: Mint, seed: f64, level: f64, n: f64, k: f64) -> StarSpoils {
    let mut dice = seeded_rng(seed);
    let r: &mut dyn FnMut() -> f64 = &mut dice;
    let lv = level_of(level);
    let twice = if heart_star(n, k) { 2.0 } else { 1.0 };
    let gold = gold_of(STAR_SPOILS_GOLD_PER_LEVEL, lv, r) * twice;
    let glass = starglass(m, (1.0 + js::min(STARGLASS_MAX - 1.0, (r() * STARGLASS_MAX).floor())) * twice);
    let mut item = spoils_base(m, lv, r);
    let tier = magic_or_better(&raid_spoils_source(), RAID_SPOILS_LUCK, r);
    m.apply(&mut item, tier, r);
    item.set("isIdentified", serde_json::Value::Bool(true));
    let tier = item.str("rarity").unwrap_or(tier).to_string();
    let set = roll_starspun_piece(m, twice == 2.0, r);
    m.last_pass(std::slice::from_mut(&mut item), r);
    m.ladder.technique_pass(std::slice::from_mut(&mut item), r);
    let mut pieces = vec![Piece { item, tier }];
    pieces.extend(set.map(Piece::own));
    StarSpoils { gold, starglass: glass, pieces }
}

/// `starSpoilsList(seed, level, n, k)`: the pieces, the glass, then the gold.
pub fn star_spoils_list(m: Mint, seed: f64, level: f64, n: f64, k: f64) -> Vec<Entry> {
    let s = roll_star_spoils(m, seed, level, n, k);
    let mut out: Vec<Entry> = s.pieces.into_iter().map(|p| Entry::item(p.item, &p.tier)).collect();
    out.push(Entry::item(s.starglass, "common"));
    out.push(Entry::gold(s.gold));
    out
}
