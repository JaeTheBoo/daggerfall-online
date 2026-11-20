//! The ketch's spoils (`src/systems/ketch/ketchSpoils.js` rollKetchSpoils, ketchSpoilsList): the Ketchmaster's hold
//! for one fighter. The gold, keys, words and the constructs' pellets are `dfo_events::ketch::spoils`.

use dfo_items::Item;

use super::gate::spoils_base;
use super::kit::{create_pellets, create_pistolet, create_thunderlock, roll_ketch_gilded};
use super::super_dungeon::rare_or_better;
use super::{gold_of, level_of, over_items, seeded_rng, Entry, Flats, Mint, Piece};
use crate::rarity::Source;
use crate::shared::js;

/// Gold a level, before the seed's variation.
pub const KT_SPOILS_GOLD_PER_LEVEL: f64 = 450.0;
/// The first piece is Legendary this share of the time.
pub const KT_SPOILS_LEGENDARY: f64 = 0.25;
/// The luck the Warden's source is read at.
pub const KT_SPOILS_LUCK: f64 = 65.0;
/// The hold's pellets, least and most.
pub const KT_SPOILS_PELLETS: (f64, f64) = (20.0, 40.0);
pub const KT_THUNDERLOCK_CHANCE: f64 = 1.0 / 10.0;
pub const KT_PISTOLET_CHANCE: f64 = 1.0 / 8.0;

/// The Tonal Warden's source: a boss near the ladder's top.
pub fn kt_spoils_source() -> Source {
    Source { boss: true, tier: 22.0, ..Source::default() }
}

/// `rollKetchSpoils(seed, level)`'s answer.
#[derive(Clone, Debug, PartialEq)]
pub struct KetchSpoils {
    pub gold: f64,
    pub pieces: Vec<Piece>,
    pub pellets: f64,
    pub guns: Vec<Item>,
    pub gilded: Vec<Item>,
}

/// `rollKetchSpoils(seed, level)`: gold, two Rare-or-better pieces, the pellets, the guns, and the two Gilded guns'
/// chances last.
pub fn roll_ketch_spoils(m: Mint, seed: f64, level: f64) -> KetchSpoils {
    let mut dice = seeded_rng(seed);
    let r: &mut dyn FnMut() -> f64 = &mut dice;
    let lv = level_of(level);
    let gold = gold_of(KT_SPOILS_GOLD_PER_LEVEL, lv, r);
    let mut pieces = Vec::new();
    let base = spoils_base(m, lv, r);
    let first = if r() < KT_SPOILS_LEGENDARY { "legendary" } else { "rare" };
    pieces.push(m.graded(base, first, r));
    let base = spoils_base(m, lv, r);
    let tier = rare_or_better(&kt_spoils_source(), KT_SPOILS_LUCK, r);
    pieces.push(m.graded(base, tier, r));
    over_items(&mut pieces, |items| m.last_pass(items, r));
    let (lo, hi) = KT_SPOILS_PELLETS;
    let pellets = lo + js::min(hi - lo, (r() * (hi - lo + 1.0)).floor());
    let mut guns = Vec::new();
    if r() < KT_THUNDERLOCK_CHANCE {
        guns.push(create_thunderlock(m, 4.0, None));
    }
    if r() < KT_PISTOLET_CHANCE {
        guns.push(create_pistolet(m, 4.0, None));
    }
    over_items(&mut pieces, |items| {
        m.sockets(items, r);
        m.ladder.technique_pass(items, r);
    });
    let gilded = roll_ketch_gilded(m, r);
    KetchSpoils { gold, pieces, pellets, guns, gilded }
}

/// `ketchSpoilsList(seed, level)`: the pieces, the guns, the Gilded guns, the pellets, then the gold, each in a flat.
pub fn ketch_spoils_list(m: Mint, seed: f64, level: f64) -> Vec<Entry> {
    let mut look = Flats::new(js::to_uint32(seed) ^ 0x6b74);
    let s = roll_ketch_spoils(m, seed, level);
    let mut out: Vec<Entry> = s.pieces.into_iter().map(|p| Entry::item(p.item, &p.tier).at(look.flat())).collect();
    for g in s.guns {
        out.push(Entry::item(g, "common").at(look.flat()));
    }
    for g in s.gilded {
        let tier = g.str("rarity").unwrap_or("gilded").to_string();
        out.push(Entry::item(g, &tier).at(look.flat()));
    }
    out.push(Entry::item(create_pellets(m.gen, s.pellets), "common").at(look.flat()));
    out.push(Entry::gold(s.gold).at(look.flat()));
    out
}
