// @ts-check
// The sea's acts where the server holds the fleet (`ownMode` `fleet:server`). A treasure chart is a piece the home
// holds: read, it leaves the pack and its seed goes into the server's record of charts (`yardCharts`, `[seed, raised]`
// rows); its cache is raised only off a chart the record holds unraised, once, and the judge pays the chart's own gold
// and rolls its two strongbox lots on the home's seed. The pieces move in the act's answer as a craft's do
// (net/realm/craftBook.js), so the cache's lots arrive proved and the chart is gone wherever the page shows it. Pure.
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

/** The sea's rules (realmActRules.js). */
export const SEA_RULES = Object.freeze({ chartRead, cacheRaise });
