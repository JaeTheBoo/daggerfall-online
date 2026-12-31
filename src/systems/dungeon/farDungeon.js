// @ts-check
// How far from a city a dungeon stands, as a grade: 0 near one, then 1 to FAR_GRADE_MAX. The farther a dungeon, the
// harder its foes for a strong character (characters/farFoes.js). The grade is the place's alone, so its sign reads the
// same for every player. Online only. Not a DFU member: DFU's dungeons are as hard in every place.
import { longitudeLatitudeToMapPixel } from '../../formats/mapsFile.js';
import { cityDistanceAt } from '../../world/cityDistance.js';
import { inBay } from '../../world/tamriel/tamrielFrame.js';
import { isMainStoryDungeon } from '../../world/dungeon/dungeonTextures.js';

/**
 * The distance to the nearest city that each grade starts at, in map pixels, the first grade first. The Bay has a city
 * every few pixels and the lands past it have few, so each ground has its own: about a quarter of the Bay's dungeons
 * are graded, and just over half of those past it.
 */
export const FAR_GRADE_PIXELS = Object.freeze({
  bay: Object.freeze([20, 30, 40]),
  pastTheBay: Object.freeze([100, 150, 200]),
});
/** The farthest grade. */
export const FAR_GRADE_MAX = FAR_GRADE_PIXELS.bay.length;

/**
 * Whether a dungeon sets its own difficulty, whatever its distance: a main quest's, an Abyss Dungeon, a hall of
 * Cyrodiil's tiers, a capital's castle, an isle's, the arena's undercroft, a made place on no map (its map id is 0),
 * and an Ocean Hole's abyss, which is a real dungeon's copy and still names that dungeon's place on the map.
 * @param {any} location
 */
export const setsItsOwn = (location) =>
  !location.mapTableData.mapId ||
  isMainStoryDungeon(location.mapTableData.mapId) ||
  location.superTier === true ||
  location.wildRing > 0 ||
  !!(location.wildHall || location.capital || location.ether || location.arenaUndercroft || location.oceanHole);

/**
 * The far grade of a dungeon's location, 0 to FAR_GRADE_MAX: 0 near a city, in a place with no dungeon or no place on
 * the map, and in one that sets its own difficulty.
 * @param {any} location a location as the world builds it
 * @returns {number}
 */
export function dungeonFarGrade(location) {
  const { longitude, latitude } = location?.mapTableData ?? {};
  if (!location?.hasDungeon || !Number.isFinite(longitude) || !Number.isFinite(latitude) || setsItsOwn(location))
    return 0;
  const { x, y } = longitudeLatitudeToMapPixel(longitude, latitude);
  const distance = cityDistanceAt(x, y);
  if (distance === null) return 0;
  const starts = inBay(x, y) ? FAR_GRADE_PIXELS.bay : FAR_GRADE_PIXELS.pastTheBay;
  return starts.filter((start) => distance >= start).length;
}
