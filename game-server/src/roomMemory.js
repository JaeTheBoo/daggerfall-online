// What the rooms keep on disk, so a restart of the game server (a deploy's or a crash's) forgets no dungeon: its dead,
// and each container's terms and takes, as a drop keeps them (roomKeep.js). Each room worker writes a file of its own,
// on its own thread: a room's first line is whole, and each after says only what changed (the foes that fell or stood
// again, the containers whose word changed, those gone). It writes once each MEMORY_WRITE_MS after a tick, and all of
// it at the stop's drain. Once a file holds four times what it keeps, it is written afresh and put in place.
// A start reads the last run's files once, before any worker stands, and hands each room to the worker its key hashes
// to now. Each kept room lasts as its keep would have: until its time on the wall clock, which its deaths and takes
// are stamped on, so a cleared dungeon resets when it would have. A line that does not read is left out.
import * as nodeFs from 'node:fs';
import { join } from 'node:path';

/** How often a worker writes what changed in its rooms, ms: the most a crash forgets. */
export const MEMORY_WRITE_MS = 1000;
/** The fewest bytes a file holds before it is written afresh with only what it keeps. */
export const MEMORY_COMPACT_BYTES = 8 * 1024 * 1024;
/** The values GS_MEMORY takes: on (the rooms are kept under GS_FEED_DIR) or off. */
export const MEMORY_MODES = Object.freeze(['on', 'off']);
const FILE_RE = /^rooms\.(\d{1,9})\.(\d{1,4})\.log$/;
const fileOf = (/** @type {number} */ gen, /** @type {number} */ index) => `rooms.${gen}.${index}.log`;
const isNumber = (/** @type {unknown} */ v) => typeof v === 'number' && Number.isFinite(v);
const isDead = (/** @type {any} */ d) => Array.isArray(d) && Number.isSafeInteger(d[0]) && Array.isArray(d[3]) && d[3].length === 3;
const isBox = (/** @type {any} */ b) => !!b && typeof b === 'object' && typeof b.canon === 'string' && Array.isArray(b.taken) && Array.isArray(b.counts) && Array.isArray(b.bonus) && !!b.terms;

/**
 * One line read into `held`, a room's record by its key: the room whole (`f`), a change to it, or its keep let go
 * (`n`). Answers false for a line that says nothing it can read, or a change to a room it holds no whole line of.
 * @param {Map<string, any>} held @param {any} rec
 */
function replay(held, rec) {
  if (typeof rec?.k !== 'string' || !isNumber(rec.w)) return false;
  if (rec.n === 1) return held.delete(rec.k) || true;
  let r = held.get(rec.k);
  if (rec.f === 1) r = { l: 1, u: 0, w: 0, dead: new Map(), boxes: new Map() };
  if (!r) return false;
  // the room read last goes last, as a keep used last stays longest (roomKeep.js KeptRooms)
  held.delete(rec.k);
  held.set(rec.k, r);
  r.w = rec.w;
  if (isNumber(rec.u)) r.u = rec.u;
  if (isNumber(rec.l)) r.l = rec.l;
  if (isNumber(rec.y)) r.y = rec.y;
  if (isNumber(rec.p)) r.p = rec.p;
  for (const d of Array.isArray(rec.d) ? rec.d : []) if (isDead(d)) r.dead.set(d[0], d);
  for (const i of Array.isArray(rec.a) ? rec.a : []) r.dead.delete(i);
  for (const c of Array.isArray(rec.x) ? rec.x : []) r.boxes.delete(c);
  for (const b of Array.isArray(rec.b) ? rec.b : []) if (isBox(b)) r.boxes.set(b.canon, b);
  return true;
}

/** A record as the keep a room's build takes (roomKeep.js keepRoom), with the wall time of its last change. */
const keepOf = (/** @type {any} */ r) => ({ level: r.l, day: r.y ?? null, pack: r.p ?? 0, until: r.u, w: r.w, dead: [...r.dead.values()], boxes: [...r.boxes.values()] });
/** A keep as the line that holds it whole. */
const wholeLine = (/** @type {string} */ k, /** @type {any} */ kept) => `${JSON.stringify({ k, w: kept.w ?? 0, u: kept.until, f: 1, l: kept.level, y: kept.day ?? undefined, p: kept.pack || undefined, d: kept.dead, b: kept.boxes })}\n`;

/** The lines of the file at `path` read into `held`; answers how many did not read. A file that is not there is none. */
function readInto(/** @type {string} */ path, /** @type {Map<string, any>} */ held, /** @type {typeof nodeFs} */ fs) {
  let text = '';
  try {
    text = fs.readFileSync(path, 'utf8');
  } catch {
    return 0;
  }
  let unread = 0;
  for (const line of text.split('\n')) {
    if (!line) continue;
    let rec = null;
    try {
      rec = JSON.parse(line);
    } catch {
      rec = null;
    }
    if (!replay(held, rec)) unread++;
  }
  return unread;
}

/** The keeps `held` holds that last past `wall`, the room read longest ago first. */
const lasting = (/** @type {Map<string, any>} */ held, /** @type {number} */ wall) => [...held].filter(([, r]) => r.u > wall).map(([k, r]) => /** @type {[string, any]} */ ([k, keepOf(r)]));

/** `text` written whole at `path`: beside it, synced, then put in its place in one rename. */
function writeWhole(/** @type {typeof nodeFs} */ fs, /** @type {string} */ path, /** @type {string} */ text) {
  const fd = fs.openSync(`${path}.tmp`, 'w');
  try {
    fs.writeSync(fd, text);
    fs.fsyncSync(fd);
  } finally {
    fs.closeSync(fd);
  }
  fs.renameSync(`${path}.tmp`, path);
}

/**
 * The start's read, on the main thread before any worker stands: every file the last run left in `dir`, each room
 * that lasts written whole into the file of the worker `slotOf(key)` names among `count`, under the next run's
 * number, and the last run's files let go. Answers that number. A torn line, a file that does not read and a disk
 * that fails are each said in one line, and the rooms stand fresh.
 * @param {string} dir @param {{ count: number, slotOf: (key: string) => number, fs?: typeof nodeFs, now?: () => number, log?: (line: string) => void }} o
 */
export function prepareRoomMemory(dir, { count, slotOf, fs = nodeFs, now = Date.now, log = console.log }) {
  /** @type {{ name: string, gen: number }[]} */
  let files = [];
  try {
    fs.mkdirSync(dir, { recursive: true });
    for (const name of fs.readdirSync(dir)) {
      const m = FILE_RE.exec(name);
      if (m) files.push({ name, gen: Number(m[1]) });
      else if (name.endsWith('.log.tmp')) fs.rmSync(join(dir, name), { force: true });
    }
  } catch (e) {
    log(`room memory: ${dir} could not be read (${/** @type {any} */ (e)?.message ?? e}); every room stands fresh`);
    files = [];
  }
  files.sort((a, b) => a.gen - b.gen || a.name.localeCompare(b.name));
  const held = new Map();
  let unread = 0;
  for (const f of files) unread += readInto(join(dir, f.name), held, fs);
  const kept = lasting(held, now());
  const gen = (files.at(-1)?.gen ?? 0) + 1;
  const texts = Array.from({ length: count }, () => /** @type {string[]} */ ([]));
  for (const [k, keep] of kept) texts[slotOf(k)].push(wholeLine(k, keep));
  try {
    for (let i = 0; i < count; i++) writeWhole(fs, join(dir, fileOf(gen, i)), texts[i].join(''));
    for (const f of files) fs.rmSync(join(dir, f.name), { force: true });
  } catch (e) {
    log(`room memory: ${dir} could not be written (${/** @type {any} */ (e)?.message ?? e}); the rooms go on in memory`);
  }
  log(`room memory: ${kept.length} rooms kept from the last run${unread ? `, ${unread} lines that did not read left out` : ''}, in ${dir}`);
  return gen;
}

/**
 * A worker's memory: its file `rooms.<gen>.<index>.log` in `dir`, read now (a worker started again goes on from it)
 * and written afresh. `keeps` is what it held, for the room table to take before any join. `saw` marks a room's
 * containers whose word changed (before the loot's flush clears them), `tick` writes what changed once each
 * `writeMs`, `dropped` writes a dropped room's keep, and `drain` writes everything and syncs it.
 * @param {{ dir: string, gen: number, index: number, fs?: typeof nodeFs, clock?: () => number, log?: (line: string) => void, writeMs?: number, compactBytes?: number }} o
 */
export function openRoomMemory({ dir, gen, index, fs = nodeFs, clock = Date.now, log = () => {}, writeMs = MEMORY_WRITE_MS, compactBytes = MEMORY_COMPACT_BYTES }) {
  const path = join(dir, fileOf(gen, index));
  const held = new Map();
  const unread = readInto(path, held, fs);
  if (unread) log(`room memory: ${unread} lines of ${path} did not read; those rooms stand fresh`);
  const keeps = lasting(held, clock());
  /** What was last written of each room's build: whether whole, its dead by index, its containers, and those changed since. */
  const states = new WeakMap();
  /** The rooms the file holds a record of. */
  const onDisk = new Set();
  let fd = /** @type {number | null} */ (null);
  let bytes = 0;
  let wholeBytes = 0;
  let lastMs = -Infinity;
  let failed = false;
  const fail = (/** @type {string} */ what, /** @type {any} */ e) => {
    if (failed) return;
    failed = true;
    log(`room memory: ${path} could not be ${what} (${e?.message ?? e}); the rooms go on in memory`);
  };

  /** The file written whole from `lines`, and opened again to take what follows. */
  const rewrite = (/** @type {string[]} */ lines) => {
    if (failed) return;
    try {
      if (fd !== null) fs.closeSync(fd);
      fd = null;
      const text = lines.join('');
      writeWhole(fs, path, text);
      fd = fs.openSync(path, 'a');
      bytes = wholeBytes = text.length;
    } catch (e) {
      fail('written', e);
    }
  };
  rewrite(keeps.map(([k, keep]) => wholeLine(k, keep)));
  for (const [k] of keeps) onDisk.add(k);

  const append = (/** @type {string[]} */ lines) => {
    if (failed || fd === null || !lines.length) return;
    const text = lines.join('');
    try {
      fs.writeSync(fd, text);
      bytes += text.length;
    } catch (e) {
      fail('written', e);
    }
  };

  /** A dead layout foe as a keep holds it (roomKeep.js keepRoom). */
  const deadOf = (/** @type {any} */ foes, /** @type {any} */ f, /** @type {number} */ wall) => [f.i, f.t, Number.isFinite(f.killedWall) ? f.killedWall : wall - Math.max(0, foes.nowMs - f.killedMs), [...f.ai.feet]];
  /** Whether a room's foes are a dungeon's laid out, the only rooms a drop keeps anything of. */
  const kept = (/** @type {any} */ foes) => !!foes?.laidOut && !foes.led && (foes.level?.dungeon?.blocks?.length ?? 0) > 0;

  /** The room whole, its state begun again. */
  const whole = (/** @type {string} */ key, /** @type {any} */ foes, /** @type {number} */ wall) => {
    const dead = new Map();
    const d = [];
    for (const f of foes.foes) {
      if (!f.dead) continue;
      dead.set(f.i, f);
      d.push(deadOf(foes, f, wall));
    }
    const b = [];
    for (const box of foes.loot.boxes.values()) {
      const e = foes.loot.keptBox(box);
      if (e) b.push(e);
    }
    states.set(foes, { dead, canons: new Set(b.map((e) => e.canon)), dirty: new Set(), u: wall + foes.respawnMs });
    onDisk.add(key);
    return `${JSON.stringify({ k: key, w: wall, u: wall + foes.respawnMs, f: 1, l: foes.playerLevel, y: foes.rosterDay ?? undefined, p: foes.packLevel || undefined, d, b })}\n`;
  };

  /** What changed of a room since its last line, or null for nothing; with `fresh`, its time is said anew anyway. */
  const change = (/** @type {string} */ key, /** @type {any} */ foes, /** @type {number} */ wall, /** @type {boolean} */ fresh) => {
    const s = states.get(foes);
    if (!s) return whole(key, foes, wall);
    const d = [];
    const a = [];
    for (const f of foes.foes) {
      const had = s.dead.get(f.i);
      if (f.dead && had !== f) {
        s.dead.set(f.i, f);
        d.push(deadOf(foes, f, wall));
      } else if (!f.dead && had) {
        s.dead.delete(f.i);
        a.push(f.i);
      }
    }
    const x = [];
    for (const c of s.canons) {
      if (foes.loot.boxes.has(c)) continue;
      s.canons.delete(c);
      x.push(c);
    }
    const b = [];
    for (const c of s.dirty) {
      const box = foes.loot.boxes.get(c);
      const e = box ? foes.loot.keptBox(box) : null;
      if (!e) continue;
      s.canons.add(c);
      b.push(e);
    }
    s.dirty.clear();
    // a room that changes nothing for half its respawn time says its time anew, as a drop then would
    const due = fresh || s.u - wall < foes.respawnMs / 2;
    if (!d.length && !a.length && !x.length && !b.length && !due) return null;
    s.u = wall + foes.respawnMs;
    return `${JSON.stringify({ k: key, w: wall, u: s.u, ...(d.length ? { d } : {}), ...(a.length ? { a } : {}), ...(x.length ? { x } : {}), ...(b.length ? { b } : {}) })}\n`;
  };

  /** Every standing dungeon of `table` whole, and every keep it holds of a room not standing: the file afresh. */
  const compact = (/** @type {any} */ table, /** @type {number} */ wall) => {
    const lines = [];
    onDisk.clear();
    for (const [key, room] of table.rooms) if (kept(room.foes)) lines.push(whole(key, room.foes, wall));
    for (const [key, keep] of table.kept?.rooms ?? []) {
      if (table.rooms.has(key) || !(keep?.until > wall)) continue;
      onDisk.add(key);
      lines.push(wholeLine(key, keep));
    }
    rewrite(lines);
  };

  /** What changed in `table`'s rooms written: with `all`, each standing room's time too. */
  const write = (/** @type {any} */ table, all = false) => {
    if (failed) return;
    const wall = Math.trunc(clock());
    const lines = [];
    for (const [key, room] of table.rooms) {
      if (!kept(room.foes)) continue;
      try {
        const line = change(key, room.foes, wall, all);
        if (line) lines.push(line);
      } catch (e) {
        // a room whose line throws is written whole next time; the other rooms are written now
        states.delete(room.foes);
        log(`room memory: ${key} could not be written: ${/** @type {any} */ (e)?.message ?? e}`);
      }
    }
    append(lines);
    if (bytes > Math.max(compactBytes, 4 * wholeBytes)) compact(table, wall);
  };

  return {
    keeps,
    /** The room's containers whose word changed since the last flush (loot.js pending), noted before it clears them. */
    saw(/** @type {any} */ foes) {
      const pending = foes?.loot?.pending;
      if (!pending?.size) return;
      const s = states.get(foes);
      if (s) for (const c of pending) s.dirty.add(c);
    },
    /** Once a tick: what changed written, once each `writeMs`. @param {number} nowMs @param {any} table */
    tick(nowMs, table) {
      if (nowMs - lastMs < writeMs) return;
      lastMs = nowMs;
      write(table);
    },
    /** A dropped room's keep written whole, or its record let go when the drop kept nothing. */
    dropped(/** @type {string} */ key, /** @type {any} */ keep) {
      if (keep) {
        onDisk.add(key);
        return append([wholeLine(key, { ...keep, w: keep.w ?? Math.trunc(clock()) })]);
      }
      if (onDisk.delete(key)) append([`${JSON.stringify({ k: key, w: Math.trunc(clock()), n: 1 })}\n`]);
      return undefined;
    },
    write,
    /** Everything written and synced: the stop's drain. @param {any} table */
    drain(table) {
      write(table, true);
      if (failed || fd === null) return;
      try {
        fs.fsyncSync(fd);
      } catch (e) {
        fail('synced', e);
      }
    },
    close(/** @type {any} */ table) {
      this.drain(table);
      if (fd !== null) fs.closeSync(fd);
      fd = null;
    },
    /** What a test reads: the bytes in the file and in its last whole writing. */
    stats: () => ({ bytes, wholeBytes, failed }),
  };
}
/** @typedef {ReturnType<typeof openRoomMemory>} RoomMemory */

/** GS_MEMORY as whether the rooms are kept on disk, `off` when it is unset; another value stops the start. */
export function memoryFromEnv(raw) {
  if (raw == null || raw === '') return 'off';
  if (!MEMORY_MODES.includes(raw)) throw new Error(`GS_MEMORY must be one of ${MEMORY_MODES.join(', ')}: ${raw}`);
  return raw;
}
