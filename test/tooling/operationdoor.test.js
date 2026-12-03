// The operation door (infra/realm/operation-door.sh): the hand-run operations' workflows reach a realm's account database
// through one root command on its box. The key sends a step's name and its inputs, never SQL; the box runs the tested
// tool for the step (infra/realm/operations.mjs) and asks the account store's own D1 port, as the service's workers do.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { delimiter, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { tmpdir } from 'node:os';
import { spawnSync } from 'node:child_process';
import { OPERATIONS, askStore, runStep, splitStatements, stepOf, storePort } from '../../infra/realm/operations.mjs';
import { d1 } from '../accountDb.mjs';
import { standInDoor } from '../operationDoor.mjs';
import { GUILD_RANK_NAMES } from '../../src/net/guild/guildLaw.js';

const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');
const door = read('infra/realm/operation-door.sh');
const doorCommand = door.slice(door.indexOf("<<'OPERATION'\n") + "<<'OPERATION'\n".length, door.indexOf('\nOPERATION\n'));
const bashMissing = spawnSync('bash', ['--version']).status !== 0 && 'no bash here';
const ROOT = new URL('../../', import.meta.url);

/** A made-up folder with forward slashes, removed after `use`. @param {(folder: string) => any} use */
function inMadeUpFolder(use) {
  const folder = mkdtempSync(join(tmpdir(), 'operation-door-')).replace(/\\/g, '/');
  try {
    return use(folder);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
}

/** A store that answers as miniflare's D1 object does (database.worker.js /query): every statement in one transaction. */
function storeOver(database) {
  const asked = [];
  const fetcher = async (url, init) => {
    asked.push({ url, body: JSON.parse(init.body) });
    const queries = JSON.parse(init.body);
    database.exec('BEGIN');
    try {
      const answer = queries.map((query) => ({ success: true, results: database.prepare(query.sql).all(...query.params).map((row) => ({ ...row })), meta: {} }));
      database.exec('COMMIT');
      return new Response(JSON.stringify(answer));
    } catch (error) {
      database.exec('ROLLBACK');
      return new Response(JSON.stringify({ success: false, error: `${error.message}: SQLITE_ERROR` }));
    }
  };
  return { fetcher, asked };
}

const PROCESSES = JSON.stringify({ layout: 'store', workers: [], store: { d1: { DB: 8770 }, r2: { SAVES: 8771 }, objects: 8772 } });
const procsAt = (expected) => (path) => {
  assert.equal(path, expected);
  return PROCESSES;
};

// ── THE STEPS ─────────────────────────────────────────────

test('each operation step names a tool this checkout holds and the inputs it reads; a step is found by its own name only, and needs every input it reads (mutants: an inherited name found; an input left unread)', () => {
  const tools = new Set(readdirSync(new URL('tools/', ROOT)).map((file) => `tools/${file}`));
  const inputs = { HANDLE: 'h', HASH: 'x', GUILD: 'g', GOLD: '1', HANDLES: 'a,b', BATCH: 'b', ITEM: 'none', SUBJECT: 's', MESSAGE: 'm', SLOT: '2' };
  for (const [operation, steps] of Object.entries(OPERATIONS)) {
    for (const [step, known] of Object.entries(steps)) {
      const { command } = stepOf(operation, step, inputs);
      assert.ok(tools.has(command[0]), `${operation} ${step}: ${command[0]}`);
      for (const name of known.names) assert.ok(command.includes(inputs[name]), `${operation} ${step} passes ${name}`);
    }
  }
  for (const [operation, step] of [['guild-grant', 'constructor'], ['__proto__', 'look'], ['toString', 'call'], ['guild-grant', 'drop']]) {
    assert.throws(() => stepOf(operation, step, inputs), /no operation step is named/);
  }
  assert.throws(() => stepOf('guild-grant', 'grant', { GUILD: 'g' }), /the guild-grant grant step needs GOLD/);
  assert.deepEqual(stepOf('sd-clears', 'names', { SLOT: '' }).command, ['tools/sdClears.mjs', '--names', ''], 'an empty slot is an input: the first broken');
});

test('the statements split at a semicolon outside a string, a quoted name and a comment, and a doubled quote stays in its string (mutants: a semicolon in words split; a comment read as SQL)', () => {
  assert.deepEqual(splitStatements("SELECT 1; SELECT 'a;b';\n"), ['SELECT 1;', "SELECT 'a;b';"]);
  assert.deepEqual(splitStatements("INSERT INTO t VALUES ('Line one;\nline ''two''; three')\nRETURNING id;"), ["INSERT INTO t VALUES ('Line one;\nline ''two''; three')\nRETURNING id;"]);
  assert.deepEqual(splitStatements('SELECT "a;b" FROM t -- a note; not a statement\n;'), ['SELECT "a;b" FROM t -- a note; not a statement\n;']);
  assert.deepEqual(splitStatements('/* one; two */ SELECT 2'), ['/* one; two */ SELECT 2']);
  assert.deepEqual(splitStatements('  ;\n-- only a note;\n'), [], 'nothing spoken, nothing to ask');
  assert.throws(() => splitStatements("SELECT 'open"), /inside a quoted string/);
});

test('the store is the realm\'s own: its D1 port read from the account service\'s run folder, and a service with no store process refused (mutants: another realm\'s folder; a solo service asked)', () => {
  assert.equal(storePort('live', procsAt('/srv/dfo/live/run/accounts/procs.json')), 8770);
  assert.equal(storePort('beta', procsAt('/srv/dfo/beta/run/accounts/procs.json')), 8770);
  assert.throws(() => storePort('live', () => JSON.stringify({ layout: 'solo', workers: [], store: null })), /no store process/);
  assert.throws(() => storePort('live', () => { throw new Error('ENOENT'); }), /has not run here: there is no \/srv\/dfo\/live\/run\/accounts\/procs\.json/);
});

test('the store is asked as the service\'s workers ask it, every statement in one request, and a refusal throws with the database\'s words (mutants: a refusal taken as an answer; the statements sent one by one)', async () => {
  const sent = [];
  const answer = [{ success: true, results: [{ n: 1 }], meta: {} }, { success: true, results: [], meta: {} }];
  const fetcher = async (url, init) => {
    sent.push({ url, method: init.method, body: JSON.parse(init.body) });
    return new Response(JSON.stringify(answer));
  };
  assert.deepEqual(await askStore(8770, ['SELECT 1;', 'SELECT 2;'], fetcher), answer);
  assert.deepEqual(sent, [{ url: 'http://127.0.0.1:8770/query?resultsFormat=ARRAY_OF_OBJECTS', method: 'POST', body: [{ sql: 'SELECT 1;', params: [] }, { sql: 'SELECT 2;', params: [] }] }]);
  const refusing = async () => new Response(JSON.stringify({ success: false, error: 'no such table: nowhere: SQLITE_ERROR' }));
  await assert.rejects(askStore(8770, ['SELECT * FROM nowhere'], refusing), /the database refused the statement: no such table: nowhere/);
  await assert.rejects(askStore(8770, ['SELECT 1'], async () => new Response('<html>', { status: 502 })), /answered 502 with no JSON/);
});

test('a step end to end over the real schema: the tool\'s own statement for the inputs, the store\'s answer printed as wrangler printed D1\'s; a bad input reaches no database, and a realm that is not a name is refused (mutants: a refused input asked; the realm unchecked)', async () => {
  const raw = d1()._raw;
  raw.prepare('INSERT INTO guilds (id, name, name_key, tag, ranks, treasury, founded_at, realm_gold) VALUES (?, ?, ?, ?, ?, ?, 1, ?)')
    .run('g1', 'Empire of Tamriel', 'empireoftamriel', 'EOT', JSON.stringify(GUILD_RANK_NAMES), 100, 50);
  const store = storeOver(raw);
  const read = procsAt('/srv/dfo/live/run/accounts/procs.json');
  const step = (name, environment) => runStep({ realm: 'live', operation: 'guild-grant', step: name, environment, read, fetcher: store.fetcher });

  const look = await step('look', { GUILD: 'empire of tamriel' });
  assert.equal(look.length, 1);
  assert.deepEqual(look[0].results, [{ name: 'Empire of Tamriel', tag: 'EOT', treasury: 100, realm_gold: 50, members: 0 }]);
  const grant = await step('grant', { GUILD: 'empire of tamriel', GOLD: '1000' });
  assert.deepEqual(grant[0].results, [{ name: 'Empire of Tamriel', tag: 'EOT', treasury: 1100, realm_gold: 1050 }]);
  assert.equal(raw.prepare('SELECT treasury FROM guilds').get().treasury, 1100, 'the award landed');

  const askedBefore = store.asked.length;
  await assert.rejects(step('grant', { GUILD: 'empire of tamriel', GOLD: '1,000' }), /the tool refused the inputs/);
  await assert.rejects(step('look', { GUILD: "x'; DROP TABLE guilds; --" }), /the tool refused the inputs/);
  assert.equal(store.asked.length, askedBefore, 'nothing reached the store');
  await assert.rejects(runStep({ realm: '../live', operation: 'sd-clears', step: 'list', environment: {}, read, fetcher: store.fetcher }), /not a realm's name/);
});

// ── THE DOOR ─────────────────────────────────────────────

test('the door: its key runs one command with nothing else open, sudo lets the account run that command alone, and root owns the command and the key line', () => {
  assert.equal(/^OPERATION=(\S+)$/m.exec(door)?.[1], '/usr/local/sbin/dfo-operation', 'outside the checkout the dfo user owns');
  assert.ok(door.includes(`printf 'restrict,command="sudo -n %s" %s\\n' "$OPERATION" "$DOOR_KEY"`));
  assert.ok(door.includes(`printf '%s ALL=(root) NOPASSWD: %s\\n' "$DOOR_USER" "$OPERATION"`));
  assert.ok(door.includes('chown root:root "$OPERATION.new"') && door.includes('chown root:root "$home/.ssh/authorized_keys"'));
  assert.ok(door.includes('visudo -cf /etc/sudoers.d/dfo-operation.new'), 'the sudoers line is checked before it moves in');
  assert.equal(/^DOOR_USER=(\S+)$/m.exec(door)?.[1], 'dfooperation');
});

test('the door\'s steps are the runner\'s: each step it lets in reads the names operations.mjs gives it, and no other (mutants: a step the runner lacks; a name the door forgot)', () => {
  const doorSteps = Object.fromEntries([...doorCommand.matchAll(/^ {2}'([a-z-]+ [a-z]+)'\) reads='([A-Z ]*)' ;;$/gm)].map((match) => [match[1], match[2].split(' ').filter(Boolean)]));
  const runnerSteps = Object.fromEntries(Object.entries(OPERATIONS).flatMap(([operation, steps]) => Object.entries(steps).map(([step, known]) => [`${operation} ${step}`, known.names])));
  assert.deepEqual(doorSteps, runnerSteps);
});

/** The door's command with stand-ins for the box, its paths under `folder`, and what it ran recorded. */
function runDoor(folder, input, { realm = 'live', deployRunning = false } = {}) {
  mkdirSync(`${folder}/bin`, { recursive: true });
  writeFileSync(`${folder}/bin/sudo`, '#!/usr/bin/env bash\nprintf \'%s\\n\' "$@" > "$CALLS"\n');
  chmodSync(`${folder}/bin/sudo`, 0o755);
  mkdirSync(`${folder}/srv`, { recursive: true });
  rmSync(`${folder}/srv/realm`, { force: true });
  if (realm) writeFileSync(`${folder}/srv/realm`, `${realm}\n`);
  writeFileSync(`${folder}/calls`, '');
  const standIns = [`systemctl() { ${deployRunning ? 'return 0' : 'return 1'}; }`, 'sleep() { :; }'].join('\n');
  const script = doorCommand.replace('set -euo pipefail\n', `set -euo pipefail\n${standIns}\n`).replaceAll('/srv/dfo/realm', `${folder}/srv/realm`);
  writeFileSync(`${folder}/door.sh`, script);
  const result = spawnSync('bash', [`${folder}/door.sh`], {
    env: { ...process.env, PATH: `${folder}/bin${delimiter}${process.env.PATH}`, CALLS: `${folder}/calls` },
    input,
    encoding: 'utf8',
  });
  const calls = readFileSync(`${folder}/calls`, 'utf8').split('\n').filter(Boolean);
  return { status: result.status, out: `${result.stdout}${result.stderr}`, calls };
}

test('the door takes a step it knows and the names that step reads, each once, with no control character, and runs the runner as the dfo user with nothing else in its environment (mutants: a name the step does not read let in; a name given twice; a control character let in; a missing name; the environment kept)', { skip: bashMissing }, () => {
  inMadeUpFolder((folder) => {
    const refused = [
      '',
      'guild-grant drop\nGUILD=a\n',
      'guild-grant look\nNODE_OPTIONS=--require /tmp/x.js\n',
      'guild-grant look\nGUILD=a\nGUILD=b\n',
      'guild-grant look\nGUILD=a\tb\n',
      `guild-grant look\nGUILD=${'a'.repeat(2001)}\n`,
      'guild-grant grant\nGUILD=a\n',
      'guild-grant look\nguild=a\n',
      'guild-grant look\nGUILD\n',
      `sd-clears names\n${'SLOT=1\n'.repeat(9)}`,
      'sd-clears list\nSLOT=1\n',
    ];
    for (const input of refused) {
      const result = runDoor(folder, input);
      assert.equal(result.status, 1, JSON.stringify(input));
      assert.deepEqual(result.calls, [], `${JSON.stringify(input.slice(0, 40))} runs nothing`);
      assert.match(result.out, /nothing was asked/);
    }

    const granted = runDoor(folder, 'guild-grant grant\r\nGUILD=$(touch pwned); empire\r\nGOLD=1600000\r\n');
    assert.equal(granted.status, 0, granted.out);
    assert.deepEqual(granted.calls, [
      '-u', 'dfo', '-H', 'env', '-i', 'PATH=/usr/local/bin:/usr/bin:/bin', 'HOME=/srv/dfo',
      'GUILD=$(touch pwned); empire', 'GOLD=1600000',
      'node', '/srv/dfo/app/infra/realm/operations.mjs', '--realm', 'live', 'guild-grant', 'grant',
    ], 'each input one argument, as written, and in the order the step reads them');
    const listed = runDoor(folder, 'sd-clears list\n', { realm: '' });
    assert.equal(listed.status, 0, listed.out);
    assert.deepEqual(listed.calls.slice(-4), ['--realm', 'beta', 'sd-clears', 'list'], 'a box with no realm record serves the beta');
    assert.deepEqual(runDoor(folder, 'sd-clears names\nSLOT=\n').calls.slice(7, 8), ['SLOT='], 'an empty slot is an input');
  });
});

test('the door waits for a deploy that is running, and gives up after half an hour without asking anything (mutants: the deploy not waited for)', { skip: bashMissing }, () => {
  inMadeUpFolder((folder) => {
    const result = runDoor(folder, 'sd-clears list\n', { deployRunning: true });
    assert.equal(result.status, 1);
    assert.match(result.out, /a deploy is running: waiting for it/);
    assert.match(result.out, /a deploy has run for half an hour: nothing was asked/);
    assert.deepEqual(result.calls, []);
  });
});

// ── THE WORKFLOWS' SIDE ─────────────────────────────────────────────

test('operation-call.sh sends the step and each named input as one NAME=value line, to the door\'s account with live\'s host key checked, and refuses an unset key or a value of two lines (mutants: the host key unchecked; a value of two lines sent)', { skip: bashMissing }, () => {
  inMadeUpFolder((folder) => {
    const standIn = standInDoor(folder);
    standIn.answer('names', [{ name: 'Bram' }]);
    const call = (environment, ...names) => spawnSync('bash', ['infra/realm/operation-call.sh', 'sd-clears', 'names', ...names], {
      cwd: fileURLToPath(ROOT),
      env: { ...standIn.environment, ...environment },
      encoding: 'utf8',
    });
    const answered = call({ SLOT: '3' }, 'SLOT');
    assert.equal(answered.status, 0, answered.stderr);
    assert.deepEqual(JSON.parse(answered.stdout), [{ results: [{ name: 'Bram' }], success: true, meta: {} }]);
    assert.deepEqual(standIn.requests(), [['sd-clears names', 'SLOT=3']]);
    const login = standIn.logins()[0];
    for (const option of ['-T', '-o BatchMode=yes', '-o StrictHostKeyChecking=yes', '-o IdentitiesOnly=yes']) assert.ok(login.includes(option), option);
    assert.ok(login.endsWith('dfooperation@live.example'));

    standIn.clear();
    const keyless = call({ DOOR_KEY: '', SLOT: '3' }, 'SLOT');
    assert.equal(keyless.status, 1);
    assert.match(keyless.stderr, /::error::DOOR_KEY is not set for this repository: nothing was asked/);
    const twoLines = call({ SLOT: '3\nGUILD=x' }, 'SLOT');
    assert.equal(twoLines.status, 1);
    assert.match(twoLines.stderr, /::error::SLOT holds more than one line/);
    assert.deepEqual(standIn.requests(), [], 'neither reached the door');
  });
});

test('every hand-run workflow that asks the door names a step the door knows and sends exactly the inputs that step reads, and none of them reaches Cloudflare (mutants: a workflow sending a name the step does not read)', () => {
  const workflows = ['account-recovery', 'guild-grant', 'server-post', 'sd-clears'];
  const asked = new Set();
  for (const name of workflows) {
    const text = read(`.github/workflows/${name}.yml`);
    assert.doesNotMatch(text, /CLOUDFLARE_API_TOKEN|wrangler/, `${name}.yml`);
    const calls = [...text.matchAll(/bash infra\/realm\/operation-call\.sh ([a-z-]+) ([a-z]+)((?: [A-Z]+)*)\)/g)];
    assert.ok(calls.length > 0, `${name}.yml asks the door`);
    for (const [, operation, step, names] of calls) {
      assert.equal(operation, name, `${name}.yml asks for its own operation`);
      assert.deepEqual(names.split(' ').filter(Boolean), OPERATIONS[operation][step].names, `${operation} ${step}`);
      asked.add(`${operation} ${step}`);
    }
  }
  assert.deepEqual([...asked].sort(), Object.entries(OPERATIONS).flatMap(([operation, steps]) => Object.keys(steps).map((step) => `${operation} ${step}`)).sort(), 'every step a workflow asks for, and no step nobody asks for');
});
