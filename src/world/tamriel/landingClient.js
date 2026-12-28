// @ts-check
// The page's side of the land's loading (landingWorker.js): the Bay read here, the rest on a worker that is let go once
// it answers. With no worker (`?landingthread=off`, none to be made, or one that failed) the page loads the land itself
// and finds each thing on it at its first read. `?landingthread=verify` does both, keeps the page's and says where they differ.
import { createJobClient, defaultSameAnswer } from '../../systems/threads/jobClient.js';
import { adoptLandingFinds, landingFinds } from './landingFinds.js';
import { bayBytes, bayOfBytes, loreStore } from './loreTraceCache.js';
import { preloadLoreTrace } from './loreTrace.js';
import { loadKeptLands } from './tamrielBootCache.js';

/** How long the page waits on the worker before it loads the land itself, ms: a slow machine's first build is a few seconds. */
export const LANDING_ANSWER_MS = 20000;

/** The landing's worker, as Vite bundles it; none where the page has no Worker (node). */
export function makeLandingWorker() {
  if (typeof globalThis.Worker !== 'function') return null;
  return new Worker(new URL('./landingWorker.js', import.meta.url), { type: 'module' });
}

/**
 * The land past the Bay: its trace, its fit, and `adopt`, which the host calls once both are installed.
 * @param {import('./loreTrace.js').BayMap} bay the Bay's own map (loreTrace.js bayOfReads)
 * @param {{ makeWorker?: () => any, store?: any, search?: string, log?: { warn: Function } }} [options] the tests' doors
 * @returns {Promise<{ trace: any, fit: { ox: number, oy: number, ppu: number }, adopt: () => void }>}
 */
export async function loadLanding(bay, { makeWorker = makeLandingWorker, store = loreStore(), search = undefined, log = console } = {}) {
  /** The worker's finds the verify switch compares with the page's own. @type {ReturnType<typeof landingFinds>} */
  let unproved = null;
  const client = createJobClient({
    name: 'landing',
    makeWorker,
    runHere: async (_, input) => ({ ...(await preloadLoreTrace(bayOfBytes(input.bay), { store })), finds: null }),
    sameAnswer: (here, there) => {
      unproved = there.finds;
      const traceThere = { ...there.trace };
      delete traceThere.dist; // the page measures its own distances to the sea as it installs the trace
      return defaultSameAnswer([here.trace, here.fit], [traceThere, there.fit]);
    },
    answerMs: LANDING_ANSWER_MS,
    search,
    log,
  });
  const { trace, fit, finds } = await client.run('land', { bay: bayBytes(bay) });
  client.dispose();
  // the regions kept beside the trace are this thread's to read: the worker has gone
  if (finds && trace.cacheKey) await loadKeptLands(store, trace.cacheKey);
  return {
    trace,
    fit,
    adopt: () => {
      adoptLandingFinds(finds);
      if (unproved && !defaultSameAnswer(landingFinds(), unproved)) log.warn("[landing] verify: the worker's finds differ from the page's");
    },
  };
}
