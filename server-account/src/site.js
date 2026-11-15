// @ts-check
// The website's doors on the account service, and its share of the clock, in one place: the Worker's entry and the
// clock each wire this module once, and every site feature is a module of its own behind it.
import { SITE_NEWS_PATH, SITE_STATUS_PATH } from './siteRoutes.js';
import { siteFeedDoor, siteStatusMinute, sweepSiteStatus } from './siteFeeds.js';

/**
 * A DOOR THAT TAKES NO SESSION. Answers `{ body, maxAge }` for a read a browser may keep, or `{ error, status }`.
 * @param {{ db: any, nowS: number }} ctx @param {any} env @param {string} path @param {{ method: string, address: string }} req
 */
export async function siteOpenDoor(ctx, env, path, req) {
  if (path === SITE_NEWS_PATH || path === SITE_STATUS_PATH) return siteFeedDoor(ctx, env, path, req);
  return { error: 'not-found', status: 404 };
}

/** The seconds between two runs of the site's sweeps. */
export const SITE_SWEEP_EVERY_S = 3600;
let swept = 0;

/** Tests stand fresh isolates. */
export function _resetSiteClockForTests() {
  swept = 0;
}

/**
 * ONE FIRING OF THE SITE'S SCHEDULE: each part bounded, none stopping the next, and the sweeps once an hour.
 * Answers what moved. @param {{ db: any, nowS: number, budget: () => boolean }} ctx @param {any} env @param {number} page
 */
export async function siteTick(ctx, env, page) {
  let moved = 0;
  const parts = [() => siteStatusMinute(ctx, env)];
  if (ctx.nowS - swept >= SITE_SWEEP_EVERY_S) {
    parts.push(async () => {
      const gone = await sweepSiteStatus(ctx.db, ctx.nowS, page, env);
      swept = ctx.nowS;
      return gone;
    });
  }
  for (const part of parts) {
    if (!ctx.budget()) break;
    try {
      moved += Number(await part()) || 0;
    } catch (err) {
      console.warn('[site] a part of the firing failed', /** @type {any} */ (err)?.message ?? err);
    }
  }
  return moved;
}
