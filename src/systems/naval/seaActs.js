// @ts-check
// The sea's acts the home holds. A treasure chart is a piece the home holds: read, it leaves the pack and its seed goes
// into the record (`yardCharts`, `[seed, raised]` rows); its cache is raised only off a seed the record holds
// unraised, once, and the judge pays the chart's gold and rolls its two strongbox lots on the home's seed, which move in
// the answer as a craft's pieces do (net/realm/craftBook.js). A delivery off a harbour's board is taken by its act at
// that port into the record (`yardJobs`) and paid by its act once where the seat stands by the port it is for; one
// asked before the seat is there is kept and paid the moment it is (server/src/homeSeaJobs.js). Pure.
import { seededRolls } from '../seededRolls.js';
import { sessionSeed } from '../../net/realm/actKinds.js';
import { CRAFT_LISTS } from '../../net/realm/craftBook.js';
import { YARD_CHARTS_MOST } from '../../net/realm/saveOwners.js';
import { addItem, isGoldPieces } from '../inventory.js';
import { addGold } from '../court.js';
import { liveStat } from '../statMods.js';
import { isChart } from './treasureCharts.js';
import { cacheGold } from './cacheGold.js';
import { CHARTS_MAX } from './captainLedger.js';
import { STRONGBOX_KEY, STRONGBOX_RARITY_TIER } from './navalPlunder.js';
import { holdLots } from './holdLots.js';
import { t } from '../textManager.js';
import { actPlaceOf } from '../actPlace.js';
import { portOfPlace, yardPaid } from '../yardActs.js';
import { sharedClassicMinutes } from '../../net/wire.js';
import { YARD_JOBS_MOST } from '../../net/realm/saveOwners.js';
import { boardStream, payOf, BOARD_OFFERS, CONTRACTS_MAX, DELIVERY_PX_MIN, DELIVERY_DAYS_BASE, DELIVERY_PX_DAY, HARBOUR_CONTRACT_KINDS } from './harbourBoard.js';
import { RANK_PERKS } from './captainLedger.js';
import { SEA_FIGHT_RULES } from './seaFight.js';
import { SEA_TASK_RULES, termOut } from './seaTasks.js';

/** A chart's cache holds this many of a strongbox's lots. */
export const CACHE_LOTS = 2;

const DONE = Object.freeze({ ok: true, text: '' });
const refused = () => ({ ok: false, text: t('realm.act.refused', 'The realm refused this change. Try again later.') });
const unheld = () => ({
  ok: false,
  text: t('realm.service.unheld', 'The realm does not hold one of those pieces yet. Try again in a moment.'),
});
const chartsFull = () => ({ ok: false, text: t('sea.chart.full', 'Your charts are full of marks. Raise a cache first.') });
const noCache = () => ({ ok: false, text: t('sea.cache.none', 'The realm keeps no chart of this cache.') });

/** @typedef {[number, 0 | 1]} ChartRow a chart's seed, and 1 once its cache is raised */

/** The record's charts, a fresh list. @param {any} entity @returns {ChartRow[]} */
export const yardChartsOf = (entity) =>
  Array.isArray(entity?.yardCharts) ? entity.yardCharts.map((/** @type {ChartRow} */ c) => /** @type {ChartRow} */ ([c[0], c[1]])) : [];

/** The chart of id `uid` in one of the character's lists, with the list, or null. @param {any} entity @param {unknown} uid */
function chartPiece(entity, uid) {
  for (const name of Object.values(CRAFT_LISTS)) {
    const list = entity?.[name];
    const it = Array.isArray(list) ? list.find((/** @type {any} */ x) => x?.uid === uid) : null;
    if (it) return isChart(it) ? { it, list } : null;
  }
  return null;
}

/** `rows` with `row` added: past YARD_CHARTS_MOST a raised chart's row goes first, the oldest of them. @param {ChartRow[]} rows @param {ChartRow} row */
function chartsWith(rows, row) {
  const out = [...rows, row];
  while (out.length > YARD_CHARTS_MOST) {
    const i = out.findIndex((c) => c[1] === 1);
    out.splice(i >= 0 ? i : 0, 1);
  }
  return out;
}

/**
 * A chart read: the piece the act names, held in one of the character's lists, leaves it, and its seed is kept in
 * the record unless it is there already. Charts read and not raised are as many as the captain's own charts mark.
 * @param {any} entity @param {any} a
 */
function chartRead(entity, a) {
  if (!sessionSeed(a?.r)) return refused();
  const at = chartPiece(entity, a.u);
  if (!at) return unheld();
  const seed = (Number(at.it.message) || 0) >>> 0;
  const rows = yardChartsOf(entity);
  const known = rows.some((c) => c[0] === seed);
  if (!known && rows.filter((c) => c[1] === 0).length >= CHARTS_MAX) return chartsFull();
  at.list.splice(at.list.indexOf(at.it), 1);
  if (!known) entity.yardCharts = chartsWith(rows, [seed, 0]);
  return DONE;
}

/**
 * A cache raised off chart seed `s`: a chart the record holds unraised, marked raised, its gold paid at the character's
 * level and its strongbox lots rolled on the home's seed into the pack (the lots' coin into the purse).
 * @param {any} entity @param {any} a
 */
function cacheRaise(entity, a) {
  if (!sessionSeed(a?.r)) return refused();
  const rows = yardChartsOf(entity);
  const i = rows.findIndex((c) => c[0] === a.s >>> 0 && c[1] === 0);
  if (i < 0) return noCache();
  rows[i] = [rows[i][0], 1];
  entity.yardCharts = rows;
  const level = Math.max(1, Math.floor(Number(entity.level) || 1));
  let gold = cacheGold(a.s, level);
  const rolls = seededRolls(`craft:cacheRaise:${a.r}`);
  const who = { level, gender: entity.gender, luck: liveStat(entity, 'luck'), rolls };
  for (let n = 0; n < CACHE_LOTS; n++)
    for (const it of holdLots(STRONGBOX_KEY, STRONGBOX_RARITY_TIER, who)) {
      if (isGoldPieces(it)) gold += Math.max(0, Math.floor(Number(it.stackCount) || 0));
      else addItem(entity.items, it);
    }
  addGold(entity, gold);
  return DONE;
}

/** A delivery's row: the board offer's id, its port's key, its pay, and 0 open, 1 asked before the seat stood by
 *  that port, 2 paid. @typedef {[string, string, number, 0 | 1 | 2]} JobRow */

/** The days about the judge's own a board's offer is taken on: a page's day turns at its own moment. */
const DAY_SLACK = 1;
/** The most offers a board posts, at the highest rank's favour, and each rank's pay on the board. */
const OFFERS_MOST = BOARD_OFFERS + Math.max(...RANK_PERKS.map((p) => p.offers));
const RANK_PAYS = [...new Set(RANK_PERKS.map((p) => p.pay))];

const noJob = () => ({ ok: false, text: t('sea.job.none', 'The harbormaster has no such cargo for you.') });
const notPort = () => ({ ok: false, text: t('yard.exchange.notPort', 'Trade at the exchange in port.') });

/** The record's deliveries, a fresh list. @param {any} entity @returns {JobRow[]} */
export const yardJobsOf = (entity) =>
  Array.isArray(entity?.yardJobs) ? entity.yardJobs.map((/** @type {JobRow} */ c) => /** @type {JobRow} */ ([c[0], c[1], c[2], c[3]])) : [];

/** A port key's map pixel. @param {string} k */
const pixelOf = (k) => {
  const m = /^(-?\d{1,5}),(-?\d{1,5})$/.exec(k);
  return m ? { px: Number(m[1]), py: Number(m[2]) } : null;
};
/** An offer's id read (harbourBoard.js boardFor): its port's key, its board's day and its place. @param {string} id */
export function jobParts(id) {
  const i = id.lastIndexOf(':');
  const j = id.lastIndexOf(':', i - 1);
  return { port: id.slice(0, j), day: Number(id.slice(j + 1, i)), n: Number(id.slice(i + 1)) };
}
/** Today on the realm's clock, the boards' day. */
const today = () => Math.floor(sharedClassicMinutes(Date.now()) / 1440);

/**
 * Whether offer `id` can be a delivery to port `to` for `pay` at the character's `level`: its board posts a delivery in
 * that place on a day about today, the port lies as far as a cargo goes, and the pay is the board's at some rank's
 * favour. The board's ports and its sea are the page's map, so which port it names is the board's word.
 * @param {string} id @param {string} to @param {number} pay @param {number} level
 */
export function deliveryOffer(id, to, pay, level) {
  const { port, day, n } = jobParts(id);
  const from = pixelOf(port);
  const dest = pixelOf(to);
  if (!from || !dest || to === port || n >= OFFERS_MOST * 3 || Math.abs(day - today()) > DAY_SLACK) return false;
  if (boardStream({ key: port }, day).kinds[n % HARBOUR_CONTRACT_KINDS.length] !== 'delivery') return false;
  const px = Math.max(Math.abs(from.px - dest.px), Math.abs(from.py - dest.py));
  return px >= DELIVERY_PX_MIN && RANK_PAYS.some((p) => payOf('delivery', { level, px, pay: p }) === pay);
}

/** Whether act `a` is asked by port `k`: its seat a town, a building or the road's cell by it, or no seat (the page's
 *  own run). @param {any} a @param {string} k */
function seatedBy(a, k) {
  const place = actPlaceOf(a);
  if (place === null) return true;
  return !!place && place.kind !== 'dungeon' && !!portOfPlace(place, k);
}

/** The level a board prices a delivery at. @param {any} entity */
const levelOf = (entity) => Math.max(1, Math.floor(Number(entity.level) || 1));

/**
 * A delivery taken: offer `o` to port `t` for `p`, at the port that posted it. A paid row whose board is past goes,
 * and past the most contracts a captain holds the oldest open one, given up on a page that no longer holds it. A paid
 * row stays while its board can still be taken from, so no offer is paid twice: a record full of them takes no more.
 * @param {any} entity @param {any} a
 */
function jobTake(entity, a) {
  const { port } = jobParts(a.o);
  if (!seatedBy(a, port)) return notPort();
  if (!deliveryOffer(a.o, a.t, a.p, levelOf(entity))) return noJob();
  let rows = yardJobsOf(entity);
  if (rows.some((c) => c[0] === a.o)) return noJob();
  rows = rows.filter((c) => c[3] !== 2 || jobParts(c[0]).day >= today() - DAY_SLACK);
  while (rows.filter((c) => c[3] !== 2).length >= CONTRACTS_MAX) rows.splice(rows.findIndex((c) => c[3] !== 2), 1);
  if (rows.length >= YARD_JOBS_MOST) return noJob();
  rows.push([a.o, a.t, a.p, 0]);
  entity.yardJobs = rows;
  return DONE;
}

/**
 * The realm's day a delivery's term has run out on: the board's term for the way from its port to the one it is for,
 * from the last day its offer could be taken on. @param {JobRow} row
 */
export function jobDueDay(row) {
  const { port, day } = jobParts(row[0]);
  const from = pixelOf(port);
  const to = pixelOf(row[1]);
  if (!from || !to) return -Infinity;
  const px = Math.max(Math.abs(from.px - to.px), Math.abs(from.py - to.py));
  return day + DAY_SLACK + 1 + DELIVERY_DAYS_BASE + Math.ceil(px / DELIVERY_PX_DAY);
}

/**
 * A delivery handed over: an open one of the record, paid once where the seat stands by its port. Asked from anywhere
 * else it is kept (state 1), and the home asks it again at the seat by its port (server/src/homeSeaJobs.js). One first
 * asked past its term is refused; one kept within it is paid when the seat is there.
 * @param {any} entity @param {any} a
 */
function jobDone(entity, a) {
  const rows = yardJobsOf(entity);
  const row = rows.find((c) => c[0] === a.o && c[3] !== 2);
  if (!row) return noJob();
  if (row[3] === 0 && today() >= jobDueDay(row)) return termOut();
  if (!seatedBy(a, row[1])) {
    row[3] = 1;
    entity.yardJobs = rows;
    return { ok: true, text: t('sea.job.kept', 'The harbormaster will pay when you reach the port.') };
  }
  row[3] = 2;
  entity.yardJobs = rows;
  yardPaid(entity, row[2]);
  return DONE;
}

/** A delivery given up, lost with its ship or out of its term: an open one of the record, gone unpaid. @param {any} entity @param {any} a */
function jobDrop(entity, a) {
  const rows = yardJobsOf(entity);
  const i = rows.findIndex((c) => c[0] === a.o && c[3] !== 2);
  if (i < 0) return noJob();
  rows.splice(i, 1);
  entity.yardJobs = rows;
  return DONE;
}

/** The sea's rules (realmActRules.js). */
export const SEA_RULES = Object.freeze({ chartRead, cacheRaise, jobTake, jobDone, jobDrop, ...SEA_FIGHT_RULES, ...SEA_TASK_RULES });
