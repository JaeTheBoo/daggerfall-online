// The watch's database figures (infra/ops/ops-database.sh) read the backup's copy of the account store under the
// backup's own lock. These tests fail when the backup moves its copy or its lock, or the dashboard asks for a figure
// no collector writes.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync, existsSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');
const collector = read('infra/ops/ops-database.sh');
const units = read('infra/ops/ops-units.sh');
const client = read('infra/backup/backup-client.sh');
const opsBox = read('infra/ops/ops-box.sh');
const rules = read('infra/ops/rules.yml');
const dashboard = JSON.parse(read('infra/ops/dashboards/database.json'));
const collectorPath = fileURLToPath(new URL('../../infra/ops/ops-database.sh', import.meta.url));

/** The value a script gives a shell variable on its own line, with $NAME and ${NAME} filled from the same script. */
function shellValue(script, name, depth = 0) {
  const line = new RegExp(`^${name}=(.*)$`, 'm').exec(script);
  assert.ok(line, `the script sets ${name}`);
  return line[1].replace(/\$\{?([A-Z_]+)\}?/g, (_, inner) => {
    assert.ok(depth < 5, `${name} refers to itself`);
    return shellValue(script, inner, depth + 1);
  });
}

/** A shell function's body, from its opening line to the brace that closes it at the start of a line. */
const functionBody = (script, name) =>
  new RegExp(`^${name}\\(\\) \\{\\n([\\s\\S]*?)\\n\\}`, 'm').exec(script)?.[1] ?? '';

test("database watch: it reads the backup's copy where the backup puts it, under the backup's lock", () => {
  for (const name of ['STATE_DIRECTORY', 'WORK_DIRECTORY', 'STAGE_DIRECTORY', 'TEXTFILE_DIRECTORY']) {
    assert.equal(shellValue(collector, name), shellValue(client, name), name);
  }
  assert.equal(shellValue(collector, 'BACKUP_LOCK_FILE'), `${shellValue(client, 'WORK_DIRECTORY')}/lock`);
  assert.match(functionBody(client, 'take_backup_lock'), /exec \{backup_lock\}> "\$WORK_DIRECTORY\/lock"/);
  const staging = functionBody(client, 'stage_databases');
  assert.match(staging, /replica=\$STAGE_DIRECTORY\/state\/\$relative/, 'the copy keeps its path under the state');
  // The collector opens the copy as a file that never changes, which reads no write-ahead log.
  assert.match(staging, /wal_checkpoint\(TRUNCATE\)/, 'the backup folds each copy\'s log into its file');
  assert.match(functionBody(collector, 'read_copy'), /immutable=1/);
  assert.match(functionBody(collector, 'write_contents'), /flock -n/, 'a backup that runs is never waited for');
});

test('database watch: the setup installs it, starts it, and lets it write its figures alone', () => {
  assert.match(opsBox, /install -m 755 "\$script_dir\/ops-database\.sh" \/usr\/local\/sbin\/dfo-ops-database/);
  const unit = /cat > \/etc\/systemd\/system\/dfo-ops-database\.service <<EOF\n([\s\S]*?)\nEOF/.exec(opsBox)?.[1] ?? '';
  assert.match(unit, /^ExecStart=\/usr\/local\/sbin\/dfo-ops-database$/m);
  assert.match(unit, /^ProtectSystem=strict$/m);
  assert.deepEqual(unit.match(/^ReadWritePaths=.*$/gm), ['ReadWritePaths=$TEXTFILE_DIRECTORY']);
  assert.match(opsBox, /^watch_services=\(dfo-ops-units dfo-ops-database /m);
  assert.match(opsBox, /apt-get [^\n]*install[\s\S]*? sqlite3 >\/dev\/null/, 'the box gets the sqlite3 shell');
  assert.match(rules, /expr: time\(\) - dfo_database_written_seconds > \d+/);
  assert.match(collector, /dfo_database_written_seconds \$\(date \+%s\)/);
});

test('database watch: every figure the dashboard asks for is one a collector writes', () => {
  const written = new Set([...`${collector}\n${units}`.matchAll(/# TYPE (dfo_[a-z_]+) /g)].map((match) => match[1]));
  for (const match of `${units}`.matchAll(/family\("(dfo_[a-z_]+)"/g)) written.add(match[1]);
  const asked = new Set();
  for (const panel of dashboard.panels) {
    for (const target of panel.targets ?? []) {
      for (const match of target.expr.matchAll(/\b(dfo_[a-z_]+)/g)) asked.add(match[1]);
    }
  }
  assert.ok(asked.size > 5);
  assert.deepEqual([...asked].filter((name) => !written.has(name)), [], 'no collector writes these');
  assert.equal(dashboard.uid, 'dfo-database');
  assert.notEqual(dashboard.uid, JSON.parse(read('infra/ops/dashboards/boxes.json')).uid);
});

test("database watch: a link between the dashboards never carries the box, which the other's menu may lack", () => {
  // Boxes opens on the CI box, the first of its two. The Database menu lists only a box with the game.
  for (const file of ['boxes.json', 'database.json', 'combat.json']) {
    const links = JSON.parse(read(`infra/ops/dashboards/${file}`)).links ?? [];
    assert.ok(links.length > 0, `${file} links to the other dashboards`);
    for (const link of links) assert.equal(link.includeVars, false, `${file}: ${link.title}`);
  }
});

const bashMissing = spawnSync('bash', ['--version']).status !== 0 && 'no bash here';

test('database watch: the scripts parse', { skip: bashMissing }, () => {
  for (const script of ['ops-database.sh', 'ops-units.sh', 'ops-box.sh']) {
    const path = fileURLToPath(new URL(`../../infra/ops/${script}`, import.meta.url));
    const result = spawnSync('bash', ['-n', path], { encoding: 'utf8' });
    assert.equal(result.status, 0, `${script}: ${result.stderr}`);
  }
});

const toolsMissing =
  bashMissing ||
  (spawnSync('sqlite3', ['-version']).status !== 0 && 'no sqlite3 here') ||
  (spawnSync('flock', ['--version']).status !== 0 && 'no flock here');

/** Runs COMMANDS with the collector loaded and its folders moved into FOLDER, a made-up box. */
function runCollector(folder, commands) {
  const script = `source "$1"
    STATE_DIRECTORY=$2/state; WORK_DIRECTORY=$2/backup; STAGE_DIRECTORY=$WORK_DIRECTORY/stage
    BACKUP_LOCK_FILE=$WORK_DIRECTORY/lock; ACCOUNT_STORE_DIRECTORY=$STATE_DIRECTORY/v3/d1/miniflare-D1DatabaseObject
    TEXTFILE_DIRECTORY=$2/out; FILES_OUTPUT_FILE=$2/out/files.prom; CONTENTS_OUTPUT_FILE=$2/out/contents.prom
    ${commands}`;
  return spawnSync('bash', ['-c', script, '_', collectorPath, folder], { encoding: 'utf8' });
}

test("database watch: the figures come from the files and the backup's copy", { skip: toolsMissing }, () => {
  const folder = mkdtempSync(join(tmpdir(), 'ops-database-'));
  try {
    const storeFolder = 'state/v3/d1/miniflare-D1DatabaseObject';
    const storeName = `${'a'.repeat(64)}.sqlite`;
    for (const path of [storeFolder, `backup/stage/${storeFolder}`, 'state/relay/p0/daggerfall-online-Room',
      'state/relay/p1/daggerfall-online-Room', 'out']) {
      mkdirSync(join(folder, path), { recursive: true });
    }
    const schema = `CREATE TABLE players (id INTEGER PRIMARY KEY, name TEXT UNIQUE);
      INSERT INTO players (name) VALUES ('a'), ('b'), ('c');
      CREATE TABLE "odd ""name" (value TEXT); INSERT INTO "odd ""name" VALUES ('x');`;
    for (const path of [`${storeFolder}/${storeName}`, `backup/stage/${storeFolder}/${storeName}`]) {
      assert.equal(spawnSync('sqlite3', [join(folder, path), schema]).status, 0);
    }
    writeFileSync(join(folder, storeFolder, 'metadata.sqlite'), '');
    writeFileSync(join(folder, 'state/relay/p0/daggerfall-online-Room', 'one.sqlite'), 'x'.repeat(100));
    writeFileSync(join(folder, 'state/relay/p1/daggerfall-online-Room', 'two.sqlite'), 'x'.repeat(50));
    writeFileSync(join(folder, 'state/relay/p1/daggerfall-online-Room', 'two.sqlite-wal'), 'x'.repeat(7));
    writeFileSync(join(folder, 'backup/lock'), '');

    // A backup that holds the lock keeps the copy from being read until a later round.
    const locked = runCollector(folder, 'exec 8< "$BACKUP_LOCK_FILE"; flock 8; write_once');
    assert.equal(locked.status, 0, locked.stderr);
    assert.equal(existsSync(join(folder, 'out/contents.prom')), false);

    const run = runCollector(folder, 'write_once');
    assert.equal(run.status, 0, run.stderr);
    const files = readFileSync(join(folder, 'out/files.prom'), 'utf8');
    assert.match(files, /^dfo_database_store_files\{store="relay rooms"\} 2$/m, "both processes' rooms add up");
    assert.match(files, /^dfo_database_store_bytes\{store="relay rooms"\} 157$/m, 'logs count, metadata does not');
    assert.match(files, /^dfo_database_store_files\{store="account store"\} 1$/m);
    assert.match(files, /^dfo_database_size_bytes \d+$/m);
    const contents = readFileSync(join(folder, 'out/contents.prom'), 'utf8');
    assert.match(contents, /^dfo_database_table_rows\{table="players"\} 3$/m);
    assert.match(contents, /^dfo_database_table_rows\{table="odd \\"name"\} 1$/m, 'a quote in a name is escaped');
    assert.match(contents, /^dfo_database_table_bytes\{table="players",part="rows"\} \d+$/m);
    assert.match(contents, /^dfo_database_table_bytes\{table="players",part="indexes"\} \d+$/m);
    assert.match(contents, /^dfo_database_free_bytes \d+$/m);

    // With no copy, nothing from inside the store is shown, rather than old figures.
    rmSync(join(folder, 'backup/stage'), { recursive: true });
    const noCopy = runCollector(folder, 'write_once');
    assert.equal(noCopy.status, 0, noCopy.stderr);
    assert.equal(existsSync(join(folder, 'out/contents.prom')), false);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});
