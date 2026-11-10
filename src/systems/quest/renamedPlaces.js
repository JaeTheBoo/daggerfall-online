// @ts-check
// A PLACE'S NAME IN A SAVE. A quest's site keeps the name its place had when the quest drew it, and the world finds a
// place by that name: a reveal throws on a name it cannot find, and the quest is dropped. A place the game has named
// again is read back under the name it has now.

/** By region index, the name a save may hold and the place's name now. */
const RENAMED_PLACES = new Map([[16, new Map([['Northrock Fort', 'Grayhold']])]]);

/** The site with its place's name now, or the site itself where the place keeps its name. Pure. */
export function renamedSite(site) {
  const now = typeof site?.locationName === 'string' ? RENAMED_PLACES.get(site.regionIndex)?.get(site.locationName) : undefined;
  return now ? { ...site, locationName: now } : site;
}
