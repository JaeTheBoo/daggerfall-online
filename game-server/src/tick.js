// One drift-corrected loop a thread: every room steps once a tick, and the time each tick took,
// and how late it began, is reported every REPORT_MS so the 50 ms budget is watched from day one.
import { SIM_TICK_MS } from '../../src/sim/index.js';

export const REPORT_MS = 10_000;

/** The value at fraction `p` of the sorted samples. */
export function percentile(samples, p) {
  if (!samples.length) return 0;
  const sorted = [...samples].sort((a, b) => a - b);
  return sorted[Math.min(sorted.length - 1, Math.floor(p * sorted.length))];
}

/**
 * Steps `rooms` every tick and calls `report(spentMs[], lateMs[])` every `every` ms; returns a stop
 * function. `after(nextAtMs)` runs once each tick has stepped, in the gap before the next one.
 */
export function startTicking(rooms, report, now = () => performance.now(), { after = null, every = REPORT_MS } = {}) {
  let next = now();
  let since = next;
  let spent = [];
  let late = [];
  let timer = null;
  let stopped = false;
  const tick = () => {
    if (stopped) return;
    const t0 = now();
    late.push(Math.max(0, t0 - next));
    rooms.step(t0);
    spent.push(now() - t0);
    if (t0 - since >= every) {
      report(spent, late);
      spent = [];
      late = [];
      since = t0;
    }
    next += SIM_TICK_MS;
    after?.(next);
    timer = setTimeout(tick, Math.max(0, next - now()));
  };
  timer = setTimeout(tick, 0);
  return () => {
    stopped = true;
    clearTimeout(timer);
  };
}

/**
 * Holds a level source's builds for the gap after a tick, one a gap. A dungeon or a building takes
 * tens of ms to build, so one built as its first seat joins would land inside its thread's tick.
 * Returns the held source, for a RoomTable, and the `after` that runs them, for startTicking.
 */
export function deferBuilds(placeOf) {
  const queue = [];
  return {
    placeOf: (key) =>
      new Promise((resolve, reject) => {
        queue.push(() => {
          try {
            resolve(placeOf(key));
          } catch (e) {
            reject(e);
          }
        });
      }),
    after: () => queue.shift()?.(),
    get waiting() {
      return queue.length;
    },
  };
}
