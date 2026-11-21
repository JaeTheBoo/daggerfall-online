//! A dragon's spoils (`src/systems/dragon/dragonSpoils.js`). The gold, keys and words are
//! `dfo_events::dragon::spoils`.

use super::gate::{magic_or_better, spoils_base};
use super::serpent::{serpent_spoils_source, SERPENT_SPOILS_LUCK, STOOD_GOLD};
use super::{level_of, over_items, seeded_rng, Entry, Mint, Piece};
use crate::shared::round;

/// Gold a level, before the seed's variation.
pub const DRAGON_GOLD_PER_LEVEL: f64 = 180.0;
/// A dealer's first piece is Legendary this share of the time.
pub const DRAGON_SPOILS_LEGENDARY: f64 = 0.15;

/// `rollDragonSpoils(seed, level, earned)`'s answer.
#[derive(Clone, Debug, PartialEq)]
pub struct DragonSpoils {
    pub gold: f64,
    pub pieces: Vec<Piece>,
}

/// `rollDragonSpoils(seed, level, earned)`: a dealer's Rare-or-better piece and a Magic-or-better one; a stander's
/// share of the gold and the second piece alone.
pub fn roll_dragon_spoils(m: Mint, seed: f64, level: f64, stood: bool) -> DragonSpoils {
    let mut dice = seeded_rng(seed);
    let r: &mut dyn FnMut() -> f64 = &mut dice;
    let lv = level_of(level);
    let gold = round(DRAGON_GOLD_PER_LEVEL * lv * (0.8 + 0.4 * r()) * if stood { STOOD_GOLD } else { 1.0 });
    let mut pieces = Vec::new();
    if !stood {
        let base = spoils_base(m, lv, r);
        let tier = if r() < DRAGON_SPOILS_LEGENDARY { "legendary" } else { "rare" };
        pieces.push(m.graded(base, tier, r));
    }
    let base = spoils_base(m, lv, r);
    let tier = magic_or_better(&serpent_spoils_source(), SERPENT_SPOILS_LUCK, r);
    pieces.push(m.graded(base, tier, r));
    over_items(&mut pieces, |items| {
        m.last_pass(items, r);
        m.sockets(items, r);
        m.ladder.technique_pass(items, r);
    });
    DragonSpoils { gold, pieces }
}

/// `dragonSpoilsList(seed, level, earned)`: the pieces, then the gold.
pub fn dragon_spoils_list(m: Mint, seed: f64, level: f64, stood: bool) -> Vec<Entry> {
    let s = roll_dragon_spoils(m, seed, level, stood);
    let mut out: Vec<Entry> = s.pieces.into_iter().map(|p| Entry::item(p.item, &p.tier)).collect();
    out.push(Entry::gold(s.gold));
    out
}
