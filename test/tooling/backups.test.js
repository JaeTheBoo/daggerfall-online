// The game server's backups (infra/backup/) stand on the stack's own layout: the folders beta-stack.sh writes, the
// place the saves sit and the order a deploy stops things in. These tests fail when one side moves without the other.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');
const stack = read('infra/beta/beta-stack.sh');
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

/** The words of a shell array on its own line, such as KEPT_PATHS=("$A/b" /etc/c), with variables filled in. */
function shellArray(script, name) {
  const line = new RegExp(`^${name}=\\((.*)\\)$`, 'm').exec(script);
  assert.ok(line, `the script sets the array ${name}`);
  return line[1]
    .split(/\s+/)
    .map((word) => word.replace(/"/g, '').replace(/\$\{?([A-Z_]+)\}?/g, (_, inner) => shellValue(script, inner)));
}

test('backups: every file and folder the stack keeps under its own folder is in each snapshot', () => {
  const betaDirectory = shellValue(stack, 'BETA');
  assert.equal(shellValue(client, 'BETA_DIRECTORY'), betaDirectory, 'the client backs up the folder the stack writes');
  // run is written again on every deploy; state.before-procs is a one-time copy taken before the rooms first moved
  const remade = new Set(['run', 'state.before-procs']);
  const written = new Set([...stack.matchAll(/\$BETA\/([A-Za-z0-9._-]+)/g)].map((match) => match[1]));
  const kept = new Set([shellValue(client, 'STATE_DIRECTORY'), ...shellArray(client, 'KEPT_PATHS')]);
  const missing = [...written].filter((name) => !remade.has(name) && !kept.has(`${betaDirectory}/${name}`));
  assert.deepEqual(missing, [], 'the stack writes these under its folder and no snapshot holds them');
});

test('backups: a deploy takes its snapshot after the checks that can stop it and before it stops a unit or moves a room', () => {
  const lines = stack.split('\n');
  const snapshotLine = lines.findIndex((line) => line.includes('infra/backup/backup-client.sh" deploy'));
  assert.ok(snapshotLine > 0, 'the stack takes a snapshot named by the commit it deploys');
  const judgeLine = lines.findIndex((line) => line.includes('relayPreflight.mjs'));
  const firstStop = lines.findIndex((line) => /^\s*systemctl (stop|restart|disable)/.test(line));
  const roomMove = lines.findIndex((line) => line.includes('relayMigrate.mjs'));
  assert.ok(judgeLine < snapshotLine, "a deploy the judge's check stops takes no snapshot");
  assert.ok(snapshotLine < firstStop, 'the snapshot comes before any unit stops');
  assert.ok(snapshotLine < roomMove, 'the snapshot comes before the rooms move');
  assert.match(lines[snapshotLine - 1], /\/etc\/dfo-backup\/client\.env/, 'only a box that backs up takes one');
});

test("backups: the account database is copied first, then the saves' index, and the upkeep reads the saves where the client keeps them", () => {
  assert.deepEqual(shellArray(client, 'FIRST_DATABASES'), ['v3/d1', 'v3/r2']);
  const stateDirectory = shellValue(client, 'STATE_DIRECTORY');
  assert.equal(shellValue(upkeep, 'STATE_DIRECTORY'), stateDirectory, 'the upkeep looks inside the same state');
  assert.ok(
    shellValue(upkeep, 'SAVE_BLOBS_DIRECTORY').startsWith(`${stateDirectory}/v3/r2/`),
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

test('backups: the scripts parse', { skip: spawnSync('bash', ['--version']).status !== 0 && 'no bash here' }, () => {
  for (const script of ['backup-client.sh', 'backup-store.sh', 'backup-upkeep.sh']) {
    const path = fileURLToPath(new URL(`../../infra/backup/${script}`, import.meta.url));
    const result = spawnSync('bash', ['-n', path], { encoding: 'utf8' });
    assert.equal(result.status, 0, `${script}: ${result.stderr}`);
  }
});
