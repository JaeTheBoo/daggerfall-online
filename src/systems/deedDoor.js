// @ts-check
// The page's door to the game server for the acts it alone sees the other side of (src/net/gsDeedLaw.js): a pocket
// picked, a question's tone, a plea, a front door's lock. The game server's host (scenes/gsShadowHost.js) sets the
// door while its seat stands in a room whose foes the server runs. There a pocket waits for the server's roll and
// shows it, and the rest are told so the server counts their skill; elsewhere nothing goes up and the page rolls and
// counts as before. Under `skills:server` the page's own tally of these counts nothing (skills.js serverCounts).
import { DEED_ANSWER_MS, readGsDeedAnswer, readGsTongueAnswer, deedMarkOf } from '../net/gsDeedLaw.js';
import { readGsBashAnswer } from '../net/gsBashLaw.js';

/** @typedef {{ live: () => boolean, send: (frame: object) => boolean }} DeedDoor */
/** @type {DeedDoor | null} */
let door = null;
let asked = 0;
let told = 0;
/** @type {Map<number, (answer: { ok: boolean, g: number } | null) => void>} */
const waits = new Map();
/** The held foes' meetings waiting on the server's roll (askTongue). @type {Map<number, (answer: { ok: boolean, s: number } | null) => void>} */
const tongues = new Map();
/** The bashes waiting on the server's rolls (askBash). @type {Map<number, (answer: { open: boolean, noticed: boolean } | null) => void>} */
const bashes = new Map();
/** The marks the page gave the people it met, each its own for the page's life. @type {WeakMap<object, string>} */
const marks = new WeakMap();

/** The host's door, or null when its socket is gone: a pocket still waiting is answered nothing. @param {DeedDoor | null} d */
export function setDeedDoor(d) {
  door = d;
  for (const w of [...waits.values(), ...tongues.values()]) w(null);
  waits.clear();
  tongues.clear();
  for (const w of bashes.values()) w(null);
  bashes.clear();
}

/** Whether the game server runs the room the page stands in, so it rolls and counts these acts. */
export const deedServed = () => !!door?.live?.();

/** @type {((foe: any) => number | null) | null} the dungeon foes host's word for a layout foe the server runs */
let layoutOf = null;
/** The dungeon foes host's namer of a layout foe the server runs (scenes/gsFoesHost.js): its place, or null. */
export function setDeedLayout(/** @type {((foe: any) => number | null) | null} */ fn) {
  layoutOf = fn;
}

/**
 * The server's name for `foe`, as a served blow names it: a rest's encounter or a held foe by the room's number
 * (`xs`), a layout foe by its place; null for a foe the server does not hold. @param {any} foe
 * @returns {{ i: number, xs: boolean } | null}
 */
export function deedFoeOf(foe) {
  const held = foe?._encId ?? foe?._gs;
  if (Number.isInteger(held)) return { i: held, xs: true };
  const i = layoutOf?.(foe);
  return Number.isInteger(i) && /** @type {number} */ (i) >= 0 ? { i: /** @type {number} */ (i), xs: false } : null;
}

/** A person's mark, the same each time the page names them: their talk seed and the page's own count. @param {any} person */
export function markOf(person) {
  if (!person || typeof person !== 'object') return deedMarkOf(`p.${++told}`);
  let m = marks.get(person);
  if (!m) marks.set(person, (m = /** @type {string} */ (deedMarkOf(`p${person._talkSeed ?? ''}.${++told}`))));
  return m;
}

/** An act told for the server to count: a question's tone, a plea, a front door. Answers whether it went. @param {object} frame */
export function tellDeed(frame) {
  if (!deedServed()) return false;
  return /** @type {DeedDoor} */ (door).send({ t: 'deed', ...frame, c: (frame && 'c' in frame ? /** @type {any} */ (frame).c : ++told) }) === true;
}

/**
 * A pocket picked where the server rolls it: `person` a townsperson, or `foe` the server's number for a foe it holds
 * (`xs` a rest's encounter). Answers the server's roll, or null when it gave none in DEED_ANSWER_MS or made none.
 * @param {{ person?: any, foe?: number, xs?: boolean }} who @returns {Promise<{ ok: boolean, g: number } | null>}
 */
export function askPocket({ person = null, foe, xs = false }) {
  if (!deedServed()) return Promise.resolve(null);
  const q = ++asked;
  const frame = Number.isInteger(foe) ? { t: 'deed', k: 'pp', q, i: foe, ...(xs ? { xs: 1 } : {}) } : { t: 'deed', k: 'pp', q, m: markOf(person) };
  if (/** @type {DeedDoor} */ (door).send(frame) !== true) return Promise.resolve(null);
  return new Promise((resolve) => {
    const timer = setTimeout(() => {
      waits.delete(q);
      resolve(null);
    }, DEED_ANSWER_MS);
    waits.set(q, (a) => {
      clearTimeout(timer);
      resolve(a);
    });
  });
}

/**
 * A held foe's meeting with the player, the server's number for it `foe` (tongueDoor.js). Answers the server's
 * language roll, or null when it made none or gave none in DEED_ANSWER_MS. @param {number} foe
 * @returns {Promise<{ ok: boolean, s: number } | null>}
 */
export function askTongue(foe) {
  if (!deedServed()) return Promise.resolve(null);
  const q = ++asked;
  if (/** @type {DeedDoor} */ (door).send({ t: 'deed', k: 'tg', q, i: foe, xs: 1 }) !== true) return Promise.resolve(null);
  return new Promise((resolve) => {
    const timer = setTimeout(() => {
      tongues.delete(q);
      resolve(null);
    }, DEED_ANSWER_MS);
    tongues.set(q, (a) => {
      clearTimeout(timer);
      resolve(a);
    });
  });
}

/**
 * A front door bashed where the server rolls it (scenes/doorBash.js): `m` the door's mark, `o` 1 where it stood open,
 * `lv` the page's lock, `g` 1 where a shop's quality shows in a box. Answers the server's rolls, or null when it made
 * none or gave none in DEED_ANSWER_MS. @param {{ m: string, o: number, lv: number, g: number }} bash
 * @returns {Promise<{ open: boolean, noticed: boolean } | null>}
 */
export function askBash(bash) {
  if (!deedServed()) return Promise.resolve(null);
  const q = ++asked;
  if (/** @type {DeedDoor} */ (door).send({ t: 'deed', k: 'bs', q, ...bash }) !== true) return Promise.resolve(null);
  return new Promise((resolve) => {
    const timer = setTimeout(() => {
      bashes.delete(q);
      resolve(null);
    }, DEED_ANSWER_MS);
    bashes.set(q, (a) => {
      clearTimeout(timer);
      resolve(a);
    });
  });
}

/** A frame off the game server's socket: the server's roll of a pocket, handed to the one waiting. Answers whether it was one. @param {any} frame */
export function deedHeard(frame) {
  const b = readGsBashAnswer(frame);
  if (b) {
    const w = bashes.get(b.q);
    bashes.delete(b.q);
    w?.(b.no ? null : { open: b.open, noticed: b.noticed });
    return true;
  }
  const t = readGsTongueAnswer(frame);
  if (t) {
    const w = tongues.get(t.q);
    tongues.delete(t.q);
    w?.(t.no ? null : { ok: t.ok, s: t.s });
    return true;
  }
  const a = readGsDeedAnswer(frame);
  if (!a) return false;
  const w = waits.get(a.q);
  waits.delete(a.q);
  // no attempt at all is no answer: the page shows nothing of it
  w?.(a.no ? null : { ok: a.ok, g: a.g });
  return true;
}
