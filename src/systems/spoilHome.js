// @ts-check
// The page's spoils under its home (net/realm/spoilBook.js). A boss's or an event's spoils are the server's: the page
// hands its home the relay's receipt, and shows the list the home answers, which the game server rolled at the level
// the home holds. The pieces and the gold then arrive and are claimed as any others, and the home proves them by
// that roll. A receipt the home refuses gives nothing. With no home that holds the rules, the page rolls its own.
import { SPOIL_POOLS } from '../net/realm/spoilBook.js';
import { LOST_FINAL } from '../net/lostLaw.js';

/** The first wait before a receipt is asked again when no answer came, and the longest: it is asked while the
 *  session lasts, so a lost answer never costs what was earned. */
export const SPOIL_RETRY_MS = 2_000;
export const SPOIL_RETRY_MOST_MS = 60_000;
/** The answers no later try changes: the receipt or the reward is refused, or the home holds no rules for spoils. */
const FINAL = ['sign', 'acct', 'spent', 'shape', 'off', 'hello', 'earned', 'lapsed', 'level', 'terms'];

/** @type {{ session: any, claims: string } | null} the home's session spoils are asked through, and its claims */
let home = null;
/** @type {Map<string, { roll?: (() => any[]) | null, asking?: Promise<any> }>} a receipt's answer, by its text */
const answers = new Map();
const ANSWERS_KEPT = 64;
/** The key a floor's leftovers go by (net/lostLaw.js lostKillOf), for the pools whose floors leave pieces, from the
 *  receipt's claims: a gate's day, an Hour's slot, a Redoubt's breach and number. */
const FLOOR_OF = Object.freeze({
  gate: (/** @type {any} */ c) => (Number.isSafeInteger(c?.d) ? c.d : null),
  sd: (/** @type {any} */ c) => (Number.isSafeInteger(c?.d) ? `sd:${c.d}` : null),
  eg: (/** @type {any} */ c) => (c?.q === 'w' && typeof c.b === 'string' && Number.isSafeInteger(c.w) ? `eg:${c.b}:${c.w}` : null),
});
/** @type {Map<string, { p: string, r: string }>} a floor's receipt, by the floor's key */
const floors = new Map();
/** A receipt's claims, read off the page's own receipt with no key: they only say which floor is whose. */
function claimsOf(/** @type {string} */ receipt) {
  try {
    return JSON.parse(globalThis.atob(String(receipt.split('.')[1]).replace(/-/g, '+').replace(/_/g, '/')));
  } catch {
    return null;
  }
}

const waitMs = (/** @type {number} */ ms) => new Promise((done) => {
  const t = /** @type {any} */ (setTimeout(done, ms));
  t?.unref?.();
});

/** The home's session spoils are asked through, or null for none, and the home's claims. @param {any} session @param {unknown} [claims] */
export function setSpoilHome(session, claims = 'log') {
  home = session && typeof session.spoil === 'function' ? { session, claims: claims === 'on' ? 'on' : 'log' } : null;
  answers.clear();
}
/** Whether the home pays a kill's Tribute itself (server/src/characterHome.js), so the page adds none of its own. */
export const tributeServed = () => home?.claims === 'on';
/** The Tribute a change the home told paid, for the page to say: its `tg`, or 0. @param {any} ch */
export const tributeOfChange = (ch) => (Number.isSafeInteger(ch?.tg) && ch.tg > 0 && ch.c >= ch.tg ? ch.tg : 0);
/** `session` has left: spoils are the page's own again. @param {any} session */
export function spoilLeft(session) {
  if (home?.session === session) setSpoilHome(null);
}
/** Whether a home decides the spoils. */
export const spoilsServed = () => !!home;
/** The home's session spoils are asked through, or null. */
export const spoilSession = () => home?.session ?? null;

/**
 * The roll a receipt's spoils show: the home's list, or the page's own `local` where no home holds the rules or the
 * page kept no receipt, or null where the home refused the receipt or never answered. Asked once a receipt, its
 * answer kept.
 * @param {string} pool @param {string} receipt @param {() => any[]} local @param {{ hd?: number, w?: Record<string, number>, t?: any }} [page] what the page knows of the fight
 * @returns {Promise<(() => any[]) | null>}
 */
export function servedSpoils(pool, receipt, local, page = {}) {
  const h = home;
  if (!h || !SPOIL_POOLS.includes(pool) || typeof receipt !== 'string' || !receipt) return Promise.resolve(local);
  const d = Object.hasOwn(FLOOR_OF, pool) ? /** @type {any} */ (FLOOR_OF)[pool](claimsOf(receipt)) : null;
  if (d != null) floors.set(String(d), { p: pool, r: receipt });
  if (floors.size > ANSWERS_KEPT) floors.delete(floors.keys().next().value ?? '');
  const had = answers.get(receipt);
  if (had?.asking) return had.asking;
  if (had && had.roll !== undefined) return Promise.resolve(had.roll);
  const asking = ask(h, pool, receipt, local, page).then((roll) => {
    if (home === h) answers.set(receipt, { roll });
    return roll;
  });
  answers.set(receipt, { asking });
  if (answers.size > ANSWERS_KEPT) answers.delete(answers.keys().next().value ?? '');
  return asking;
}

/**
 * The roll as `servedSpoils` answers it, for a frame that cannot wait: undefined while the home is asked, then the
 * answer. @param {string} pool @param {string} receipt @param {() => any[]} local @param {{ hd?: number, w?: Record<string, number>, t?: any }} [page]
 * @returns {(() => any[]) | null | undefined}
 */
export function spoilsNow(pool, receipt, local, page = {}) {
  if (!home || !SPOIL_POOLS.includes(pool) || typeof receipt !== 'string' || !receipt) return local;
  const had = answers.get(receipt);
  if (had && had.roll !== undefined) return had.roll;
  void servedSpoils(pool, receipt, local, page);
  return undefined;
}

/** @param {{ session: any }} h @param {string} pool @param {string} receipt @param {() => any[]} local @param {{ hd?: number, w?: Record<string, number>, t?: any }} page */
async function ask(h, pool, receipt, local, page) {
  let wait = SPOIL_RETRY_MS;
  // asked again only where no answer came or the home could not judge yet: a home keeps a reward whose kill it has
  // not heard, and answers it when the kill comes
  while (home === h) {
    /** @type {any} */
    let r = null;
    try {
      r = await h.session.spoil({ p: pool, r: receipt, ...(page.hd === 1 ? { hd: 1 } : {}), ...(page.w ? { w: page.w } : {}), ...(page.t ? { tm: page.t } : {}) });
    } catch {
      r = null;
    }
    if (r?.ok === true && Array.isArray(r.ls)) {
      const list = r.ls;
      return () => structuredClone(list);
    }
    // a home that holds no rules for spoils: the page's own, as before
    if (r?.why === 'off') return local;
    if (FINAL.includes(r?.why)) return null;
    await waitMs(wait);
    wait = Math.min(wait * 2, SPOIL_RETRY_MOST_MS);
  }
  return null;
}

/** The pool's own roll, where a grant names none: the grant is then made as it was asked. */
const POOL_OWN = () => [];

/**
 * A receipt's spoils given through `pool` (scenes/spoilsPool.js `grant`): the home's roll where it holds the rules,
 * or the grant's own (`o.roll`, else the pool's), and nothing where the home refused. Spoils kept for another
 * character than the one standing are rolled by the page and kept, as before, since this home is not theirs.
 * `held`: whether a raid's town held. Answers what the grant answers, or false.
 * @param {{ grant: (o: any) => any, whose?: () => any }} pool @param {string} name @param {string} receipt @param {any} o @param {boolean} [held]
 */
export async function servedGrant(pool, name, receipt, o, held = false) {
  const local = typeof o.roll === 'function' ? o.roll : POOL_OWN;
  const mine = o.owner === undefined || o.owner === null || o.owner === pool.whose?.();
  const roll = mine ? await servedSpoils(name, receipt, local, { hd: held ? 1 : 0 }) : local;
  if (!roll) return false;
  return pool.grant(roll === POOL_OWN ? o : { ...o, roll });
}

/** The home's refusals of a floor's send that no later send changes: its pieces go to the pack. */
const LOST_REFUSED = ['sign', 'acct', 'day', 'source', 'shape'];

/**
 * A floor's leftovers sent through the home, which mails only pieces the server rolled for the floor's receipt
 * (server/src/homeLost.js): `ok`, `refused` (never to be taken: the pieces go to the pack), `later`, or null where
 * no home holds the floor's receipt or its rules, and the page sends them itself (net/lostSpoils.js).
 * @param {unknown} day @param {any[]} pieces @returns {Promise<'ok' | 'refused' | 'later' | null>}
 */
export async function lostServed(day, pieces) {
  const h = home;
  const f = floors.get(String(day));
  if (!h || !f || typeof h.session.leftovers !== 'function') return null;
  /** @type {any} */
  let r = null;
  try {
    r = await h.session.leftovers({ p: f.p, r: f.r, day, pieces });
  } catch {
    r = null;
  }
  if (r?.ok === true) return 'ok';
  if (r?.why === 'off') return null;
  return LOST_REFUSED.includes(r?.why) || LOST_FINAL.includes(r?.why) ? 'refused' : 'later';
}

/** The source a spoil's gold is claimed by: the receipt's slot it was rolled in, where the home rolled it.
 *  @param {any} piece */
export const spoilGold = (piece) => (typeof piece?.key === 'string' ? { kind: 'spoil', key: piece.key } : 'spoil');

/**
 * A reward's things handed to `give` one at a time: the home's roll where it holds the rules, the page's own `local`
 * at once where no home does, and nothing where the home refused. Answers the list given, or, where a home was
 * asked, a promise of it. @param {string} pool @param {string} id @param {() => any[]} local
 * @param {{ w?: Record<string, number> }} page what the page says of the reward @param {(p: any) => void} give
 * @returns {any[] | Promise<any[]>}
 */
export function servedReward(pool, id, local, page, give) {
  if (!home) {
    const ls = local();
    for (const p of ls) give(p);
    return ls;
  }
  return servedSpoils(pool, id, local, page).then((roll) => {
    const ls = roll ? roll() : [];
    for (const p of ls) give(p);
    return ls;
  });
}

/** The source a reward's gold is claimed by: its slot where the home rolled it, else the reward's own key.
 *  @param {string} kind @param {any} piece @param {string} key */
export const rewardGold = (kind, piece, key) => ({ kind, key: typeof piece?.key === 'string' ? piece.key : key });
