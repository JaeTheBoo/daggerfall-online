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
import { carryKeyOf, CARRIES_MAX } from './seatEvents.js';
import { prepareRoomMemory } from './roomMemory.js';
import { readCarries, writeCarries } from './carryMemory.js';
import { journeyed } from './journeyCarry.js';
import { giftWaits, giftKnown } from './giftCarry.js';
import { bossCarried } from './bossCarry.js';
import { tellError } from './measure.js';

/**
 * The kinds of a main-to-worker entry: a seat's join, one of its frames, its leave, its measured round trip, its
 * home's ask to read its record again, and its home's word that it holds no pupil state.
 */
export const JOIN = 1;
export const FRAME = 2;
export const LEAVE = 3;
export const LAG = 4;
export const REREAD = 5;
export const PUPIL_LOST = 6;
/** The stop's ask: the worker reads every entry before it, then hands back its whole turn and says it is drained. */
export const DRAIN = 7;
/** The server's own word for a seat, by its character: a judged act's gift or a verified Renown (seatWords.js). */
export const WORD = 8;
/** The loot rates every room on the worker rolls by (lootRatesPull.js), or null for none. Its seat id is 0. */
export const LOOT_RATES = 9;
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
/**
 * How long a join waits for its character's carries to come back from the worker its last seat left. A worker answers
 * within a turn of its loop; one that has not answered by then is stuck, and the join goes on from what this thread kept.
 */
export const CARRY_WAIT_MS = 2000;
/** The frames a waiting join holds at most; past them its frames are dropped. */
export const HELD_FRAMES_MAX = 256;
/**
 * How long a stop waits for each worker to drain: its seats' last leaves, and the uses, grants and keeps they owe the
 * feeds. A worker answers within a turn of its loop; one stuck past this is ended as it stands.
 */
export const DRAIN_WAIT_MS = 3000;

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
 * With `onMeasure` it is handed what each worker measured, with the worker's index (roomMeter.js threadReport).
 * With `onEvent` this thread also keeps each realm character's carries, so a seat on any worker goes on where its last
 * seat left off: a join waits until the worker of its character's last seat hands them back, at most `carryWaitMs`.
 * `start` makes a worker of its data.
 */
export function createRoomPool({ count, setup = {}, log = console.log, reportMs = REPORT_MS, onGrant = null, onEvent = null, onMeasure = null, carryWaitMs = CARRY_WAIT_MS, drainMs = DRAIN_WAIT_MS, start = (/** @type {any} */ workerData) => new Worker(WORKER, { workerData }) }) {
  // the rooms' memory (roomMemory.js): the last run's files read once, each room handed to the worker its key hashes to
  const memory = setup.memory ? { dir: setup.memory, gen: prepareRoomMemory(setup.memory, { count, slotOf: (key) => workerOf(key, count), log }) } : null;
  const slots = Array.from({ length: count }, (_, index) => ({ index, worker: null, queue: [], seats: new Set(), bornAt: 0, wait: 0, timer: null, handed: new Set(), carried: new Map() }));
  const kept = new KeptRooms();
  /** The loot rates last posted to the workers, so a worker started again rolls by them too. */
  const lootRatesPosted = { known: false, rates: /** @type {any} */ (null) };
  /** @type {Map<number, { ws: any, slot: any, key: string | null }>} */
  const sockets = new Map();
  /**
   * Each realm character's carries (seatEvents.js carryOut), least lately seated first. `out` names the seats whose
   * worker holds them now, and `waits` the joins waiting for them.
   * @type {Map<string, { data: any, out: Set<number>, waits: number[], timer: any }>}
   */
  const carries = new Map();
  // the carries the last stop kept, each character's as its last seat handed them back (carryMemory.js)
  if (memory) for (const [key, data] of readCarries(memory.dir, { log })) carries.set(key, { data, out: new Set(), waits: [], timer: null });
  /** The joins waiting for their carries, each with the frames it was sent meanwhile. */
  const held = new Map();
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

  /** A seat's join as its worker reads it: a dropped room's keep goes with the first join to the worker that builds it. */
  const joinOf = (slot, { room, who, hello }) => {
    const keep = slot.handed.has(room) ? null : kept.get(room);
    if (keep) slot.handed.add(room);
    // the token's glyphs go too: a worker reads a staff seat off them (seats.js), for its word and its placements
    return { room, who: { s: who.s, n: who.n, rc: who.rc, ci: who.ci, lv: who.lv, cl: who.cl, wa: who.wa, ...(Array.isArray(who.g) ? { g: who.g } : {}) }, hello: { tok: hello.tok, stats: hello.stats, id: hello.id, sheet: hello.sheet, vt: hello.vt }, ...(keep ? { kept: keep } : {}) };
  };

  const carryOf = (key) => {
    let c = carries.get(key);
    if (c) return c;
    c = { data: null, out: new Set(), waits: [], timer: null };
    carries.set(key, c);
    if (carries.size > CARRIES_MAX) {
      for (const [k, o] of carries) {
        if (k === key || o.out.size || o.waits.length) continue;
        carries.delete(k);
        break;
      }
    }
    return c;
  };
  /** Posts a waiting join with its character's carries, then the frames it held. The worker holds them till it hands them back. */
  const begin = (id, key, c) => {
    const h = held.get(id);
    const s = sockets.get(id);
    held.delete(id);
    if (!h || !s) return;
    c.out.add(id);
    s.slot.carried.set(id, key);
    // a journey noted while a worker held the carries goes with them now, for the join to take (vitalsCarry.js)
    if (c.trip) [c.data, c.trip] = [{ ...(c.data ?? {}), trip: c.trip }, null];
    // and a gift kept while no seat of it was live (giftCarry.js)
    if (c.gifts) [c.data, c.gifts] = [{ ...(c.data ?? {}), gifts: [...(c.data?.gifts ?? []), ...c.gifts] }, null];
    enqueue(s.slot, JOIN, id, { ...joinOf(s.slot, h), carry: c.data });
    for (let i = 0; i < h.then.length; i += 2) enqueue(s.slot, h.then[i], id, h.then[i + 1]);
  };
  const waitFor = (key, c) => {
    if (c.timer || !c.waits.length) return;
    // the seats still out are let go: what they hand back late is not read
    c.timer = setTimeout(() => {
      c.timer = null;
      c.out.clear();
      handOn(key, c);
    }, carryWaitMs);
  };
  /** Hands the carries to the first join waiting, once no worker holds them, and keeps the rest waiting. */
  const handOn = (key, c) => {
    clearTimeout(c.timer);
    c.timer = null;
    if (!c.out.size && c.waits.length) begin(c.waits.shift(), key, c);
    if (c.waits.length) return waitFor(key, c);
    carries.delete(key);
    carries.set(key, c);
    return undefined;
  };
  const unwait = (key, id) => {
    const c = carries.get(key);
    const i = c ? c.waits.indexOf(id) : -1;
    if (i < 0) return;
    c.waits.splice(i, 1);
    if (c.waits.length) return;
    clearTimeout(c.timer);
    c.timer = null;
  };
  /** A worker hands back the carries of seat `id`, which left; null keeps what this thread had. */
  const back = (id, key, data) => {
    const c = carries.get(key);
    if (!c?.out.delete(id)) return;
    if (data) c.data = data;
    if (!c.out.size) handOn(key, c);
  };

  const answer = ({ q, logs, keeps, grants, evs, carries: given, drained, met }, slot) => {
    for (const [key, room] of keeps ?? []) {
      kept.put(key, room);
      slot.handed.delete(key);
    }
    for (const [id, key, data] of given ?? []) {
      slot.carried.delete(id);
      back(id, key, data);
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
    // what the worker measured since its last report, for the staff's measure (measureKeep.js)
    if (met && onMeasure) onMeasure(met, slot.index);
    if (drained) slot.onDrained?.();
  };

  /** Worker `slot` has read every entry posted to it and handed back its turn, or `drainMs` went by. */
  const drain = (slot) => {
    if (!slot.worker) return null;
    slot.queue.push(DRAIN, 0, null);
    slot.worker.postMessage(slot.queue);
    slot.queue = [];
    return new Promise((resolve) => {
      const timer = setTimeout(resolve, drainMs);
      slot.onDrained = () => {
        clearTimeout(timer);
        resolve(undefined);
      };
    });
  };

  const lost = (slot) => {
    slot.queue = [];
    for (const id of slot.seats) {
      const s = sockets.get(id);
      s?.ws.close(CLOSE_WORKER_LOST, 'room worker lost');
      sockets.delete(id);
      if (s?.key != null && held.delete(id)) unwait(s.key, id);
    }
    slot.seats.clear();
    const gone = [...slot.carried];
    slot.carried.clear();
    // a worker that died hands nothing back: its seats' characters go on from what this thread kept at their joins
    for (const [id, key] of gone) back(id, key, null);
  };

  const spawn = (slot) => {
    slot.timer = null;
    const worker = start({ index: slot.index, ...setup, reportMs, grants: !!onGrant, events: !!onEvent, memory });
    slot.worker = worker;
    slot.bornAt = performance.now();
    slot.handed.clear();
    // the rates go ahead of any join, so the worker's first roll is gated as the others' are
    if (lootRatesPosted.known) enqueue(slot, LOOT_RATES, 0, lootRatesPosted.rates);
    // a worker is up once its loop stands and it has said so (roomWorker.js), not as soon as it is made
    slot.heard = false;
    worker.on('message', (m) => {
      slot.heard = true;
      answer(m, slot);
    });
    worker.on('error', (e) => {
      tellError('worker', e);
      log(`worker ${slot.index}: ${e?.stack ?? e}`);
    });
    worker.on('exit', (code) => {
      if (slot.worker !== worker) return;
      slot.worker = null;
      lost(slot);
      if (closing) return;
      tellError('worker-exit', `worker ${slot.index} exited with ${code}`);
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
    /**
     * Posts the loot rates to every worker, and to every worker started after: each installs them before its next
     * entry. Null takes them away. @param {import('../../src/systems/loot/lootLevelGate.js').LootRates | null} rates
     */
    lootRates(rates) {
      lootRatesPosted.known = true;
      lootRatesPosted.rates = rates;
      for (const slot of slots) if (slot.worker) enqueue(slot, LOOT_RATES, 0, rates);
    },
    /** A journey the judge let go for realm character `ci`: noted on its carries for its next join (vitalsCarry.js journeyed). */
    journeyed(ci, trip) {
      for (const [key, c] of carries) if (key.endsWith(`\n${ci}`)) journeyed(c, trip);
    },
    /** A gift the judge gave realm character `ci` while no seat of it was live: kept on its carries for its next join
     *  (giftCarry.js). Answers whether it was. @param {string} ci @param {any} gift */
    gifted(ci, gift) {
      let kept = false;
      for (const [key, c] of carries) if (key.endsWith(`\n${ci}`) && !giftKnown(c.data, gift?.id)) kept = giftWaits(c, gift) || kept;
      return kept;
    },
    /** @param {{ ws: any, room: string, who: { s: string, n: string, rc?: number, ci?: string, lv?: number, cl?: number, wa?: [number, 0|1], g?: string[] }, hello: { tok: string, stats?: any, id?: string, sheet?:any, vt?: number } }} seat */
    join({ ws, room, who, hello }) {
      const slot = slots[workerOf(room, count)];
      if (!slot.worker) {
        ws.close(CLOSE_WORKER_LOST, 'room worker lost');
        return null;
      }
      const id = nextId++;
      const key = onEvent && who.rc === 1 && who.ci ? carryKeyOf(who.s, who.ci) : null;
      sockets.set(id, { ws, slot, key });
      slot.seats.add(id);
      if (key === null) enqueue(slot, JOIN, id, joinOf(slot, { room, who, hello }));
      else {
        const c = carryOf(key);
        held.set(id, { room, who, hello, then: [] });
        if (!c.out.size && !c.waits.length) begin(id, key, c);
        else {
          c.waits.push(id);
          waitFor(key, c);
        }
      }
      const post = (kind, payload) => {
        const h = held.get(id);
        if (!h) enqueue(slot, kind, id, payload);
        else if (h.then.length < HELD_FRAMES_MAX * 2) h.then.push(kind, payload);
      };
      return {
        frame: (text) => {
          if (sockets.has(id)) post(FRAME, text);
        },
        leave: () => {
          if (!sockets.delete(id)) return;
          slot.seats.delete(id);
          if (held.delete(id)) unwait(key, id);
          else enqueue(slot, LEAVE, id, null);
        },
        lag: (ms) => {
          if (sockets.has(id)) post(LAG, ms);
        },
        reread: (/** @type {string} */ nonce) => {
          if (sockets.has(id)) post(REREAD, nonce);
        },
        pupilLost: () => {
          if (sockets.has(id)) post(PUPIL_LOST, null);
        },
        word: (/** @type {any} */ word) => {
          if (sockets.has(id)) post(WORD, word);
        },
      };
    },
    /** The carries this thread keeps for a character (carryKeyOf), as its last seat's worker handed them back. */
    carryOf: (/** @type {string} */ key) => carries.get(key)?.data ?? null,
    /** A character's count in its carries, read or written by a boss's bridge while no worker holds them (bossCarry.js). */
    bossVit: (/** @type {string} */ s, /** @type {string} */ ci, /** @type {any} */ count = null) => {
      const c = carries.get(carryKeyOf(s, ci));
      return bossCarried(c?.data?.vit, !!c?.out.size || !!c?.waits.length, count);
    },
    /** How many room workers stand and have been heard from since they started, of how many (health.js). */
    health: () => ({ up: slots.filter((s) => s.worker && s.heard).length, of: count }),
    /** The live workers, a slot each (null while one is starting again). */
    get workers() {
      return slots.map((s) => s.worker);
    },
    async close() {
      closing = true;
      clearInterval(report);
      delay.disable();
      for (const slot of slots) clearTimeout(slot.timer);
      for (const c of carries.values()) clearTimeout(c.timer);
      // the seats' last leaves go now, and what they owe the feeds comes back, before any worker is ended
      await Promise.all(slots.map(drain));
      // every seat has handed its carries back: they are kept for the next start
      if (memory) writeCarries(memory.dir, [...carries].map(([key, c]) => [key, c.data]), { log });
      return Promise.all(slots.map((s) => s.worker?.terminate()));
    },
  };
}
