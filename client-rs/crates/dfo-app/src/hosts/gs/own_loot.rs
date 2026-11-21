//! An own foe's loot as its body falls (src/systems/enemyLoot.js spawnEnemyLoot through dfo-rulesy `spawn_enemy_loot`:
//! the table, the kit, the extras, the condition roll, the cap and the ladder), laid as the body's pieces for
//! bodyLootHost.js `ownState`: each one's whole stack and its shareable record.
//!
//! Departures, named: the chain runs when the body falls, not when the foe stands, so the kit is not drawn on the
//! living foe; the ENEMY_BASICS row is not in the client, so the table is the kind's default with no map or extras;
//! no finder, renown or elite terms are registered (find None, quarters 0, multipliers 1).

use dfo_items::law::NoArena;
use dfo_items::Item;
use dfo_loot::body_loot::{shareable_record, PeerRules};
use dfo_loot::generate::Gen;
use dfo_loot::rarity::Ladder;
use dfo_rulesy::foe_loot::{spawn_enemy_loot, LootWorld, SpawnTerms};
use dfo_sysa::foe_loot_cap::CapRules;
use serde_json::{json, Value};

/// The terms of the player who stood the foe.
#[derive(Clone, Copy, Debug)]
pub struct Roller {
    pub level: f64,
    pub female: bool,
    pub luck: f64,
}

/// The rolled items of a foe of kind `mobile_type`.
pub fn roll(mobile_type: i64, who: Roller, rolls: &mut dyn FnMut() -> f64) -> Vec<Item> {
    let gen = Gen::new(crate::itemart::rules().clone());
    let ladder = Ladder::new(&gen.rules);
    let cap = CapRules { rarity_on: true, supplies: &[] };
    let w = LootWorld { gen: &gen, ladder: &ladder, cap: &cap, wide: 1.0, bow_left_hand: false };
    let terms = SpawnTerms {
        level: who.level.max(1.0),
        female: who.female,
        gate_level: who.level.max(1.0),
        quarters: 0.0,
        luck: who.luck,
        find: None,
        drop_mult: 1.0,
        quality_mult: 1.0,
    };
    let mut entity = json!({ "mobileType": mobile_type, "items": [] });
    spawn_enemy_loot(&w, &mut entity, mobile_type, None, &terms, rolls, &mut [], None, None).items
}

/// `ownState`'s pieces: each item's whole stack (`stackCount` where an integer) and its shareable record.
pub fn pieces(items: &[Item]) -> Vec<(Option<f64>, Option<Value>)> {
    let unlocked = |_: &Item| false;
    let peer = PeerRules { rules: crate::itemart::rules(), realm_locked: &unlocked };
    items
        .iter()
        .map(|it| {
            let full = it.get("stackCount").and_then(Value::as_f64).filter(|n| n.fract() == 0.0);
            (full, shareable_record(it, &peer, &NoArena).map(|r| r.to_value()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fallen_rat_and_a_fallen_knight_lay_their_pieces() {
        let mut seed = 7u32;
        let mut rolls = || {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
            f64::from(seed >> 8) / f64::from(1u32 << 24)
        };
        let who = Roller { level: 8.0, female: false, luck: 50.0 };
        for kind in [0, 135] {
            let items = roll(kind, who, &mut rolls);
            let p = pieces(&items);
            assert_eq!(p.len(), items.len());
        }
    }
}
