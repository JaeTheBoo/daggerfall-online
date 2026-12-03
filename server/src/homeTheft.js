// @ts-check
// A theft the home asks the stock to judge (src/net/realm/theftLaw.js, game-server/src/stockTheft.js), where the server
// counts every skill. It earns Pickpocket as the game tallies it, and a counter's pieces the stock gave up are kept
// for the pack frame that carries them in: each arrives once, for nothing, as a quest's proved piece does.
import { skillsAllHeld } from '../../src/net/realm/saveOwners.js';
import { printOf, stacks, stackKeyOf } from '../../src/net/realm/pieceBook.js';
import { SKILLS } from '../../src/systems/skills.js';

/** How long a counter's stolen pieces wait for the pack frame that carries them, and how many are kept. */
export const STOLEN_KEPT_MS = 10 * 60_000;
export const STOLEN_KEPT_MAX = 64;

/** Whether the home judges a theft: only while every skill slot is the server's. */
export const theftJudged = () => skillsAllHeld();

/** The claims of `cs` a judged pocket makes none of: where the home judges a theft, the game server rolls a pocket and
 *  its coin comes as the rooms' loot does (game-server/src/seatDeeds.js), so a `pick` the page claims was never pinched.
 *  @param {any[]} cs */
export const picksUnjudged = (cs) => (theftJudged() ? cs.filter((c) => c?.k === 'pick') : []);

/** The Pickpocket the home holds, from the save it holds (characterHome.js _sheetOf). @param {{ skills: unknown[] }} sheet */
export function pickpocketHeld(sheet) {
  const v = sheet?.skills?.[SKILLS.Pickpocket];
  return Number.isSafeInteger(v) ? Math.max(0, Math.min(200, /** @type {number} */ (v))) : 0;
}

/**
 * The uses a theft the stock judged earns: DaggerfallTradeWindow.DoSteal tallies Pickpocket at every attempt, before
 * its roll; a stranger's cupboard (AttemptPrivatePropertyTheft) only when nobody saw it.
 * @param {'shop' | 'house'} k @param {boolean} caught
 */
export const theftUses = (k, caught) => (skillsAllHeld() && (k === 'shop' || !caught) ? { [SKILLS.Pickpocket]: 1 } : {});

const fresh = (/** @type {any[] | undefined} */ kept, /** @type {number} */ now) => (kept ?? []).filter((s) => now - s.at < STOLEN_KEPT_MS);

/** The kept thefts with a counter's pieces the stock just gave up (`asks`). @param {any[] | undefined} kept @param {any[]} asks @param {number} now */
export function stolenKept(kept, asks, now) {
  const live = fresh(kept, now);
  for (const a of asks) live.push(typeof a.p === 'string' ? { at: now, p: a.p } : { at: now, s: a.s, n: a.n });
  return live.slice(-STOLEN_KEPT_MAX);
}

/**
 * The arrivals of a pack frame the kept thefts explain, laid beside a quest's proofs (homeQuests.js questArrivals): a
 * single piece proved, a stack's count made room for. Each theft is spent on the arrival it explains. Answers the
 * thefts still kept.
 * @param {any[] | undefined} kept @param {any[]} arrivals @param {{ proved: Set<string>, room: Record<string, number> }} proofs
 * @param {number} now
 */
export function stolenArrivals(kept, arrivals, proofs, now) {
  let live = fresh(kept, now);
  for (const a of arrivals) {
    if (!a?.it || a.k === 'pile' || proofs.proved.has(a.i)) continue;
    if (stacks(a.it)) {
      const k = stackKeyOf(a.it);
      const n = live.reduce((sum, s) => sum + (s.s === k ? s.n : 0), 0);
      if (n > 0) proofs.room[k] = (proofs.room[k] ?? 0) + n;
      live = live.filter((s) => s.s !== k);
      continue;
    }
    const print = printOf(a.it);
    const at = live.findIndex((s) => s.p === print);
    if (at < 0) continue;
    proofs.proved.add(a.i);
    // a piece the stock judged stolen carries the theft's mark the home holds, whatever the page sent
    a.it.stolen = true;
    live.splice(at, 1);
  }
  return live;
}
