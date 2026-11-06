// The game's magic files on the server: SPELLS.STD, MAGIC.DEF and PAINT.DAT, read by the client's own loader once a
// thread and shared by every room and every record on it.
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { loadMagicRegistries } from '../../src/scenes/shared.js';
import { installRoomMods } from './mods.js';

const loads = new Map();

/**
 * The magic registries off the game files at `arena2`, as `loadMagicRegistries` answers them: `spellsByIndex` and the
 * rest, each null when its file is missing. The mods go in first, so a mod's spells are in the list as a client's are.
 * Null with no game files.
 * @param {{ arena2?: string|null, log?: (line: string) => void }} [opts]
 */
export function magicFiles({ arena2 = process.env.ARENA2_PATH ?? null, log = () => {} } = {}) {
  if (!arena2) return Promise.resolve(null);
  let load = loads.get(arena2);
  if (!load) {
    installRoomMods({ log });
    load = loadMagicRegistries(async (name) => new Uint8Array(await readFile(join(arena2, name))));
    loads.set(arena2, load);
  }
  return load;
}
