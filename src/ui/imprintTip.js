// @ts-check
// The box that says what an imprint does. On the Reforge's Imprint page it opens for each imprint held: under the
// pointer, on the keys' focus, and on a tap.
import { bindHudTips, hideHudTip, hudTipShowing, showHudTip } from './hud/hudTip.js';
import { legendaryById, powerOf, SURVIVAL_OFF_NOTE } from '../systems/loot/lootRarity.js';
import { survivalOn } from '../systems/survival/switch.js';

/** The class of a held imprint's row, whose `data-record` names its Legendary. */
const HELD_ROW_CLASS = 'imprint-held';
/** What the hover card's key starts with while it speaks for an imprint. */
const KEY_PREFIX = 'imprint:';

/**
 * The words of one imprint's box: its power, the Legendary the power came from, and what the power does.
 * @param {string | undefined} recordId the Legendary's record id
 * @returns {{ title: string, meta: string, lines: string[] } | null} null for a record with no power
 */
export function imprintTip(recordId) {
  const record = recordId ? legendaryById(recordId) : null;
  const power = recordId ? powerOf(recordId) : null;
  if (!record || !power) return null;
  const offNote = power.survival && !survivalOn() ? SURVIVAL_OFF_NOTE : '';
  return { title: power.name, meta: record.name, lines: [`${power.text}${offNote}.`] };
}

/** Whether any of `row` is in sight inside the list that scrolls it. */
const isInSight = (/** @type {HTMLElement} */ row, /** @type {HTMLElement} */ list) => {
  const rowBox = row.getBoundingClientRect();
  const listBox = list.getBoundingClientRect();
  return rowBox.bottom > listBox.top && rowBox.top < listBox.bottom;
};

/**
 * Gives a list's held imprints their boxes.
 * @param {HTMLElement} list the rows' list, which is drawn again with other nodes in it and scrolls
 * @returns {{ follow: () => void, unbind: () => void }} `follow` puts an open box back over its row after a redraw or a
 *   scroll, and closes it when the row is gone or out of sight; `unbind` takes everything down
 */
export function bindImprintTips(list) {
  const keyOf = (/** @type {HTMLElement} */ row) => `${KEY_PREFIX}${row.dataset.record}`;
  const unbindTips = bindHudTips(list, (target) => {
    const row = target?.closest?.(`.${HELD_ROW_CLASS}`);
    const tip = row ? imprintTip(row.dataset.record) : null;
    return tip ? { node: row, tip, key: keyOf(row) } : null;
  });
  const follow = () => {
    const openKey = hudTipShowing();
    if (typeof openKey !== 'string' || !openKey.startsWith(KEY_PREFIX)) return;
    const heldRows = /** @type {HTMLElement[]} */ ([...list.querySelectorAll(`.${HELD_ROW_CLASS}`)]);
    const row = heldRows.find((heldRow) => keyOf(heldRow) === openKey);
    hideHudTip();
    if (row && isInSight(row, list)) showHudTip(row, imprintTip(row.dataset.record), openKey);
  };
  list.addEventListener('scroll', follow, { passive: true });
  return {
    follow,
    unbind() {
      list.removeEventListener('scroll', follow);
      unbindTips();
    },
  };
}
