// @ts-check
// The held map's line work as jobs, the same on a worker (mapInkWorker.js) and on the page: the Bay's chains off its
// grids, and the lines the traced land draws. An answer is packed into flat arrays, moved between threads, and read
// back whole.
import { tracedLineSteps } from '../tamrielTracedLines.js';
import { tamrielTrace } from '../../world/tamriel/tamrielLand.js';
import { drain } from '../../world/tamriel/tamrielLines.js';
import { bayChains, packBayChains, packChains, unpackChains } from './bayChains.js';

/** @typedef {import('./bayChains.js').BayGrids} BayGrids */
/** @typedef {{ x: number, y: number }} Point */
/** @typedef {{ coast: Point[][], borders: Point[][], labels: { key: string, px: number, py: number }[] }} TracedLines */

/**
 * The Bay's chains, packed, with the buffers to move.
 * @param {BayGrids} grids
 */
export const bayChainsJob = (grids) => packBayChains(bayChains(grids));

/**
 * The lines of the trace this thread holds (tamrielLand.js) at the fit it holds, packed, with the buffers to move.
 * @returns {{ answer: PackedTracedLines, transfer: Transferable[] }}
 */
export function tracedLinesJob() {
  const lines = drain(tracedLineSteps(tamrielTrace()));
  const coast = packChains(lines.coast),
    borders = packChains(lines.borders);
  return {
    answer: { coast, borders, labels: lines.labels },
    transfer: [coast, borders].flatMap(({ points, lengths }) => [points.buffer, lengths.buffer]),
  };
}
/** @typedef {{ coast: ReturnType<typeof packChains>, borders: ReturnType<typeof packChains>,
 *   labels: TracedLines['labels'] }} PackedTracedLines */
/**
 * tracedLinesJob's answer read back: the lines as they were traced.
 * @param {PackedTracedLines} packed @returns {TracedLines}
 */
export const unpackTracedLines = ({ coast, borders, labels }) => ({
  coast: unpackChains(coast),
  borders: unpackChains(borders),
  labels,
});
