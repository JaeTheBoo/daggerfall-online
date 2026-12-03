// @ts-check
// The sea's waters on the judge's maps (systems/naval/seaWaters.js): Travel Options' ports at their map pixels, the
// list the page's director measures the deep from (scenes/world.js navalPortPx), and a pixel's water off the files' own
// climates and heights, before the coasts are dilated (ui/overworldModel.js isWaterPixel). Read once.
import { buildMapDict } from '../../src/systems/map/mapDirectory.js';
import { getPixelFromPixelID } from '../../src/formats/mapsFile.js';
import { PORT_LOCATION_IDS } from '../../src/systems/travel/travelPorts.js';
import { WoodsFile } from '../../src/formats/woodsFile.js';
import { PAK_WIDTH } from '../../src/formats/pakFile.js';
import { isWaterPixel } from '../../src/ui/overworldModel.js';
import { inBay } from '../../src/world/tamriel/tamrielFrame.js';
import { setSeaWaters } from '../../src/systems/naval/seaWaters.js';

/**
 * The ports' pixels and the water of a Bay pixel on `files`' maps, its WOODS.WLD read from `bytes`.
 * @param {{ maps: any, bytes: (name: string) => Uint8Array }} files
 */
export function seaWatersOf({ maps, bytes }) {
  const dict = buildMapDict(maps);
  const ports = [...new Set(PORT_LOCATION_IDS)]
    .map((id) => dict.get(id & 0x000fffff))
    .filter(Boolean)
    .map((s) => getPixelFromPixelID(s.id));
  const woods = new WoodsFile();
  woods.load(bytes('WOODS.WLD'));
  const pak = maps.climatePak;
  const own = pak?.undilated ?? pak?.buffer ?? null;
  // BAY-OWN: CLIMATE.PAK's row, a column of padding first
  const climate = (/** @type {number} */ x, /** @type {number} */ y) => own?.[y * PAK_WIDTH + x + 1];
  const water = (/** @type {number} */ x, /** @type {number} */ y) => inBay(x, y) && isWaterPixel(climate(x, y), woods.getHeightMapValue(x, y));
  return { ports, water };
}

/** The judge's waters set from `files`. @param {{ maps: any, bytes: (name: string) => Uint8Array }} files */
export const seaWatersSetup = (files) => setSeaWaters(seaWatersOf(files));
