// @ts-check
// A sworn one's errand under the character's home (server/src/homeErrand.js). The page sends it abroad as before, and
// tells its home, which books it: the haul's seed is the home's, and the minute it is due back the home's, which the
// page takes up. At the return the haul is the game server's roll on that booking (systems/spoilHome.js, pool `errand`):
// the page lays that list - its gold claimed by its slot, its pieces proved as they arrive - and never its own. With no
// home that holds the rules (offline, or a home that says `off`), the page draws its own haul, as before.
import { spoilsServed, spoilsNow, spoilSession } from '../spoilHome.js';
import { errandHaul } from './revenantErrands.js';
import { haulAsList, listAsHaul } from './errandList.js';

/** The first wait before a booking is asked again when no answer came, and the longest: asked while the session
 *  lasts, so a lost answer never costs the haul. */
export const ERRAND_BOOK_RETRY_MS = 2_000;
export const ERRAND_BOOK_RETRY_MOST_MS = 60_000;
/** The answers no later booking changes: the home holds no rules for errands, or the word was not one. */
const FINAL = ['off', 'shape', 'hello'];

/** The bookings asked, by sworn one. @type {Map<string, Promise<void>>} */
const asking = new Map();
/** The sworn whose home said it holds no errands: theirs are the page's own. @type {Set<string>} */
const unheld = new Set();

const waitMs = (/** @type {number} */ ms) =>
  new Promise((done) => {
    const t = /** @type {any} */ (setTimeout(done, ms));
    t?.unref?.();
  });

/**
 * Errand `e` of sworn one `rid` told to the home, asked again until it answers; `adopt(s, due, pl, v)` takes up the
 * booking it answers (its id, its due minute, and the place and venture it holds, the page's own unless the home
 * already held one). Nothing where no home decides the spoils. @param {string} rid @param {any} e
 * @param {(s: string, due: number, pl: string, v: string) => void} adopt
 */
export function errandBook(rid, e, adopt) {
  const session = spoilSession();
  if (!spoilsServed() || !session?.errand || asking.has(rid)) return;
  const run = (async () => {
    let wait = ERRAND_BOOK_RETRY_MS;
    while (spoilSession() === session) {
      /** @type {any} */
      let r = null;
      try {
        r = await session.errand({ a: 'go', r: rid, pl: e.place, v: e.venture });
      } catch {
        r = null;
      }
      if (r?.ok === true && typeof r.s === 'string' && Number.isInteger(r.due)) return adopt(r.s, r.due, r.pl, r.v);
      if (r?.why === 'off') unheld.add(rid);
      if (FINAL.includes(r?.why)) return;
      await waitMs(wait);
      wait = Math.min(wait * 2, ERRAND_BOOK_RETRY_MOST_MS);
    }
  })().finally(() => asking.delete(rid));
  asking.set(rid, run);
}

/** Sworn one `rid` called back: its home told, so its booking is gone and its seed kept for its next. @param {string} rid */
export function errandCall(rid) {
  const session = spoilSession();
  if (!spoilsServed() || !session?.errand) return;
  void Promise.resolve(session.errand({ a: 'call', r: rid })).catch(() => {});
}

/** What a haul the home refused brings back: nothing, and no hurt. */
const NOTHING = Object.freeze({ won: true, gold: 0, units: [], items: [] });

/**
 * The haul sworn one `r` brings back from errand `e` at the player's `level`: the home's roll where a home decides the
 * spoils, undefined while it is asked (the sworn one stays abroad till it answers), nothing where it refused; the
 * page's own where no home holds the rules. An errand the home never booked is booked now, and waits for it.
 * @param {any} r @param {any} e @param {number} level @param {(s: string, due: number, pl: string, v: string) => void} adopt
 */
export function errandHaulNow(r, e, level, adopt) {
  const own = () => errandHaul(r, e, { level });
  if (!spoilsServed() || unheld.has(r?.id)) return own();
  if (typeof e?.hid !== 'string') {
    errandBook(r.id, e, adopt);
    return unheld.has(r?.id) ? own() : undefined;
  }
  const roll = spoilsNow('errand', e.hid, () => haulAsList(own()));
  if (roll === undefined) return undefined;
  return roll ? listAsHaul(roll()) : NOTHING;
}

/** The session's bookings forgotten (a test, a new session). */
export function errandServedReset() {
  asking.clear();
  unheld.clear();
}
