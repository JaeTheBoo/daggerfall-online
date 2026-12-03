// The changes the game server has made in memory and not yet saved, kept on its own disk so a crash loses none of
// them. Each change is a line, written and synced in batches a tenth of a second apart. The lines go into a file for
// each stretch of time, and a file is deleted once every change in it is saved, so the log stays as small as what
// is owed. A game server that starts reads the files the last run left and saves them before anyone plays.
import * as nodeFs from 'node:fs';
import { join } from 'node:path';
import { clearInterval, setInterval } from 'node:timers';

/** How often the lines waiting are written and synced, ms: the most a crash can lose. */
export const LOG_SYNC_MS = 100;
/** How long one file takes lines before the next is begun, ms. */
export const LOG_FILE_MS = 30_000;
const FILE_RE = /^changes-(\d{8})\.log$/;
const fileName = (/** @type {number} */ n) => `changes-${String(n).padStart(8, '0')}.log`;

/**
 * The lines the files in `dir` hold, by character, in the order they were written. A last line cut short by a crash
 * is left out. @param {string} dir @param {{ fs?: typeof nodeFs }} [o]
 * @returns {{ files: string[], changes: Map<string, import('./liveCharacter.js').Changes[]> }}
 */
export function readChangeLog(dir, { fs = nodeFs } = {}) {
  const files = fs.existsSync(dir) ? fs.readdirSync(dir).filter((f) => FILE_RE.test(f)).sort() : [];
  /** @type {Map<string, import('./liveCharacter.js').Changes[]>} */
  const changes = new Map();
  for (const f of files) {
    for (const line of fs.readFileSync(join(dir, f), 'utf8').split('\n')) {
      if (!line) continue;
      let rec = null;
      try {
        rec = JSON.parse(line);
      } catch {
        continue;
      }
      if (typeof rec?.c !== 'string' || !Number.isSafeInteger(rec?.d?.n)) continue;
      const list = changes.get(rec.c) ?? [];
      if (!list.length) changes.set(rec.c, list);
      list.push(rec.d);
    }
  }
  return { files, changes };
}

/**
 * The log, opened in `dir`. `append` takes a character's change, `saved` says the store holds a character through a
 * change, `sync` writes what waits (a timer does it unless `timer` is false), and `close` writes and stops. The
 * files an earlier run left are never written to: `forget` deletes them once they are saved.
 * @param {string} dir @param {{ fs?: typeof nodeFs, clock?: () => number, syncMs?: number, fileMs?: number, timer?: boolean, onError?: (e: unknown) => void }} [o]
 */
export function openChangeLog(dir, { fs = nodeFs, clock = Date.now, syncMs = LOG_SYNC_MS, fileMs = LOG_FILE_MS, timer = true, onError = console.error } = {}) {
  fs.mkdirSync(dir, { recursive: true });
  const old = fs.readdirSync(dir).filter((f) => FILE_RE.test(f)).sort();
  let next = old.length ? Number(/** @type {RegExpExecArray} */ (FILE_RE.exec(/** @type {string} */ (old.at(-1))))[1]) + 1 : 1;
  /** The files of this run: each one's last change by character. @type {{ file: string, tops: Map<string, number> }[]} */
  const files = [];
  /** @type {{ fd: number, since: number, tops: Map<string, number> } | null} */
  let open = null;
  /** @type {{ id: string, n: number, line: string }[]} */
  let waiting = [];
  /** The change each character is saved through. @type {Map<string, number>} */
  const marks = new Map();
  let failed = false;

  /** Every file whose changes are all saved is deleted, oldest first. */
  function prune() {
    while (files.length && files[0].tops !== open?.tops) {
      const f = files[0];
      for (const [id, n] of f.tops) if ((marks.get(id) ?? -1) < n) return;
      fs.rmSync(join(dir, f.file), { force: true });
      files.shift();
    }
    if (!files.length || (files.length === 1 && files[0].tops === open?.tops)) {
      const kept = open?.tops;
      for (const id of marks.keys()) if (!kept?.has(id)) marks.delete(id);
    }
  }

  function sync() {
    if (!waiting.length || failed) return;
    try {
      if (!open || clock() - open.since >= fileMs) {
        if (open) fs.closeSync(open.fd);
        const file = fileName(next++);
        open = { fd: fs.openSync(join(dir, file), 'a'), since: clock(), tops: new Map() };
        files.push({ file, tops: open.tops });
      }
      const lines = waiting;
      waiting = [];
      for (const l of lines) open.tops.set(l.id, l.n);
      fs.writeSync(open.fd, lines.map((l) => l.line).join(''));
      fs.fsyncSync(open.fd);
      prune();
    } catch (e) {
      // a disk that fails is said once, and the game goes on in memory: the next save still writes everything
      failed = true;
      onError(e);
    }
  }

  const ticking = timer ? setInterval(sync, syncMs) : null;
  ticking?.unref?.();

  return {
    /** @param {string} id @param {import('./liveCharacter.js').Changes} changes */
    append(id, changes) {
      waiting.push({ id, n: changes.n, line: `${JSON.stringify({ c: id, d: changes })}\n` });
    },
    /** @param {string} id @param {number} n */
    saved(id, n) {
      marks.set(id, n);
      prune();
    },
    sync,
    /** The files an earlier run left, deleted: their changes are saved. */
    forget() {
      for (const f of old.splice(0)) fs.rmSync(join(dir, f), { force: true });
    },
    close() {
      if (ticking) clearInterval(ticking);
      sync();
      if (open) fs.closeSync(open.fd);
      open = null;
    },
    /** How many files hold changes not yet saved, an earlier run's among them. */
    owed: () => files.length + old.length,
  };
}
