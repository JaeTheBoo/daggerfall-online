// @ts-check
// Refining at a craft's station: a work (net/professionLaw.js) as the station's cards and tiles list it, and the box of the
// good picked, with what it takes and gives, how many, and Refine.
import { t } from '../../systems/textManager.js';
import { numberBox } from '../numberBox.js';
import { keepPress } from './stationPresses.js';

/** A work as a station's cards list it: a pattern for each good, made of its first input.
 *  @typedef {{ id: string, work: any, product: string, pattern: string, name: string, madeOf: string, tier: number,
 *    rank: number, inputs: readonly { key: string, n: number }[] }} RefineEntry */

/** The name of the station's list of refining, beside the kinds of gear it makes. */
export const refiningWord = () => t('prof.works.tab', 'Refining');

/** @param {any} work @param {(key: string) => string} nameOf a good's name @returns {Readonly<RefineEntry>} */
export const refineEntry = (work, nameOf) =>
  Object.freeze({
    id: work.id,
    work,
    product: work.out,
    pattern: nameOf(work.out),
    name: nameOf(work.out),
    madeOf: nameOf(work.inputs[0].key),
    tier: 0, // no source is the better one, so the first held in the works' order is chosen
    rank: work.rank ?? 0,
    inputs: work.inputs,
  });

/** What the box is drawn with: the station's page `state`, which keeps the presses, and `counts`, how many of each work were
 *  last chosen. `most` answers how many the goods held refine now, `isShut` says the station takes no press, its goods
 *  aside, and `isBusy` that this work is under way. `drawSums` draws what a count takes, gives and pays. A `game` under
 *  way stands in the presses' place, and `quick` refines without it.
 * @typedef {{ el: Function, state: any, counts: Record<string, number>, work: any, most: () => number, isShut: boolean,
 *   isBusy: boolean, drawSums: (box: HTMLElement, count: number) => void, notes: readonly string[],
 *   game: HTMLElement | null, refine: (count: number) => void, quick?: ((count: number) => void) | null }} RefinePage */

/** Draws the sums, the notes, the number box and the presses. @param {HTMLElement} box @param {RefinePage} page */
export function drawRefineBox(box, page) {
  const { el, state, counts, work, isShut } = page;
  const top = Math.max(1, page.most());
  const count = () => Math.max(1, Math.min(counts[work.id] ?? 1, Math.max(1, page.most())));
  const sums = el('div', 'prof-refine');
  const drawSums = () => {
    sums.replaceChildren();
    page.drawSums(sums, count());
  };
  drawSums();
  box.append(sums, ...page.notes.map((note) => el('p', 'px-note', note)));
  if (page.game) {
    box.append(page.game);
    return;
  }
  const isReady = !isShut && page.most() > 0;
  const acts = el('div', 'prof-acts');
  acts.append(
    numberBox({
      value: count(),
      most: top,
      label: t('prof.works.count', 'How many to refine'),
      isShut: !isReady,
      change: (chosen) => {
        counts[work.id] = chosen;
        drawSums();
      },
    }),
  );
  const press = (
    /** @type {string} */ name,
    /** @type {string} */ look,
    /** @type {string} */ words,
    /** @type {(count: number) => void} */ run,
  ) => {
    const button = el('button', look, words);
    button.type = 'button';
    button.disabled = !isReady;
    button.onclick = () => {
      if (!button.disabled) run(count());
    };
    keepPress(state, `${name} ${work.id}`, button);
    acts.append(button);
  };
  press(
    'refine',
    'act primary',
    page.isBusy ? t('prof.works.going', 'Refining...') : t('prof.works.go', 'Refine'),
    page.refine,
  );
  if (page.quick) press('quick', 'act', t('prof.page.mason.quick', 'Quick'), page.quick);
  box.append(acts);
}
