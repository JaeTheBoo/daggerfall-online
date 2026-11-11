// @ts-check
// A world-data pack's block files made off the page's thread. A town's block is served from a pack as an edit laid on
// a copy of the classic block's JSON (worldDataPack.js rebuild); a town of sixty-four made on the page's thread froze
// it for seconds as the player arrived. This worker holds its own BLOCKS.BSA and packs and makes the files the page
// says are coming; the page takes each instead of making it (packAheadClient.js). Pure modules only: a worker has no
// DOM. The state machine is exported for the tests.
import { BlocksFile } from '../blocksFile.js';
import { openWorldDataPack, readPackText } from './worldDataPack.js';

/** The packs opened over the archive's bytes: vendor -> pack. A pack that does not fetch or open is left out.
 *  @param {{ bsa: ArrayBuffer, packs: Array<{ vendor: string, url: string }> }} init
 *  @param {(url: string) => Promise<Uint8Array>} [fetchBytes] */
export async function openPacks(init, fetchBytes = fetchPackBytes) {
  const blocks = new BlocksFile();
  if (!blocks.load(new Uint8Array(init.bsa))) throw new Error('BLOCKS.BSA did not load');
  const out = new Map();
  for (const { vendor, url } of init.packs ?? []) {
    try {
      out.set(vendor, openWorldDataPack(JSON.parse(await readPackText(await fetchBytes(url))), { blocks }));
    } catch {
      /* its files are answered as errors: the page makes them */
    }
  }
  return out;
}
/** @param {string} url */
async function fetchPackBytes(url) {
  const res = await fetch(url);
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return new Uint8Array(await res.arrayBuffer());
}

const keyOf = (/** @type {any[]} */ f) => `${f[0]}|${f[1]}`;
const isFile = (/** @type {any} */ f) => Array.isArray(f) && typeof f[0] === 'string' && typeof f[1] === 'string';

/**
 * The worker's state. In: `init` { bsa, packs: [{ vendor, url }] } once; `need` { files: [[vendor, name]] }, files a
 * build waits on, made first in the order asked and never dropped; `want` { files }, files coming, made after every
 * needed one, a new list replacing the last. Out: `ready` { vendors }; `file` { vendor, name, json, sha }, the JSON
 * as the page would make it and the author's sha256; `error` { vendor, name, message }, a file the page makes itself.
 * @param {(msg: any) => void} post @param {{ open?: (init: any) => Promise<Map<string, any>> }} [o]
 */
export function createPackAheadState(post, { open = openPacks } = {}) {
  /** @type {?Map<string, any>} */
  let packs = null;
  /** @type {Array<[string, string]>} */
  let needs = [],
    queue = [];
  return {
    /** The archive and the packs, once; the state makes nothing before it. */
    async init(/** @type {any} */ msg) {
      try {
        packs = await open(msg);
      } catch {
        packs = new Map();
      }
      post({ t: 'ready', vendors: [...packs.keys()] });
    },
    /** A message from the page. */
    on(/** @type {any} */ msg) {
      if (msg?.t === 'want') queue = (msg.files ?? []).filter(isFile);
      else if (msg?.t === 'need') {
        const has = new Set(needs.map(keyOf));
        for (const f of (msg.files ?? []).filter(isFile)) {
          if (has.has(keyOf(f))) continue;
          has.add(keyOf(f));
          needs.push(f);
        }
      }
    },
    /** One file made and handed back; false when nothing is asked, or before the packs are open. */
    step() {
      if (!packs) return false;
      const f = needs.shift() ?? queue.shift();
      if (!f) return false;
      const [vendor, name] = f;
      queue = queue.filter((q) => keyOf(q) !== keyOf(f)); // a needed file is not made again as a wanted one
      try {
        const pack = packs.get(vendor);
        if (!pack) throw new Error(`no pack ${vendor}`);
        post({ t: 'file', vendor, name, json: pack.rebuild(name), sha: pack.sha256Of(name) });
      } catch (e) {
        post({ t: 'error', vendor, name, message: String(/** @type {any} */ (e)?.message ?? e) });
      }
      return true;
    },
    get owed() {
      return needs.length + queue.length;
    },
  };
}

// the worker itself - absent in node, where the state is driven directly: a file a task, so a new list is heard between
const G = /** @type {any} */ (globalThis);
if (typeof G.WorkerGlobalScope !== 'undefined' && G instanceof G.WorkerGlobalScope) {
  const scope = G;
  const state = createPackAheadState((m) => scope.postMessage(m));
  let running = false;
  const run = () => {
    running = false;
    if (state.step()) {
      running = true;
      setTimeout(run, 0);
    }
  };
  const kick = () => {
    if (running) return;
    running = true;
    setTimeout(run, 0);
  };
  scope.onmessage = (/** @type {MessageEvent} */ e) => {
    if (e.data?.t === 'init') state.init(e.data).then(kick);
    else {
      state.on(e.data);
      kick();
    }
  };
}
