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
import { dayRollReadsFromEnv } from './dayRollReads.js';
import { createSeatSource } from './character.js';
import { seatPlayer, seatFrame, seatLeave } from './seats.js';
import { carryJoin, carryLeave } from './seatEvents.js';
import { JOIN, FRAME, LEAVE, LAG, REREAD, PUPIL_LOST, DRAIN, WORD, SENT, LOG_LINES_PER_S } from './pool.js';
import { seatWord } from './seatWords.js';
import { rereadSeat } from './seatReread.js';
import { noteLag } from './seatLag.js';
import { ThreadFeel } from './seatFeel.js';
import { seatPassOf } from './seatPass.js';
import { kinAskerOf, pupilLost } from './seatKin.js';
import { leadAskerOf } from './packLead.js';
import { faultLines, hearRejections, CLOSE_FAULT } from './threadFaults.js';
import { budgetedLog } from './logBudget.js';
import { setDeclared } from './ledFoes.js';
import { openRoomMemory } from './roomMemory.js';
import { setMeasure } from './measure.js';
import { roomMeterFor, threadReport } from './roomMeter.js';
import { setLootTables, lootTablesFromEnv } from './lootGround.js';
import { setArmourCostBook } from '../../src/net/armourCostSwitch.js';
import { setNewAffixBook } from '../../src/net/newAffixSwitch.js';
import { setHarderEnemiesBook } from '../../src/net/harderEnemiesSwitch.js';

const { index, arena2 = null, places = null, accountUrl = null, homeUrl = null, enforce = false, foes = false, vitals = 'measure', foeSpells = 'page', heldSwings = 'page', rise = 'log', bank = 'on', spawnGrants = null, grants = false, events = false, emptyKeepMs, reportMs, passKey = null, reach = 'bay' } = workerData;
// GS_DECLARED, as the game server's setup hands it on: this worker's for the rooms it keeps
setDeclared(workerData.declared);
const clock = () => performance.now();
// STAFF_METRICS, as the setup hands it on: this thread's tally and its rooms' meter, neither when it is off
setMeasure(workerData.measure);
const meter = roomMeterFor(workerData.measure, clock);
/** What this thread measured since its last report, for the main thread's keep (measureKeep.js). */
let measured = null;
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
  if (measured) turn.met = measured;
  measured = null;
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
// Past the budget a line is only counted, but for a line that says something threw (logBudget.js).
const budgeted = budgetedLog(say, clock, LOG_LINES_PER_S);
const log = budgeted.log;

/** What of this thread's own work threw: said once a while a kind, and the thread goes on. */
const fault = faultLines(log, clock);
hearRejections(process, fault);

// a rerolled dungeon's day room is laid from the roll the account service keeps for it (dayRollReads.js)
const dayRolls = accountUrl ? await dayRollReadsFromEnv(process.env, { url: accountUrl, log }) : null;
// a body's herb and a pile's are drawn by the gathering tables the account service keeps in force (lootGround.js)
const lootTables = accountUrl ? await lootTablesFromEnv(process.env, { url: accountUrl, log }) : null;
setLootTables(lootTables);
// and the same answer says whether worn armour adds to the cost of a cast this thread prices (spells.js), and whether
// the gear it rolls may have the newer affixes, and how large and how tough its dungeons' packs are
setArmourCostBook(lootTables);
setNewAffixBook(lootTables);
setHarderEnemiesBook(lootTables);
const builds = deferBuilds(levelSourceFor({ arena2, places, log, reach, dayRolls }));
// what a first build works out once a thread is worked out now, before any seat: it takes hundreds of milliseconds,
// and a build has only a tick's gap
setImmediate(() => void builds.warm().then((ms) => (ms == null ? null : log(`worker ${index}: warmed for its first builds in ${Math.round(ms)} ms`))));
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
// The level a party's packs grow by is its leader's, which the relay says (packLead.js).
const askLead = foes ? await leadAskerOf({ url: homeUrl, secret: passKey, log }) : null;
// The rooms' memory on disk, this worker's own file (roomMemory.js): read before any join, so its rooms stand as kept.
const memory = workerData.memory ? openRoomMemory({ ...workerData.memory, index, log }) : null;
const rooms = new RoomTable({ placeOf: builds.placeOf, log, onKeep, onGrant: grants ? onGrant : null, onEvent: events ? onEvent : null, kin, askLead, ...(Number.isFinite(emptyKeepMs) ? { emptyKeepMs } : {}), memory, meter });
for (const [key, kept] of memory?.keeps ?? []) rooms.offer(key, kept);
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
  try {
    seat = seatPlayer({ rooms, conn, roomKey: room, who, hello, seatOf, log, clock, spawnGrants, bank, enforce, foes, vitals, foeSpells, heldSwings, rise, feel, passOpen: pass?.open ?? null });
  } catch (e) {
    // A join that threw seats nobody: its socket is closed, and what the room took of it goes, so the room can empty.
    const taken = rooms.get(room)?.players.get(who.s);
    if (taken && ![...seats.values()].includes(taken)) rooms.leave(room, taken, clock());
    conn.close(CLOSE_FAULT, 'join failed');
    throw e;
  }
  seats.set(id, seat);
}

function leave(id) {
  const seat = seats.get(id);
  if (!seat) return;
  seats.delete(id);
  try {
    seatLeave(rooms, seat, clock(), log);
  } catch (e) {
    // A leave that threw still frees the room of its seat, and its carries go back as they stand.
    seat.left = true;
    rooms.leave(seat.roomKey, seat, clock());
    fault('leave', `the leave of ${seat.name} from ${seat.roomKey}`, e);
  }
  const key = carryKeys.get(id);
  if (key === undefined) return;
  carryKeys.delete(id);
  carried.push([id, key, carryLeave(rooms.carries, key, seat)]);
  soon();
}

/** The stop's ask: what the entries before it owe goes back at once, and the main thread is told it may end this thread. */
function drained() {
  // every room's memory written and synced before the thread may be ended: the stop forgets no dungeon
  try {
    memory?.drain(rooms);
  } catch (e) {
    fault('memory', 'the drain of the rooms\' memory', e);
  }
  flush();
  parentPort.postMessage({ q: [], logs: [], drained: 1 });
}

const ENTRY_NAMES = { [JOIN]: 'join', [FRAME]: 'frame', [LEAVE]: 'leave', [LAG]: 'lag', [REREAD]: 'reread', [PUPIL_LOST]: 'pupil', [WORD]: 'word' };

parentPort.on('message', (q) => {
  for (let i = 0; i < q.length; i += 3) {
    const kind = q[i];
    const id = q[i + 1];
    // One entry that throws is its own seat's: the rest of the batch, and the thread, go on.
    try {
      if (kind === FRAME) {
        const seat = seats.get(id);
        if (seat) seatFrame(rooms, seat, q[i + 2]);
      } else if (kind === JOIN) join(id, q[i + 2]);
      else if (kind === LEAVE) leave(id);
      else if (kind === LAG) noteLag(seats.get(id), q[i + 2]);
      else if (kind === REREAD) rereadSeat(seats.get(id), q[i + 2], { seatOf, clock });
      else if (kind === PUPIL_LOST) pupilLost(seats.get(id));
      else if (kind === WORD) seatWord(rooms, seats.get(id), q[i + 2]);
      else if (kind === DRAIN) drained();
    } catch (e) {
      fault(ENTRY_NAMES[kind] ?? 'entry', `seat ${id}'s ${ENTRY_NAMES[kind] ?? 'entry'}`, e);
    }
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
    // the rooms' times and this thread's tally ride the turn the report's line goes with
    if (meter) measured = threadReport(meter, rooms, seats.size, spent, late);
    say(
      `worker ${index}: rooms ${rooms.size} seats ${seats.size} ticks ${spent.length} p50 ${ms(percentile(spent, 0.5))} ms p99 ${ms(percentile(spent, 0.99))} ms` +
        ` late p99 ${ms(percentile(late, 0.99))} ms busy ${Math.round(busy.utilization * 100)}% heap ${heapMb.toFixed(0)} MB builds waiting ${builds.waiting}` +
        ` lines dropped ${budgeted.dropped()}`,
    );
    const felt = feel.line(`worker ${index}`, seats.values(), reportMs);
    if (felt) say(felt);
  },
  clock,
  { after: builds.after, every: reportMs },
);
// an empty turn tells the main thread this loop stands, so it counts the worker up (pool.js health)
soon();
