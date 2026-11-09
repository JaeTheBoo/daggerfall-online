// A feed's queue on disk, so what the game server owes the account service or the homes outlives a restart. Records
// are written in batches before each send, and the mark under which the far end took every record is kept beside the
// log. A record taken past the mark, while one below it is still owed, is named in a line of its own at the next write.
// A restart reads the records past the mark that no line names and sends them again: each far end takes a record once
// (a grant by its uid, an event by its sequence), so one sent twice costs nothing. The log is written afresh with only
// the records still owed once all were taken, or once it holds four times as many lines as are owed. A disk that fails
// is said once, and the feed goes on in memory.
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
  /** Every record numbered up to the mark was taken: the mark is one below the oldest still owed. */
  let mark = 0;
  /** The last number handed out. */
  let last = 0;
  /** @type {Record<string, unknown>} */
  let meta = {};
  /** The numbers taken past the mark since the last write, which a line names so a restart sends none of them. */
  const gone = [];
  /** The records handed out and not yet taken, by number, oldest first. */
  const live = new Map();
  /** The numbers added since the last write. */
  const held = [];
  /** The last number written to the file. */
  let written = 0;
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
  /** @type {{ n: number, r: any }[]} */
  const read = [];
  const dead = new Set();
  for (const line of text.split('\n')) {
    if (!line) continue;
    lines++;
    let e = null;
    try {
      e = JSON.parse(line);
    } catch {
      continue; // a line a stop cut short
    }
    if (Array.isArray(e?.x)) for (const n of e.x) dead.add(n);
    if (!Number.isSafeInteger(e?.n) || !e.r || typeof e.r !== 'object') continue;
    last = Math.max(last, e.n);
    if (e.n > mark) read.push(e);
  }
  for (const e of read) {
    if (dead.has(e.n) || live.has(e.n)) continue;
    numbers.set(e.r, e.n);
    live.set(e.n, e.r);
    pending.push(e.r);
  }
  written = last;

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
    gone.length = 0;
    written = last;
    try {
      fs.writeFileSync(`${path}.tmp`, [...live.keys()].map(lineOf).join(''));
      fs.renameSync(`${path}.tmp`, path);
      lines = live.size;
    } catch (e) {
      fail('written', e);
    }
  };
  const flush = () => {
    const out = held.splice(0).filter((n) => live.has(n));
    const x = gone.splice(0).filter((n) => n > mark);
    if (out.length) written = out[out.length - 1];
    if (!out.length && !x.length) return;
    try {
      fs.appendFileSync(path, out.map(lineOf).join('') + (x.length ? `${JSON.stringify({ x })}\n` : ''));
      lines += out.length + (x.length ? 1 : 0);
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
      if (n <= written) gone.push(n);
    }
    const oldest = live.keys().next();
    const at = oldest.done ? last : oldest.value - 1;
    const moved = at !== mark;
    mark = at;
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
