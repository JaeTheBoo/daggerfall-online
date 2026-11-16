// @ts-check
// THE PACK ON THE TEXTURE DOOR: every picture the pack paints registered on the vendor tier, the game's own art - over
// every texture mod, Vanilla Enhanced too; only a player's own loose pack answers first. The forged world's archives
// stand in whole (no TEXTURE file is read for them); the ground's sets register as the studio's records do. Nothing is painted until an archive is asked for, and
// then in workers (procPackWorker.js), a few at a time, or on this thread where no worker can be had.
import { addVendorTextures } from '../../systems/textureReplacement.js';
import { catalogRecords } from './procCatalog.js';
import { packArchives, paintPackPicture, keepGlass } from './procPack.js';
import { TERRAIN_ARCHIVES } from './recipes/procGround.js';

/** How many workers paint at once, at most. */
const MOST_WORKERS = 4;

let _pool = null; // [{ worker, busy }] once made; false when this page cannot have them
let _next = 1;
const _asks = new Map(); // id -> { resolve, reject }

/** The workers, made on the first ask - or false in node, or where a module worker will not start. */
function pool() {
  if (_pool !== null) return _pool;
  if (typeof Worker === 'undefined') return (_pool = false);
  try {
    const cores = Math.max(1, Math.min(MOST_WORKERS, (globalThis.navigator?.hardwareConcurrency ?? 2) - 1));
    _pool = Array.from({ length: cores }, () => {
      const worker = new Worker(new URL('./procPackWorker.js', import.meta.url), { type: 'module' });
      worker.onmessage = (event) => {
        const ask = _asks.get(event.data?.id);
        if (!ask) return;
        _asks.delete(event.data.id);
        if (event.data.error) ask.reject(new Error(event.data.error));
        else ask.resolve(event.data.none ? null : event.data);
      };
      return { worker };
    });
  } catch {
    _pool = false;
  }
  return _pool;
}

/** One picture, painted in a worker (round the pool) or on this thread. @returns {Promise<any>} */
export function paintPicture(archive, record, frame = 0) {
  const workers = pool();
  if (!workers) return Promise.resolve(paintPackPicture(archive, record, frame));
  const id = _next++;
  const lane = workers[id % workers.length];
  return new Promise((resolve, reject) => {
    _asks.set(id, { resolve, reject });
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
/** Once: every picture the pack paints, on the texture door. Answers how many were registered. */
export function installPack() {
  if (_installed) return 0;
  _installed = true;
  const entries = [];
  for (const archive of packArchives())
    (catalogRecords(archive) ?? []).forEach((size, record) => {
      for (let frame = 0; frame < Math.max(1, size.frames); frame++)
        entries.push({ archive, record, frame, standIn: true, fileName: `pack:${archive}_${record}-${frame}`, build: buildOf(archive, record, frame) });
    });
  for (const archive of TERRAIN_ARCHIVES)
    (catalogRecords(archive) ?? []).forEach((_, record) => entries.push({ archive, record, frame: 0, studio: true, fileName: `pack:${archive}_${record}-0`, build: buildOf(archive, record, 0) }));
  return addVendorTextures(entries);
}
