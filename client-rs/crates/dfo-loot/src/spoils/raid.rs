//! A town's thanks after a raid (`src/systems/raidSpoils.js`). The gold, keys and words are
//! `dfo_events::raid::spoils`.

use super::gate::{magic_or_better, spoils_base};
use super::kit::roll_raid_set_piece;
use super::{level_of, seeded_rng, Entry, Mint, Piece};
use crate::rarity::Source;
use crate::shared::round;

/// Gold a level, before the seed's variation.
pub const RAID_SPOILS_GOLD_PER_LEVEL: f64 = 80.0;
/// A held town's thanks pay this much more gold.
pub const RAID_HELD_GOLD_X: f64 = 1.5;
/// The luck the thanks' source is read at.
pub const RAID_SPOILS_LUCK: f64 = 50.0;

/// The thanks' source: a pile at a middling tier.
pub fn raid_spoils_source() -> Source {
    Source { kind: "pile".into(), tier: 12.0, ..Source::default() }
}

/// `rollRaidSpoils(seed, level, party, held)`'s answer.
#[derive(Clone, Debug, PartialEq)]
pub struct RaidSpoils {
    pub gold: f64,
    pub pieces: Vec<Piece>,
}

fn thanks_piece(m: Mint, lv: f64, r: &mut dyn FnMut() -> f64) -> Piece {
    let mut item = spoils_base(m, lv, r);
    let tier = magic_or_better(&raid_spoils_source(), RAID_SPOILS_LUCK, r);
    m.apply(&mut item, tier, r);
    item.set("isIdentified", serde_json::Value::Bool(true));
    let tier = item.str("rarity").unwrap_or(tier).to_string();
    Piece { item, tier }
}

/// `rollRaidSpoils(seed, level, party, held)`: gold and one Magic-or-better piece, the party's set piece now and then,
/// and one piece more for a town held.
pub fn roll_raid_spoils(m: Mint, seed: f64, level: f64, party: Option<f64>, held: bool) -> RaidSpoils {
    let mut dice = seeded_rng(seed);
    let r: &mut dyn FnMut() -> f64 = &mut dice;
    let lv = level_of(level);
    let gold = round(RAID_SPOILS_GOLD_PER_LEVEL * lv * (0.8 + 0.4 * r()) * if held { RAID_HELD_GOLD_X } else { 1.0 });
    let mut first = thanks_piece(m, lv, r);
    let set = roll_raid_set_piece(m, party, r);
    m.last_pass(std::slice::from_mut(&mut first.item), r);
    m.ladder.technique_pass(std::slice::from_mut(&mut first.item), r);
    let mut pieces = vec![first];
    pieces.extend(set.map(Piece::own));
    if held {
        let mut more = thanks_piece(m, lv, r);
        m.last_pass(std::slice::from_mut(&mut more.item), r);
        m.ladder.technique_pass(std::slice::from_mut(&mut more.item), r);
        pieces.push(more);
    }
    RaidSpoils { gold, pieces }
}

/// `raidSpoilsList(seed, level, party, held)`: the pieces, then the gold.
pub fn raid_spoils_list(m: Mint, seed: f64, level: f64, party: Option<f64>, held: bool) -> Vec<Entry> {
    let s = roll_raid_spoils(m, seed, level, party, held);
    let mut out: Vec<Entry> = s.pieces.into_iter().map(|p| Entry::item(p.item, &p.tier)).collect();
    out.push(Entry::gold(s.gold));
    out
}
