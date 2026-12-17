// Migration replay: runs server-account/migrations into an in-memory SQLite database, one statement at a time as SQLite
// itself splits them, and returns the schema. The engine runs this file as a child process it stops at a deadline.
import { existsSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { DatabaseSync } from 'node:sqlite';
import { isMain } from '../../lib/isMain.mjs';
import { createMigrationsTableSql, listMigrations, MIGRATIONS_TABLE } from './migrations.mjs';

const SQL_LEAD = /^(?:\s+|;|--[^\n]*(?:\n|$)|\/\*[\s\S]*?(?:\*\/|$))*/;
const REPLAY_KINDS = ['CREATE', 'ALTER', 'DROP', 'INSERT', 'REPLACE', 'UPDATE', 'DELETE', 'WITH', 'SELECT'];
const REPLAY_PRAGMAS = ['defer_foreign_keys', 'foreign_keys'];
// Replay holds its own transaction around each migration, so a migration's own BEGIN, COMMIT and END are skipped.
const TRANSACTION_KINDS = ['BEGIN', 'COMMIT', 'END'];
// SQLite's authorizer codes (sqlite3.h): ATTACH also covers VACUUM and VACUUM INTO, which attach a database first.
const AUTH = { DENY: 1, PRAGMA: 19, ATTACH: 24, DETACH: 25, RECURSIVE: 33 };
// ALTER TABLE ... DROP COLUMN runs a read-only quick_check of the table through the authorizer.
const AUTH_PRAGMAS = [...REPLAY_PRAGMAS, 'quick_check'];
const INSPECT_PRAGMAS = ['table_info', 'index_list', 'index_info'];
const AUTH_NAMES = {
  [AUTH.PRAGMA]: 'PRAGMA',
  [AUTH.ATTACH]: 'ATTACH',
  [AUTH.DETACH]: 'DETACH',
  [AUTH.RECURSIVE]: 'recursive query',
};
const refusedIn = (name, what) =>
  new Error(
    what === AUTH_NAMES[AUTH.RECURSIVE]
      ? `Migration ${name} holds a recursive query; replay refuses it.`
      : `Migration ${name} holds a statement replay refuses (${what}).`,
  );

const isBlank = (c) => c === ' ' || c === '\t' || c === '\n' || c === '\v' || c === '\f' || c === '\r';
// SQLite reads A-Z, a-z, 0-9, _, $ and every non-ASCII character as part of a word.
const isWordChar = (c) => /[A-Za-z0-9_$]/.test(c) || c.charCodeAt(0) > 0x7f;
const fold = (s) => s.toLowerCase();

/**
 * Tokenizes SQL into words, unquoted names ("a""b", `a`, [a]), unescaped strings (''), and punctuation,
 * dropping comments and whitespace.
 * @param {string} text @returns {{ kind: 'word' | 'name' | 'string' | 'punct', value: string }[]}
 */
export function sqlTokens(text) {
  const out = [];
  const n = text.length;
  let i = 0;
  while (i < n) {
    const c = text[i];
    if (isBlank(c)) {
      i++;
    } else if (c === '-' && text[i + 1] === '-') {
      const e = text.indexOf('\n', i);
      i = e === -1 ? n : e + 1;
    } else if (c === '/' && text[i + 1] === '*') {
      const e = text.indexOf('*/', i + 2);
      i = e === -1 ? n : e + 2;
    } else if (c === "'" || c === '"' || c === '`') {
      let value = '';
      let j = i + 1;
      for (;;) {
        const k = text.indexOf(c, j);
        if (k === -1) {
          value += text.slice(j);
          j = n;
          break;
        }
        value += text.slice(j, k);
        if (text[k + 1] !== c) {
          j = k + 1;
          break;
        }
        value += c;
        j = k + 2;
      }
      out.push({ kind: c === "'" ? 'string' : 'name', value });
      i = j;
    } else if (c === '[') {
      const k = text.indexOf(']', i + 1);
      const e = k === -1 ? n : k;
      out.push({ kind: 'name', value: text.slice(i + 1, e) });
      i = e + 1;
    } else if (isWordChar(c)) {
      let j = i + 1;
      while (j < n && isWordChar(text[j])) j++;
      out.push({ kind: 'word', value: text.slice(i, j) });
      i = j;
    } else {
      out.push({ kind: 'punct', value: c });
      i++;
    }
  }
  return out;
}

const isWord = (t, w) => t?.kind === 'word' && t.value.toUpperCase() === w;
const isPunct = (t, p) => t?.kind === 'punct' && t.value === p;

/** @param {ReturnType<typeof sqlTokens>} t @param {number} open index of a '(' @returns {number} index after its ')' */
function afterParens(t, open) {
  let depth = 0;
  for (let i = open; i < t.length; i++) {
    if (isPunct(t[i], '(')) depth++;
    else if (isPunct(t[i], ')') && --depth === 0) return i + 1;
  }
  return t.length;
}

/**
 * True when a common table expression names itself in its own body, which SQLite runs as a recursive query (with or
 * without RECURSIVE) that can run without end. Names compare with quotes undone and case folded; a string counts, as
 * SQLite takes 'x' for a table name in FROM.
 * @param {ReturnType<typeof sqlTokens>} t
 */
export function hasRecursiveCte(t) {
  for (let i = 0; i < t.length; i++) {
    if (!isWord(t[i], 'WITH')) continue;
    let j = isWord(t[i + 1], 'RECURSIVE') ? i + 2 : i + 1;
    while (t[j] && t[j].kind !== 'punct') {
      const name = fold(t[j].value);
      j++;
      if (isPunct(t[j], '(')) j = afterParens(t, j);
      if (!isWord(t[j], 'AS')) break;
      j++;
      if (isWord(t[j], 'NOT')) j++;
      if (isWord(t[j], 'MATERIALIZED')) j++;
      if (!isPunct(t[j], '(')) break;
      const end = afterParens(t, j);
      for (let k = j + 1; k < end; k++) if (t[k].kind !== 'punct' && fold(t[k].value) === name) return true;
      if (!isPunct(t[end], ',')) break;
      j = end + 1;
    }
  }
  return false;
}

/** The reason replay refuses a statement, or '' when it may run. */
function refusalOf(kind, text, tokens) {
  if (kind === 'PRAGMA') {
    const pragma = /^PRAGMA\s+(\w+)\s*(?:=\s*\w+\s*)?;?\s*$/i.exec(text)?.[1].toLowerCase();
    return REPLAY_PRAGMAS.includes(pragma || '') ? '' : 'PRAGMA';
  }
  if (!REPLAY_KINDS.includes(kind)) return kind || 'no keyword';
  // pragma_* table functions read pragmas; the authorizer sees them as PRAGMA, and this covers Node without it.
  if (tokens.some((t) => t.kind !== 'punct' && fold(t.value).startsWith('pragma_'))) return 'PRAGMA';
  return '';
}

/** Installs SQLite's authorizer where node:sqlite has it, for the whole replay, so triggers that fire on replay's own
 *  writes are held to it too. Inspection may read table_info, index_list and index_info. */
function guard(db) {
  const state = { denied: '', inspect: false, authorizer: false, off: false };
  if (typeof db.setAuthorizer === 'function') {
    db.setAuthorizer((action, arg1) => {
      if (state.off) return 0;
      const pragma = String(arg1).toLowerCase();
      const refused =
        action === AUTH.ATTACH ||
        action === AUTH.DETACH ||
        action === AUTH.RECURSIVE ||
        (action === AUTH.PRAGMA &&
          !AUTH_PRAGMAS.includes(pragma) &&
          !(state.inspect && INSPECT_PRAGMAS.includes(pragma)));
      if (refused) state.denied ||= AUTH_NAMES[action];
      return refused ? AUTH.DENY : 0;
    });
    state.authorizer = true;
  }
  return state;
}

/** True when the next statement in `text` has a host parameter (prepared without the authorizer and not run).
 *  @param {DatabaseSync} db @param {string} text @param {{ off: boolean }} state */
function hostParameterIn(db, text, state) {
  state.off = true;
  try {
    const stmt = db.prepare(text);
    return stmt.expandedSQL !== stmt.sourceSQL;
  } catch {
    return false;
  } finally {
    state.off = false;
  }
}

/** Replays one migration statement by statement using SQLite's splitter, skipping transaction wrappers.
 *  Refuses NUL bytes, host parameters, recursive queries, ATTACH, DETACH, VACUUM, and pragma_* functions.
 *  Only the two foreign-key PRAGMAs are allowed, plus SQLite's internal quick_check during DROP COLUMN. */
function replayMigration(db, sql, name, state) {
  const failed = (err) =>
    state.denied ? refusedIn(name, state.denied) : new Error(`Migration ${name}: ${err.message}`, { cause: err });
  if (sql.includes('\0')) throw refusedIn(name, 'NUL byte');
  for (let rest = sql.replace(SQL_LEAD, ''); rest !== '';) {
    let stmt;
    try {
      stmt = db.prepare(rest);
    } catch (err) {
      if (state.denied && hostParameterIn(db, rest, state)) throw refusedIn(name, 'host parameter');
      throw failed(err);
    }
    let text;
    let expanded;
    try {
      text = stmt.sourceSQL;
      expanded = stmt.expandedSQL;
    } catch (err) {
      throw failed(err);
    }
    if (!text || !rest.startsWith(text)) throw new Error(`Migration ${name}: could not read its next statement.`);
    rest = rest.slice(text.length).replace(SQL_LEAD, '');
    if (expanded !== text) throw refusedIn(name, 'host parameter');
    const tokens = sqlTokens(text);
    const kind = tokens[0]?.kind === 'word' ? tokens[0].value.toUpperCase() : '';
    if (TRANSACTION_KINDS.includes(kind)) continue;
    const refusal = refusalOf(kind, text, tokens);
    if (refusal) throw refusedIn(name, refusal);
    if (hasRecursiveCte(tokens)) throw refusedIn(name, AUTH_NAMES[AUTH.RECURSIVE]);
    try {
      stmt.run();
    } catch (err) {
      throw failed(err);
    }
  }
}

/**
 * Replays every migration in `migDir` and returns the tables, their columns, indexes and triggers, and where each came
 * from. `onMigration` hears each migration's name before it runs.
 * @param {string} migDir @param {(name: string) => void} [onMigration]
 */
export function replaySchema(migDir, onMigration = () => {}) {
  const files = existsSync(migDir) ? listMigrations(migDir) : [];
  const db = new DatabaseSync(':memory:');
  try {
    db.exec(createMigrationsTableSql(MIGRATIONS_TABLE));
    const state = guard(db);
    const inspect = (fn) => {
      state.inspect = true;
      try {
        return fn();
      } finally {
        state.inspect = false;
      }
    };

    const tableOrigin = new Map([[MIGRATIONS_TABLE, '<d1-runtime>']]);
    const tableModified = new Map([[MIGRATIONS_TABLE, []]]);
    const indexOrigin = new Map();
    const triggerOrigin = new Map();
    const prevCols = new Map();

    const snapshotColumns = (tableName) =>
      inspect(() => {
        const rows = db.prepare(`PRAGMA table_info("${tableName.replace(/"/g, '""')}")`).all();
        return new Set(rows.map((r) => String(r.name)));
      });
    prevCols.set(MIGRATIONS_TABLE, snapshotColumns(MIGRATIONS_TABLE));

    for (const name of files) {
      onMigration(name);
      db.exec('BEGIN');
      replayMigration(db, readFileSync(resolve(migDir, name), 'utf8'), name, state);
      try {
        db.prepare(`INSERT INTO "${MIGRATIONS_TABLE}" (name) VALUES (?)`).run(name);
      } catch (err) {
        if (state.denied) throw refusedIn(name, state.denied);
        throw new Error(`Migration ${name}: ${err.message}`, { cause: err });
      }
      db.exec('COMMIT');

      const masters = db.prepare('SELECT type, name FROM sqlite_master').all();
      const liveTables = new Set();
      for (const row of masters) {
        const objName = String(row.name);
        if (row.type === 'table') {
          liveTables.add(objName);
          const cols = snapshotColumns(objName);
          if (!tableOrigin.has(objName)) {
            tableOrigin.set(objName, objName === 'sqlite_sequence' ? '<sqlite-sequence>' : name);
            tableModified.set(objName, []);
            prevCols.set(objName, cols);
          } else {
            const before = prevCols.get(objName) ?? new Set();
            if (cols.size !== before.size || [...cols].some((c) => !before.has(c))) {
              tableModified.get(objName).push(name);
              prevCols.set(objName, cols);
            }
          }
        } else if (row.type === 'index' && !objName.startsWith('sqlite_autoindex_')) {
          if (!indexOrigin.has(objName)) indexOrigin.set(objName, name);
        } else if (row.type === 'trigger') {
          if (!triggerOrigin.has(objName)) triggerOrigin.set(objName, name);
        }
      }
      for (const known of [...tableOrigin.keys()]) {
        if (!liveTables.has(known)) {
          tableOrigin.delete(known);
          tableModified.delete(known);
          prevCols.delete(known);
        }
      }
    }

    const tableRows = db.prepare("SELECT name, sql FROM sqlite_master WHERE type = 'table' ORDER BY name").all();
    const triggerRows = db
      .prepare("SELECT name, tbl_name FROM sqlite_master WHERE type = 'trigger' ORDER BY name")
      .all();
    const triggersByTable = new Map();
    for (const tr of triggerRows) {
      const tbl = String(tr.tbl_name);
      if (!triggersByTable.has(tbl)) triggersByTable.set(tbl, []);
      triggersByTable.get(tbl).push({
        name: String(tr.name),
        originMigration: triggerOrigin.get(String(tr.name)) ?? null,
      });
    }

    const tables = inspect(() =>
      tableRows.map((row) => {
        const tName = String(row.name);
        const esc = tName.replace(/"/g, '""');
        const colInfo = db.prepare(`PRAGMA table_info("${esc}")`).all();
        const columns = colInfo.map((c) => ({
          name: String(c.name),
          type: String(c.type || 'ANY'),
          notNull: Boolean(c.notnull),
          defaultValue: c.dflt_value ?? null,
          pk: Number(c.pk),
        }));
        const primaryKeys = colInfo
          .filter((c) => Number(c.pk) > 0)
          .sort((a, b) => Number(a.pk) - Number(b.pk))
          .map((c) => String(c.name));
        const idxList = db.prepare(`PRAGMA index_list("${esc}")`).all();
        const indexes = idxList
          .filter((idx) => !String(idx.name).startsWith('sqlite_autoindex_'))
          .map((idx) => {
            const idxName = String(idx.name);
            const idxCols = db
              .prepare(`PRAGMA index_info("${idxName.replace(/"/g, '""')}")`)
              .all()
              .map((ic) => String(ic.name ?? '<expr>'));
            return {
              name: idxName,
              unique: Boolean(idx.unique),
              columns: idxCols,
              originMigration: indexOrigin.get(idxName) ?? tableOrigin.get(tName) ?? null,
            };
          });
        return {
          name: tName,
          originMigration: tableOrigin.get(tName) ?? null,
          modifiedInMigrations: tableModified.get(tName) ?? [],
          columns,
          primaryKeys,
          indexes,
          triggers: triggersByTable.get(tName) ?? [],
        };
      }),
    );
    return { files, tables, triggerCount: triggerRows.length, authorizer: state.authorizer };
  } finally {
    db.close();
  }
}

if (isMain(import.meta.url)) {
  try {
    const schema = replaySchema(process.argv[2], (name) => process.stderr.write(`${name}\n`));
    process.stdout.write(JSON.stringify({ schema }));
  } catch (err) {
    process.stdout.write(JSON.stringify({ error: err instanceof Error ? err.message : String(err) }));
    process.exitCode = 1;
  }
}
