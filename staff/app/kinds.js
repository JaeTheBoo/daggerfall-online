// The kinds of event as the page shows them: a colour and a few words each. The kinds themselves are the law's
// (net/metricsLaw.js), so a kind added there appears here with a spare colour and its own name.
import { METRIC_EVENT_KINDS } from '../../src/net/metricsLaw.js';

/** The kinds in the order the legend lists them: the gravest first, then the law's own order. */
export const KIND_ORDER = Object.freeze(
  Object.keys(METRIC_EVENT_KINDS).sort((a, b) => METRIC_EVENT_KINDS[b] - METRIC_EVENT_KINDS[a]),
);

const COLOURS = { cheat: '#ff5c5c', error: '#ff5cd6', watch: '#ffb020', move: '#4cc2ff', vitals: '#b08cff', slow: '#f2e34c', death: '#93a1b0' };
const SPARE = ['#5ee0a0', '#ff8f5c', '#7c9cff', '#d4d4d4'];
const WORDS = { cheat: 'Cheat refused', error: 'Server error', watch: 'Watched', move: 'Movement', vitals: 'Vitals', slow: 'Slow room', death: 'Death' };

/** A kind's colour. @param {string} kind */
export function kindColour(kind) {
  if (COLOURS[kind]) return COLOURS[kind];
  const at = KIND_ORDER.indexOf(kind);
  return SPARE[(at < 0 ? 0 : at) % SPARE.length];
}

/** A kind in words. @param {string} kind */
export const kindWords = (kind) => WORDS[kind] ?? kind;

/** How grave a kind reads, 1 to 3. @param {string} kind */
export const kindGravity = (kind) => METRIC_EVENT_KINDS[kind] ?? 1;

/** The colours a graph's stacked parts take, the last for the rest gathered as one. */
export const PART_COLOURS = Object.freeze(['#5aa9e6', '#f4a259', '#7fc8a9', '#c78fd9', '#e6c85a', '#e67f7f', '#6fd0d6', '#a3b86c']);
export const OTHER_COLOUR = '#6b7684';
