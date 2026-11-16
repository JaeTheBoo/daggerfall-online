// @ts-check
// THE PACK ON THE TEXTURE DOOR: every picture the pack paints registered on the vendor tier, the game's own art - over
// every texture mod, Vanilla Enhanced too; only a player's own loose pack answers first. Every archive the pack paints
// stands in whole, the ground's sets as the studio's records too, so no TEXTURE file is read for any of them. Nothing
// is painted until an archive is asked for: a picture this device kept is drawn as it was (procPackCache.js), any
// other painted in workers (procPackWorker.js), a few at a time, or on this thread where no worker can be had.
import { addVendorTextures, isVendorArchive } from '../../systems/textureReplacement.js';
import { catalogRecords } from './procCatalog.js';
import { packArchives, paintPackPicture, keepGlass } from './procPack.js';
import { cachedPicture, keepPicture } from './procPackCache.js';
import { TERRAIN_ARCHIVES } from './recipes/procGround.js';

/** How many workers paint at once, at most. */
const MOST_WORKERS = 4;

let _pool = null; // [{ worker }] once made; false when this page cannot have them, or one of them failed
let _next = 1;
const _asks = new Map(); // id -> { resolve, reject, archive, record, frame }

/** A picture from this device's cache, else painted on this thread and kept. @returns {Promise<any>} */
async function paintHere(archive, record, frame) {
  const kept = await cachedPicture(archive, record, frame);
  if (kept) return kept;
  const pic = paintPackPicture(archive, record, frame);
  if (pic) keepPicture(archive, record, frame, pic);
  return pic;
}

/** A worker that failed - one that would not start, or broke - ends its pool: every ask still waiting on any worker
 *  is painted on this thread instead, so no archive waits for an answer that will never come. */
function poolFailed(event, failed) {
  event?.preventDefault?.();
  if (!_pool || _pool !== failed) return;
  for (const { worker } of _pool) worker.terminate();
  _pool = false;
  console.warn('[procTex] a texture worker failed - painting on the page instead');
  const waiting = [..._asks.values()];
  _asks.clear();
  for (const ask of waiting) paintHere(ask.archive, ask.record, ask.frame).then(ask.resolve, ask.reject);
}

/** The workers, made on the first ask - or false in node, or where a module worker will not start. */
function pool() {
  if (_pool !== null) return _pool;
  if (typeof Worker === 'undefined') return (_pool = false);
  try {
    const cores = Math.max(1, Math.min(MOST_WORKERS, (globalThis.navigator?.hardwareConcurrency ?? 2) - 1));
    const made = Array.from({ length: cores }, () => {
      const worker = new Worker(new URL('./procPackWorker.js', import.meta.url), { type: 'module' });
      worker.onmessage = (event) => {
        const ask = _asks.get(event.data?.id);
        if (!ask) return;
        _asks.delete(event.data.id);
        if (event.data.error) ask.reject(new Error(event.data.error));
        else ask.resolve(event.data.none ? null : event.data);
      };
      worker.onerror = (event) => poolFailed(event, made);
      worker.onmessageerror = (event) => poolFailed(event, made);
      return { worker };
    });
    _pool = made;
  } catch {
    _pool = false;
  }
  return _pool;
}

/** One picture, painted in a worker (round the pool) or on this thread. @returns {Promise<any>} */
export function paintPicture(archive, record, frame = 0) {
  const workers = pool();
  if (!workers) return paintHere(archive, record, frame);
  const id = _next++;
  const lane = workers[id % workers.length];
  return new Promise((resolve, reject) => {
    _asks.set(id, { resolve, reject, archive, record, frame });
    lane.worker.postMessage({ id, archive, record, frame });
  });
}

/** A registration's build: the picture painted, its glass kept for the window light. */
const buildOf = (archive, record, frame) => async () => {
  const pic = await paintPicture(archive, record, frame);
  if (!pic) return null;
  if (frame === 0) keepGlass(archive, record, pic);
  return { width: pic.width, height: pic.height, data: pic.data };
};

let _installed = false;
/** Every picture the pack paints, on the texture door - once, unless the registry was cleared under it (a test's
 *  reset). Answers how many were registered. */
export function installPack() {
  const archives = packArchives();
  if (_installed && isVendorArchive(archives[0])) return 0;
  _installed = true;
  const entries = [];
  for (const archive of archives)
    (catalogRecords(archive) ?? []).forEach((size, record) => {
      for (let frame = 0; frame < Math.max(1, size.frames); frame++)
        entries.push({ archive, record, frame, standIn: true, fileName: `pack:${archive}_${record}-${frame}`, build: buildOf(archive, record, frame) });
    });
  for (const archive of TERRAIN_ARCHIVES)
    (catalogRecords(archive) ?? []).forEach((_, record) => entries.push({ archive, record, frame: 0, standIn: true, studio: true, fileName: `pack:${archive}_${record}-0`, build: buildOf(archive, record, 0) }));
  return addVendorTextures(entries);
}

/** Test seam: forget the workers and the install. */
export function _resetPackInstallForTests() {
  _pool = null;
  _asks.clear();
  _installed = false;
}
