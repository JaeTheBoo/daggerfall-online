// @ts-check
// The regional layer of the gathering nodes: the rare ores, woods and herbs each region holds, each at its own chance on
// its own climates. On ground the game server has read, a node rolls its region's rare materials first, highest tier
// first, each on its own roll; one that misses takes its climate's base table (nodeLaw.js). A herb patch there rolls its
// region's home herbs the same way. The code's own tables follow Elder Scrolls lore: a main source holds a material at
// its tier's full chance, a lesser one at half. Staff may save others, with each climate's common tables
// (commonNodes.js), and a roll draws by the version in force (regionalVersions.js). Pure: tables in, answers out. Both
// ends read it through nodeLaw.js.
import { CLIMATES, BAY_REGION_COUNT, REGION_NAMES, regionOfTheatre } from '../formats/mapsTables.js';
import { KINGDOMS } from './kingdomLaw.js';
import { minedMaterial } from './professionLaw.js';
import { COMMON_DEFAULTS, PLANTS, commonTablesOf, isRawOf } from './commonNodes.js';

/** The share of its tier's chance a home holds in the code's own tables: a main source all of it, a lesser source half. */
export const FULL_SHARE = 1;
export const HALF_SHARE = 0.5;
/** The chance a node of a main source is the material, by the material's tier: each tier up halves it. A region that
 *  holds an ore at its tier's chance or more is a main source of it (mainSourceOres). */
export const REGIONAL_TIER_CHANCE = Object.freeze({ 4: 1 / 10, 5: 1 / 20, 6: 1 / 40 });
/** A Surveyor finds the regional ores in their own veins this many times as often. */
export const SURVEYOR_REGIONAL_MULT = 2;
/** The chance a herb patch in a tier 3 herb's home grows that herb, in the code's own tables. */
export const HOME_HERB_CHANCE = 1 / 6;

// The Bay's regions that are homes, by their index in REGION_NAMES
const DRAGONTAIL_MOUNTAINS = 1;
const ISLE_OF_BALFIERA = 9;
const WROTHGARIAN_MOUNTAINS = 16;
const LAINLYN = 22;
const WAYREST = 23;
const ORSINIUM_AREA = 26;
const PHRYGIAS = 38;
const YKALON = 40;
const TIGONUS = 48;
const KOZANSET = 49;
const SATAKALAAM = 50;
const TOTAMBU = 51;
const MOURNOTH = 52;
const [HIGH_ROCK, HAMMERFELL, SKYRIM, MORROWIND, SUMURSET_ISLE, VALENWOOD, ELSWEYR, BLACK_MARSH, CYRODIIL] = [1, 2, 3, 4, 5, 6, 7, 8, 9].map(regionOfTheatre);
const EVERY_REGION = REGION_NAMES.map((_, region) => region);
const BAY_REGIONS = EVERY_REGION.filter((region) => region < BAY_REGION_COUNT);
const DESERTS = [CLIMATES.Desert, CLIMATES.Desert2];
const VEIN_CLIMATES = [CLIMATES.Woodlands, CLIMATES.MountainWoods, CLIMATES.Mountain, CLIMATES.HauntedWoodlands, CLIMATES.Swamp, CLIMATES.Rainforest, CLIMATES.Subtropical, ...DESERTS];

/**
 * @typedef {{ material: string, kind: 'vein' | 'tree', tier: number, climates: readonly number[], full: readonly number[], half: readonly number[] }} RegionalMaterial
 * @param {string} material @param {'vein' | 'tree'} kind @param {number[]} climates the climates it stands on in its homes
 * @param {{ full: number[], half: number[] }} homes its main sources and its lesser ones (a main source wins where both name a region)
 * @returns {RegionalMaterial}
 */
const regional = (material, kind, climates, { full, half }) =>
  Object.freeze({ material, kind, tier: minedMaterial(material)?.tier ?? 0, climates: Object.freeze(climates), full: Object.freeze(full), half: Object.freeze(half) });

/** Every material of the code's own tables with its homes, highest tier first. */
export const REGIONAL_MATERIALS = Object.freeze([
  regional('ore:ebony', 'vein', [...DESERTS, CLIMATES.Mountain, CLIMATES.MountainWoods], { full: [MORROWIND], half: [WROTHGARIAN_MOUNTAINS, SKYRIM, HIGH_ROCK] }),
  regional('ore:orichalcum', 'vein', [CLIMATES.Mountain, CLIMATES.MountainWoods, CLIMATES.Woodlands], { full: [WAYREST], half: [ORSINIUM_AREA, WROTHGARIAN_MOUNTAINS, SKYRIM] }),
  regional('ore:adamantium', 'vein', [CLIMATES.Mountain, CLIMATES.MountainWoods], { full: [], half: [ISLE_OF_BALFIERA, MORROWIND] }),
  regional('log:ironwood', 'tree', [CLIMATES.Rainforest], { full: [TOTAMBU, LAINLYN, VALENWOOD], half: [ELSWEYR] }),
  regional('log:ghostwood', 'tree', [CLIMATES.HauntedWoodlands], { full: [YKALON, PHRYGIAS, HIGH_ROCK], half: [] }),
  regional('ore:mithril', 'vein', [CLIMATES.Mountain, CLIMATES.MountainWoods, CLIMATES.Woodlands], {
    full: [DRAGONTAIL_MOUNTAINS],
    half: [...BAY_REGIONS, HIGH_ROCK, HAMMERFELL, SKYRIM, CYRODIIL, VALENWOOD],
  }),
  regional('metal:platinum', 'vein', [CLIMATES.Mountain], { full: [], half: EVERY_REGION }),
  regional('log:mahogany', 'tree', [CLIMATES.Rainforest], { full: [MOURNOTH, SATAKALAAM, KOZANSET, BLACK_MARSH, ELSWEYR], half: [] }),
  regional('ore:dwarven', 'vein', [...DESERTS, CLIMATES.Mountain, CLIMATES.MountainWoods], {
    full: [...KINGDOMS.sentinel.regions, HAMMERFELL, SKYRIM, MORROWIND],
    half: [HIGH_ROCK],
  }),
  regional('ore:moonstone', 'vein', VEIN_CLIMATES, { full: [SUMURSET_ISLE, ELSWEYR], half: EVERY_REGION }),
]);

/**
 * The share of its tier's chance a material holds in `region` in the code's own tables: FULL_SHARE at a main source,
 * HALF_SHARE at a lesser one, 0 elsewhere.
 * @param {RegionalMaterial} entry @param {number | null} region
 */
export function homeShare(entry, region) {
  if (region === null) return 0;
  if (entry.full.includes(region)) return FULL_SHARE;
  return entry.half.includes(region) ? HALF_SHARE : 0;
}

// DFU's plant templates of the herbs whose rarest patches grow only in their homes
const GOLDEN_POPPY = 25;
const WHITE_POPPY = 26;
const WHITE_ROSE = 22;
const BLACK_POPPY = 24;
const GINKGO_LEAVES = 27;
/**
 * @typedef {{ herb: number, climates: readonly number[], homes: readonly number[] }} HerbHome
 * @param {number} herb @param {number[]} climates @param {number[]} homes @returns {HerbHome}
 */
const herbHome = (herb, climates, homes) => Object.freeze({ herb, climates: Object.freeze(climates), homes: Object.freeze(homes) });
/** Each tier 3 herb's homes and the climates it grows on there: in the Bay by Daggerfall's northern and southern plant
 *  lists, past it in the herb-rich provinces. */
export const HERB_HOMES = Object.freeze([
  herbHome(GOLDEN_POPPY, [CLIMATES.Woodlands, CLIMATES.Subtropical, ...DESERTS], [...KINGDOMS.daggerfall.regions, ...KINGDOMS.wayrest.regions, SUMURSET_ISLE, ELSWEYR]),
  herbHome(WHITE_POPPY, [CLIMATES.Woodlands, CLIMATES.Mountain], [...KINGDOMS.sentinel.regions, HAMMERFELL]),
  herbHome(WHITE_ROSE, [CLIMATES.MountainWoods, CLIMATES.Rainforest], [LAINLYN, TOTAMBU, SATAKALAAM, KOZANSET, MOURNOTH, MORROWIND, VALENWOOD]),
  herbHome(BLACK_POPPY, [CLIMATES.Swamp], [TIGONUS, BLACK_MARSH]),
  herbHome(GINKGO_LEAVES, [CLIMATES.HauntedWoodlands], [YKALON, PHRYGIAS, HIGH_ROCK]),
]);

/**
 * One resource a region holds, at the chance a node of its kind on its climates rolls it: a raw material, or a herb.
 * @typedef {{ kind: 'vein' | 'tree', material: string, tier: number, chance: number, climates: readonly number[] }} MaterialResource
 * @typedef {{ kind: 'herb', herb: number, chance: number, climates: readonly number[] }} HerbResource
 * @typedef {MaterialResource | HerbResource} RegionalResource
 * @typedef {{ region: number, resources: readonly RegionalResource[] }} RegionHome
 */

/** @param {string} material @param {'vein' | 'tree'} kind @param {number} chance @param {number[]} climates @returns {MaterialResource} */
const materialResource = (material, kind, chance, climates) =>
  Object.freeze({ kind, material, tier: minedMaterial(material)?.tier ?? 0, chance, climates: Object.freeze(climates) });
/** @param {number} herb @param {number} chance @param {number[]} climates @returns {HerbResource} */
const herbResource = (herb, chance, climates) => Object.freeze({ kind: /** @type {'herb'} */ ('herb'), herb, chance, climates: Object.freeze(climates) });
/** @param {number} region @param {RegionalResource[]} resources @returns {RegionHome} */
const regionHome = (region, resources) => Object.freeze({ region, resources: Object.freeze(resources) });

/** Each region's resources in the code's own tables: its materials, highest tier first, at their shares, then its herbs. */
function homesOfTheCode() {
  const regions = [];
  for (const region of EVERY_REGION) {
    const resources = [];
    for (const entry of REGIONAL_MATERIALS) {
      const share = homeShare(entry, region);
      if (share > 0) resources.push(materialResource(entry.material, entry.kind, REGIONAL_TIER_CHANCE[entry.tier] * share, [...entry.climates]));
    }
    for (const home of HERB_HOMES) if (home.homes.includes(region)) resources.push(herbResource(home.herb, HOME_HERB_CHANCE, [...home.climates]));
    if (resources.length) regions.push(regionHome(region, resources));
  }
  return Object.freeze(regions);
}

/**
 * A whole set of gathering tables: a Surveyor's raise, each region that holds a resource, in map order, and each
 * climate's common tables (commonNodes.js).
 * @typedef {{ surveyor: number, regions: readonly RegionHome[], common: import('./commonNodes.js').CommonTables }} RegionalTables
 */
/** The code's own tables, which every roll draws by until staff save tables of their own. @type {RegionalTables} */
export const REGIONAL_DEFAULTS = Object.freeze({ surveyor: SURVEYOR_REGIONAL_MULT, regions: homesOfTheCode(), common: COMMON_DEFAULTS });

/** The resources `region` holds in `tables`, or none. @param {number | null} region @param {RegionalTables} tables */
const resourcesOf = (region, tables) => (region === null ? [] : (tables.regions.find((home) => home.region === region)?.resources ?? []));

/**
 * The resources of `kind` that `region` holds on `climate` at a chance above nothing, each with its index in the
 * region's list: the node's own roll for it.
 * @param {'vein' | 'tree' | 'herb'} kind @param {number} climate @param {number | null} region @param {RegionalTables} tables
 * @returns {Array<{ resource: RegionalResource, index: number }>}
 */
function heldOn(kind, climate, region, tables) {
  /** @type {Array<{ resource: RegionalResource, index: number }>} */
  const held = [];
  resourcesOf(region, tables).forEach((resource, index) => {
    if (resource.kind === kind && resource.chance > 0 && resource.climates.includes(climate)) held.push({ resource, index });
  });
  return held;
}

/**
 * The regional materials a node of `kind` on ground of `climate` and `region` rolls before its base table, highest tier
 * first, each with its chance and its own roll's index.
 * @param {'vein' | 'tree'} kind @param {number} climate @param {number | null} region
 * @param {boolean} [surveyed] a Surveyor's own vein: every chance the tables' `surveyor` times
 * @param {RegionalTables} [tables] the tables the roll draws by
 * @returns {Array<{ material: string, tier: number, chance: number, index: number }>}
 */
export function regionalDraws(kind, climate, region, surveyed = false, tables = REGIONAL_DEFAULTS) {
  const raise = surveyed ? tables.surveyor : 1;
  return heldOn(kind, climate, region, tables)
    .map(({ resource, index }) => {
      const { material, tier, chance } = /** @type {MaterialResource} */ (resource);
      return { material, tier, chance: chance * raise, index };
    })
    .sort((first, second) => second.tier - first.tier);
}

/**
 * The ores `region` is a main source of, highest tier first: those it holds at their tier's chance at a main source or
 * more (REGIONAL_TIER_CHANCE).
 * @param {number | null} region @param {RegionalTables} [tables]
 */
export function mainSourceOres(region, tables = REGIONAL_DEFAULTS) {
  const ores = /** @type {MaterialResource[]} */ (resourcesOf(region, tables).filter((resource) => resource.kind === 'vein'));
  return ores
    .filter((ore) => ore.chance >= (REGIONAL_TIER_CHANCE[ore.tier] ?? Infinity))
    .sort((first, second) => second.tier - first.tier)
    .map((ore) => ore.material);
}

/**
 * The home herbs a patch of `climate` in `region` rolls before its base tiers, each with its chance and its own roll's
 * index.
 * @param {number} climate @param {number | null} region @param {RegionalTables} [tables]
 * @returns {Array<{ herb: number, chance: number, index: number }>}
 */
export const homeHerbDraws = (climate, region, tables = REGIONAL_DEFAULTS) =>
  heldOn('herb', climate, region, tables).map(({ resource, index }) => ({ herb: /** @type {HerbResource} */ (resource).herb, chance: resource.chance, index }));

/** The tier 3 herbs a patch of `climate` in `region` can grow. @param {number} climate @param {number | null} region @param {RegionalTables} [tables] */
export const homeHerbs = (climate, region, tables = REGIONAL_DEFAULTS) => homeHerbDraws(climate, region, tables).map((draw) => draw.herb);

/** The tiers the regional layer rolls: the rarest three. */
const REGIONAL_TIERS = Object.freeze([4, 5, 6]);
/** The most a Surveyor's own veins may raise the regional chances. */
export const SURVEYOR_MULT_MOST = 4;
const CLIMATE_IDS = Object.freeze(Object.values(CLIMATES));

/** Whether `list` is an array of distinct members that each pass `ok`: as many at most as `ok` passes.
 *  @param {unknown} list @param {(member: any) => boolean} ok */
const distinctList = (list, ok) => Array.isArray(list) && list.every(ok) && new Set(list).size === list.length;
const regionIdOk = (/** @type {any} */ region) => Number.isInteger(region) && region >= 0 && region < REGION_NAMES.length;
const climateIdOk = (/** @type {any} */ climate) => CLIMATE_IDS.includes(climate);
const chanceOk = (/** @type {any} */ chance) => typeof chance === 'number' && chance >= 0 && chance <= 1;
const climatesOk = (/** @type {unknown} */ list) => distinctList(list, climateIdOk);

/**
 * A saved resource as the tables hold it, or null where its chance or climates are out of bounds, its herb is no plant,
 * or its material is no raw tier 4-6 ore, metal or log of its kind.
 * @param {any} saved @returns {RegionalResource | null}
 */
function savedResource(saved) {
  if (!chanceOk(saved?.chance) || !climatesOk(saved.climates)) return null;
  if (saved.kind === 'herb') return PLANTS.has(saved.herb) ? herbResource(saved.herb, saved.chance, [...saved.climates]) : null;
  const mined = typeof saved.material === 'string' ? minedMaterial(saved.material) : null;
  if (!mined || !REGIONAL_TIERS.includes(mined.tier) || !isRawOf(saved.kind, saved.material)) return null;
  return materialResource(saved.material, saved.kind, saved.chance, [...saved.climates]);
}

/** What names a resource in its region: its material, or its plant. @param {RegionalResource} resource */
const resourceKey = (resource) => (resource.kind === 'herb' ? `plant ${resource.herb}` : resource.material);

/** A saved region as the tables hold it, or null where it is no region of the map, or names a resource twice or one out
 *  of bounds. @param {any} saved @returns {RegionHome | null} */
function savedRegion(saved) {
  if (!regionIdOk(saved?.region) || !Array.isArray(saved.resources)) return null;
  const resources = saved.resources.map(savedResource);
  if (resources.includes(null) || new Set(resources.map(resourceKey)).size !== resources.length) return null;
  return regionHome(saved.region, resources);
}

/**
 * Tables as staff saved them, in REGIONAL_DEFAULTS' shape (a material's tier read off the material), checked and frozen:
 * the regions in map order, a region with nothing left out, and the code's own common tables where none were saved.
 * Null where any part is out of bounds: a Surveyor's raise outside 1 to SURVEYOR_MULT_MOST, a region twice or past the
 * map's, a resource out of bounds (savedResource) or twice in its region, or common tables out of bounds
 * (commonNodes.js commonTablesOf).
 * @param {unknown} raw @returns {RegionalTables | null}
 */
export function regionalTablesOf(raw) {
  const saved = /** @type {any} */ (raw);
  if (!saved || typeof saved !== 'object' || typeof saved.surveyor !== 'number' || !(saved.surveyor >= 1 && saved.surveyor <= SURVEYOR_MULT_MOST)) return null;
  if (!Array.isArray(saved.regions)) return null;
  const regions = saved.regions.map(savedRegion);
  if (regions.includes(null) || new Set(regions.map((home) => home.region)).size !== regions.length) return null;
  const common = saved.common === undefined ? COMMON_DEFAULTS : commonTablesOf(saved.common);
  if (!common) return null;
  const held = /** @type {RegionHome[]} */ (regions).filter((home) => home.resources.length > 0).sort((first, second) => first.region - second.region);
  return Object.freeze({ surveyor: saved.surveyor, regions: Object.freeze(held), common });
}
