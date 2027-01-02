// @ts-check
// The dungeon packs on the page (src/world/dungeonPacks/): their cells are read at boot, with the mods' world data, and
// their models, pictures, music and skies only once a dungeon or an entrance that uses them is built. The game server
// opens the same folders from disk (game-server/src/dungeonPacks.js).
import { buildDerivedPicture } from '../formats/derivedTexture.js';
import { inflatedPackBytes, readPackText } from '../formats/worldData/worldDataPack.js';
import { addVendorTextures } from '../systems/textureReplacement.js';
import { readDungeonPack } from '../world/dungeonPacks/packFormat.js';
import { openPack, packBundleRead } from '../world/dungeonPacks/packBlocks.js';
import { packOfNumber } from '../world/dungeonPacks/openPacks.js';
import { packPictureArchive } from '../world/dungeonPacks/packNumbers.js';
import { layoutDungeon } from '../world/dungeon/dungeonLayout.js';

/** @typedef {import('../world/dungeonPacks/openPacks.js').OpenPack} OpenPack */

/** How often a file is asked for before it counts as not there, and the first wait between two asks, doubled each time. */
const FETCH_TRIES = 3;
const FETCH_WAIT_MS = 400;

/** A file of a pack, asked for again where the network failed. @param {string} url @returns {Promise<Uint8Array>} */
export async function fetchPackFile(url) {
  for (let tried = 1; ; tried++) {
    try {
      const response = await fetch(url);
      if (!response.ok) throw new Error(`${url}: ${response.status}`);
      return new Uint8Array(await response.arrayBuffer());
    } catch (error) {
      if (tried >= FETCH_TRIES) throw error;
      await new Promise((done) => setTimeout(done, FETCH_WAIT_MS * 2 ** (tried - 1)));
    }
  }
}

/** @type {Map<string, Promise<Uint8Array>>} the model bundles on their way or here, inflated, by URL */
const _bundles = new Map();
/** A bundle, fetched once; one that did not come is asked for again the next time. @param {string} url */
function bundleBytes(url) {
  let bytes = _bundles.get(url);
  if (!bytes) {
    bytes = fetchPackFile(url).then(inflatedPackBytes);
    bytes.catch(() => _bundles.delete(url));
    _bundles.set(url, bytes);
  }
  return bytes;
}

/**
 * Opens one pack from its files: its cells on the world-data door, its models and pictures to be fetched when asked for.
 * @param {import('../world/dungeonPacks/packList.js').PackEntry} entry @param {(file: string) => string | undefined} urlOf
 */
export async function openPagePack(entry, urlOf) {
  const url = (/** @type {string} */ file) => {
    const found = urlOf(file);
    if (!found) throw new Error(`the pack ${entry.slug} has no file ${file}`);
    return found;
  };
  const [text, blocks] = await Promise.all([fetchPackFile(url('pack.json')), fetchPackFile(url('blocks.json.gz'))].map(async (bytes) => readPackText(await bytes)));
  const pack = readDungeonPack(JSON.parse(text));
  addVendorTextures(
    pack.pictures.map(({ file, from, seeThrough }, i) => ({
      archive: packPictureArchive(entry.number, i), record: 0, frame: 0, standIn: true, cutout: seeThrough,
      ...(from
        ? { fileName: `TEXTURE.${from[0]} record ${from[1]}`, build: (/** @type {any} */ game) => buildDerivedPicture({ from }, game.classicRgba) }
        : { fileName: file, load: () => fetchPackFile(url(/** @type {string} */ (file))) }),
    })),
  );
  return openPack(entry, pack, JSON.parse(blocks), { url, load: (file) => bundleBytes(url(file)) });
}

/** Opens the page's packs, once, before the first region loads (scenes/modWorldData.js). One that does not come is said,
 *  and its dungeons stay Daggerfall's. @param {readonly import('../world/dungeonPacks/packList.js').PackEntry[]} entries
 *  @param {Record<string, string>} urls the URL of every file of the build's packs, by its path */
export async function openPagePacks(entries, urls) {
  const open = async (/** @type {import('../world/dungeonPacks/packList.js').PackEntry} */ entry) => {
    try {
      await openPagePack(entry, (file) => urls[`../../vendor/${entry.slug}/DungeonPack/${file}`]);
    } catch (error) {
      console.error(`[dungeon packs] ${entry.slug} is not open:`, error);
    }
  };
  await Promise.all(entries.map(open));
}

/** @type {WeakMap<OpenPack, Set<string>>} the bundles whose models each pack builds at once */
const _read = new WeakMap();

/**
 * Waits until every model of a pack's dungeon can be built at once, as its layout asks for them. Nothing for any other
 * dungeon. Throws where they do not come: a dungeon with no floor is not to be entered.
 * @param {any} location the dungeon's, as it is built
 */
export async function packModelsReady(location) {
  const open = packOfNumber(location?.pack?.number);
  if (!open) return;
  const read = _read.get(open) ?? new Set();
  _read.set(open, read);
  const files = open.filesOf(location.dungeon.blocks.map((/** @type {any} */ b) => b.blockName)).filter((file) => !read.has(file));
  await Promise.all(files.map(async (file) => {
    packBundleRead(open, file, await bundleBytes(open.url(file)));
    read.add(file);
  }));
}

/** The page's layout of any dungeon (world/dungeon/dungeonLayout.js), once the models it asks for at once are here.
 *  @param {any} location @param {any} blocks @param {(id: number) => any} getModel */
export async function layoutDungeonReady(location, blocks, getModel) {
  await packModelsReady(location);
  return layoutDungeon(location, blocks, getModel);
}
