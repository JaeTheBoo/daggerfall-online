//! Pile rolls (src/systems/loot/pileRolls.js): a town's treasure pile and a camp's, each laddered at its door and its
//! won weapons stamped.

use dfo_items::Item;

use crate::generate::{tables, LootHandler, LootOpts, Who};
use crate::rarity::{dungeon_rarity_tier, pile_source, INTERIOR_RARITY_TIER};
use crate::shared::js;
use crate::spoils::Mint;

/// The tavern's building type (`BUILDING_TYPES.Tavern`).
pub const TAVERN_BUILDING_TYPE: f64 = 15.0;
/// The Thieves Guild's and the Dark Brotherhood's faction ids.
pub const THIEVES_GUILD_FACTION_ID: f64 = 42.0;
pub const DARK_BROTHERHOOD_FACTION_ID: f64 = 108.0;
/// The camps' loot location (`WOD_LOOT_LOCATION_INDEX`).
pub const CAMP_LOOT_LOCATION_INDEX: f64 = 3.0;

/// `treasureHall(type, factionId)`: a tavern's or a crime guild's hall keeps a treasure pile.
pub fn treasure_hall(building_type: f64, faction_id: f64) -> bool {
    building_type == TAVERN_BUILDING_TYPE
        || faction_id == THIEVES_GUILD_FACTION_ID
        || faction_id == DARK_BROTHERHOOD_FACTION_ID
}

/// Who a pile rolls for and the roll's luck.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PileFor {
    pub level: f64,
    pub female: bool,
    pub luck: f64,
}

/// `DUNGEON_LOOT_KEYS[i] ?? '-'`.
fn loot_key(location: f64) -> String {
    js::index_of(location).and_then(|i| tables().dungeon_keys.get(i as usize)).cloned().unwrap_or_else(|| "-".into())
}

/// `treasurePileItems(locationType, { level, gender, luck, rolls })`: the location's table, the pile's extras (the
/// generator's `online` switch and the caller's pile handlers), the ladder's door at a town's tier, the won weapons.
pub fn treasure_pile_items(
    m: Mint,
    location_type: f64,
    who: PileFor,
    rolls: &mut dyn FnMut() -> f64,
    handlers: &mut [LootHandler<'_>],
) -> Vec<Item> {
    let key = loot_key(location_type);
    let mut items =
        m.gen.generate_items(&key, Who { level: who.level, female: who.female }, rolls, LootOpts::default());
    m.gen.add_pile_loot_extras(&mut items, &key, rolls, who.level, m.gen.online, handlers);
    m.ladder.roll_loot_rarity(
        &mut items,
        &pile_source(INTERIOR_RARITY_TIER, false),
        rolls,
        who.luck,
        None,
        Some(who.level),
    );
    m.ladder.stamp_won_weapons(&mut items, 1.0, rolls);
    items
}

/// `campPileItems({ level, gender, luck, bounty, rolls })`: a camp's table (twice for a bounty's), its extras, the
/// ladder's door at the camps' tier, the won weapons.
pub fn camp_pile_items(
    m: Mint,
    who: PileFor,
    bounty: bool,
    rolls: &mut dyn FnMut() -> f64,
    handlers: &mut [LootHandler<'_>],
) -> Vec<Item> {
    let key = loot_key(CAMP_LOOT_LOCATION_INDEX);
    let whom = Who { level: who.level, female: who.female };
    let mut items = m.gen.generate_items(&key, whom, rolls, LootOpts::default());
    if bounty {
        let more = m.gen.generate_items(&key, whom, rolls, LootOpts::default());
        items.extend(more);
    }
    m.gen.add_pile_loot_extras(&mut items, &key, rolls, who.level, m.gen.online, handlers);
    let source = pile_source(dungeon_rarity_tier(CAMP_LOOT_LOCATION_INDEX), false);
    m.ladder.roll_loot_rarity(&mut items, &source, rolls, who.luck, None, Some(who.level));
    m.ladder.stamp_won_weapons(&mut items, 1.0, rolls);
    items
}
