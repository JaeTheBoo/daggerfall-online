// @ts-check
// The page's side of a place's stock (net/realm/stockBook.js). On a realm page whose home holds the rules, a shop's
// shelf and a stranger's cupboard hold what the game server rolled, never the page's own roll. The lists of a
// building are asked for as it is entered, so they stand ready when a shelf is opened; one that has not come yet is
// handed empty and filled as it comes. Each list is the character's own copy of the place's roll: each open asks
// again, and what the character took since is out of it at the next open. One that never comes is said to the player.
// With no home, or its door off, the page rolls as it always did.
import { printOf, stacks, stackKeyOf, countOf } from '../net/realm/pieceBook.js';
import { STOCK_ASKS_MAX, STOCK_KINDS, stockSourceOk } from '../net/realm/stockBook.js';
import { stockOriginOf, stockOriginSet } from './stockOrigin.js';
import { hudText } from './notify.js';
import { t } from './textManager.js';

/** How long until a list is asked again when the home has not been told the building yet, or could not answer, and
 *  how often at most. */
export const STOCK_AGAIN_MS = 500;
export const STOCK_TRIES = 24;
/** The least time between two asks for one list that a look at it starts. */
export const STOCK_FRESH_MS = 3000;
/** What the player reads when the realm sent no list for a shelf or a cupboard the game holds open. */
export const STOCK_AWAY_TEXT = 'The realm did not answer. Open it again in a moment.';
export const stockAwayText = () => t('realm.stock.away', STOCK_AWAY_TEXT);

/** @type {{ session: any, entity: any, off: boolean, later: (fn: () => void, ms: number) => unknown, say: (text: string) => unknown } | null} */
let home = null;
/**
 * The building the page stands in: its room's key and its type, and by a source's name the source, the
 * server's list as it last came, the list handed to the game, and whether a newer one came since; the building
 * itself, whose counter takes the terms the server names; and whether the player was told a list did not come.
 * @type {{ place: string, type: number, sources: Map<string, any>, lists: Map<string, any[]>,
 *   handed: Map<string, any[]>, newer: Set<string>, asking: Set<string>, askedAt: Map<string, number>,
 *   of: WeakMap<object, string>, building: any, toldAway: boolean } | null}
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
const copyOf = (/** @type {any} */ it, /** @type {string} */ name) => {
  const own = structuredClone(it);
  pieces.add(own);
  stockOriginSet(own, name);
  return own;
};
/** The list a piece of the server's came off (`shelf:1`), or null: the home tells the stock to look there first. */
export { stockOriginOf };

/**
 * The home's session the lists are asked through, for `entity`, or null for none. `say` shows the player a line.
 * @param {any} session @param {any} [entity]
 * @param {{ later?: (fn: () => void, ms: number) => unknown, say?: (text: string) => unknown }} [o]
 */
export function setStockHome(session, entity = null, { later = waitFor, say = hudText } = {}) {
  home = session && entity ? { session, entity, off: false, later, say } : null;
  at = null;
  finds.clear();
  searching.clear();
}
/** `session` has left: nothing more is asked through it. @param {any} session */
export function stockLeft(session) {
  if (home?.session === session) setStockHome(null);
}
/** Whether the server stocks the places this page enters. */
export const stockServed = () => !!home && !home.off;
/** The home's session the building's stock is asked through, while it is: a theft is asked judged through it too. */
export const stockSession = () => (home && !home.off ? home.session : null);
/** The type of the building the page stands in, where the server stocks it, else null. */
export const stockType = () => (at && stockServed() ? at.type : null);
/** Whether `items` is a list the server stocked, or one handed empty until the server's comes. @param {unknown} items */
export const isServerStock = (items) =>
  !!items && typeof items === 'object' && (served.has(items) || waiting.has(items));
/** Whether `items` still waits for the server's list. @param {unknown} items */
export const stockPending = (items) => !!items && typeof items === 'object' && waiting.has(items);

/**
 * The page entered the building whose room is `place` (null: a place with no room, the player's own house or ship),
 * of this type, whose counter takes the server's terms. @param {string | null} place @param {{ buildingType?: number } | null} [building]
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
          building,
          toldAway: false,
        }
      : null;
}

/**
 * The counter terms the server named with a shelf's list (game-server/src/stockRolls.js counterTerms), laid on the
 * building the page trades in: its trade window prices at the shop's quality and the region's index the server
 * prices at, so the price shown is the one charged or paid. @param {any} building @param {any} r
 */
function termsLaid(building, r) {
  if (!building || !Number.isSafeInteger(r?.qy) || !Number.isSafeInteger(r?.pa)) return;
  building.quality = r.qy;
  building.priceIndex = r.pa;
}

/**
 * Why an answer to a roll holds no lists for the building: the home's refusal, a seat the relay has not moved to yet,
 * or no answer at all. @param {any} answer @param {string} place
 */
function whyNoLists(answer, place) {
  if (!answer) return 'no answer';
  if (!answer.ok) return typeof answer.why === 'string' ? answer.why : 'refused';
  return answer.seat !== place ? 'another seat' : 'no lists';
}

/**
 * The sources named `names` asked of the home, a frame's worth at a time. One not answered, or answered with no list,
 * is asked again, STOCK_TRIES times at most.
 */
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
    const again = (/** @type {string[]} */ unlisted, /** @type {string} */ why) => {
      for (const n of unlisted) a.asking.delete(n);
      if (tries < STOCK_TRIES) h.later(() => at === a && home === h && ask(unlisted, tries + 1), STOCK_AGAIN_MS);
      else askingEnded(a, h, unlisted, why);
    };
    Promise.resolve(
      h.session.roll(
        part.map((n) => a.sources.get(n)),
        h.entity?.gender === 'female' ? 'female' : 'male',
      ),
    ).then(
      (r) => {
        if (at !== a || home !== h) return;
        if (r?.why === 'off') h.off = true;
        if (!r?.ok || r.seat !== a.place || !Array.isArray(r.ls)) return again(part, whyNoLists(r, a.place));
        termsLaid(a.building, r);
        // the stock answers null for a list it could not roll: that one is asked again, the others came
        const unlisted = part.filter((_, j) => !Array.isArray(r.ls[j]));
        for (const [j, n] of part.entries()) {
          if (!Array.isArray(r.ls[j])) continue;
          a.asking.delete(n);
          came(a, n, r.ls[j]);
        }
        if (unlisted.length) again(unlisted, 'not rolled');
      },
      (e) => again(part, String(e?.message ?? 'lost')),
    );
  }
}

/**
 * The asks for `names` ended with no list. A list the game holds still waits empty, so the player is told, once a
 * building, as an unanswered search is, and the console says why. A list asked ahead of any open is asked again at it.
 * @param {NonNullable<typeof at>} a @param {NonNullable<typeof home>} h @param {string[]} names @param {string} why
 */
function askingEnded(a, h, names, why) {
  if (at !== a || home !== h || h.off) return;
  const held = names.filter((n) => waiting.has(/** @type {any[]} */ (a.handed.get(n))));
  if (!held.length) return;
  console.warn(`[stock] no list for ${held.join(', ')} at ${a.place} after ${STOCK_TRIES + 1} asks: ${why}`);
  if (a.toldAway) return;
  a.toldAway = true;
  h.say(stockAwayText());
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
 * first open. A home's cupboards are its owner's, and never asked.
 * @param {{ shelves?: any[], containers?: any[] } | null} ctx
 * @param {{ shop?: boolean, cupboards?: boolean, guild?: boolean }} [o] `guild`: a hall whose shelves are asked for too
 */
export function stockMount(ctx, { shop = false, cupboards = false, guild = false } = {}) {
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
  if (cupboards) for (const [i, c] of (ctx.containers ?? []).entries()) note(c, { k: 'house', i, bt: a.type });
  if (guild) for (let i = 0; i < 4; i++) note({}, { k: 'guild', i, bt: a.type });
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
  if (!a.sources.has(name) && s.k === 'house') return null;
  if (!a.sources.has(name)) a.sources.set(name, { k: s.k, i: s.i, bt: a.type });
  const list = a.lists.get(name);
  /** @type {any[]} */
  const out = list ? list.map((it) => copyOf(it, name)) : [];
  (list ? served : waiting).add(out);
  a.handed.set(name, out);
  a.newer.delete(name);
  ask([name]);
  return out;
}

/**
 * The source a World of Daggerfall camp's pile is asked by: its marker's site (wodShared.js wodSiteId) as an index
 * the stock keeps one list a character for, and whether a Bounty stands over the camp. @param {string} site @param {boolean} bounty
 */
export function campStockSource(site, bounty) {
  let h = 0x811c9dc5;
  for (let k = 0; k < site.length; k++) h = Math.imul(h ^ site.charCodeAt(k), 0x01000193) >>> 0;
  return { k: 'camp', i: h % STOCK_KINDS.camp.most, ...(bounty ? { b: 1 } : {}) };
}

/** How many times a search's ask is made again when the home did not answer it, and how long between two. */
export const SEARCH_ASK_TRIES = 6;
/** What the server said each search came to, by the search's key, until its press acts it out; and the searches
 *  asked and not yet answered. @type {Map<string, { o: string, items: any[] }>} */
const finds = new Map();
const searching = new Set();

/**
 * Whether the search named `key` waits for the server's word of it. Where the server stocks the places a page
 * enters, what a search turns up is the server's: the first press asks for it and answers true, and `again` is
 * called once the word came, for the press to run with it (searchToldOf). `failed` is called when the home did
 * not answer after SEARCH_ASK_TRIES. False where no server stocks, or the word is here: the press goes on.
 * @param {string} key @param {{ k: 'search', i: number, sk: string, gy?: 1 }} source @param {() => void} again @param {() => void} [failed]
 */
export function searchAsks(key, source, again, failed = () => {}) {
  const h = home;
  if (!h || h.off || !stockSourceOk(source)) return false;
  if (finds.has(key)) return false;
  if (searching.has(key)) return true;
  searching.add(key);
  const ask = (/** @type {number} */ tries) => {
    const gone = () => {
      if (home !== h) return void searching.delete(key);
      if (tries + 1 < SEARCH_ASK_TRIES) return void h.later(() => ask(tries + 1), STOCK_AGAIN_MS);
      searching.delete(key);
      failed();
    };
    Promise.resolve(h.session.roll([source], h.entity?.gender === 'female' ? 'female' : 'male')).then((r) => {
      if (home !== h) return void searching.delete(key);
      // the home keeps no rules after all: the page's own search, as before
      if (r?.why === 'off') {
        h.off = true;
        searching.delete(key);
        return again();
      }
      const list = r?.ok && Array.isArray(r.ls) ? r.ls[0] : null;
      if (!Array.isArray(list)) return gone();
      searching.delete(key);
      const o = typeof r.os?.[0] === 'string' ? r.os[0] : list.length ? 'loot' : 'nothing';
      finds.set(key, { o, items: list.map((it) => copyOf(it, nameOf(source))) });
      again();
    }, gone);
  };
  ask(0);
  return true;
}

/** The server's word of the search named `key`, taken: what it came to and its pieces, or null. @param {string} key */
export function searchToldOf(key) {
  const told = finds.get(key) ?? null;
  finds.delete(key);
  return told;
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

/**
 * The server's list for a container the page lays as a scene's own (a treasure pile, a camp's pile, a rite's chest):
 * `into`, emptied and filled with the server's pieces once its word comes, the pieces named by the list they came
 * off. Null where the server stocks nothing, and `into` is left as it is: the page rolls. `own` is the page's own
 * roll, for a home that turns out to keep no rules. A word that never comes leaves the container empty. `filled` is
 * told once the pieces are in, for a host that marks what its container held.
 * @param {any} source @param {any[]} [into] @param {(() => any[]) | null} [own] @param {(items: any[]) => void} [filled]
 */
export function stockPile(source, into = [], own = null, filled = () => {}) {
  const h = home;
  if (!h || h.off || !stockSourceOk(source)) return null;
  const name = nameOf(source);
  into.length = 0;
  waiting.add(into);
  const ask = (/** @type {number} */ tries) => {
    const again = () => {
      if (home === h && tries + 1 < STOCK_TRIES) h.later(() => ask(tries + 1), STOCK_AGAIN_MS);
    };
    Promise.resolve(h.session.roll([source], h.entity?.gender === 'female' ? 'female' : 'male')).then((r) => {
      if (home !== h) return;
      // the home keeps no rules after all: the page's own roll, as before
      if (r?.why === 'off') {
        h.off = true;
        waiting.delete(into);
        if (own) into.push(...own());
        filled(into);
        return;
      }
      const list = r?.ok && Array.isArray(r.ls) ? r.ls[0] : null;
      if (!Array.isArray(list)) return again();
      waiting.delete(into);
      served.add(into);
      into.length = 0;
      for (const it of list) into.push(copyOf(it, name));
      filled(into);
    }, again);
  };
  ask(0);
  return into;
}
