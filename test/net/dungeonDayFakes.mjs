// @ts-check
// Fakes for the page's book of the day's dungeon rolls (src/net/dungeonDayBook.js): a clock whose timers run only when
// it is moved on, and a service door that answers as a test tells it.
import { createDungeonDayBook } from '../../src/net/dungeonDayBook.js';
import { DUNGEON_DAY_MS } from '../../src/world/dungeon/dungeonDayRoll.js';
import { lairPlaceId } from '../../src/world/tamrielDungeons.js';

/** A lair's roll, its layout seed `seed`. @param {number} seed */
export const lairRoll = (seed) => ({ kind: 4, dungeonType: 0, size: 'small', layoutSeed: seed, nameSeed: 7 });
/** Three lairs' map ids. */
export const LAIRS = [11, 12, 13].map(lairPlaceId);
/** Noon of a day, so the day's turn is half a day away. */
export const NOON = 20_000 * DUNGEON_DAY_MS + DUNGEON_DAY_MS / 2;

/** A clock whose timers run only when it is moved on. */
export function fakeClock(startMs = NOON) {
  let now = startMs;
  /** @type {Map<number, { at: number, run: () => void }>} */
  const timers = new Map();
  let nextHandle = 1;
  return {
    nowMs: () => now,
    setTimer: (/** @type {() => void} */ run, /** @type {number} */ ms) => {
      const handle = nextHandle++;
      timers.set(handle, { at: now + Math.max(0, ms), run });
      return handle;
    },
    clearTimer: (/** @type {number} */ handle) => void timers.delete(handle),
    /** Moves the clock on by `ms`, running each timer due on the way in its order. @param {number} ms */
    async advance(ms) {
      const end = now + ms;
      for (;;) {
        const due = [...timers.entries()].filter(([, timer]) => timer.at <= end).sort((a, b) => a[1].at - b[1].at)[0];
        if (!due) break;
        timers.delete(due[0]);
        now = Math.max(now, due[1].at);
        due[1].run();
        await new Promise((resolve) => setImmediate(resolve));
      }
      now = end;
    },
    pending: () => timers.size,
  };
}

/** A service door that answers each ask with `answerOf(ids)`, and remembers the asks. */
export function fakeDoor(answerOf) {
  /** @type {number[][]} */
  const asks = [];
  return {
    asks,
    days: async (/** @type {number[]} */ ids) => {
      asks.push(ids);
      return answerOf(ids);
    },
  };
}

/** The service's answer for `day`: each id's roll off `seedOf`. */
export const answerFor = (day, seedOf = () => 1) => (ids) => ({
  ok: true,
  data: { day, rolls: Object.fromEntries(ids.map((id) => [id, lairRoll(seedOf(id))])) },
});

/** A book on the fake clock and door, with `extra` deps over them. */
export const bookOn = (clock, door, extra = {}) =>
  createDungeonDayBook({ door, nowMs: clock.nowMs, setTimer: clock.setTimer, clearTimer: clock.clearTimer, ...extra });

