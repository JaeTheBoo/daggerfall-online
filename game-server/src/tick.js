// One drift-corrected loop for the whole process: every room steps once a tick, and the time
// each tick took is reported every REPORT_MS so the 50 ms budget is watched from day one.
import { SIM_TICK_MS } from '../../src/sim/index.js';

export const REPORT_MS = 10_000;

/** The value at fraction `p` of the sorted samples. */
export function percentile(samples, p) {
  if (!samples.length) return 0;
  const sorted = [...samples].sort((a, b) => a - b);
  return sorted[Math.min(sorted.length - 1, Math.floor(p * sorted.length))];
}

/** Steps `rooms` every tick and calls `report(spentMs[])`; returns a stop function. */
export function startTicking(rooms, report, now = () => performance.now()) {
  let next = now();
  let since = next;
  let spent = [];
  let timer = null;
  let stopped = false;
  const tick = () => {
    if (stopped) return;
    const t0 = now();
    rooms.step(t0);
    spent.push(now() - t0);
    if (t0 - since >= REPORT_MS) {
      report(spent);
      spent = [];
      since = t0;
    }
    next += SIM_TICK_MS;
    timer = setTimeout(tick, Math.max(0, next - now()));
  };
  timer = setTimeout(tick, 0);
  return () => {
    stopped = true;
    clearTimeout(timer);
  };
}
