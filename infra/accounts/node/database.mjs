// The one database as the account service calls it: prepare / bind / first / all / run, and batch as one transaction.
// It is a SQLite file. Each process opens it for itself, and the write-ahead log lets every process read while one
// writes. A statement is compiled once a process and kept by its text.
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { DatabaseSync } from 'node:sqlite';

/** How long a write waits on another process's write before it is refused, ms. */
export const BUSY_MS = 5_000;
/** The compiled statements one process keeps. */
export const STATEMENTS_KEPT = 4_096;
/** One process's page cache, KiB, and the most of the file it maps, bytes. */
const CACHE_KIB = 65_536;
const MAP_BYTES = 1_073_741_824;
/** The write-ahead log is cut back to this once it is checkpointed, bytes. */
const LOG_KEEP_BYTES = 67_108_864;
/**
 * How a commit reaches the disk. `normal` syncs when the log is checkpointed, which the supervisor does every second:
 * a power cut can lose that last second, and a process that dies loses nothing. `full` syncs every commit, so nothing
 * is ever lost, at one sync a write: right on a disk that syncs fast.
 */
export const SYNC_MODES = Object.freeze(['normal', 'full']);

const WRITE_RE = /^\s*(?:INSERT|UPDATE|DELETE|REPLACE)\b/i;
const WITH_WRITE_RE = /^\s*WITH\b[\s\S]*\b(?:INSERT|UPDATE|DELETE|REPLACE)\b/i;
const SELECT_RE = /^\s*SELECT\b/i;
const RETURNING_RE = /\bRETURNING\b/i;
/** The migrations' ledger, as wrangler keeps it, so a database it migrated carries on here. */
const LEDGER = `CREATE TABLE IF NOT EXISTS d1_migrations (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT UNIQUE,
  applied_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP NOT NULL
)`;

/** A value as SQLite takes it: a boolean is 0 or 1, as D1 binds one. @param {unknown} v */
const bound = (v) => (typeof v === 'boolean' ? Number(v) : v instanceof ArrayBuffer ? new Uint8Array(v) : v);

/** A lock another process held past the wait is an overload to the service, which answers it as one. @param {any} e */
function refused(e) {
  if (e?.errcode !== 5 && e?.errcode !== 6 && !/database (?:table )?is locked/i.test(String(e?.message ?? ''))) return e;
  return new Error('the database is locked: overloaded', { cause: e });
}

/** The file opened with this service's settings. @param {string} file @param {{ busyMs?: number, sync?: string }} [o] */
export function openFile(file, { busyMs = BUSY_MS, sync = 'normal' } = {}) {
  if (!SYNC_MODES.includes(sync)) throw new Error(`sync ${sync}: ${SYNC_MODES.join(' or ')}`);
  const raw = new DatabaseSync(file, { timeout: busyMs });
  raw.exec(
    `PRAGMA journal_mode = WAL; PRAGMA synchronous = ${sync.toUpperCase()}; PRAGMA foreign_keys = ON; PRAGMA busy_timeout = ${Math.trunc(busyMs)}; ` +
      `PRAGMA cache_size = -${CACHE_KIB}; PRAGMA mmap_size = ${MAP_BYTES}; PRAGMA temp_store = MEMORY; PRAGMA journal_size_limit = ${LOG_KEEP_BYTES};`,
  );
  return raw;
}

/** One statement and its values. `bind` answers a new one, so a statement prepared once binds many times. */
class Statement {
  /** @param {Database} db @param {string} sql @param {unknown[]} args */
  constructor(db, sql, args) {
    this.db = db;
    this.sql = sql;
    this.args = args;
  }

  /** @param {unknown[]} args */
  bind(...args) {
    return new Statement(this.db, this.sql, args.map(bound));
  }

  /** Run now: its rows and what it changed. It never waits, so a batch's statements run with nothing between them. */
  result() {
    const kept = this.db.compiled(this.sql);
    try {
      if (!kept.write) return { success: true, results: kept.st.all(...this.args), meta: { changes: 0, rows_written: 0 } };
      if (kept.returns) {
        const results = kept.st.all(...this.args);
        const n = this.db.changes();
        return { success: true, results, meta: { changes: n, rows_written: n } };
      }
      const r = kept.st.run(...this.args);
      const n = Number(r.changes);
      return { success: true, results: [], meta: { changes: n, rows_written: n, last_row_id: Number(r.lastInsertRowid) } };
    } catch (e) {
      throw refused(e);
    }
  }

  /** The first row, one column of it when named, or null. @param {string} [column] */
  async first(column) {
    const kept = this.db.compiled(this.sql);
    let row = null;
    try {
      row = kept.write ? (this.result().results[0] ?? null) : (kept.st.get(...this.args) ?? null);
    } catch (e) {
      throw refused(e);
    }
    return column === undefined || row === null ? row : (row[column] ?? null);
  }

  async all() {
    return this.result();
  }

  async run() {
    return this.result();
  }
}

/** The database one process holds. `raw` is the file's own handle, for the tools. */
class Database {
  /** @param {DatabaseSync} raw */
  constructor(raw) {
    this.raw = raw;
    /** @type {Map<string, { st: any, write: boolean, returns: boolean }>} */
    this.kept = new Map();
    this.changed = raw.prepare('SELECT changes() AS n');
  }

  /** @param {string} sql */
  prepare(sql) {
    return new Statement(this, String(sql), []);
  }

  /** The statement compiled, the one used longest ago dropped when too many are kept. @param {string} sql */
  compiled(sql) {
    let kept = this.kept.get(sql);
    if (kept) {
      this.kept.delete(sql);
    } else {
      const write = WRITE_RE.test(sql) || WITH_WRITE_RE.test(sql);
      kept = { st: this.raw.prepare(sql), write, returns: write && RETURNING_RE.test(sql) };
      if (this.kept.size >= STATEMENTS_KEPT) this.kept.delete(this.kept.keys().next().value);
    }
    this.kept.set(sql, kept);
    return kept;
  }

  /** The rows the last write changed. */
  changes() {
    return Number(this.changed.get().n);
  }

  /**
   * The statements as one transaction: all of them, or none when one throws. A batch that only reads takes no write
   * lock; any other takes it at once, so it never fails half way for a lock. @param {Statement[]} list
   */
  async batch(list) {
    if (!Array.isArray(list) || !list.length) return [];
    const reads = list.every((st) => SELECT_RE.test(st.sql));
    try {
      this.raw.exec(reads ? 'BEGIN' : 'BEGIN IMMEDIATE');
    } catch (e) {
      throw refused(e);
    }
    try {
      const out = list.map((st) => st.result());
      this.raw.exec('COMMIT');
      return out;
    } catch (e) {
      if (this.raw.isTransaction) this.raw.exec('ROLLBACK');
      throw refused(e);
    }
  }

  close() {
    this.kept.clear();
    this.raw.close();
  }
}

/** The database at `file`, opened for one process. @param {string} file @param {{ busyMs?: number, sync?: string }} [o] */
export function openDatabase(file, o) {
  return new Database(openFile(file, o));
}

/**
 * Each migration in `dir` the ledger does not name, applied in order, each in a transaction with its ledger row.
 * Run it before any other process opens the file. Answers the names applied.
 * @param {DatabaseSync} raw @param {string} dir
 */
export function applyMigrations(raw, dir) {
  raw.exec(LEDGER);
  const done = new Set(raw.prepare('SELECT name FROM d1_migrations').all().map((/** @type {any} */ r) => String(r.name)));
  const applied = [];
  for (const name of readdirSync(dir).filter((f) => f.endsWith('.sql')).sort()) {
    if (done.has(name)) continue;
    raw.exec('BEGIN IMMEDIATE');
    try {
      raw.exec(readFileSync(join(dir, name), 'utf8'));
      raw.prepare('INSERT INTO d1_migrations (name) VALUES (?)').run(name);
      raw.exec('COMMIT');
    } catch (e) {
      if (raw.isTransaction) raw.exec('ROLLBACK');
      throw new Error(`migration ${name}: ${/** @type {any} */ (e)?.message ?? e}`, { cause: e });
    }
    applied.push(name);
  }
  return applied;
}
