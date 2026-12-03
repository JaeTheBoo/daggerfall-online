// @ts-check
// A thread's tally for the staff's measure (src/net/metricsLaw.js): the counters and events of what happens on it,
// kept in memory and handed on when asked. Each thread has its own (STAFF_METRICS, which the game server's setup hands
// each room worker); a room worker's goes to the main thread with its report, and the main thread's is the minute's.
// Off, every call here returns at its first line, so a place that counts costs one test where the thing happens.
import { createMetricTally, METRIC_EVENT_KINDS, METRIC_DETAIL_MAX } from '../../src/net/metricsLaw.js';

/** The most events alike in kind, why and room one account tells between two takes: a flood from one seat fills no minute. */
export const SEAT_EVENTS_MOST = 12;
/** The most characters of an error's message an event carries. */
export const ERROR_WORDS_MAX = 200;

/** The counter each kind of event adds to, by its why; a death adds to one key, and the rest count under `events`. */
const KEY_OF = Object.freeze({
  cheat: (/** @type {string} */ w) => `cheat.${w}`,
  watch: (/** @type {string} */ w) => `watch.${w}`,
  move: (/** @type {string} */ w) => `move.${w}`,
  vitals: (/** @type {string} */ w) => `vitals.${w}`,
  death: () => 'deaths',
  slow: () => 'events.slow',
  error: () => 'events.error',
});
const ID_RE = /^[A-Za-z0-9_-]{1,64}$/;
const ROOM_RE = /^[a-z]+:[A-Za-z0-9.,_-]{1,80}$/;

/** @type {ReturnType<typeof createMetricTally> | null} */
let tally = null;
/** Since the last take: the events told, by what makes two alike, and how many each account told. */
let told = new Set();
/** @type {Map<string, number>} */
let byAccount = new Map();
/** @type {(() => number)} */
let wall = Date.now;

/** A why as a key and an event carry it: lower case, a dash for anything else, at most 32 characters. @param {unknown} why */
export const whyWord = (why) =>
  String(why ?? '')
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '')
    .slice(0, 32) || 'unknown';

/**
 * Sets this thread's measure: `on` starts a tally, anything else ends it. `now` is the wall clock an event is stamped by.
 * @param {unknown} mode @param {{ now?: () => number }} [o]
 */
export function setMeasure(mode, { now = Date.now } = {}) {
  tally = mode === 'on' ? createMetricTally() : null;
  told = new Set();
  byAccount = new Map();
  wall = now;
}

/** Whether this thread measures. */
export const measureOn = () => tally !== null;

/** Adds `n` to counter `key`. @param {string} key @param {number} [n] */
export function count(key, n = 1) {
  if (tally) tally.add(key, n);
}

/** A gauge's newest reading, and its largest. @param {string} key @param {number} v */
export function gauge(key, v) {
  if (tally) tally.set(key, v);
}
/** @param {string} key @param {number} v */
export function gaugeMost(key, v) {
  if (tally) tally.most(key, v);
}

/** A take the rooms' loot granted: one take, and its gold or its piece. @param {number} gold */
export function tookLoot(gold) {
  if (!tally) return;
  tally.add('loot.takes', 1);
  if (gold > 0) tally.add('loot.gold', gold);
  else tally.add('loot.pieces', 1);
}

/** An event into the tally, past one account's share of a take. @param {any} e */
function keep(e) {
  if (!tally) return;
  const same = `${e.k}\n${e.w}\n${e.c ?? ''}\n${e.r ?? ''}`;
  if (!told.has(same)) {
    const who = e.a ?? e.c ?? null;
    const had = who == null ? 0 : (byAccount.get(who) ?? 0);
    if (had >= SEAT_EVENTS_MOST) return void tally.add('events.dropped', e.n ?? 1);
    if (who != null) byAccount.set(who, had + 1);
    told.add(same);
  }
  tally.event(e);
}

/** A small plain object of numbers and short words, cut to what an event's detail may carry, or undefined. @param {any} d */
function detailOf(d) {
  if (!d || typeof d !== 'object') return undefined;
  /** @type {Record<string, number | string>} */
  const out = {};
  for (const [k, v] of Object.entries(d)) {
    if (typeof v === 'number' && Number.isFinite(v)) out[k] = Math.round(v * 100) / 100;
    else if (typeof v === 'string' && v) out[k] = v.slice(0, ERROR_WORDS_MAX);
  }
  return Object.keys(out).length && JSON.stringify(out).length <= METRIC_DETAIL_MAX ? out : undefined;
}

/**
 * One thing worth a dot on the staff's map: counted under its kind's key, and told as an event of `kind` and `why`
 * for `seat` (its character, account and room where it has them; a bare `{ roomKey }` for a room alone; null for the
 * thread), with `d` a few numbers that say what happened. `n` such things at once count as `n`.
 * @param {keyof typeof KEY_OF} kind @param {unknown} why @param {any} [seat] @param {any} [d] @param {number} [n]
 */
export function tell(kind, why, seat = null, d = null, n = 1) {
  if (!tally || !Object.hasOwn(METRIC_EVENT_KINDS, kind)) return;
  const w = whyWord(why);
  tally.add(KEY_OF[kind](w), n);
  /** @type {any} */
  const e = { at: wall(), k: kind, w };
  if (typeof seat?.ci === 'string' && ID_RE.test(seat.ci)) e.c = seat.ci;
  if (typeof seat?.account === 'string' && ID_RE.test(seat.account)) e.a = seat.account;
  if (typeof seat?.roomKey === 'string' && ROOM_RE.test(seat.roomKey)) e.r = seat.roomKey;
  if (n > 1) e.n = n;
  const detail = detailOf(d);
  if (detail) e.d = detail;
  keep(e);
}

/** A thrown thing as an error's event carries it: its message, cut short. @param {unknown} e */
export const errorWords = (e) => String(/** @type {any} */ (e)?.message ?? e).slice(0, ERROR_WORDS_MAX);

/** A fault a thread caught at its top: an `error` event of that kind, with the message. @param {string} kind @param {unknown} e @param {string | null} [roomKey] */
export function tellError(kind, e, roomKey = null) {
  if (tally) tell('error', kind, roomKey ? { roomKey } : null, { m: errorWords(e) });
}

/**
 * What another thread's tally took, added to this one: its counters summed, its events told as its own were.
 * @param {{ rows?: [string, number][], ev?: any[] } | null | undefined} taken
 */
export function mergeMeasure(taken) {
  if (!tally || !taken) return;
  for (const row of taken.rows ?? []) if (Array.isArray(row) && typeof row[0] === 'string' && Number.isFinite(row[1])) tally.add(row[0], row[1]);
  for (const e of taken.ev ?? []) if (e && typeof e === 'object') keep(e);
}

/**
 * This thread's tally since the last take, `{ rows, ev }`, and a fresh start; null where it measures nothing. Each
 * event of a room is given the room's pixel by `pixelOf`, where one is known.
 * @param {((roomKey: string) => [number, number] | null) | null} [pixelOf]
 */
export function takeMeasure(pixelOf = null) {
  if (!tally) return null;
  const taken = tally.take();
  told = new Set();
  byAccount = new Map();
  if (pixelOf) {
    for (const e of taken.ev) {
      if (e.r === undefined || e.x != null) continue;
      const p = pixelOf(e.r);
      if (p) [e.x, e.y] = p;
    }
  }
  return taken;
}
