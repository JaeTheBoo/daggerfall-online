// @ts-check
// The gem table of the gathering nodes. Gem veins stand beside a square's ore veins and Amber Trees beside its trees, so
// no ore or wood is lost to them. The table holds how many gem veins a square of each climate stands, the chance of a
// dungeon's own vein, and each region's gems and Amber. The code's own table follows lore: a gem's main region holds it
// at twice the weight of a lesser one, and a region with no gem of its own has no gem veins. Staff may save another with
// the tables for ore, wood and herbs (regionalNodes.js), and a roll draws by the version in force. Pure.
import { CLIMATES, BAY_REGION_COUNT, REGION_NAMES, regionOfTheatre } from '../formats/mapsTables.js';
import { GEM_IDS } from '../systems/loot/gemGrades.js';

/** The gem that comes from trees, never from a vein. */
export const TREE_GEM = 'amber';
/** The gem of a dungeon's own vein. */
export const DUNGEON_VEIN_GEM = 'diamond';
/** The gems a vein may hold: every kind but the trees' own. */
export const VEIN_GEM_KINDS = Object.freeze(GEM_IDS.filter((kind) => kind !== TREE_GEM));

/** The most gem veins a square of one climate may average, before a province's richness. */
export const GEM_COUNT_MOST = 4;
/** The most a gem may weigh in its region. */
export const GEM_WEIGHT_MOST = 100;

/**
 * One gem of a region: its weight against the region's others on the climates it stands on.
 * @typedef {{ gem: string, weight: number, climates: readonly number[] }} RegionGem
 * A region's Amber Trees: one for every `share` of its trees, on the climates they stand on.
 * @typedef {{ share: number, climates: readonly number[] }} RegionAmber
 * @typedef {{ region: number, gems: readonly RegionGem[], amber: RegionAmber | null }} GemRegion
 * @typedef {{ counts: Readonly<Record<number, number>>, dungeon: number, regions: readonly GemRegion[] }} GemTables
 */

const [HIGH_ROCK, HAMMERFELL, SKYRIM, MORROWIND, , VALENWOOD, ELSWEYR, BLACK_MARSH, CYRODIIL] = [
  1, 2, 3, 4, 5, 6, 7, 8, 9,
].map(regionOfTheatre);
// The Bay's regions that are homes, by their index in REGION_NAMES
const ALIKR_DESERT = 0;
const DRAGONTAIL_MOUNTAINS = 1;
const DAKFRON = 11;
const WROTHGARIAN_MOUNTAINS = 16;
const GLENUMBRA_MOORS = 59;
const BAY_REGIONS = Object.freeze(Array.from({ length: BAY_REGION_COUNT }, (_, region) => region));

const MOUNTAINS = [CLIMATES.Mountain, CLIMATES.MountainWoods];
const DESERTS = [CLIMATES.Desert, CLIMATES.Desert2];
const WOODLANDS = [CLIMATES.Woodlands, CLIMATES.HauntedWoodlands, CLIMATES.MountainWoods];
const SWAMP = [CLIMATES.Swamp];
const RAINFOREST = [CLIMATES.Rainforest];
/** Climates in the map's order, each once. @param {...number[]} lists */
const ground = (...lists) => [...new Set(lists.flat())].sort((first, second) => first - second);

/** A gem's weight in its main region; a lesser one holds half. The cheaper gems are the commoner. */
const PLENTY_WEIGHT = 20;
const PRECIOUS_WEIGHT = 12;
const DIAMOND_WEIGHT = 6;
const LESSER_SHARE = 0.5;
/** Each vein gem's homes in the code's own table. */
const VEIN_HOMES = Object.freeze([
  {
    gem: 'ruby',
    weight: PRECIOUS_WEIGHT,
    climates: ground(MOUNTAINS),
    main: [DRAGONTAIL_MOUNTAINS],
    lesser: [HAMMERFELL, SKYRIM],
  },
  {
    gem: 'emerald',
    weight: PRECIOUS_WEIGHT,
    climates: ground(MOUNTAINS, WOODLANDS),
    main: [GLENUMBRA_MOORS],
    lesser: [HIGH_ROCK, WROTHGARIAN_MOUNTAINS],
  },
  {
    gem: 'sapphire',
    weight: PRECIOUS_WEIGHT,
    climates: ground(MOUNTAINS),
    main: [SKYRIM],
    lesser: [HIGH_ROCK, WROTHGARIAN_MOUNTAINS],
  },
  { gem: 'diamond', weight: DIAMOND_WEIGHT, climates: ground(MOUNTAINS, DESERTS), main: [MORROWIND], lesser: [SKYRIM] },
  { gem: 'jade', weight: PLENTY_WEIGHT, climates: ground(RAINFOREST, SWAMP), main: [VALENWOOD], lesser: [BLACK_MARSH] },
  // the Bay's own rainforests hold Jade too, never its swamps
  { gem: 'jade', weight: PLENTY_WEIGHT, climates: RAINFOREST, main: [], lesser: BAY_REGIONS },
  {
    gem: 'turquoise',
    weight: PLENTY_WEIGHT,
    climates: ground(MOUNTAINS, DESERTS),
    main: [SKYRIM],
    lesser: [HAMMERFELL, ELSWEYR, ALIKR_DESERT, DAKFRON],
  },
  {
    gem: 'malachite',
    weight: PLENTY_WEIGHT,
    climates: ground(MOUNTAINS, DESERTS, SWAMP),
    main: [MORROWIND],
    lesser: [SKYRIM, HAMMERFELL, BLACK_MARSH],
  },
]);
/** One Amber Tree for every eight trees of its main region, and half as many in a lesser one. */
const AMBER_SHARE = 1 / 8;
const AMBER_HOMES = new Map([
  [CYRODIIL, { share: AMBER_SHARE, climates: ground(WOODLANDS) }],
  [HIGH_ROCK, { share: AMBER_SHARE * LESSER_SHARE, climates: ground(WOODLANDS) }],
  [VALENWOOD, { share: AMBER_SHARE * LESSER_SHARE, climates: ground(WOODLANDS, RAINFOREST) }],
  ...BAY_REGIONS.map(
    (region) =>
      /** @type {[number, RegionAmber]} */ ([
        region,
        { share: AMBER_SHARE * LESSER_SHARE, climates: ground(WOODLANDS) },
      ]),
  ),
]);

/** @param {string} gem @param {number} weight @param {readonly number[]} climates @returns {RegionGem} */
const regionGem = (gem, weight, climates) => Object.freeze({ gem, weight, climates: Object.freeze([...climates]) });
/** @param {number} region @param {RegionGem[]} gems @param {RegionAmber | null} amber @returns {GemRegion} */
const gemRegion = (region, gems, amber) =>
  Object.freeze({
    region,
    gems: Object.freeze(gems),
    amber: amber && Object.freeze({ share: amber.share, climates: Object.freeze([...amber.climates]) }),
  });

/** Every region that holds a gem or Amber in the code's own table, in map order. */
function regionsOfTheCode() {
  return REGION_NAMES.map((_, region) => {
    const gems = VEIN_HOMES.filter((home) => home.main.includes(region) || home.lesser.includes(region)).map((home) =>
      regionGem(home.gem, home.main.includes(region) ? home.weight : home.weight * LESSER_SHARE, home.climates),
    );
    return gemRegion(region, gems, AMBER_HOMES.get(region) ?? null);
  }).filter((home) => home.gems.length > 0 || home.amber);
}

/** The code's own gem table: about one gem vein for every sixteen ore veins of the climate, and a Diamond vein in one
 *  dungeon of thirty-two a day. @type {GemTables} */
export const GEM_DEFAULTS = Object.freeze({
  counts: Object.freeze({
    [CLIMATES.Desert]: 0.3125,
    [CLIMATES.Desert2]: 0.3125,
    [CLIMATES.Mountain]: 0.375,
    [CLIMATES.Rainforest]: 0.125,
    [CLIMATES.Swamp]: 0.125,
    [CLIMATES.Subtropical]: 0.125,
    [CLIMATES.MountainWoods]: 0.1875,
    [CLIMATES.Woodlands]: 0.125,
    [CLIMATES.HauntedWoodlands]: 0.125,
  }),
  dungeon: 1 / 32,
  regions: Object.freeze(regionsOfTheCode()),
});
/** The climates a gem count is kept for. */
export const GEM_CLIMATES = Object.freeze(Object.keys(GEM_DEFAULTS.counts).map(Number));

/** What `region` holds in `tables`, or null. @param {GemTables} tables @param {number | null} region */
export const gemRegionOf = (tables, region) => tables.regions.find((home) => home.region === region) ?? null;

/** The gems a vein on ground of `climate` and `region` draws, each with its weight.
 *  @param {GemTables} tables @param {number | null} region @param {number} climate */
export const gemsOnGround = (tables, region, climate) =>
  (gemRegionOf(tables, region)?.gems ?? []).filter((row) => row.climates.includes(climate));

/** The share of the trees on ground of `climate` and `region` that stand an Amber Tree beside them, 0 for none.
 *  @param {GemTables} tables @param {number | null} region @param {number} climate */
export function amberShare(tables, region, climate) {
  const amber = gemRegionOf(tables, region)?.amber;
  return amber?.climates.includes(climate) ? amber.share : 0;
}

const within = (/** @type {unknown} */ value, /** @type {number} */ most) =>
  typeof value === 'number' && value >= 0 && value <= most;
const climatesOk = (/** @type {unknown} */ list) =>
  Array.isArray(list) && new Set(list).size === list.length && list.every((climate) => GEM_CLIMATES.includes(climate));

/** A saved gem row, or null where its gem, weight or climates are out of bounds. @param {any} saved */
function savedGem(saved) {
  if (
    !VEIN_GEM_KINDS.includes(saved?.gem) ||
    !within(saved.weight, GEM_WEIGHT_MOST) ||
    !(saved.weight > 0) ||
    !climatesOk(saved.climates)
  )
    return null;
  return regionGem(saved.gem, saved.weight, saved.climates);
}

/** A saved region, or null where it is no region of the map, names a gem twice, or a part of it is out of bounds.
 *  @param {any} saved */
function savedRegion(saved) {
  if (
    !Number.isInteger(saved?.region) ||
    saved.region < 0 ||
    saved.region >= REGION_NAMES.length ||
    !Array.isArray(saved.gems)
  )
    return null;
  const gems = saved.gems.map(savedGem);
  if (gems.includes(null) || new Set(gems.map((/** @type {RegionGem} */ row) => row.gem)).size !== gems.length)
    return null;
  const amber = saved.amber ?? null;
  if (amber && !(within(amber.share, 1) && climatesOk(amber.climates))) return null;
  return gemRegion(saved.region, gems, amber);
}

/**
 * A gem table as staff saved it, checked and frozen, its regions in map order and an empty one left out. Null where any
 * part is out of bounds.
 * @param {unknown} raw @returns {GemTables | null}
 */
export function gemTablesOf(raw) {
  const saved = /** @type {any} */ (raw);
  if (!saved || typeof saved !== 'object' || !within(saved.dungeon, 1) || !Array.isArray(saved.regions)) return null;
  const counts = saved.counts;
  if (!counts || typeof counts !== 'object' || Object.keys(counts).length !== GEM_CLIMATES.length) return null;
  if (!GEM_CLIMATES.every((climate) => within(counts[climate], GEM_COUNT_MOST))) return null;
  const regions = saved.regions.map(savedRegion);
  if (
    regions.includes(null) ||
    new Set(regions.map((/** @type {GemRegion} */ home) => home.region)).size !== regions.length
  )
    return null;
  const held = /** @type {GemRegion[]} */ (regions)
    .filter((home) => home.gems.length > 0 || home.amber)
    .sort((first, second) => first.region - second.region);
  return Object.freeze({
    counts: Object.freeze(Object.fromEntries(GEM_CLIMATES.map((climate) => [climate, counts[climate]]))),
    dungeon: saved.dungeon,
    regions: Object.freeze(held),
  });
}
