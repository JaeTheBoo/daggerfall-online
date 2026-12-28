// @ts-check
// The page's one worker for the held map's lines and its hands (mapInkWorker.js), and the word that a piece of them has
// landed, for a map that is open to paint it. With no worker the same jobs run here.
import { createJobClient } from '../../systems/threads/jobClient.js';
import { bayChainsJob, tracedLinesJob } from './mapInkJobs.js';

/** The jobs on the page's thread. The hands' answer is null: their caller cuts them off the picture it holds. */
const runHere = (/** @type {string} */ kind, /** @type {any} */ input) => {
  if (kind === 'bayChains') return bayChainsJob(input).answer;
  if (kind === 'tracedLines') return tracedLinesJob().answer;
  if (kind === 'hands') return null;
  throw new Error(`no map job ${kind}`);
};

/** A new map worker, or null where the page has none. The tiles' pool makes its own of the same script. */
export function makeMapInkWorker() {
  if (typeof globalThis.Worker !== 'function') return null;
  return new Worker(new URL('./mapInkWorker.js', import.meta.url), { type: 'module' });
}

/** @type {?ReturnType<typeof createJobClient>} */
let _client = null;
/**
 * The page's client: `run('bayChains', grids)`, `run('tracedLines', { trace, fit })` and `run('hands', { href })`, each
 * answered as mapInkJobs.js packs it. The worker is made at the first ask.
 */
export const mapInkClient = () =>
  (_client ??= createJobClient({ name: 'mapink', makeWorker: makeMapInkWorker, runHere }));
/**
 * Another client in the page's place, or null for a fresh one: the tests' door to a worker they serve themselves.
 * @param {?ReturnType<typeof createJobClient>} client
 */
export function setMapInkClient(client) {
  _client?.dispose();
  _client = client;
}

/** @type {Set<() => void>} */
const _listeners = new Set();
/**
 * Hear that a piece of the map's ink made away from the page has landed.
 * @param {() => void} listener
 * @returns {() => void} stops hearing
 */
export function onMapInkLanded(listener) {
  _listeners.add(listener);
  return () => {
    _listeners.delete(listener);
  };
}
/** Say that a piece has landed. */
export function mapInkLanded() {
  for (const listener of [..._listeners]) listener();
}
