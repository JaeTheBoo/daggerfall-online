// The judge's threads (actWorker.js): a pool of their own, apart from the room workers and the main thread's sockets,
// so an act never holds a tick. An act waits in a bounded queue for a thread that is free and has loaded. One that
// waited as long as a home waits for its answer is let go unrun. A thread that runs past its time on an act is ended
// and started again, and the act is answered `error`.
import { Worker } from 'node:worker_threads';
import { JUDGE_WAIT_MS } from '../../src/net/realm/actKinds.js';
import { RESPAWN_STEADY_MS, RESPAWN_MS, RESPAWN_MAX_MS } from './pool.js';

/** The acts that may wait for a thread. Past it an act is answered busy. */
export const ACT_QUEUE_MAX = 64;
/** How long a thread may run one act before it is taken for stuck. */
export const ACT_RUN_MS = 3000;
export const BUSY = Object.freeze({ status: 503, body: Object.freeze({ ok: false, why: 'busy' }) });
const FAILED = Object.freeze({ ok: false, why: 'error' });
const WORKER = new URL('./actWorker.js', import.meta.url);

/**
 * Starts `count` threads that read the game's files at `arena2`. `run(bytes, dayRoll)` answers a request's body as
 * actVerdict.js judgeBody does, or busy, and `full` says the queue holds `queueMax` acts. `ready` settles once every
 * thread has loaded. A thread that exits outside an act says so in a line; inside one, the act's own line says it.
 */
export function createActPool({ count, arena2 = null, queueMax = ACT_QUEUE_MAX, runMs = ACT_RUN_MS, staleMs = JUDGE_WAIT_MS, log = console.log, worker = WORKER }) {
  const slots = Array.from({ length: count }, (_, index) => ({ index, worker: null, ready: false, job: null, timer: null, bornAt: 0, wait: 0, respawn: null, fault: null }));
  /** The acts waiting, oldest first. */
  const queue = [];
  /** What every thread is told besides its acts, the last of each name: a thread started again hears it first. */
  const told = new Map();
  const loaded = new Set();
  let allLoaded = () => {};
  const ready = new Promise((resolve) => {
    allLoaded = resolve;
  });
  let seq = 0;
  let closing = false;

  const settle = (job, answer) => {
    if (job.done) return;
    job.done = true;
    clearTimeout(job.timer);
    job.bytes = null;
    job.resolve(answer);
  };
  const failed = (note) => ({ status: 500, body: FAILED, note });
  /** Whether an act would wait past the queue's bound, or the judge is closing. */
  const full = () => closing || queue.length >= queueMax;

  const start = (slot, job) => {
    clearTimeout(job.timer);
    slot.job = job;
    slot.timer = setTimeout(() => stuck(slot, job), runMs);
    const { bytes, dayRoll } = job;
    job.bytes = null;
    slot.worker.postMessage({ n: job.n, bytes, ...(dayRoll ? { dayRoll } : {}) }, [bytes.buffer]);
  };
  const pump = () => {
    for (const slot of slots) if (slot.ready && !slot.job && queue.length) start(slot, queue.shift());
  };

  const spawn = (slot) => {
    slot.respawn = null;
    if (closing) return;
    const w = new Worker(worker, { workerData: { arena2 } });
    Object.assign(slot, { worker: w, ready: false, fault: null, bornAt: performance.now() });
    // queued until the thread listens, so it holds them before it says it is ready and takes an act
    for (const [post, value] of told) w.postMessage({ post, value });
    w.on('message', (m) => {
      if (slot.worker !== w) return;
      if (m?.ready) {
        slot.ready = true;
        loaded.add(slot.index);
        if (loaded.size === count) allLoaded();
      } else if (slot.job && m?.n === slot.job.n) {
        clearTimeout(slot.timer);
        const job = slot.job;
        slot.job = null;
        settle(job, m);
      }
      pump();
    });
    w.on('error', (e) => {
      if (slot.worker === w) slot.fault = e;
    });
    w.on('exit', (code) => {
      if (slot.worker !== w) return;
      clearTimeout(slot.timer);
      const job = slot.job;
      Object.assign(slot, { worker: null, ready: false, job: null });
      // A fault inside an act is said by the act's line, by its name alone: its message may quote the save.
      if (job) settle(job, failed(`thread lost: ${slot.fault?.code ?? slot.fault?.name ?? code}`));
      if (closing) return;
      const steady = performance.now() - slot.bornAt >= RESPAWN_STEADY_MS;
      slot.wait = steady ? 0 : Math.min(RESPAWN_MAX_MS, slot.wait ? slot.wait * 2 : RESPAWN_MS);
      if (!job) log(`judge: thread ${slot.index} exited with ${code}${slot.fault ? ` (${String(slot.fault.message ?? slot.fault).slice(0, 200)})` : ''}; starting again in ${slot.wait} ms`);
      slot.respawn = setTimeout(() => spawn(slot), slot.wait);
    });
  };
  /** The act ran past its time: its thread is ended and another started in its place. */
  const stuck = (slot, job) => {
    if (slot.job !== job) return;
    const old = slot.worker;
    Object.assign(slot, { worker: null, ready: false, job: null });
    settle(job, failed('stuck'));
    old?.terminate();
    spawn(slot);
  };
  for (const slot of slots) spawn(slot);

  return {
    ready,
    get full() {
      return full();
    },
    /**
     * The answer to one act's body. A Buffer or a view over a wider buffer is copied, so only its bytes cross.
     * @param {Uint8Array} bytes
     * @param {?{ day: number, roll: object }} [dayRoll] the day's roll read for a delve vault's room (vaultDayRoll.js)
     */
    run(bytes, dayRoll = null) {
      if (full()) return Promise.resolve(BUSY);
      const own = !Buffer.isBuffer(bytes) && bytes.byteOffset === 0 && bytes.byteLength === bytes.buffer.byteLength ? bytes : new Uint8Array(bytes);
      return new Promise((resolve) => {
        const job = { n: ++seq, bytes: own, dayRoll, resolve, done: false, timer: null };
        job.timer = setTimeout(() => {
          const at = queue.indexOf(job);
          if (at >= 0) queue.splice(at, 1);
          settle(job, BUSY);
        }, staleMs);
        queue.push(job);
        pump();
      });
    },
    /**
     * Tells every thread `value` under `post` (actWorker.js), and every thread started after: the chapter sheet. A
     * thread takes it between acts, never during one. @param {string} post @param {unknown} value
     */
    post(post, value) {
      told.set(post, value);
      for (const slot of slots) slot.worker?.postMessage({ post, value });
    },
    /** Every waiting and running act answered busy, and the threads ended. */
    close() {
      closing = true;
      for (const job of queue.splice(0)) settle(job, BUSY);
      for (const slot of slots) {
        clearTimeout(slot.respawn);
        clearTimeout(slot.timer);
        if (slot.job) settle(slot.job, BUSY);
        slot.job = null;
      }
      return Promise.all(slots.map((s) => s.worker?.terminate()));
    },
  };
}
