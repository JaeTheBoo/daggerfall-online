// A feed's queue on disk, so what the game server owes the account service or the homes outlives a restart. Records
// are written in batches before each send, and the mark under which the far end took every record is kept beside the
// log. A restart reads the records past the mark and sends them again: each far end takes a record once (a grant by its
// uid, an event by its sequence), so one sent twice costs nothing. The log is written afresh with only the records
// still owed once all were taken, or once it holds four times as many lines as are owed. A disk that fails is said
// once, and the feed goes on in memory.
import * as nodeFs from 'node:fs';
import { dirname } from 'node:path';

/** The fewest lines a log holds before it is written afresh with only what is owed. */
export const FEED_LOG_COMPACT_LINES = 4096;

/**
 * The log at `path`, its mark at `${path}.at`. `pending` is what a last run left unsent, oldest first. `add(rec)` holds a
 * record for the next `flush()`, which writes what is held; `took(recs)` marks records taken, by the records `add` or
 * `pending` handed out. `meta` is the feed's own small record, kept with the mark by `keepMeta()`.
 * @param {string} path
 * @param {{ fs?: typeof nodeFs, log?: (line: string) => void, compactLines?: number }} [o]
 */
export function openFeedLog(path, { fs = nodeFs, log = console.log, compactLines = FEED_LOG_COMPACT_LINES } = {}) {
  const atPath = `${path}.at`;
  /** Every record numbered up to the mark was taken. */
  let mark = 0;
  /** The last number handed out. */
  let last = 0;
  /** @type {Record<string, unknown>} */
  let meta = {};
  /** Numbers taken past the mark, while one below them is still out. */
  const taken = new Set();
  /** The records handed out and not yet taken, by number, oldest first. */
  const live = new Map();
  /** The numbers added since the last write. */
  const held = [];
  /** @type {WeakMap<object, number>} */
  const numbers = new WeakMap();
  /** The lines in the file. */
  let lines = 0;
  let failed = false;
  const fail = (/** @type {string} */ what, /** @type {any} */ e) => {
    if (failed) return;
    failed = true;
    log(`feed log: ${path} could not be ${what} (${e?.message ?? e}); the feed goes on in memory`);
  };

  try {
    fs.mkdirSync(dirname(path), { recursive: true });
  } catch (e) {
    fail('made a home', e);
  }
  try {
    const at = JSON.parse(fs.readFileSync(atPath, 'utf8'));
    mark = Number.isSafeInteger(at?.mark) && at.mark > 0 ? at.mark : 0;
    meta = at?.meta && typeof at.meta === 'object' ? at.meta : {};
  } catch {
    mark = 0;
  }
  last = mark;
  /** @type {any[]} */
  const pending = [];
  let text = '';
  try {
    text = fs.readFileSync(path, 'utf8');
  } catch {
    text = '';
  }
  for (const line of text.split('\n')) {
    if (!line) continue;
    lines++;
    let e = null;
    try {
      e = JSON.parse(line);
    } catch {
      continue; // a line a stop cut short
    }
    if (!Number.isSafeInteger(e?.n) || e.n <= mark || live.has(e.n) || !e.r || typeof e.r !== 'object') continue;
    numbers.set(e.r, e.n);
    live.set(e.n, e.r);
    pending.push(e.r);
    last = Math.max(last, e.n);
  }

  const lineOf = (/** @type {number} */ n) => `${JSON.stringify({ n, r: live.get(n) })}\n`;
  const keepAt = () => {
    try {
      fs.writeFileSync(`${atPath}.tmp`, JSON.stringify({ mark, meta }));
      fs.renameSync(`${atPath}.tmp`, atPath);
    } catch (e) {
      fail('marked', e);
    }
  };
  /** The log written afresh with what is owed: nothing once all was taken. */
  const rewrite = () => {
    held.length = 0;
    try {
      fs.writeFileSync(`${path}.tmp`, [...live.keys()].map(lineOf).join(''));
      fs.renameSync(`${path}.tmp`, path);
      lines = live.size;
    } catch (e) {
      fail('written', e);
    }
  };
  const flush = () => {
    if (!held.length) return;
    const out = held.splice(0).filter((n) => live.has(n));
    if (!out.length) return;
    try {
      fs.appendFileSync(path, out.map(lineOf).join(''));
      lines += out.length;
    } catch (e) {
      fail('written', e);
    }
  };
  /** @param {any[]} recs */
  const took = (recs) => {
    for (const r of recs) {
      const n = r && typeof r === 'object' ? numbers.get(r) : undefined;
      if (n == null) continue;
      numbers.delete(r);
      live.delete(n);
      if (n > mark) taken.add(n);
    }
    let moved = false;
    while (taken.has(mark + 1)) {
      taken.delete(mark + 1);
      mark++;
      moved = true;
    }
    if (live.size ? lines >= compactLines && lines >= 4 * live.size : lines > 0 || held.length > 0) rewrite();
    if (moved) keepAt();
  };
  return {
    pending,
    get meta() {
      return meta;
    },
    /** @param {Record<string, unknown>} m */
    set meta(m) {
      meta = m;
    },
    /** @param {any} rec */
    add(rec) {
      const n = ++last;
      numbers.set(rec, n);
      live.set(n, rec);
      held.push(n);
    },
    flush,
    took,
    keepMeta: keepAt,
    /** What a test reads: the mark, the last number, the records owed, the lines written and how many are held. */
    stats: () => ({ mark, last, owed: live.size, lines, held: held.length }),
  };
}
/** @typedef {ReturnType<typeof openFeedLog>} FeedLog */
