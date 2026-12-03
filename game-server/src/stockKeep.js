// The places' stock kept on disk (stock.js), so a restart of the game server stocks nothing anew: a piece a character
// took stays gone from its copy, and a piece its page still shows from before is still there to buy, so a bow or
// arrows bought across a deploy are the character's. A list is written when it is rolled and each time it gives a
// piece up: a roll whole, a character's copy only as its counts beside the roll it copies. Lines go to a file of the
// stock's day, since a list stands only that day and the next; a file older than that is deleted. A start reads the
// files of today and yesterday, the last line of each list standing. Lines are written in batches a fifth of a second
// apart, on the judge's thread, which hears a home's ask a purchase, never a frame. A line that does not read is
// left out, and a disk that fails is said once and the stock goes on in memory.
import * as nodeFs from 'node:fs';
import { join } from 'node:path';
import { clearInterval, setInterval } from 'node:timers';

/** How often the lines waiting are written, ms. */
export const STOCK_KEEP_MS = 200;
const FILE_RE = /^stock\.(\d{1,9})\.log$/;
const fileOf = (/** @type {number} */ day) => `stock.${day}.log`;
/** A list a town's yard rolls: it never sells out, and its roll is its name's alone, so nothing of it is kept. */
const YARD_RE = /^yard\|/;
/** A kept list's judged thefts (stockTheft.js), each a piece's print or kind and a count, or null. @param {unknown} j */
const judgedOf = (j) => {
  if (!j || typeof j !== 'object' || Array.isArray(j)) return null;
  const ok = Object.entries(j).filter(([k, n]) => k.length <= 64 && Number.isSafeInteger(n) && n > 0);
  return ok.length ? Object.fromEntries(ok) : null;
};
const isEntry = (/** @type {any} */ e) => !!e && Array.isArray(e.items) && Array.isArray(e.left) && Array.isArray(e.endless) && Array.isArray(e.floors) && Array.isArray(e.prints) && Array.isArray(e.kinds) && e.left.length === e.items.length;

/**
 * The stock's keep in `dir`. `lists` is what the files of `day` and the day before hold, seat by seat, each list as
 * stock.js keeps it. `put(seat, at, list)` writes a list; a character's copy names the roll it copies (`list.ref`).
 * @param {string} dir @param {{ day: () => number, fs?: typeof nodeFs, log?: (line: string) => void, timer?: boolean }} o
 */
export function openStockKeep(dir, { day, fs = nodeFs, log = console.log, timer = true }) {
  /** @type {Map<string, Map<string, any>>} */
  const lists = new Map();
  let failed = false;
  const fail = (/** @type {string} */ what, /** @type {any} */ e) => {
    if (failed) return;
    failed = true;
    log(`stock keep: ${dir} could not be ${what} (${e?.message ?? e}); the stock goes on in memory`);
  };
  const today = day();
  let unread = 0;
  /** @type {Map<string, Map<string, any>>} each seat's lines read, the last of each list standing */
  const read = new Map();
  try {
    fs.mkdirSync(dir, { recursive: true });
    const files = fs.readdirSync(dir).flatMap((name) => {
      const m = FILE_RE.exec(name);
      return m ? [{ name, day: Number(m[1]) }] : [];
    });
    for (const f of files.sort((a, b) => a.day - b.day)) {
      if (f.day < today - 1) {
        fs.rmSync(join(dir, f.name), { force: true });
        continue;
      }
      for (const line of fs.readFileSync(join(dir, f.name), 'utf8').split('\n')) {
        if (!line) continue;
        let rec = null;
        try {
          rec = JSON.parse(line);
        } catch {
          rec = null;
        }
        const ok = typeof rec?.s === 'string' && typeof rec.a === 'string' && Number.isSafeInteger(rec.d) && (isEntry(rec.e) || (typeof rec.r === 'string' && Array.isArray(rec.l)));
        if (!ok) {
          unread++;
          continue;
        }
        const seat = read.get(rec.s) ?? new Map();
        read.set(rec.s, seat);
        seat.delete(rec.a);
        seat.set(rec.a, rec);
      }
    }
  } catch (e) {
    fail('read', e);
  }
  // each copy over the roll it copies; one whose roll did not read is left out
  for (const [seat, recs] of read) {
    const mine = new Map();
    for (const [at, rec] of recs) {
      if (rec.d < today - 1) continue;
      const roll = rec.e ? null : recs.get(rec.r)?.e;
      if (!rec.e && !(isEntry(roll) && rec.l.length === roll.items.length)) {
        unread++;
        continue;
      }
      const entry = rec.e ?? { ...roll, left: [...rec.l] };
      mine.set(at, { day: rec.d, entry, owner: rec.o ?? null, paid: rec.p === true, ...(rec.sh === 1 ? { shared: true } : {}), ...(rec.r ? { ref: rec.r } : {}) });
      const judged = judgedOf(rec.j);
      if (judged) mine.get(at).judged = judged;
    }
    if (mine.size) lists.set(seat, mine);
  }
  const counted = [...lists.values()].reduce((n, l) => n + l.size, 0);
  log(`stock keep: ${counted} lists kept from the last run${unread ? `, ${unread} lines that did not read left out` : ''}, in ${dir}`);

  /** The lines waiting, by the day of their lists. @type {Map<number, string[]>} */
  let waiting = new Map();
  let swept = today;
  const flush = () => {
    if (failed || !waiting.size) return;
    const out = waiting;
    waiting = new Map();
    try {
      for (const [d, lines] of out) fs.appendFileSync(join(dir, fileOf(d)), lines.join(''));
      const now = day();
      if (now !== swept) {
        swept = now;
        for (const name of fs.readdirSync(dir)) {
          const m = FILE_RE.exec(name);
          if (m && Number(m[1]) < now - 1) fs.rmSync(join(dir, name), { force: true });
        }
      }
    } catch (e) {
      fail('written', e);
    }
  };
  const ticking = timer ? setInterval(flush, STOCK_KEEP_MS) : null;
  ticking?.unref?.();

  return {
    lists,
    /** List `at` of `seat`, as it stands now, written at the next batch. @param {string} seat @param {string} at @param {any} list */
    put(seat, at, list) {
      if (failed || !list?.entry || YARD_RE.test(at)) return;
      const head = { s: seat, a: at, d: list.day, o: list.owner ?? null, p: list.paid === true, ...(list.shared ? { sh: 1 } : {}) };
      const rec = list.ref ? { ...head, r: list.ref, l: list.entry.left } : { ...head, e: list.entry };
      // a cupboard's pieces a theft was judged of (stockTheft.js): judged once, over a restart too
      if (list.judged) Object.assign(rec, { j: list.judged });
      const lines = waiting.get(list.day) ?? [];
      waiting.set(list.day, lines);
      lines.push(`${JSON.stringify(rec)}\n`);
    },
    flush,
    close() {
      if (ticking) clearInterval(ticking);
      flush();
    },
  };
}
/** @typedef {ReturnType<typeof openStockKeep>} StockKeep */
