// @ts-check
// The dungeon packs on the game server (src/world/dungeonPacks/): the folders the page fetches (src/scenes/
// dungeonPacksPage.js), read from disk whole, so a pack's dungeon has the page's walls and foes. Pictures, music and
// skies are the page's alone. Once a thread, before the first dungeon that rerolls is laid.
import { readFileSync } from 'node:fs';
import { gunzipSync } from 'node:zlib';
import { DUNGEON_PACKS } from '../../src/world/dungeonPacks/packList.js';
import { readDungeonPack } from '../../src/world/dungeonPacks/packFormat.js';
import { openPack, packBundleRead } from '../../src/world/dungeonPacks/packBlocks.js';

/**
 * Opens one pack from its folder. @param {import('../../src/world/dungeonPacks/packList.js').PackEntry} entry
 * @param {URL} folder ending in a slash
 */
export function openServerPack(entry, folder) {
  const bytes = (/** @type {string} */ file) => readFileSync(new URL(file, folder));
  const pack = readDungeonPack(JSON.parse(bytes('pack.json').toString('utf8')));
  const open = openPack(entry, pack, JSON.parse(gunzipSync(bytes('blocks.json.gz')).toString('utf8')));
  for (const file of new Set(pack.models.map((model) => model.file))) packBundleRead(open, file, gunzipSync(bytes(file)));
  return open;
}

let opened = false;
/** Opens every pack of the build. One that is not whole is said, and its rooms are left to their pages. */
export function openServerPacks() {
  if (opened) return;
  opened = true;
  for (const entry of DUNGEON_PACKS)
    try {
      openServerPack(entry, new URL(`../../vendor/${entry.slug}/DungeonPack/`, import.meta.url));
    } catch (error) {
      console.error(`[dungeon packs] ${entry.slug} is not open:`, error);
    }
}
