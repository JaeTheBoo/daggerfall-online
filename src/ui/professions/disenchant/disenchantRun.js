// @ts-check
// Takes the chosen pieces apart, one after another, and says what came of them. Each piece is its own request with its
// own fee (net/profBook.js disenchant), so a run that stops anywhere has lost nothing and can be pressed again.
import { t } from '../../../systems/textManager.js';

/** @typedef {import('./disenchantPicks.js').BenchPiece} BenchPiece */
/** @typedef {import('./disenchantPicks.js').DisenchantState} DisenchantState */
/** The station's answer for one piece. `gave` is the service's count, null where its answer was lost and the piece went;
 *  `paid` the enchanter's gold; `error` the service's word for a refusal.
 *  @typedef {{ ok: boolean, text: string, error?: string, paid?: number,
 *    gave?: { essence: number, kept?: number, xp: number } | null }} PieceAnswer */
/** @typedef {{ piece: BenchPiece, answer: PieceAnswer }} Answered */

/** The refusals that are about one piece, so the run goes on to the next. Any other would meet every piece after it. */
const ONE_PIECE_REFUSALS = Object.freeze([
  'prof-no-piece',
  'prof-not-yours',
  'prof-piece-busy',
  'prof-piece-gone',
  'prof-no-essence',
]);

/** What a disenchant's answer adds when its Stores lost Essence: '' when they kept it all, or when the answer has no
 *  `kept` (a realm act that landed, or an older service). @param {any} answer the service's answer data @returns {string} */
export function disenchantLostText(answer) {
  if (!Number.isSafeInteger(answer?.kept) || !Number.isSafeInteger(answer?.essence)) return '';
  const lost = answer.essence - answer.kept;
  return lost > 0
    ? ` ${t('prof.page.enchant.lost', 'Your Stores were full, so {n, number} of it was lost.', { n: lost })}`
    : '';
}

/** Each refusal of one piece once, with the names of the pieces it met, and then the one that ended the run.
 *  @param {readonly Answered[]} refused @returns {string[]} */
function refusalLines(refused) {
  /** @type {Map<string, string[]>} */
  const namesBy = new Map();
  for (const { piece, answer } of refused) {
    const isOnePiece = ONE_PIECE_REFUSALS.includes(answer.error ?? '');
    namesBy.set(answer.text, [...(namesBy.get(answer.text) ?? []), ...(isOnePiece ? [piece.name] : [])]);
  }
  return [...namesBy].map(([text, names]) => (names.length ? `${names.join(', ')}: ${text}` : text));
}

/**
 * What a run came to. One piece says the station's own word. More say what all of them gave, the gold paid, what the full
 * Stores lost, and why any stayed. A piece whose answer was lost counts at what the list said it gives.
 * @param {readonly Answered[]} answered @param {number} asked how many pieces were chosen @returns {string[]}
 */
export function runWords(answered, asked) {
  if (asked === 1) return answered.map(({ answer }) => answer.text);
  const taken = answered.filter(({ answer }) => answer.ok);
  const refusals = refusalLines(answered.filter(({ answer }) => !answer.ok));
  if (!taken.length) return refusals;
  const sum = (/** @type {(one: Answered) => number} */ read) => taken.reduce((total, one) => total + read(one), 0);
  const essence = sum(({ piece, answer }) => answer.gave?.essence ?? piece.essence);
  const kept = sum(({ piece, answer }) => answer.gave?.kept ?? answer.gave?.essence ?? piece.essence);
  const gold = sum(({ answer }) => answer.paid ?? 0);
  return [
    t(
      'prof.page.enchant.made',
      'Took apart {done} of {of} pieces for {essence, number} Arcane Essence and +{xp, number} Enchanting experience.',
      { done: taken.length, of: asked, essence, xp: sum(({ piece, answer }) => answer.gave?.xp ?? piece.xp) },
    ),
    disenchantLostText({ essence, kept }).trim(),
    gold > 0 ? t('prof.page.enchant.paid', 'You paid the enchanter {gold, number} gold.', { gold }) : '',
    ...refusals,
  ].filter(Boolean);
}

/**
 * Takes `pieces` apart in their order. It stops when the player asks (`stopRun`), and at a refusal that would meet every
 * piece after it; a piece refused for itself is let go and the next one asked. The page is drawn whole at the start and at
 * the end alone, and between them only painted, as a full pack's page takes long to draw.
 * @param {DisenchantState} state @param {readonly BenchPiece[]} pieces
 * @param {(provenance: string, told: (text: string) => void) => Promise<PieceAnswer>} disenchant
 */
export async function runDisenchant(state, pieces, disenchant) {
  if (state.run || !pieces.length) return;
  const run = { at: 0, of: pieces.length, name: '', waits: null, gone: new Set(), isStopping: false };
  Object.assign(state, { run, armedAt: null, word: null });
  state.redraw();
  /** @type {Answered[]} */
  const answered = [];
  const told = (/** @type {string} */ text) => {
    Object.assign(run, { waits: text });
    state.paint();
  };
  for (const piece of pieces) {
    Object.assign(run, { at: run.at + 1, name: piece.name, waits: null });
    state.paint();
    const answer = await disenchant(piece.provenance, told);
    answered.push({ piece, answer });
    const isPieceDone = answer.ok || ONE_PIECE_REFUSALS.includes(answer.error ?? '');
    if (isPieceDone) state.chosen.delete(piece.provenance);
    if (answer.ok) run.gone.add(piece.provenance);
    if (!isPieceDone || run.isStopping) break;
  }
  if (state.run !== run) return;
  Object.assign(state, { run: null, word: runWords(answered, pieces.length) });
  state.redraw();
}
