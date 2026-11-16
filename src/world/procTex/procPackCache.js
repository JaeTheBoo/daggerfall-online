// @ts-check
// THE PACK'S CACHE: every picture the pack paints, kept on this device so a later visit draws it without painting it
// again. A picture is kept as palette indices, a quarter of its bytes, under the pack's version: a new version starts
// the cache afresh. Where the device keeps nothing (no IndexedDB, a private window, a full disk) the pack paints as
// it would with no cache at all.
import { PALETTE_RGB } from './procPalette.js';

/** The pack's version. Bump it with any change to what a picture looks like; test/world/procTexVersion.test.js holds
 *  it to the pack's code and to the uses the forges give each picture. */
export const PACK_VERSION = 'pack3';
const DATABASE = 'procedural-textures';
const STORE = 'pictures';
const VERSION_KEY = 'version';

/** A palette colour's index, the first index that carries it. */
const INDEX_OF = new Map();
for (let i = 255; i >= 0; i--) INDEX_OF.set((PALETTE_RGB[i * 3] << 16) | (PALETTE_RGB[i * 3 + 1] << 8) | PALETTE_RGB[i * 3 + 2], i);

/**
 * A painted picture as the cache keeps it: its size, its texels as palette indices and its glass - or null for a
 * picture that is not every texel opaque and on the palette, which the cache then leaves out.
 * @param {{ width: number, height: number, data: ArrayLike<number>, glass?: Uint8Array | null }} picture
 */
export function packedPicture(picture) {
  const { width, height, data } = picture;
  const indices = new Uint8Array(width * height);
  for (let i = 0; i < indices.length; i++) {
    if (data[i * 4 + 3] !== 255) return null;
    const index = INDEX_OF.get((data[i * 4] << 16) | (data[i * 4 + 1] << 8) | data[i * 4 + 2]);
    if (index === undefined) return null;
    indices[i] = index;
  }
  return { width, height, indices, glass: picture.glass ? picture.glass.slice() : null }; // its own copy: the painter may hand the glass on
}

/** A kept picture as the pack paints one: `{ width, height, data, glass }`, RGBA top row first. */
export function unpackedPicture(kept) {
  const { width, height, indices } = kept;
  const data = new Uint8ClampedArray(width * height * 4);
  for (let i = 0; i < indices.length; i++) {
    data[i * 4] = PALETTE_RGB[indices[i] * 3];
    data[i * 4 + 1] = PALETTE_RGB[indices[i] * 3 + 1];
    data[i * 4 + 2] = PALETTE_RGB[indices[i] * 3 + 2];
    data[i * 4 + 3] = 255;
  }
  return { width, height, data, glass: kept.glass ?? null };
}

const keyOf = (archive, record, frame) => `${archive}_${record}-${frame}`;
const done = (req) =>
  new Promise((resolve) => {
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => resolve(undefined);
  });

let _db = null;
/** The cache's database, opened once and emptied when it holds another version's pictures - or null. */
function database() {
  _db ??= new Promise((resolve) => {
    let req;
    try {
      req = globalThis.indexedDB?.open(DATABASE, 1);
    } catch {
      req = null;
    }
    if (!req) return resolve(null);
    req.onupgradeneeded = () => {
      if (!req.result.objectStoreNames.contains(STORE)) req.result.createObjectStore(STORE);
    };
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => resolve(null);
    req.onblocked = () => resolve(null);
  }).then(async (db) => {
    if (!db) return null;
    try {
      const was = await done(db.transaction(STORE).objectStore(STORE).get(VERSION_KEY));
      if (was !== PACK_VERSION) {
        const store = db.transaction(STORE, 'readwrite').objectStore(STORE);
        await done(store.clear());
        await done(db.transaction(STORE, 'readwrite').objectStore(STORE).put(PACK_VERSION, VERSION_KEY));
      }
      return db;
    } catch {
      return null;
    }
  });
  return _db;
}

/** The kept picture for `archive`'s `record` (frame `frame`), or null when this device keeps none. */
export async function cachedPicture(archive, record, frame = 0) {
  const db = await database();
  if (!db) return null;
  try {
    const kept = await done(db.transaction(STORE).objectStore(STORE).get(keyOf(archive, record, frame)));
    return kept?.indices ? unpackedPicture(kept) : null;
  } catch {
    return null;
  }
}

/** Keep a painted picture for a later visit; a picture that will not keep is simply painted again next time. */
export async function keepPicture(archive, record, frame, picture) {
  const packed = packedPicture(picture);
  if (!packed) return;
  const db = await database();
  if (!db) return;
  try {
    await done(db.transaction(STORE, 'readwrite').objectStore(STORE).put(packed, keyOf(archive, record, frame)));
  } catch {
    // a full disk or a closing tab: the picture is painted again next time
  }
}

/** Test seam: forget the opened database. */
export function _resetPackCacheForTests() {
  _db = null;
}
