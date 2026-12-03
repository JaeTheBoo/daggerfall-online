// @ts-check
// The main thread's keep of the staff's measure (src/net/metricsLaw.js). Each thread that holds rooms hands it a
// report (roomMeter.js threadReport): its counters and events join this thread's tally (measure.js), and its rooms'
// times are summed for the minute. Once a minute it reads this thread's own load, names the rooms that took the most
// time and held the most seats, and hands the minute's batches to `send`. Nothing here runs in a tick.
import { randomBytes } from 'node:crypto';
import { monitorEventLoopDelay } from 'node:perf_hooks';
import { METRICS_VERSION, METRIC_MINUTE_MS, METRIC_ROWS_MAX, METRIC_EVENTS_MAX, METRIC_ROOMS_MAX, metricMinuteOf, metricRoomOk } from '../../src/net/metricsLaw.js';
import { REPORT_MS } from './tick.js';
import { stackWords } from './threadFaults.js';
import { gauge, gaugeMost, mergeMeasure, takeMeasure, tell } from './measure.js';
import { roomPixelOf } from './roomPixel.js';

/** A thread whose last report is older than this many of its reports counts no seats and no rooms: it is gone. */
export const THREAD_STALE_REPORTS = 3;
/** The most rooms a minute tells as slow, the slowest first. */
export const SLOW_ROOMS_MOST = 16;
/** The most rooms a minute keeps the times of; past it the room that took the least time goes. */
export const KEPT_ROOMS_MAX = 4096;
const DELAY_RESOLUTION_MS = 10;
const TURN_PAST_MS = 50;
/** The largest number a counter may tell (metricsLaw.js metricBatchOk). */
const ROW_MOST = 1e12;

const round3 = (/** @type {number} */ v) => Math.round(v * 1000) / 1000;

/**
 * The rooms a minute tells, as the law's rows `[room, x, y, seats, foes, tickMs, tickMost, ticks]`: `tickMs` the
 * time its `ticks` steps took together, `tickMost` the longest of them. Half by that time and half by its seats, so
 * a slow room with nobody in it and a crowded one that ran well both show.
 * @param {Map<string, { x: number | null, y: number | null, seats: number, foes: number, sum: number, most: number, n: number }>} rooms @param {number} [most]
 */
export function roomRowsOf(rooms, most = METRIC_ROOMS_MAX) {
  const all = [...rooms.entries()].filter(([, r]) => r.n > 0);
  const picked = new Map();
  const byTime = [...all].sort((a, b) => b[1].sum - a[1].sum);
  const bySeats = [...all].sort((a, b) => b[1].seats - a[1].seats || b[1].sum - a[1].sum);
  for (const e of byTime.slice(0, Math.ceil(most / 2))) picked.set(e[0], e[1]);
  for (const e of bySeats) if (picked.size < most) picked.set(e[0], e[1]);
  return [...picked.entries()].map(([key, r]) => [key, r.x, r.y, r.seats, r.foes, round3(r.sum), round3(r.most), r.n]).filter(metricRoomOk);
}

/**
 * A minute's batches for the account service: the counters and the rooms in the first, the events
 * METRIC_EVENTS_MAX a batch, each batch under an id of its own.
 * @param {{ rows: any[], ev: any[] }} taken @param {any[]} rooms @param {number} minute @param {number} at @param {() => string} [idOf]
 */
export function batchesOf(taken, rooms, minute, at, idOf = () => randomBytes(8).toString('hex')) {
  const n = Math.max(1, Math.ceil(taken.ev.length / METRIC_EVENTS_MAX), Math.ceil(taken.rows.length / METRIC_ROWS_MAX));
  const out = [];
  for (let i = 0; i < n; i++) {
    out.push({
      v: METRICS_VERSION,
      src: 'gs',
      id: idOf(),
      at,
      minute,
      rows: taken.rows.slice(i * METRIC_ROWS_MAX, (i + 1) * METRIC_ROWS_MAX),
      ev: taken.ev.slice(i * METRIC_EVENTS_MAX, (i + 1) * METRIC_EVENTS_MAX),
      rooms: i === 0 ? rooms : [],
    });
  }
  return out;
}

/**
 * The keep: `heard(report, index)` takes a thread's report, `minute()` closes the minute and hands each batch to
 * `send`, `start()` closes one at each minute's turn, and `close()` closes the last. `nowMs` is the wall clock.
 * @param {{ send: (batch: any) => void, log?: (line: string) => void, nowMs?: () => number, reportMs?: number }} o
 */
export function createMeasureKeep({ send, log = console.log, nowMs = Date.now, reportMs = REPORT_MS }) {
  /** Each thread's newest report: its seats, its rooms and when. @type {Map<number, { seats: number, n: number, at: number }>} */
  const threads = new Map();
  /** @type {Map<string, { x: number | null, y: number | null, seats: number, foes: number, sum: number, most: number, n: number, over: number }>} */
  let rooms = new Map();
  let windowAt = metricMinuteOf(nowMs());
  /** @type {ReturnType<typeof setTimeout> | null} */
  let timer = null;
  let busySince = performance.eventLoopUtilization();
  const delay = monitorEventLoopDelay({ resolution: DELAY_RESOLUTION_MS });
  let faultSaidAt = -Infinity;

  const heard = (/** @type {any} */ report, index = 0) => {
    if (!report || typeof report !== 'object') return;
    threads.set(index, { seats: Number(report.seats) || 0, n: Number(report.n) || 0, at: nowMs() });
    const [p50, p99, late99] = Array.isArray(report.tick) ? report.tick : [];
    if (Number.isFinite(p50)) gaugeMost('tick.p50', p50);
    if (Number.isFinite(p99)) gaugeMost('tick.p99', p99);
    if (Number.isFinite(late99)) gaugeMost('tick.late99', late99);
    mergeMeasure(report);
    for (const row of Array.isArray(report.rooms) ? report.rooms : []) {
      if (!Array.isArray(row) || typeof row[0] !== 'string') continue;
      const [key, x, y, seats, foes, sum, most, n, over] = row;
      let r = rooms.get(key);
      if (!r) {
        if (rooms.size >= KEPT_ROOMS_MAX) continue;
        rooms.set(key, (r = { x: null, y: null, seats: 0, foes: 0, sum: 0, most: 0, n: 0, over: 0 }));
      }
      if (x != null && y != null) [r.x, r.y] = [x, y];
      r.seats = Math.max(r.seats, Number(seats) || 0);
      r.foes = Math.max(r.foes, Number(foes) || 0);
      r.sum += Number(sum) || 0;
      r.most = Math.max(r.most, Number(most) || 0);
      r.n += Number(n) || 0;
      r.over += Number(over) || 0;
    }
  };

  /** This thread's own readings, and the seats and rooms of the threads still heard from. */
  const readSelf = (/** @type {number} */ now) => {
    let seats = 0;
    let held = 0;
    for (const [index, t] of threads) {
      if (now - t.at > THREAD_STALE_REPORTS * reportMs) threads.delete(index);
      else [seats, held] = [seats + t.seats, held + t.n];
    }
    gauge('seats', seats);
    gauge('rooms', held);
    const busy = performance.eventLoopUtilization(busySince);
    busySince = performance.eventLoopUtilization();
    gauge('main.busy', Math.round(busy.utilization * 100));
    // the histogram holds each whole sampling interval, so an idle loop reads its resolution
    gauge('main.loop99', round3(Math.max(0, delay.percentile(99) / 1e6 - DELAY_RESOLUTION_MS)));
    delay.reset();
    gauge('mem.rss', Math.round(process.memoryUsage.rss() / 1e6));
  };

  /** Closes the minute: answers its batches, each handed to `send`. */
  const minute = () => {
    const now = nowMs();
    const of = windowAt;
    windowAt = metricMinuteOf(now);
    readSelf(now);
    const slow = [...rooms.entries()].filter(([, r]) => r.over > 0).sort((a, b) => b[1].most - a[1].most);
    for (const [key, r] of slow.slice(0, SLOW_ROOMS_MOST)) tell('slow', 'tick', { roomKey: key }, { ms: r.sum / r.n, most: r.most, ticks: r.n, seats: r.seats, foes: r.foes }, r.over);
    const told = rooms;
    rooms = new Map();
    const pixelOf = (/** @type {string} */ key) => {
      const r = told.get(key);
      return r && r.x != null && r.y != null ? /** @type {[number, number]} */ ([r.x, r.y]) : roomPixelOf(key);
    };
    const taken = takeMeasure(pixelOf);
    if (!taken) return [];
    // one number past the law's bound would cost the minute its whole batch
    taken.rows = taken.rows.filter(([, v]) => Math.abs(v) <= ROW_MOST);
    const batches = batchesOf(taken, roomRowsOf(told), of, now);
    for (const b of batches) send(b);
    return batches;
  };

  /** A minute that throws is said and costs that minute alone. */
  const safely = () => {
    try {
      minute();
    } catch (e) {
      if (nowMs() - faultSaidAt < METRIC_MINUTE_MS) return;
      faultSaidAt = nowMs();
      log(`staff measure: a minute threw: ${stackWords(e)}`);
    }
  };
  const arm = () => {
    timer = setTimeout(
      () => {
        safely();
        arm();
      },
      // a little past the minute's turn: a timer that fired a moment early would close the same minute twice
      Math.max(1000, metricMinuteOf(nowMs()) + METRIC_MINUTE_MS - nowMs() + TURN_PAST_MS),
    );
    timer.unref?.();
  };

  return {
    heard,
    minute,
    start() {
      delay.enable();
      if (!timer) arm();
    },
    close() {
      if (timer) clearTimeout(timer);
      timer = null;
      safely();
      delay.disable();
    },
  };
}
