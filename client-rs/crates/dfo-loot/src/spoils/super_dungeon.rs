//! The Super Dungeon's spoils (`src/systems/superDungeon/sdSpoils.js`): the Brass Remnant's hoard for one fighter.
//! The gold, keys and words are `dfo_events::super_dungeon::spoils`.

use dfo_items::Item;

use super::gate::spoils_base;
use super::kit::{boss_card_roll, boss_gems, roll_hourlock, roll_numidium_piece};
use super::{gold_of, level_of, over_items, seeded_rng, Entry, Flats, Mint, Piece};
use crate::rarity::{rarity_chances, Source};
use crate::shared::js;

/// Gold a level, before the seed's variation.
pub const SD_SPOILS_GOLD_PER_LEVEL: f64 = 400.0;
/// The first piece is Legendary this share of the time.
pub const SD_SPOILS_LEGENDARY: f64 = 0.25;
/// The luck the Remnant's source is read at.
pub const SD_SPOILS_LUCK: f64 = 70.0;

/// The Remnant's source: a boss past the ladder's top tier.
pub fn sd_spoils_source() -> Source {
    Source { boss: true, tier: 24.0, ..Source::default() }
}

/// `rareOrBetter(rolls, source)`: Rare or Legendary by the source's own Legendary share of its Rare.
pub fn rare_or_better(source: &Source, luck: f64, rolls: &mut dyn FnMut() -> f64) -> &'static str {
    let c = rarity_chances(source, luck, 1.0, source.roller_level);
    if rolls() * c.rare < c.legendary {
        "legendary"
    } else {
        "rare"
    }
}

/// `rollSdSpoils(seed, level)`'s answer.
#[derive(Clone, Debug, PartialEq)]
pub struct SdSpoils {
    pub gold: f64,
    pub pieces: Vec<Piece>,
    pub card: Option<Item>,
    pub gems: Vec<Item>,
}

/// `rollSdSpoils(seed, level)`: one fighter's share - gold, three Rare-or-better pieces, the Brass, the Hourlock, the
/// card and the gems.
pub fn roll_sd_spoils(m: Mint, seed: f64, level: f64) -> SdSpoils {
    let mut dice = seeded_rng(seed);
    let r: &mut dyn FnMut() -> f64 = &mut dice;
    let lv = level_of(level);
    let gold = gold_of(SD_SPOILS_GOLD_PER_LEVEL, lv, r);
    let mut pieces = Vec::new();
    let base = spoils_base(m, lv, r);
    let first = if r() < SD_SPOILS_LEGENDARY { "legendary" } else { "rare" };
    pieces.push(m.graded(base, first, r));
    for _ in 0..2 {
        let base = spoils_base(m, lv, r);
        let tier = rare_or_better(&sd_spoils_source(), SD_SPOILS_LUCK, r);
        pieces.push(m.graded(base, tier, r));
    }
    over_items(&mut pieces, |items| m.last_pass(items, r));
    if let Some(b) = roll_numidium_piece(m, r) {
        pieces.push(Piece::own(b));
    }
    if let Some(h) = roll_hourlock(m, r) {
        pieces.push(Piece::own(h));
    }
    let card = boss_card_roll(m, "abyss", r);
    over_items(&mut pieces, |items| m.sockets(items, r));
    let gems = boss_gems(m, "abyss", r);
    over_items(&mut pieces, |items| m.ladder.technique_pass(items, r));
    SdSpoils { gold, pieces, card, gems }
}

/// `sdSpoilsList(seed, level)`: the pieces, the card, the gems, then the gold, each in its flat.
pub fn sd_spoils_list(m: Mint, seed: f64, level: f64) -> Vec<Entry> {
    let mut look = Flats::new(js::to_uint32(seed) ^ 0x5eed);
    let s = roll_sd_spoils(m, seed, level);
    let mut out: Vec<Entry> = s.pieces.into_iter().map(|p| Entry::item(p.item, &p.tier).at(look.flat())).collect();
    let gold = Entry::gold(s.gold).at(look.flat());
    out.extend(s.card.map(|c| Entry::item(c, "aetheric").at(look.flat())));
    for g in s.gems {
        out.push(Entry::item(g, "common").at(look.flat()));
    }
    out.push(gold);
    out
}
