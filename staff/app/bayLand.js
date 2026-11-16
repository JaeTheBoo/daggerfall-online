// The Iliac Bay's own land for the staff's map. The Bay's ground is the game's data, which never ships in a build,
// so the page reads it where the game keeps a player's own copy: this browser's store, filled the first time the
// game is opened here. With none it draws the Bay's authored shape instead, which is a sketch and says so.
import { WoodsFile, MAP_WIDTH, MAP_HEIGHT } from '../../src/formats/woodsFile.js';
import { seaDistance } from '../../src/ui/intro/introMap.js';
import { isLocalHost } from './session.js';

/** Where the game keeps a player's files in the browser (scenes/dataSource.js), and the file that holds the land. */
export const GAME_DB = 'project-dagger';
export const GAME_STORE = 'arena2';
export const LAND_FILE = 'WOODS.WLD';
/** A height at or under this is sea: the terrain's ocean line in the file's own bytes. */
export const SEA_BYTE_MOST = 3;

/** The Bay's land from the file's bytes, a cell a map pixel (1 land, 0 sea), or null when the bytes are no such file. */
export function landOfWoods(bytes) {
  const woods = new WoodsFile();
  if (!bytes || !woods.load(bytes) || woods.heightMapBuffer?.length !== MAP_WIDTH * MAP_HEIGHT) return null;
  const land = new Uint8Array(MAP_WIDTH * MAP_HEIGHT);
  for (let i = 0; i < land.length; i++) land[i] = woods.heightMapBuffer[i] > SEA_BYTE_MOST ? 1 : 0;
  return { w: MAP_WIDTH, h: MAP_HEIGHT, land, real: true };
}

/** The Bay's authored shape on a coarse grid: an evocation of its coast, not its data. */
export function sketchLand(w = 250, h = 125) {
  const land = new Uint8Array(w * h);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) land[y * w + x] = seaDistance((x + 0.5) / w, (y + 0.5) / h) > 0 ? 1 : 0;
  return { w, h, land, real: false };
}

/**
 * The land file's bytes from the game's store in this browser, or null. Nothing is made: a store that is not there
 * is left not there, and the store is let go at once so the game's own opening is never kept waiting.
 */
function keptBytes(idb) {
  return new Promise((resolve) => {
    let req;
    try {
      req = idb.open(GAME_DB);
    } catch {
      resolve(null);
      return;
    }
    req.onupgradeneeded = () => req.transaction?.abort();
    req.onerror = () => resolve(null);
    req.onblocked = () => resolve(null);
    req.onsuccess = () => {
      const db = req.result;
      db.onversionchange = () => db.close();
      try {
        const get = db.transaction(GAME_STORE).objectStore(GAME_STORE).get(LAND_FILE);
        get.onsuccess = () => {
          db.close();
          resolve(get.result ? new Uint8Array(get.result) : null);
        };
        get.onerror = () => {
          db.close();
          resolve(null);
        };
      } catch {
        db.close();
        resolve(null);
      }
    };
  });
}

/** The Bay's land: the player's own data where this browser holds it (a local page may ask its own server), else the sketch. */
export async function loadBayLand({ idb = globalThis.indexedDB, fetch = globalThis.fetch, location = globalThis.location } = {}) {
  let bytes = idb ? await keptBytes(idb) : null;
  if (!bytes && isLocalHost(location?.hostname)) {
    try {
      const res = await fetch(`/arena2/${LAND_FILE}`);
      if (res.ok) bytes = new Uint8Array(await res.arrayBuffer());
    } catch {
      bytes = null;
    }
  }
  return landOfWoods(bytes) ?? sketchLand();
}

/**
 * The land as a picture's address: land in one colour, its shore in another, sea clear. For the map's own layer
 * only, never kept. @param {{ w: number, h: number, land: Uint8Array }} bay @param {number[]} fill @param {number[]} shore
 */
export function landPicture(bay, fill, shore, doc = globalThis.document) {
  const { w, h, land } = bay;
  const canvas = doc.createElement('canvas');
  canvas.width = w;
  canvas.height = h;
  const ctx = canvas.getContext('2d');
  const img = ctx.createImageData(w, h);
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const i = y * w + x;
      if (!land[i]) continue;
      const edge = (x > 0 && !land[i - 1]) || (x < w - 1 && !land[i + 1]) || (y > 0 && !land[i - w]) || (y < h - 1 && !land[i + w]);
      const [r, g, b] = edge ? shore : fill;
      img.data[i * 4] = r;
      img.data[i * 4 + 1] = g;
      img.data[i * 4 + 2] = b;
      img.data[i * 4 + 3] = 255;
    }
  }
  ctx.putImageData(img, 0, 0);
  return canvas.toDataURL('image/png');
}
