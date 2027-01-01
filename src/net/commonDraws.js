// @ts-check
// The common layer's draw: what a vein, a tree or a herb patch stands where it draws none of its region's rare
// resources. A climate's common table lists entries, each with its tier and its weight. A vein or a tree draws a tier
// first, at the tier's weight times its entries' mean weight, then an entry of that tier by weight. A herb patch draws
// one herb by its rarity's weight times its own (drawHerb). The tables are commonNodes.js'; this is how a node draws
// over them and each entry's share. Pure, with no imports: the game (nodeLaw.js), the service and the staff page read
// it alike.

/** A node's tier weights, tier 1 first (40 / 25 / 15 / 10 / 6 / 4 %). */
export const NODE_TIER_WEIGHTS = Object.freeze([40, 25, 15, 10, 6, 4]);
/** The one tier-1 wood, and its share of a forest whose own woods hold no tier 1 (tier 1's weight, 2 trees in 5), so
 *  a Novice logger can chop in every forest. */
export const PINE_WOOD = 'log:pine';
export const PINE_SHARE = NODE_TIER_WEIGHTS[0] / 100;
const PINE_TIER = 1;
/** A herb's weight in a patch's draw by its rarity, Common first: a Rare is a fifth as likely as a Common beside it. */
export const HERB_RARITY_WEIGHTS = Object.freeze([40, 20, 8, 3, 1]);
/** The rarest a herb is: Fabled. */
export const HERB_RARITY_MOST = HERB_RARITY_WEIGHTS.length;
/** The rarest herb a patch on ground the game server did not read draws: Uncommon. */
export const UNREAD_HERB_TIER = 2;
/** The highest tier a common vein or tree may hold: the rarer are the regions' own. */
export const COMMON_TIER_MOST = 4;
/** The most an entry's weight may be: a hundred times its even part of its tier. */
export const COMMON_WEIGHT_MOST = 100;

/**
 * An entry of a common table as a draw reads it: a material or a herb, its tier and its weight.
 * @typedef {{ material?: string, herb?: number, tier: number, weight: number }} WeightedEntry
 * @typedef {{ material?: string, herb?: number, tier: number, share: number }} EntryShare
 */

/** A tier's weight in a draw; a tier past the weights draws at the last one's. @param {number} tier */
export const tierWeight = (tier) => NODE_TIER_WEIGHTS[tier - 1] ?? NODE_TIER_WEIGHTS[NODE_TIER_WEIGHTS.length - 1];

/** The sum of `weighted`'s weights, in their order. @param {ReadonlyArray<{ weight: number }>} weighted */
const weightSum = (weighted) => weighted.reduce((sum, item) => sum + item.weight, 0);

/** Highest tier first, as a node lists them. @param {{ tier: number }} first @param {{ tier: number }} second */
const highestTierFirst = (first, second) => second.tier - first.tier;

/**
 * The tiers a draw over `entries` holds, lowest first, each from 1 to `cap`, with its entries and its weight: the
 * tier's weight times its entries' weights, over how many they are.
 * @template {WeightedEntry} Entry @param {readonly Entry[]} entries @param {number} cap
 */
function drawnTiers(entries, cap) {
  const tiers = [...new Set(entries.map((entry) => entry.tier))].filter((tier) => tier >= 1 && tier <= cap).sort((first, second) => first - second);
  return tiers.map((tier) => {
    const ofTier = entries.filter((entry) => entry.tier === tier);
    return { tier, entries: ofTier, weight: (tierWeight(tier) * weightSum(ofTier)) / ofTier.length };
  });
}

/**
 * The entry `u` in [0, 1) picks among `entries` by weight: the last where rounding passes them all.
 * @template {{ weight: number }} Entry @param {readonly Entry[]} entries @param {number} u @returns {Entry}
 */
export function pickByWeight(entries, u) {
  let at = u * weightSum(entries);
  for (const entry of entries) {
    if (at < entry.weight) return entry;
    at -= entry.weight;
  }
  return entries[entries.length - 1];
}

/**
 * A node's draw over `entries`: the tier `u` draws among those from 1 to `cap` (drawnTiers), then the entry of it `v`
 * picks by weight. Null where no entry is of such a tier.
 * @template {WeightedEntry} Entry @param {readonly Entry[]} entries @param {number} u @param {number} v
 * @param {number} [cap] the highest tier drawn @returns {Entry | null}
 */
export function drawEntry(entries, u, v, cap = Infinity) {
  const tiers = drawnTiers(entries, cap);
  if (!tiers.length) return null;
  let at = u * weightSum(tiers);
  let drawn = tiers[tiers.length - 1];
  for (const tier of tiers) {
    if (at < tier.weight) {
      drawn = tier;
      break;
    }
    at -= tier.weight;
  }
  return pickByWeight(drawn.entries, v);
}

/**
 * Each entry's share of a draw over `entries` with no tier held back: its tier's share of the draw, split among the
 * tier's entries by weight. Highest tier first.
 * @param {readonly WeightedEntry[]} entries @returns {EntryShare[]}
 */
export function entryShares(entries) {
  const tiers = drawnTiers(entries, Infinity);
  const total = weightSum(tiers);
  return tiers
    .flatMap((tier) => tier.entries.map(({ weight, ...entry }) => ({ ...entry, share: (tier.weight / total) * (weight / weightSum(tier.entries)) })))
    .sort(highestTierFirst);
}

/** Whether a forest's woods hold no tier-1 wood, so Pine stands in PINE_SHARE of its trees. @param {readonly WeightedEntry[]} entries */
export const needsPine = (entries) => !entries.some((entry) => entry.tier === PINE_TIER);

/**
 * A tree's shares over its climate's woods: in a forest whose woods hold no tier 1, Pine stands in PINE_SHARE of the
 * trees first, and the rest draw over its woods.
 * @param {readonly WeightedEntry[]} entries @returns {EntryShare[]}
 */
export function woodShares(entries) {
  const drawn = entryShares(entries);
  if (!needsPine(entries)) return drawn;
  const rest = drawn.map((draw) => ({ ...draw, share: draw.share * (1 - PINE_SHARE) }));
  return [...rest, { material: PINE_WOOD, tier: PINE_TIER, share: PINE_SHARE }].sort(highestTierFirst);
}

/** A herb's weight in a patch's draw: its rarity's, times its own. None past the rarities. @param {WeightedEntry} entry */
export const herbWeight = (entry) => (HERB_RARITY_WEIGHTS[entry.tier - 1] ?? 0) * entry.weight;

/**
 * `rows` with the rare ones' odds raised by `share` of what they are, taken from the others' in the parts they have. A
 * draw of nothing but rare rows, or of none, stays as it is.
 * @template Row @param {readonly { row: Row, weight: number }[]} rows @param {(row: Row) => boolean} isRare
 * @param {number} share 0.2 for a fifth more @returns {readonly { row: Row, weight: number }[]}
 */
export function raisedOdds(rows, isRare, share) {
  const rare = weightSum(rows.filter(({ row }) => isRare(row)));
  const others = weightSum(rows) - rare;
  if (!(share > 0) || rare <= 0 || others <= 0) return rows;
  const moved = Math.min(rare * share, others);
  return rows.map(({ row, weight }) => ({ row, weight: weight * (isRare(row) ? 1 + moved / rare : 1 - moved / others) }));
}

/** The commonest rarity Rare spawns brings more of: a Rare herb. */
export const RARE_HERB_TIER = 3;

/**
 * A patch's herb: the one `u` in [0, 1) picks among `entries` by each herb's weight (herbWeight). Null where none
 * has a weight. `rareShare` is what Rare spawns adds to the odds of the rarer herbs.
 * @template {WeightedEntry} Entry @param {readonly Entry[]} entries @param {number} u @param {number} [rareShare]
 * @returns {Entry | null}
 */
export function drawHerb(entries, u, rareShare = 0) {
  const weighted = entries.map((entry) => ({ row: entry, weight: herbWeight(entry) })).filter(({ weight }) => weight > 0);
  if (!weighted.length) return null;
  return pickByWeight(raisedOdds(weighted, (entry) => entry.tier >= RARE_HERB_TIER, rareShare), u).row;
}

/**
 * A climate's herbs in a region: its everywhere herbs and the region's own, each of the region's rows standing in for
 * the climate's row of the same herb. @template {WeightedEntry & { herb: number }} Entry
 * @param {readonly Entry[]} everywhere @param {readonly Entry[]} own @returns {Entry[]}
 */
export function herbDrawsOn(everywhere, own) {
  const listed = new Set(own.map((entry) => entry.herb));
  return [...everywhere.filter((entry) => !listed.has(entry.herb)), ...own];
}

/** Each herb's share of a patch's draw over `entries`, rarest first. @param {readonly WeightedEntry[]} entries @returns {EntryShare[]} */
export function herbShares(entries) {
  const total = entries.reduce((sum, entry) => sum + herbWeight(entry), 0);
  return entries
    .filter((entry) => herbWeight(entry) > 0)
    .map(({ weight, ...entry }) => ({ ...entry, share: herbWeight({ ...entry, weight }) / total }))
    .sort(highestTierFirst);
}

/**
 * The shares a node of `kind` draws over a climate's common table on ground the game server read, every herb counted
 * as in season. @param {'vein' | 'tree' | 'herb'} kind @param {readonly WeightedEntry[]} entries
 */
export const commonShares = (kind, entries) =>
  kind === 'tree' ? woodShares(entries) : kind === 'herb' ? herbShares(entries) : entryShares(entries);
