//! A sea serpent's hoard (`src/systems/serpent/serpentSpoils.js`). The gold, keys and words are
//! `dfo_events::serpent::spoils`; the embers a hoard pays are `dfo_events::serpent::law::SERPENT_EMBERS`.

use dfo_events::serpent::law::SERPENT_EMBERS;
use dfo_items::Item;

use super::gate::{magic_or_better, sigil_stone, spoils_base};
use super::kit::{boss_card_roll, boss_gems, roll_serpent_set_piece, roll_sunken_sovereign};
use super::{level_of, n, over_items, seeded_rng, Entry, Mint, Piece};
use crate::rarity::Source;
use crate::shared::round;

/// Gold a level, before the seed's variation.
pub const SERPENT_SPOILS_GOLD_PER_LEVEL: f64 = 160.0;
/// A stander's share of the gold.
pub const STOOD_GOLD: f64 = 0.6;
/// A dealer's first piece is Legendary this share of the time.
pub const SERPENT_SPOILS_LEGENDARY: f64 = 0.15;
/// The luck the serpent's source is read at.
pub const SERPENT_SPOILS_LUCK: f64 = 50.0;

/// The serpent's source: a boss (the dragon's too).
pub fn serpent_spoils_source() -> Source {
    Source { boss: true, tier: 18.0, ..Source::default() }
}

/// `serpentEmbers()`: the hoard's Deadlands Embers, one stack, or none.
pub fn serpent_embers(m: Mint) -> Option<Item> {
    (SERPENT_EMBERS > 0.0).then(|| {
        let mut it = sigil_stone(m);
        it.set("stackCount", n(SERPENT_EMBERS));
        it
    })
}

/// `rollSerpentSpoils(seed, level, earned)`'s answer.
#[derive(Clone, Debug, PartialEq)]
pub struct SerpentSpoils {
    pub gold: f64,
    pub pieces: Vec<Piece>,
    pub embers: Option<Item>,
    pub card: Option<Item>,
    pub gems: Vec<Item>,
}

/// `rollSerpentSpoils(seed, level, earned)`: a dealer's hoard (its Rare-or-better piece, the Coilscale, the card, the
/// gem and the Sovereign) or a stander's share.
pub fn roll_serpent_spoils(m: Mint, seed: f64, level: f64, stood: bool) -> SerpentSpoils {
    let mut dice = seeded_rng(seed);
    let r: &mut dyn FnMut() -> f64 = &mut dice;
    let lv = level_of(level);
    let dealt = !stood;
    let gold = round(SERPENT_SPOILS_GOLD_PER_LEVEL * lv * (0.8 + 0.4 * r()) * if dealt { 1.0 } else { STOOD_GOLD });
    let mut pieces = Vec::new();
    if dealt {
        let base = spoils_base(m, lv, r);
        let tier = if r() < SERPENT_SPOILS_LEGENDARY { "legendary" } else { "rare" };
        pieces.push(m.graded(base, tier, r));
    }
    let base = spoils_base(m, lv, r);
    let tier = magic_or_better(&serpent_spoils_source(), SERPENT_SPOILS_LUCK, r);
    pieces.push(m.graded(base, tier, r));
    over_items(&mut pieces, |items| m.last_pass(items, r));
    if dealt {
        if let Some(c) = roll_serpent_set_piece(m, r) {
            pieces.push(Piece::own(c));
        }
    }
    let card = if dealt { boss_card_roll(m, "serpent", r) } else { None };
    over_items(&mut pieces, |items| m.sockets(items, r));
    let gems = if dealt { boss_gems(m, "serpent", r) } else { Vec::new() };
    over_items(&mut pieces, |items| m.ladder.technique_pass(items, r));
    if dealt {
        if let Some(s) = roll_sunken_sovereign(m, r) {
            pieces.push(Piece::own(s));
        }
    }
    SerpentSpoils { gold, pieces, embers: serpent_embers(m), card, gems }
}

/// `serpentSpoilsList(seed, level, earned)`: the pieces, the card, the gems, the embers, then the gold.
pub fn serpent_spoils_list(m: Mint, seed: f64, level: f64, stood: bool) -> Vec<Entry> {
    let s = roll_serpent_spoils(m, seed, level, stood);
    let mut out: Vec<Entry> = s.pieces.into_iter().map(|p| Entry::item(p.item, &p.tier)).collect();
    out.extend(s.card.map(|c| Entry::item(c, "aetheric")));
    out.extend(s.gems.into_iter().map(|g| Entry::item(g, "common")));
    out.extend(s.embers.map(|e| Entry::item(e, "artifact")));
    out.push(Entry::gold(s.gold));
    out
}
