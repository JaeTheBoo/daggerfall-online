// @ts-check
// The common layer of the gathering nodes: each climate's table of what a vein, a tree or a herb patch there stands
// where it draws none of its region's rare resources (regionalNodes.js). A climate's herbs are its everywhere herbs
// (herbLands.js). The code's own tables are below. Staff may save others with the regional ones, and a roll draws by
// the version in force (regionalVersions.js). An entry's weight scales its part of its tier's weight, or a herb's of
// its rarity's (commonDraws.js). Pure: both ends read it through nodeLaw.js.
import { CLIMATES } from '../formats/mapsTables.js';
import { minedMaterial, SMELT_RECIPES, ZINC } from './professionLaw.js';
import { COMMON_TIER_MOST, COMMON_WEIGHT_MOST, HERB_RARITY_MOST } from './commonDraws.js';
import { HERB_LANDS, growsEverywhere } from './herbLands.js';

const row = (...entries) => Object.freeze(entries);
/** The Bay's plants by climate, DFU's plant templates as [common, uncommon]: tiers 1 and 2. Every climate here grows
 *  herbs. The Bay's regions grow those that are not everywhere herbs at these tiers (regionalNodes.js). */
export const HERB_TABLES = Object.freeze({
  [CLIMATES.Woodlands]: Object.freeze([row(9, 18, 10, 11), row(16, 17, 19, 20, 23)]),
  [CLIMATES.MountainWoods]: Object.freeze([row(14, 18, 15), row(12)]),
  [CLIMATES.Mountain]: Object.freeze([row(14, 8), row(13)]),
  [CLIMATES.HauntedWoodlands]: Object.freeze([row(8, 12), row(21, 24)]),
  [CLIMATES.Swamp]: Object.freeze([row(12, 13, 9), row(28)]),
  [CLIMATES.Rainforest]: Object.freeze([row(28, 15), row(27, 31, 10)]),
  [CLIMATES.Subtropical]: Object.freeze([row(29, 30, 11), row(31, 28)]),
  [CLIMATES.Desert]: Object.freeze([row(32, 8), row(30, 29)]),
  [CLIMATES.Desert2]: Object.freeze([row(32, 8), row(30, 29)]),
});
/** Each climate's base vein metals, tiers 1-4, as material keys: a metal's tier is its own (professionLaw.js METALS).
 *  The rarer ores are the regions' (regionalNodes.js); the deep veins are the dungeons' (nodeLaw.js DUNGEON_VEINS). */
export const VEIN_TABLES = Object.freeze({
  [CLIMATES.Woodlands]: row('metal:iron', 'metal:copper', 'metal:tin', 'metal:lodestone'),
  [CLIMATES.MountainWoods]: row('metal:iron', 'metal:copper', 'metal:silver', 'metal:lead', ZINC.key),
  [CLIMATES.Mountain]: row('metal:iron', 'metal:silver', 'metal:gold'),
  [CLIMATES.HauntedWoodlands]: row('metal:iron', 'metal:lead', 'metal:mercury', ZINC.key),
  [CLIMATES.Swamp]: row('metal:iron', 'metal:mercury', 'metal:sulphur'),
  [CLIMATES.Rainforest]: row('metal:iron', 'metal:copper', 'metal:gold', ZINC.key),
  [CLIMATES.Subtropical]: row('metal:iron', 'metal:copper', 'metal:tin', 'metal:sulphur'),
  [CLIMATES.Desert]: row('metal:iron', 'metal:lead', 'metal:sulphur', 'metal:gold'),
  [CLIMATES.Desert2]: row('metal:iron', 'metal:lead', 'metal:sulphur', 'metal:gold'),
});
/** How much of its tier's weight a base table draws a material at: Gold trades under half its value, so half. */
export const SURFACE_WEIGHT_SCALE = Object.freeze({ 'metal:gold': 0.5 });
/** Each climate's base woods, as log keys: a tree's tier is its log's own (professionLaw.js LOGS). The rare woods are
 *  the regions' (regionalNodes.js). The Desert stands none. */
export const WOOD_TABLES = Object.freeze({
  [CLIMATES.Woodlands]: row('log:oak', 'log:cherry'),
  [CLIMATES.MountainWoods]: row('log:pine', 'log:oak'),
  [CLIMATES.Mountain]: row('log:pine'),
  [CLIMATES.HauntedWoodlands]: row('log:oak', 'log:cherry'),
  [CLIMATES.Swamp]: row('log:oak'),
  [CLIMATES.Rainforest]: row('log:teak'),
  [CLIMATES.Subtropical]: row('log:cherry', 'log:teak'),
});

/**
 * A common table's entry: a material at its own tier, or a herb at its rarity there, each with its weight. Each kind's tables are keyed by climate, and hold the climates the code's own do.
 * @typedef {{ material: string, tier: number, weight: number }} CommonMaterial
 * @typedef {{ herb: number, tier: number, weight: number }} CommonHerb
 * @typedef {{ vein: Readonly<Record<number, readonly CommonMaterial[]>>, tree: Readonly<Record<number, readonly CommonMaterial[]>>, herb: Readonly<Record<number, readonly CommonHerb[]>> }} CommonTables
 */

/** The kinds of node a common table is kept for, in the order the tables list them. */
export const COMMON_KINDS = Object.freeze(/** @type {const} */ (['vein', 'tree', 'herb']));

/** A material's tier, 0 for none. @param {string} material */
const tierOfMaterial = (material) => minedMaterial(material)?.tier ?? 0;
/** @param {string} material @param {number} weight @returns {CommonMaterial} */
const commonMaterial = (material, weight) => Object.freeze({ material, tier: tierOfMaterial(material), weight });
/** @param {number} herb @param {number} tier @param {number} weight @returns {CommonHerb} */
const commonHerb = (herb, tier, weight) => Object.freeze({ herb, tier, weight });

/**
 * `tables`' lists by climate, each made entries by `entriesOf`, frozen.
 * @template Entry @param {object} tables @param {(list: any) => Entry[]} entriesOf
 * @returns {Readonly<Record<number, readonly Entry[]>>}
 */
const byClimate = (tables, entriesOf) => Object.freeze(Object.fromEntries(Object.entries(tables).map(([climate, list]) => [climate, Object.freeze(entriesOf(list))])));

/** The everywhere herbs a climate grows, at their rarity. @param {number} climate @returns {CommonHerb[]} */
const everywhereHerbs = (climate) =>
  HERB_LANDS.filter((land) => growsEverywhere(land) && land.climates.includes(climate)).map((land) => commonHerb(land.herb, land.rarity, 1));
/** The code's own common tables, which every roll draws by until staff save others: the base tables above, Gold at its
 *  surface scale, and each climate's everywhere herbs. @type {CommonTables} */
export const COMMON_DEFAULTS = Object.freeze({
  vein: byClimate(VEIN_TABLES, (list) => list.map((material) => commonMaterial(material, SURFACE_WEIGHT_SCALE[material] ?? 1))),
  tree: byClimate(WOOD_TABLES, (list) => list.map((material) => commonMaterial(material, 1))),
  herb: Object.freeze(Object.fromEntries(Object.keys(HERB_TABLES).map((climate) => [climate, Object.freeze(everywhereHerbs(Number(climate)))]))),
});

/** What a node of each kind gives: the raw ore, metal or log, never an ingot, a plank or a find. */
const RAW_OF_KIND = Object.freeze({ vein: /^(ore|metal):/, tree: /^log:/ });
/** What the forge makes: Brass is a metal, but smelted, never mined. */
const SMELTED = new Set(SMELT_RECIPES.map((recipe) => recipe.out));
/** Every plant a patch may grow. */
export const PLANTS = new Set(HERB_LANDS.map((land) => land.herb));

/** Whether a node of `kind` may give `material`: a raw ore or metal of a vein, a log of a tree, never a smelted one.
 *  @param {unknown} kind @param {unknown} material */
export const isRawOf = (kind, material) =>
  typeof material === 'string' && Object.hasOwn(RAW_OF_KIND, String(kind)) && RAW_OF_KIND[/** @type {'vein' | 'tree'} */ (kind)].test(material) && !SMELTED.has(material);

/** Whether `weight` is one an entry may hold: above nothing, up to COMMON_WEIGHT_MOST. @param {unknown} weight */
const weightOk = (weight) => typeof weight === 'number' && weight > 0 && weight <= COMMON_WEIGHT_MOST;

/**
 * A saved entry of `kind` as the tables hold it, or null where its weight is out of bounds, its herb is no plant or
 * of no rarity, or its material is no raw one of its kind of tier 1 to COMMON_TIER_MOST.
 * @param {'vein' | 'tree' | 'herb'} kind @param {any} saved @returns {CommonMaterial | CommonHerb | null}
 */
function savedEntry(kind, saved) {
  if (!weightOk(saved?.weight)) return null;
  if (kind === 'herb') {
    const tierOk = Number.isInteger(saved.tier) && saved.tier >= 1 && saved.tier <= HERB_RARITY_MOST;
    return PLANTS.has(saved.herb) && tierOk ? commonHerb(saved.herb, saved.tier, saved.weight) : null;
  }
  const tier = isRawOf(kind, saved.material) ? tierOfMaterial(saved.material) : 0;
  return tier >= 1 && tier <= COMMON_TIER_MOST ? commonMaterial(saved.material, saved.weight) : null;
}

/** What names an entry in its table: its material, or its plant. @param {CommonMaterial | CommonHerb} entry */
const entryKey = (entry) => ('herb' in entry ? `plant ${entry.herb}` : entry.material);

/**
 * A kind's saved tables, checked: one list a climate the code's own hold, and no other, each with an entry at least and
 * none twice. Null where any is out of bounds.
 * @param {'vein' | 'tree' | 'herb'} kind @param {any} saved
 * @returns {Readonly<Record<number, readonly (CommonMaterial | CommonHerb)[]>> | null}
 */
function savedKind(kind, saved) {
  const climates = Object.keys(COMMON_DEFAULTS[kind]);
  if (!saved || typeof saved !== 'object' || Array.isArray(saved)) return null;
  if (Object.keys(saved).length !== climates.length || !climates.every((climate) => Object.hasOwn(saved, climate))) return null;
  const lists = climates.map((climate) => (Array.isArray(saved[climate]) ? saved[climate].map((entry) => savedEntry(kind, entry)) : [null]));
  if (lists.some((entries) => !entries.length || entries.includes(null) || new Set(entries.map(entryKey)).size !== entries.length)) return null;
  return Object.freeze(Object.fromEntries(climates.map((climate, index) => [climate, Object.freeze(lists[index])])));
}

/**
 * Common tables as staff saved them, in COMMON_DEFAULTS' shape (a material's tier read off the material), checked and
 * frozen. Null where any kind is out of bounds (savedKind).
 * @param {unknown} raw @returns {CommonTables | null}
 */
export function commonTablesOf(raw) {
  const saved = /** @type {any} */ (raw);
  if (!saved || typeof saved !== 'object') return null;
  const [vein, tree, herb] = COMMON_KINDS.map((kind) => savedKind(kind, saved[kind]));
  return vein && tree && herb ? /** @type {CommonTables} */ (Object.freeze({ vein, tree, herb })) : null;
}

/**
 * Tables staff saved before Zinc was in the ground, with it added to the climates where the code's own have it: without
 * this no vein would give any until somebody saved the tables again.
 * @param {CommonTables} tables @returns {CommonTables}
 */
export function withZinc(tables) {
  const isZinc = (/** @type {CommonMaterial} */ entry) => entry.material === ZINC.key;
  const vein = Object.fromEntries(
    Object.entries(tables.vein).map(([climate, list]) => {
      const missing = list.some(isZinc) ? [] : COMMON_DEFAULTS.vein[Number(climate)].filter(isZinc);
      return [climate, missing.length ? Object.freeze([...list, ...missing]) : list];
    }),
  );
  return Object.freeze({ ...tables, vein: Object.freeze(vein) });
}
