// The judge of the realm acts (src/net/realm/actKinds.js). The relay's homes ask it, over HTTP, to run an act's rule
// on the server's copy of a character's save (actVerdict.js). It listens on 127.0.0.1 alone, on a port apart from the
// players', and hears only a POST to its path that carries GS_JUDGE_KEY: anything else is answered 404 and nothing
// more. The acts run on threads of their own (actPool.js), never on the main thread or a room worker.
import { createServer } from 'node:http';
import { createHash, timingSafeEqual } from 'node:crypto';
import { JUDGE_KEY_HEADER, JUDGE_PATH, JUDGE_BODY_MAX } from '../../src/net/realm/actKinds.js';
import { createActPool, BUSY } from './actPool.js';
import { chapterPullFromEnv } from './chapterPull.js';
import { gemSharePullFromEnv } from './gemSharePull.js';
import { STOCK_PATH, STOCK_BODY_MAX } from '../../src/net/realm/stockBook.js';
import { createStock } from './stock.js';
import { memoryFromEnv } from './roomMemory.js';
import { BOSS_PATH, BOSS_BODY_MAX, readBossAsk } from '../../src/net/bossBlowLaw.js';
import { count } from './measure.js';
import { dayRollReadsFromEnv } from './dayRollReads.js';
import { judgedWithDayRoll } from './vaultDayRoll.js';

/** The one address the judge listens on: its key is all that stands before it. */
export const JUDGE_HOST = '127.0.0.1';
export const JUDGE_PORT = 8791;
export const JUDGE_WORKERS = 2;
/** A key the judge takes: at least 32 characters, each one a header may carry and none a space. */
const KEY_SHAPE = /^[\x21-\x7e]{32,}$/;
/** A request is read whole within this, or dropped: a body comes over 127.0.0.1 in milliseconds. */
const REQUEST_MS = 10_000;
const SIZE = Object.freeze({ status: 413, body: Object.freeze({ ok: false, why: 'size' }) });

const digest = (text) => createHash('sha256').update(text).digest();

/** Whether a header holds `key`, in time that tells nothing of either: both are hashed, so the lengths always match. */
export function keyCheck(key) {
  const want = digest(key);
  return (given) => typeof given === 'string' && timingSafeEqual(digest(given), want);
}

/** An answer that ends its connection, so whatever the request still sends is never read. */
function shut(res, status, body = null) {
  if (!body) return res.writeHead(status, { connection: 'close' }).end();
  return res.writeHead(status, { connection: 'close', 'content-type': 'application/json' }).end(JSON.stringify(body));
}

/** The request's body in a buffer of its own, or null once it passes `max` bytes. */
function readBody(req, max) {
  return new Promise((resolve, reject) => {
    const parts = [];
    let size = 0;
    req.on('data', (chunk) => {
      size += chunk.length;
      if (size > max) {
        req.pause();
        resolve(null);
      } else parts.push(chunk);
    });
    req.on('end', () => {
      const out = new Uint8Array(size);
      let at = 0;
      for (const part of parts) {
        out.set(part, at);
        at += part.length;
      }
      resolve(out);
    });
    req.on('error', reject);
    req.on('close', () => reject(new Error('the request went')));
  });
}

/**
 * A boss room's ask (src/net/bossBlowLaw.js), read whole and answered by `onBoss` on this thread, where the bridge's
 * folds and counts are kept (bossBlows.js). One that does not read is answered 400.
 */
function bossAsked(req, res, onBoss) {
  return readBody(req, BOSS_BODY_MAX)
    .then(async (bytes) => {
      let ask = null;
      try {
        ask = bytes ? readBossAsk(JSON.parse(Buffer.from(bytes).toString('utf8'))) : null;
      } catch {
        ask = null;
      }
      if (!ask) return shut(res, bytes ? 400 : SIZE.status, bytes ? { ok: false, why: 'shape' } : SIZE.body);
      const a = await onBoss(ask);
      return res.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify(a));
    })
    .catch(() => res.destroy());
}

/**
 * Starts the judge on 127.0.0.1:`port` (0 picks a free one) with `workers` threads reading the game's files at
 * `arena2`, resolving once it listens. `bodyMax` bounds a body; `queueMax`, `runMs`, `staleMs` and `worker` go to the
 * pool (actPool.js). Each act refused or failed is one `log` line: its kind, its id and why, never the save. With
 * `stockDir` the places' stock is kept on disk there (stockKeep.js). `dayRolls` reads a rerolled dungeon's day's roll
 * for a delve vault laid in it (vaultDayRoll.js); with none such a vault waits.
 */
export async function createActJudge({ key, port = JUDGE_PORT, workers = JUDGE_WORKERS, arena2 = null, log = console.log, bodyMax = JUDGE_BODY_MAX, stockDir = null, onJourney = null, onGift = null, onBoss = null, dayRolls = null, ...pooled }) {
  if (typeof key !== 'string' || !KEY_SHAPE.test(key)) throw new Error('GS_JUDGE_KEY must be at least 32 characters, none of them a space');
  const keyOk = keyCheck(key);
  const pool = createActPool({ count: workers, arena2, log, ...pooled });
  // the places' stock, rolled on the same threads and kept here (stock.js)
  const stock = createStock({ run: (bytes) => pool.run(bytes), keepDir: stockDir, log });
  const stocked = (req, res) =>
    readBody(req, STOCK_BODY_MAX)
      .then(async (bytes) => {
        let m = null;
        try {
          m = bytes ? JSON.parse(Buffer.from(bytes).toString('utf8')) : null;
        } catch {
          m = null;
        }
        const a = bytes ? await stock.ask(m) : SIZE;
        if (a.status >= 400) log(`stock: ask for ${typeof m?.id === 'string' ? m.id : '-'}: ${a.body?.why ?? '?'}`);
        return res.writeHead(a.status, { 'content-type': 'application/json' }).end(JSON.stringify(a.body));
      })
      .catch(() => res.destroy());
  const said = (a) => {
    count(a.body?.ok ? 'acts.ok' : a.refused ? 'acts.refused' : 'acts.failed');
    if (!a.body.ok) log(`judge: ${a.k ?? '?'} for ${a.id ?? '-'}: ${a.refused ? 'refused' : a.body.why}${a.note ? ` (${a.note})` : ''}`);
  };
  const server = createServer({ requestTimeout: REQUEST_MS, headersTimeout: REQUEST_MS }, (req, res) => {
    const path = (req.url ?? '').split('?', 1)[0];
    if (req.method === 'POST' && path === STOCK_PATH && keyOk(req.headers[JUDGE_KEY_HEADER])) return stocked(req, res);
    // a big boss's room asks the rolls of its blows and tells its boss's blows (bossDoor.js), behind the same key
    if (req.method === 'POST' && path === BOSS_PATH && onBoss && keyOk(req.headers[JUDGE_KEY_HEADER])) return bossAsked(req, res, onBoss);
    if (req.method !== 'POST' || path !== JUDGE_PATH || !keyOk(req.headers[JUDGE_KEY_HEADER])) return shut(res, 404);
    const length = req.headers['content-length'];
    if (length !== undefined && !(Number(length) <= bodyMax)) {
      said(SIZE);
      return shut(res, SIZE.status, SIZE.body);
    }
    if (pool.full) {
      said(BUSY);
      return shut(res, BUSY.status, BUSY.body);
    }
    return readBody(req, bodyMax)
      .then(async (bytes) => {
        const a = bytes ? await judgedWithDayRoll(bytes, { run: pool.run, dayRolls }) : SIZE;
        said(a);
        // a journey let go is time on its character's clock, which the rooms' count of it goes on through (vitalsCarry.js)
        if (a.body?.ok && a.trip && typeof a.id === 'string' && onJourney) onJourney(a.id, a.trip);
        // a session's hours are rounds on its character's count, given to its live seat (judgedGifts.js)
        if (a.body?.ok && a.gift && typeof a.id === 'string' && onGift) onGift(a.id, a.gift);
        if (!bytes) return shut(res, a.status, a.body);
        return res.writeHead(a.status, { 'content-type': 'application/json' }).end(JSON.stringify(a.body));
      })
      .catch(() => res.destroy());
  });
  await new Promise((resolve, reject) => {
    server.once('error', reject);
    server.listen(port, JUDGE_HOST, () => {
      server.off('error', reject);
      resolve(undefined);
    });
  });
  const at = /** @type {import('node:net').AddressInfo} */ (server.address());
  return {
    host: at.address,
    port: at.port,
    /** Settles once every thread has loaded the rules and the game's files. */
    ready: pool.ready,
    /** Tells every thread, and every thread started after, `value` under `post` (actPool.js): the chapter sheet. */
    post: pool.post,
    close: async () => {
      const closed = new Promise((resolve) => server.close(() => resolve(undefined)));
      server.closeAllConnections();
      await pool.close();
      await closed;
      stock.close();
    },
  };
}

/** GS_JUDGE_PORT as a port, JUDGE_PORT when it is unset; another value stops the start. */
export function judgePortFromEnv(raw) {
  if (raw == null || raw === '') return JUDGE_PORT;
  const n = Number(raw);
  if (!Number.isInteger(n) || n < 0 || n > 65535) throw new Error(`GS_JUDGE_PORT must be a port: ${raw}`);
  return n;
}

/** GS_JUDGE_WORKERS as a count of threads, JUDGE_WORKERS when it is unset; another value stops the start. */
export function judgeWorkersFromEnv(raw) {
  if (raw == null || raw === '') return JUDGE_WORKERS;
  const n = Number(raw);
  if (!Number.isInteger(n) || n < 1) throw new Error(`GS_JUDGE_WORKERS must be a count of threads, 1 or more: ${raw}`);
  return n;
}

/**
 * The judge the environment asks for, started, or null when GS_JUDGE_KEY is unset: on GS_JUDGE_PORT, with
 * GS_JUDGE_WORKERS threads reading the game's files at ARENA2_PATH. A key, port or count that is wrong stops the start.
 * With the account service's `url`, its threads hold the chapter sheet and the share of the enemies' gems read from there
 * (chapterPull.js, gemSharePull.js), and a delve vault in a rerolled dungeon is rolled on the day's roll read from there too (vaultDayRoll.js).
 * @param {Record<string, string|undefined>} env @param {{ log?: (line: string) => void, url?: string | null }} [options]
 */
export async function judgeFromEnv(env, { log = console.log, url = null, onJourney = null, onGift = null, onBoss = null } = {}) {
  const key = env.GS_JUDGE_KEY ?? '';
  if (key === '') return null;
  // under GS_MEMORY=on the stock is kept under GS_FEED_DIR beside the rooms (roomMemory.js)
  const stockDir = memoryFromEnv(env.GS_MEMORY) === 'on' && env.GS_FEED_DIR ? `${env.GS_FEED_DIR}/stock` : null;
  const dayRolls = url ? await dayRollReadsFromEnv(env, { url, log }) : null;
  const judge = await createActJudge({ key, port: judgePortFromEnv(env.GS_JUDGE_PORT), workers: judgeWorkersFromEnv(env.GS_JUDGE_WORKERS), arena2: env.ARENA2_PATH || null, log, stockDir, onJourney, onGift, onBoss, dayRolls });
  if (!url) return judge;
  const pulls = await Promise.all([
    chapterPullFromEnv(env, { url, log, post: (wire) => judge.post('chapters', wire) }),
    gemSharePullFromEnv(env, { url, log, post: (share) => judge.post('gemShare', share) }),
  ]);
  return {
    ...judge,
    close: async () => {
      for (const pull of pulls) pull?.close();
      await judge.close();
    },
  };
}
