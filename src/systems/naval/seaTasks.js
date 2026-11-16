// @ts-check
// The harbour board's other contracts where the server holds the fleet: a bounty, a hunt, a salvage and a survey,
// each taken by its act at the port that posted it into the record (`seaFights` `c`). A bounty and a hunt are done by
// the fights the record counts: a ship met after the take and ended by that count, sunk or taken, is the deed of one
// contract (the bounty she is the quarry of, else the hunt due soonest). A survey's ship is studied by its act, a ship
// the record met in the contract's crown's waters with the seat by her, each once; a salvage's cask is hauled by its
// act where the seat stands at the wreck. Done within its term, the home pays the board's purse once. Pure.
import { t } from '../textManager.js';
import { actPlaceOf } from '../actPlace.js';
import { portOfPlace, yardPaid, seatNear, yardCrownAt } from '../yardActs.js';
import { TASK_KINDS, TERM_SLACK_MIN, taskInTerm, contractsOpen, contractsFull } from './seaContracts.js';
import { sharedClassicMinutes } from '../../net/wire.js';
import { SEA_TASKS_MOST } from '../../net/realm/saveOwners.js';
import { boardStream, payOf, bountyPool, BOARD_OFFERS, CONTRACTS_MAX, CONTRACT_NEED, SITE_PX, TERM_DAYS, HARBOUR_CONTRACT_KINDS } from './harbourBoard.js';
import { RANK_PERKS } from './captainLedger.js';
import { SHIP_CLASSES, CROWNS } from './navalShips.js';

export { TASK_KINDS, TERM_SLACK_MIN };
/** A task's state: open, or paid. */
export const TASK_STATE = Object.freeze({ open: 0, paid: 2 });

/** A task's row: the offer's id, its kind, its pay, what it needs, what is done, its state, the record's meetings
 *  when it was taken, the realm's minute it was taken, its site's map pixel, its crown's place in CROWNS, a bounty's
 *  quarry's class, and the ships it has counted.
 *  @typedef {[string, number, number, number, number, number, number, number, number, number, number, number, number[]]} TaskRow */

const DONE = Object.freeze({ ok: true, text: '' });
const noTask = () => ({ ok: false, text: t('sea.task.none', 'The harbormaster has no such contract for you.') });
const notPort = () => ({ ok: false, text: t('yard.exchange.notPort', 'Trade at the exchange in port.') });
const notThere = () => ({ ok: false, text: t('sea.task.far', 'The realm does not see you where this contract is worked.') });
const unseen = () => ({ ok: false, text: t('sea.task.unseen', 'The realm saw no such ship in those waters.') });
export const termOut = () => ({ ok: false, text: t('sea.task.over', "This contract's term has run out.") });

/** The days about the judge's own a board's offer is taken on, the most offers a board posts and each rank's pay. */
const DAY_SLACK = 1;
const OFFERS_MOST = BOARD_OFFERS + Math.max(...RANK_PERKS.map((p) => p.offers));
const RANK_PAYS = [...new Set(RANK_PERKS.map((p) => p.pay))];

/** The realm's minute and day. */
const minuteNow = () => Math.floor(sharedClassicMinutes(Date.now()));
const today = () => Math.floor(minuteNow() / 1440);
/** The level a board prices a contract at. @param {any} entity */
const levelOf = (entity) => Math.max(1, Math.floor(Number(entity.level) || 1));
const cheb = (/** @type {number} */ ax, /** @type {number} */ ay, /** @type {number} */ bx, /** @type {number} */ by) => Math.max(Math.abs(ax - bx), Math.abs(ay - by));

/** The record's tasks, fresh. @param {any} entity @returns {TaskRow[]} */
export const seaTasksOf = (entity) =>
  Array.isArray(entity?.seaFights?.c) ? entity.seaFights.c.map((/** @type {TaskRow} */ r) => /** @type {TaskRow} */ ([...r.slice(0, 12), [...r[12]]])) : [];
/** The record's task of offer `id`, or null. @param {any} entity @param {unknown} id */
export const seaTaskOf = (entity, id) => seaTasksOf(entity).find((r) => r[0] === id) ?? null;
/** The record's tasks written back. @param {any} entity @param {TaskRow[]} rows */
const kept = (entity, rows) => {
  entity.seaFights = { ...(entity.seaFights ?? { f: [], g: [] }), c: rows };
};

/** An offer's id read (harbourBoard.js boardFor): its port's key, its board's day and its place. @param {string} id */
function offerParts(id) {
  const i = id.lastIndexOf(':');
  const j = id.lastIndexOf(':', i - 1);
  const m = /^(-?\d{1,5}),(-?\d{1,5})$/.exec(id.slice(0, j));
  return { port: id.slice(0, j), px: m ? Number(m[1]) : NaN, py: m ? Number(m[2]) : NaN, day: Number(id.slice(j + 1, i)), n: Number(id.slice(i + 1)) };
}
/** Whether a need lies in a counted kind's range. @param {string} kind @param {number} need */
const needOk = (kind, need) => {
  const r = /** @type {any} */ (CONTRACT_NEED)[kind];
  return !!r && need >= r[0] && need <= r[1];
};

/**
 * Whether offer `a.o` can be a contract of kind `kind` for pay `a.p` at `level`: its board posts that kind in that place
 * on a day about today, and its pay is the board's at some rank's favour for its need, its site's distance and, a
 * bounty, her quarry's size. Which site the board drew is the page's map's, so the site is held to the board's ring.
 * @param {string} kind @param {any} a @param {number} level
 */
export function taskOffer(kind, a, level) {
  const o = offerParts(a.o);
  if (!Number.isFinite(o.px) || o.n >= OFFERS_MOST * 3 || Math.abs(o.day - today()) > DAY_SLACK) return false;
  if (boardStream({ key: o.port }, o.day).kinds[o.n % HARBOUR_CONTRACT_KINDS.length] !== kind) return false;
  const px = cheb(a.x, a.y, o.px, o.py);
  const site = px >= SITE_PX.near && px <= SITE_PX.far;
  if (kind === 'hunt' || kind === 'survey') return needOk(kind, a.d) && RANK_PAYS.some((pay) => payOf(kind, { level, need: a.d, pay }) === a.p);
  if (kind === 'salvage') return site && needOk(kind, a.d) && RANK_PAYS.some((pay) => payOf(kind, { level, need: a.d, px, pay }) === a.p);
  const cls = SHIP_CLASSES[a.c];
  return site && a.d === 1 && bountyPool(level).includes(cls) && RANK_PAYS.some((pay) => payOf('bounty', { level, size: cls.cargo, px, pay }) === a.p);
}

/** Whether a task is within its term at the realm's minute `now` (seaContracts.js). */
const inTerm = taskInTerm;

/**
 * A contract taken: offer `o` of kind `k` for `p`, needing `d`, its site `x`, `y` and a bounty's quarry's class `c`, at
 * the port that posted it. A paid row whose board is past goes, and an open one past its term. Past the most contracts
 * of any kind a captain holds, deliveries counted, it is refused.
 * @param {any} entity @param {any} a
 */
function taskTake(entity, a) {
  const kind = TASK_KINDS[a.k];
  const { port, px, py } = offerParts(a.o);
  const place = actPlaceOf(a);
  const at = place ? portOfPlace(place, port) : null;
  if (place !== null && (!place || place.kind === 'dungeon' || !at)) return notPort();
  if (!kind || !taskOffer(kind, a, levelOf(entity))) return noTask();
  let rows = seaTasksOf(entity);
  if (rows.some((r) => r[0] === a.o)) return noTask();
  const now = minuteNow();
  rows = rows.filter((r) => (r[5] !== TASK_STATE.paid || offerParts(r[0]).day >= today() - DAY_SLACK) && (r[5] !== TASK_STATE.open || inTerm(r, now)));
  if (contractsOpen(Array.isArray(entity.yardJobs) ? entity.yardJobs : [], rows) >= CONTRACTS_MAX) return contractsFull();
  if (rows.length >= SEA_TASKS_MOST) return noTask();
  const crown = CROWNS.findIndex((c) => c.name === (at?.crown ?? yardCrownAt(px, py)));
  const site = kind === 'bounty' || kind === 'salvage';
  const meets = Math.max(0, Math.floor(Number(entity.seaFights?.n) || 0));
  rows.push([a.o, a.k, a.p, a.d, 0, TASK_STATE.open, meets, minuteNow(), site ? a.x : 0, site ? a.y : 0, crown, kind === 'bounty' ? a.c : -1, []]);
  kept(entity, rows);
  return DONE;
}

/** Task `r` moved on by one deed of `seed`: paid once its need is met. @param {any} entity @param {TaskRow} r @param {number} seed */
function counted(entity, r, seed) {
  r[12].push(seed >>> 0);
  r[4] += 1;
  if (r[4] < r[3]) return;
  r[5] = TASK_STATE.paid;
  yardPaid(entity, r[2]);
}

/**
 * A ship of the record's fights ended by its count, sunk or taken: the deed of one open contract within its term,
 * the bounty she is the quarry of (her class, met in its waters), else the hunt due soonest whose crown's waters she
 * was met in, a pirate met after it was taken. Answers whether one moved. The fight's act calls it (seaFight.js).
 * @param {any} entity @param {any[]} row a fight's row: seed, class, ..., map pixel at 6 and 7, waters at 9, meeting at 11
 */
export function seaTaskEnded(entity, row) {
  const cls = SHIP_CLASSES[row[1]];
  if (cls?.faction !== 'pirate' || row[9] >= 2) return false;
  const now = minuteNow();
  const rows = seaTasksOf(entity);
  const fits = (/** @type {TaskRow} */ r) =>
    r[5] === TASK_STATE.open && row[11] > r[6] && inTerm(r, now) && !r[12].includes(row[0] >>> 0) &&
    (TASK_KINDS[r[1]] === 'bounty' ? r[11] === row[1] && cheb(row[6], row[7], r[8], r[9]) <= SITE_PX.far : TASK_KINDS[r[1]] === 'hunt' && (r[10] < 0 || CROWNS[r[10]]?.name === yardCrownAt(row[6], row[7])));
  const due = (/** @type {TaskRow} */ r) => r[7] + /** @type {any} */ (TERM_DAYS)[TASK_KINDS[r[1]]] * 1440;
  const one = rows.filter(fits).sort((x, y) => (TASK_KINDS[y[1]] === 'bounty' ? 1 : 0) - (TASK_KINDS[x[1]] === 'bounty' ? 1 : 0) || due(x) - due(y))[0];
  if (!one) return false;
  counted(entity, one, row[0]);
  kept(entity, rows);
  return true;
}

/** Whether the act's seat sails by map pixel `x`, `y`: a world cell or a town about it, or no seat (the page's own
 *  run), as a fight's act reads it. @param {any} a @param {number} x @param {number} y */
function seatedNear(a, x, y) {
  const place = actPlaceOf(a);
  if (place === null) return true;
  return !!place && (place.kind === 'world' || place.kind === 'town') && seatNear(place, { x, y });
}

/**
 * A ship of seed `s` studied for survey `o`: one the record met (her fight's row, seaFight.js) at a pixel of the
 * contract's crown's waters, the seat by her, each ship once. @param {any} entity @param {any} a
 */
function taskStudy(entity, a) {
  const rows = seaTasksOf(entity);
  const r = rows.find((x) => x[0] === a.o && x[5] === TASK_STATE.open && TASK_KINDS[x[1]] === 'survey');
  if (!r) return noTask();
  if (!inTerm(r, minuteNow())) return termOut();
  const met = (Array.isArray(entity.seaFights?.f) ? entity.seaFights.f : []).find((/** @type {any[]} */ f) => f[0] === a.s >>> 0);
  if (!met || CROWNS[r[10]]?.name !== yardCrownAt(met[6], met[7])) return unseen();
  if (!seatedNear(a, met[6], met[7])) return notThere();
  if (r[12].includes(a.s >>> 0)) return DONE;
  counted(entity, r, a.s);
  kept(entity, rows);
  return DONE;
}

/** A cask of salvage `o`'s wreck hauled: where the seat stands at the wreck, as many as it needs. @param {any} entity @param {any} a */
function taskHaul(entity, a) {
  const rows = seaTasksOf(entity);
  const r = rows.find((x) => x[0] === a.o && x[5] === TASK_STATE.open && TASK_KINDS[x[1]] === 'salvage');
  if (!r) return noTask();
  if (!inTerm(r, minuteNow())) return termOut();
  const place = actPlaceOf(a);
  if (place !== null && !(place && place.kind === 'world' && seatNear(place, { x: r[8], y: r[9] }))) return notThere();
  counted(entity, r, r[4]);
  kept(entity, rows);
  return DONE;
}

/** A contract given up, out of its term or its quarry gone: an open one of the record, gone unpaid. @param {any} entity @param {any} a */
function taskDrop(entity, a) {
  const rows = seaTasksOf(entity);
  const i = rows.findIndex((r) => r[0] === a.o && r[5] === TASK_STATE.open);
  if (i < 0) return noTask();
  rows.splice(i, 1);
  kept(entity, rows);
  return DONE;
}

/** The contracts' rules (seaActs.js SEA_RULES). */
export const SEA_TASK_RULES = Object.freeze({ taskTake, taskStudy, taskHaul, taskDrop });
