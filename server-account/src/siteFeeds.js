// @ts-check
// The website's public reads: the news and the servers' status. Neither takes a session, and neither writes: the
// news is written by the operator's workflow, the status by the service's clock. Each answer is kept in the
// isolate for a short while, so a busy page costs the database one read a window however many people open it.
import { PLAY_GRACE_S } from '../../src/net/playClock.js';
import { overAccountRate } from './accounts.js';
import { SITE_NEWS_PATH } from './siteRoutes.js';
import { switchOn } from './siteSwitches.js';
import { keptSlot, keptRead } from './siteKept.js';
import { addressBlock } from './proofDoor.js';

/** The feeds answer only while the owner has them on. */
export const siteFeedsOn = (/** @type {any} */ env) => switchOn(env, 'SITE_FEEDS');
/** The count of accounts at play is a figure of its own to publish. */
export const siteOnlineOn = (/** @type {any} */ env) => switchOn(env, 'SITE_ONLINE');

/** The newest posts one read answers. */
export const SITE_NEWS_MAX = 30;
/** How long an isolate keeps the news, and a browser may. */
export const SITE_NEWS_KEPT_S = 300;
/** How long an isolate keeps the status. */
export const SITE_STATUS_KEPT_S = 30;
/** Reads one address may make a minute. */
export const SITE_READS_MAX = 120;
/** A status row covers this long. */
export const STATUS_BUCKET_S = 300;
/** The days of history the status answers. */
export const STATUS_DAYS = 30;
/** Rows older than this are swept. */
export const STATUS_KEEP_S = 90 * 86400;
/** A database answer slower than this is said as slow. */
export const STATUS_DB_SLOW_MS = 1500;
/** How long the relay is given to answer. */
export const STATUS_RELAY_MS = 3000;

const DAY_S = 86400;
const kept = { news: keptSlot(), status: keptSlot() };
let sampled = -1;

/** Tests stand fresh isolates. */
export function _resetSiteFeedsForTests() {
  kept.news = keptSlot();
  kept.status = keptSlot();
  sampled = -1;
}

/** The newest posts, as the News page reads them. @param {any} db */
export async function siteNews(db) {
  const rows = (await db.prepare('SELECT id, at, update_no, title, notes FROM site_news ORDER BY at DESC, id DESC LIMIT ?1').bind(SITE_NEWS_MAX).all())?.results ?? [];
  return { posts: rows.map((/** @type {any} */ row) => ({ id: row.id, at: row.at, update: row.update_no ?? null, title: row.title, notes: row.notes })) };
}

/**
 * Whether the relay answers its health door: 'ok', 'down', or 'unknown' where the service is not told where it is.
 * Asked through the service binding where the Worker has one, as the staff panel's status is.
 * @param {any} env @param {(url: string, init: any) => Promise<any>} [ask]
 * @returns {Promise<{ state: 'ok'|'down'|'unknown', version: string|null }>}
 */
export async function relayHealth(env, ask = (url, init) => globalThis.fetch(url, init)) {
  const law = env?.RELAY_LAW_URL;
  if (typeof law !== 'string' || !law.startsWith('https://')) return { state: 'unknown', version: null };
  try {
    const url = new URL('/health', law).href;
    const init = { signal: AbortSignal.timeout(STATUS_RELAY_MS) };
    const answer = typeof env.RELAY?.fetch === 'function' ? await env.RELAY.fetch(new Request(url, init)) : await ask(url, init);
    const body = answer.ok ? await answer.json().catch(() => null) : null;
    return body?.ok === true ? { state: 'ok', version: typeof body.version === 'string' ? body.version : null } : { state: 'down', version: null };
  } catch {
    return { state: 'down', version: null };
  }
}

/** How long the database takes to answer the smallest question, or null when it does not. @param {any} db */
async function databaseMs(db) {
  const started = Date.now();
  try {
    await db.prepare('SELECT 1 AS one').first();
    return Date.now() - started;
  } catch {
    return null;
  }
}

/**
 * Each of the last STATUS_DAYS days as `{ day, up, of }`: the five-minute rows that found the database and the relay
 * answering, of the rows the day could hold so far. A day before the first row ever written is left out.
 * @param {any} db @param {number} nowS
 */
export async function statusDays(db, nowS) {
  const today = Math.floor(nowS / DAY_S);
  const from = (today - STATUS_DAYS + 1) * DAY_S;
  const perDay = DAY_S / STATUS_BUCKET_S;
  const rows = (await db.prepare(`SELECT CAST(bucket / ?1 AS INTEGER) AS day, COUNT(*) AS seen, SUM(CASE WHEN relay <> 0 AND db_ms < ?2 THEN 1 ELSE 0 END) AS up
    FROM site_status WHERE bucket >= ?3 GROUP BY day ORDER BY day`).bind(perDay, STATUS_DB_SLOW_MS, Math.floor(from / STATUS_BUCKET_S)).all())?.results ?? [];
  const first = (await db.prepare('SELECT MIN(bucket) AS bucket FROM site_status').first())?.bucket;
  if (!Number.isSafeInteger(first)) return [];
  const byDay = new Map(rows.map((/** @type {any} */ row) => [Number(row.day), row]));
  const days = [];
  for (let day = Math.max(today - STATUS_DAYS + 1, Math.floor((first * STATUS_BUCKET_S) / DAY_S)); day <= today; day++) {
    const start = Math.max(day * DAY_S, first * STATUS_BUCKET_S);
    const end = Math.min((day + 1) * DAY_S, nowS);
    const possible = Math.max(1, Math.floor((end - start) / STATUS_BUCKET_S));
    const up = Math.min(possible, Number(byDay.get(day)?.up ?? 0));
    days.push({ day: new Date(day * DAY_S * 1000).toISOString().slice(0, 10), up, of: possible });
  }
  return days;
}

/** The status now, with its history. @param {{ db: any, nowS: number }} ctx @param {any} env */
export async function siteStatus({ db, nowS }, env) {
  const [dbMs, relay] = await Promise.all([databaseMs(db), relayHealth(env)]);
  let days = [];
  let online = null;
  if (dbMs != null) {
    try {
      days = await statusDays(db, nowS);
      if (siteOnlineOn(env)) online = Number((await db.prepare('SELECT COUNT(*) AS n FROM players WHERE handle IS NOT NULL AND played_at > ?1').bind(nowS - PLAY_GRACE_S).first())?.n ?? 0);
    } catch {
      days = [];
    }
  }
  return {
    at: nowS,
    version: env?.ACCOUNT_VERSION ?? null,
    accounts: dbMs == null ? 'down' : dbMs >= STATUS_DB_SLOW_MS ? 'slow' : 'ok',
    relay: relay.state,
    relayVersion: relay.version,
    online,
    days,
  };
}

/**
 * THE FEEDS' DOOR: `GET /v1/site/news` and `GET /v1/site/status`. Answers `{ body, maxAge }`, or
 * `{ error, status }`. `ctx.later`, where the Worker hands one in, lets a read end after the request that began it.
 * @param {{ db: any, nowS: number, later?: (work: Promise<any>) => void }} ctx @param {any} env @param {string} path
 * @param {{ method: string, address: string }} req
 */
export async function siteFeedDoor(ctx, env, path, { method, address }) {
  if (method !== 'GET') return { error: 'method', status: 405 };
  if (!siteFeedsOn(env)) return { error: 'site-closed', status: 503 };
  if (overAccountRate(`site:${addressBlock(address)}`, ctx.nowS, SITE_READS_MAX, 60)) return { error: 'rate', status: 429 };
  const slot = path === SITE_NEWS_PATH ? 'news' : 'status';
  const maxAge = slot === 'news' ? SITE_NEWS_KEPT_S : SITE_STATUS_KEPT_S;
  const read = () => (slot === 'news' ? siteNews(ctx.db) : siteStatus(ctx, env));
  const body = await keptRead(kept[slot], ctx.nowS, maxAge, read, ctx.later);
  return { body, maxAge };
}

/**
 * THE CLOCK'S SHARE: one status row every five minutes, written once whichever isolate's minute comes first.
 * Answers the rows written. @param {{ db: any, nowS: number }} ctx @param {any} env
 */
export async function siteStatusMinute({ db, nowS }, env) {
  if (!siteFeedsOn(env)) return 0;
  const bucket = Math.floor(nowS / STATUS_BUCKET_S);
  if (bucket === sampled) return 0;
  const [dbMs, relay] = await Promise.all([databaseMs(db), relayHealth(env)]);
  if (dbMs == null) return 0;
  const online = Number((await db.prepare('SELECT COUNT(*) AS n FROM players WHERE handle IS NOT NULL AND played_at > ?1').bind(nowS - PLAY_GRACE_S).first())?.n ?? 0);
  const wrote = await db.prepare('INSERT OR IGNORE INTO site_status (bucket, db_ms, relay, online) VALUES (?1, ?2, ?3, ?4)')
    .bind(bucket, dbMs, relay.state === 'ok' ? 1 : relay.state === 'down' ? 0 : 2, online).run();
  sampled = bucket;
  return Number(wrote?.meta?.changes ?? 0);
}

/** The sweep: status rows past STATUS_KEEP_S, a page at a time; nothing while the feeds are off. @param {any} db @param {number} nowS @param {number} page @param {any} env */
export async function sweepSiteStatus(db, nowS, page, env) {
  if (!siteFeedsOn(env)) return 0;
  const gone = await db.prepare('DELETE FROM site_status WHERE bucket IN (SELECT bucket FROM site_status WHERE bucket < ?1 LIMIT ?2)')
    .bind(Math.floor((nowS - STATUS_KEEP_S) / STATUS_BUCKET_S), page).run();
  return Number(gone?.meta?.changes ?? 0);
}
