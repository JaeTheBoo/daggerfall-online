// @ts-check
// The homes' part of the staff's measure (src/net/metricsLaw.js): one tally for every home of the relay's process,
// told where a home already moves gold or raises a flag, and sent through the vault's door once a minute turns, by
// the next home that does anything. No timer: a process with nothing to do has nothing to tell. Off unless
// STAFF_METRICS is `on` (the relay's METRICS is its own point log), and then a tally and a word a minute is all it
// costs.
import {
  createMetricTally, metricsFromEnv, metricMinuteOf, metricKeyOk, METRICS_VERSION, METRIC_EVENTS_MAX, METRIC_EVENTS_A_MINUTE,
  METRIC_DETAIL_MAX, METRIC_MAX_AGE_MS, METRIC_ROWS_MAX,
} from '../../src/net/metricsLaw.js';
import { VAULT_METRICS_PATH, METRICS_MAX_BYTES } from '../../src/net/gsMetricsLaw.js';
import { leapPixelOk } from '../../src/net/realm/leapLaw.js';
import { isCellRoom } from '../../src/net/wire.js';
import { vaultAsk } from './characterHome.js';
import { askPlace, placeKnown } from './homePace.js';
import { leapBookHeld } from './homeLeap.js';

/** The most counters' keys a process tallies in a minute: a kind past them goes under its family's `other`, so the
 *  names a page makes up never grow a batch or the service's rows. */
const KEYS_A_MINUTE = METRIC_ROWS_MAX - 16;
/** The most events of a minute that are no cheat: the rest of the minute's room is kept for the cheats. */
const MINOR_A_MINUTE = METRIC_EVENTS_A_MINUTE / 2;
/** The steps a room's count is told on the map for; the rest (a step too fast, a jump) are counted alone. */
const STEPS_TOLD = new Set(['back', 'warp', 'anchor', 'stone']);

/** The process's tally and the minute it counts, the homes seen, the batches to try once more, and the minute's own
 *  bounds: the keys tallied, the lesser events kept, the place rooms asked for. */
const proc = {
  /** @type {ReturnType<typeof createMetricTally> | null} */
  tally: null,
  minute: 0,
  /** @type {Map<string, WeakRef<any>>} */
  homes: new Map(),
  /** @type {{ body: string, n: number, minute: number }[]} */
  again: [],
  /** @type {Set<string>} */
  keys: new Set(),
  /** @type {Set<string>} */
  minor: new Set(),
  /** @type {Set<string>} */
  asked: new Set(),
};
/** @typedef {{ h: any, before: any, cs: any[], said: { r?: string, d?: any } | null, answer: any }} Turn */
/** @type {WeakMap<any, Turn>} what each home's turn in hand has said so far */
const turns = new WeakMap();
/** The switch as it was last read, so a frame reads a word and a bad value is logged once. */
let seen = { raw: /** @type {unknown} */ (null), on: false };

const ID_RE = /^[A-Za-z0-9_-]{1,64}$/;
/** The part of a room's key the law takes: an instance's key is cut to the room it is an instance of. */
const ROOM_HEAD = /^[a-z]+:[A-Za-z0-9.,_-]{1,80}/;

/** Whether the measure is on for `env`. A value that is no mode measures nothing and never stops a frame. @param {any} env */
export function metricsOn(env) {
  const raw = env?.STAFF_METRICS;
  if (raw === seen.raw) return seen.on;
  let on = false;
  try {
    on = metricsFromEnv(raw) === 'on';
  } catch {
    console.warn(`metrics: STAFF_METRICS is no mode (${String(raw).slice(0, 24)}): the homes measure nothing`);
  }
  seen = { raw, on };
  return on;
}

/** The process's tally, begun in the minute of its first word. */
function tallyOf() {
  if (!proc.tally) proc.minute = metricMinuteOf(Date.now());
  return (proc.tally ??= createMetricTally());
}
/** A kind's or an act's name as a key's last part: lower case, anything else a dash. @param {unknown} k */
const slug = (k) => String(k ?? '').toLowerCase().replace(/[^a-z0-9-]/g, '-').replace(/^-+/, '').slice(0, 32) || 'other';
/** `n` added under `key`; a key the law refuses, or one past the minute's keys, goes under `other`. @param {string} key */
function add(key, n = 1) {
  if (!Number.isFinite(n) || n === 0) return;
  const known = metricKeyOk(key) && (proc.keys.has(key) || proc.keys.size < KEYS_A_MINUTE);
  const k = known || !key.includes('.') ? key : `${key.slice(0, key.lastIndexOf('.'))}.other`;
  if (!metricKeyOk(k)) return;
  proc.keys.add(k);
  tallyOf().add(k, n);
}
const hex16 = () => [...globalThis.crypto.getRandomValues(new Uint8Array(8))].map((b) => b.toString(16).padStart(2, '0')).join('');

/**
 * The minute closed when it has turned: the homes this process holds read as its gauge, the batches the last flush
 * could not send tried once more, and the minute's counters and events sent, METRIC_EVENTS_MAX events a batch and the
 * rows in the first. @param {any} home the home whose turn found the minute turned @param {number} now
 */
function flushed(home, now) {
  const minute = metricMinuteOf(now);
  if (!proc.tally) return void tallyOf();
  if (minute <= proc.minute) return;
  let held = 0;
  for (const [id, ref] of proc.homes) {
    if (ref.deref()?.held?.id === id) held += 1;
    else proc.homes.delete(id);
  }
  if (held) proc.tally.set('homes', held);
  const { rows, ev } = proc.tally.take();
  const sealed = proc.minute;
  proc.minute = minute;
  proc.keys.clear();
  proc.minor.clear();
  proc.asked.clear();
  const again = proc.again;
  proc.again = [];
  for (const b of again) sent(home, b, now, true);
  for (let i = 0; i < Math.max(ev.length, rows.length ? 1 : 0); i += METRIC_EVENTS_MAX)
    sent(home, sealedBatch(sealed, now, i === 0 ? rows.slice(0, METRIC_ROWS_MAX) : [], ev.slice(i, i + METRIC_EVENTS_MAX)), now, false);
}
/** A batch as it is posted and kept for its second try: its body under one id, and the events it holds. A body past
 *  the door's bytes goes without its events' details. @param {number} minute @param {number} now @param {any[]} rows @param {any[]} ev */
function sealedBatch(minute, now, rows, ev) {
  const batch = { v: METRICS_VERSION, src: 'home', id: hex16(), at: now, minute, rows, ev };
  let body = JSON.stringify(batch);
  if (body.length * 3 > METRICS_MAX_BYTES && new TextEncoder().encode(body).length > METRICS_MAX_BYTES)
    body = JSON.stringify({ ...batch, ev: ev.map(({ d: _d, ...e }) => e) });
  return { body, n: ev.length, minute };
}
/**
 * One batch asked of the vault, unawaited. A failure is tried once more at the next flush under the same id, and
 * after that, or once its minute is older than the service takes, it is dropped and counted.
 * @param {any} home @param {{ body: string, n: number, minute: number }} b @param {number} now @param {boolean} last
 */
function sent(home, b, now, last) {
  const dropped = () => add('events.dropped', Math.max(1, b.n));
  if (now - b.minute > METRIC_MAX_AGE_MS) return dropped();
  const failed = () => (last ? dropped() : void proc.again.push(b));
  const asked = vaultAsk(home.env, VAULT_METRICS_PATH, b.body).then((r) => void (r?.error && failed()), failed);
  home.state?.waitUntil?.(asked);
}

/**
 * `fn`, one turn of a home's queue, wrapped where the measure is on: the minute closed first if it turned, and after
 * the turn each flag it raised told. The record is read before, so a home woken by its frame tells that frame's flags
 * too. Off, `fn` itself. @param {any} home @param {() => any} fn
 */
export function metricsAround(home, fn) {
  if (!metricsOn(home.env)) return fn;
  return async () => {
    /** @type {Turn | null} */
    let turn = null;
    try {
      await home._ready();
      turn = begun(home);
    } catch {
      // a record that will not load is the turn's own to say
    }
    try {
      return await fn();
    } finally {
      if (turn) ended(home, turn);
    }
  };
}
/** @param {any} home @returns {Turn} */
function begun(home) {
  flushed(home, Date.now());
  const h = home.held ?? null;
  if (typeof h?.id === 'string' && typeof WeakRef === 'function' && proc.homes.get(h.id)?.deref() !== home) proc.homes.set(h.id, new WeakRef(home));
  const turn = { h, before: h?.flags ?? null, cs: [], said: null, answer: null };
  turns.set(home, turn);
  return turn;
}
/** @param {any} home @param {Turn} turn */
function ended(home, turn) {
  try {
    turns.delete(home);
    const h = turn.h;
    if (!h || home.held !== h || h.flags === turn.before) return;
    for (const [name, v] of Object.entries(h.flags ?? {})) {
      const n = Number(v) - Number(turn.before?.[name] ?? 0);
      if (!(n > 0)) continue;
      const { k, key, told } = flagKindOf(name);
      add(key, n);
      if (told) event(home, h, k, name, turn, null, n);
    }
  } catch (err) {
    console.warn('metrics: a turn was not told', err);
  }
}

/** The flags an honest page raises by asking before the server holds what it asks on: watched, not cheats. */
const HONEST_FLAGS = new Set(['quest-steps', 'item-arrival']);

/**
 * A flag's kind, its counter, and whether it is told on the map: a step's is movement, a `watch-` or `log-` one is
 * watched, the rest a cheat. @param {string} name
 */
export function flagKindOf(name) {
  const step = /^(?:log-)?step-(.+)$/.exec(name);
  if (step) return { k: 'move', key: `move.${step[1]}`, told: STEPS_TOLD.has(step[1]) };
  if (name.startsWith('watch-')) return { k: 'watch', key: `watch.${name.slice(6)}`, told: true };
  if (name.startsWith('log-')) return { k: 'watch', key: `watch.${name}`, told: true };
  // a flag an honest page raises by asking a moment early is watched, never read as a cheat
  if (HONEST_FLAGS.has(name)) return { k: 'watch', key: `watch.${name}`, told: true };
  return { k: 'cheat', key: `cheat.${name}`, told: true };
}

/** `d` cut to the law's bound: its longest list halved until it fits, then its fields let go. @param {any} d */
function cut(d) {
  if (!d || typeof d !== 'object') return null;
  const out = { ...d };
  for (let tries = 0; tries < 24 && Object.keys(out).length; tries++) {
    if (JSON.stringify(out).length <= METRIC_DETAIL_MAX) return out;
    const lists = Object.entries(out).filter(([, v]) => Array.isArray(v) && v.length > 1);
    const [key, list] = lists.sort((a, b) => JSON.stringify(b[1]).length - JSON.stringify(a[1]).length)[0] ?? [];
    if (key) out[key] = list.slice(0, Math.ceil(list.length / 2));
    else delete out[Object.keys(out).sort((a, b) => JSON.stringify(out[b]).length - JSON.stringify(out[a]).length)[0]];
  }
  return null;
}
/**
 * The map pixel of an event in `room`: the room's own where the relay already holds it, else where the home last
 * heard its character stand. A place room never asked is asked now, once a minute, for the next event; this one
 * waits for nothing. @param {any} home @param {any} h @param {unknown} room
 */
function pixelOf(home, h, room) {
  const known = typeof room === 'string' && !isCellRoom(room) ? placeKnown(room) : null;
  if (known) return known;
  if (typeof room === 'string' && !isCellRoom(room) && known === undefined && !proc.asked.has(room) && proc.asked.size < 64) {
    proc.asked.add(room);
    void askPlace(home.env, room).catch(() => null);
  }
  const stood = h?.heldClock ? leapBookHeld(h)?.s : null;
  return leapPixelOk(stood) ? stood : null;
}
/**
 * One event kept: the character, its account, the room the turn named or its newest seat, the pixel where one is
 * known, and the detail given or the turn's. An event that is no cheat is dropped past half the minute's room.
 * @param {any} home @param {any} h @param {string} k @param {string} w @param {Turn | null | undefined} turn @param {any} d @param {number} [n]
 */
function event(home, h, k, w, turn, d, n = 1) {
  const e = /** @type {any} */ ({ at: Date.now(), k, w: slug(w), ...(n > 1 ? { n: Math.min(n, 1_000_000) } : {}) });
  if (typeof h?.id === 'string' && ID_RE.test(h.id)) e.c = h.id;
  if (typeof h?.player === 'string' && ID_RE.test(h.player)) e.a = h.player;
  const room = typeof turn?.said?.r === 'string' ? turn.said.r : (h?.owned?.rooms ?? []).at(-1);
  const r = typeof room === 'string' ? (ROOM_HEAD.exec(room)?.[0] ?? null) : null;
  if (r) e.r = r;
  const at = pixelOf(home, h, room);
  if (at && Number.isSafeInteger(at[0]) && Number.isSafeInteger(at[1])) [e.x, e.y] = at;
  const answer = turn?.answer ? { t: turn.answer.t, ...(turn.answer.why ? { why: turn.answer.why } : {}) } : {};
  const detail = cut({ ...(d ?? { ...answer, ...(turn?.said?.d ?? {}) }), ...(r && r !== room ? { room: String(room).slice(0, 160) } : {}) });
  if (detail && Object.keys(detail).length) e.d = detail;
  if (k !== 'cheat') {
    const same = `${e.k}\n${e.w}\n${e.c ?? ''}\n${e.r ?? ''}`;
    if (!proc.minor.has(same) && proc.minor.size >= MINOR_A_MINUTE) return add('events.dropped');
    proc.minor.add(same);
  }
  tallyOf().event(e);
}

/** An answer a home told a page: counted, and kept as the turn's last word. A refusal alone is no event. @param {any} home @param {any} msg */
export function metricsAnswer(home, msg) {
  if (!metricsOn(home.env) || (typeof msg?.ok !== 'boolean' && msg?.t !== 'no')) return;
  add(msg.ok === true ? 'acts.ok' : 'acts.refused');
  const turn = turns.get(home);
  if (turn) turn.answer = { t: slug(msg.t), ...(typeof msg.why === 'string' ? { why: msg.why.slice(0, 40) } : {}) };
}
/** The turn's note: the room a frame names and what it said, for the events the turn raises. @param {any} home @param {{ r?: string, d?: any }} note */
export function metricsNote(home, note) {
  const turn = metricsOn(home.env) ? turns.get(home) : null;
  if (turn) turn.said = note;
}

/** Gold a home paid a purse (`in`) or took (`out`) under `kind`. @param {any} home @param {'in' | 'out'} way @param {unknown} kind @param {unknown} c */
export function metricsGold(home, way, kind, c) {
  if (metricsOn(home.env) && Number.isSafeInteger(c) && /** @type {number} */ (c) > 0) add(`gold.${way}.${slug(kind)}`, /** @type {number} */ (c));
}
/** A gain frame's claims as its page asked them, before the home's rules sort them. @param {any} home @param {any[]} cs */
export function metricsClaims(home, cs) {
  const turn = metricsOn(home.env) ? turns.get(home) : null;
  if (turn) turn.cs = cs;
}
/**
 * A gain frame answered: each claim's gold under its kind, the gold the page said it paid out, and the turn's note:
 * each claim's kind, the sum asked, the sum paid and the rule that spoke, the spoken ones first.
 * @param {any} home @param {any[]} rs @param {number} spent
 */
export function metricsGained(home, rs, spent) {
  if (!metricsOn(home.env)) return;
  const turn = turns.get(home);
  const asked = new Map((turn?.cs ?? []).map((c) => [c.i, c]));
  const rows = [];
  for (const r of rs) {
    const c = asked.get(r.i);
    metricsGold(home, 'in', c?.k, r.c);
    rows.push([c?.k ?? '?', c?.c ?? 0, r.c, ...(r.why ? [r.why] : r.again ? ['again'] : [])]);
  }
  metricsGold(home, 'out', 'spend', spent);
  if (turn) turn.said = { d: { cs: [...rows.filter((x) => x.length > 3), ...rows.filter((x) => x.length <= 3)].slice(0, 8) } };
}
/**
 * A pack frame answered: a shelf's price taken, the gold put down for another, and the turn's note: what each rule
 * spoke of and the pieces it named, as the log says them.
 * @param {any} home @param {number} bought @param {number} offered @param {string[]} spoke @param {string[]} named
 */
export function metricsPacked(home, bought, offered, spoke, named) {
  if (!metricsOn(home.env)) return;
  metricsGold(home, 'out', 'buy', bought);
  metricsGold(home, 'out', 'offer', offered);
  const turn = turns.get(home);
  if (turn && spoke.length) turn.said = { d: { spoke: spoke.slice(0, 8), these: named.slice(0, 6) } };
}
/** An act's gold landed, coin and paper together: what it paid in or took out under the act's kind. @param {any} home @param {string} k @param {any} gold */
export function metricsActed(home, k, gold) {
  const c = (Number.isSafeInteger(gold?.c) ? gold.c : 0) + (Number.isSafeInteger(gold?.p) ? gold.p : 0);
  metricsGold(home, c > 0 ? 'in' : 'out', k, Math.abs(c));
}
/** The game server's coin for a batch: loot's gold and the kills' Tribute. @param {any} home @param {number} c @param {number} tribute */
export function metricsLooted(home, c, tribute) {
  metricsGold(home, 'in', 'loot', c - tribute);
  metricsGold(home, 'in', 'tribute', tribute);
}
/** A purse past the home's count: the turn's note, and where the home only watches, gold that came in with no cause. @param {any} home @param {string} mode @param {number} over */
export function metricsPurse(home, mode, over) {
  metricsNote(home, { d: { over } });
  if (mode === 'log') metricsGold(home, 'in', 'over', over);
}
/** A death the server called: counted, its toll as gold taken, and told on the map; a raise gives the toll back. @param {any} home @param {any} h @param {string} k @param {number} owed */
export function metricsDeath(home, h, k, owed) {
  if (!metricsOn(home.env)) return;
  if (k !== 'death') return metricsGold(home, 'in', 'raised', owed);
  add('deaths');
  metricsGold(home, 'out', 'death', owed);
  event(home, h, 'death', 'death', turns.get(home), { gold: owed });
}
/** A sentence a home passed in its prisoner's absence: counted, its fine as gold taken, and told on the map. @param {any} home @param {any} h @param {any} cr the court's record @param {any} own the fine's change */
export function metricsSentenced(home, h, cr, own) {
  if (!metricsOn(home.env)) return;
  add('acts.sentence');
  metricsActed(home, 'sentence', own);
  event(home, h, 'watch', 'sentence', turns.get(home), { o: cr?.o, f: cr?.f, days: cr?.d });
}

/** For the tests: the process's tally as it stands, and a fresh one. */
export const _metricsNow = () => proc;
export function _metricsReset() {
  proc.tally = null;
  proc.minute = 0;
  proc.homes.clear();
  proc.again = [];
  proc.keys.clear();
  proc.minor.clear();
  proc.asked.clear();
  seen = { raw: null, on: false };
}
