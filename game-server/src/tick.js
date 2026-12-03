// One drift-corrected loop a thread: every room steps once a tick, and the time each tick took,
// and how late it began, is reported every REPORT_MS so the 50 ms budget is watched from day one.
import { SIM_TICK_MS } from '../../src/sim/index.js';
import { stackWords } from './threadFaults.js';
import { tellError } from './measure.js';

export const REPORT_MS = 10_000;
/** The least time between two lines for a tick's step, or its report, that throws. */
export const FAULT_SAY_MS = 10_000;

/** The value at fraction `p` of the sorted samples. */
export function percentile(samples, p) {
  if (!samples.length) return 0;
  const sorted = [...samples].sort((a, b) => a - b);
  return sorted[Math.min(sorted.length - 1, Math.floor(p * sorted.length))];
}

/**
 * Steps `rooms` every tick and calls `report(spentMs[], lateMs[])` every `every` ms; returns a stop
 * function. `after(nextAtMs)` runs once each tick has stepped, in the gap before the next one. A step or a report that
 * throws is said in the rooms' log and the loop goes on: a tick that ended there would end every room of the thread.
 */
export function startTicking(rooms, report, now = () => performance.now(), { after = null, every = REPORT_MS } = {}) {
  let next = now();
  let since = next;
  let spent = [];
  let late = [];
  let timer = null;
  let stopped = false;
  /** When each of the loop's own faults was last said: a step that throws does so every tick. */
  const said = { step: -Infinity, report: -Infinity };
  const faulted = (what, e, t0) => {
    tellError(`tick-${what}`, e);
    if (t0 - said[what] < FAULT_SAY_MS) return;
    said[what] = t0;
    rooms.log?.(`tick: the ${what} threw: ${stackWords(e)}`);
  };
  const tick = () => {
    if (stopped) return;
    const t0 = now();
    late.push(Math.max(0, t0 - next));
    try {
      rooms.step(t0);
    } catch (e) {
      faulted('step', e, t0);
    }
    spent.push(now() - t0);
    if (t0 - since >= every) {
      try {
        report(spent, late);
      } catch (e) {
        faulted('report', e, t0);
      }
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
    /** What a first build works out once a thread, done now, where the source has such a door (levels.js). */
    warm: () => Promise.resolve(placeOf.warm?.() ?? null),
    get waiting() {
      return queue.length;
    },
  };
}
