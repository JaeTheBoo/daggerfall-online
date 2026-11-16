// @ts-check
// The buildings a character left a moment ago, kept in its home's memory (characterHome.js). A piece bought off a
// shelf just before the door reaches the home with the pack's next read, after the relay told the leave. Its take is
// asked again at the building it was bought in: only one the character sat in and left within STOCK_LEFT_MS.
import { stockAtWide } from '../../src/net/realm/stockBook.js';

/** How long after a leave a building's shelves may still give up a piece bought there. */
export const STOCK_LEFT_MS = 30_000;
/** The most buildings kept as left. */
export const STOCK_LEFT_MAX = 4;
const BUILDING = /^interior:/;

/**
 * `left` with the relay's word on `room`: a building left is noted at `now`, one sat in again is let go.
 * @param {Map<string, number> | undefined} left @param {string} room @param {boolean} on @param {number} now
 */
export function roomsLeft(left, room, on, now) {
  const out = new Map(left ?? []);
  out.delete(room);
  if (!on && typeof room === 'string' && BUILDING.test(room)) out.set(room, now);
  while (out.size > STOCK_LEFT_MAX) out.delete(/** @type {string} */ (out.keys().next().value));
  return out;
}

/**
 * The buildings in `left` within the window at `now`, the newest first, other than `seat`.
 * @param {Map<string, number> | undefined} left @param {string | null} seat @param {number} now
 */
export function leftSeatsOf(left, seat, now) {
  return [...(left ?? [])]
    .filter(([room, at]) => room !== seat && now - at >= 0 && now - at <= STOCK_LEFT_MS)
    .sort((a, b) => b[1] - a[1])
    .map(([room]) => room);
}

/**
 * The takes of `wants` asked again at the buildings `seats`, each in turn, for those no list gave up where they were
 * asked: off a shelf, a cupboard or a treasure pile, not a list asked anywhere, and not one short of gold. A building that gives a piece up
 * marks it got, at what it costs. `gold` is what the character holds, less what the frame's takes already cost.
 * @param {{ ask: any, got: boolean | null, cost: number }[]} wants @param {string[]} seats
 * @param {(seat: string, take: any[], gold: number) => Promise<any>} ask @param {number} gold
 */
export async function askLeftRooms(wants, seats, ask, gold) {
  const missed = (/** @type {{ ask: any, got: boolean | null, cost: number }} */ w) =>
    w.got === false && w.cost === 0 && !(typeof w.ask.at === 'string' && stockAtWide(w.ask.at));
  for (const seat of seats) {
    const left = wants.filter(missed);
    if (!left.length) return;
    const spent = wants.reduce((t, w) => t + (w.got === true ? w.cost : 0), 0);
    const answer = await ask(seat, left.map((w) => w.ask), Math.max(0, gold - spent));
    const got = Array.isArray(answer?.got) ? answer.got : null;
    for (const [n, w] of left.entries()) {
      if (!got) continue;
      // a piece found that the character cannot pay for stays on the shelf, and the arrival is refused for gold
      w.got = got[n] === true;
      w.cost = Number.isSafeInteger(answer.cost?.[n]) && answer.cost[n] > 0 ? answer.cost[n] : 0;
      // what the shelf gave up, as the stock holds it: the record laid (homeServedArrivals.js)
      /** @type {any} */ (w).ps = answer.ps?.[n];
    }
  }
}
