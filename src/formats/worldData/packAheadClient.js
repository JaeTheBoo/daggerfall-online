// @ts-check
// The page's side of the packs' worker (packAheadWorker.js says what and why). It tells the worker which files a build
// waits on (`need`) and which are coming (`want`), holds what comes back a bounded number at a time, and hands a file
// over once (`take`: the pack's reader asks it before it makes a file itself). The fallback is the same work: with no
// Worker, a factory that throws, a worker that errors or one that opens no pack, nothing is held and every file is
// made on this thread as it always was. `new Worker(new URL(...))` stays in exactly that spelling for Vite.

/** The packs' worker, as Vite bundles it. */
export function defaultPackAheadWorker() {
  return new Worker(new URL('./packAheadWorker.js', import.meta.url), { type: 'module' });
}
/** How many made files are held for their reads: a city's blocks and its neighbours' (each taken once and let go). */
export const PACK_AHEAD_KEEP = 192;
/** A held file nobody took in this long is let go (the pixel it was made for left the stream), ms. */
export const PACK_AHEAD_STALE_MS = 60000;
/** How long the worker may take to open its packs before it is let go, ms. */
export const PACK_AHEAD_READY_MS = 30000;
export const packFileKey = (/** @type {string} */ vendor, /** @type {string} */ name) => `${vendor}|${name}`;

/** @type {any} */
let _client = null;
/** The page's client, or null (none made, or let go). */
export const packAhead = () => _client;
/** @param {any} client */
export function setPackAhead(client) {
  _client = client ?? null;
}

/**
 * @param {{ bsa: Uint8Array, packs: Array<{ vendor: string, url: string }>, makeWorker?: () => any, keep?: number,
 *   log?: { warn: Function }, now?: () => number }} o - the archive's bytes (copied for the worker) and the packs
 *   loaded for the game
 */
export function createPackAhead({
  bsa,
  packs,
  makeWorker = defaultPackAheadWorker,
  keep = PACK_AHEAD_KEEP,
  log = console,
  now = () => performance.now(),
}) {
  /** @type {any} */
  let worker = null;
  try {
    worker = makeWorker();
  } catch (e) {
    log.warn("[worlddata] no worker for the packs' blocks - they are made on the page's thread", e);
  }
  /** @type {Map<string, { json: any, sha: ?string, at: number }>} */
  const held = new Map();
  /** The files asked as needed and not yet back, and the ones the worker could not make (the page makes those). */
  const asked = new Set(),
    failed = new Set();
  const born = now();
  let ready = false,
    lastWant = '',
    taken = 0,
    missed = 0;
  const stop = () => {
    try {
      worker?.terminate?.();
    } catch {
      /* gone */
    }
    worker = null;
    held.clear();
    asked.clear();
    failed.clear();
  };
  const put = (/** @type {string} */ k, /** @type {any} */ v) => {
    held.delete(k);
    held.set(k, v);
    for (const [key, h] of held) {
      if (held.size <= keep && v.at - h.at <= PACK_AHEAD_STALE_MS) break; // oldest first: the rest are newer
      held.delete(key);
    }
  };
  if (worker) {
    worker.onmessage = (/** @type {MessageEvent} */ e) => {
      const m = e.data;
      if (m?.t === 'ready') {
        ready = true;
        if (!m.vendors?.length) stop(); // no pack opened there: nothing it could make
      } else if (m?.t === 'file' && m.json) {
        asked.delete(packFileKey(m.vendor, m.name));
        put(packFileKey(m.vendor, m.name), { json: m.json, sha: m.sha ?? null, at: now() });
      } else if (m?.t === 'error') {
        asked.delete(packFileKey(m.vendor, m.name));
        failed.add(packFileKey(m.vendor, m.name)); // never waited on for ever: the page makes it
      }
    };
    worker.onerror = (/** @type {any} */ e) => {
      log.warn("[worlddata] the packs' worker failed - their blocks are made on the page's thread", e?.message ?? e);
      stop();
    };
    const copy = bsa.slice();
    worker.postMessage({ t: 'init', bsa: copy.buffer, packs }, [copy.buffer]);
  }
  const alive = () => {
    if (worker && !ready && now() - born > PACK_AHEAD_READY_MS) stop();
    return !!worker;
  };
  const client = {
    /** A file the worker made, handed over once as { json, sha } - or null (the page makes it). */
    take(/** @type {string} */ vendor, /** @type {string} */ name) {
      const k = packFileKey(vendor, name),
        v = held.get(k);
      if (!v) {
        if (worker) missed++;
        return null;
      }
      held.delete(k);
      taken++;
      return { json: v.json, sha: v.sha };
    },
    /** Whether a file is ready for the page's read without a wait: held, or one the worker could not make. */
    has: (/** @type {string} */ vendor, /** @type {string} */ name) =>
      held.has(packFileKey(vendor, name)) || failed.has(packFileKey(vendor, name)),
    /** Files a build waits on (`[[vendor, name]]`): asked of the worker once each, ahead of every wanted file. */
    need(/** @type {Array<[string, string]>} */ files) {
      if (!alive()) return;
      const out = [];
      for (const f of files) {
        const k = packFileKey(f[0], f[1]);
        if (held.has(k) || failed.has(k) || asked.has(k)) continue;
        asked.add(k);
        out.push(f);
      }
      if (out.length) worker.postMessage({ t: 'need', files: out });
    },
    /** The files coming, in order - said to the worker when the list changes; it replaces the last. */
    want(/** @type {Array<[string, string]>} */ files) {
      if (!alive()) return;
      const out = files.filter((f) => {
        const k = packFileKey(f[0], f[1]);
        return !held.has(k) && !failed.has(k) && !asked.has(k);
      });
      const k = out.map((f) => packFileKey(f[0], f[1])).join(',');
      if (k === lastWant) return;
      lastWant = k;
      worker.postMessage({ t: 'want', files: out });
    },
    /** The worker let go: nothing held, nothing asked. */
    dispose() {
      stop();
      if (_client === client) _client = null;
    },
    get alive() {
      return alive();
    },
    get held() {
      return held.size;
    },
    get asked() {
      return asked.size;
    },
    /** The files handed over, and the ones read before the worker made them (the probe's read). */
    get taken() {
      return taken;
    },
    get missed() {
      return missed;
    },
  };
  return client;
}
