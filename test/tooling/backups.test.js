// The game server's backups (infra/backup/) stand on the stack's own layout: the folders realm-stack.sh writes, the
// place the saves sit and the order a deploy stops things in. These tests fail when one side moves without the other.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, unlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { REALMS, realmShellLines } from '../../infra/realm/realms.mjs';

const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');
const stack = read('infra/realm/realm-stack.sh');
const client = read('infra/backup/backup-client.sh');
const store = read('infra/backup/backup-store.sh');
const upkeep = read('infra/backup/backup-upkeep.sh');
const rules = read('infra/ops/rules.yml');

/** The value a script gives a shell variable on its own line, with $NAME and ${NAME} filled from the same script. */
function shellValue(script, name, depth = 0) {
  const line = new RegExp(`^${name}=(.*)$`, 'm').exec(script);
  assert.ok(line, `the script sets ${name}`);
  return line[1].replace(/\$\{?([A-Z_]+)\}?/g, (_, inner) => {
    assert.ok(depth < 5, `${name} refers to itself`);
    return shellValue(script, inner, depth + 1);
  });
}

/** The client as it runs on a box that serves `realm`: the record's word in place of reading it. */
function clientFor(realm) {
  const read = /^REALM=\$\(cat (\S+) 2>\/dev\/null \|\| echo beta\)$/m.exec(client);
  assert.ok(read, 'the client reads the realm from the record, a box with none serving the beta');
  assert.equal(read[1], shellValue(readFileSync(new URL('../../infra/realm/realm.sh', import.meta.url), 'utf8'), 'REALM_RECORD'), 'the record the stack writes');
  return client.replace(read[0], `REALM=${realm}`);
}

/** The folder realms.mjs names for a realm's state and secrets, as the stack reads it. */
const realmDirectoryOf = (realm) => realmShellLines(realm).find((line) => line.startsWith('REALM_DIR=')).slice('REALM_DIR='.length);

/** The words of a shell array on its own line, such as KEPT_PATHS=("$A/b" /etc/c), with variables filled in. */
function shellArray(script, name) {
  const line = new RegExp(`^${name}=\\((.*)\\)$`, 'm').exec(script);
  assert.ok(line, `the script sets the array ${name}`);
  return line[1]
    .split(/\s+/)
    .map((word) => word.replace(/"/g, '').replace(/\$\{?([A-Z_]+)\}?/g, (_, inner) => shellValue(script, inner)));
}

test('backups: every file and folder the stack keeps under its own folder is in each snapshot', () => {
  // run is written again on every deploy, and running's records each time a service restarts (a missing record only
  // restarts it); state.before-procs is a one-time copy taken before the rooms first moved
  const remade = new Set(['run', 'running', 'state.before-procs']);
  const written = new Set([...stack.matchAll(/\$REALM_DIR\/([A-Za-z0-9._-]+)/g)].map((match) => match[1]));
  assert.ok(written.has('secrets') && written.has('state'), 'the stack writes under the realm\'s folder');
  for (const realm of REALMS) {
    const realmDirectory = realmDirectoryOf(realm);
    const realmClient = clientFor(realm);
    assert.equal(shellValue(realmClient, 'REALM_DIRECTORY'), realmDirectory, `the client backs up the folder the stack writes for ${realm}`);
    const kept = new Set([shellValue(realmClient, 'STATE_DIRECTORY'), ...shellArray(realmClient, 'KEPT_PATHS')]);
    const missing = [...written].filter((name) => !remade.has(name) && !kept.has(`${realmDirectory}/${name}`));
    assert.deepEqual(missing, [], `the stack writes these under the ${realm} folder and no snapshot holds them`);
    assert.deepEqual(shellArray(realmClient, 'GAME_SERVICES'), [`dfo-${realm}-relay.target`, `dfo-${realm}-accounts`, `dfo-${realm}-gs`], "a restore stops the realm's own units");
  }
});

test('backups: a deploy takes its snapshot after the checks that can stop it and before it stops a unit or moves a room', () => {
  const lines = stack.split('\n');
  const snapshotLine = lines.findIndex((line) => line.includes('infra/backup/backup-client.sh" deploy'));
  assert.ok(snapshotLine > 0, 'the stack takes a snapshot named by the commit it deploys');
  const judgeLine = lines.findIndex((line) => line.includes('relayPreflight.mjs'));
  // The settings door stops first so no save lands while the run edits the env files. It writes no state.
  const stopsOnlyTheSettingsDoor = (line) => /^\s*systemctl stop \$REALM_UNIT-settings\s*(>|$)/.test(line);
  const firstStop = lines.findIndex(
    (line) => /^\s*systemctl (stop|restart|disable)/.test(line) && !stopsOnlyTheSettingsDoor(line),
  );
  const roomMove = lines.findIndex((line) => line.includes('relayMigrate.mjs'));
  assert.ok(judgeLine < snapshotLine, "a deploy the judge's check stops takes no snapshot");
  assert.ok(snapshotLine < firstStop, 'the snapshot comes before any unit stops');
  assert.ok(snapshotLine < roomMove, 'the snapshot comes before the rooms move');
  assert.match(lines[snapshotLine - 1], /\/etc\/dfo-backup\/client\.env/, 'only a box that backs up takes one');
});

test("backups: the account database is copied first, then the saves' index, and the upkeep reads the saves where the client keeps them", () => {
  assert.deepEqual(shellArray(client, 'FIRST_DATABASES'), ['v3/d1', 'v3/r2']);
  // the upkeep finds the realm's state among a snapshot's own paths, so it follows a box that changes realm
  const statePath = /select\(test\("([^"]+)"\)\)/.exec(upkeep)?.[1];
  assert.ok(statePath, "the upkeep reads the state folder from the snapshot's paths");
  for (const realm of REALMS) assert.match(shellValue(clientFor(realm), 'STATE_DIRECTORY'), new RegExp(statePath), `the ${realm} state`);
  assert.doesNotMatch(`${shellValue(client, 'STAGE_DIRECTORY')}/state`, new RegExp(statePath), "the stage's copies are never taken for it");
  assert.ok(
    shellValue(upkeep, 'SAVE_BLOBS_PATH').startsWith('v3/r2/'),
    'the saves sit beside their index, which the client copies before it reads them',
  );
});

test('backups: only the store thins its own snapshots, so a taken-over game server cannot erase its history', () => {
  assert.match(store, /rest-server .*--append-only --private-repos/, 'the store takes new snapshots and removes none');
  assert.doesNotMatch(client, /restic (forget|prune)/, 'the game server never removes a snapshot');
  assert.match(upkeep, /restic forget/);
  assert.match(upkeep, /restic prune/);
  assert.match(store, /^User=\$BACKUP_USER$/m, "the upkeep runs as the store's own user");
});

test("backups: the watch calls a backup late only after two of the timer's runs are missed", () => {
  const calendar = /^OnCalendar=\*:0\/(\d+)$/m.exec(client);
  assert.ok(calendar, 'the timer runs every few minutes');
  const lateAfter = /time\(\) - dfo_backup_success_seconds > (\d+)/.exec(rules);
  assert.ok(lateAfter, 'rules.yml has the BackupLate alert');
  assert.ok(Number(lateAfter[1]) >= 2 * 60 * Number(calendar[1]), 'one slow run alone raises no alert');
  assert.match(client, /dfo_backup_success_seconds \$\(date \+%s\)/, 'the client writes the metric the alert reads');
  assert.match(upkeep, /dfo_backup_upkeep_success_seconds\{kind=/, 'the upkeep writes the metric its alert reads');
});

const bashMissing = spawnSync('bash', ['--version']).status !== 0 && 'no bash here';

test('backups: a state with more paths than a pipe holds still reads as a state to back up', { skip: bashMissing }, () => {
  const stateDirectory = mkdtempSync(join(tmpdir(), 'backup-state-'));
  try {
    const roomDirectory = join(stateDirectory, 'relay', 'p0', 'daggerfall-online-Room');
    mkdirSync(roomDirectory, { recursive: true });
    // about 300 KB of paths, several times a pipe's buffer, as the relay's rooms make on a live box
    for (let room = 0; room < 3000; room += 1) {
      writeFileSync(join(roomDirectory, `${room.toString(16).padStart(64, '0')}.sqlite`), '');
    }
    const clientPath = fileURLToPath(new URL('../../infra/backup/backup-client.sh', import.meta.url));
    const check = 'source "$1"; STATE_DIRECTORY=$2; if state_has_databases; then echo found; else echo none; fi';
    const checked = spawnSync('bash', ['-c', check, '_', clientPath, stateDirectory], { encoding: 'utf8' });
    assert.equal(checked.stdout.trim(), 'found', checked.stderr);
  } finally {
    rmSync(stateDirectory, { recursive: true, force: true });
  }
});

test('backups: a backup and a restore each wait for the run before them', () => {
  const body = (name) => new RegExp(`^${name}\\(\\) \\{\\n([\\s\\S]*?)\\n\\}`, 'm').exec(client)?.[1] ?? '';
  assert.match(body('take_backup_lock'), /flock /, 'the lock is a file lock the kernel drops when a run dies');
  assert.match(body('run_backup'), /take_backup_lock/, 'a backup waits for the one before it');
  assert.match(body('restore_snapshot'), /take_backup_lock[\s\S]*systemctl stop/, 'no backup runs during a restore');
});

test('backups: the scripts parse', { skip: bashMissing }, () => {
  for (const script of ['backup-client.sh', 'backup-store.sh', 'backup-upkeep.sh']) {
    const path = fileURLToPath(new URL(`../../infra/backup/${script}`, import.meta.url));
    const result = spawnSync('bash', ['-n', path], { encoding: 'utf8' });
    assert.equal(result.status, 0, `${script}: ${result.stderr}`);
  }
});

/** A shell function's body, from its opening line to the brace that closes it at the start of a line. */
const functionBody = (script, name) =>
  new RegExp(`^${name}\\(\\) \\{\\n([\\s\\S]*?)\\n\\}`, 'm').exec(script)?.[1] ?? '';

test("backups: each snapshot holds the box's SSH identity and the keys whose other half GitHub holds", () => {
  const secretDoor = read('infra/realm/secret-door.sh');
  const boxBase = read('infra/realm/box-base.sh');
  const identity = shellArray(client, 'IDENTITY_PATHS');
  const doorHome = `/var/lib/${shellValue(secretDoor, 'DOOR_USER')}`;
  assert.match(secretDoor, /--home-dir "\/var\/lib\/\$DOOR_USER"/, "secret-door.sh gives its user that home");
  assert.ok(identity.includes(`${doorHome}/.ssh`), "the secret door's key");
  const checkoutHome = /useradd .*--home-dir (\S+) .* dfo$/m.exec(boxBase)?.[1];
  assert.ok(checkoutHome, "box-base.sh makes the checkout's user");
  assert.ok(identity.includes(`${checkoutHome}/.ssh`), "the checkout's deploy key");
  const patterns = shellArray(client, 'KEPT_PATTERNS').map((word) => word.replace(/'/g, ''));
  assert.ok(patterns.includes('/etc/ssh/ssh_host_*'), 'the host keys the Discord secret workflow pins');
  assert.match(
    functionBody(client, 'run_backup'),
    /"\$\{IDENTITY_PATHS\[@\]\}" "\$\{WATCH_PATHS\[@\]\}" "\$SIDE_STAGE_DIRECTORY"/,
    'each of them goes into the snapshot',
  );
});

test("backups: Grafana's database is copied by SQLite, never read as a file while Grafana writes it", () => {
  const sideDatabases = shellArray(client, 'SIDE_DATABASES');
  assert.ok(sideDatabases.includes('/var/lib/grafana/grafana.db'));
  const readAsFiles = [...shellArray(client, 'KEPT_PATHS'), ...shellArray(client, 'IDENTITY_PATHS'), ...shellArray(client, 'WATCH_PATHS')];
  for (const database of sideDatabases) {
    const holder = readAsFiles.find((path) => database.startsWith(`${path}/`) || database === path);
    assert.equal(holder, undefined, `${database} is read as a plain file through ${holder}`);
  }
  assert.match(functionBody(client, 'run_backup'), /stage_databases\n\s*stage_side_databases/);
});

const sqliteShell = spawnSync('sqlite3', ['-version']).status === 0 ? '' : 'no sqlite3 here';

test("backups: a side database's copy is whole and sits under the stage at its own path", { skip: bashMissing || sqliteShell }, () => {
  const folder = mkdtempSync(join(tmpdir(), 'backup-side-'));
  try {
    const database = join(folder, 'live', 'grafana.db');
    mkdirSync(join(folder, 'live'));
    spawnSync('sqlite3', [database, 'CREATE TABLE dashboard (title TEXT); INSERT INTO dashboard VALUES (\'boxes\');']);
    const clientPath = fileURLToPath(new URL('../../infra/backup/backup-client.sh', import.meta.url));
    const run = `source "$1"; TOOLS_DIRECTORY=$(dirname "$(command -v sqlite3)"); SIDE_STAGE_DIRECTORY=$2/side
      SIDE_DATABASES=("$3" "$2/absent.db"); stage_side_databases`;
    const staged = spawnSync('bash', ['-c', run, '_', clientPath, folder, database], { encoding: 'utf8' });
    assert.equal(staged.status, 0, staged.stderr);
    const replica = join(folder, 'side', database);
    const titles = spawnSync('sqlite3', ['-readonly', replica, 'SELECT title FROM dashboard'], { encoding: 'utf8' });
    assert.equal(titles.stdout.trim(), 'boxes');
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});

test("backups: a snapshot takes the held saves in place of the state's folder, and the upkeep reads them there", () => {
  assert.equal(shellValue(client, 'SAVE_BLOBS_PATH'), shellValue(upkeep, 'SAVE_BLOBS_PATH'), 'one path for the saves under the state');
  assert.equal(shellValue(client, 'HELD_SAVES_DIRECTORY'), `${shellValue(client, 'STAGE_DIRECTORY')}/state/${shellValue(client, 'SAVE_BLOBS_PATH')}`);
  assert.equal(shellValue(upkeep, 'HELD_SAVES_DIRECTORY'), shellValue(client, 'HELD_SAVES_DIRECTORY'), "the upkeep reads the client's held copy");
  const backup = functionBody(client, 'run_backup');
  assert.match(backup, /--exclude "\$STATE_DIRECTORY\/\$SAVE_BLOBS_PATH"/, "the state's own folder may lose a save mid-run");
  assert.match(backup, /restic backup[\s\S]*release_saves/, 'a held save goes only once a snapshot holds it');
  assert.match(functionBody(client, 'restore_snapshot'), /cp -al[^\n]*\$STAGE_DIRECTORY\/state\/\./, 'a restore puts the held saves back in the state');
});

/** Runs a few lines of the client with its folders under `folder`: the state in state/, its own in work/. */
function runClientLines(folder, lines) {
  const clientPath = fileURLToPath(new URL('../../infra/backup/backup-client.sh', import.meta.url));
  const setup = `source "$1"; STATE_DIRECTORY=$2/state; WORK_DIRECTORY=$2/work; STAGE_DIRECTORY=$WORK_DIRECTORY/stage
    HELD_SAVES_DIRECTORY=$STAGE_DIRECTORY/state/$SAVE_BLOBS_PATH`;
  return spawnSync('bash', ['-c', `${setup}\n${lines}`, '_', clientPath, folder], { encoding: 'utf8' });
}

// The client makes its folders with Unix modes, which Windows' temporary folder refuses.
const unixFoldersMissing = process.platform === 'win32' && 'the box folders take Unix modes';

test('backups: the saves are held right after their index is copied, before the other databases', { skip: bashMissing || unixFoldersMissing }, () => {
  const folder = mkdtempSync(join(tmpdir(), 'backup-order-'));
  try {
    for (const relative of ['relay/p0/room.sqlite', 'v3/r2/index.sqlite', 'v3/d1/accounts.sqlite']) {
      mkdirSync(join(folder, 'state', relative, '..'), { recursive: true });
      writeFileSync(join(folder, 'state', relative), '');
    }
    // stand-ins for SQLite's tools: each copy writes its source to the log
    const toolsDirectory = join(folder, 'tools');
    mkdirSync(toolsDirectory);
    writeFileSync(join(toolsDirectory, 'sqlite3_rsync'), '#!/bin/bash\necho "copy $1" >> "$STEP_LOG"; cp "$1" "$2"\n', { mode: 0o755 });
    writeFileSync(join(toolsDirectory, 'sqlite3'), '#!/bin/bash\necho ok\n', { mode: 0o755 });
    const run = runClientLines(
      folder,
      `export STEP_LOG=$2/steps; TOOLS_DIRECTORY=$2/tools; hold_saves() { echo hold >> "$STEP_LOG"; }; stage_databases`,
    );
    assert.equal(run.status, 0, run.stderr);
    const steps = readFileSync(join(folder, 'steps'), 'utf8').trim().split('\n').map((line) => line.replace(/^copy .*\/state\//, 'copy '));
    assert.deepEqual(steps, ['copy v3/d1/accounts.sqlite', 'copy v3/r2/index.sqlite', 'hold', 'copy relay/p0/room.sqlite']);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});

test('backups: a save the game drops while the databases copy stays held until a snapshot has it', { skip: bashMissing || unixFoldersMissing }, () => {
  const folder = mkdtempSync(join(tmpdir(), 'backup-held-'));
  try {
    const savesDirectory = join(folder, 'state', 'v3', 'r2', 'daggerfall-saves', 'blobs');
    const heldDirectory = join(folder, 'work', 'stage', 'state', 'v3', 'r2', 'daggerfall-saves', 'blobs');
    mkdirSync(savesDirectory, { recursive: true });
    for (const name of ['save-two-back', 'save-last']) writeFileSync(join(savesDirectory, name), name);
    const held = () => readdirSync(heldDirectory).sort();

    let run = runClientLines(folder, 'hold_saves');
    assert.equal(run.status, 0, run.stderr);
    assert.deepEqual(held(), ['save-last', 'save-two-back']);
    const inodeOf = (path) => statSync(path, { bigint: true }).ino;
    assert.equal(inodeOf(join(heldDirectory, 'save-last')), inodeOf(join(savesDirectory, 'save-last')), 'a link, not a copy');

    // the player saves again: the game writes the newer save and drops the one two back
    writeFileSync(join(savesDirectory, 'save-newest'), 'save-newest');
    unlinkSync(join(savesDirectory, 'save-two-back'));
    assert.equal(readFileSync(join(heldDirectory, 'save-two-back'), 'utf8'), 'save-two-back', 'the snapshot still finds it');

    run = runClientLines(folder, 'release_saves');
    assert.equal(run.status, 0, run.stderr);
    assert.deepEqual(held(), ['save-last'], 'once the snapshot holds it, a dropped save goes');
    run = runClientLines(folder, 'hold_saves');
    assert.equal(run.status, 0, run.stderr);
    assert.deepEqual(held(), ['save-last', 'save-newest']);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});

test('backups: a save written or dropped while the saves link fails no run, and a link that fails does', { skip: bashMissing || unixFoldersMissing }, () => {
  const folder = mkdtempSync(join(tmpdir(), 'backup-busy-'));
  try {
    const savesDirectory = join(folder, 'state', 'v3', 'r2', 'daggerfall-saves', 'blobs');
    const heldDirectory = join(folder, 'work', 'stage', 'state', 'v3', 'r2', 'daggerfall-saves', 'blobs');
    mkdirSync(savesDirectory, { recursive: true });
    for (const name of ['save-kept', 'save-dropped']) writeFileSync(join(savesDirectory, name), name);
    // a stand-in ln, first on the path: while it runs, the game drops one listed save and a player writes a new one
    const busyTools = join(folder, 'busy-tools');
    mkdirSync(busyTools);
    writeFileSync(
      join(busyTools, 'ln'),
      `#!/bin/bash\nrm -f "$SAVES/save-dropped"; echo new > "$SAVES/save-arrived"\nPATH=\${PATH#*:} exec ln "$@"\n`,
      { mode: 0o755 },
    );
    let run = runClientLines(folder, `export SAVES=$STATE_DIRECTORY/$SAVE_BLOBS_PATH PATH="$2/busy-tools:$PATH"; hold_saves`);
    assert.equal(run.status, 0, run.stderr);
    assert.deepEqual(readdirSync(heldDirectory).sort(), ['save-kept'], 'the next run holds the save written since');

    const brokenTools = join(folder, 'broken-tools');
    mkdirSync(brokenTools);
    writeFileSync(join(brokenTools, 'ln'), '#!/bin/bash\nexit 1\n', { mode: 0o755 });
    run = runClientLines(folder, 'PATH="$2/broken-tools:$PATH"; hold_saves');
    assert.equal(run.status, 1, 'a save still in the state that will not link stops the run');
    assert.match(run.stderr, /could not link 1 saves/);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});

test('backups: a kept snapshot carries tags the upkeep never thins', { skip: bashMissing }, () => {
  const thinnedTags = [...upkeep.matchAll(/restic forget .*--tag (\S+)/g)].map((match) => match[1]).sort();
  assert.deepEqual(thinnedTags, ['predeploy', 'timer'], 'the upkeep thins only these');
  assert.match(functionBody(client, 'keep_backup'), /run_backup kept "\$name"/);
  const clientPath = fileURLToPath(new URL('../../infra/backup/backup-client.sh', import.meta.url));
  for (const name of ['timer', 'predeploy', 'Has Spaces', '']) {
    const kept = spawnSync('bash', ['-c', 'source "$1"; keep_backup "$2"', '_', clientPath, name], { encoding: 'utf8' });
    assert.equal(kept.status, 1, `"${name}" is refused before any backup runs`);
    assert.match(kept.stderr, /keep needs a name|a tag the upkeep thins/);
  }
});

test("backups: each upkeep first removes the locks of restic runs that died, and never a running one's", { skip: bashMissing }, () => {
  const upkeepPath = fileURLToPath(new URL('../../infra/backup/backup-upkeep.sh', import.meta.url));
  // a stand-in restic that names each call and ends the run at the first one that needs the store to itself
  const standIn = 'restic() { echo "$*"; case "$1" in forget | prune) exit 1 ;; esac; }';
  for (const [kind, firstStep] of [
    ['daily', 'forget'],
    ['weekly', 'prune'],
  ]) {
    const lines = `source "$1"; ${standIn}; RESTIC_REPOSITORY=store RESTIC_PASSWORD_FILE=password ${kind}_upkeep`;
    const run = spawnSync('bash', ['-c', lines, '_', upkeepPath], { encoding: 'utf8' });
    const calls = run.stdout.split('\n').filter((line) => line && !line.startsWith('=='));
    assert.equal(calls.length, 2, `${kind}: ${run.stdout}${run.stderr}`);
    assert.equal(calls[0], 'unlock', `${kind}: unlock with no --remove-all leaves a running backup its lock`);
    assert.ok(calls[1].startsWith(`${firstStep} `), `${kind}: the dead locks go before ${firstStep}`);
  }
});
