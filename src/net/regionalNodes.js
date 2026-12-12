// @ts-check
// The regional layer of the gathering nodes: the rare ores and woods each region is home to, and the herbs that grow at
// their rarest only in their homes. A node on ground the game server has read rolls its region's rare materials first,
// highest tier first, each at its own chance; a node that misses takes its climate's base table (nodeLaw.js). A main
// source holds a material at the full chance and a lesser one at half, as Elder Scrolls lore places each material.
//
// Pure: tables in, answers out. Both ends read it through nodeLaw.js.
import { CLIMATES, BAY_REGION_COUNT, REGION_NAMES, regionOfTheatre } from '../formats/mapsTables.js';
import { KINGDOMS } from './kingdomLaw.js';
import { minedMaterial } from './professionLaw.js';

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
 * roll order, each with its chance and its index in REGIONAL_MATERIALS (the node's roll for it).
 * @param {'vein' | 'tree'} kind @param {number} climate @param {number | null} region
 * @param {boolean} [surveyed] a Surveyor's own vein: every chance SURVEYOR_REGIONAL_MULT times
 * @returns {Array<{ material: string, tier: number, chance: number, index: number }>}
 */
export function regionalDraws(kind, climate, region, surveyed = false) {
  const draws = [];
  REGIONAL_MATERIALS.forEach((entry, index) => {
    const share = entry.kind === kind && entry.climates.includes(climate) ? homeShare(entry, region) : 0;
    if (share === 0) return;
    const chance = (REGIONAL_TIER_CHANCE[/** @type {4 | 5 | 6} */ (entry.tier)] ?? 0) * share * (surveyed ? SURVEYOR_REGIONAL_MULT : 1);
    draws.push({ material: entry.material, tier: entry.tier, chance, index });
  });
  return draws;
}

/** The ores `region` is a main source of, highest tier first. @param {number | null} region */
export const mainSourceOres = (region) =>
  REGIONAL_MATERIALS.filter((entry) => entry.kind === 'vein' && homeShare(entry, region) === FULL_SHARE).map((entry) => entry.material);

// DFU's plant templates of the herbs whose rarest patches grow only in their homes
const GOLDEN_POPPY = 25;
const WHITE_POPPY = 26;
const WHITE_ROSE = 22;
const BLACK_POPPY = 24;
const GINKGO_LEAVES = 27;
/** @param {number} herb @param {number[]} climates @param {number[]} homes */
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
/** The tier 3 herbs a patch of `climate` in `region` can grow: those whose home it is. @param {number} climate @param {number | null} region */
export const homeHerbs = (climate, region) =>
  region === null ? [] : HERB_HOMES.filter((home) => home.climates.includes(climate) && home.homes.includes(region)).map((home) => home.herb);
