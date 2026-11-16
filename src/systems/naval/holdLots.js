// @ts-check
// A sea lot's pieces as a pile rolls them: the loot table's key, the pile's extras and the level's gold, the rarity at
// the lot's tier and the sigils of its weapons. The page rolls a hold's or a cask's lots here on its own dice, and the
// judge rolls a chart's cache here on the home's seed (seaActs.js), so both read one chain.
import { generateItems, addPileLootExtras } from '../loot/loot.js';
import { rollLootRarity, pileSource, stampWonWeapons } from '../loot/lootRarity.js';

/**
 * The pieces of one lot of loot table `key` at rarity tier `tier`, for a character of `level` and `gender` at `luck`.
 * @param {string} key @param {number} tier
 * @param {{ level: number, gender?: string, luck?: number, rolls?: () => number }} who
 * @returns {any[]}
 */
export function holdLots(key, tier, { level, gender, luck = 50, rolls = Math.random }) {
  const items = generateItems(key, { level, gender }, rolls);
  addPileLootExtras(items, key, rolls, { level });
  rollLootRarity(items, pileSource(tier), { rolls, luck });
  stampWonWeapons(items, 1, { rolls });
  return items;
}
