//! The Elite Gates' spoils (`src/systems/eliteGates/egSpoils.js`), the lords' named pieces (`src/systems/eliteGates/egLordArms.js`) and an
//! elite foe's drop (`src/systems/eliteFoes.js` eliteLoot, tieredGear, grantEliteLoot, eliteRareChance).
//!
//! The pay law (passes, seeds, the Panoply's odds, the Legendary share) and the gold, keys and words are
//! `dfo_events::elite::{pay, spire}`.

use dfo_events::elite::pay::{eg_legendary_share, eg_panoply_hit, eg_pass_seed, eg_spoils_passes, EG_LORD_ARM_IN};
use dfo_events::elite::spire::{
    eg_reliquary_panoply, eg_reliquary_seed, eg_spoils_gold, EG_EMBERS_MAX, EG_RELIQUARIES_MAX,
};
use dfo_items::Item;
use serde_json::Value;

use super::gate::{magic_or_better, sigil_stone, spoils_base, spoils_source, SIGIL_TIER, SPOILS_LUCK};
use super::kit::{boss_card_roll, boss_gems, mint_panoply_piece, SpoilsData};
use super::{item_of, level_of, n, over_items, seeded_rng, Entry, Flats, Mint, Piece};
use crate::level_gate::{legendary_gate, rare_gate};
use crate::rarity::{champion_source, corpse_source, rarity_chances};
use crate::shared::{js, round};

/// One pass of a Redoubt's spoils.
#[derive(Clone, Debug, PartialEq)]
pub struct EgPass {
    pub gold: f64,
    pub pieces: Vec<Piece>,
    pub card: Option<Item>,
    pub gems: Vec<Item>,
}

/// `egLordArm(lord, level, rolls)`: a lord's named Legendary - its base at the better of two materials, laddered
/// Legendary, named for it. None for a key with no piece.
pub fn eg_lord_arm(m: Mint, lord: &str, level: f64, rolls: &mut dyn FnMut() -> f64) -> Option<Item> {
    let arm = SpoilsData::get().lord_arms.get(lord)?;
    let lv = level_of(level);
    let a = m.gen.random_material(lv, rolls);
    let b = m.gen.random_material(lv, rolls);
    let w = m.gen.create_weapon(arm.template, js::max(a, b), rolls);
    let mut base = item_of(&[("group", "Weapons".into())]);
    for (k, v) in w.0 {
        base.set(&k, v);
    }
    let mut item = m.minted(&base);
    m.apply(&mut item, "legendary", rolls);
    item.set("isIdentified", Value::Bool(true));
    item.set("name", Value::String(arm.name.clone()));
    Some(item)
}

/// The pass's options: the lord (none for a Reliquary) and whether its Panoply piece comes.
fn roll_pass(m: Mint, seed: u32, lv: f64, w: f64, lord: &str, panoply: bool) -> EgPass {
    let mut dice = seeded_rng(f64::from(seed));
    let r: &mut dyn FnMut() -> f64 = &mut dice;
    let gold = round(eg_spoils_gold(lv, w) * (0.8 + 0.4 * r()));
    let mut pieces = Vec::new();
    let base = spoils_base(m, lv, r);
    let first = if r() < eg_legendary_share(w) { "legendary" } else { "rare" };
    pieces.push(m.graded(base, first, r));
    let more = 1 + js::min(2.0, (r() * 3.0).floor()) as usize;
    for _ in 0..more {
        let base = spoils_base(m, lv, r);
        let tier = magic_or_better(&spoils_source(), SPOILS_LUCK, r);
        pieces.push(m.graded(base, tier, r));
    }
    let which = r();
    if panoply {
        if let Some(p) = mint_panoply_piece(m, &mut || which) {
            pieces.push(Piece::own(p));
        }
    }
    let named = if r() * EG_LORD_ARM_IN < 1.0 && !lord.is_empty() { eg_lord_arm(m, lord, lv, r) } else { None };
    if let Some(a) = named {
        pieces.push(Piece::own(a));
    }
    over_items(&mut pieces, |items| m.last_pass(items, r));
    let card = if lord.is_empty() { None } else { boss_card_roll(m, lord, r) };
    over_items(&mut pieces, |items| m.sockets(items, r));
    let gems = boss_gems(m, "gate", r);
    over_items(&mut pieces, |items| m.ladder.technique_pass(items, r));
    EgPass { gold, pieces, card, gems }
}

/// `rollEgSpoils`'s options: the lord, the passes the service forced a Panoply piece on, and a Redoubt taken again
/// this week (its gold alone).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EgOpts {
    pub lord: String,
    pub pity: Vec<f64>,
    pub gold_only: bool,
    /// The Deadlands Embers the claim paid (`egSpoilsList` only).
    pub embers: Option<f64>,
}

/// `rollEgSpoils(seed, level, w, o)`: a Redoubt's spoils for one earner, each pass's in order.
pub fn roll_eg_spoils(m: Mint, seed: f64, level: f64, w: f64, o: &EgOpts) -> Vec<EgPass> {
    let lv = level_of(level);
    let passes = eg_spoils_passes(w) as usize;
    (0..passes)
        .map(|p| {
            let pf = p as f64;
            if o.gold_only {
                let mut r = seeded_rng(f64::from(eg_pass_seed(seed, pf)));
                let gold = round(eg_spoils_gold(lv, w) * (0.8 + 0.4 * r()));
                return EgPass { gold, pieces: Vec::new(), card: None, gems: Vec::new() };
            }
            let panoply = o.pity.contains(&pf) || eg_panoply_hit(f64::from(js::to_uint32(seed)), w, pf);
            roll_pass(m, eg_pass_seed(seed, pf), lv, w, &o.lord, panoply)
        })
        .collect()
}

/// `egEmberStack(n)`: the embers a claim paid, one stack (at most the most one Redoubt pays), or none.
pub fn eg_ember_stack(m: Mint, count: Option<f64>) -> Option<Item> {
    let c = count.filter(|c| c.fract() == 0.0 && c.abs() <= 9_007_199_254_740_991.0 && *c > 0.0)?;
    let mut it = sigil_stone(m);
    it.set("stackCount", n(js::min(c, EG_EMBERS_MAX)));
    Some(it)
}

/// `dressed(seed, passes, embers)`: each pass's pieces, its card, its gems, then its gold, each in a flat; the embers
/// last.
fn dressed(seed: u32, passes: Vec<EgPass>, embers: Option<Item>) -> Vec<Entry> {
    let mut look = Flats::new(seed ^ 0x5eed);
    let mut out = Vec::new();
    for s in passes {
        for p in s.pieces {
            out.push(Entry::item(p.item, &p.tier).at(look.flat()));
        }
        let gold = Entry::gold(s.gold).at(look.flat());
        if let Some(c) = s.card {
            out.push(Entry::item(c, "aetheric").at(look.flat()));
        }
        for g in s.gems {
            out.push(Entry::item(g, "common").at(look.flat()));
        }
        out.push(gold);
    }
    if let Some(e) = embers {
        out.push(Entry::item(e, SIGIL_TIER).at(look.flat()));
    }
    out
}

/// `egSpoilsList(seed, level, w, o)`: the spoils as the pool throws them.
pub fn eg_spoils_list(m: Mint, seed: f64, level: f64, w: f64, o: &EgOpts) -> Vec<Entry> {
    let passes = roll_eg_spoils(m, seed, level, w, o);
    let embers = if o.gold_only { None } else { eg_ember_stack(m, o.embers) };
    dressed(js::to_uint32(seed), passes, embers)
}

/// `egReliquaryList(seed, level, rl)`: each Reliquary of an end one pass at its Redoubt's depth, on its own seed.
pub fn eg_reliquary_list(m: Mint, seed: f64, level: f64, rl: &[f64]) -> Vec<Entry> {
    let lv = level_of(level);
    let ws: Vec<f64> = rl
        .iter()
        .copied()
        .filter(|w| w.fract() == 0.0 && w.abs() <= 9_007_199_254_740_991.0 && *w >= 1.0)
        .take(EG_RELIQUARIES_MAX)
        .collect();
    let passes = ws
        .iter()
        .enumerate()
        .map(|(i, &w)| {
            let i = i as f64;
            roll_pass(m, eg_reliquary_seed(seed, i), lv, w, "", eg_reliquary_panoply(seed, w, i))
        })
        .collect();
    dressed(eg_reliquary_seed(seed, 65535.0), passes, None)
}

/// The elite's extra drop: two Magic pieces and one plain, and the gold a level.
pub const ELITE_FOE_LOOT_MAGIC: usize = 2;
pub const ELITE_FOE_LOOT_COMMON: usize = 1;
pub const ELITE_FOE_LEGENDARY_CHANCE: f64 = 0.06;
pub const ELITE_FOE_GOLD_PER_LEVEL: [f64; 2] = [20.0, 60.0];
/// The elite's Rare: this share of the chance a champion's body carries a Magic or better, over this many pieces.
pub const ELITE_RARE_PIECES: i32 = 2;
pub const ELITE_RARE_SHARE: f64 = 0.5;

/// `eliteRareChance(level)`: the elite's extra Rare roll at a level.
pub fn elite_rare_chance(level: f64) -> f64 {
    let lv = f64::from(1.max(js::to_int32(level)));
    let src = champion_source(&corpse_source(Some(lv), None, lv, None), 1.0);
    let blue = rarity_chances(&src, 50.0, 1.0, None).magic / 1000.0;
    let miss = 1.0 - blue;
    // `miss ** 2`: fdlibm's pow answers x * x for an exponent of 2.
    ELITE_RARE_SHARE * (1.0 - miss * miss)
}

/// `gearPiece(level, rolls)`: a weapon or armour (never ammunition), up to six tries.
fn gear_piece(m: Mint, level: f64, rolls: &mut dyn FnMut() -> f64) -> Option<Item> {
    for _ in 0..6 {
        let raw = if rolls() < 0.5 {
            m.gen.create_random_weapon(level, rolls)
        } else {
            m.gen.create_random_armor(level, rolls)
        };
        if m.gen.rules.is_ammunition(&raw) {
            continue;
        }
        return Some(m.minted(&raw));
    }
    None
}

fn tiered(m: Mint, level: f64, tier: &str, rolls: &mut dyn FnMut() -> f64) -> Option<Item> {
    for _ in 0..6 {
        let Some(mut it) = gear_piece(m, level, rolls) else { continue };
        if tier == "common" {
            return Some(it);
        }
        if !m.ladder.rarity_eligible(&it) {
            continue;
        }
        m.apply(&mut it, tier, rolls);
        let got = it.str("rarity");
        if got == Some(tier) || (tier == "legendary" && js::truthy(it.get("rarity"))) {
            return Some(it);
        }
    }
    None
}

/// `tieredGear(level, tier, rolls)`: a gear piece at a tier, the elite's own minting (a revenant's too).
pub fn tiered_gear(m: Mint, level: f64, tier: &str, rolls: &mut dyn FnMut() -> f64) -> Option<Item> {
    tiered(m, f64::from(1.max(js::to_int32(level))), tier, rolls)
}

/// `eliteLoot(level, rolls)`: the elite's drop. The Rare and Legendary rolls are held by the level gate at the
/// ladder's roller level, else the drop's own.
pub fn elite_loot(m: Mint, level: f64, rolls: &mut dyn FnMut() -> f64) -> Vec<Item> {
    let lv = f64::from(1.max(js::to_int32(level)));
    let mut out = Vec::new();
    for _ in 0..ELITE_FOE_LOOT_MAGIC {
        out.extend(tiered(m, lv, "magic", rolls));
    }
    for _ in 0..ELITE_FOE_LOOT_COMMON {
        out.extend(tiered(m, lv, "common", rolls));
    }
    let at = m.ladder.roller_level.unwrap_or(lv);
    if rolls() < elite_rare_chance(lv) * rare_gate(at) {
        out.extend(tiered(m, lv, "rare", rolls));
    }
    if rolls() < ELITE_FOE_LEGENDARY_CHANCE * legendary_gate(at) {
        out.extend(tiered(m, lv, "legendary", rolls));
    }
    let [lo, hi] = ELITE_FOE_GOLD_PER_LEVEL;
    out.push(m.gen.gold_stack(round(lv * (lo + rolls() * (hi - lo)))));
    out
}

/// `grantEliteLoot(entity, level, rolls)`: an elite's drop, once - none for a foe that is no elite or already has its
/// drop. Answers the pieces laid (the caller appends them to the body and keeps them to withdraw).
pub fn grant_elite_loot(
    m: Mint,
    elite: bool,
    granted: &mut bool,
    level: f64,
    rolls: &mut dyn FnMut() -> f64,
) -> Vec<Item> {
    if !elite || *granted {
        return Vec::new();
    }
    *granted = true;
    elite_loot(m, level, rolls)
}
