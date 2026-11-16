// @ts-check
// The staff's measure of the servers: what a server tells the account service once a minute, and the shapes both sides
// hold it to. Three things go: counters (one number a key a minute, the graphs), events (one notable thing each, the
// dots on the staff's map) and rooms (the busiest and slowest rooms of the minute, the hotspots). The game server and
// the characters' homes each tell their own part; the account service keeps them and serves them to its admins. A
// server counts in memory and sends one batch a minute, so the measure costs a tally where a thing happens and
// nothing per frame. Off unless STAFF_METRICS is `on`.

/** STAFF_METRICS: `off` measures nothing and sends nothing; `on` counts and sends. */
export const METRICS_MODES = Object.freeze(['off', 'on']);
/** STAFF_METRICS as its mode, `off` when it is unset; another value stops the start. @param {unknown} raw */
export function metricsFromEnv(raw) {
  const mode = raw == null || raw === '' ? 'off' : String(raw);
  if (!METRICS_MODES.includes(mode)) throw new Error(`STAFF_METRICS must be one of ${METRICS_MODES.join(', ')}: ${mode}`);
  return mode;
}

/** The word a batch names its shape by. */
export const METRICS_VERSION = 'met1';
/** Who tells a batch: the game server, or the homes of a relay. */
export const METRIC_SOURCES = Object.freeze(['gs', 'home']);
/** The length of a counters' window. */
export const METRIC_MINUTE_MS = 60_000;
/** The most a batch holds of each, and the most bytes of an event's detail as JSON. */
export const METRIC_ROWS_MAX = 160;
export const METRIC_EVENTS_MAX = 64;
export const METRIC_ROOMS_MAX = 32;
export const METRIC_DETAIL_MAX = 480;
/** The most events one source tells in a minute; the rest are counted under `events.dropped`. */
export const METRIC_EVENTS_A_MINUTE = 240;
/** The oldest minute a batch may tell, and how far ahead of the service's clock one may stand. */
export const METRIC_MAX_AGE_MS = 30 * 60_000;
export const METRIC_AHEAD_MS = 2 * 60_000;

/**
 * The kinds of event, each with how grave it reads on the map (1 a note, 2 a warning, 3 a fault or a cheat). A kind
 * says what happened; the event's `w` says why in one short word (a flag's name, a refusal's reason).
 */
export const METRIC_EVENT_KINDS = Object.freeze({
  // a forged or unlawful ask the server refused: gold, pieces, an act, a quest, a sale, a blow
  cheat: 3,
  // a watched kind the server bounded and let stand
  watch: 2,
  // movement the server flagged or put back: a wall, a speed, a jump, a place
  move: 2,
  // health or a pool the server cut, or a rise it refused
  vitals: 2,
  // a room whose ticks ran past their budget
  slow: 2,
  // an error a server caught at its top
  error: 3,
  // a character's death
  death: 1,
});

/**
 * The counters' keys, by family: the part before the first dot. A `sum` adds over a minute and over a span; a `gauge`
 * is the minute's own reading, and a span shows its mean and its most. A key past its family is the teller's to name
 * (`gold.in.quest`, `cheat.sale`), in lower case with dots and dashes.
 */
export const METRIC_FAMILIES = Object.freeze({
  // players seated, rooms open, characters at home
  seats: 'gauge',
  rooms: 'gauge',
  homes: 'gauge',
  // the game server's main thread and its workers: busy in hundredths, milliseconds for the rest
  main: 'gauge',
  tick: 'gauge',
  mem: 'gauge',
  // gold the server paid in and took out, by source
  gold: 'sum',
  // loot the server rolled and gave: takes, pieces, gold
  loot: 'sum',
  // what the servers refused or flagged, by kind
  cheat: 'sum',
  watch: 'sum',
  move: 'sum',
  vitals: 'sum',
  // acts and claims answered, deaths, events told and dropped
  acts: 'sum',
  deaths: 'sum',
  events: 'sum',
  // bytes and frames in and out
  net: 'sum',
});

const KEY_RE = /^[a-z][a-z0-9]*(\.[a-z0-9][a-z0-9-]*){0,3}$/;
const WORD_RE = /^[a-z0-9][a-z0-9:._-]{0,47}$/i;
const ID_RE = /^[A-Za-z0-9_-]{1,64}$/;
const ROOM_RE = /^[a-z]+:[A-Za-z0-9.,:+~_-]{1,160}$/;
const finite = (/** @type {unknown} */ v) => typeof v === 'number' && Number.isFinite(v);
const pixel = (/** @type {unknown} */ v) => v == null || (Number.isSafeInteger(v) && Math.abs(/** @type {number} */ (v)) <= 1 << 20);

/** Whether `k` is a counter's key of a family this law names. @param {unknown} k */
export const metricKeyOk = (k) => typeof k === 'string' && k.length <= 64 && KEY_RE.test(k) && Object.hasOwn(METRIC_FAMILIES, k.split('.')[0]);
/** How a key's numbers join over a span: `sum` or `gauge`. @param {string} k */
export const metricJoinOf = (k) => /** @type {Record<string, string>} */ (METRIC_FAMILIES)[k.split('.')[0]] ?? 'sum';

/**
 * Whether `e` is an event: `{ at, k, w, c?, a?, r?, x?, y?, n?, d? }`. `at` its time in ms, `k` its kind, `w` why,
 * `c` the character's id and `a` the account's, `r` the room's key, `x`,`y` the room's pixel on the world's map,
 * `n` how many alike this one stands for, `d` a small plain object of detail.
 * @param {any} e
 */
export function metricEventOk(e) {
  if (!e || typeof e !== 'object' || Array.isArray(e)) return false;
  if (!Number.isSafeInteger(e.at) || e.at <= 0 || !Object.hasOwn(METRIC_EVENT_KINDS, e.k)) return false;
  if (typeof e.w !== 'string' || !WORD_RE.test(e.w)) return false;
  if (e.c !== undefined && !(typeof e.c === 'string' && ID_RE.test(e.c))) return false;
  if (e.a !== undefined && !(typeof e.a === 'string' && ID_RE.test(e.a))) return false;
  if (e.r !== undefined && !(typeof e.r === 'string' && ROOM_RE.test(e.r))) return false;
  if (!pixel(e.x) || !pixel(e.y) || (e.x == null) !== (e.y == null)) return false;
  if (e.n !== undefined && !(Number.isSafeInteger(e.n) && e.n >= 1 && e.n <= 1_000_000)) return false;
  if (e.d === undefined) return true;
  if (!e.d || typeof e.d !== 'object' || Array.isArray(e.d)) return false;
  try {
    return JSON.stringify(e.d).length <= METRIC_DETAIL_MAX;
  } catch {
    return false;
  }
}

/** Whether `r` is a room's row: `[room, x, y, seats, foes, tickMs, tickMost, ticks]`, the pixel null where none is known. @param {any} r */
export function metricRoomOk(r) {
  if (!Array.isArray(r) || r.length !== 8) return false;
  const [room, x, y, ...nums] = r;
  if (typeof room !== 'string' || !ROOM_RE.test(room) || !pixel(x) || !pixel(y) || (x == null) !== (y == null)) return false;
  return nums.every((v) => finite(v) && v >= 0 && v <= 1e9);
}

/**
 * Whether `b` is a batch a source tells: `{ v, src, id, at, minute, rows, ev, rooms }`. `id` names it once (a batch
 * told twice is kept once), `at` when it was sealed, `minute` the minute it counts (ms at the minute's start),
 * `rows` the counters `[key, value][]`, `ev` the events, `rooms` the rooms' rows.
 * @param {any} b @param {number} nowMs
 */
export function metricBatchOk(b, nowMs) {
  if (!b || typeof b !== 'object' || b.v !== METRICS_VERSION || !METRIC_SOURCES.includes(b.src)) return false;
  if (typeof b.id !== 'string' || !/^[0-9a-f]{16}$/.test(b.id) || !Number.isSafeInteger(b.at)) return false;
  if (!Number.isSafeInteger(b.minute) || b.minute % METRIC_MINUTE_MS !== 0) return false;
  if (b.minute < nowMs - METRIC_MAX_AGE_MS || b.minute > nowMs + METRIC_AHEAD_MS) return false;
  const rows = b.rows ?? [];
  const ev = b.ev ?? [];
  const rooms = b.rooms ?? [];
  if (!Array.isArray(rows) || rows.length > METRIC_ROWS_MAX || !Array.isArray(ev) || ev.length > METRIC_EVENTS_MAX) return false;
  if (!Array.isArray(rooms) || rooms.length > METRIC_ROOMS_MAX) return false;
  if (!rows.every((r) => Array.isArray(r) && r.length === 2 && metricKeyOk(r[0]) && finite(r[1]) && Math.abs(r[1]) <= 1e12)) return false;
  return ev.every(metricEventOk) && rooms.every(metricRoomOk);
}

/** The minute `ms` stands in, as the ms of its start. @param {number} ms */
export const metricMinuteOf = (ms) => Math.floor(ms / METRIC_MINUTE_MS) * METRIC_MINUTE_MS;

/**
 * A tally a server keeps in memory between sends: `add(key, n)` sums, `set(key, v)` keeps a gauge's newest reading,
 * `most(key, v)` its largest, `event(e)` keeps an event up to the minute's cap and merges one alike (same kind, why,
 * character and room) into its count. `take()` answers the batch's `{ rows, ev }` and starts again.
 * @param {{ eventsMost?: number }} [o]
 */
export function createMetricTally({ eventsMost = METRIC_EVENTS_A_MINUTE } = {}) {
  /** @type {Map<string, number>} */
  let nums = new Map();
  /** @type {Map<string, any>} */
  let events = new Map();
  let dropped = 0;
  const sameOf = (/** @type {any} */ e) => `${e.k}\n${e.w}\n${e.c ?? ''}\n${e.r ?? ''}`;
  return {
    add(/** @type {string} */ key, n = 1) {
      nums.set(key, (nums.get(key) ?? 0) + n);
    },
    set(/** @type {string} */ key, /** @type {number} */ v) {
      nums.set(key, v);
    },
    most(/** @type {string} */ key, /** @type {number} */ v) {
      nums.set(key, Math.max(nums.get(key) ?? -Infinity, v));
    },
    event(/** @type {any} */ e) {
      const same = sameOf(e);
      const had = events.get(same);
      if (had) had.n = (had.n ?? 1) + (e.n ?? 1);
      else if (events.size < eventsMost) events.set(same, { ...e });
      else dropped += 1;
    },
    take() {
      if (dropped) nums.set('events.dropped', (nums.get('events.dropped') ?? 0) + dropped);
      const rows = [...nums.entries()].filter(([k, v]) => metricKeyOk(k) && Number.isFinite(v));
      const ev = [...events.values()].filter(metricEventOk);
      nums = new Map();
      events = new Map();
      dropped = 0;
      return { rows, ev };
    },
  };
}
