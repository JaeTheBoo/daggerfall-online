// @ts-check
// The time each room's step takes, for the staff's measure (src/net/metricsLaw.js): a thread's tick is timed whole
// (tick.js), which says a worker is slow and not which room made it so. With a meter the rooms' table reads the clock
// before and after each room's step and keeps the sum, the largest and the count. With its report the thread hands
// them on, each room with its seats, its living foes and its pixel on the world's map, beside the thread's own tally.
import { SIM_TICK_MS } from '../../src/sim/index.js';
import { percentile } from './tick.js';
import { createRoomPixels } from './roomPixel.js';
import { takeMeasure } from './measure.js';

/** A room's step past this ran past the tick's whole budget. */
export const ROOM_SLOW_MS = SIM_TICK_MS;
/** The most rooms a thread hands on with one report by each rank: the time they took, and their seats. */
export const REPORT_ROOMS_MOST = 48;

const round3 = (/** @type {number} */ v) => Math.round(v * 1000) / 1000;

/** How many of a room's foes live. @param {any} room */
function livingFoes(room) {
  let n = 0;
  for (const f of room.foes?.foes ?? []) if (f && !f.dead) n++;
  return n;
}

/**
 * A row a thread hands on: `[room, x, y, seats, foes, sumMs, mostMs, ticks, over]`, `over` the ticks past ROOM_SLOW_MS.
 * @typedef {[string, number | null, number | null, number, number, number, number, number, number]} MeterRow
 */

/**
 * The first REPORT_ROOMS_MOST rows by the time they took and the first by their seats, each once.
 * @param {MeterRow[]} rows @param {number} [most]
 */
export function topRows(rows, most = REPORT_ROOMS_MOST) {
  if (rows.length <= most) return rows;
  const picked = new Set([...rows].sort((a, b) => b[5] - a[5]).slice(0, most));
  for (const r of [...rows].sort((a, b) => b[3] - a[3]).slice(0, most)) picked.add(r);
  return [...picked];
}

/**
 * A thread's meter: `timed(room, nowMs)` steps a room between two reads of `clock`, and `take()` answers the rows
 * since the last take and starts again. `pixels` remembers where each room stands (roomPixel.js).
 * @param {{ clock?: () => number, slowMs?: number, pixels?: ReturnType<typeof createRoomPixels> }} [o]
 */
export function createRoomMeter({ clock = () => performance.now(), slowMs = ROOM_SLOW_MS, pixels = createRoomPixels() } = {}) {
  /** @type {Map<any, { sum: number, most: number, n: number, over: number }>} */
  let held = new Map();
  return {
    pixels,
    timed(/** @type {any} */ room, /** @type {number} */ nowMs) {
      const t0 = clock();
      try {
        room.step(nowMs);
      } finally {
        const ms = clock() - t0;
        let s = held.get(room);
        if (!s) held.set(room, (s = { sum: 0, most: 0, n: 0, over: 0 }));
        s.sum += ms;
        s.n++;
        if (ms > s.most) s.most = ms;
        if (ms > slowMs) s.over++;
      }
    },
    /** @returns {MeterRow[]} */
    take() {
      /** @type {MeterRow[]} */
      const rows = [];
      for (const [room, s] of held) {
        const p = pixels.of(room.key, room.level ?? null);
        rows.push([room.key, p ? p[0] : null, p ? p[1] : null, room.players?.size ?? 0, livingFoes(room), round3(s.sum), round3(s.most), s.n, s.over]);
      }
      held = new Map();
      return topRows(rows);
    },
  };
}

/** The meter STAFF_METRICS asks a thread for: one under `on`, else null, and then no room's step reads a clock. @param {unknown} mode @param {() => number} [clock] */
export const roomMeterFor = (mode, clock) => (mode === 'on' ? createRoomMeter({ clock }) : null);

/**
 * What a thread hands the main thread with its report: its rooms' rows, its ticks' p50, p99 and how late their p99
 * began, its seats and rooms, and its tally's counters and events, each event with its room's pixel.
 * @param {ReturnType<typeof createRoomMeter>} meter @param {{ size: number, get: (key: string) => any }} rooms
 * @param {number} seats @param {number[]} spent @param {number[]} [late]
 */
export function threadReport(meter, rooms, seats, spent, late = []) {
  const rows = meter.take();
  const taken = takeMeasure((key) => meter.pixels.of(key, rooms.get(key)?.level ?? null));
  return {
    rooms: rows,
    tick: [round3(percentile(spent, 0.5)), round3(percentile(spent, 0.99)), round3(percentile(late, 0.99))],
    seats,
    n: rooms.size,
    rows: taken?.rows ?? [],
    ev: taken?.ev ?? [],
  };
}
