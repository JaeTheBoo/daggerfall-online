// @ts-check
// The instruments' numbers and nothing else, with no imports: the items, the play and the hand art each ask them, and
// importing the items' home would close a cycle (characters/crossbowIds.js is the same answer).

/** Their template indices, past the crossbow's bolts (565) and before the Sigil Stone (570). */
export const LUTE_TEMPLATE = 566;
export const FLUTE_TEMPLATE = 567;
export const RECORDER_TEMPLATE = 568;
export const TAMBOURINE_TEMPLATE = 569;

/** Their pictures' archive: the first's number, a record an instrument in the kinds' order. */
export const INSTRUMENT_ARCHIVE = 566;

/** The four, in their templates' order: each one's kind names its voice and its frames (art/tools/<kind>/). */
export const INSTRUMENT_KINDS = Object.freeze(['lute', 'flute', 'recorder', 'tambourine']);

/** The kind an item's template is, or null. */
export const instrumentKind = (templateIndex) => {
  const i = templateIndex - LUTE_TEMPLATE;
  return Number.isInteger(i) && i >= 0 && i < INSTRUMENT_KINDS.length ? INSTRUMENT_KINDS[i] : null;
};
export const isInstrumentTemplate = (templateIndex) => instrumentKind(templateIndex) != null;

/** Each instrument's states and frame counts, as the forge renders them (tools/sprite-forge/fpinstruments.py): the
 *  Lute's pluck, a pipe's fingering for each of its eight notes, the Tambourine's stroke and shake. */
export const INSTRUMENT_FRAMES = Object.freeze({
  lute: Object.freeze({ Idle: 1, Pluck: 4 }),
  flute: Object.freeze({ Idle: 1, Note: 8 }),
  recorder: Object.freeze({ Idle: 1, Note: 8 }),
  tambourine: Object.freeze({ Idle: 1, Strike: 4, Shake: 4 }),
});
