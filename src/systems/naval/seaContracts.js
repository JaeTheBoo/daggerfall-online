// @ts-check
// A captain's open harbour contracts of every kind, as the board's law counts them (harbourBoard.js CONTRACTS_MAX, the
// old game's three): the record's deliveries (`yardJobs`) and its other contracts (`seaFights` `c`) together, each
// while its term can run. A row past its term is none a captain holds: it can be neither handed over nor done. Pure.
import { t } from '../textManager.js';
import { sharedClassicMinutes } from '../../net/wire.js';
import { CONTRACTS_MAX, DELIVERY_DAYS_BASE, DELIVERY_PX_DAY, TERM_DAYS } from './harbourBoard.js';

/** A task's kind as the record keeps it. */
export const TASK_KINDS = Object.freeze(['bounty', 'hunt', 'salvage', 'survey']);
/** How long past its term a deed still counts, in the realm's minutes: a page's clock turns at its own moment. */
export const TERM_SLACK_MIN = 60;
/** The days about the judge's own a board's offer is taken on: a page's day turns at its own moment. */
export const OFFER_DAY_SLACK = 1;

/** The realm's minute. */
const minuteNow = () => Math.floor(sharedClassicMinutes(Date.now()));

/** The refusal of a contract past the most a captain holds. */
export const contractsFull = () => ({ ok: false, text: t('sea.contracts.full', 'You hold {n} contracts already.', { n: CONTRACTS_MAX }) });

/** A port key's map pixel. @param {string} k */
const pixelOf = (k) => {
  const m = /^(-?\d{1,5}),(-?\d{1,5})$/.exec(k);
  return m ? { px: Number(m[1]), py: Number(m[2]) } : null;
};

/**
 * The realm's day a delivery's term has run out on: the board's term for the way from its port to the one it is for,
 * from the last day its offer could be taken on. @param {[string, string, number, number]} row
 */
export function jobDueDay(row) {
  const i = row[0].lastIndexOf(':');
  const j = row[0].lastIndexOf(':', i - 1);
  const from = pixelOf(row[0].slice(0, j));
  const to = pixelOf(row[1]);
  if (!from || !to) return -Infinity;
  const px = Math.max(Math.abs(from.px - to.px), Math.abs(from.py - to.py));
  return Number(row[0].slice(j + 1, i)) + OFFER_DAY_SLACK + 1 + DELIVERY_DAYS_BASE + Math.ceil(px / DELIVERY_PX_DAY);
}

/** Whether task row `r` is within its term at the realm's minute `now`. @param {any[]} r @param {number} now */
export const taskInTerm = (r, now) => now <= r[7] + /** @type {any} */ (TERM_DAYS)[TASK_KINDS[r[1]]] * 1440 + TERM_SLACK_MIN;

/**
 * How many contracts a record holds: its deliveries `jobs` not yet paid, within their term, and its other contracts
 * `tasks` open within theirs. @param {any[]} jobs @param {any[]} tasks
 */
export function contractsOpen(jobs, tasks) {
  const now = minuteNow();
  const day = Math.floor(now / 1440);
  return jobs.filter((c) => c[3] !== 2 && day < jobDueDay(c)).length + tasks.filter((r) => r[5] === 0 && taskInTerm(r, now)).length;
}
