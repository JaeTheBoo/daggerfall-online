// @ts-check
// The continent past the Bay as the page lays it at boot (scenes/world.js): the game's picture of Tamriel traced
// (ui/tamrielTrace.js preloadTamrielTrace), the Bay fitted on it (world/tamriel/tamrielLand.js fitBayToPicture) and
// both installed for this thread, so a region, a climate or the open zone past the Bay reads as the page's. The page
// reads the fit's land off its composed maps; the coasts' dilation leaves the freeware's fit as it is, so the files'
// own climate is read here. A thread whose folder lacks the picture installs nothing, and builds nothing past the Bay.
import { DFPalette } from '../../src/formats/dfPalette.js';
import { preloadTamrielTrace } from '../../src/ui/tamrielTrace.js';
import { fitBayToPicture, setTamrielTrace } from '../../src/world/tamriel/tamrielLand.js';
import { setTamrielFit } from '../../src/world/tamriel/tamrielFrame.js';
import { WoodsFile } from '../../src/formats/woodsFile.js';
import { isWaterPixel } from '../../src/ui/overworldModel.js';

/** @type {Promise<boolean> | null} */
let ready = null;
let installed = false;

/**
 * The continent installed for this thread from the game's files, once: true when it stands, false when the folder
 * cannot give it. @param {{ maps: any, bytes: (name: string) => Uint8Array }} files
 */
export function tamrielReady(files) {
  ready ??= (async () => {
    const palette = new DFPalette();
    palette.load(files.bytes('ART_PAL.COL'), 'ART_PAL.COL');
    const trace = await preloadTamrielTrace({ fetchBytes: async (name) => files.bytes(name), palette });
    if (!trace) return false;
    const woods = new WoodsFile();
    woods.load(files.bytes('WOODS.WLD'));
    const fit = fitBayToPicture({ bayLand: (x, y) => !isWaterPixel(files.maps.getClimateIndex(x, y), woods.getHeightMapValue(x, y)), trace });
    if (!fit) return false;
    setTamrielTrace(trace);
    setTamrielFit({ ox: fit.ox * fit.ppu, oy: fit.oy * fit.ppu, ppu: fit.ppu });
    installed = true;
    return true;
  })().catch(() => false);
  return ready;
}

/** Whether this thread's continent stands (tamrielReady). */
export const tamrielInstalled = () => installed;
