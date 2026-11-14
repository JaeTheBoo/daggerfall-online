// A room worker: one thread holding the rooms whose keys hash to it (pool.js). The main thread keeps
// the sockets and believes the hellos; this thread reads every frame after them, ticks its rooms
// 20 times a second, and sends back what its seats send, batched a turn of its loop. It has its own
// game files, read on its first build, and builds a level only in the gap after a tick.
import { parentPort, workerData } from 'node:worker_threads';
import { getHeapStatistics } from 'node:v8';
import { setImmediate } from 'node:timers';
import { RoomTable } from './rooms.js';
import { startTicking, deferBuilds, percentile } from './tick.js';
import { levelSourceFor } from './levels.js';
import { createSeatSource } from './character.js';
import { seatPlayer, seatFrame, seatLeave } from './seats.js';
import { carryJoin, carryLeave } from './seatEvents.js';
import { JOIN, FRAME, LEAVE, LAG, REREAD, PUPIL_LOST, SENT, LOG_LINES_PER_S } from './pool.js';
import { rereadSeat } from './seatReread.js';
import { noteLag } from './seatLag.js';
import { ThreadFeel } from './seatFeel.js';
import { seatPassOf } from './seatPass.js';
import { kinAskerOf, pupilLost } from './seatKin.js';

const { index, arena2 = null, places = null, accountUrl = null, homeUrl = null, enforce = false, foes = false, vitals = 'measure', foeSpells = 'page', heldSwings = 'page', rise = 'log', spawnGrants = null, grants = false, events = false, emptyKeepMs, reportMs, passKey = null, reach = 'bay' } = workerData;
const clock = () => performance.now();
// The relay's pass is read here as well as on the main thread: a seat's `id` frame comes to the seat's own thread.
// Frames posted meanwhile wait in the port until its listener stands.
const pass = await seatPassOf(passKey);
/** id, then text, then 0 for a frame or a close code: what goes back to the sockets. */
let out = [];
let logs = [];
/** The rooms dropped since the last turn and what each kept, for the main thread to hand the room's next build. A null
 *  keep is a drop that kept nothing, and the main thread lets its own keep of the room go. */
let keeps = [];
/** The takes the rooms' loot granted since the last turn, for the main thread's feed (grantFeed.js). */
let granted = [];
/** What the seats' characters did since the last turn, for the main thread's feed to their homes (homeFeed.js). */
let evented = [];
/** The carries of the seats that left, `[id, key, data]`, for the main thread to keep for their characters (pool.js). */
let carried = [];
let flushing = false;

const flush = () => {
  flushing = false;
  const turn = { q: out, logs };
  if (keeps.length) turn.keeps = keeps;
  if (granted.length) turn.grants = granted;
  if (evented.length) turn.evs = evented;
  if (carried.length) turn.carries = carried;
  try {
    parentPort.postMessage(turn);
  } catch {
    // a keep, a grant or an event that cannot be copied to the main thread is lost, never the turn's frames or carries
    parentPort.postMessage({ q: out, logs: [...logs, `worker ${index}: ${granted.length} grants, ${evented.length} events and ${keeps.length} keeps could not be sent`], ...(carried.length ? { carries: carried } : {}) });
  }
  out = [];
  logs = [];
  keeps = [];
  granted = [];
  evented = [];
  carried = [];
};
const soon = () => {
  if (flushing) return;
  flushing = true;
  setImmediate(flush);
};
const say = (line) => {
  logs.push(line);
  soon();
};
// The main thread writes every line, and a write to a pipe holds it: an overloaded worker's flood
// of flags would stall every worker's sockets. Past the budget a line is only counted.
let budget = LOG_LINES_PER_S;
let budgetAt = clock();
let dropped = 0;
const log = (line) => {
  const now = clock();
  if (now - budgetAt >= 1000) {
    budget = LOG_LINES_PER_S;
    budgetAt = now;
  }
  if (budget-- > 0) say(line);
  else dropped++;
};

const builds = deferBuilds(levelSourceFor({ arena2, places, log, reach }));
const onKeep = (key, kept) => {
  keeps.push([key, kept]);
  soon();
};
const onGrant = (grant) => {
  granted.push(grant);
  soon();
};
const onEvent = (ev) => {
  evented.push(ev);
  soon();
};
// The seats' parties are the relay's to say (seatKin.js), asked under the pass's key, only where the seats count.
const kin = events ? await kinAskerOf({ url: homeUrl, secret: passKey, log }) : null;
const rooms = new RoomTable({ placeOf: builds.placeOf, log, onKeep, onGrant: grants ? onGrant : null, onEvent: events ? onEvent : null, kin, ...(Number.isFinite(emptyKeepMs) ? { emptyKeepMs } : {}) });
const seatOf = accountUrl ? createSeatSource({ url: accountUrl, homeUrl, arena2, log, passKey }) : null;
/** @type {Map<number, any>} */
const seats = new Map();
/** The key each seat's carries go back under, for the seats whose join brought them. */
const carryKeys = new Map();
const feel = new ThreadFeel();

function join(id, { room, who, hello, kept = null, carry = undefined }) {
  if (kept) rooms.offer(room, kept);
  if (carry !== undefined) carryKeys.set(id, carryJoin(rooms.carries, who, carry));
  let closed = false;
  let seat = null;
  const conn = {
    send: (f) => {
      if (closed) return;
      const text = JSON.stringify(f);
      out.push(id, text, SENT);
      if (seat?.feel) seat.feel.bytes += text.length;
      soon();
    },
    close: (code, why) => {
      if (closed) return;
      closed = true;
      out.push(id, why, code);
      soon();
    },
    open: () => !closed && seats.has(id),
  };
  seat = seatPlayer({ rooms, conn, roomKey: room, who, hello, seatOf, log, clock, spawnGrants, enforce, foes, vitals, foeSpells, heldSwings, rise, feel, passOpen: pass?.open ?? null });
  seats.set(id, seat);
}

function leave(id) {
  const seat = seats.get(id);
  if (!seat) return;
  seats.delete(id);
  seatLeave(rooms, seat, clock(), log);
  const key = carryKeys.get(id);
  if (key === undefined) return;
  carryKeys.delete(id);
  carried.push([id, key, carryLeave(rooms.carries, key, seat)]);
  soon();
}

parentPort.on('message', (q) => {
  for (let i = 0; i < q.length; i += 3) {
    const kind = q[i];
    const id = q[i + 1];
    if (kind === FRAME) {
      const seat = seats.get(id);
      if (seat) seatFrame(rooms, seat, q[i + 2]);
    } else if (kind === JOIN) join(id, q[i + 2]);
    else if (kind === LEAVE) leave(id);
    else if (kind === LAG) noteLag(seats.get(id), q[i + 2]);
    else if (kind === REREAD) rereadSeat(seats.get(id), q[i + 2], { seatOf, clock });
    else if (kind === PUPIL_LOST) pupilLost(seats.get(id));
  }
});

let busySince = performance.eventLoopUtilization();
startTicking(
  rooms,
  (spent, late) => {
    const busy = performance.eventLoopUtilization(busySince);
    busySince = performance.eventLoopUtilization();
    const heapMb = getHeapStatistics().used_heap_size / 1e6;
    const ms = (v) => v.toFixed(2);
    say(
      `worker ${index}: rooms ${rooms.size} seats ${seats.size} ticks ${spent.length} p50 ${ms(percentile(spent, 0.5))} ms p99 ${ms(percentile(spent, 0.99))} ms` +
        ` late p99 ${ms(percentile(late, 0.99))} ms busy ${Math.round(busy.utilization * 100)}% heap ${heapMb.toFixed(0)} MB builds waiting ${builds.waiting}` +
        ` lines dropped ${dropped}`,
    );
    dropped = 0;
    const felt = feel.line(`worker ${index}`, seats.values(), reportMs);
    if (felt) say(felt);
  },
  clock,
  { after: builds.after, every: reportMs },
);
