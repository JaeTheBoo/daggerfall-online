// @ts-check
// What a realm character's home keeps of the seats that play it, beside its owned copy (server/src/characterHome.js).
// A game server's seat mints a nonce, its record read carries it to the home, and its events carry it back, so the
// home folds only the uses of the seat that read last: one character in many seats earns once. The seat read before
// it keeps the uses it made (`m`) before that read. A copy no seat has read takes the first seat it hears, and a leave
// frees it. A relay referee's use (`r`) folds as it comes. Joins, leaves and the relay's pupil state move no value;
// the pupil state is the playing seat's, ended by its leave, a new seat's read, or that seat gone quiet a while.
import { SWING_SKILLS, REFEREE_CREDITS_MAX, REFEREE_SKILLS } from '../refereeUses.js';

/** A seat's nonce: 16 hex digits, minted by the game server for each seat. */
export const SEAT_NONCE_RE = /^[a-f0-9]{16}$/;
/** The events that say who plays the character: a seat in, a seat out, and the pupil state the relay verified. */
export const SEAT_EVENT_KINDS = Object.freeze(['join', 'leave', 'pupil']);
/** The seats a home keeps as in; past it the one in longest is let go. */
export const SEATS_IN_MAX = 4;
/**
 * How long the seat that plays the copy may go unheard before its pupil state goes: a seat that does anything sends
 * its uses each second, so one this quiet stands still, or its game server stopped and its leave never comes.
 */
export const SEAT_QUIET_MS = 5 * 60_000;
/** The highest skill value a use may be weighed at (src/systems/skillSoftcap.js SKILL_HARD_CAP, pinned by test). */
export const SKILL_WEIGHED_MAX = 200;
/** The highest level a pupil state or a credit may name. */
const LEVEL_MAX = 1000;
/** The skills a relay credit may name beside Critical Strike: a weapon's, or -1 for a weapon it did not know. */
const CREDIT_SKILLS = new Set([-1, ...Object.values(SWING_SKILLS).filter((s) => s !== SWING_SKILLS.CriticalStrike)]);
/** The skills a relay's other credits may name: a cast's school, a dodge, a backstab. */
const OTHER_SKILLS = new Set(Object.values(REFEREE_SKILLS));
/** The most swings one seat batch may draw. */
const SWINGS_MAX = 10_000;

const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
const whole = (/** @type {unknown} */ v, most = Number.MAX_SAFE_INTEGER) =>
  Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0 && /** @type {number} */ (v) <= most;
/** Whether `n` is a seat's nonce. @param {unknown} n */
export const seatNonceOk = (n) => typeof n === 'string' && SEAT_NONCE_RE.test(n);

/** A fresh seat nonce. */
export const mintSeatNonce = () =>
  Array.from(globalThis.crypto.getRandomValues(new Uint8Array(8)), (b) => b.toString(16).padStart(2, '0')).join('');

/**
 * Whether a use event's marks hold: its seat's nonce (`n`), or the relay's mark (`r` 1); the time it was sent (`m`,
 * ms on its sender's clock); a seat's swings (`sw`), or the relay's credits (`c`, each `[skill, the target's level]`,
 * sent with `m`), and its other credits (`x`, each `[skill, level]`); and for each skill it counts at most one
 * `[value, mastered]` it was weighed at (`w`). Its counts
 * (`u`) are ownedFields.js's to judge.
 * @param {any} ev
 */
export function useMarksValid(ev) {
  if (ev.n !== undefined && !seatNonceOk(ev.n)) return false;
  if (ev.m !== undefined && ((ev.n === undefined && ev.r !== 1) || !whole(ev.m))) return false;
  if (ev.r !== undefined && (ev.r !== 1 || ev.n !== undefined)) return false;
  if (ev.sw !== undefined && (ev.n === undefined || !whole(ev.sw, SWINGS_MAX) || ev.sw < 1)) return false;
  if (ev.c !== undefined && !creditsValid(ev)) return false;
  if (ev.x !== undefined && !creditsValid(ev, 'x', OTHER_SKILLS)) return false;
  if (ev.w === undefined) return true;
  if (!record(ev.w) || !record(ev.u)) return false;
  return Object.entries(ev.w).every(
    ([s, v]) =>
      s in ev.u && Array.isArray(v) && v.length === 2 && whole(v[0], SKILL_WEIGHED_MAX) && (v[1] === 0 || v[1] === 1),
  );
}

/**
 * Whether a relay event's credits (`key`) are some, each a skill it may name and a level, with the time it was sent.
 * @param {any} ev @param {'c' | 'x'} [key] @param {Set<number>} [skills]
 */
const creditsValid = (ev, key = 'c', skills = CREDIT_SKILLS) =>
  ev.r === 1 &&
  ev.m !== undefined &&
  Array.isArray(ev[key]) &&
  ev[key].length >= 1 &&
  ev[key].length <= REFEREE_CREDITS_MAX &&
  ev[key].every(
    (/** @type {unknown} */ x) =>
      Array.isArray(x) && x.length === 2 && skills.has(x[0]) && whole(x[1], LEVEL_MAX),
  );

/** Whether a join, a leave or a pupil state is one: a seat's nonce, or the levels of the pupil and its mentor (0: none). @param {any} ev */
export function seatEventValid(ev) {
  if (ev.k === 'pupil') return whole(ev.pl, LEVEL_MAX) && ev.pl >= 1 && whole(ev.ml, LEVEL_MAX);
  return seatNonceOk(ev.n);
}

/** Whether pupil state `ev` is the one the owned record `o` holds: the relay's word again, which moves nothing. @param {any} o @param {any} ev */
export const pupilHeld = (o, ev) => o.pupil?.pl === ev.pl && o.pupil?.ml === ev.ml;

/**
 * A seat read the record at `at` (the game server's clock): it is the seat whose uses fold now, and the one before it
 * folds only the uses it sent before `at`. The pupil state was the seat before's, so it goes, and the relay tells the
 * new seat's. A read the same seat makes again moves nothing. Each is heard at `nowMs`. Answers whether it moved.
 * @param {any} o the owned record @param {string} n @param {number} at @param {number} [nowMs]
 */
export function seatRead(o, n, at, nowMs = Date.now()) {
  o.heard = nowMs;
  if (o.seat?.n === n) return false;
  o.prev = o.seat ?? null;
  o.seat = { n, at };
  o.pupil = null;
  return true;
}

/**
 * The pupil state goes when the seat that plays the copy has gone unheard past SEAT_QUIET_MS at `nowMs`, as its leave
 * would take it. The seat's marks stay, so its uses still fold if they come late. Answers whether it went.
 * @param {any} o @param {number} [nowMs]
 */
export function seatQuiet(o, nowMs = Date.now()) {
  if (!o?.pupil || !o.seat || nowMs - (o.heard ?? 0) <= SEAT_QUIET_MS) return false;
  o.pupil = null;
  return true;
}

/** Whether a seat plays the copy at `nowMs`: the seat that read it last, heard within SEAT_QUIET_MS. @param {any} o @param {number} [nowMs] */
export const seatPlays = (o, nowMs = Date.now()) => !!o?.seat && nowMs - (o.heard ?? 0) <= SEAT_QUIET_MS;

/**
 * One event at the home's owned record `o`: answers whether it goes on to the copy (ownedFields.js applyOwn). A use
 * goes on from the seat that read last (`o.seat`), from the seat before it when sent before that read, and from the
 * relay. A copy no seat has read takes the first seat it hears, and a use with no nonce goes on only then. A join or a
 * leave moves `o.seats`, the seats in, and a leave frees the seat it names, and with it the pupil state. A pupil state
 * becomes `o.pupil`, stamped `nowMs`. None of these goes on. The playing seat is heard at `nowMs` (`o.heard`) by its
 * uses, its join and the relay's pupil state. @param {any} o @param {any} ev @param {number} [nowMs]
 */
export function seatEventTakes(o, ev, nowMs = Date.now()) {
  if (ev.k === 'use') {
    if (ev.r === 1) return true;
    if (ev.n === undefined) return !o.seat;
    o.seat ??= { n: ev.n, at: 0 };
    if (ev.n === o.seat.n) {
      o.heard = nowMs;
      return true;
    }
    return ev.n === o.prev?.n && Number.isSafeInteger(ev.m) && ev.m < o.seat.at;
  }
  if (ev.k === 'join') {
    o.seats = [...(o.seats ?? []).filter((/** @type {string} */ n) => n !== ev.n), ev.n].slice(-SEATS_IN_MAX);
    o.seat ??= { n: ev.n, at: 0 };
    if (ev.n === o.seat.n) o.heard = nowMs;
    return false;
  }
  if (ev.k === 'leave') {
    o.seats = (o.seats ?? []).filter((/** @type {string} */ n) => n !== ev.n);
    if (o.seat?.n === ev.n) {
      o.seat = null;
      o.prev = null;
      o.pupil = null;
    } else if (o.prev?.n === ev.n) o.prev = null;
    return false;
  }
  if (ev.k === 'pupil') {
    o.pupil = { pl: ev.pl, ml: ev.ml, at: nowMs };
    o.heard = nowMs;
    return false;
  }
  return true;
}
