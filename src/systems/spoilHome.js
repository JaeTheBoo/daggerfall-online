// @ts-check
// The page's spoils under its home (net/realm/spoilBook.js). A boss's or an event's spoils are the server's: the page
// hands its home the relay's receipt, and shows the list the home answers, which the game server rolled at the level
// the home holds. The pieces and the gold then arrive and are claimed as any others, and the home proves them by
// that roll. A receipt the home refuses gives nothing. With no home that holds the rules, the page rolls its own.
import { SPOIL_POOLS, SPOIL_TRIES } from '../net/realm/spoilBook.js';

/** How many times a receipt is asked when no answer came, and the first wait between. */
export { SPOIL_TRIES };
export const SPOIL_RETRY_MS = 2_000;
/** The answers no later try changes: the receipt or the reward is refused, or the home holds no rules for spoils. */
const FINAL = ['sign', 'acct', 'spent', 'shape', 'off', 'hello', 'earned', 'lapsed', 'level', 'terms'];

/** @type {{ session: any } | null} the home's session spoils are asked through */
let home = null;
/** @type {Map<string, { roll?: (() => any[]) | null, asking?: Promise<any> }>} a receipt's answer, by its text */
const answers = new Map();
const ANSWERS_KEPT = 64;

const waitMs = (/** @type {number} */ ms) => new Promise((done) => {
  const t = /** @type {any} */ (setTimeout(done, ms));
  t?.unref?.();
});

/** The home's session spoils are asked through, or null for none. @param {any} session */
export function setSpoilHome(session) {
  home = session && typeof session.spoil === 'function' ? { session } : null;
  answers.clear();
}
/** `session` has left: spoils are the page's own again. @param {any} session */
export function spoilLeft(session) {
  if (home?.session === session) setSpoilHome(null);
}
/** Whether a home decides the spoils. */
export const spoilsServed = () => !!home;

/**
 * The roll a receipt's spoils show: the home's list, or the page's own `local` where no home holds the rules or the
 * page kept no receipt, or null where the home refused the receipt or never answered. Asked once a receipt, its
 * answer kept.
 * @param {string} pool @param {string} receipt @param {() => any[]} local @param {{ hd?: number, w?: Record<string, number> }} [page] what the page knows of the fight
 * @returns {Promise<(() => any[]) | null>}
 */
export function servedSpoils(pool, receipt, local, page = {}) {
  const h = home;
  if (!h || !SPOIL_POOLS.includes(pool) || typeof receipt !== 'string' || !receipt) return Promise.resolve(local);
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
 * answer. @param {string} pool @param {string} receipt @param {() => any[]} local @param {{ hd?: number, w?: Record<string, number> }} [page]
 * @returns {(() => any[]) | null | undefined}
 */
export function spoilsNow(pool, receipt, local, page = {}) {
  if (!home || !SPOIL_POOLS.includes(pool) || typeof receipt !== 'string' || !receipt) return local;
  const had = answers.get(receipt);
  if (had && had.roll !== undefined) return had.roll;
  void servedSpoils(pool, receipt, local, page);
  return undefined;
}

/** @param {{ session: any }} h @param {string} pool @param {string} receipt @param {() => any[]} local @param {{ hd?: number, w?: Record<string, number> }} page */
async function ask(h, pool, receipt, local, page) {
  let wait = SPOIL_RETRY_MS;
  for (let n = 0; n < SPOIL_TRIES && home === h; n++) {
    /** @type {any} */
    let r = null;
    try {
      r = await h.session.spoil({ p: pool, r: receipt, n, ...(page.hd === 1 ? { hd: 1 } : {}), ...(page.w ? { w: page.w } : {}) });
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
    wait *= 2;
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
