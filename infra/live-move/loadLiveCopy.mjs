// Puts the copies of live's database and save bucket into the game server's own store files, with the account
// service stopped. The database keeps workerd's own tables, and every other table is replaced by live's, rows and
// all. Each copied save goes in through miniflare's own bucket code, into the files the store reads. Then every save
// a row names must be in the bucket.
//
//   node loadLiveCopy.mjs <live.sqlite> <copied bucket folder> <state folder> <wrangler entry>
import { DatabaseSync } from 'node:sqlite';
import { mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, relative, sep } from 'node:path';
import { pathToFileURL } from 'node:url';
import { isMain } from '../../tools/lib/isMain.mjs';
import { isGameObject, logLine, looksLikeSaveKey, quoteIdentifier } from './liveDatabase.mjs';

const BUCKET_NAME = 'daggerfall-saves';
const PARALLEL_PUTS = 16;
// keys under these hold images the game serves with their type; a save has none
const IMAGE_KEY_PREFIXES = ['guild-logo/', 'poi/'];

/** Whether a table belongs to the game, not to SQLite, Cloudflare or miniflare. */
const isGameTable = (name) => isGameObject(name) && !name.startsWith('_mf_');

/** The account database's file in the store: miniflare keeps one beside its metadata. */
export function accountDatabasePath(stateDirectory) {
  const databaseDirectory = join(stateDirectory, 'v3', 'd1', 'miniflare-D1DatabaseObject');
  const files = readdirSync(databaseDirectory).filter((file) => file.endsWith('.sqlite') && file !== 'metadata.sqlite');
  if (files.length !== 1) throw new Error(`expected one database file in ${databaseDirectory}, found ${files.join(', ')}`);
  return join(databaseDirectory, files[0]);
}

/**
 * Replaces every game table of the store's account database with live's, in one transaction. Row ids are kept, and
 * so are the sequences of AUTOINCREMENT tables. Players' sessions are kept: a guest has no other way in, and every
 * device keeps its own. The old staff panel's sessions are emptied: staff sign in again, with Discord.
 * @returns {{ tableCount: number, rowCount: number, integrity: string }}
 */
export function loadLiveDatabase({ stateDirectory, liveDatabasePath, log = logLine }) {
  const databasePath = accountDatabasePath(stateDirectory);
  const store = new DatabaseSync(databasePath, { enableForeignKeyConstraints: false });
  store.exec('PRAGMA wal_checkpoint(TRUNCATE)');
  const tablesKept = store
    .prepare("SELECT name FROM sqlite_master WHERE type = 'table'")
    .all()
    .map((row) => row.name)
    .filter((name) => !isGameTable(name));
  log('the store keeps', tablesKept.join(', ') || 'no tables of its own');

  store.exec('BEGIN');
  const objectsOfKind = store.prepare('SELECT name FROM sqlite_master WHERE type = ? AND sql IS NOT NULL');
  for (const kind of ['trigger', 'view', 'index', 'table']) {
    for (const { name } of objectsOfKind.all(kind)) {
      if (isGameTable(name)) store.exec(`DROP ${kind.toUpperCase()} IF EXISTS ${quoteIdentifier(name)}`);
    }
  }
  store.exec('COMMIT');

  store.prepare('ATTACH DATABASE ? AS live').run(liveDatabasePath);
  const schema = store
    .prepare('SELECT type, name, tbl_name AS tableName, sql FROM live.sqlite_master WHERE sql IS NOT NULL')
    .all()
    .filter((entry) => isGameTable(entry.name) && isGameTable(entry.tableName));
  const tables = schema.filter((entry) => entry.type === 'table');
  store.exec('BEGIN');
  let rowCount = 0;
  for (const table of tables) {
    store.exec(table.sql);
    const columns = store
      .prepare(`PRAGMA live.table_xinfo(${quoteIdentifier(table.name)})`)
      .all()
      .filter((column) => column.hidden === 0);
    const primaryKey = columns.filter((column) => column.pk > 0);
    const withoutRowId = /WITHOUT\s+ROWID/i.test(table.sql);
    const rowIdIsColumn =
      !withoutRowId && primaryKey.length === 1 && String(primaryKey[0].type).toUpperCase() === 'INTEGER';
    const columnList = [
      ...(withoutRowId || rowIdIsColumn ? [] : ['rowid']),
      ...columns.map((column) => quoteIdentifier(column.name)),
    ].join(', ');
    const copyRows = store.prepare(
      `INSERT INTO main.${quoteIdentifier(table.name)} (${columnList}) SELECT ${columnList} FROM live.${quoteIdentifier(table.name)}`,
    );
    copyRows.setReadBigInts(true);
    rowCount += Number(copyRows.run().changes);
  }
  if (store.prepare("SELECT 1 FROM live.sqlite_master WHERE name = 'sqlite_sequence'").get()) {
    store.exec('DELETE FROM main.sqlite_sequence');
    store.exec('INSERT INTO main.sqlite_sequence (name, seq) SELECT name, seq FROM live.sqlite_sequence');
  }
  for (const kind of ['index', 'view', 'trigger']) {
    for (const entry of schema.filter((candidate) => candidate.type === kind)) store.exec(entry.sql);
  }
  if (store.prepare("SELECT 1 FROM main.sqlite_master WHERE name = 'staff_sessions'").get()) {
    store.exec('DELETE FROM main.staff_sessions');
  }
  store.exec('COMMIT');
  store.exec('DETACH DATABASE live');
  const integrity = store
    .prepare('PRAGMA integrity_check')
    .all()
    .map((row) => Object.values(row)[0])
    .join(' ');
  store.close();
  log(`database: ${tables.length} tables, ${rowCount} rows, integrity ${integrity}`);
  return { tableCount: tables.length, rowCount, integrity };
}

/** Every file under a folder, at any depth. */
function* filesUnder(directory) {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) yield* filesUnder(path);
    else if (entry.isFile()) yield path;
  }
}

/** The image type a file's first bytes name, or null for anything else. */
export function imageTypeOf(bytes) {
  const text = (start, end) => bytes.toString('latin1', start, end);
  if (bytes.length > 8 && bytes[0] === 0x89 && text(1, 4) === 'PNG') return 'image/png';
  if (bytes.length > 12 && text(0, 4) === 'RIFF' && text(8, 12) === 'WEBP') return 'image/webp';
  if (bytes.length > 3 && bytes[0] === 0xff && bytes[1] === 0xd8 && bytes[2] === 0xff) return 'image/jpeg';
  if (bytes.length > 6 && text(0, 4) === 'GIF8') return 'image/gif';
  return null;
}

/**
 * Puts every copied object into the store's bucket through wrangler's own local bindings, over the same files the
 * account service's `--persist-to` reads.
 * @returns {Promise<Set<string>>} the keys put
 */
export async function loadLiveSaves({ stateDirectory, savesDirectory, wranglerEntry, log = logLine }) {
  const { getPlatformProxy } = await import(pathToFileURL(wranglerEntry).href);
  const configDirectory = mkdtempSync(join(tmpdir(), 'live-load-'));
  const configPath = join(configDirectory, 'wrangler.toml');
  writeFileSync(
    configPath,
    `name = "live-load"\ncompatibility_date = "2025-01-01"\n\n[[r2_buckets]]\nbinding = "SAVES"\nbucket_name = "${BUCKET_NAME}"\n`,
  );
  const proxy = await getPlatformProxy({ configPath, persist: { path: join(stateDirectory, 'v3') } });
  const bucket = proxy.env.SAVES;
  const files = [...filesUnder(savesDirectory)];
  log(`bucket: ${files.length} copied objects`);
  const keysPut = new Set();
  let byteCount = 0;
  async function putUntilDone() {
    for (let path = files.pop(); path; path = files.pop()) {
      const key = relative(savesDirectory, path).split(sep).join('/');
      const body = readFileSync(path);
      const imageType = IMAGE_KEY_PREFIXES.some((prefix) => key.startsWith(prefix)) ? imageTypeOf(body) : null;
      await bucket.put(key, body, imageType ? { httpMetadata: { contentType: imageType } } : undefined);
      keysPut.add(key);
      byteCount += body.length;
      if (keysPut.size % 10_000 === 0) log(`bucket: ${keysPut.size} put, ${(byteCount / 2 ** 30).toFixed(2)} GiB`);
    }
  }
  await Promise.all(Array.from({ length: PARALLEL_PUTS }, putUntilDone));
  log(`bucket: ${keysPut.size} put, ${(byteCount / 2 ** 30).toFixed(2)} GiB`);
  const firstKey = keysPut.values().next().value;
  const readBack = firstKey ? await bucket.head(firstKey) : null;
  log('bucket read back:', readBack ? `${readBack.key} ${readBack.size} bytes` : 'NOTHING');
  await proxy.dispose();
  rmSync(configDirectory, { recursive: true, force: true });
  return keysPut;
}

/**
 * The save keys the store's game tables name that are not in `keysPut`: each `obj`, `prev` or `*_obj` column whose
 * value is shaped like a key. Other tables' `prev` columns hold other things, so only key-shaped values count.
 * @returns {{ namedCount: number, missing: string[] }} each missing entry as `table.column key`
 */
export function findUnloadedSaves(stateDirectory, keysPut) {
  const store = new DatabaseSync(accountDatabasePath(stateDirectory), { readOnly: true });
  let namedCount = 0;
  const missing = [];
  const tableNames = store
    .prepare("SELECT name FROM sqlite_master WHERE type = 'table'")
    .all()
    .map((row) => row.name)
    .filter(isGameTable);
  for (const tableName of tableNames) {
    const keyColumns = store
      .prepare(`PRAGMA table_info(${quoteIdentifier(tableName)})`)
      .all()
      .filter((column) => column.name === 'obj' || column.name === 'prev' || column.name.endsWith('_obj'));
    for (const column of keyColumns) {
      const columnName = quoteIdentifier(column.name);
      const values = store.prepare(
        `SELECT ${columnName} AS key FROM ${quoteIdentifier(tableName)} WHERE ${columnName} IS NOT NULL`,
      );
      for (const { key } of values.iterate()) {
        if (!looksLikeSaveKey(key)) continue;
        namedCount += 1;
        if (!keysPut.has(key)) missing.push(`${tableName}.${column.name} ${key}`);
      }
    }
  }
  store.close();
  return { namedCount, missing };
}

if (isMain(import.meta.url)) {
  const [liveDatabasePath, savesDirectory, stateDirectory, wranglerEntry] = process.argv.slice(2);
  if (!liveDatabasePath || !savesDirectory || !stateDirectory || !wranglerEntry) {
    throw new Error('usage: loadLiveCopy.mjs <live.sqlite> <bucket folder> <state folder> <wrangler entry>');
  }
  const { integrity } = loadLiveDatabase({ stateDirectory, liveDatabasePath });
  if (integrity !== 'ok') throw new Error(`the loaded database is damaged: ${integrity}`);
  const keysPut = await loadLiveSaves({ stateDirectory, savesDirectory, wranglerEntry });
  const { namedCount, missing } = findUnloadedSaves(stateDirectory, keysPut);
  logLine(`saves named by rows: ${namedCount}, not in the bucket: ${missing.length}`);
  for (const entry of missing.slice(0, 20)) logLine('  missing', entry);
}
