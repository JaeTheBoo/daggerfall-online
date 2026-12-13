// @ts-check
// The regional layer of the gathering nodes: the rare ores and woods each region is home to, and the herbs that grow at
// their rarest only in their homes. A node on ground the game server has read rolls its region's rare materials first,
// highest tier first, each at its own chance; a node that misses takes its climate's base table (nodeLaw.js). A main
// source holds a material at the full chance and a lesser one at half, as Elder Scrolls lore places each material.
// These are the code's own tables. Staff may save others, and a roll draws by the version in force (regionalVersions.js).
// Pure: tables in, answers out. Both ends read it through nodeLaw.js.
import { CLIMATES, BAY_REGION_COUNT, REGION_NAMES, regionOfTheatre } from '../formats/mapsTables.js';
import { KINGDOMS } from './kingdomLaw.js';
import { minedMaterial, PLANT_GROUP_TEMPLATES } from './professionLaw.js';

/** The share of a material's chance a home holds: a main source the whole chance, a lesser source half of it. */
export const FULL_SHARE = 1;
export const HALF_SHARE = 0.5;
/** The chance a node of a main source is the material, by the material's tier: each tier up halves it. */
export const REGIONAL_TIER_CHANCE = Object.freeze({ 4: 1 / 10, 5: 1 / 20, 6: 1 / 40 });
/** A Surveyor finds the regional ores in their own veins this many times as often. */
export const SURVEYOR_REGIONAL_MULT = 2;
/** The chance a herb patch in a tier 3 herb's home grows that herb. */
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

/** Every regional material, in the order a node rolls them: highest tier first. */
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
 * The share of its chance a material holds in `region`: FULL_SHARE at a main source, HALF_SHARE at a lesser one, 0
 * elsewhere.
 * @param {RegionalMaterial} entry @param {number | null} region
 */
export function homeShare(entry, region) {
  if (region === null) return 0;
  if (entry.full.includes(region)) return FULL_SHARE;
  return entry.half.includes(region) ? HALF_SHARE : 0;
}

/**
 * The regional materials a node of `kind` on ground of `climate` and `region` rolls before its base table, in their
 * roll order, each with its chance and its index in the tables' materials (the node's roll for it).
 * @param {'vein' | 'tree'} kind @param {number} climate @param {number | null} region
 * @param {boolean} [surveyed] a Surveyor's own vein: every chance the tables' `surveyor` times
 * @param {RegionalTables} [tables] the tables the roll draws by
 * @returns {Array<{ material: string, tier: number, chance: number, index: number }>}
 */
export function regionalDraws(kind, climate, region, surveyed = false, tables = REGIONAL_DEFAULTS) {
  const draws = [];
  tables.materials.forEach((entry, index) => {
    const share = entry.kind === kind && entry.climates.includes(climate) ? homeShare(entry, region) : 0;
    if (share === 0) return;
    const chance = (tables.chances[entry.tier] ?? 0) * share * (surveyed ? tables.surveyor : 1);
    draws.push({ material: entry.material, tier: entry.tier, chance, index });
  });
  return draws;
}

/** The ores `region` is a main source of, highest tier first. @param {number | null} region @param {RegionalTables} [tables] */
export const mainSourceOres = (region, tables = REGIONAL_DEFAULTS) =>
  tables.materials.filter((entry) => entry.kind === 'vein' && homeShare(entry, region) === FULL_SHARE).map((entry) => entry.material);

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
 * The tier 3 herbs a patch of `climate` in `region` can grow: those whose home it is.
 * @param {number} climate @param {number | null} region @param {RegionalTables} [tables]
 */
export const homeHerbs = (climate, region, tables = REGIONAL_DEFAULTS) =>
  region === null ? [] : tables.herbs.filter((home) => home.climates.includes(climate) && home.homes.includes(region)).map((home) => home.herb);

/**
 * A whole set of regional tables: each tier's chance at a main source, a Surveyor's raise, a home herb's chance, and
 * the materials and herbs with their homes.
 * @typedef {{ chances: Readonly<Record<number, number>>, surveyor: number, herbChance: number, materials: readonly RegionalMaterial[], herbs: readonly HerbHome[] }} RegionalTables
 */
/** The code's own tables, which every roll draws by until staff save tables of their own. @type {RegionalTables} */
export const REGIONAL_DEFAULTS = Object.freeze({
  chances: REGIONAL_TIER_CHANCE,
  surveyor: SURVEYOR_REGIONAL_MULT,
  herbChance: HOME_HERB_CHANCE,
  materials: REGIONAL_MATERIALS,
  herbs: HERB_HOMES,
});

/** The tiers the regional layer rolls: the rarest three. */
const REGIONAL_TIERS = Object.freeze([4, 5, 6]);
/** The most a Surveyor's own veins may raise the regional chances. */
export const SURVEYOR_MULT_MOST = 4;
/** What a node of each kind gives: the raw ore, metal or log, never an ingot, a plank or a find. */
const RAW_OF_KIND = Object.freeze({ vein: /^(ore|metal):/, tree: /^log:/ });
const CLIMATE_IDS = Object.freeze(Object.values(CLIMATES));
const PLANTS = new Set([...PLANT_GROUP_TEMPLATES.p1, ...PLANT_GROUP_TEMPLATES.p2]);

/** Whether `list` is an array of distinct members that each pass `ok`: as many at most as `ok` passes.
 *  @param {unknown} list @param {(member: any) => boolean} ok */
const distinctList = (list, ok) => Array.isArray(list) && list.every(ok) && new Set(list).size === list.length;
const regionIdOk = (/** @type {any} */ region) => Number.isInteger(region) && region >= 0 && region < REGION_NAMES.length;
const climateIdOk = (/** @type {any} */ climate) => CLIMATE_IDS.includes(climate);
const chanceOk = (/** @type {any} */ chance) => typeof chance === 'number' && chance >= 0 && chance <= 1;
const regionsOk = (/** @type {unknown} */ list) => distinctList(list, regionIdOk);
const climatesOk = (/** @type {unknown} */ list) => distinctList(list, climateIdOk);

/** A saved material as the tables' entry, or null where it is no raw tier 4-6 ore, metal or log of its kind.
 *  @param {any} saved */
function savedMaterial(saved) {
  const mined = typeof saved?.material === 'string' ? minedMaterial(saved.material) : null;
  const raw = Object.hasOwn(RAW_OF_KIND, saved?.kind) && RAW_OF_KIND[/** @type {'vein' | 'tree'} */ (saved.kind)].test(saved.material);
  if (!mined || !REGIONAL_TIERS.includes(mined.tier) || !raw) return null;
  if (!climatesOk(saved.climates) || !regionsOk(saved.full) || !regionsOk(saved.half)) return null;
  return regional(saved.material, saved.kind, [...saved.climates], { full: [...saved.full], half: [...saved.half] });
}

/** A saved herb's homes as the tables' entry, or null where the herb is no plant. @param {any} saved */
const savedHerb = (saved) =>
  PLANTS.has(saved?.herb) && climatesOk(saved.climates) && regionsOk(saved.homes) ? herbHome(saved.herb, [...saved.climates], [...saved.homes]) : null;

/**
 * Tables as staff saved them, in REGIONAL_DEFAULTS' shape (a material's tier is read off the material), checked and
 * frozen. Null where any part is out of bounds: a chance outside 0 to 1, a Surveyor's raise outside 1 to
 * SURVEYOR_MULT_MOST, a material or herb named twice, a climate or region the map does not hold, a herb that is no
 * plant, or a material that is no raw tier 4-6 ore, metal or log of its kind.
 * @param {unknown} raw @returns {RegionalTables | null}
 */
export function regionalTablesOf(raw) {
  const saved = /** @type {any} */ (raw);
  if (!saved || typeof saved !== 'object' || !REGIONAL_TIERS.every((tier) => chanceOk(saved.chances?.[tier]))) return null;
  if (typeof saved.surveyor !== 'number' || !(saved.surveyor >= 1 && saved.surveyor <= SURVEYOR_MULT_MOST) || !chanceOk(saved.herbChance)) return null;
  if (!Array.isArray(saved.materials) || !Array.isArray(saved.herbs)) return null;
  const materials = saved.materials.map(savedMaterial);
  const herbs = saved.herbs.map(savedHerb);
  if (materials.includes(null) || herbs.includes(null)) return null;
  if (new Set(materials.map((entry) => entry.material)).size !== materials.length) return null;
  if (new Set(herbs.map((home) => home.herb)).size !== herbs.length) return null;
  return Object.freeze({
    chances: Object.freeze(Object.fromEntries(REGIONAL_TIERS.map((tier) => [tier, saved.chances[tier]]))),
    surveyor: saved.surveyor,
    herbChance: saved.herbChance,
    materials: Object.freeze(materials),
    herbs: Object.freeze(herbs),
  });
}
