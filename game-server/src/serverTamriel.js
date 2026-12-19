// @ts-check
// The continent past the Bay as the page lays it at boot (scenes/world.js): the lore land seamed to the Bay
// (world/tamriel/loreTrace.js) and installed for this thread with its fit, so a region, a climate or the open zone past
// the Bay reads as the page's. Both read the Bay's files as they came, so both make the same trace. A thread whose
// folder lacks the Bay's files installs nothing, and builds nothing past the Bay.
import { preloadLoreTrace, bayOfReads } from '../../src/world/tamriel/loreTrace.js';
import { setTamrielTrace } from '../../src/world/tamriel/tamrielLand.js';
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
    const woods = new WoodsFile();
    woods.load(files.bytes('WOODS.WLD'));
    const heightAt = (x, y) => woods.getHeightMapValue(x, y);
    const bay = bayOfReads({
      landAt: (x, y) => !isWaterPixel(files.maps.getClimateIndex(x, y), heightAt(x, y)),
      heightAt,
      regionAt: (x, y) => files.maps.getRegionIndexAt(x, y),
    });
    const { trace, fit } = await preloadLoreTrace(bay);
    setTamrielTrace(trace);
    setTamrielFit(fit);
    installed = true;
    return true;
  })().catch((e) => {
    // said once: the thread builds nothing past the Bay from here on, and a fault here looks like a folder without the files
    console.warn('[tamriel] the continent did not install on this thread; nothing past the Bay is built:', e?.message ?? e);
    return false;
  });
  return ready;
}

/** Whether this thread's continent stands (tamrielReady). */
export const tamrielInstalled = () => installed;
