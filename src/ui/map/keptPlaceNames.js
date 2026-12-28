// @ts-check
// The Bay's place names, kept a region once it is read. MapsFile holds one region in memory, so a map that names every
// place it marks read and parsed them all again each time its marks were made.
// BAY-OWN: MAPS.BSA's own regions, by their own indexes

/** Each maps file's names, by region. @type {WeakMap<object, string[][]>} */
const _namesByMaps = new WeakMap();

/**
 * A place's name off its region's record, or '' where it has none. A region gains places at its end alone, so an index
 * past the kept names has the region read again.
 * @param {any} maps the maps file @param {number} regionIndex @param {number} mapIndex
 * @returns {string}
 */
export function keptPlaceName(maps, regionIndex, mapIndex) {
  if (!maps?.getRegion) return '';
  let regions = _namesByMaps.get(maps);
  if (!regions) _namesByMaps.set(maps, (regions = []));
  if (!(mapIndex < regions[regionIndex]?.length)) regions[regionIndex] = maps.getRegion(regionIndex)?.mapNames ?? [];
  return regions[regionIndex][mapIndex] ?? '';
}
