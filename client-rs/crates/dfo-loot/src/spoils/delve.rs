//! A delve's vault (`src/systems/delve/delveVault.js`): its own piece, the pile it opens on and its gold. The JS
//! rolls on `Math.random`; here the dice are the caller's.

use dfo_items::Item;
use serde_json::Value;

use super::gate::{magic_or_better, spoils_base};
use super::Mint;
use crate::rarity::affix::RollOpts;
use crate::rarity::{dungeon_family, dungeon_rarity_tier, pile_source, Source};
use crate::shared::{js, round};

/// Gold a level, before the dice's variation.
pub const DELVE_VAULT_GOLD_PER_LEVEL: f64 = 40.0;
/// An elite dungeon's loot quality (`src/world/spawnedDungeons.js ELITE_LOOT_QUALITY_MULT`).
pub const ELITE_LOOT_QUALITY_MULT: f64 = 1.2;
/// The luck a vault's source is read at.
pub const VAULT_LUCK: f64 = 50.0;

/// `levelOf(level)`: a finite level floored, at least 1.
pub fn vault_level(level: f64) -> f64 {
    js::max(1.0, (if level.is_finite() { level } else { 1.0 }).floor())
}

/// `vaultSource(dungeonType, elite, level)`: the dungeon's pile at its tier and family, an elite one's quality, held
/// by the level gate at the delver's level. `NaN` is no dungeon type.
pub fn vault_source(dungeon_type: f64, elite: bool, level: f64) -> Source {
    Source {
        quality_mult: if elite { ELITE_LOOT_QUALITY_MULT } else { 1.0 },
        family: dungeon_family(dungeon_type).map(String::from),
        roller_level: Some(vault_level(level)),
        ..pile_source(dungeon_rarity_tier(dungeon_type), false)
    }
}

/// `vaultPiece(level, source, rolls)`: a base piece; with the ladder on, graded Magic or better at the source (its
/// family weighing the Legendary), through the last and technique passes, untaken, and stamped as a weapon won.
pub fn vault_piece(m: Mint, level: f64, source: &Source, rolls: &mut dyn FnMut() -> f64) -> Item {
    let mut piece = spoils_base(m, vault_level(level), rolls);
    if m.ladder.on {
        let tier = magic_or_better(source, VAULT_LUCK, rolls);
        m.ladder.apply_rarity(&mut piece, tier, rolls, None, source.family.as_deref(), None, RollOpts::default());
        m.last_pass(std::slice::from_mut(&mut piece), rolls);
        m.ladder.technique_pass(std::slice::from_mut(&mut piece), rolls);
        piece.set("untaken", Value::Bool(true));
        m.ladder.stamp_won_weapons(std::slice::from_mut(&mut piece), 1.0, rolls);
    }
    piece.set("isIdentified", Value::Bool(true));
    piece
}

/// `rollVault(roll, level, source, rolls)`: the vault's piece, the pile `roll` opens (called first), then the gold.
pub fn roll_vault(
    m: Mint,
    roll: impl FnOnce() -> Vec<Item>,
    level: f64,
    source: &Source,
    rolls: &mut dyn FnMut() -> f64,
) -> Vec<Item> {
    let lv = vault_level(level);
    let pile = roll();
    let piece = vault_piece(m, lv, source, rolls);
    let gold = m.gen.gold_stack(round(DELVE_VAULT_GOLD_PER_LEVEL * lv * (0.8 + 0.4 * rolls())));
    let mut out = vec![piece];
    out.extend(pile);
    out.push(gold);
    out
}
