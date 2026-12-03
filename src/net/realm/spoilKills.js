// @ts-check
// The kills a home keeps for the rewards they earn (server/src/homeEarned.js, game-server/src/earnedRolls.js): a
// board's bounty and a hunter's mark. Only a kill of a beast a board may post is kept, by its kind, its game day and
// whether it was stood as a mark, one row and its count for each. A row goes only by the game's own law: no posting
// it could earn may still be claimed, or no mark's week it could earn is still open, or a reward spent it. Pure.
import { bountyNames } from '../../systems/bounty/bountyBoard.js';
import { MINUTES_PER_DAY } from '../../systems/gameDate.js';
import { sharedClassicMinutes, ONLINE_MINUTES_PER_MS } from '../wire.js';
import { SPOIL_KILL_MARK as KILL_MARK, SPOIL_KILL_ROWS_MAX as KILL_ROWS_MAX } from './spoilBookShape.js';

/** How many game days after its own a posting may still be claimed (a day held, a mate's share a day older). */
export const EARNED_DAYS_BACK = 3;
/** How many game days ahead of the server's clock a page's posting may stand: a kill earns a posting from the day
 *  before the posting's on. */
export const EARNED_DAYS_AHEAD = 1;
/** The game days a real week turns: a mark is claimed in its own week or the next. */
export const GAME_DAYS_PER_WEEK = Math.round((7 * 86_400_000 * ONLINE_MINUTES_PER_MS) / MINUTES_PER_DAY);

/** The event clock's game day at wall instant `ms`, as a board posts by it (net/huntLaw.js huntGameDayAt). @param {number} ms */
export const killDayAt = (ms) => Math.floor(sharedClassicMinutes(ms) / MINUTES_PER_DAY);

/**
 * A row: `[kind, flags, game day, count]`.
 * @typedef {[number, number, number, number]} KillRow
 */

const count = (/** @type {unknown} */ v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0;

/** Whether row `r` may still earn a reward on game day `today`. @param {KillRow} r @param {number} today */
export const killRowLive = (r, today) =>
  (r[1] & KILL_MARK) !== 0
    ? today <= r[2] + 2 * GAME_DAYS_PER_WEEK
    : today <= r[2] + EARNED_DAYS_AHEAD + EARNED_DAYS_BACK;

/** `rows` with those no reward can still be earned by on game day `today` gone. @param {KillRow[]} rows @param {number} today */
export const killRowsLive = (rows, today) => rows.filter((r) => killRowLive(r, today));

/**
 * `rows` with the kills the game server told, at wall instant `ms`: each event's kind, and whether it was stood as a
 * hunter's mark. A kill of a beast no board posts earns nothing, and is not kept. The seat's own blow's, a kill it
 * fought (`as`) and a mate's it stood in the fight of (`beside`) are one each: the game server tells one a foe.
 * @param {KillRow[]} rows @param {any[]} kills @param {number} ms @returns {KillRow[]}
 */
export function killRowsHeard(rows, kills, ms) {
  const day = killDayAt(ms);
  const out = killRowsLive(
    rows.map((r) => /** @type {KillRow} */ ([...r])),
    day,
  );
  for (const ev of kills) {
    if (!count(ev?.t) || !bountyNames(ev.t)) continue;
    const flags = ev.hm === 1 ? KILL_MARK : 0;
    const row = out.find((r) => r[0] === ev.t && r[1] === flags && r[2] === day);
    if (row) row[3] += 1;
    else out.push([ev.t, flags, day, 1]);
  }
  return out.slice(-KILL_ROWS_MAX);
}

/**
 * `rows` with the kills a reward spent: `[row, n]` pairs, n of that row's count each. A row spent to 0 is gone.
 * @param {KillRow[]} rows @param {unknown} spent @returns {KillRow[]}
 */
export function killRowsSpent(rows, spent) {
  const out = rows.map((r) => /** @type {KillRow} */ ([...r]));
  for (const s of Array.isArray(spent) ? spent : []) {
    if (!Array.isArray(s) || !count(s[0]) || !count(s[1]) || !out[s[0]]) continue;
    out[s[0]][3] = Math.max(0, out[s[0]][3] - s[1]);
  }
  return out.filter((r) => r[3] > 0);
}
