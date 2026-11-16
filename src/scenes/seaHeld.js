// @ts-check
// The harbour office's page half where a home holds the character. A treasure chart is read by its act: the home takes
// the chart out of the pack and keeps its seed, and the page marks the cache when the act says yes. A cache is raised
// by its act: the home pays the chart's gold and rolls its lots, which arrive in the act's answer. The page rolls and
// pays none of it, and a chart the home does not hold marks nothing. A delivery goes by its acts where the server holds
// the fleet (yardHeld.js).
import { doAct, actEntity, actThroughHome } from '../systems/realmActs.js';
import { craftLaid } from '../net/realm/craftBook.js';
import { PIECE_UID_RE } from '../net/realm/pieceBook.js';
import { t } from '../systems/textManager.js';
import { yardHeld } from './yardHeld.js';

/** Whether the deliveries go by the home's acts now. */
export const seaHeld = () => yardHeld();
/** Whether the charts go by the home's acts now: wherever the page acts through a home, so no cache is the page's claim. */
export const chartsHeld = () => actThroughHome() && !!actEntity();

const unheldText = () => t('realm.service.unheld', 'The realm does not hold one of those pieces yet. Try again in a moment.');

/** The last of the sea's acts asked. The page asks the home one act at a time, so a broadside on two ships or a
 *  study in a fight goes in turn, never refused as a second act at once. */
let line = Promise.resolve();
/**
 * `ask()` run once the sea's acts asked before it are answered. Never asked from inside another. Answers its promise.
 * @template T @param {() => Promise<T>} ask @returns {Promise<T>}
 */
export function seaInTurn(ask) {
  const p = line.then(ask, ask);
  line = p.then(
    () => undefined,
    () => undefined,
  );
  return p;
}

/**
 * Craft `k` asked of the home: its pieces laid on the character's lists on the yes. Answers `{ ok, text, gold, things }`,
 * `gold` the coin the home's change paid and `things` the pieces it laid. @param {string} k @param {any} a
 */
export const seaCraft = (k, a) => seaInTurn(() => craftNow(k, a));
/** @param {string} k @param {any} a */
async function craftNow(k, a) {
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

/** Money act `k` asked of the home: answers `{ ok, text, gold }`, `gold` the coin its change paid. @param {string} k @param {any} a */
const seaMoney = (k, a) => seaInTurn(() => moneyNow(k, a));
/** @param {string} k @param {any} a */
async function moneyNow(k, a) {
  let gold = 0;
  const r = await doAct(actEntity(), k, a, {
    half: (/** @type {any} */ g) => {
      gold = Math.max(0, g?.c ?? 0) + Math.max(0, g?.p ?? 0);
      return null;
    },
  });
  return { ok: r.ok, text: r.text, gold };
}

/** Delivery offer `id` to port `to` for `pay`, booked by the act at this port. @param {string} id @param {string} to @param {number} pay */
export const jobTakeHeld = (id, to, pay) => seaMoney('jobTake', { o: id, t: to, p: pay });
/** Delivery `id` handed over at its port: paid, or kept until the seat is by it. @param {string} id */
export const jobDoneHeld = (id) => seaMoney('jobDone', { o: id });
/** Delivery `id` given up, lost or out of its term. @param {string} id */
export const jobDropHeld = (id) => seaMoney('jobDrop', { o: id });
/** The record's state of delivery `id`: 0 open, 1 kept, 2 paid, or null for none. @param {string} id */
export function jobState(id) {
  const rows = actEntity()?.yardJobs;
  const row = Array.isArray(rows) ? rows.find((/** @type {any} */ c) => Array.isArray(c) && c[0] === id) : null;
  return row ? row[3] : null;
}
