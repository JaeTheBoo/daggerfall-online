// The lore land as the game boots it, for the tests that read the player's own Bay: MAPS.BSA, CLIMATE.PAK, POLITIC.PAK
// and WOODS.WLD out of ARENA2_PATH, read as the game server reads them (game-server/src/serverTamriel.js), and the lore
// trace built over them once a process. installLoreWorld puts the trace and its fit in place for the test.
import { readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { MapsFile } from '../src/formats/mapsFile.js';
import { WoodsFile } from '../src/formats/woodsFile.js';
import { isWaterPixel } from '../src/ui/overworldModel.js';
import { bayOfReads, preloadLoreTrace } from '../src/world/tamriel/loreTrace.js';
import { setTamrielTrace } from '../src/world/tamriel/tamrielLand.js';
import { setTamrielFit } from '../src/world/tamriel/tamrielFrame.js';

export const ARENA2 = process.env.ARENA2_PATH ?? '';
export const HAVE_ARENA2 = !!ARENA2 && existsSync(join(ARENA2, 'MAPS.BSA'));
/** The reason a test that needs the data is skipped without it. */
export const NO_ARENA2 = HAVE_ARENA2 ? false : 'ARENA2_PATH not set';

/** A file of the player's ARENA2 folder. @param {string} name */
export const arena2Bytes = (name) => new Uint8Array(readFileSync(join(ARENA2, name)));

/** @type {Promise<{ maps: MapsFile, woods: WoodsFile, trace: any, fit: { ox: number, oy: number, ppu: number } }> | null} */
let built = null;

/** The player's Bay files and the lore trace over them, made once a process. */
export function loreWorld() {
  built ??= (async () => {
    const maps = new MapsFile();
    maps.load(arena2Bytes('MAPS.BSA'), arena2Bytes('CLIMATE.PAK'), arena2Bytes('POLITIC.PAK'));
    const woods = new WoodsFile();
    woods.load(arena2Bytes('WOODS.WLD'));
    const heightAt = (x, y) => woods.getHeightMapValue(x, y);
    const bay = bayOfReads({
      landAt: (x, y) => !isWaterPixel(maps.getClimateIndex(x, y), heightAt(x, y)),
      heightAt,
      regionAt: (x, y) => maps.getRegionIndexAt(x, y),
    });
    const { trace, fit } = await preloadLoreTrace(bay, { store: null });
    return { maps, woods, trace, fit };
  })();
  return built;
}

/** The lore trace and its fit installed for this test, as the game installs them; answers loreWorld's. */
export async function installLoreWorld() {
  const world = await loreWorld();
  setTamrielTrace(world.trace);
  setTamrielFit(world.fit);
  return world;
}
