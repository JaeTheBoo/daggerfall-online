// @ts-check
// The staff's measure of the servers, kept and served (its shapes are src/net/metricsLaw.js). The game server and the
// relay's homes each post one batch a minute at their own door; a batch is written whole or not at all, and one told
// twice is kept once. Counters are kept by the minute and, once an hour can no longer change, by the hour, so a year's
// graph reads a few thousand rows. Events and rooms are kept as told. The reads are the admins' alone (index.js asks
// who). All of it is off unless STAFF_METRICS is `on`: the name METRICS is the request counter's binding here.
import {
  metricsFromEnv,
  metricBatchOk,
  metricKeyOk,
  metricJoinOf,
  METRIC_EVENT_KINDS,
  METRIC_MINUTE_MS,
  METRIC_MAX_AGE_MS,
  METRIC_AHEAD_MS,
} from '../../src/net/metricsLaw.js';
import { openGsMetrics } from '../../src/net/gsMetricsLaw.js';
import { gsGrantAudienceOf } from '../../src/net/gsGrantLaw.js';
import { grantKeyOf } from './gsGrants.js';
import { displayName } from './accounts.js';

const HOUR_MS = 3_600_000;
const DAY_MS = 24 * HOUR_MS;

/** How long each is kept: a minute's counters, an hour's, an event, a room's minute, a batch's id. */
export const METRIC_MINUTES_KEEP_MS = 35 * DAY_MS;
export const METRIC_HOURS_KEEP_MS = 400 * DAY_MS;
export const METRIC_EVENTS_KEEP_MS = 30 * DAY_MS;
export const METRIC_ROOMS_KEEP_MS = 7 * DAY_MS;
export const METRIC_BATCHES_KEEP_MS = DAY_MS;
/** An hour is final once no batch the door takes can name a minute of it. */
export const METRIC_HOUR_FINAL_MS = METRIC_MAX_AGE_MS + 2 * METRIC_MINUTE_MS;
/** The hours one sweep rolls up at most; a longer backlog goes on at the next. */
export const METRIC_HOURS_A_SWEEP = 48;

/** The longest span a read takes: a series by the hour, a series by the minute, events and rooms. */
export const SERIES_SPAN_MAX_MS = 400 * DAY_MS;
export const SERIES_MINUTE_SPAN_MAX_MS = 7 * DAY_MS;
export const EVENTS_SPAN_MAX_MS = 31 * DAY_MS;
/** A series' most words asked, most keys answered once a stem is opened, most points in all, and the span a read
 *  takes when it names none. */
export const SERIES_KEYS_MAX = 40;
export const SERIES_FOUND_MAX = 150;
export const SERIES_POINTS_MAX = 20_000;
export const SPAN_DEFAULT_MS = HOUR_MS;
/** An events read's page: what it answers when it names none, and at most. */
export const EVENTS_LIMIT = 200;
export const EVENTS_LIMIT_MAX = 2000;
/** The rooms one read answers. */
export const ROOMS_MAX = 400;
/** The newest gauges are read from a minute this old, so every teller's batch for it has come; and no older than this. */
export const HEAD_SETTLE_MS = 90_000;
export const HEAD_WINDOW_MS = 30 * METRIC_MINUTE_MS;

const ROW_ROWS = 48; // two binds a row and two shared, under D1's hundred
const EVENT_ROWS = 8; // eleven binds a row and one shared
const ROOM_ROWS = 12; // eight binds a row and one shared
const NAME_IDS = 90;
const KEY_BINDS_MAX = 90; // a key named is one bind and a stem three, with a read's own three under D1's hundred
const chunks = (/** @type {any[]} */ list, /** @type {number} */ size) =>
  Array.from({ length: Math.ceil(list.length / size) }, (_, i) => list.slice(i * size, (i + 1) * size));
const marks = (/** @type {number} */ count, /** @type {number} */ from) =>
  Array.from({ length: count }, (_, i) => `?${from + i}`).join(', ');
const hourOf = (/** @type {number} */ ms) => Math.floor(ms / HOUR_MS) * HOUR_MS;
const round3 = (/** @type {number} */ v) => Math.round(v * 1000) / 1000;

/** Whether this service keeps and serves the measure: STAFF_METRICS is `on`. Any other word is off here. */
export function metricsOn(/** @type {any} */ env) {
  try {
    return metricsFromEnv(env?.STAFF_METRICS) === 'on';
  } catch {
    return false;
  }
}

/**
 * A BATCH KEPT, in one transaction: its id, its counters added to their minute, its events and its rooms. Answers
 * `{ ok, rows, ev, rooms }`, or `{ ok, known }` for an id kept already, which writes nothing. The batch is one the
 * law passed (metricBatchOk). An event's time is held near the batch's minute, so none stands in the future.
 * @param {{ db: any }} ctx @param {any} batch @param {number} nowMs
 */
export async function keepMetricBatch({ db }, batch, nowMs) {
  const kept = () => db.prepare('SELECT 1 AS n FROM metric_batches WHERE id = ?1').bind(batch.id).first();
  if (await kept()) return { ok: true, known: true };
  /** @type {Map<string, number>} */
  const nums = new Map();
  for (const [k, v] of batch.rows ?? []) {
    const had = nums.get(k);
    nums.set(k, had === undefined ? v : metricJoinOf(k) === 'gauge' ? Math.max(had, v) : had + v);
  }
  const events = batch.ev ?? [];
  const rooms = batch.rooms ?? [];
  const low = batch.minute - METRIC_MAX_AGE_MS;
  const high = batch.minute + METRIC_MINUTE_MS + METRIC_AHEAD_MS;
  const steps = [
    db.prepare('INSERT INTO metric_batches (id, src, at) VALUES (?1, ?2, ?3)').bind(batch.id, batch.src, nowMs),
    ...chunks([...nums.entries()], ROW_ROWS).map((part) =>
      db
        .prepare(
          `INSERT INTO metric_minutes (minute, src, k, v, n, most) VALUES ${part
            .map((_, i) => `(?1, ?2, ?${3 + 2 * i}, ?${4 + 2 * i}, 1, ?${4 + 2 * i})`)
            .join(
              ', ',
            )} ON CONFLICT (minute, src, k) DO UPDATE SET v = v + excluded.v, n = n + 1, most = MAX(most, excluded.most)`,
        )
        .bind(batch.minute, batch.src, ...part.flat()),
    ),
    ...chunks(events, EVENT_ROWS).map((part) =>
      db
        .prepare(
          `INSERT INTO metric_events (src, at, k, w, sev, c, a, r, x, y, n, d) VALUES ${part
            .map((_, i) => `(?1, ${marks(11, 2 + 11 * i)})`)
            .join(', ')}`,
        )
        .bind(
          batch.src,
          ...part.flatMap((/** @type {any} */ e) => [
            Math.min(high, Math.max(low, e.at)),
            e.k,
            e.w,
            METRIC_EVENT_KINDS[/** @type {keyof typeof METRIC_EVENT_KINDS} */ (e.k)],
            e.c ?? null,
            e.a ?? null,
            e.r ?? null,
            e.x ?? null,
            e.y ?? null,
            e.n ?? 1,
            e.d === undefined ? null : JSON.stringify(e.d),
          ]),
        ),
    ),
    ...chunks(rooms, ROOM_ROWS).map((part) =>
      db
        .prepare(
          `INSERT INTO metric_rooms (minute, room, x, y, seats, foes, tick_ms, tick_most, ticks) VALUES ${part
            .map((_, i) => `(?1, ${marks(8, 2 + 8 * i)})`)
            .join(
              ', ',
            )} ON CONFLICT (minute, room) DO UPDATE SET x = COALESCE(excluded.x, x), y = COALESCE(excluded.y, y),` +
            ' seats = MAX(seats, excluded.seats), foes = MAX(foes, excluded.foes), tick_ms = tick_ms + excluded.tick_ms,' +
            ' tick_most = MAX(tick_most, excluded.tick_most), ticks = ticks + excluded.ticks',
        )
        .bind(batch.minute, ...part.flat()),
    ),
  ];
  try {
    await db.batch(steps);
  } catch (e) {
    // the same batch landing from another process between the read and the write: its id's own row refused this one whole
    if (await kept()) return { ok: true, known: true };
    throw e;
  }
  return { ok: true, rows: nums.size, ev: events.length, rooms: rooms.length };
}

/**
 * THE GAME SERVER'S DOOR: `bytes` opened under the grant feed's key and audience, and kept. Answers keepMetricBatch's
 * word, or `{ error }` as the grant door words it (gs-closed, gs-shape, gs-signature). Never throws for what it was sent.
 * @param {{ db: any, subtle: SubtleCrypto }} ctx @param {any} env @param {Uint8Array} bytes @param {unknown} sig
 * @param {number} [nowMs]
 */
export async function takeGsMetrics(ctx, env, bytes, sig, nowMs = Date.now()) {
  const opened = await openGsMetrics(bytes, sig, await grantKeyOf(env, ctx.subtle), {
    subtle: ctx.subtle,
    nowMs,
    audience: gsGrantAudienceOf(env),
  });
  if ('error' in opened) return opened;
  return keepMetricBatch(ctx, opened.batch, nowMs);
}

/**
 * THE HOMES' DOOR, behind the vault's key (vault.js asks it): `body` a batch whose source is the homes. Answers
 * keepMetricBatch's word, or `{ error: 'metrics-shape' }`.
 * @param {{ db: any }} ctx @param {any} body @param {number} [nowMs]
 */
export async function takeHomeMetrics(ctx, body, nowMs = Date.now()) {
  if (body?.src !== 'home' || !metricBatchOk(body, nowMs)) return { error: 'metrics-shape' };
  return keepMetricBatch(ctx, body, nowMs);
}

const ROLL_SQL =
  'INSERT OR REPLACE INTO metric_hours (hour, k, v, m, most, srcs)' +
  ' SELECT CAST(?1 AS INTEGER), k, SUM(t), COUNT(*), MAX(t), MAX(g) + 2 * MAX(h) FROM (' +
  "SELECT k, minute, SUM(v) AS t, MAX(src = 'gs') AS g, MAX(src = 'home') AS h FROM metric_minutes" +
  ' WHERE minute >= ?1 AND minute < ?2 GROUP BY k, minute) GROUP BY k';

/** Where the hours end: the start of the first hour not rolled up, 0 with none. @param {any} db */
async function rolledEnd(db) {
  const row = await db.prepare('SELECT MAX(hour) AS h FROM metric_hours').first();
  return row?.h == null ? 0 : Number(row.h) + HOUR_MS;
}

/**
 * THE HOURS ROLLED UP: each hour of the minutes that is final and not yet an hour's row, the oldest first, at most
 * `most` of them and while `more()` holds. `from` rolls again from that hour on, for a tool that wrote old minutes.
 * Answers the hours written.
 * @param {{ db: any }} ctx @param {number} nowMs @param {{ most?: number, more?: () => boolean, from?: number | null }} [o]
 */
export async function rollMetricHours(
  { db },
  nowMs,
  { most = METRIC_HOURS_A_SWEEP, more = () => true, from = null } = {},
) {
  let next = from ?? (await rolledEnd(db));
  let n = 0;
  while (n < most && more()) {
    const row = await db.prepare('SELECT MIN(minute) AS m FROM metric_minutes WHERE minute >= ?1').bind(next).first();
    if (row?.m == null) break;
    const hour = hourOf(Number(row.m));
    if (hour + HOUR_MS > nowMs - METRIC_HOUR_FINAL_MS) break;
    await db
      .prepare(ROLL_SQL)
      .bind(hour, hour + HOUR_MS)
      .run();
    next = hour + HOUR_MS;
    n++;
  }
  return n;
}

/** What goes, each past its keep: `[table, sql, keep]`, `?1` the cutoff in ms and `?2` the page. */
export const METRIC_SWEEPS = Object.freeze([
  [
    'metric_events',
    'DELETE FROM metric_events WHERE id IN (SELECT id FROM metric_events WHERE at < ?1 LIMIT ?2)',
    METRIC_EVENTS_KEEP_MS,
  ],
  [
    'metric_rooms',
    'DELETE FROM metric_rooms WHERE (minute, room) IN (SELECT minute, room FROM metric_rooms WHERE minute < ?1 LIMIT ?2)',
    METRIC_ROOMS_KEEP_MS,
  ],
  [
    'metric_batches',
    'DELETE FROM metric_batches WHERE id IN (SELECT id FROM metric_batches WHERE at < ?1 LIMIT ?2)',
    METRIC_BATCHES_KEEP_MS,
  ],
  [
    'metric_minutes',
    'DELETE FROM metric_minutes WHERE (minute, src, k) IN (SELECT minute, src, k FROM metric_minutes WHERE minute < ?1 LIMIT ?2)',
    METRIC_MINUTES_KEEP_MS,
  ],
  [
    'metric_hours',
    'DELETE FROM metric_hours WHERE (hour, k) IN (SELECT hour, k FROM metric_hours WHERE hour < ?1 LIMIT ?2)',
    METRIC_HOURS_KEEP_MS,
  ],
]);
/** The rows one sweep's statement takes, and how often a table is asked again while it took a whole page. */
export const METRIC_SWEEP_ROWS = 5000;
export const METRIC_SWEEP_ROUNDS = 8;

/**
 * THE HOUR'S SWEEP (cron.js): the final hours rolled up, then each table's rows past their keep, a page at a time
 * while `budget()` holds. A minute goes only once its hour is rolled. Nothing while the measure is off. Answers the
 * rows it changed.
 * @param {{ db: any, nowS: number, budget?: () => boolean }} ctx @param {any} env @param {number} [page]
 */
export async function sweepMetrics(ctx, env, page = METRIC_SWEEP_ROWS) {
  if (!metricsOn(env)) return 0;
  const more = ctx.budget ?? (() => true);
  const nowMs = ctx.nowS * 1000;
  let n = await rollMetricHours(ctx, nowMs, { more });
  const rolled = await rolledEnd(ctx.db);
  for (const [table, sql, keep] of METRIC_SWEEPS) {
    const cutoff = table === 'metric_minutes' ? Math.min(nowMs - Number(keep), rolled) : nowMs - Number(keep);
    for (let i = 0; i < METRIC_SWEEP_ROUNDS; i++) {
      const r = await ctx.db.prepare(String(sql)).bind(cutoff, page).run();
      const took = Number(r?.meta?.changes ?? 0);
      n += took;
      if (took < page || !more()) break;
    }
  }
  return n;
}

/** A read's span from its query: `from` and `to` in ms, an hour to now when unnamed; null past `max` or for none. */
function spanOf(/** @type {URLSearchParams} */ q, /** @type {number} */ nowMs, /** @type {number} */ max) {
  const to = q.has('to') ? Number(q.get('to')) : nowMs;
  const from = q.has('from') ? Number(q.get('from')) : to - SPAN_DEFAULT_MS;
  if (!Number.isSafeInteger(from) || !Number.isSafeInteger(to) || from < 0 || to <= from || to - from > max)
    return null;
  return { from, to };
}

const listOf = (/** @type {string | null} */ said) =>
  String(said ?? '')
    .split(',')
    .map((s) => s.trim())
    .filter(Boolean);

/**
 * A series' keys from its list: `exact` the keys named, `under` the ones a trailing `.*` takes with all below them.
 * Null for none, too many, or a word that is no key.
 * @param {string | null} said
 */
function keyAsk(said) {
  const words = [...new Set(listOf(said))];
  if (!words.length || words.length > SERIES_KEYS_MAX) return null;
  /** @type {string[]} */ const exact = [];
  /** @type {string[]} */ const under = [];
  for (const w of words) {
    const stem = w.endsWith('.*') ? w.slice(0, -2) : null;
    if (!metricKeyOk(stem ?? w)) return null;
    (stem ? under : exact).push(stem ?? w);
  }
  if (exact.length + 3 * under.length > KEY_BINDS_MAX) return null;
  return { exact, under };
}

/** The asked keys as SQL over column `k`, its binds from `?at` on: a key named, or a stem and every key under it. */
function keyWhere(/** @type {{ exact: string[], under: string[] }} */ ask, /** @type {number} */ at) {
  /** @type {string[]} */ const parts = [];
  /** @type {string[]} */ const binds = [];
  const named = [...ask.exact, ...ask.under];
  if (named.length) parts.push(`k IN (${marks(named.length, at)})`);
  binds.push(...named);
  for (const stem of ask.under) {
    // every key under a stem sorts between the stem's dot and the character after a dot
    parts.push(`(k >= ?${at + binds.length} AND k < ?${at + binds.length + 1})`);
    binds.push(`${stem}.`, `${stem}/`);
  }
  return { sql: `(${parts.join(' OR ')})`, binds };
}

/** `GET /v1/metrics/now`: when each source last told, and the newest settled minute's gauges, the sources added. */
async function readNow(/** @type {any} */ db, /** @type {number} */ nowMs) {
  const last = (/** @type {string} */ src) =>
    db.prepare('SELECT MAX(at) AS at FROM metric_batches WHERE src = ?1').bind(src);
  const [gs, home, recent] = await db.batch([
    last('gs'),
    last('home'),
    db
      .prepare('SELECT minute, src, k, v FROM metric_minutes WHERE minute >= ?1 AND minute <= ?2')
      .bind(nowMs - HEAD_WINDOW_MS, nowMs + METRIC_AHEAD_MS),
  ]);
  const rows = (recent?.results ?? []).filter((/** @type {any} */ r) => metricJoinOf(r.k) === 'gauge');
  /** @type {Record<string, number | null>} */ const minute = { gs: null, home: null };
  for (const src of Object.keys(minute)) {
    const told = rows.filter((/** @type {any} */ r) => r.src === src).map((/** @type {any} */ r) => Number(r.minute));
    const settled = told.filter((/** @type {number} */ m) => m <= nowMs - HEAD_SETTLE_MS);
    const pick = settled.length ? settled : told;
    if (pick.length) minute[src] = Math.max(...pick);
  }
  /** @type {Record<string, number>} */ const head = {};
  for (const r of rows) if (Number(r.minute) === minute[r.src]) head[r.k] = round3((head[r.k] ?? 0) + Number(r.v));
  const at = (/** @type {any} */ a) => (a?.results?.[0]?.at == null ? null : Number(a.results[0].at));
  return { ok: true, on: true, now: nowMs, last: { gs: at(gs), home: at(home) }, minute, head };
}

/** `GET /v1/metrics/keys`: the keys that have a row in the span, each with its join and who told it. */
async function readKeys(/** @type {any} */ db, /** @type {URLSearchParams} */ q, /** @type {number} */ nowMs) {
  const span = spanOf(q, nowMs, SERIES_SPAN_MAX_MS);
  if (!span) return { error: 'span' };
  const rolled = await rolledEnd(db);
  const [hours, minutes] = await db.batch([
    db
      .prepare(
        'SELECT k, MAX(srcs & 1) AS g, MAX(srcs & 2) AS h FROM metric_hours WHERE hour >= ?1 AND hour < ?2 GROUP BY k',
      )
      .bind(hourOf(span.from), Math.min(span.to, rolled)),
    db
      .prepare(
        "SELECT k, MAX(src = 'gs') AS g, MAX(src = 'home') AS h FROM metric_minutes WHERE minute >= ?1 AND minute < ?2 GROUP BY k",
      )
      .bind(Math.max(span.from - (span.from % METRIC_MINUTE_MS), rolled), span.to),
  ]);
  /** @type {Map<string, number>} */ const told = new Map();
  for (const r of [...(hours?.results ?? []), ...(minutes?.results ?? [])])
    told.set(r.k, (told.get(r.k) ?? 0) | (r.g ? 1 : 0) | (r.h ? 2 : 0));
  const keys = [...told.entries()]
    .sort(([a], [b]) => (a < b ? -1 : 1))
    .map(([k, s]) => ({ k, join: metricJoinOf(k), src: s === 3 ? 'both' : s === 2 ? 'home' : 'gs' }));
  return { ok: true, from: span.from, to: span.to, keys };
}

/**
 * `GET /v1/metrics/series`: each asked key's points `[t, v, most]`, `t` the bucket's start on the clock's own grid.
 * A step of an hour or more reads the hours and, past where they end, the minutes; a shorter one the minutes alone.
 */
async function readSeries(/** @type {any} */ db, /** @type {URLSearchParams} */ q, /** @type {number} */ nowMs) {
  const step = q.has('step') ? Number(q.get('step')) : 1;
  if (!Number.isSafeInteger(step) || step < 1 || step > 1440 || (step >= 60 && step % 60 !== 0))
    return { error: 'step' };
  const hourly = step >= 60;
  const said = spanOf(q, nowMs, hourly ? SERIES_SPAN_MAX_MS : SERIES_MINUTE_SPAN_MAX_MS);
  if (!said) return { error: 'span' };
  const ask = keyAsk(q.get('keys'));
  if (!ask) return { error: 'keys' };
  const stepMs = step * METRIC_MINUTE_MS;
  const from = Math.floor(said.from / stepMs) * stepMs;
  const edge = hourly ? HOUR_MS : METRIC_MINUTE_MS;
  const to = Math.ceil(said.to / edge) * edge;
  if (Math.ceil((to - from) / stepMs) > SERIES_POINTS_MAX) return { error: 'too-many-points' };
  const where = keyWhere(ask, 4);
  const rolled = hourly ? await rolledEnd(db) : 0;
  const minutesFrom = Math.max(from, rolled);
  const b = '(%s / CAST(?3 AS INTEGER)) * CAST(?3 AS INTEGER)';
  const reads = [
    db
      .prepare(
        `SELECT k, b, SUM(t) AS v, COUNT(*) AS m, MAX(t) AS most FROM (SELECT k, minute, ${b.replace('%s', 'minute')} AS b, SUM(v) AS t` +
          ` FROM metric_minutes WHERE minute >= ?1 AND minute < ?2 AND ${where.sql} GROUP BY k, minute) GROUP BY k, b LIMIT ${SERIES_POINTS_MAX + 1}`,
      )
      .bind(minutesFrom, to, stepMs, ...where.binds),
  ];
  if (hourly && rolled > from)
    reads.push(
      db
        .prepare(
          `SELECT k, ${b.replace('%s', 'hour')} AS b, SUM(v) AS v, SUM(m) AS m, MAX(most) AS most FROM metric_hours` +
            ` WHERE hour >= ?1 AND hour < ?2 AND ${where.sql} GROUP BY k, b LIMIT ${SERIES_POINTS_MAX + 1}`,
        )
        .bind(from, Math.min(to, rolled), stepMs, ...where.binds),
    );
  /** @type {Map<string, Map<number, { v: number, m: number, most: number }>>} */
  const found = new Map(ask.exact.map((k) => [k, new Map()]));
  let points = 0;
  for (const answer of await db.batch(reads))
    for (const r of answer?.results ?? []) {
      const of = found.get(r.k) ?? new Map();
      found.set(r.k, of);
      const had = of.get(Number(r.b));
      if (had)
        Object.assign(had, {
          v: had.v + Number(r.v),
          m: had.m + Number(r.m),
          most: Math.max(had.most, Number(r.most)),
        });
      else {
        of.set(Number(r.b), { v: Number(r.v), m: Number(r.m), most: Number(r.most) });
        points++;
      }
    }
  if (found.size > SERIES_FOUND_MAX) return { error: 'too-many-keys' };
  if (points > SERIES_POINTS_MAX) return { error: 'too-many-points' };
  /** @type {Record<string, { join: string, pts: number[][] }>} */ const keys = {};
  for (const k of [...found.keys()].sort()) {
    const join = metricJoinOf(k);
    const pts = [.../** @type {Map<number, any>} */ (found.get(k)).entries()]
      .sort(([a], [z]) => a - z)
      .map(([t, p]) => [t, round3(join === 'gauge' ? p.v / p.m : p.v), round3(p.most)]);
    keys[k] = { join, pts };
  }
  return { ok: true, from, to, step, keys };
}

const ID_RE = /^[A-Za-z0-9_-]{1,64}$/;
const ROOM_RE = /^[a-z]+:[A-Za-z0-9.,_-]{1,80}$/;

/** The names of `ids` in `table`, as `SELECT ${cols}` answers them, a chunk a statement. */
async function namedRows(/** @type {any} */ db, /** @type {string} */ sql, /** @type {string[]} */ ids) {
  if (!ids.length) return [];
  const answers = await db.batch(
    chunks(ids, NAME_IDS).map((part) => db.prepare(`${sql} (${marks(part.length, 1)})`).bind(...part)),
  );
  return answers.flatMap((/** @type {any} */ a) => a?.results ?? []);
}

/**
 * `GET /v1/metrics/events`: the span's events, the newest first, a page at a time (`before` the last id of the page
 * before). Each carries its ids as told and, where the service knows them, the character's and the account's names.
 * An event that names a character and no account is given the character's.
 */
async function readEvents(/** @type {any} */ db, /** @type {URLSearchParams} */ q, /** @type {number} */ nowMs) {
  const span = spanOf(q, nowMs, EVENTS_SPAN_MAX_MS);
  if (!span) return { error: 'span' };
  const kinds = [...new Set(listOf(q.get('kinds')))];
  if (!kinds.every((k) => Object.hasOwn(METRIC_EVENT_KINDS, k))) return { error: 'kinds' };
  const c = q.get('c');
  const r = q.get('r');
  if ((c !== null && !ID_RE.test(c)) || (r !== null && !ROOM_RE.test(r))) return { error: 'filter' };
  const limit = q.has('limit') ? Number(q.get('limit')) : EVENTS_LIMIT;
  if (!Number.isSafeInteger(limit) || limit < 1) return { error: 'limit' };
  const binds = [span.from, span.to];
  let where = 'at >= ?1 AND at < ?2';
  const also = (/** @type {string} */ sql, /** @type {any[]} */ ...values) => {
    where += ` AND ${sql.replace(/\?/g, () => `?${binds.push(values.shift())}`)}`;
  };
  if (kinds.length) also(`k IN (${kinds.map(() => '?').join(', ')})`, ...kinds);
  if (c !== null) also('c = ?', c);
  if (r !== null) also('r = ?', r);
  if (q.has('before')) {
    const before = Number(q.get('before'));
    const row =
      Number.isSafeInteger(before) && before > 0
        ? await db.prepare('SELECT at FROM metric_events WHERE id = ?1').bind(before).first()
        : null;
    if (!row) return { error: 'before' };
    also('(at < ? OR (at = ? AND id < ?))', row.at, row.at, before);
  }
  const most = Math.min(limit, EVENTS_LIMIT_MAX);
  const got = await db
    .prepare(
      `SELECT id, at, src, k, w, sev, c, a, r, x, y, n, d FROM metric_events WHERE ${where} ORDER BY at DESC, id DESC LIMIT ?${binds.length + 1}`,
    )
    .bind(...binds, most + 1)
    .all();
  const rows = (got?.results ?? []).slice(0, most);
  const chars = await namedRows(db, 'SELECT id, name, player FROM realm_characters WHERE id IN', [
    ...new Set(rows.map((/** @type {any} */ e) => e.c).filter(Boolean)),
  ]);
  const charOf = new Map(chars.map((/** @type {any} */ row) => [row.id, row]));
  const accountOf = (/** @type {any} */ e) => e.a ?? charOf.get(e.c)?.player ?? null;
  const players = await namedRows(db, 'SELECT id, handle, guest_name FROM players WHERE id IN', [
    ...new Set(rows.map(accountOf).filter(Boolean)),
  ]);
  const playerOf = new Map(players.map((/** @type {any} */ row) => [row.id, row]));
  const detail = (/** @type {unknown} */ d) => {
    try {
      return typeof d === 'string' ? JSON.parse(d) : null;
    } catch {
      return null;
    }
  };
  const ev = rows.map((/** @type {any} */ e) => {
    const a = accountOf(e);
    const who = a ? playerOf.get(a) : null;
    return { ...e, a, cn: charOf.get(e.c)?.name ?? null, an: who ? displayName(who) || null : null, d: detail(e.d) };
  });
  return { ok: true, ev, more: (got?.results ?? []).length > most };
}

/** `GET /v1/metrics/rooms`: one row a room over the span, the slowest first and then the fullest. */
async function readRooms(/** @type {any} */ db, /** @type {URLSearchParams} */ q, /** @type {number} */ nowMs) {
  const span = spanOf(q, nowMs, EVENTS_SPAN_MAX_MS);
  if (!span) return { error: 'span' };
  const got = await db
    .prepare(
      'SELECT room AS r, MAX(x) AS x, MAX(y) AS y, MAX(seats) AS seats, MAX(foes) AS foes, SUM(tick_ms) AS tickMs,' +
        ' MAX(tick_most) AS tickMost, SUM(ticks) AS ticks, COUNT(*) AS minutes FROM metric_rooms' +
        ' WHERE minute >= ?1 AND minute < ?2 GROUP BY room ORDER BY tickMs DESC, seats DESC, room LIMIT ?3',
    )
    .bind(span.from, span.to, ROOMS_MAX)
    .all();
  const rooms = (got?.results ?? []).map((/** @type {any} */ row) => ({
    ...row,
    tickMs: round3(row.tickMs),
    tickMost: round3(row.tickMost),
  }));
  return { ok: true, from: span.from, to: span.to, rooms };
}

/**
 * AN ADMIN'S READ of `path` with query `q`: its answer, or `{ error }` (a 400): span, step, keys, too-many-keys,
 * too-many-points, kinds, filter, limit, before. The caller has asked who reads.
 * @param {{ db: any }} ctx @param {string} path @param {URLSearchParams} q @param {number} [nowMs]
 * @returns {Promise<any>}
 */
export async function metricsRead({ db }, path, q, nowMs = Date.now()) {
  if (path === '/v1/metrics/now') return readNow(db, nowMs);
  if (path === '/v1/metrics/keys') return readKeys(db, q, nowMs);
  if (path === '/v1/metrics/series') return readSeries(db, q, nowMs);
  if (path === '/v1/metrics/events') return readEvents(db, q, nowMs);
  if (path === '/v1/metrics/rooms') return readRooms(db, q, nowMs);
  return { error: 'not-found' };
}
