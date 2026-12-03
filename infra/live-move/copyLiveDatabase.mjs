// Copies live's D1 database into a local SQLite file, one small page per request, while live keeps running.
// Run it again after a stop: a table with row ids carries on after the last row the copy holds.
//
//   D1_READ_TOKEN=... [REFRESH=table,table] node copyLiveDatabase.mjs /srv/dfo/live-d1/live.sqlite
import { DatabaseSync } from 'node:sqlite';
import { existsSync, writeFileSync } from 'node:fs';
import { isMain } from '../../tools/lib/isMain.mjs';
import {
  decodeCell,
  egressAddress,
  isGameObject,
  logLine,
  openLiveDatabase,
  preferIpv4,
  quoteIdentifier,
  sleep,
  typedColumn,
} from './liveDatabase.mjs';

/** About how many bytes of JSON one page of rows should come to; the page size follows the rows' own size. */
const PAGE_BYTES = 1_000_000;
const FIRST_PAGE_ROWS = 200;
const FEWEST_PAGE_ROWS = 20;
const MOST_PAGE_ROWS = 5_000;
const SMALLEST_ROW_ID = '-9223372036854775808';

/**
 * Brings the local copy up to date with live. Live's tables come first and its indexes, views and triggers last, and
 * a run drops the copy's triggers before any row goes in, so no row fires one. Live rewrites rows in place, so a row
 * read again replaces the copy's. Tables named in `refreshTables` are emptied and read again from their first row,
 * and the other tables are left alone. A table without row ids is always read whole.
 * @param {object} options
 * @param {(sql: string, parameters?: unknown[]) => Promise<unknown[][]>} options.rawRows reads live
 * @param {string} options.outputPath the local SQLite file
 * @param {string[]} [options.refreshTables]
 * @param {number} [options.pauseMilliseconds] the wait between two pages, so live is never pressed
 * @param {(...parts: unknown[]) => void} [options.log]
 * @returns {Promise<string>} the copy's `PRAGMA integrity_check`, `ok` when whole
 */
export async function copyLiveDatabase({ rawRows, outputPath, refreshTables = [], pauseMilliseconds = 300, log = logLine }) {
  const isNewCopy = !existsSync(outputPath);
  const copy = new DatabaseSync(outputPath, { enableForeignKeyConstraints: false });
  copy.exec('PRAGMA journal_mode = WAL; PRAGMA synchronous = OFF;');

  const schema = (await rawRows('SELECT type, name, tbl_name, sql FROM sqlite_master WHERE sql IS NOT NULL'))
    .map(([type, name, tableName, sql]) => ({ type, name, tableName, sql }))
    .filter((entry) => isGameObject(entry.name) && isGameObject(entry.tableName));
  const tables = schema.filter((entry) => entry.type === 'table');
  if (isNewCopy) for (const table of tables) copy.exec(table.sql);

  // A trigger left from a run before would fire on the rows going in and write rows live never had.
  for (const { name } of copy.prepare("SELECT name FROM sqlite_master WHERE type = 'trigger'").all()) {
    copy.exec(`DROP TRIGGER ${quoteIdentifier(name)}`);
  }
  const refresh = new Set(refreshTables);

  for (const table of tables) {
    if (refresh.size > 0 && !refresh.has(table.name)) continue;
    if (refresh.has(table.name)) copy.exec(`DELETE FROM ${quoteIdentifier(table.name)}`);
    const { rowCount, byteCount } = await copyTable({ rawRows, copy, table, pauseMilliseconds });
    log(`${table.name}: ${rowCount} rows${byteCount ? `, ${(byteCount / 1e6).toFixed(1)} MB` : ''}`);
  }

  const sequences = await rawRows('SELECT name, seq FROM sqlite_sequence').catch(() => []);
  if (sequences.length > 0) {
    copy.exec('DELETE FROM sqlite_sequence');
    const putSequence = copy.prepare('INSERT INTO sqlite_sequence (name, seq) VALUES (?, ?)');
    for (const [name, sequence] of sequences) putSequence.run(name, BigInt(sequence));
  }
  const hasObject = copy.prepare('SELECT 1 FROM sqlite_master WHERE name = ?');
  for (const kind of ['index', 'view', 'trigger']) {
    for (const entry of schema.filter((candidate) => candidate.type === kind)) {
      if (!hasObject.get(entry.name)) copy.exec(entry.sql);
    }
  }
  const integrity = copy
    .prepare('PRAGMA integrity_check')
    .all()
    .map((row) => Object.values(row)[0])
    .join(' ');
  copy.close();
  return integrity;
}

/** Reads one of live's tables into the copy, page by page. Answers how many rows and bytes of JSON it read. */
async function copyTable({ rawRows, copy, table, pauseMilliseconds }) {
  const tableName = quoteIdentifier(table.name);
  const columns = copy
    .prepare(`PRAGMA table_xinfo(${tableName})`)
    .all()
    .filter((column) => column.hidden === 0);
  const primaryKey = columns.filter((column) => column.pk > 0).sort((a, b) => a.pk - b.pk);
  const withoutRowId = /WITHOUT\s+ROWID/i.test(table.sql);
  // a lone INTEGER PRIMARY KEY is the row id itself, so the copy keeps it by keeping that column
  const rowIdIsColumn =
    !withoutRowId && primaryKey.length === 1 && String(primaryKey[0].type).toUpperCase() === 'INTEGER';
  const columnNames = columns.map((column) => column.name);
  const keptNames = withoutRowId || rowIdIsColumn ? columnNames : ['rowid', ...columnNames];
  const insertList = keptNames.map((name) => (name === 'rowid' ? 'rowid' : quoteIdentifier(name))).join(', ');
  const insertRow = copy.prepare(
    `INSERT OR REPLACE INTO ${tableName} (${insertList}) VALUES (${keptNames.map(() => '?').join(', ')})`,
  );
  // a row id past 2^53 must not be read back as a rounded number
  insertRow.setReadBigInts(true);
  const selectList = keptNames.map((name) => (name === 'rowid' ? 'quote(rowid)' : typedColumn(name))).join(', ');
  const insertPage = (page) => {
    copy.exec('BEGIN');
    for (const row of page) insertRow.run(...row.map(decodeCell));
    copy.exec('COMMIT');
  };

  let pageRows = FIRST_PAGE_ROWS;
  let rowCount = 0;
  let byteCount = 0;
  if (withoutRowId) {
    copy.exec(`DELETE FROM ${tableName}`);
    const order = primaryKey.map((column) => quoteIdentifier(column.name)).join(', ');
    for (let offset = 0; ; ) {
      const page = await rawRows(`SELECT ${selectList} FROM ${tableName} ORDER BY ${order} LIMIT ? OFFSET ?`, [
        pageRows,
        offset,
      ]);
      insertPage(page);
      offset += page.length;
      rowCount += page.length;
      if (page.length < pageRows) break;
      await sleep(pauseMilliseconds);
    }
    return { rowCount, byteCount };
  }

  const keyColumn = rowIdIsColumn ? quoteIdentifier(primaryKey[0].name) : 'rowid';
  const keyPosition = keptNames.indexOf(rowIdIsColumn ? primaryKey[0].name : 'rowid');
  let lastKey = copy
    .prepare(`SELECT CAST(coalesce(max(${keyColumn}), ${SMALLEST_ROW_ID}) AS TEXT) AS lastKey FROM ${tableName}`)
    .get().lastKey;
  for (;;) {
    const askedRows = pageRows;
    const page = await rawRows(
      `SELECT ${selectList} FROM ${tableName} WHERE ${keyColumn} > CAST(? AS INTEGER) ORDER BY ${keyColumn} LIMIT ?`,
      [String(lastKey), askedRows],
    );
    if (page.length === 0) break;
    insertPage(page);
    lastKey = decodeCell(page[page.length - 1][keyPosition]);
    rowCount += page.length;
    const pageBytes = JSON.stringify(page).length;
    byteCount += pageBytes;
    const rowsForTarget = Math.round((PAGE_BYTES * page.length) / Math.max(pageBytes, 1));
    pageRows = Math.max(FEWEST_PAGE_ROWS, Math.min(MOST_PAGE_ROWS, rowsForTarget));
    if (page.length < askedRows) break;
    await sleep(pauseMilliseconds);
  }
  return { rowCount, byteCount };
}

if (isMain(import.meta.url)) {
  const token = process.env.D1_READ_TOKEN;
  const outputPath = process.argv[2];
  if (!token || !outputPath) throw new Error('needs D1_READ_TOKEN and an output path');
  preferIpv4();
  logLine('going out from', await egressAddress());
  const integrity = await copyLiveDatabase({
    rawRows: await openLiveDatabase(token),
    outputPath,
    refreshTables: (process.env.REFRESH ?? '').split(',').filter(Boolean),
    pauseMilliseconds: Number(process.env.PAUSE_MS ?? 300),
  });
  logLine('integrity:', integrity);
  // the finish and the swap start only from a copy marked whole
  if (integrity !== 'ok') process.exit(1);
  writeFileSync(`${outputPath}.done`, `${new Date().toISOString()}\n`);
  logLine('done');
}
