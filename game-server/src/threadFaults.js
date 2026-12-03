// What a thread does when a piece of its own work throws or rejects: the work of one seat ends with that seat, and
// the thread goes on for every other. A room worker that dies closes every seat it holds, and the main thread that
// dies closes them all, so nothing a single seat's join, leave or record can do is left to end either.
import { tellError } from './measure.js';

/** What a seat is closed with when the server's own work for it failed: the standard "internal error", which the page retries. */
export const CLOSE_FAULT = 1011;
/** One kind of fault is logged at most once this often, with the count since the last line. */
export const FAULT_LINE_MS = 10_000;

/** A thrown thing as a log line carries it: the first lines of its stack, on one line. */
export const stackWords = (e) => String(e?.stack ?? e).split('\n').slice(0, 3).join(' | ');

/**
 * A thread's fault lines: `fault(kind, what, e)` logs `kind: what threw`, each kind once a while with its count.
 * @param {(line: string) => void} log @param {() => number} [nowMs]
 */
export function faultLines(log, nowMs = () => performance.now()) {
  /** @type {Map<string, { n: number, at: number }>} */
  const said = new Map();
  return (kind, what, e) => {
    const told = said.get(kind) ?? { n: 0, at: -Infinity };
    said.set(kind, told);
    told.n++;
    tellError(kind, e);
    const now = nowMs();
    if (now - told.at < FAULT_LINE_MS) return;
    log(`${kind}: ${what} threw (${told.n} since it last said): ${stackWords(e)}`);
    told.at = now;
    told.n = 0;
  };
}

/**
 * A seat's welcome rejected: its record's read threw, or the welcome itself. The seat is closed, so its page knocks
 * again, and its leave runs as at any close.
 * @param {{ name: string, roomKey: string }} seat @param {{ close: (code: number, why: string) => void }} conn
 */
export function welcomeFailed(seat, conn, e, log) {
  tellError('welcome', e, seat.roomKey);
  log(`seat: the welcome of ${seat.name} into ${seat.roomKey} threw: ${stackWords(e)}`);
  conn.close(CLOSE_FAULT, 'welcome failed');
}

/**
 * Hears the promises of this thread that rejected with nobody waiting: Node would end the thread for one. `process`
 * is the thread's own.
 */
export function hearRejections(process, fault) {
  process.on('unhandledRejection', (e) => fault('promise', 'a promise nobody waited on', e));
}
