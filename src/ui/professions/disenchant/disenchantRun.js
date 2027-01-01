// @ts-check
// Takes the chosen pieces apart and says what came of them. They go in one request, all of them or none, and a pack past
// what one request holds goes in several.
import { DISENCHANT_MOST } from '../../../net/stationLaw.js';
import { t } from '../../../systems/textManager.js';

/** @typedef {import('./disenchantPicks.js').BenchPiece} BenchPiece */
/** @typedef {import('./disenchantPicks.js').DisenchantState} DisenchantState */
/** The host's answer for the pieces of one request, or only `text` where its press threw.
 *  @typedef {Partial<import('../../../scenes/disenchantHost.js').DisenchantAnswer>} LotAnswer */
/** @typedef {(provenances: readonly string[], told: (text: string) => void) => Promise<LotAnswer>} Disenchant */

/** The most pieces a line names; the rest are counted. */
const NAMES_MOST = 5;

/** What a disenchant adds when its Stores lost Essence: '' when they kept it all. @param {number} lost */
const lostLine = (lost) =>
  lost > 0
    ? t('prof.page.enchant.lost', 'Your Stores were full, so {n, number} of it was lost.', { n: lost })
    : '';

/** Some names as a line says them. @param {readonly string[]} names */
function namesLine(names) {
  const named = names.slice(0, NAMES_MOST).join(', ');
  const more = names.length - NAMES_MOST;
  return more > 0 ? t('prof.page.enchant.more', '{names} and {n, number} more', { names: named, n: more }) : named;
}

/**
 * Each reason once, after the names of the pieces it met. One piece needs no name.
 * @param {readonly { name: string, text: string }[]} reasons @param {boolean} isOne @returns {string[]}
 */
function reasonLines(reasons, isOne) {
  /** @type {Map<string, string[]>} */
  const namesBy = new Map();
  for (const { name, text } of reasons) namesBy.set(text, [...(namesBy.get(text) ?? []), name]);
  return [...namesBy].map(([text, names]) => (isOne ? text : `${namesLine(names)}: ${text}`));
}

/** What `gone` pieces of `pieces` gave. @param {readonly BenchPiece[]} pieces @param {readonly BenchPiece[]} gone
 *  @param {{ essence: number, xp: number }} gave */
const madeLine = (pieces, gone, { essence, xp }) =>
  pieces.length === 1
    ? t(
        'prof.page.enchant.madeOne',
        '{name} came apart into {essence, number} Arcane Essence and +{xp, number} Enchanting experience.',
        { name: gone[0].name, essence, xp },
      )
    : t(
        'prof.page.enchant.made',
        'Took apart {done} of {of} pieces for {essence, number} Arcane Essence and +{xp, number} Enchanting experience.',
        { done: gone.length, of: pieces.length, essence, xp },
      );

/**
 * What a press came to: what the pieces gave, what the full Stores lost, the gold paid, and why any stayed. Pieces whose
 * answer was lost count at what the list said they give.
 * @param {readonly BenchPiece[]} pieces the pieces chosen @param {readonly LotAnswer[]} answers @returns {string[]}
 */
export function runWords(pieces, answers) {
  const pieceOf = new Map(pieces.map((piece) => [piece.provenance, piece]));
  const nameOf = (/** @type {string} */ provenance) => pieceOf.get(provenance)?.name ?? '';
  /** @param {(answer: LotAnswer) => number} read */
  const sum = (read) => answers.reduce((total, answer) => total + read(answer), 0);
  const goneIn = (/** @type {LotAnswer} */ { gone = [] }) => pieces.filter((piece) => gone.includes(piece.provenance));
  const listed = (/** @type {LotAnswer} */ answer, /** @type {'essence' | 'xp'} */ what) =>
    goneIn(answer).reduce((total, piece) => total + piece[what], 0);
  const essenceIn = (/** @type {LotAnswer} */ answer) => answer.gave?.essence ?? listed(answer, 'essence');
  const gone = answers.flatMap(goneIn);
  const gave = { essence: sum(essenceIn), xp: sum((answer) => answer.gave?.xp ?? listed(answer, 'xp')) };
  const lost = sum((answer) => essenceIn(answer) - (answer.gave?.kept ?? essenceIn(answer)));
  const gold = sum(({ paid = 0 }) => paid);
  const already = t('prof.page.enchant.already', 'Already disenchanted. The Essence is in your Stores.');
  const reasons = answers.flatMap(({ already: past = [], refused = [] }) => [
    ...past.map((provenance) => ({ name: nameOf(provenance), text: already })),
    ...refused.map(({ provenance, text }) => ({ name: nameOf(provenance), text })),
  ]);
  return [
    gone.length ? madeLine(pieces, gone, gave) : '',
    lostLine(lost),
    gold > 0 ? t('prof.page.enchant.paid', 'You paid the enchanter {gold, number} gold.', { gold }) : '',
    ...reasonLines(reasons, pieces.length === 1),
    ...answers.map(({ text }) => text ?? ''),
  ].filter(Boolean);
}

/**
 * Takes `pieces` apart. A refusal of the press itself stops it with the pieces still chosen; a piece refused for itself is
 * let go. The page is drawn whole at the start and at the end alone, as a full pack's page takes long to draw.
 * @param {DisenchantState} state @param {readonly BenchPiece[]} pieces @param {Disenchant} disenchant
 */
export async function runDisenchant(state, pieces, disenchant) {
  if (state.run || !pieces.length) return;
  const run = { of: pieces.length, waits: null };
  Object.assign(state, { run, armedAt: null, word: null });
  state.redraw();
  /** @type {LotAnswer[]} */
  const answers = [];
  const told = (/** @type {string} */ text) => {
    Object.assign(run, { waits: text });
    state.paint();
  };
  for (let from = 0; from < pieces.length; from += DISENCHANT_MOST) {
    const lot = pieces.slice(from, from + DISENCHANT_MOST).map(({ provenance }) => provenance);
    const answer = await disenchant(lot, told);
    answers.push(answer);
    const settled = [...(answer.gone ?? []), ...(answer.already ?? []), ...(answer.refused ?? []).map((one) => one.provenance)];
    for (const provenance of settled) state.chosen.delete(provenance);
    // the page was closed meanwhile: nothing more is asked, and the next visit says nothing of it
    if (state.run !== run) return;
    if (answer.text) break;
  }
  Object.assign(state, { run: null, word: runWords(pieces, answers) });
  state.redraw();
}
