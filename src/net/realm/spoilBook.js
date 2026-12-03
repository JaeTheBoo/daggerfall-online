// @ts-check
// The spoils book: what a character's home keeps of the spoils it rolled off a relay's receipt
// (server/src/homeSpoils.js). A receipt is the relay's signed word that its account earned a fight's spoils; the home
// verifies it, has the game server roll them at the level the home holds, and keeps here, by the receipt's id, a slot
// for each thing rolled: a piece by its print, a stacking kind by its key and count, the gold by its coin. Each slot
// is spent once, by the piece arriving or the gold claimed. A receipt is rolled once: asked again it answers what is
// left of the same roll. The book rides the held clock as `sb`, so it goes where the save goes. Pure.
import { keyOf } from './claimBook.js';
import { printOf, stacks, stackKeyOf, countOf } from './pieceBook.js';
import {
  SPOIL_POOLS,
  SPOIL_EARNED,
  SPOIL_RECEIPT_MAX,
  SPOIL_SLOTS_MAX,
  SPOIL_LEVEL_MOST,
  SPOIL_OPEN_MAX,
  SPOIL_DONE_MAX,
  spoilBookOf,
} from './spoilBookShape.js';
import { killDayAt, killRowsLive, killRowsHeard, killRowsSpent } from './spoilKills.js';
import { SITE_POOLS, siteTermsOk } from './siteTerms.js';

export {
  SPOIL_ROLL_KIND,
  SPOIL_POOLS,
  SPOIL_EARNED,
  SPOIL_RECEIPT_MAX,
  SPOIL_OPEN_MAX,
  SPOIL_DONE_MAX,
  SPOIL_SLOTS_MAX,
  SPOIL_LEVEL_MOST,
  SPOIL_KILL_ROWS_MAX,
  SPOIL_KILL_MARK,
  spoilBookOf,
} from './spoilBookShape.js';

/** @typedef {import('./spoilBookShape.js').SpoilSlot} SpoilSlot */
/** @typedef {import('./spoilBookShape.js').SpoilBook} SpoilBook */
const count = (/** @type {unknown} */ v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0;
const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);

/** A receipt's id in the book: its pool and its signed body, hashed. @param {string} pool @param {string} receipt */
export const spoilIdOf = (pool, receipt) => keyOf('spoil', `${pool}\n${String(receipt).split('.')[1] ?? ''}`);

/** Whether `m` asks a receipt's spoils: the pool, the receipt and what the page knows of the fight. @param {any} m */
export const spoilFrameOk = (m) =>
  record(m) &&
  count(m.q) &&
  typeof m.p === 'string' &&
  SPOIL_POOLS.includes(m.p) &&
  typeof m.r === 'string' &&
  m.r.length > 0 &&
  m.r.length <= SPOIL_RECEIPT_MAX &&
  (m.hd === undefined || m.hd === 0 || m.hd === 1) &&
  (m.w === undefined || (SPOIL_EARNED.includes(m.p) && hintsOk(m.w))) &&
  (m.tm === undefined || (SITE_POOLS.includes(m.p) && siteTermsOk(m.p, m.tm)));

/** The most a hint of an earned pool names. */
const HINT_MOST = 1_000_000;
/** What the page knows of an earned reward, its word to be checked: whole numbers, a few of them. @param {unknown} w */
const hintsOk = (w) =>
  record(w) && Object.keys(w).length <= 4 && Object.values(w).every((v) => count(v) && v <= HINT_MOST);

/**
 * What a pool's roll is asked by, from the receipt's own claims: the seed, the most level it allows (null for none)
 * and the pool's own terms. `hd`, whether a raid's town held, is the one term no receipt carries yet.
 * @param {string} pool @param {any} c the receipt's claims @param {{ hd?: number }} [page]
 * @returns {{ seed: number, cap: number | null, terms: Record<string, unknown> } | null}
 */
export function spoilTermsOf(pool, c, page = {}) {
  if (!record(c) || !Number.isSafeInteger(c.c)) return null;
  const cap = Number.isSafeInteger(c.l) && c.l >= 1 ? Math.min(c.l, SPOIL_LEVEL_MOST) : null;
  const seed = c.c >>> 0;
  if (pool === 'gate')
    return {
      seed,
      cap,
      terms: { x: c.x, ...(c.r === 1 ? { r: 1 } : {}), ...(Number.isInteger(c.p) && c.p > 0 ? { p: c.p } : {}) },
    };
  if (pool === 'raid') return { seed, cap, terms: { y: c.y, hd: page.hd === 1 ? 1 : 0 } };
  if (pool === 'staff') return { seed, cap, terms: { r: c.r } };
  if (pool === 'dragon' || pool === 'serpent') return { seed, cap, terms: { x: c.x } };
  if (pool === 'star') return Array.isArray(c.sf) ? { seed, cap, terms: { n: c.sf[0], k: c.sf[1] } } : null;
  if (pool === 'ketch' || pool === 'sd') return { seed, cap, terms: {} };
  if (pool === 'tithe') return Number.isSafeInteger(c.td) ? { seed, cap, terms: {} } : null;
  // a delve's vault: the dungeon whose pile it holds, and whether its site is an elite's
  if (pool === 'delve') return typeof c.w === 'string' ? { seed, cap, terms: { w: c.w, t: c.t === 1 ? 1 : 0 } } : null;
  return null;
}

/** The level a roll is made at: the home's, never past what the receipt allows. @param {number} held @param {number | null} cap */
export const spoilLevelOf = (held, cap) =>
  Math.max(1, Math.min(Math.floor(Number(held) || 1), cap ?? SPOIL_LEVEL_MOST, SPOIL_LEVEL_MOST));

/** The slots of a rolled list, in its order. @param {any[]} list @returns {SpoilSlot[]} */
export function spoilSlotsOf(list) {
  return list.slice(0, SPOIL_SLOTS_MAX).map((p) => {
    if (p?.kind === 'gold')
      return Number.isSafeInteger(p.gold) && p.gold > 0 ? /** @type {SpoilSlot} */ (['g', p.gold]) : 0;
    if (p?.kind !== 'item' || !record(p.item)) return 0;
    return stacks(p.item)
      ? /** @type {SpoilSlot} */ ([`s:${stackKeyOf(p.item)}`, countOf(p.item)])
      : /** @type {SpoilSlot} */ ([`p:${printOf(p.item)}`, 1]);
  });
}

/** The open receipt `id`, or null. @param {SpoilBook | null} book @param {string} id */
export const spoilOpen = (book, id) => (book?.o ?? []).find((e) => e[0] === id) ?? null;
/** Whether receipt `id` was rolled and is spent. @param {SpoilBook | null} book @param {string} id */
export const spoilDone = (book, id) => (book?.d ?? []).some((e) => e[0] === id);

/** A site's rows (siteTerms.js) whose receipt is still open. @param {any[] | undefined} st @param {any[]} open */
const sitesOpen = (st, open) => (st ?? []).filter((e) => open.some((o) => o[0] === e[0]));

/** `book` with what lapsed at epoch second `nowS` gone, a kill by the boards' own law (spoilKills.js), and an open
 *  receipt with nothing left moved to the spent. @param {SpoilBook | null} book @param {number} nowS */
export function spoilsTidied(book, nowS) {
  const b = spoilBookOf(book) ?? {};
  const open = (b.o ?? []).filter((e) => e[1] > nowS);
  const empty = open.filter((e) => e[3].every((s) => s === 0));
  const done = [
    ...(b.d ?? []).filter((e) => e[1] > nowS),
    ...empty.map((e) => /** @type {[string, number]} */ ([e[0], e[1]])),
  ];
  const kills = killRowsLive(b.k ?? [], killDayAt(nowS * 1000));
  return spoilBookOf({
    o: open.filter((e) => !empty.includes(e)),
    d: done,
    k: kills,
    tp: b.tp,
    er: b.er,
    rc: b.rc,
    st: sitesOpen(
      b.st,
      open.filter((e) => !empty.includes(e)),
    ),
  });
}

/**
 * `book` with the kills the game server told at epoch second `nowS`, kept as spoilKills.js keeps them. With `tribute`,
 * the gold the kills' worn Tributes paid is kept beside them for a page's claim; else the home paid it on the kill.
 * @param {SpoilBook | null} book @param {any[]} kills @param {number} nowS @param {boolean} [tribute]
 */
export function spoilKillsHeard(book, kills, nowS, tribute = false) {
  const b = spoilBookOf(book) ?? {};
  const fair = kills.filter((ev) => count(ev?.t) && count(ev?.l));
  const tg = tribute ? fair.reduce((n, ev) => n + (count(ev.tg) ? ev.tg : 0), 0) : 0;
  return spoilBookOf({ ...b, k: killRowsHeard(b.k ?? [], fair, nowS * 1000), tp: (b.tp ?? 0) + tg });
}

/**
 * A claim of Tribute gold answered on `book`: as much of `c` as the gold told holds, spent now.
 * @param {SpoilBook | null} book @param {number} c @returns {{ book: SpoilBook | null, left: number }}
 */
export function spoilTributeAsked(book, c) {
  const b = spoilBookOf(book) ?? {};
  const left = Math.min(Math.max(0, Math.floor(c)), b.tp ?? 0);
  return { book: spoilBookOf({ ...b, tp: (b.tp ?? 0) - left }), left };
}

/** `book` with the kills a reward spent gone: `[row, n]` pairs of its rows. @param {SpoilBook | null} book @param {unknown} spent */
export function spoilKillsSpent(book, spent) {
  const b = spoilBookOf(book) ?? {};
  return spoilBookOf({ ...b, k: killRowsSpent(b.k ?? [], spent) });
}

/**
 * `book` with receipt `id` rolled: open until epoch second `until`, at `level`, with the roll's slots. The oldest
 * open receipt gives way past SPOIL_OPEN_MAX, kept as spent so it is never rolled again.
 * @param {SpoilBook | null} book @param {{ id: string, until: number, level: number, slots: SpoilSlot[] }} r @param {number} nowS
 */
export function spoilTaken(book, { id, until, level, slots }, nowS) {
  const b = spoilsTidied(book, nowS) ?? {};
  const open = [...(b.o ?? []), /** @type {[string, number, number, SpoilSlot[]]} */ ([id, until, level, slots])];
  const over = open.slice(0, Math.max(0, open.length - SPOIL_OPEN_MAX));
  const done = [...(b.d ?? []), ...over.map((e) => /** @type {[string, number]} */ ([e[0], e[1]]))];
  return spoilsTidied(
    { o: open.slice(-SPOIL_OPEN_MAX), d: done, k: b.k, tp: b.tp, er: b.er, rc: b.rc, st: b.st },
    nowS,
  );
}

/** The key a page claims a roll's gold by: the receipt's id and the slot's place. @param {string} id @param {number} i */
export const spoilGoldKey = (id, i) => `${id}.${i}`;

/** The kinds of a roll's things that are told, never paid: an errand's fate and the materials for its bag. */
export const SPOIL_TOLD = Object.freeze(['fate', 'unit']);

/**
 * What a page is shown of open receipt `entry`'s roll `list`: each thing whose slot is not spent, the gold keyed to
 * its slot, and what is only told. @param {any[]} list @param {[string, number, number, SpoilSlot[]]} entry
 */
export function spoilShown(list, entry) {
  const [id, , , slots] = entry;
  return list
    .slice(0, SPOIL_SLOTS_MAX)
    .flatMap((p, i) =>
      slots[i] === 0 && !SPOIL_TOLD.includes(p?.kind)
        ? []
        : [p?.kind === 'gold' ? { ...p, key: spoilGoldKey(id, i) } : p],
    );
}

/**
 * A gold claim's key answered on `book`: the coin its slot holds, spent now, or 0 for a key no open slot answers.
 * @param {SpoilBook | null} book @param {unknown} key @returns {{ book: SpoilBook | null, left: number }}
 */
export function spoilGoldAsked(book, key) {
  const b = spoilBookOf(book);
  const m = typeof key === 'string' ? /^([0-9a-z]{1,11})\.(\d{1,2})$/.exec(key) : null;
  const e = m && b ? spoilOpen(b, m[1]) : null;
  const i = m ? Number(m[2]) : -1;
  const slot = e ? e[3][i] : 0;
  if (!e || !slot || slot[0] !== 'g') return { book: b, left: 0 };
  e[3][i] = 0;
  return { book: spoilBookOf(b), left: slot[1] };
}

/**
 * A piece arriving answered on `book`: the open slot its print answers, spent now. A stacking kind is answered by
 * as many slots of its key as `need`, its rise past what the home already allows. Answers the book after and how
 * many the slots gave (0 for none). `only` keeps the answer to one receipt's roll.
 * @param {SpoilBook | null} book @param {any} it @param {number} [need] @param {string} [only]
 */
export function spoilPieceAsked(book, it, need = 1, only = undefined) {
  const b = spoilBookOf(book);
  if (!b || !record(it) || !(need > 0)) return { book: b, n: 0 };
  const key = stacks(it) ? `s:${stackKeyOf(it)}` : `p:${printOf(it)}`;
  let n = 0;
  for (const e of b.o ?? [])
    for (const [i, s] of e[3].entries()) {
      if (n >= need || s === 0 || s[0] !== key || (only !== undefined && e[0] !== only)) continue;
      n += s[1];
      e[3][i] = 0;
      if (!stacks(it)) return { book: spoilBookOf(b), n: 1 };
    }
  return { book: n ? spoilBookOf(b) : b, n };
}
