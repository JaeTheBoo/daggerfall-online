// @ts-check
// A node's common draws as shares: what a vein, a tree or a herb patch of each climate stands when it draws none of its
// region's own rare resources, on ground the game server read (nodeLaw.js vein, tree and herbPatch). A herb's share
// counts every herb as in season. The staff page lists them beside a region's rare resources.
import { VEIN_TABLES, WOOD_TABLES, HERB_TABLES, NODE_TIER_WEIGHTS, SURFACE_WEIGHT_SCALE, PINE_WOOD, PINE_SHARE, BASE_HERB_TIERS } from './nodeLaw.js';
import { minedMaterial } from './professionLaw.js';

/** @typedef {{ material: string, tier: number, share: number }} MaterialShare */
/** @typedef {{ herb: number, tier: number, share: number }} HerbShare */

/** A material's tier, 0 for none. @param {string} material */
const tierOfMaterial = (material) => minedMaterial(material)?.tier ?? 0;

/** A tier's weight in a node's draw; a tier past the weights draws at the last one's (nodeLaw.js drawFromTable). @param {number} tier */
const tierWeight = (tier) => NODE_TIER_WEIGHTS[tier - 1] ?? NODE_TIER_WEIGHTS[NODE_TIER_WEIGHTS.length - 1];

/** Highest tier first, as a node lists them. @param {{ tier: number }} first @param {{ tier: number }} second */
const highestTierFirst = (first, second) => second.tier - first.tier;

/**
 * Each material's share of a draw over `table` (nodeLaw.js drawFromTable on read ground): its tier's weight, split
 * evenly among the tier's materials, each at its `scale` (1 where it names none), over the whole table's.
 * @param {readonly string[]} table @param {Readonly<Record<string, number>>} [scale]
 * @returns {MaterialShare[]} highest tier first
 */
export function tableShares(table, scale = {}) {
  const scaleOf = (/** @type {string} */ material) => scale[material] ?? 1;
  const drawn = table.filter((material) => tierOfMaterial(material) >= 1);
  const countOfTier = (/** @type {number} */ tier) => drawn.filter((material) => tierOfMaterial(material) === tier).length;
  const weights = drawn.map((material) => (tierWeight(tierOfMaterial(material)) * scaleOf(material)) / countOfTier(tierOfMaterial(material)));
  const total = weights.reduce((sum, weight) => sum + weight, 0);
  return drawn.map((material, index) => ({ material, tier: tierOfMaterial(material), share: weights[index] / total })).sort(highestTierFirst);
}

/** A vein's common draws on `climate`, Gold at its surface scale; none where no vein stands. @param {number} climate */
export function veinShares(climate) {
  const table = VEIN_TABLES[/** @type {keyof typeof VEIN_TABLES} */ (climate)];
  return table ? tableShares(table, SURFACE_WEIGHT_SCALE) : [];
}

/**
 * A tree's common draws on `climate`: in a forest whose own woods hold no tier 1, Pine stands in PINE_SHARE of the trees
 * first and the rest draw over the forest's own woods; none where no tree grows. @param {number} climate
 * @returns {MaterialShare[]}
 */
export function woodShares(climate) {
  const table = WOOD_TABLES[/** @type {keyof typeof WOOD_TABLES} */ (climate)];
  if (!table) return [];
  const drawn = tableShares(table);
  if (table.some((material) => tierOfMaterial(material) === 1)) return drawn;
  const rest = drawn.map((draw) => ({ ...draw, share: draw.share * (1 - PINE_SHARE) }));
  return [...rest, { material: PINE_WOOD, tier: tierOfMaterial(PINE_WOOD), share: PINE_SHARE }].sort(highestTierFirst);
}

/**
 * A herb patch's common draws on `climate`: its tier over the base tiers by their weights, then its herb evenly among
 * the tier's; none where no herb grows. @param {number} climate
 * @returns {HerbShare[]}
 */
export function herbShares(climate) {
  const table = HERB_TABLES[/** @type {keyof typeof HERB_TABLES} */ (climate)];
  if (!table) return [];
  const weights = NODE_TIER_WEIGHTS.slice(0, BASE_HERB_TIERS);
  const total = weights.reduce((sum, weight) => sum + weight, 0);
  return weights
    .flatMap((weight, index) => table[index].map((herb) => ({ herb, tier: index + 1, share: weight / total / table[index].length })))
    .sort(highestTierFirst);
}

/** Every climate some node's common table holds. */
export const COMMON_CLIMATES = Object.freeze(
  [...new Set([VEIN_TABLES, WOOD_TABLES, HERB_TABLES].flatMap((tables) => Object.keys(tables).map(Number)))].sort((first, second) => first - second),
);
