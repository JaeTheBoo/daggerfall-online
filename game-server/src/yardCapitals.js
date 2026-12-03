// @ts-check
// The three crowns' capitals on the judge's maps, as the page finds them (scenes/world.js navalCapitals): a port's
// crown is the nearest capital's (navalShips.js crownOf), and the exchange's goods and prices follow it
// (systems/yardActs.js). Read once from the game's files the judge loads.
import { longitudeLatitudeToMapPixel, REGION_NAMES } from '../../src/formats/mapsFile.js';
import { CROWNS } from '../../src/systems/naval/navalShips.js';
import { setYardCapitals } from '../../src/systems/yardActs.js';

/** The capitals' map pixels on `maps`, each `{ region, x, y }`; one the files do not name is left out. @param {any} maps */
export function yardCapitalsOf(maps) {
  return CROWNS.flatMap((c) => {
    try {
      const loc = maps.getLocationByName(REGION_NAMES[c.region], c.name);
      if (!loc?.mapTableData) return [];
      const p = longitudeLatitudeToMapPixel(loc.mapTableData.longitude, loc.mapTableData.latitude);
      return [{ region: c.region, x: p.x, y: p.y }];
    } catch {
      return [];
    }
  });
}

/** The judge's exchange told the capitals. @param {any} maps */
export const yardCapitalsSetup = (maps) => setYardCapitals(yardCapitalsOf(maps));
