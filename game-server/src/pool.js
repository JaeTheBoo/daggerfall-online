// The room workers: every room lives on the one worker its key hashes to, so every seat of a room
// meets on the same thread, and each worker's rooms tick on a core of their own. The main thread
// keeps the sockets: it reads a seat's hello and nothing after, passing each frame on to the seat's
// worker as it came. Both ways go batched: FORWARD_MS of frames to a worker, and a worker's whole
// turn of its loop, a tick's frames, back.
import { Worker } from 'node:worker_threads';
import { availableParallelism } from 'node:os';
import { monitorEventLoopDelay } from 'node:perf_hooks';
import { setInterval, clearInterval } from 'node:timers';
import { REPORT_MS } from './tick.js';
import { KeptRooms } from './roomKeep.js';

/** The kinds of a main-to-worker entry: a seat's join, one of its frames, its leave, and its measured round trip. */
export const JOIN = 1;
export const FRAME = 2;
export const LEAVE = 3;
export const LAG = 4;
/** A worker-to-main entry with this code is a frame to send; any other code closes the socket. */
export const SENT = 0;
/** What a seat is closed with when its worker dies: the standard "service restart", which the client retries. */
export const CLOSE_WORKER_LOST = 1012;
/** A worker that lived this long is started again at once; one that died sooner waits, the wait doubling. */
export const RESPAWN_STEADY_MS = 10_000;
export const RESPAWN_MS = 500;
export const RESPAWN_MAX_MS = 30_000;
/**
 * How long frames gather before they go to their workers. Posted every turn of the loop, a busy
 * main thread spends a third of its time posting messages of a frame or two; a few ms is nothing
 * to a 50 ms tick.
 */
export const FORWARD_MS = 4;
/** The lines a worker logs a second at most, besides its report: enough for a room's flags, not a flood's. */
export const LOG_LINES_PER_S = 50;

const WORKER = new URL('./roomWorker.js', import.meta.url);
const DELAY_RESOLUTION_MS = 10;

/** The worker a room lives on: FNV-1a over its key, so a key meets the same worker every time. */
export function workerOf(roomKey, count) {
  let h = 0x811c9dc5;
  for (let i = 0; i < roomKey.length; i++) h = Math.imul(h ^ roomKey.charCodeAt(i), 0x01000193);
  return (h >>> 0) % count;
}

/** Half the machine's threads, and at least one: on a shared box the rest are the relay's and the account service's. */
export const defaultWorkers = (threads = availableParallelism()) => Math.max(1, Math.floor(threads / 2));

/**
 * Starts `count` room workers. `setup` is what each builds its rooms and reads its seats from: `{ arena2, places,
 * accountUrl }`, any of them null. Returns what gameServer.js seats a believed hello through: `join` hands back the
 * seat's `frame(text)`, `leave()` and `lag(ms)`, or null when its worker is down. Each worker, and this thread, logs a
 * line every `reportMs`. A dungeon a worker drops is kept here (roomKeep.js), since a worker that dies forgets it, and
 * handed to the worker that next builds the room, with its first join. With `onGrant` each worker sends its rooms'
 * grants back with its frames, and this thread hands each to it; with `onEvent`, its seats' events (seatEvents.js).
 */
export function createRoomPool({ count, setup = {}, log = console.log, reportMs = REPORT_MS, onGrant = null, onEvent = null }) {
  const slots = Array.from({ length: count }, (_, index) => ({ index, worker: null, queue: [], seats: new Set(), bornAt: 0, wait: 0, timer: null, handed: new Set() }));
  const kept = new KeptRooms();
  /** @type {Map<number, { ws: any, slot: any }>} */
  const sockets = new Map();
  let nextId = 1;
  let closing = false;
  let flushing = false;

  const flush = () => {
    flushing = false;
    for (const slot of slots) {
      if (!slot.queue.length) continue;
      slot.worker?.postMessage(slot.queue);
      slot.queue = [];
    }
  };
  const enqueue = (slot, kind, id, payload) => {
    slot.queue.push(kind, id, payload);
    if (flushing) return;
    flushing = true;
    setTimeout(flush, FORWARD_MS);
  };

  const answer = ({ q, logs, keeps, grants, evs }, slot) => {
    for (const [key, room] of keeps ?? []) {
      kept.put(key, room);
      slot.handed.delete(key);
    }
    for (let i = 0; i < q.length; i += 3) {
      const ws = sockets.get(q[i])?.ws;
      if (!ws) continue;
      if (q[i + 2] === SENT) ws.send(q[i + 1]);
      else ws.close(q[i + 2], q[i + 1]);
    }
    for (const line of logs) log(line);
    if (grants && onGrant) for (const grant of grants) onGrant(grant);
    if (evs && onEvent) for (const ev of evs) onEvent(ev);
  };

  const lost = (slot) => {
    slot.queue = [];
    for (const id of slot.seats) {
      sockets.get(id)?.ws.close(CLOSE_WORKER_LOST, 'room worker lost');
      sockets.delete(id);
    }
    slot.seats.clear();
  };

  const spawn = (slot) => {
    slot.timer = null;
    const worker = new Worker(WORKER, { workerData: { index: slot.index, ...setup, reportMs, grants: !!onGrant, events: !!onEvent } });
    slot.worker = worker;
    slot.bornAt = performance.now();
    slot.handed.clear();
    worker.on('message', (m) => answer(m, slot));
    worker.on('error', (e) => log(`worker ${slot.index}: ${e?.stack ?? e}`));
    worker.on('exit', (code) => {
      if (slot.worker !== worker) return;
      slot.worker = null;
      lost(slot);
      if (closing) return;
      const steady = performance.now() - slot.bornAt >= RESPAWN_STEADY_MS;
      slot.wait = steady ? 0 : Math.min(RESPAWN_MAX_MS, slot.wait ? slot.wait * 2 : RESPAWN_MS);
      log(`worker ${slot.index}: exited with ${code}, its seats closed; starting again in ${slot.wait} ms`);
      slot.timer = setTimeout(() => spawn(slot), slot.wait);
    });
  };
  for (const slot of slots) spawn(slot);

  const delay = monitorEventLoopDelay({ resolution: DELAY_RESOLUTION_MS });
  delay.enable();
  let busySince = performance.eventLoopUtilization();
  const report = setInterval(() => {
    const busy = performance.eventLoopUtilization(busySince);
    busySince = performance.eventLoopUtilization();
    // The histogram holds each whole sampling interval, so an idle loop reads its resolution.
    const ms = (ns) => Math.max(0, ns / 1e6 - DELAY_RESOLUTION_MS).toFixed(2);
    const up = slots.filter((s) => s.worker).length;
    const rssMb = process.memoryUsage.rss() / 1e6;
    log(
      `main: seats ${sockets.size} workers ${up}/${count} loop p50 ${ms(delay.percentile(50))} ms p99 ${ms(delay.percentile(99))} ms max ${ms(delay.max)} ms` +
        ` busy ${Math.round(busy.utilization * 100)}% rss ${rssMb.toFixed(0)} MB`,
    );
    delay.reset();
  }, reportMs);

  return {
    /** @param {{ ws: any, room: string, who: { s: string, n: string, rc?: number, ci?: string, lv?: number, cl?: number, wa?: [number, 0|1] }, hello: { tok: string, stats?: any, id?: string, sheet?: any, vt?: number } }} seat */
    join({ ws, room, who, hello }) {
      const slot = slots[workerOf(room, count)];
      if (!slot.worker) {
        ws.close(CLOSE_WORKER_LOST, 'room worker lost');
        return null;
      }
      const id = nextId++;
      sockets.set(id, { ws, slot });
      slot.seats.add(id);
      const keep = slot.handed.has(room) ? null : kept.get(room);
      if (keep) slot.handed.add(room);
      enqueue(slot, JOIN, id, { room, who: { s: who.s, n: who.n, rc: who.rc, ci: who.ci, lv: who.lv, cl: who.cl, wa: who.wa }, hello: { tok: hello.tok, stats: hello.stats, id: hello.id, sheet: hello.sheet, vt: hello.vt }, ...(keep ? { kept: keep } : {}) });
      return {
        frame: (text) => {
          if (sockets.has(id)) enqueue(slot, FRAME, id, text);
        },
        leave: () => {
          if (!sockets.delete(id)) return;
          slot.seats.delete(id);
          enqueue(slot, LEAVE, id, null);
        },
        lag: (ms) => {
          if (sockets.has(id)) enqueue(slot, LAG, id, ms);
        },
      };
    },
    /** The live workers, a slot each (null while one is starting again). */
    get workers() {
      return slots.map((s) => s.worker);
    },
    close() {
      closing = true;
      clearInterval(report);
      delay.disable();
      for (const slot of slots) clearTimeout(slot.timer);
      return Promise.all(slots.map((s) => s.worker?.terminate()));
    },
  };
}
