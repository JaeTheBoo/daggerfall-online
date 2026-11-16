// @ts-check
// THE PACK'S PAINTER, OFF THE MAIN THREAD: a picture asked for (`{ id, archive, record, frame }`) is answered from this
// device's cache or painted here, and handed back without a copy (`{ id, width, height, data, glass }`), or `{ id,
// none }` where the pack paints nothing, or `{ id, error }`. A painted picture is kept for a later visit
// (procPackCache.js). The page paints on its own thread where a worker cannot be had (procPackInstall.js).
import { paintPackPicture } from './procPack.js';
import { cachedPicture, keepPicture } from './procPackCache.js';

globalThis.onmessage = async (event) => {
  const { id, archive, record, frame = 0 } = event.data ?? {};
  try {
    let pic = await cachedPicture(archive, record, frame);
    if (!pic) {
      pic = paintPackPicture(archive, record, frame);
      if (pic) keepPicture(archive, record, frame, pic); // packs its copy now, before the buffers are handed on
    }
    if (!pic) {
      globalThis.postMessage({ id, none: true });
      return;
    }
    const data = new Uint8Array(pic.data.buffer, pic.data.byteOffset, pic.data.byteLength);
    const moved = [data.buffer];
    if (pic.glass) moved.push(pic.glass.buffer);
    globalThis.postMessage({ id, width: pic.width, height: pic.height, data, glass: pic.glass ?? null }, { transfer: moved });
  } catch (e) {
    globalThis.postMessage({ id, error: String(e?.message ?? e) });
  }
};
