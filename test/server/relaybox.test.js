// The relay's processes on a box, without a runtime: which process owns a room, a stub's fetch to
// another process's door and the door's answer, the in-memory metrics, the config each process gets,
// and the migration that lays stored rooms out for a count of processes.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHash, createHmac } from 'node:crypto';
import { existsSync, mkdtempSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { DatabaseSync } from 'node:sqlite';

import { ownerOf, sameKey, crossRooms, roomDoor, doorNamespace, PointLog, boxOf, KEY_HEADER, URL_HEADER, ID_HEADER, NAME_HEADER, NS_HEADER, ERROR_HEADER, DOOR_PATH } from '../../infra/relay/relayRooms.js';
import { wranglerConfig, envNames, procConfig, hostPort, checkLayout, readLayout, writeLayout, writeProc, startRefusal, workerSettings } from '../../infra/relay/relayConfig.mjs';
import { charHomesOn } from '../../server/src/characterHome.js';
import { migrate, ALARMS_FILE } from '../../infra/relay/relayMigrate.mjs';

const read = (p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8');

/** workerd's id for a name in the relay's namespace (the end-to-end test holds it to workerd's own). */
const idOf = (name) => {
  const key = createHash('sha256').update('daggerfall-online-Room').digest();
  const first = createHmac('sha256', key).update(name).digest().subarray(0, 16);
  return Buffer.concat([first, createHmac('sha256', key).update(first).digest().subarray(0, 16)]).toString('hex');
};

/** A namespace as workerd hands one in: ids that know their names, and stubs that record what they were asked. */
function fakeNamespace() {
  const asked = [];
  const ns = {
    asked,
    idFromName: (name) => ({ hex: idOf(name), name, toString() { return this.hex; }, equals(o) { return o?.hex === this.hex; } }),
    idFromString: (hex) => ({ hex, toString() { return hex; } }),
    newUniqueId: () => ({ hex: 'f'.repeat(64), toString() { return this.hex; } }),
    get: (id) => ({ local: id.toString(), fetch: async (request) => { asked.push({ id: id.toString(), request }); return ns.answer(request); } }),
    answer: async () => new Response('room said', { status: 200, headers: { 'x-room': '1' } }),
  };
  return ns;
}

test('RELAY-PROCS a room belongs to one process by the first 32 bits of its id: evenly spread, the same everywhere, one process for a count of one (mutants: the hex unchecked, the count ignored)', () => {
  const counts = new Array(8).fill(0);
  for (let i = 0; i < 4000; i++) counts[ownerOf(idOf(`world:${i},3`), 8)]++;
  for (const c of counts) assert.ok(c > 400 && c < 600, `each of eight holds near an eighth, not ${counts}`);
  const hex = idOf('chat:world');
  assert.equal(ownerOf(hex, 3), parseInt(hex.slice(0, 8), 16) % 3);
  assert.equal(ownerOf(hex, 1), 0);
  assert.throws(() => ownerOf('chat:world', 3), /not a room id/);
  assert.throws(() => ownerOf(hex.toUpperCase(), 3), /not a room id/);
  assert.ok(sameKey('abc123', 'abc123') && !sameKey('abc123', 'abc124') && !sameKey('', '') && !sameKey('a', undefined));
});

test("RELAY-PROCS ROOMS on a box: the owner's own stub at home, a peer's door elsewhere with the request's url, method, headers and body and the room's name; the runtime's ids, so state.id.equals still holds (mutants: every room local, the name dropped, a GET given a body)", async () => {
  const ns = fakeNamespace();
  const sent = [];
  const peers = { 0: { fetch: async (url, init) => { sent.push({ to: 0, url, init }); return new Response('peer said', { status: 200 }); } } };
  const rooms = crossRooms(ns, { self: 1, procs: 2, key: 'k'.repeat(64), peerOf: (n) => peers[n] ?? null });
  let mine = null;
  let theirs = null;
  for (let i = 0; !(mine && theirs); i++) {
    const name = `world:${i},9`;
    if (ownerOf(idOf(name), 2) === 1) mine ??= name;
    else theirs ??= name;
  }
  assert.equal(rooms.get(rooms.idFromName(mine)).local, idOf(mine), 'a room this process owns is its own stub');
  assert.ok(rooms.idFromName('#cells').equals(ns.idFromName('#cells')), 'the id is the runtime\'s');

  const remote = rooms.get(rooms.idFromName(theirs));
  const said = await remote.fetch(new Request('https://relay.internal/internal/hub/up', { method: 'POST', body: '{"a":1}', headers: { 'x-mine': 'yes' } }));
  assert.equal(await said.text(), 'peer said');
  const { url, init } = sent[0];
  assert.equal(url, `http://relay${DOOR_PATH}`);
  assert.equal(init.method, 'POST');
  assert.equal(init.headers.get(KEY_HEADER), 'k'.repeat(64));
  assert.equal(init.headers.get(URL_HEADER), 'https://relay.internal/internal/hub/up');
  assert.equal(init.headers.get(ID_HEADER), idOf(theirs));
  assert.equal(decodeURIComponent(init.headers.get(NAME_HEADER)), theirs);
  assert.equal(init.headers.get(NS_HEADER), 'ROOMS', 'the door is told which namespace');
  assert.equal(init.headers.get('x-mine'), 'yes');
  assert.equal(await new Response(init.body).text(), '{"a":1}');

  await rooms.get(rooms.idFromName(theirs)).fetch('https://relay.internal/room/x', { headers: { Upgrade: 'websocket' } });
  assert.equal(sent[1].init.body, null, 'a GET carries no body');
  assert.equal(sent[1].init.headers.get('upgrade'), 'websocket', 'an upgrade is asked as an upgrade');

  const homes = crossRooms(ns, { self: 1, procs: 2, key: 'k'.repeat(64), peerOf: (n) => peers[n] ?? null }, 'CHARACTERS');
  await homes.get(homes.idFromName(theirs)).fetch('https://relay.internal/char/x');
  assert.equal(sent[2].init.headers.get(NS_HEADER), 'CHARACTERS', "a home's stub names its own namespace");

  const lost = crossRooms(ns, { self: 1, procs: 2, key: 'k', peerOf: () => null });
  assert.throws(() => lost.get(lost.idFromName(theirs)), /no door to relay process 0/);
});

test("RELAY-PROCS a peer's door: the room asked with the original url and the door's own headers gone; a name that is not its id, a bad id or a room another process owns refused; a room that threw said with its flags, and the stub throws them again for askRoom (mutants: the headers passed on, the owner unchecked, the flags lost)", async () => {
  const ns = fakeNamespace();
  const box = { self: 0, procs: 2 };
  let owned = null;
  let other = null;
  for (let i = 0; !(owned && other); i++) {
    const name = `cell:${i}`;
    if (ownerOf(idOf(name), 2) === 0) owned ??= name;
    else other ??= name;
  }
  const doorRequest = (name, extra = {}) =>
    new Request(`http://relay${DOOR_PATH}`, {
      method: 'POST',
      body: 'hello',
      headers: { [KEY_HEADER]: 'k', [URL_HEADER]: 'https://relay.internal/internal/gate/seat?d=3', [ID_HEADER]: idOf(name), [NAME_HEADER]: encodeURIComponent(name), [NS_HEADER]: 'ROOMS', 'x-page': 'p', ...extra },
    });
  const ok = await roomDoor(doorRequest(owned), ns, box);
  assert.equal(ok.status, 200);
  const asked = ns.asked[0];
  assert.equal(asked.id, idOf(owned));
  assert.equal(asked.request.url, 'https://relay.internal/internal/gate/seat?d=3');
  assert.equal(await asked.request.text(), 'hello');
  assert.equal(asked.request.headers.get('x-page'), 'p');
  for (const h of [KEY_HEADER, URL_HEADER, ID_HEADER, NAME_HEADER, NS_HEADER]) assert.equal(asked.request.headers.get(h), null, `${h} stays at the door`);

  assert.equal((await roomDoor(doorRequest(owned, { [ID_HEADER]: idOf(other) }), ns, box)).status, 400, 'a name that is not its id');
  assert.equal((await roomDoor(doorRequest(owned, { [ID_HEADER]: 'zz' }), ns, box)).status, 400);
  const elsewhere = await roomDoor(doorRequest(other), ns, box);
  assert.equal(elsewhere.status, 503);
  assert.equal(elsewhere.headers.get(ERROR_HEADER), 'misdirected');

  ns.answer = async () => {
    throw Object.assign(new Error('reset'), { retryable: true });
  };
  const reset = await roomDoor(doorRequest(owned), ns, box);
  assert.equal(reset.headers.get(ERROR_HEADER), 'retryable');
  // the stub on the asking side, wired to this door: the error comes back as the runtime would throw it
  const rooms = crossRooms(fakeNamespace(), { self: 1, procs: 2, key: 'k', peerOf: () => ({ fetch: (url, init) => roomDoor(new Request(url, init), ns, box) }) });
  await assert.rejects(rooms.get(rooms.idFromName(owned)).fetch('https://relay.internal/internal/x', { method: 'POST', body: '{}' }), (e) => e.retryable === true && !e.overloaded);
  ns.answer = async () => {
    throw Object.assign(new Error('queue'), { overloaded: true });
  };
  await assert.rejects(rooms.get(rooms.idFromName(owned)).fetch('https://relay.internal/internal/x', { method: 'POST', body: '{}' }), (e) => e.overloaded === true);
});

test('RELAY-PROCS env.METRICS on a box keeps the newest points, each numbered, read back after a number; the box settings refuse a process past its count or many processes without a key (mutants: the ring unbounded, the oldest kept)', () => {
  const log = new PointLog(3);
  for (let i = 1; i <= 5; i++) log.writeDataPoint({ indexes: ['cell'], blobs: ['cell', 'v'], doubles: [i] });
  assert.deepEqual(log.after(0).map((p) => p.doubles[0]), [3, 4, 5]);
  assert.deepEqual(log.after(4).map((p) => p.seq), [5]);
  assert.deepEqual(log.after(5), []);
  assert.deepEqual(boxOf({}).procs, 1);
  assert.equal(boxOf({ RELAY_PROC: '2', RELAY_PROCS: '3', RELAY_PEER_KEY: 'k', RELAY_PEER_0: 'p0' }).peerOf(0), 'p0');
  assert.throws(() => boxOf({ RELAY_PROC: '3', RELAY_PROCS: '3', RELAY_PEER_KEY: 'k' }), /bad relay process/);
  assert.throws(() => boxOf({ RELAY_PROC: '0', RELAY_PROCS: '2' }), /RELAY_PEER_KEY/);
});

test("RELAY-PROCS the config: wrangler.toml's name, date and every var read as wrangler reads them; a process's two sockets, the public one stripping the door's key; a peer for every other process; secrets by name only, over the vars (mutants: a var dropped, the key let through, a secret's value written)", () => {
  const toml = read('server/wrangler.toml');
  const config = wranglerConfig(toml);
  assert.equal(config.name, 'daggerfall-online');
  assert.match(config.compatibilityDate, /^\d{4}-\d{2}-\d{2}$/);
  const plain = Object.fromEntries([...toml.matchAll(/^([A-Z_0-9]+) = "([^"]*)"$/gm)].map((m) => [m[1], m[2]]));
  assert.deepEqual(config.vars, plain, 'every [vars] line, and nothing from another table');
  assert.deepEqual(wranglerConfig('name = "x"\ncompatibility_date = "2026-01-01"\n[vars]\nA = "q\\"u\\u00e9" # said\nB = true\n[[services]]\nbinding = "Z"\n').vars, { A: 'q"ué', B: true });
  assert.throws(() => wranglerConfig('name = "x"\ncompatibility_date = "d"\n[vars]\nA = """long"""\n'), /multi-line/);
  assert.deepEqual(envNames('# keys\nIDENTITY_PUBLIC_KEY=abc\nexport GATE_SIGNING_KEY="xyz"\n\nRELAY_PEER_KEY=k\n'), ['IDENTITY_PUBLIC_KEY', 'GATE_SIGNING_KEY', 'RELAY_PEER_KEY']);
  assert.equal(hostPort('http://127.0.0.1:8787/'), '127.0.0.1:8787');
  assert.throws(() => hostPort('accounts'), /not host:port/);

  const text = procConfig({ proc: 1, procs: 3, publicPort: 8800, doorPort: 8900, config, secrets: ['IDENTITY_PUBLIC_KEY', 'GATE_SIGNING_KEY', 'RELAY_PEER_KEY'], stateDir: '/srv/dfo/beta/state/relay/p1' });
  assert.match(text, /\(name = "public", address = "127\.0\.0\.1:8801", service = "relay",\s+http = \(forwardedProtoHeader = "x-forwarded-proto", injectRequestHeaders = \[\(name = "x-dfo-relay-key"\)\]\)\)/);
  assert.match(text, /\(name = "door", address = "127\.0\.0\.1:8901"/);
  assert.match(text, /\(name = "peer-0", external = \(address = "127\.0\.0\.1:8900"/);
  assert.match(text, /\(name = "peer-2", external = \(address = "127\.0\.0\.1:8902"/);
  assert.doesNotMatch(text, /peer-1"/, 'no door to itself');
  assert.match(text, /\(name = "RELAY_PEER_0", service = "peer-0"\)/);
  assert.match(text, /uniqueKey = "daggerfall-online-Room", enableSql = true/);
  assert.match(text, /(className = "Character", uniqueKey = "daggerfall-online-Character", enableSql = true)/);
  assert.match(text, /(className = "VaultLine", uniqueKey = "daggerfall-online-VaultLine", enableSql = true)/);
  assert.match(text, /(name = "CHARACTERS", durableObjectNamespace = "Character")/);
  assert.match(text, /\(name = "IDENTITY_PUBLIC_KEY", fromEnvironment = "IDENTITY_PUBLIC_KEY"\)/);
  assert.doesNotMatch(text, new RegExp(config.vars.IDENTITY_PUBLIC_KEY), "the toml's key gives way to the secret's");
  assert.match(text, /\(name = "ACCOUNTS", service = "accounts"\)/);
  assert.match(text, /\(name = "accounts", external = \(address = "127\.0\.0\.1:8787"/);
  assert.match(text, /disk = \(path = "\/srv\/dfo\/beta\/state\/relay\/p1", writable = true\)/);
  assert.throws(() => procConfig({ proc: 0, procs: 2, config, secrets: [], stateDir: '/s' }), /RELAY_PEER_KEY/);
  assert.throws(() => procConfig({ proc: 2, procs: 2, config, secrets: ['RELAY_PEER_KEY'], stateDir: '/s' }), /bad process/);
});

test("RELAY-PROCS the judge: a judge's address binds JUDGE to it as a service, its key by name alone; a relay with none has no JUDGE, and a JUDGE var is never written as text (mutants: the judge unbound, the JUDGE var let through)", async () => {
  const config = wranglerConfig(read('server/wrangler.toml'));
  const base = { proc: 0, procs: 1, config, secrets: ['GS_JUDGE_KEY'], stateDir: '/s' };
  const text = procConfig({ ...base, judge: '127.0.0.1:8791' });
  assert.match(text, /\(name = "judge", external = \(address = "127\.0\.0\.1:8791", http = \(\)\)\)/);
  assert.match(text, /\(name = "JUDGE", service = "judge"\)/);
  assert.match(text, /\(name = "GS_JUDGE_KEY", fromEnvironment = "GS_JUDGE_KEY"\)/);
  assert.equal(procConfig({ ...base, judge: 'http://127.0.0.1:8791/' }), text, 'an http address names the same one');
  const none = procConfig(base);
  assert.doesNotMatch(none, /name = "JUDGE"|name = "judge"/, 'no judge, no binding');
  assert.equal(procConfig({ ...base, judge: '' }), none);
  const named = procConfig({ ...base, config: { ...config, vars: { ...config.vars, JUDGE: '127.0.0.1:1' } } });
  assert.doesNotMatch(named, /name = "JUDGE"/, 'a var never stands for the binding');
  assert.throws(() => procConfig({ ...base, judge: 'judge' }), /not host:port/);

  const root = mkdtempSync(join(tmpdir(), 'relay-judge-'));
  try {
    const bundled = join(root, 'bundle.js');
    writeFileSync(bundled, 'export default {};\n');
    const toml = join(root, 'wrangler.toml');
    writeFileSync(toml, 'name = "x"\ncompatibility_date = "2026-01-01"\n');
    const written = await writeProc({ proc: 0, procs: 1, out: join(root, 'out'), state: join(root, 'state'), toml, secrets: [], judge: '127.0.0.1:8791', bundled });
    assert.match(readFileSync(written.configFile, 'utf8'), /\(name = "JUDGE", service = "judge"\)/, 'the process files carry it');
    assert.equal(readFileSync(join(written.dir, 'relay.js'), 'utf8'), 'export default {};\n');
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test('RELAY-PROCS the start: a process whose homes are on with no judge to ask writes nothing and exits 1, and the homes switch stands without a judge (mutants: the judge address unasked, the refusal not acted on)', () => {
  const on = { CHAR_HOME: 'on', VAULT_KEY: 'v'.repeat(64) };
  const key = { GS_JUDGE_KEY: 'k'.repeat(64) };
  const judge = '127.0.0.1:8791';
  assert.match(startRefusal(on, null), /no judge to ask: set GS_JUDGE_KEY and a judge address \(--judge, RELAY_JUDGE or GS_JUDGE_URL\)$/);
  assert.match(startRefusal(on, judge), /set GS_JUDGE_KEY$/, 'an address with no key');
  assert.match(startRefusal({ ...on, ...key }, null), /set a judge address/, 'a key with no address');
  assert.match(startRefusal({ ...on, GS_JUDGE_URL: 'http://127.0.0.1:8791' }, null), /set GS_JUDGE_KEY$/);
  assert.equal(startRefusal({ ...on, ...key }, judge), null, 'a key and the JUDGE binding');
  assert.equal(startRefusal({ ...on, ...key, GS_JUDGE_URL: 'http://127.0.0.1:8791' }, null), null, 'a key and an address');
  assert.equal(startRefusal({ ...on, VAULT_KEY: '' }, null), null, 'no vault key: the homes are off');
  assert.equal(startRefusal({ ...on, CHAR_HOME: 'off' }, null), null);
  assert.equal(charHomesOn(on), true, 'the start refuses, never the switch');
  const toml = (vars) => `name = "x"\ncompatibility_date = "2026-01-01"\n[vars]\n${vars}`;
  assert.deepEqual(
    workerSettings(wranglerConfig(toml('CHAR_HOME = "off"\nX = "1"\n')), ['CHAR_HOME', 'VAULT_KEY'], { CHAR_HOME: 'on', VAULT_KEY: 'v', Y: '2' }),
    { CHAR_HOME: 'on', VAULT_KEY: 'v', X: '1' },
    "the env file's names as the environment holds them, over the toml's vars",
  );

  const root = mkdtempSync(join(tmpdir(), 'relay-start-'));
  try {
    writeFileSync(join(root, 'wrangler.toml'), toml(''));
    writeFileSync(join(root, 'relay.env'), 'CHAR_HOME=x\nVAULT_KEY=x\n');
    const env = { ...process.env, ...on };
    for (const name of ['GS_JUDGE_KEY', 'GS_JUDGE_URL', 'RELAY_JUDGE']) delete env[name];
    const args = ['infra/relay/relayConfig.mjs', '--proc', '0', '--procs', '1', '--out', join(root, 'out'), '--state', join(root, 'state'), '--toml', join(root, 'wrangler.toml'), '--env-file', join(root, 'relay.env')];
    const r = spawnSync(process.execPath, args, { cwd: fileURLToPath(new URL('../../', import.meta.url)), env, encoding: 'utf8' });
    assert.equal(r.status, 1, r.stderr);
    assert.match(r.stderr, /relay process 0 does not start: the homes are on \(CHAR_HOME on, VAULT_KEY set\) with no judge to ask/);
    assert.ok(!existsSync(join(root, 'out')) && !existsSync(join(root, 'state')), 'nothing written');
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

/** A wrangler dev namespace directory: rooms (their files' bytes stand for a room) and an alarm file. */
function wranglerDir(root, names, alarmed) {
  const dir = join(root, 'v3', 'do', 'daggerfall-online-Room');
  mkdirSync(dir, { recursive: true });
  for (const name of names) {
    writeFileSync(join(dir, `${idOf(name)}.sqlite`), `room ${name}`);
    writeFileSync(join(dir, `${idOf(name)}.sqlite-wal`), `wal ${name}`);
  }
  const db = new DatabaseSync(join(dir, ALARMS_FILE));
  db.exec('CREATE TABLE _cf_ALARM (actor_id TEXT PRIMARY KEY, scheduled_time INTEGER, actor_name TEXT) WITHOUT ROWID');
  for (const name of alarmed) db.prepare('INSERT INTO _cf_ALARM VALUES (?, ?, ?)').run(idOf(name), 1_800_000_000_000, null);
  db.close();
  return dir;
}
const alarmIds = (file) => {
  const db = new DatabaseSync(file);
  try {
    return db.prepare('SELECT actor_id FROM _cf_ALARM ORDER BY actor_id').all().map((r) => r.actor_id);
  } finally {
    db.close();
  }
};

test("RELAY-PROCS the migration: wrangler dev's rooms copied to their owners with their WAL, each process's alarms its own rooms' alone, the count written; a second count moves them in place and leaves no alarm past it; a room stored twice refused; a start with the wrong count refused (mutants: a room left behind, every alarm everywhere, the count unchecked)", () => {
  const root = mkdtempSync(join(tmpdir(), 'relaymig-'));
  try {
    const names = Array.from({ length: 40 }, (_, i) => `world:${i},1`);
    const alarmed = names.filter((_, i) => i % 3 === 0);
    const from = wranglerDir(root, names, alarmed);
    const to = join(root, 'relay');
    migrate({ from, to, procs: 3 });
    assert.deepEqual(readLayout(to), { procs: 3 });
    for (const name of names) {
      const owner = ownerOf(idOf(name), 3);
      for (let n = 0; n < 3; n++) {
        const here = existsSync(join(to, `p${n}`, 'daggerfall-online-Room', `${idOf(name)}.sqlite`));
        assert.equal(here, n === owner, `${name} only at p${owner}`);
      }
      assert.equal(readFileSync(join(to, `p${owner}`, 'daggerfall-online-Room', `${idOf(name)}.sqlite-wal`), 'utf8'), `wal ${name}`);
      assert.ok(existsSync(join(from, `${idOf(name)}.sqlite`)), 'the old directory keeps its copy');
    }
    for (let n = 0; n < 3; n++)
      assert.deepEqual(alarmIds(join(to, `p${n}`, 'daggerfall-online-Room', ALARMS_FILE)), alarmed.map(idOf).filter((id) => ownerOf(id, 3) === n).sort());

    assert.throws(() => migrate({ from, to, procs: 3 }), /stored twice|already at/, 'the old copy beside the laid one');
    assert.throws(() => checkLayout(to, 2), /laid out for 3 processes, not 2/);

    migrate({ to, procs: 2 });
    assert.deepEqual(readLayout(to), { procs: 2 });
    for (const name of names)
      assert.ok(existsSync(join(to, `p${ownerOf(idOf(name), 2)}`, 'daggerfall-online-Room', `${idOf(name)}.sqlite`)), `${name} moved to its new owner`);
    const left = readdirSync(join(to, 'p2', 'daggerfall-online-Room')).filter((f) => f.endsWith('.sqlite') && f !== ALARMS_FILE);
    assert.deepEqual(left, [], 'nothing stays with the third process');
    assert.deepEqual(alarmIds(join(to, 'p2', 'daggerfall-online-Room', ALARMS_FILE)), [], 'and it wakes nothing');
    for (let n = 0; n < 2; n++)
      assert.deepEqual(alarmIds(join(to, `p${n}`, 'daggerfall-online-Room', ALARMS_FILE)), alarmed.map(idOf).filter((id) => ownerOf(id, 2) === n).sort());

    const fresh = join(root, 'fresh');
    checkLayout(fresh, 4);
    assert.deepEqual(readLayout(fresh), { procs: 4 }, 'a state with no rooms is laid out for the count it starts with');
    const unlaid = join(root, 'unlaid');
    mkdirSync(join(unlaid, 'p0', 'daggerfall-online-Room'), { recursive: true });
    writeFileSync(join(unlaid, 'p0', 'daggerfall-online-Room', `${idOf('x')}.sqlite`), '');
    assert.throws(() => checkLayout(unlaid, 2), /say no count/);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test('RELAY-PROCS the entry wraps the relay and exports only what workerd may read as entrypoints (mutants: a helper exported from the entry)', () => {
  const entry = read('infra/relay/relayEntry.js');
  const exported = [...entry.matchAll(/^export\s+(?:default|class\s+(\w+)|const\s+(\w+)|function\s+(\w+))/gm)].map((m) => m[1] ?? m[2] ?? m[3] ?? 'default');
  assert.deepEqual(exported.sort(), ['Character', 'Room', 'VaultLine', 'default']);
  assert.match(entry, /from '\.\.\/\.\.\/server\/src\/index\.js'/);
});

test('RELAY-PROCS the door opens the namespace its request names - ROOMS for a peer that names none - and no other (mutants: every request opened in ROOMS; a namespace the process has not bound)', () => {
  const env = { ROOMS: { n: 'rooms' }, CHARACTERS: { n: 'homes' }, VAULT_LINES: { n: 'lines' }, METRICS: { n: 'points' } };
  const ask = (ns) => new Request('https://door.internal/__dfo/room', { headers: ns ? { [NS_HEADER]: ns } : {} });
  assert.equal(doorNamespace(ask(null), env), env.ROOMS);
  assert.equal(doorNamespace(ask('CHARACTERS'), env), env.CHARACTERS);
  assert.equal(doorNamespace(ask('VAULT_LINES'), env), env.VAULT_LINES);
  assert.equal(doorNamespace(ask('METRICS'), env), null, 'a binding that is no namespace');
  assert.equal(doorNamespace(ask('CHARACTERS'), { ROOMS: env.ROOMS }), null, 'a namespace this process has not bound');
});

test("RELAY-PROCS a count change lays out every namespace the state holds - the rooms and the characters' homes alike - and writes the count once (mutants: the homes left at their old owner)", () => {
  const root = mkdtempSync(join(tmpdir(), 'relaymig-'));
  try {
    const to = join(root, 'relay');
    const ids = Array.from({ length: 24 }, (_, i) => idOf(`char:${i}`));
    const keys = ['daggerfall-online-Character', 'daggerfall-online-Room'];
    for (const key of keys)
      for (const id of ids) {
        const dir = join(to, `p${ownerOf(id, 3)}`, key);
        mkdirSync(dir, { recursive: true });
        writeFileSync(join(dir, `${id}.sqlite`), key);
      }
    mkdirSync(join(to, 'p0', 'not-a-namespace'), { recursive: true });
    writeLayout(to, 3);
    const plans = migrate({ to, procs: 2 });
    assert.deepEqual(Object.keys(plans), keys, 'each namespace, and nothing else');
    for (const key of keys)
      for (const id of ids) assert.ok(existsSync(join(to, `p${ownerOf(id, 2)}`, key, `${id}.sqlite`)), `${key} ${id} at its new owner`);
    assert.deepEqual(readLayout(to), { procs: 2 });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

/** Lays `ids` out under `to` for `procs` processes in the namespace `key`, each process's alarm file naming its own. */
function laidNamespace(to, key, ids, procs, scheduledTime) {
  for (const id of ids) {
    const dir = join(to, `p${ownerOf(id, procs)}`, key);
    mkdirSync(dir, { recursive: true });
    writeFileSync(join(dir, `${id}.sqlite`), key);
  }
  for (let n = 0; n < procs; n++) {
    const dir = join(to, `p${n}`, key);
    mkdirSync(dir, { recursive: true });
    const db = new DatabaseSync(join(dir, ALARMS_FILE));
    db.exec('CREATE TABLE _cf_ALARM (actor_id TEXT PRIMARY KEY, scheduled_time INTEGER, actor_name TEXT) WITHOUT ROWID');
    for (const id of ids.filter((each) => ownerOf(each, procs) === n)) db.prepare('INSERT INTO _cf_ALARM VALUES (?, ?, ?)').run(id, scheduledTime, null);
    db.close();
  }
}

test("RELAY-PROCS a count change carries a home's alarm in nanoseconds, past a number's whole range, to the nanosecond (mutants: the alarms read as numbers, which node refuses past 2^53)", () => {
  const root = mkdtempSync(join(tmpdir(), 'relaymig-'));
  try {
    const to = join(root, 'relay');
    const key = 'daggerfall-online-Character';
    const ids = Array.from({ length: 12 }, (_, i) => idOf(`home:${i}`));
    const nanoseconds = 1_796_265_859_524_123_456n;
    assert.ok(nanoseconds > BigInt(Number.MAX_SAFE_INTEGER));
    laidNamespace(to, key, ids, 3, nanoseconds);
    writeLayout(to, 3);
    migrate({ to, procs: 2 });
    const carried = [];
    for (let n = 0; n < 2; n++) {
      const db = new DatabaseSync(join(to, `p${n}`, key, ALARMS_FILE));
      const rows = db.prepare('SELECT actor_id, scheduled_time FROM _cf_ALARM');
      rows.setReadBigInts(true);
      for (const row of rows.all()) carried.push([row.actor_id, row.scheduled_time, n]);
      db.close();
    }
    assert.deepEqual(carried.map(([id]) => id).sort(), [...ids].sort(), 'every alarm, once');
    for (const [id, time, n] of carried) {
      assert.equal(time, nanoseconds, 'the same nanosecond');
      assert.equal(ownerOf(String(id), 2), n, "in its new owner's alarm file");
    }
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test('RELAY-PROCS a count change reads and checks every namespace before any file moves: a refusal in the second leaves the first where it was (mutants: each namespace moved as soon as it is planned)', () => {
  const root = mkdtempSync(join(tmpdir(), 'relaymig-'));
  try {
    const to = join(root, 'relay');
    const ids = Array.from({ length: 12 }, (_, i) => idOf(`room:${i}`));
    laidNamespace(to, 'daggerfall-online-Character', ids, 3, 1_800_000_000_000);
    laidNamespace(to, 'daggerfall-online-Room', ids, 3, 1_800_000_000_000);
    // one room stored twice in the second namespace: a stale copy the migration must refuse
    const twice = ids[0];
    const stale = join(to, `p${(ownerOf(twice, 3) + 1) % 3}`, 'daggerfall-online-Room', `${twice}.sqlite`);
    writeFileSync(stale, 'stale');
    writeLayout(to, 3);
    assert.throws(() => migrate({ to, procs: 2 }), /is stored twice/);
    for (const id of ids) assert.ok(existsSync(join(to, `p${ownerOf(id, 3)}`, 'daggerfall-online-Character', `${id}.sqlite`)), `home ${id} still at its owner for 3`);
    assert.deepEqual(readLayout(to), { procs: 3 }, 'the count unwritten');
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});
