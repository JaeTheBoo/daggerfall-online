// @ts-check
// The page's side of a place's stock (net/realm/stockBook.js). On a realm page whose home holds the rules, a shop's
// shelf and a stranger's cupboard hold what the game server rolled, never the page's own roll. The lists of a
// building are asked for as it is entered, so they stand ready when a shelf is opened; one that has not come yet is
// handed empty and filled as it comes. Each open asks again, and what others took since is taken out of the list at
// the next open. With no home, or its door off, the page rolls as it always did.
import { printOf, stacks, stackKeyOf, countOf } from '../net/realm/pieceBook.js';
import { STOCK_ASKS_MAX } from '../net/realm/stockBook.js';

/** How long until a list is asked again when the home has not been told the building yet, or could not answer, and
 *  how often at most. */
export const STOCK_AGAIN_MS = 500;
export const STOCK_TRIES = 24;
/** The least time between two asks for one list that a look at it starts. */
export const STOCK_FRESH_MS = 3000;

/** @type {{ session: any, entity: any, off: boolean, later: (fn: () => void, ms: number) => unknown } | null} */
let home = null;
/**
 * The building the page stands in: its room's key and its type, and by a source's name the source, the
 * server's list as it last came, the list handed to the game, and whether a newer one came since.
 * @type {{ place: string, type: number, sources: Map<string, any>, lists: Map<string, any[]>,
 *   handed: Map<string, any[]>, newer: Set<string>, asking: Set<string>, askedAt: Map<string, number>,
 *   of: WeakMap<object, string> } | null}
 */
let at = null;
/** The lists this module handed, the ones still waiting for the server's, and the pieces that came from the server. */
const served = new WeakSet();
const waiting = new WeakSet();
const pieces = new WeakSet();

const waitFor = (/** @type {() => void} */ fn, /** @type {number} */ ms) => {
  const t = /** @type {any} */ (setTimeout(fn, ms));
  t?.unref?.();
  return t;
};
const nameOf = (/** @type {any} */ s) => `${s.k}:${s.i}`;
/** The list each of the server's pieces was handed in, by its source's name. @type {WeakMap<object, string>} */
const origins = new WeakMap();
const copyOf = (/** @type {any} */ it, /** @type {string} */ name) => {
  const own = structuredClone(it);
  pieces.add(own);
  origins.set(own, name);
  return own;
};
/** The list a piece of the server's came off (`shelf:1`), or null: the home tells the stock to look there first. @param {unknown} it */
export const stockOriginOf = (it) => (it && typeof it === 'object' ? (origins.get(it) ?? null) : null);

/** The home's session the lists are asked through, for `entity`, or null for none. @param {any} session @param {any} [entity] @param {{ later?: (fn: () => void, ms: number) => unknown }} [o] */
export function setStockHome(session, entity = null, { later = waitFor } = {}) {
  home = session && entity ? { session, entity, off: false, later } : null;
  at = null;
}
/** `session` has left: nothing more is asked through it. @param {any} session */
export function stockLeft(session) {
  if (home?.session === session) setStockHome(null);
}
/** Whether the server stocks the places this page enters. */
export const stockServed = () => !!home && !home.off;
/** The type of the building the page stands in, where the server stocks it, else null. */
export const stockType = () => (at && stockServed() ? at.type : null);
/** Whether `items` is a list the server stocked, or one handed empty until the server's comes. @param {unknown} items */
export const isServerStock = (items) =>
  !!items && typeof items === 'object' && (served.has(items) || waiting.has(items));
/** Whether `items` still waits for the server's list. @param {unknown} items */
export const stockPending = (items) => !!items && typeof items === 'object' && waiting.has(items);

/**
 * The page entered the building whose room is `place` (null: a place with no room, the player's own house or ship),
 * of this type. @param {string | null} place @param {{ buildingType?: number } | null} [building]
 */
export function stockEnter(place, building = null) {
  const type = building?.buildingType;
  at =
    stockServed() && typeof place === 'string' && Number.isSafeInteger(type)
      ? {
          place,
          type: /** @type {number} */ (type),
          sources: new Map(),
          lists: new Map(),
          handed: new Map(),
          newer: new Set(),
          asking: new Set(),
          askedAt: new Map(),
          of: new WeakMap(),
        }
      : null;
}

/** The sources named `names` asked of the home, a frame's worth at a time; one not answered is asked again. */
function ask(/** @type {string[]} */ names, tries = 0) {
  const a = at;
  const h = home;
  if (!a || !h || h.off) return;
  const todo = names.filter((n) => a.sources.has(n) && !a.asking.has(n));
  for (let i = 0; i < todo.length; i += STOCK_ASKS_MAX) {
    const part = todo.slice(i, i + STOCK_ASKS_MAX);
    for (const n of part) {
      a.asking.add(n);
      a.askedAt.set(n, Date.now());
    }
    const again = () => {
      for (const n of part) a.asking.delete(n);
      if (tries < STOCK_TRIES) h.later(() => at === a && home === h && ask(part, tries + 1), STOCK_AGAIN_MS);
    };
    Promise.resolve(
      h.session.roll(
        part.map((n) => a.sources.get(n)),
        h.entity?.gender === 'female' ? 'female' : 'male',
      ),
    ).then((r) => {
      if (at !== a || home !== h) return;
      if (r?.why === 'off') h.off = true;
      if (!r?.ok || r.seat !== a.place || !Array.isArray(r.ls)) return again();
      for (const n of part) a.asking.delete(n);
      for (const [j, n] of part.entries()) if (Array.isArray(r.ls[j])) came(a, n, r.ls[j]);
    }, again);
  }
}

/** The server's list for `name` came: kept, and a list handed empty is filled with it. */
function came(/** @type {NonNullable<typeof at>} */ a, /** @type {string} */ name, /** @type {any[]} */ list) {
  a.lists.set(name, list);
  const handed = a.handed.get(name);
  if (handed && waiting.has(handed)) {
    waiting.delete(handed);
    served.add(handed);
    for (const it of list) handed.push(copyOf(it, name));
  } else if (handed) a.newer.add(name);
}

/**
 * The building's shelves and cupboards as the game built them: each is named, and its list asked for ahead of its
 * first open. `record` answers a cupboard's model record. A home's cupboards are its owner's, and never asked.
 * @param {{ shelves?: any[], containers?: any[] } | null} ctx
 * @param {{ shop?: boolean, cupboards?: boolean, record?: (c: any) => number }} [o]
 */
export function stockMount(ctx, { shop = false, cupboards = false, record = () => 0 } = {}) {
  const a = at;
  if (!a || !ctx) return;
  const fresh = [];
  const note = (/** @type {any} */ obj, /** @type {any} */ s) => {
    if (!obj || typeof obj !== 'object') return;
    const name = nameOf(s);
    a.of.set(obj, name);
    if (a.sources.has(name)) return;
    a.sources.set(name, s);
    fresh.push(name);
  };
  if (shop) for (const [i, shelf] of (ctx.shelves ?? []).entries()) note(shelf, { k: 'shelf', i, bt: a.type });
  if (cupboards)
    for (const [i, c] of (ctx.containers ?? []).entries())
      note(c, { k: 'house', i, bt: a.type, r: Math.max(0, Math.min(99, Math.trunc(record(c)) || 0)) });
  ask(fresh);
}

/**
 * The server's list for source `s` of the building the page stands in, for the game to hold as its own: a copy of
 * the list as it last came, or an empty list that fills when it comes. Null where the server stocks nothing, and the
 * page rolls. @param {{ k: string, i: number }} s
 */
export function stockFor(s) {
  const a = at;
  if (!a || !stockServed()) return null;
  const name = nameOf(s);
  // a cupboard the mount did not name is not a stranger's: the owner's own, or one no list is rolled for
  if (!a.sources.has(name) && s.k !== 'shelf') return null;
  if (!a.sources.has(name)) a.sources.set(name, { k: 'shelf', i: s.i, bt: a.type });
  const list = a.lists.get(name);
  /** @type {any[]} */
  const out = list ? list.map((it) => copyOf(it, name)) : [];
  (list ? served : waiting).add(out);
  a.handed.set(name, out);
  a.newer.delete(name);
  ask([name]);
  return out;
}

/** What `it` is among a list's pieces: its print, or its stack kind. */
const idOf = (/** @type {any} */ it) => (stacks(it) ? stackKeyOf(it) : printOf(it));

/**
 * A shelf or a cupboard is about to be opened. Answers whether the game must stock it anew from the server's list: it
 * holds a list this module never handed (the scene cache's, or another page's word) and the server's has come. A
 * list this module handed is brought up to the server's newest: what others took since is taken out. It is asked
 * for again either way. @param {any} container
 */
export function stockStale(container) {
  const a = at;
  const name = a && container && typeof container === 'object' ? a.of.get(container) : undefined;
  if (!a || !name || !stockServed()) return false;
  const handed = a.handed.get(name);
  if (!Array.isArray(container.items) || container.items !== handed) return a.lists.has(name);
  if (a.newer.delete(name)) {
    /** @type {Map<string, number>} */
    const left = new Map();
    for (const it of a.lists.get(name) ?? []) left.set(idOf(it), (left.get(idOf(it)) ?? 0) + countOf(it));
    for (let i = handed.length - 1; i >= 0; i--) {
      const it = handed[i];
      if (!pieces.has(it)) continue;
      const have = left.get(idOf(it)) ?? 0;
      const n = countOf(it);
      if (have >= n) left.set(idOf(it), have - n);
      else if (have > 0 && stacks(it)) {
        it.stackCount = have;
        left.set(idOf(it), 0);
      } else handed.splice(i, 1);
    }
  }
  // a plaque reads this every frame it shows: the list is asked for again only so often
  if (Date.now() - (a.askedAt.get(name) ?? 0) >= STOCK_FRESH_MS) ask([name]);
  return false;
}
