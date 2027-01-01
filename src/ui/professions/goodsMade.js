// @ts-check
// The goods a craft takes, as things a station can make: which station makes one and by which works, what a station's page
// shows, kept and put back, and the chip that opens the page where a good is made.
import { WORK_RECIPES, workSpecOk } from '../../net/professionLaw.js';
import { decorStationOf, workStation } from '../../net/stationLaw.js';
import { t } from '../../systems/textManager.js';
import { createClickPairs } from '../clickPairs.js';

/**
 * Where a good is made, or null for one that is only gathered or bought. A work that asks a specialization counts only
 * for a crafter who chose it.
 * @param {string} key the good's key in the Stores
 * @param {(profession: string) => { specs?: any } | null | undefined} trackOfWork the crafter's track of a profession
 * @returns {{ station: string, works: any[] } | null} the station, a key of profPages.js STATIONS
 */
export function makersOf(key, trackOfWork) {
  const works = WORK_RECIPES.filter(
    (/** @type {any} */ work) =>
      work.out === key && (!work.spec || workSpecOk(work, trackOfWork(work.spec.profession)?.specs)),
  );
  const place = works.length ? workStation('smelt', { recipe: works[0].id }) : null;
  return place ? { station: decorStationOf(place), works } : null;
}

/** A good that a craft takes: its key in the Stores, how many, and the name of what it is for.
 *  @typedef {{ key: string, need: number, making: string }} GoodWanted */

/** What a station's page shows: the list or tab, and the thing picked in it. */
const SHOWN = Object.freeze(['family', 'tab', 'clothing', 'combine', 'pattern', 'picked', 'madeOf']);

/** Keeps what a station's page shows, and answers what shows it again. @param {any} state the station's page state
 *  @returns {() => void} */
export function keepShown(state) {
  const shown = Object.fromEntries(SHOWN.filter((name) => name in state).map((name) => [name, state[name]]));
  const refining = state.refining ? { ...state.refining } : null;
  return () => {
    Object.assign(state, shown);
    if (refining) Object.assign(state.refining, refining);
  };
}

/** The clicks on the goods of every station's page: one list stands at a time. */
const clicks = createClickPairs();

/**
 * Makes a good's chip open the page where the good is made: a double click anywhere on it, or its Make button, which
 * stands while the craft is short of the good.
 * @param {HTMLElement} chip @param {Function} el
 * @param {{ key: string, name: string, isShort: boolean, open: () => void }} good
 */
export function linkGood(chip, el, { key, name, isShort, open }) {
  chip.classList.add('makes');
  chip.title = t('prof.goods.open', 'Double-click to open the page that makes {name}.', { name });
  chip.onclick = (event) => {
    if (clicks.second(key, key, event)) open();
  };
  if (!isShort) return;
  const make = el('button', 'act', t('prof.goods.make', 'Make'));
  make.type = 'button';
  make.setAttribute('aria-label', t('prof.goods.makeLabel', 'Make {name}', { name }));
  make.onclick = (/** @type {MouseEvent | undefined} */ event) => {
    event?.stopPropagation?.();
    clicks.clear();
    open();
  };
  chip.append(make);
}

/** The chips' look: one that opens a page takes the pointer. Appended to the Plus sheet with the craft window's. */
export const GOODS_MADE_CSS = `/* A GOOD THAT A STATION MAKES */
.prof-goods .prof-input.makes { cursor: pointer; user-select: none; -webkit-user-select: none; }
.prof-goods .prof-input.makes:hover { border-color: #f3cf86; }
.prof-goods .prof-input.makes > .act { min-width: 0; min-height: 26px; margin: 0; padding: 1px 8px; font-size: 12px; }
@media (pointer: coarse) { .prof-goods .prof-input.makes > .act { min-height: 44px; } }
.craft-back { flex: none; align-self: flex-start; margin: 0 0 6px; }
`;
