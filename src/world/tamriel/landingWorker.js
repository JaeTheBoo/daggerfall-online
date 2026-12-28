// @ts-check
// The land past the Bay loaded off the page's thread (landingClient.js is the page's side): the kept trace read and
// checked, or a new one built and kept, and everything the page finds on it as it lands. The page posts the Bay as the
// build reads it. Pure modules only: a worker has no DOM.
import { movedAnswer, serveJobs } from '../../systems/threads/jobServer.js';
import { bayOfBytes } from './loreTraceCache.js';
import { landingFinds } from './landingFinds.js';
import { preloadLoreTrace } from './loreTrace.js';
import { setTamrielFit } from './tamrielFrame.js';
import { setTamrielTrace, tamrielTrace } from './tamrielLand.js';

/**
 * The land job: the trace, its fit and its finds, their arrays moved to the page.
 * @param {{ bay: Uint8Array }} input the Bay's bytes (loreTraceCache.js bayBytes)
 * @param {{ store?: any }} [options] preloadLoreTrace's own, for the tests
 */
export async function landJob({ bay }, options) {
  const { trace, fit } = await preloadLoreTrace(bayOfBytes(bay), options);
  setTamrielTrace(trace);
  setTamrielFit(fit);
  const finds = landingFinds();
  const landed = { ...trace, dist: tamrielTrace()?.dist };
  const arrays = [...Object.values(landed), ...Object.values(finds?.waters ?? {})].filter((value) => ArrayBuffer.isView(value));
  return movedAnswer({ trace: landed, fit, finds }, arrays.map((array) => array.buffer));
}

const scope = /** @type {any} */ (globalThis);
if (typeof scope.WorkerGlobalScope !== 'undefined' && scope instanceof scope.WorkerGlobalScope)
  serveJobs({ jobs: { land: (/** @type {{ bay: Uint8Array }} */ input) => landJob(input) } });
