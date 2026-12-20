// @ts-check
// Where each ingredient is at home, for the sources that read place: an Alchemist's stock and a dungeon's finds. A
// herb's homes are its land's (herbLands.js). Every other ingredient's are its lore homes, below, and one not listed is
// at home everywhere. A Bay region is at home for the Bay's own and for its side's province, as a herb patch reads it
// (regionalNodes.js). Pure: data and lookups, both ends.
import { REGION_NAMES, REGION_RACES, theatreOfRegion } from '../formats/mapsTables.js';
import { BAY_LAND, EVERYWHERE, herbLandOf } from './herbLands.js';

// The provinces by their theatre (formats/mapsTables.js regionOfTheatre)
const [HR, HF, SK, MO, SU, VW, EL, BM, CY] = [1, 2, 3, 4, 5, 6, 7, 8, 9];

/**
 * The ingredients that are no herb and are at home in some lands alone, by template: their provinces and the Bay's
 * own. Gems 0-7, Daggerfall's creature parts, misc and metal ingredients, the game's hides and ores, and Morrowind's.
 * @type {ReadonlyMap<number, readonly (number | string)[]>}
 */
export const PART_HOMES = new Map(
  /** @type {Array<[number, (number | string)[]]>} */ ([
    [0, [MO, SK]],
    [1, [MO, SK]],
    [2, [HF]],
    [3, [MO, SK, HF]],
    [4, [VW]],
    [5, [SK]],
    [6, [MO, SK, SU]],
    [7, [SK, HR, VW]],
    [33, [HR]],
    [34, [BAY_LAND]],
    [35, [HF, HR, SK]],
    [36, [HF, HR]],
    [37, [CY]],
    [41, [HR]],
    [42, [SK, CY]],
    [43, [BM, HF, EL]],
    [44, [BAY_LAND]],
    [46, [SK, EL]],
    [47, [HF, EL]],
    [48, [HF]],
    [49, [HF, EL, BM]],
    [50, [SK, HR]],
    [51, [VW]],
    [52, [SU, EL, HR, HF]],
    [54, [CY, HR]],
    [55, [CY, HR]],
    [61, [HR, SK, VW]],
    [65, [SK]],
    [69, [SK, MO]],
    [76, [SK, HR]],
    [77, [MO, HR, SU]],
    [613, [MO]],
    [614, [MO, SK]],
    [657, [SK, HR]],
    [662, [HR, HF]],
    [681, [SK, HR]],
    [682, [SK, HR]],
    [723, [BAY_LAND, MO, CY]],
    [730, [HF, SK, MO]],
    [732, [SK]],
    [733, [SU]],
    [734, [SK]],
    [809, [HR]],
  ]).map(([template, homes]) => [template, Object.freeze(homes)]),
);
const AT_HOME_EVERYWHERE = Object.freeze([EVERYWHERE]);

/** An ingredient's homes: its herb land's, its row above, or everywhere. @param {number} template */
export const ingredientHomes = (template) => herbLandOf(template)?.homes ?? PART_HOMES.get(template) ?? AT_HOME_EVERYWHERE;

/**
 * The lands `region` stands in: its province's theatre, or a Bay region's side and the Bay. None for no region.
 * @param {number | null} region @returns {readonly (number | string)[]}
 */
export function landsOfRegion(region) {
  if (!Number.isInteger(region) || /** @type {number} */ (region) < 0 || /** @type {number} */ (region) >= REGION_NAMES.length) return [];
  const theatre = theatreOfRegion(/** @type {number} */ (region));
  if (theatre !== 0) return theatre > 0 ? [theatre] : [];
  return [REGION_RACES[/** @type {number} */ (region)] === 1 ? HF : HR, BAY_LAND];
}

/**
 * Whether `template` is at home in `region`: an everywhere ingredient anywhere, the rest in their lands alone. On
 * ground of no region only an everywhere ingredient is.
 * @param {number} template @param {number | null} region
 */
export function atHome(template, region) {
  const homes = ingredientHomes(template);
  if (homes.includes(EVERYWHERE)) return true;
  return landsOfRegion(region).some((land) => homes.includes(land));
}
