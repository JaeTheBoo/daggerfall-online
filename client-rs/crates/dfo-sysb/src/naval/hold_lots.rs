//! A sea lot's pieces as a pile rolls them (src/systems/naval/holdLots.js): the loot table, the pile's extras, the
//! rarity at the lot's tier and the won weapons' sigils. Each piece is dfo-loot's, held to the JS by its own
//! fixtures; this is their chain in holdLots' order.
//!
//! The client decides (src/systems/naval/holdLots.js `holdLots`): the page rolls a hold's and a cask's lots on its own dice. The judge
//! already rolls a chart's cache on the home's seed (src/systems/naval/seaActs.js); a hold's would need the same seed and the wreck.

use dfo_items::Item;
use dfo_loot::generate::{LootHandler, LootOpts, Who};
use dfo_loot::piles::PileFor;
use dfo_loot::rarity::pile_source;
use dfo_loot::spoils::Mint;

/// The pieces of one lot of loot table `key` at rarity tier `tier` (`holdLots`). `who.luck` is 50 where the JS
/// caller gives none.
pub fn hold_lots(
    m: Mint,
    key: &str,
    tier: f64,
    who: PileFor,
    rolls: &mut dyn FnMut() -> f64,
    handlers: &mut [LootHandler<'_>],
) -> Vec<Item> {
    let mut items = m.gen.generate_items(key, Who { level: who.level, female: who.female }, rolls, LootOpts::default());
    m.gen.add_pile_loot_extras(&mut items, key, rolls, who.level, m.gen.online, handlers);
    m.ladder.roll_loot_rarity(&mut items, &pile_source(tier, false), rolls, who.luck, None, None);
    m.ladder.stamp_won_weapons(&mut items, 1.0, rolls);
    items
}
