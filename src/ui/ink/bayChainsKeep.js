// @ts-check
// The Bay's chains, one set a data file, kept for the page's life. Where a map worker takes the job they are made there
// and land a moment later; with none they are made here at the ask, as whole. A world warms them once its roads stand,
// so the first open finds them made.
import { bayChains, unpackBayChains } from './bayChains.js';
import { bayGrids, bayGridSteps } from './bayGrids.js';
import { mapInkClient, mapInkLanded } from './mapInkClient.js';
import { drain } from '../../world/tamriel/tamrielLines.js';
import { idleTurn } from '../../render/idleTurn.js';

/** @typedef {import('./bayGrids.js').BaySource} BaySource */
/** @typedef {ReturnType<typeof bayChains>} BayChains */
/**
 * A data file's chains: the network and the size they were made for, whether they are still being made (`chains` then
 * the last network's, or none), and the grids' reading while a warm-up is part way through it.
 * @typedef {{ net: any, width: number, height: number, chains: BayChains, isPending: boolean,
 *   reading: ?ReturnType<typeof bayGridSteps> }} ChainsRecord
 */

const _kept = /** @type {WeakMap<object, ChainsRecord>} */ (new WeakMap());

/** How long a warm-up reads the grids in one idle moment, ms: under half a frame at 120 frames a second. */
export const WARM_SLICE_MS = 3;
/** No lines yet: what a sheet draws while the first ones are made. @returns {BayChains} */
const noChains = (/** @type {number} */ width, /** @type {number} */ height) => ({
  width,
  height,
  coast: [],
  borders: [],
  roads: [],
  tracks: [],
  regions: [],
  highBands: {},
});

/** The record that answers a source, or null where none does. @param {BaySource} source */
function recordFor(source) {
  const record = _kept.get(source.heightBytes);
  const isSame =
    record?.net === (source.roads ?? null) && record?.width === source.width && record?.height === source.height;
  return record && isSame ? record : null;
}
/**
 * A new record in the last one's place, its lines still to be made.
 * @param {BaySource} source @returns {ChainsRecord}
 */
function openRecord(source) {
  const { width, height, heightBytes, roads = null } = source;
  const chains = _kept.get(heightBytes)?.chains ?? noChains(width, height);
  const record = { net: roads, width, height, chains, isPending: true, reading: bayGridSteps(source) };
  _kept.set(heightBytes, record);
  return record;
}
/**
 * The grids handed to the worker, and its lines taken into the record.
 * @param {ChainsRecord} record @param {import('./bayChains.js').BayGrids} grids
 */
async function askChains(record, grids) {
  record.reading = null;
  try {
    record.chains = unpackBayChains(await mapInkClient().run('bayChains', grids));
  } catch (error) {
    console.warn("[heldmap] the Bay's lines would not be made", error);
  }
  record.isPending = false;
  mapInkLanded();
}

/**
 * The Bay's chains for a source. `isPending` while a worker makes them: `chains` is then what stood before, and
 * mapInkLanded says when to ask again.
 * @param {BaySource} source
 * @returns {ChainsRecord}
 */
export function bayChainsFor(source) {
  const had = recordFor(source);
  if (had) {
    if (had.reading) askChains(had, drain(had.reading));
    return had;
  }
  if (mapInkClient().onWorker) {
    const record = openRecord(source);
    askChains(record, bayGrids(source));
    return record;
  }
  const { width, height, heightBytes, roads = null } = source;
  const chains = bayChains(bayGrids(source));
  const record = { net: roads, width, height, chains, isPending: false, reading: null };
  _kept.set(heightBytes, record);
  return record;
}

/**
 * Make a source's chains before they are asked for: its grids read a slice an idle moment, then the worker's job. A map
 * opened part way takes the rest at once. Nothing where no worker takes the job: the page's own making is a freeze, and
 * belongs to the open that needs it.
 * @param {BaySource} source
 * @param {{ turn?: () => Promise<any>, now?: () => number }} [clock] the tests' idle moments and clock
 */
export async function warmBayChains(source, { turn = idleTurn, now = () => performance.now() } = {}) {
  if (recordFor(source) || !mapInkClient().onWorker) return;
  const record = openRecord(source);
  await turn();
  let start = now();
  // none left to read where a map asked for the lines meanwhile
  while (record.reading) {
    const row = record.reading.next();
    if (row.done) return void askChains(record, row.value);
    if (now() - start < WARM_SLICE_MS) continue;
    await turn();
    start = now();
  }
}
