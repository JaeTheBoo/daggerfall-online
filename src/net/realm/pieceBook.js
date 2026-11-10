// @ts-check
// The pieces a character owns, as its home keeps them (server/src/characterHome.js). A single piece is known by its
// id and by a print of its power; a stacking kind by a key and a count. A piece arrives only when the home accepts it
// (arrivalVerdict), and every save the page sends is kept to what the home holds (packSettled): a piece it does not
// know is dropped, an id is kept once, a piece's power is the home's, a stack is at most the home's count. Losing,
// using and moving are free. Pure: the home, the page and the tests run it.
import { possessedItemLists } from '../../systems/item/possessedItems.js';
import { isStackable, isGoldPieces } from '../../systems/inventory.js';
import { REALM_LETTER_TEMPLATE } from './realmGoldLaw.js';
import { keyOf } from './claimBook.js';
import {
  PIECE_UID_RE,
  ARRIVALS_MAX,
  ACCEPTED_MAX,
  AWAY_MAX,
  STACK_ROOMS_MAX,
  OFFERED_MAX,
  pieceBookOf,
} from './pieceBookShape.js';

export { PIECE_UID_RE, ARRIVALS_MAX, ACCEPTED_MAX, AWAY_MAX, STACK_ROOMS_MAX, pieceBookOf };
/** @typedef {import('./pieceBookShape.js').PieceBook} PieceBook */

/**
 * The kinds of source an arrival names. A `checked` kind is one the home can prove by itself: the game server's
 * grant, the piece's own return. Every other kind is the page's word: where the home only watches it is accepted and
 * counted, and where the home holds the rules it is refused until the server decides that source itself.
 * @type {Readonly<Record<string, { checked: boolean }>>}
 */
export const PIECE_KINDS = Object.freeze({
  gs: { checked: true },
  // a piece another character put down for this one: proved by that character's home giving it up (giveVerdict)
  pile: { checked: true },
  back: { checked: true },
  find: { checked: false },
  shop: { checked: false },
  quest: { checked: false },
  craft: { checked: false },
  spoil: { checked: false },
  start: { checked: false },
  misc: { checked: false },
});

/** The fields a page may change on a piece with no word to the home: wear, where it is worn, the player's marks. */
const FREE_FIELDS = new Set([
  'uid',
  'currentCondition',
  'stackCount',
  'equipSlot',
  'acquired',
  'locked',
  'junk',
  'appearance',
  'glowSet',
  'wagonLook',
  'wagonEntry',
  'decks',
  'stolen',
  'counterBought',
  'counterPaid',
  'counterValue',
  'socketBought',
  'foundCondition',
  'selfMended',
  'untaken',
  'horseFed',
  'soulBoundReleased',
]);
/** The fields that fall to nothing in use, and are free to fall: a trapped soul spent, a poison used up. */
const SPENT_FIELDS = Object.freeze(['trappedSoulType', 'poisonType']);
const spent = (/** @type {unknown} */ v) => v == null || v === -1;

const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
const uidOf = (/** @type {any} */ it) => (typeof it?.uid === 'string' && PIECE_UID_RE.test(it.uid) ? it.uid : null);

/** Coin and letters of credit: the purse's, never a piece. @param {any} it */
export const isPurse = (it) => isGoldPieces(it) || it?.templateIndex === REALM_LETTER_TEMPLATE;
/** Whether `it` is of a stacking kind, worn or not: it is counted by its key. @param {any} it */
export const stacks = (it) =>
  (Number.isSafeInteger(it?.stackCount) && it.stackCount > 1) ||
  isStackable(it?.equipSlot != null ? { ...it, equipSlot: null } : it);
/** How many a record is. @param {any} it */
export const countOf = (it) => (Number.isSafeInteger(it?.stackCount) && it.stackCount > 0 ? it.stackCount : 1);
/** What a stacking kind is, as the home counts it: coarser than the pack's own rule, so two stacks the pack keeps
 *  apart are one count here. @param {any} it */
export const stackKeyOf = (it) =>
  keyOf(
    's',
    [it?.group, it?.templateIndex, it?.material ?? 0, it?.message ?? 0, it?.potionRecipeKey ?? 0, it?.card ?? ''].join(
      '|',
    ),
  );

/** A print of a piece's power: everything but the free fields, a spent field read as nothing. @param {any} it */
export function printOf(it) {
  if (!record(it)) return '';
  /** @type {Record<string, unknown>} */
  const core = {};
  for (const k of Object.keys(it).sort()) {
    if (FREE_FIELDS.has(k) || (k.startsWith('time') && k !== 'timeForItemToDisappear')) continue;
    const v = it[k];
    if (v === undefined || (SPENT_FIELDS.includes(k) && spent(v))) continue;
    core[k] = v;
  }
  return keyOf('p', JSON.stringify(core));
}
/** Whether `now` is `was` with nothing gained: the same power, or a spent field fallen to nothing. @param {any} was @param {any} now */
export function onlyFell(was, now) {
  if (printOf(was) === printOf(now)) return true;
  const cleared = { ...was };
  for (const k of SPENT_FIELDS) if (spent(now?.[k])) delete cleared[k];
  return printOf(cleared) === printOf(now);
}

/**
 * What a save holds: its single pieces by id (`by`, the first of each id), the single pieces with no id or an id
 * seen before (`loose`), and the count of each stacking kind (`counts`).
 * @param {any} save
 */
export function piecesOf(save) {
  /** @type {Map<string, any>} */
  const by = new Map();
  /** @type {any[]} */
  const loose = [];
  /** @type {Map<string, number>} */
  const counts = new Map();
  for (const list of possessedItemLists(save, { crossed: true }))
    for (const it of list) {
      if (!record(it) || isPurse(it)) continue;
      if (stacks(it)) {
        const k = stackKeyOf(it);
        counts.set(k, (counts.get(k) ?? 0) + countOf(it));
        continue;
      }
      const uid = uidOf(it);
      if (uid && !by.has(uid)) by.set(uid, it);
      else loose.push(it);
    }
  return { by, loose, counts };
}

/** Whether `a` is an arrival as a page asks it: an id of its own, a kind's name, and the piece. @param {any} a */
export const arrivalValid = (a) =>
  record(a) &&
  typeof a.i === 'string' &&
  /^[0-9a-f]{16}$/.test(a.i) &&
  typeof a.k === 'string' &&
  /^[a-z]{1,16}$/.test(a.k) &&
  record(a.it) &&
  !isPurse(a.it) &&
  (a.from === undefined || (typeof a.from === 'string' && /^[0-9a-zA-Z_-]{1,64}$/.test(a.from))) &&
  (a.n === undefined || (Number.isSafeInteger(a.n) && a.n > 0 && a.n <= 65_535)) &&
  (a.pay === undefined || (Number.isSafeInteger(a.pay) && a.pay > 0 && a.pay <= 1_000_000_000));
/** Whether `o` is an offer as a page says it: a piece by its id, a stack by its key and count, or gold. @param {any} o */
export const offerValid = (o) =>
  record(o) &&
  ((typeof o.uid === 'string' && PIECE_UID_RE.test(o.uid)) ||
    (typeof o.key === 'string' &&
      /^[0-9a-z]{1,11}$/.test(o.key) &&
      Number.isSafeInteger(o.n) &&
      o.n > 0 &&
      o.n <= 65_535) ||
    (Number.isSafeInteger(o.g) && o.g > 0 && o.g <= 1_000_000_000));
/** Whether `m` is a pack frame: its number, and arrivals (`as`) or changes of power (`us`), ARRIVALS_MAX of each at
 *  most, no id twice. @param {any} m */
export const packFrameOk = (m) => {
  if (!record(m) || !Number.isSafeInteger(m.q) || m.q < 0) return false;
  const as = m.as === undefined ? [] : m.as;
  const us = m.us === undefined ? [] : m.us;
  const of = m.of === undefined ? [] : m.of;
  if (!Array.isArray(as) || !Array.isArray(us) || !Array.isArray(of) || as.length + us.length + of.length === 0)
    return false;
  if (as.length > ARRIVALS_MAX || us.length > ARRIVALS_MAX || of.length > ARRIVALS_MAX || !of.every(offerValid))
    return false;
  if (!as.every(arrivalValid) || !us.every((u) => arrivalValid({ k: 'power', ...u }) && !!uidOf(u.it))) return false;
  return new Set([...as, ...us].map((/** @type {any} */ a) => a.i)).size === as.length + us.length;
};

/**
 * One arrival answered on what the home's save holds (`held`) and the ids the game server granted. A single piece
 * answers `uid`, accepted under that id, or `has`. A stacking kind says how many the page holds (`n`) and answers
 * `most`, how many the home allows. `no` is a refusal's reason; `why` an unchecked kind let in under `log`.
 * @param {PieceBook | null} book @param {{ i: string, k: string, it: any, n?: number }} a
 * @param {{ held: ReturnType<typeof piecesOf>, granted?: ReadonlySet<string>, stocked?: ReadonlySet<string>, lawful: (it: any) => boolean, mint: () => string, log?: boolean }} at
 * @returns {{ book: PieceBook | null, uid?: string, most?: number, has?: true, no?: string, why?: string }}
 */
export function arrivalVerdict(book, a, { held, granted = new Set(), stocked = new Set(), lawful, mint, log = false }) {
  const b = pieceBookOf(book) ?? {};
  const done = () => pieceBookOf(b);
  const kind = Object.hasOwn(PIECE_KINDS, a.k) ? PIECE_KINDS[a.k] : null;
  if (!lawful(a.it)) return { book: done(), no: 'law' };
  const open = (/** @type {boolean} */ proved) => proved || log;
  if (stacks(a.it)) {
    const n = a.n ?? countOf(a.it);
    const k = stackKeyOf(a.it);
    // the home's count, less what was put down for others since its last save, and the room it gave
    let most = (held.counts.get(k) ?? 0) - (b.on?.[k] ?? 0) + (b.sk?.[k] ?? 0);
    // what the character itself put down and nobody took comes back first
    const mine = Math.min(Math.max(0, n - most), b.os?.[k] ?? 0);
    if (mine > 0) {
      b.os = { ...(b.os ?? {}), [k]: (b.os?.[k] ?? 0) - mine };
      b.sk = { ...(b.sk ?? {}), [k]: (b.sk?.[k] ?? 0) + mine };
      most += mine;
    }
    if (n <= most) return { book: done(), most };
    // a pile's giver has not let go yet: the page asks again
    if (!open(false)) return { book: done(), most, no: !kind ? 'kind' : a.k === 'pile' ? 'wait' : 'source' };
    b.sk = { ...(b.sk ?? {}), [k]: (b.sk?.[k] ?? 0) + (n - most) };
    return { book: done(), most: n, why: kind ? a.k : 'kind' };
  }
  const uid = uidOf(a.it);
  const print = printOf(a.it);
  const given = !!uid && (b.gv ?? []).includes(uid);
  // a piece the character put down and nobody took is its own again
  if (uid && !given && (b.of ?? []).some(([u]) => u === uid)) {
    b.of = (b.of ?? []).filter(([u]) => u !== uid);
    if (!held.by.has(uid))
      b.ar = [...(b.ar ?? []), /** @type {[string, string]} */ ([uid, print])].slice(-ACCEPTED_MAX);
    return { book: done(), has: true };
  }
  if (uid && !given && (held.by.has(uid) || (b.ar ?? []).some(([u]) => u === uid))) return { book: done(), has: true };
  const away = uid ? (b.aw ?? []).find(([u]) => u === uid) : null;
  if (away) {
    // the character's own piece, back as it left: a piece that came back stronger is a change of power, asked apart
    if (away[1] !== print && !log) return { book: done(), no: 'changed' };
    b.aw = (b.aw ?? []).filter(([u]) => u !== uid);
    b.ar = [...(b.ar ?? []), /** @type {[string, string]} */ ([/** @type {string} */ (uid), print])].slice(
      -ACCEPTED_MAX,
    );
    return { book: done(), uid: /** @type {string} */ (uid), ...(away[1] !== print ? { why: 'changed' } : {}) };
  }
  // its giver's home gave it up, or a place's stock did (stockBook.js): the arrival is named by its ask
  const proved = (!!uid && granted.has(uid)) || stocked.has(a.i);
  if (!open(proved)) return { book: done(), no: !kind ? 'kind' : a.k === 'pile' ? 'wait' : 'source' };
  // a piece the character gave away and now has back is its own again
  if (proved && given) b.gv = (b.gv ?? []).filter((u) => u !== uid);
  const id = uid ?? mint();
  b.ar = [...(b.ar ?? []), /** @type {[string, string]} */ ([id, print])].slice(-ACCEPTED_MAX);
  return { book: done(), uid: id, ...(proved ? {} : { why: kind ? a.k : 'kind' }) };
}

/**
 * `book` with a piece bought at a counter noted at what the home took for it: a single piece by its id, `n` of a
 * stacking kind by its key. @param {PieceBook | null} book @param {{ uid?: string, key?: string, n?: number }} what @param {number} cost
 */
export function boughtNoted(book, what, cost) {
  const b = pieceBookOf(book) ?? {};
  if (typeof what.uid === 'string')
    b.bt = [...(b.bt ?? []).filter(([u]) => u !== what.uid), /** @type {[string, number]} */ ([what.uid, cost])];
  else if (typeof what.key === 'string' && Number.isSafeInteger(what.n) && /** @type {number} */ (what.n) > 0) {
    const [n, paid] = b.bk?.[what.key] ?? [0, 0];
    b.bk = { ...(b.bk ?? {}), [what.key]: [n + /** @type {number} */ (what.n), paid + cost] };
  }
  return pieceBookOf(b);
}
/**
 * The room a sale's gold has for what was sold, worth `worth` by the item law: a piece bought at a counter never
 * fetches more than it cost, as the counter's own rule has it. The note of what it cost goes with the piece.
 * @param {PieceBook | null} book @param {{ uid?: string, key?: string, n?: number }} what @param {number} worth
 */
export function soldRoomOf(book, what, worth) {
  const b = pieceBookOf(book) ?? {};
  if (typeof what.uid === 'string') {
    const note = (b.bt ?? []).find(([u]) => u === what.uid);
    if (!note) return { book: pieceBookOf(b), room: worth };
    b.bt = (b.bt ?? []).filter(([u]) => u !== what.uid);
    return { book: pieceBookOf(b), room: Math.min(worth, note[1]) };
  }
  const sold = /** @type {number} */ (what.n);
  const note = typeof what.key === 'string' ? b.bk?.[what.key] : null;
  if (!note || !(sold > 0)) return { book: pieceBookOf(b), room: worth };
  const [n, paid] = note;
  const m = Math.min(sold, n);
  const cost = Math.floor((paid * m) / n);
  const each = worth / sold;
  const rest = { ...b.bk };
  if (n - m > 0) rest[/** @type {string} */ (what.key)] = [n - m, paid - cost];
  else delete rest[/** @type {string} */ (what.key)];
  b.bk = rest;
  return { book: pieceBookOf(b), room: Math.floor(Math.min(each * m, cost) + each * (sold - m)) };
}

/**
 * What a character puts down for others, told as it does it: a piece it holds (`uid`), or so many of a stacking
 * kind (`key`, `n`). Only what the home holds can be offered, and a piece once. Answers the book after and whether
 * the offer stands. @param {PieceBook | null} book @param {{ by: Map<string, any>, counts: Map<string, number> }} held
 * @param {{ uid?: unknown, key?: unknown, n?: unknown }} o
 */
export function offerVerdict(book, held, o) {
  const b = pieceBookOf(book) ?? {};
  const no = () => ({ book: pieceBookOf(b), ok: false });
  if (typeof o?.uid === 'string') {
    const it = held.by.get(o.uid);
    if (!it || (b.of ?? []).some(([u]) => u === o.uid) || (b.gv ?? []).includes(o.uid)) return no();
    b.of = [...(b.of ?? []), /** @type {[string, string]} */ ([o.uid, printOf(it)])].slice(-OFFERED_MAX);
    return { book: pieceBookOf(b), ok: true };
  }
  const n = /** @type {number} */ (o?.n);
  if (typeof o?.key !== 'string' || !Number.isSafeInteger(n) || n <= 0) return no();
  if ((held.counts.get(o.key) ?? 0) - (b.on?.[o.key] ?? 0) < n) return no();
  b.os = { ...(b.os ?? {}), [o.key]: (b.os?.[o.key] ?? 0) + n };
  b.on = { ...(b.on ?? {}), [o.key]: (b.on?.[o.key] ?? 0) + n };
  return { book: pieceBookOf(b), ok: true };
}

/**
 * What a home gives up to another character's home, which asked for it by name: a piece its character put down for
 * others (`uid`, with the print it was put down with), or so many of a stacking kind (`key`, `n`). Only what was
 * offered is given, and once: a piece sold or stored is no offer. Answers the book after and whether it was given.
 * @param {PieceBook | null} book @param {{ uid?: unknown, print?: unknown, key?: unknown, n?: unknown }} ask
 */
export function giveVerdict(book, ask) {
  const b = pieceBookOf(book) ?? {};
  if (typeof ask?.uid === 'string') {
    const at = (b.of ?? []).findIndex(([u, p]) => u === ask.uid && p === ask.print);
    if (at < 0) return { book: pieceBookOf(b), ok: false };
    b.of = (b.of ?? []).filter((_, i) => i !== at);
    // his no more, though his save still holds it until the next one
    b.gv = [...(b.gv ?? []), ask.uid].slice(-OFFERED_MAX);
    return { book: pieceBookOf(b), ok: true };
  }
  const n = /** @type {number} */ (ask?.n);
  if (typeof ask?.key !== 'string' || !Number.isSafeInteger(n) || n <= 0) return { book: pieceBookOf(b), ok: false };
  const have = b.os?.[ask.key] ?? 0;
  if (have < n) return { book: pieceBookOf(b), ok: false };
  b.os = { ...(b.os ?? {}), [ask.key]: have - n };
  return { book: pieceBookOf(b), ok: true };
}

/**
 * A change of a held piece's power answered: `was` the piece as the home holds it, `it` as the page has it. A piece
 * that only fell is accepted. Any other change is the page's word: accepted and counted where the home only watches,
 * refused where it holds the rules, until the server decides that craft itself.
 * @param {PieceBook | null} book @param {any} was @param {any} it @param {{ lawful: (it: any) => boolean, log?: boolean }} at
 * @returns {{ book: PieceBook | null, ok: boolean, why?: string }}
 */
export function powerVerdict(book, was, it, { lawful, log = false }) {
  const b = pieceBookOf(book) ?? {};
  const uid = uidOf(it);
  if (!uid || !record(was) || !lawful(it)) return { book: pieceBookOf(b), ok: false, why: 'law' };
  if (!onlyFell(was, it) && !log) return { book: pieceBookOf(b), ok: false, why: 'source' };
  b.up = [...(b.up ?? []).filter(([u]) => u !== uid), /** @type {[string, string]} */ ([uid, printOf(it)])].slice(
    -ACCEPTED_MAX,
  );
  return { book: pieceBookOf(b), ok: true, ...(onlyFell(was, it) ? {} : { why: 'power' }) };
}

/**
 * A page's save kept to what the home holds, in place. `held` is the home's save and `book` its piece book. Where the
 * home holds the rules (`on`): a single piece it does not know is dropped, an id is kept once, a piece whose power
 * changed with no word is put back as the home holds it, and a stack past the home's count is cut to it. Where it
 * only watches, nothing is taken and each is counted. Pieces the save no longer holds are kept as away. Answers the
 * book after, the counts by rule (`said`), and the ids dropped and the pieces put back, for the page to be told.
 * @param {any} paged @param {any} held @param {PieceBook | null} book @param {{ on: boolean, mint: () => string }} at
 */
export function packSettled(paged, held, book, { on, mint }) {
  const b = pieceBookOf(book) ?? {};
  const was = piecesOf(held);
  const accepted = new Map([...(b.ar ?? []), ...(b.up ?? [])]);
  const away = new Map(b.aw ?? []);
  // what the character put down for others: a piece given is its own no more, and one still offered is not away
  const given = new Set(b.gv ?? []);
  const offered = new Map(b.of ?? []);
  const put = b.on ?? {};
  /** @type {Record<string, number>} */
  const said = {};
  const say = (/** @type {string} */ k) => (said[k] = (said[k] ?? 0) + 1);
  /** @type {string[]} */
  const dropped = [];
  /** @type {any[]} */
  const back = [];
  const seen = new Set();
  /** @type {Map<string, number>} */
  const counts = new Map();
  const room = { ...(b.sk ?? {}) };
  for (const list of possessedItemLists(paged, { crossed: true })) {
    for (let i = 0; i < list.length; i++) {
      const it = list[i];
      if (!record(it) || isPurse(it)) continue;
      if (stacks(it)) {
        const k = stackKeyOf(it);
        const have = counts.get(k) ?? 0;
        const most = (was.counts.get(k) ?? 0) - (put[k] ?? 0) + (room[k] ?? 0);
        const n = countOf(it);
        if (have + n > most) {
          say('stack');
          if (on) {
            const keep = Math.max(0, most - have);
            if (keep <= 0) list.splice(i--, 1);
            else it.stackCount = keep;
            counts.set(k, have + keep);
            continue;
          }
        }
        counts.set(k, have + n);
        continue;
      }
      const uid = uidOf(it);
      const known =
        !!uid && !given.has(uid) && (was.by.has(uid) || accepted.has(uid) || away.has(uid) || offered.has(uid));
      if (!known || seen.has(uid)) {
        say(known ? 'copy' : 'piece');
        if (on) {
          if (uid && !seen.has(uid)) dropped.push(uid);
          list.splice(i--, 1);
          continue;
        }
        // where the home only watches, the piece is taken in under an id, so it is counted once
        if (!uid || seen.has(uid)) it.uid = mint();
        seen.add(it.uid);
        continue;
      }
      seen.add(uid);
      // a piece offered that stands in the save again was taken back
      offered.delete(/** @type {string} */ (uid));
      const mine = was.by.get(/** @type {string} */ (uid));
      const print = printOf(it);
      const ok =
        accepted.get(/** @type {string} */ (uid)) === print ||
        away.get(/** @type {string} */ (uid)) === print ||
        (mine ? onlyFell(mine, it) : true);
      if (!ok) {
        say('power');
        if (on && mine) {
          const put = { ...mine, ...(it.equipSlot !== undefined ? { equipSlot: it.equipSlot } : {}) };
          list[i] = put;
          back.push(put);
        }
      }
    }
  }
  // what left the character's hands may come back: a single piece by its id, a stack by its count
  const gone = [...was.by]
    .filter(([uid]) => !seen.has(uid) && !given.has(uid) && !offered.has(uid))
    .map(([uid, it]) => /** @type {[string, string]} */ ([uid, printOf(it)]));
  b.aw = [...[...away].filter(([uid]) => !seen.has(uid)), ...gone].slice(-AWAY_MAX);
  /** @type {Record<string, number>} */
  const sk = {};
  for (const k of new Set([...was.counts.keys(), ...Object.keys(room)])) {
    const left = (was.counts.get(k) ?? 0) - (put[k] ?? 0) + (room[k] ?? 0) - (counts.get(k) ?? 0);
    if (left > 0) sk[k] = left;
  }
  b.sk = Object.fromEntries(Object.entries(sk).slice(-STACK_ROOMS_MAX));
  b.of = [...offered];
  delete b.ar;
  delete b.up;
  delete b.gv;
  delete b.on;
  return { book: pieceBookOf(b), said, dropped, back };
}

/**
 * Every single piece of `save` that carries no id, or an id another piece of it carries, given one, in place: what a
 * character held before the home kept pieces is taken as it stands, once. Answers how many were stamped.
 * @param {any} save @param {() => string} mint
 */
export function stampedPieces(save, mint) {
  const seen = new Set();
  let n = 0;
  for (const list of possessedItemLists(save, { crossed: true }))
    for (const it of list) {
      if (!record(it) || isPurse(it) || stacks(it) || !Object.isExtensible(it)) continue;
      const uid = uidOf(it);
      if (!uid || seen.has(uid)) {
        it.uid = mint();
        n++;
      }
      seen.add(it.uid);
    }
  return n;
}

/**
 * The pieces a home told a page to give up, taken out of `target` (a save or a live character) in place: `x` the ids
 * dropped, `b` the pieces put back as the home holds them. Answers how many it found.
 * @param {any} target @param {{ x?: unknown, b?: unknown }} ch
 */
export function placePieces(target, ch) {
  const x = new Set(Array.isArray(ch?.x) ? ch.x.filter((u) => typeof u === 'string' && PIECE_UID_RE.test(u)) : []);
  const b = new Map((Array.isArray(ch?.b) ? ch.b : []).filter((it) => uidOf(it)).map((it) => [it.uid, it]));
  if (!x.size && !b.size) return 0;
  let n = 0;
  const own = [
    target?.items,
    target?.wagonItems,
    target?.bagItems,
    target?.furnishings,
    target?.otherItems,
    target?.dragonKeep?.bags,
  ];
  for (const list of own.filter(Array.isArray))
    for (let i = 0; i < list.length; i++) {
      const uid = uidOf(list[i]);
      if (!uid) continue;
      if (x.has(uid)) {
        list.splice(i--, 1);
        n++;
      } else if (b.has(uid)) {
        // the piece as the home holds it: what the page added goes, and its own free fields stay
        const put = b.get(uid);
        for (const k of Object.keys(list[i])) if (!(k in put) && !FREE_FIELDS.has(k)) delete list[i][k];
        Object.assign(list[i], put);
        n++;
      }
    }
  return n;
}
