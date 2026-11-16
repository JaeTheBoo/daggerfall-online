// @ts-check
// The harbour office's page half where the server holds the fleet (yardHeld.js). A treasure chart is read by its act:
// the home takes the chart out of the pack and keeps its seed, and the page marks the cache when the act says yes. A
// cache is raised by its act: the home pays the chart's gold and rolls its lots, which arrive in the act's answer. The
// page rolls and pays none of it, and a chart the home does not hold marks nothing.
import { doAct, actEntity } from '../systems/realmActs.js';
import { craftLaid } from '../net/realm/craftBook.js';
import { PIECE_UID_RE } from '../net/realm/pieceBook.js';
import { t } from '../systems/textManager.js';
import { yardHeld } from './yardHeld.js';

/** Whether the charts and the contracts go by the home's acts now. */
export const seaHeld = () => yardHeld();

const unheldText = () => t('realm.service.unheld', 'The realm does not hold one of those pieces yet. Try again in a moment.');

/**
 * Craft `k` asked of the home: its pieces laid on the character's lists on the yes. Answers `{ ok, text, gold, things }`,
 * `gold` the coin the home's change paid and `things` the pieces it laid. @param {string} k @param {any} a
 */
async function seaCraft(k, a) {
  const entity = actEntity();
  let gold = 0;
  let things = 0;
  const r = await doAct(entity, k, a, {
    half: (/** @type {any} */ g, /** @type {any} */ ans) => {
      gold = Math.max(0, g?.c ?? 0) + Math.max(0, g?.p ?? 0);
      const laid = ans?.pc ? craftLaid(entity, ans.pc) : null;
      things = (laid?.n?.length ?? 0) + (laid?.s ?? []).filter((/** @type {any} */ e) => e[1] > 0).length;
      return laid;
    },
  });
  return { ok: r.ok, text: r.text, gold, things };
}

/** Chart `item` read by the act: the home takes it off the pack. @param {any} item */
export function chartReadHeld(item) {
  if (typeof item?.uid !== 'string' || !PIECE_UID_RE.test(item.uid)) return Promise.resolve({ ok: false, text: unheldText(), gold: 0, things: 0 });
  return seaCraft('chartRead', { u: item.uid });
}

/** The cache of chart `seed` raised by the act. @param {number} seed */
export const cacheRaiseHeld = (seed) => seaCraft('cacheRaise', { s: seed >>> 0 });
