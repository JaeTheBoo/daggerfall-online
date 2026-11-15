// @ts-check
// A treasure chart's cache's gold (treasureCharts.js), apart from the chart's item so the home's claim book reads the
// same sum the page pays (net/realm/claimBook.js `cache`). Pure.
import { mulberry32 } from '../../combat/blood/bloodArt.js';

/** A cache's gold: this, and this a level of the captain's. */
export const CACHE_GOLD = Object.freeze({ base: 250, level: 60 });
/** A cache's site's id: `chart:<seed>`. */
export const CHART_SITE = 'chart:';

/** A cache's gold for a captain of `level`, off its seed (within a fifth either way). @param {number} seed @param {number} level */
export function cacheGold(seed, level) {
  const r = mulberry32(((seed >>> 0) ^ 0xca5e) >>> 0);
  return Math.round((CACHE_GOLD.base + CACHE_GOLD.level * Math.max(1, level | 0)) * (0.8 + 0.4 * r()));
}
