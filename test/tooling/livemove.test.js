// The tools that move live's accounts and saves off Cloudflare (infra/live-move/), run against local SQLite files in
// place of live. Each reads live through one function, so a test hands it a database of its own.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { DatabaseSync } from 'node:sqlite';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { LIVE_ACCOUNT, decodeCell, typedColumn } from '../../infra/live-move/liveDatabase.mjs';
import { copyLiveDatabase } from '../../infra/live-move/copyLiveDatabase.mjs';
import { listMissingSaves } from '../../infra/live-move/listMissingSaves.mjs';
import { settleLiveCopy } from '../../infra/live-move/settleLiveCopy.mjs';
import { accountDatabasePath, imageTypeOf, loadLiveDatabase } from '../../infra/live-move/loadLiveCopy.mjs';

const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');
const quiet = () => {};

/** Runs a test in a folder of its own, removed after it. */
async function inFolder(run) {
  const folder = mkdtempSync(join(tmpdir(), 'live-move-'));
  try {
    return await run(folder);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
}

/** A statement's rows as arrays in column order. */
function rowsAsArrays(database, sql, parameters = []) {
  const statement = database.prepare(sql);
  if (typeof statement.setReturnArrays === 'function') {
    statement.setReturnArrays(true);
    return statement.all(...parameters);
  }
  return statement.all(...parameters).map((row) => Object.values(row));
}

/**
 * Answers the way D1's raw API does, from a local database: rows as arrays in column order, through JSON, so a value
 * JSON cannot carry fails here as it would there.
 */
function rawRowsFrom(database) {
  return async (sql, parameters = []) => JSON.parse(JSON.stringify(rowsAsArrays(database, sql, parameters)));
}

/** Every row of a table with each value's type, in a stable order: what a copy must match. */
function tableContents(database, tableName, { withRowId = true } = {}) {
  const columnNames = database
    .prepare(`PRAGMA table_info(${tableName})`)
    .all()
    .map((column) => column.name);
  const selectList = [...(withRowId ? ['quote(rowid)'] : []), ...columnNames.map(typedColumn)].join(', ');
  return rowsAsArrays(database, `SELECT ${selectList} FROM ${tableName} ORDER BY 1, 2`);
}

/** A stand-in for live: rows of every kind of table, gaps in the row ids, an index, a view and a trigger. */
function makeLive(path) {
  const live = new DatabaseSync(path);
  live.exec(`
    CREATE TABLE players (id INTEGER PRIMARY KEY, name TEXT NOT NULL, gold INTEGER, rate REAL, note);
    CREATE TABLE notes (body TEXT);
    CREATE TABLE pairs (left_name TEXT, right_name TEXT, weight, PRIMARY KEY (left_name, right_name)) WITHOUT ROWID;
    CREATE TABLE events (id INTEGER PRIMARY KEY AUTOINCREMENT, what TEXT);
    CREATE TABLE _cf_KV (key TEXT PRIMARY KEY, value BLOB);
    CREATE INDEX notes_body ON notes (body);
    CREATE VIEW rich AS SELECT name FROM players WHERE gold > 100;
    CREATE TRIGGER note_event AFTER INSERT ON notes BEGIN INSERT INTO events (what) VALUES ('note ' || new.body); END;
    INSERT INTO players VALUES (7, 'it''s', 9007199254740993, 3.0, X'00ff10');
    INSERT INTO players VALUES (8, 'NULL', -5, 1.5, NULL);
    INSERT INTO players VALUES (9, '', 250, NULL, '');
    INSERT INTO _cf_KV VALUES ('cloudflare', X'01');
  `);
  live.exec('BEGIN');
  const addNote = live.prepare('INSERT INTO notes (body) VALUES (?)');
  for (let i = 0; i < 1000; i += 1) addNote.run(`note ${i}`);
  live.exec('DELETE FROM notes WHERE rowid % 7 = 0');
  const addPair = live.prepare('INSERT INTO pairs VALUES (?, ?, ?)');
  for (let i = 0; i < 450; i += 1) addPair.run(`left ${i % 30}`, `right ${i}`, i / 4);
  live.exec('COMMIT');
  return live;
}

test('live move: every SQLite type comes through the API as it went in', () => {
  assert.equal(decodeCell('NULL'), null);
  assert.equal(decodeCell("'NULL'"), 'NULL', 'a text that reads NULL stays a text');
  assert.equal(decodeCell("'it''s'"), "it's");
  assert.equal(decodeCell("''"), '');
  assert.equal(decodeCell('9007199254740993'), 9007199254740993n, 'an integer past 2^53 keeps every digit');
  assert.equal(decodeCell('-5'), -5n);
  assert.equal(decodeCell(1.5), 1.5);
  assert.deepEqual(decodeCell("X'00ff10'"), Buffer.from([0x00, 0xff, 0x10]));
});

test('live move: a new copy holds every table, row id and sequence of live, and no trigger fires on the way in', async () => {
  await inFolder(async (folder) => {
    const live = makeLive(join(folder, 'live.sqlite'));
    const outputPath = join(folder, 'copy.sqlite');
    const integrity = await copyLiveDatabase({
      rawRows: rawRowsFrom(live),
      outputPath,
      pauseMilliseconds: 0,
      log: quiet,
    });
    assert.equal(integrity, 'ok');
    const copy = new DatabaseSync(outputPath);
    for (const tableName of ['players', 'notes', 'events']) {
      assert.deepEqual(tableContents(copy, tableName), tableContents(live, tableName), tableName);
    }
    assert.deepEqual(tableContents(copy, 'pairs', { withRowId: false }), tableContents(live, 'pairs', { withRowId: false }));
    assert.deepEqual(tableContents(copy, 'sqlite_sequence', { withRowId: false }), tableContents(live, 'sqlite_sequence', { withRowId: false }));
    const names = copy
      .prepare('SELECT name FROM sqlite_master')
      .all()
      .map((row) => row.name);
    for (const name of ['notes_body', 'rich', 'note_event']) assert.ok(names.includes(name), `the copy has ${name}`);
    assert.ok(!names.includes('_cf_KV'), "Cloudflare's own tables stay behind");
    copy.close();
    live.close();
  });
});

test('live move: a second run carries on after the last row, and a refresh reads a table changed in place', async () => {
  await inFolder(async (folder) => {
    const live = makeLive(join(folder, 'live.sqlite'));
    const outputPath = join(folder, 'copy.sqlite');
    const copyOnce = (refreshTables = []) =>
      copyLiveDatabase({ rawRows: rawRowsFrom(live), outputPath, refreshTables, pauseMilliseconds: 0, log: quiet });
    await copyOnce();
    const addNote = live.prepare('INSERT INTO notes (body) VALUES (?)');
    for (let i = 0; i < 10; i += 1) addNote.run(`late note ${i}`);
    // live's own rows for them are gone, so a trigger firing in the copy would leave rows live does not have
    live.exec("DELETE FROM events WHERE what LIKE 'note late note%'");
    live.exec("UPDATE players SET name = 'renamed' WHERE id = 8");

    await copyOnce();
    const copy = new DatabaseSync(outputPath);
    assert.deepEqual(tableContents(copy, 'notes'), tableContents(live, 'notes'), 'the new rows came across once');
    assert.deepEqual(tableContents(copy, 'events'), tableContents(live, 'events'));
    const nameIn = (database) => database.prepare('SELECT name FROM players WHERE id = 8').get().name;
    assert.equal(nameIn(copy), 'NULL', 'a row changed in place is not seen by carrying on, so the finish refreshes');
    copy.close();

    assert.equal(await copyOnce(['players', 'notes']), 'ok');
    const refreshed = new DatabaseSync(outputPath);
    assert.equal(nameIn(refreshed), 'renamed');
    assert.deepEqual(tableContents(refreshed, 'notes'), tableContents(live, 'notes'));
    assert.deepEqual(tableContents(refreshed, 'events'), tableContents(live, 'events'), 'notes read again fire nothing');
    const trigger = refreshed.prepare("SELECT 1 FROM sqlite_master WHERE name = 'note_event'").get();
    assert.ok(trigger, 'the refreshed table has its trigger back');
    refreshed.close();
    live.close();
  });
});

test('live move: the missing-saves list names each key a text column holds that the bucket lacks', async () => {
  await inFolder(async (folder) => {
    const databasePath = join(folder, 'live.sqlite');
    const database = new DatabaseSync(databasePath);
    database.exec(`
      CREATE TABLE realm_characters (id TEXT PRIMARY KEY, obj TEXT, prev TEXT, level INTEGER);
      CREATE TABLE guild_logos (guild TEXT, obj TEXT);
      INSERT INTO realm_characters VALUES ('a', 'realm/a/2', 'realm/a/1', 3), ('b', 'realm/b/1', 'not a key', 4);
      INSERT INTO guild_logos VALUES ('g', 'guild-logo/g');
    `);
    database.close();
    const savesDirectory = join(folder, 'saves');
    mkdirSync(join(savesDirectory, 'realm', 'a'), { recursive: true });
    writeFileSync(join(savesDirectory, 'realm', 'a', '2'), 'save');
    const { missingKeys, keysByColumn, namedCount } = listMissingSaves(databasePath, savesDirectory);
    assert.deepEqual(missingKeys.sort(), ['guild-logo/g', 'realm/a/1', 'realm/b/1']);
    assert.equal(namedCount, 4);
    assert.deepEqual(Object.fromEntries(keysByColumn), {
      'realm_characters.obj': 2,
      'realm_characters.prev': 1,
      'guild_logos.obj': 1,
    });
  });
});

test("live move: settling reads again a character live has moved on, and leaves one whose save live lost too", async () => {
  await inFolder(async (folder) => {
    const schema = `CREATE TABLE realm_characters (id TEXT PRIMARY KEY, obj TEXT, prev TEXT, clean_obj TEXT,
      updated_at INTEGER)`;
    const databasePath = join(folder, 'copy.sqlite');
    const copy = new DatabaseSync(databasePath);
    copy.exec(`${schema};
      INSERT INTO realm_characters VALUES ('stored', 'realm/a/1', NULL, NULL, 1), ('moved', 'realm/b/1', NULL, NULL, 1),
        ('lost', 'realm/c/1', NULL, NULL, 1), ('gone', 'realm/d/1', NULL, NULL, 1);`);
    copy.close();
    const live = new DatabaseSync(join(folder, 'live.sqlite'));
    live.exec(`${schema};
      INSERT INTO realm_characters VALUES ('moved', 'realm/b/2', 'realm/b/1', NULL, 2),
        ('lost', 'realm/c/1', NULL, NULL, 2);`);
    const savesDirectory = join(folder, 'saves');
    mkdirSync(join(savesDirectory, 'realm', 'a'), { recursive: true });
    writeFileSync(join(savesDirectory, 'realm', 'a', '1'), 'save');
    const liveBucket = new Set(['realm/b/2']);
    const fetched = [];
    const fetchSaves = (keys) => {
      for (const key of keys) {
        fetched.push(key);
        if (!liveBucket.has(key)) continue;
        const path = join(savesDirectory, ...key.split('/'));
        mkdirSync(dirname(path), { recursive: true });
        writeFileSync(path, 'save');
      }
    };
    const result = await settleLiveCopy({ rawRows: rawRowsFrom(live), databasePath, savesDirectory, fetchSaves, log: quiet });
    assert.deepEqual(result, { shortCount: 2, lostCount: 1 }, 'lost and gone stay short; only lost is lost on live');
    assert.deepEqual(fetched.sort(), ['realm/b/1', 'realm/b/2']);
    const settled = new DatabaseSync(databasePath);
    const row = settled.prepare("SELECT obj, prev, updated_at FROM realm_characters WHERE id = 'moved'").get();
    assert.deepEqual({ ...row }, { obj: 'realm/b/2', prev: 'realm/b/1', updated_at: 2 });
    settled.close();
    live.close();
  });
});

test("live move: the load replaces the store's game tables with live's and keeps workerd's own", async () => {
  await inFolder(async (folder) => {
    const live = makeLive(join(folder, 'live.sqlite'));
    live.exec("CREATE TABLE sessions (id TEXT PRIMARY KEY, player TEXT); INSERT INTO sessions VALUES ('s', 'p');");
    live.exec("CREATE TABLE staff_sessions (id TEXT PRIMARY KEY, player TEXT); INSERT INTO staff_sessions VALUES ('t', 'p');");
    live.close();
    const stateDirectory = join(folder, 'state');
    const databaseDirectory = join(stateDirectory, 'v3', 'd1', 'miniflare-D1DatabaseObject');
    mkdirSync(databaseDirectory, { recursive: true });
    new DatabaseSync(join(databaseDirectory, 'metadata.sqlite')).close();
    const store = new DatabaseSync(join(databaseDirectory, 'store.sqlite'));
    store.exec(`
      CREATE TABLE _cf_KV (key TEXT PRIMARY KEY, value BLOB);
      INSERT INTO _cf_KV VALUES ('workerd', X'02');
      CREATE TABLE beta_only (id INTEGER PRIMARY KEY, what TEXT);
      CREATE TRIGGER beta_only_event AFTER INSERT ON beta_only BEGIN SELECT 1; END;
      CREATE TABLE players (id INTEGER PRIMARY KEY, name TEXT);
      INSERT INTO players VALUES (1, 'beta tester');
    `);
    store.close();
    assert.equal(accountDatabasePath(stateDirectory), join(databaseDirectory, 'store.sqlite'));

    const result = loadLiveDatabase({ stateDirectory, liveDatabasePath: join(folder, 'live.sqlite'), log: quiet });
    assert.equal(result.integrity, 'ok');
    assert.equal(result.tableCount, 6, 'players, notes, pairs, events, sessions and staff_sessions');
    const loaded = new DatabaseSync(join(databaseDirectory, 'store.sqlite'));
    const original = new DatabaseSync(join(folder, 'live.sqlite'));
    for (const tableName of ['players', 'notes', 'events']) {
      assert.deepEqual(tableContents(loaded, tableName), tableContents(original, tableName), tableName);
    }
    for (const tableName of ['pairs', 'sqlite_sequence']) {
      const contents = (database) => tableContents(database, tableName, { withRowId: false });
      assert.deepEqual(contents(loaded), contents(original), tableName);
    }
    assert.deepEqual(loaded.prepare('SELECT key FROM _cf_KV').all().map((row) => row.key), ['workerd']);
    assert.equal(loaded.prepare("SELECT 1 FROM sqlite_master WHERE name LIKE 'beta_only%'").get(), undefined);
    // a player's session is kept, a guest's only way in; the old staff panel's are not
    assert.deepEqual(tableContents(loaded, 'sessions'), tableContents(original, 'sessions'), 'every device stays signed in');
    assert.equal(loaded.prepare('SELECT count(*) AS n FROM staff_sessions').get().n, 0, 'staff sign in again, with Discord');
    loaded.close();
    original.close();

    writeFileSync(join(databaseDirectory, 'second.sqlite'), '');
    assert.throws(() => accountDatabasePath(stateDirectory), /expected one database file/);
  });
});

test('live move: guild logos and map pictures keep their image type, and a save has none', () => {
  assert.equal(imageTypeOf(Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0])), 'image/png');
  assert.equal(imageTypeOf(Buffer.from([0xff, 0xd8, 0xff, 0xe0])), 'image/jpeg');
  assert.equal(imageTypeOf(Buffer.from('GIF89a and more')), 'image/gif');
  assert.equal(imageTypeOf(Buffer.from('RIFF\0\0\0\0WEBPVP8 ')), 'image/webp');
  assert.equal(imageTypeOf(Buffer.from('{"save":true}')), null);
});

const bashMissing = spawnSync('bash', ['--version']).status !== 0 && 'no bash here';
const SHELL_SCRIPTS = ['live-common.sh', 'live-rclone.sh', 'live-r2-copy.sh', 'live-d1-copy.sh', 'live-finish.sh', 'live-swap.sh'];

test('live move: the scripts parse', { skip: bashMissing }, () => {
  for (const script of SHELL_SCRIPTS) {
    const path = fileURLToPath(new URL(`../../infra/live-move/${script}`, import.meta.url));
    const result = spawnSync('bash', ['-n', path], { encoding: 'utf8' });
    assert.equal(result.status, 0, `${script}: ${result.stderr}`);
  }
});

test('live move: each file a script runs is in the folder, and every part names the same Cloudflare account', () => {
  for (const script of SHELL_SCRIPTS) {
    for (const match of read(`infra/live-move/${script}`).matchAll(/\$LIVE_MOVE_DIRECTORY\/([A-Za-z0-9.-]+)/g)) {
      const path = fileURLToPath(new URL(`../../infra/live-move/${match[1]}`, import.meta.url));
      assert.ok(existsSync(path), `${script} runs ${match[1]}`);
    }
  }
  assert.match(read('infra/live-move/live-common.sh'), new RegExp(`^LIVE_ACCOUNT=${LIVE_ACCOUNT}$`, 'm'));
  assert.match(read('server-account/wrangler.toml'), new RegExp(`^account_id = "${LIVE_ACCOUNT}"$`, 'm'));
});

test("live move: the swap keeps the state it replaces under a name the backup client takes, before anything stops", () => {
  const swap = read('infra/live-move/live-swap.sh');
  const keep = /backup-client\.sh" keep (\S+)/.exec(swap);
  assert.ok(keep, 'a box that backs up keeps a snapshot');
  const client = read('infra/backup/backup-client.sh');
  const nameRule = /\[\[ \$name =~ (\^.*\$) \]\]/.exec(client);
  assert.ok(nameRule, 'the client checks the name');
  assert.match(keep[1], new RegExp(nameRule[1]));
  assert.ok(swap.indexOf('keep before-live-swap') < swap.indexOf('systemctl stop'), 'a failed snapshot leaves it up');
});
