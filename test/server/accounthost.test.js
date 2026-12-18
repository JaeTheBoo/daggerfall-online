// The account service under plain Node (infra/accounts/node): the database as the service calls it over one SQLite
// file, the saved objects as files, the service answering over the web on them, the supervisor's processes sharing
// the file, and the old runtime's data taken over.
import test, { after } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { DatabaseSync } from 'node:sqlite';

import { applyMigrations, openDatabase, openFile } from '../../infra/accounts/node/database.mjs';
import { objectFolder } from '../../infra/accounts/node/objects.mjs';
import { APP, settingsOf, varsOf } from '../../infra/accounts/node/settings.mjs';
import { hostEnv, listen } from '../../infra/accounts/node/host.mjs';
import { prepare, serve } from '../../infra/accounts/node/serve.mjs';
import { takeOver } from '../../infra/accounts/node/takeOver.mjs';
import { ACCOUNT_VERSION } from '../../server-account/src/service.js';
import { CRON_MINUTE } from '../../server-account/src/cron.js';
import { ACCEPTED } from '../../src/net/legalLaw.js';
import { JUDGE_KEY_HEADER, JUDGE_PATH } from '../../src/net/realm/actKinds.js';
import { askJudge, judgeBound } from '../../server-account/src/judgeAsk.js';
import { freshSave } from '../realmSeat.mjs';

const dirs = [];
const tmp = () => {
  const d = mkdtempSync(join(tmpdir(), 'dfo-accounts-'));
  dirs.push(d);
  return d;
};
after(() => {
  for (const d of dirs) rmSync(d, { recursive: true, force: true });
});
const plain = (/** @type {any[]} */ rows) => rows.map((r) => ({ ...r }));
const MIGRATIONS = join(APP, 'server-account', 'migrations');

/** The vars a stood service needs: a version, any origin, and a signing key of its own. */
async function testVars() {
  const kp = await globalThis.crypto.subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const pkcs8 = Buffer.from(new Uint8Array(await globalThis.crypto.subtle.exportKey('pkcs8', kp.privateKey))).toString('base64');
  return { ACCOUNT_VERSION: 'test1', ALLOWED_ORIGIN: '*', IDENTITY_PRIVATE_KEY: pkcs8 };
}

/** A caller of the service at `port`, as one address. */
const callerAt = (/** @type {number} */ port) => async (/** @type {string} */ path, /** @type {any} */ o = {}) => {
  const res = await fetch(`http://127.0.0.1:${port}${path}`, {
    method: o.method ?? 'POST',
    headers: { 'cf-connecting-ip': '203.0.113.7', ...(o.body !== undefined && !o.raw ? { 'content-type': 'application/json' } : {}), ...(o.secret ? { authorization: `Bearer ${o.secret}` } : {}), ...(o.headers ?? {}) },
    body: o.body === undefined ? undefined : o.raw ? o.body : JSON.stringify(o.body),
  });
  const bytes = Buffer.from(await res.arrayBuffer());
  let json = null;
  try {
    json = JSON.parse(bytes.toString('utf8'));
  } catch {
    json = null;
  }
  return { status: res.status, json, bytes };
};

test('a batch is one transaction, and another handle on the file reads what the first wrote', async () => {
  const file = join(tmp(), 'a.sqlite');
  const a = openDatabase(file);
  a.raw.exec('CREATE TABLE t (id INTEGER PRIMARY KEY, v TEXT NOT NULL, flag INTEGER)');
  const ins = a.prepare('INSERT INTO t (id, v, flag) VALUES (?, ?, ?)');
  const out = await a.batch([ins.bind(1, 'one', true), ins.bind(2, 'two', false)]);
  assert.deepEqual(out.map((r) => r.meta.changes), [1, 1], 'a statement prepared once binds twice');
  await assert.rejects(a.batch([ins.bind(3, 'three', true), ins.bind(1, 'again', true)]), /UNIQUE/);
  const b = openDatabase(file);
  assert.deepEqual(plain((await b.prepare('SELECT id, v, flag FROM t ORDER BY id').all()).results), [{ id: 1, v: 'one', flag: 1 }, { id: 2, v: 'two', flag: 0 }], 'the batch that threw wrote nothing, and a boolean is 0 or 1');
  assert.equal(await b.prepare('SELECT v FROM t WHERE id = ?').bind(2).first('v'), 'two');
  assert.equal(await b.prepare('SELECT v FROM t WHERE id = ?').bind(9).first(), null);
  const moved = await a.prepare('UPDATE t SET v = ? WHERE id > ? RETURNING id').bind('x', 0).all();
  assert.equal(moved.results.length, 2);
  assert.equal(moved.meta.changes, 2, 'a write that answers rows still says what it changed');
  assert.equal((await a.prepare('DELETE FROM t WHERE id = ?').bind(99).run()).meta.changes, 0);
  assert.equal((await a.prepare('SELECT id FROM t').all()).meta.changes, 0, 'a read changed nothing, whatever the write before it did');
  a.close();
  b.close();
});

test('a write another process holds past the wait is answered as an overload', async () => {
  const file = join(tmp(), 'a.sqlite');
  const holder = openFile(file);
  holder.exec('CREATE TABLE t (id INTEGER PRIMARY KEY)');
  const b = openDatabase(file, { busyMs: 40 });
  holder.exec('BEGIN IMMEDIATE');
  await assert.rejects(b.prepare('INSERT INTO t (id) VALUES (?)').bind(1).run(), /overloaded/);
  await assert.rejects(b.batch([b.prepare('INSERT INTO t (id) VALUES (?)').bind(1)]), /overloaded/);
  assert.equal((await b.prepare('SELECT COUNT(*) AS n FROM t').first()).n, 0, 'a read is never held by a write');
  holder.exec('ROLLBACK');
  assert.equal((await b.prepare('INSERT INTO t (id) VALUES (?)').bind(1).run()).meta.changes, 1);
  holder.close();
  b.close();
});

test('every migration applies once, in order, beside the character tables', () => {
  const s = settingsOf({ ACCOUNT_DATA: tmp() });
  const names = readdirSync(MIGRATIONS).filter((f) => f.endsWith('.sql')).sort();
  assert.deepEqual(prepare(s), names);
  assert.deepEqual(prepare(s), [], 'a second run applies none');
  const raw = new DatabaseSync(s.database, { readOnly: true });
  assert.deepEqual(raw.prepare('SELECT name FROM d1_migrations ORDER BY id').all().map((r) => r.name), names);
  const tables = new Set(raw.prepare("SELECT name FROM sqlite_master WHERE type = 'table'").all().map((r) => r.name));
  for (const t of ['players', 'realm_characters', 'characters', 'character_items', 'character_stacks', 'character_parts']) assert.ok(tables.has(t), t);
  raw.close();
});

test('a migration that fails is named, leaves nothing of itself, and the ones before it stay', () => {
  const dir = tmp();
  writeFileSync(join(dir, '0001_a.sql'), 'CREATE TABLE a (id INTEGER PRIMARY KEY);');
  writeFileSync(join(dir, '0002_b.sql'), 'CREATE TABLE b (id INTEGER PRIMARY KEY); INSERT INTO nowhere VALUES (1);');
  const raw = openFile(join(dir, 'a.sqlite'));
  assert.throws(() => applyMigrations(raw, dir), /migration 0002_b.sql/);
  assert.equal(raw.isTransaction, false, 'no transaction is left open');
  assert.deepEqual(raw.prepare('SELECT name FROM d1_migrations').all().map((r) => r.name), ['0001_a.sql']);
  assert.deepEqual(raw.prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name IN ('a', 'b')").all().map((r) => r.name), ['a']);
  writeFileSync(join(dir, '0002_b.sql'), 'CREATE TABLE b (id INTEGER PRIMARY KEY);');
  assert.deepEqual(applyMigrations(raw, dir), ['0002_b.sql'], 'mended, it applies where the ledger left off');
  raw.close();
});

test('an object is a file under its key', async () => {
  const dir = tmp();
  const store = objectFolder(dir);
  await store.put('realm/p%3A1/r01/1-aa', 'first');
  await store.put('realm/p%3A1/r01/2-bb', new TextEncoder().encode('second'));
  await store.put('realm/p%3A1/r02/1-cc', new Uint8Array([1, 2, 3]).buffer);
  assert.equal(readFileSync(join(dir, 'realm', 'p%3A1', 'r01', '1-aa'), 'utf8'), 'first');
  const got = await store.get('realm/p%3A1/r01/2-bb');
  assert.equal(await got.text(), 'second');
  assert.equal(got.size, 6);
  assert.deepEqual([...new Uint8Array(await (await store.get('realm/p%3A1/r02/1-cc')).arrayBuffer())], [1, 2, 3]);
  assert.equal(await new Response(got.body).text(), 'second', 'its body is one a Response sends');
  assert.equal(await store.get('realm/p%3A1/r09/1-zz'), null);
  assert.deepEqual((await store.list({ prefix: 'realm/p%3A1/r01/' })).objects, [{ key: 'realm/p%3A1/r01/1-aa' }, { key: 'realm/p%3A1/r01/2-bb' }]);
  assert.equal((await store.list({ prefix: 'realm/p%3A1/r0' })).objects.length, 3);
  assert.deepEqual((await store.list({ prefix: 'poi/' })).objects, []);
  await store.put('realm/p%3A1/r01/1-aa', 'again');
  assert.equal(await (await store.get('realm/p%3A1/r01/1-aa')).text(), 'again');
  await store.delete('realm/p%3A1/r01/1-aa');
  await store.delete('realm/p%3A1/r01/1-aa');
  assert.equal(await store.get('realm/p%3A1/r01/1-aa'), null);
  await assert.rejects(store.put('realm/../../out', 'x'), /no file is kept/);
  await assert.rejects(store.get('/etc/passwd'), /no file is kept/);
});

test("the service's own config is read whole", () => {
  const toml = readFileSync(join(APP, 'server-account', 'wrangler.toml'), 'utf8');
  const vars = varsOf(toml);
  assert.equal(vars.ACCOUNT_VERSION, ACCOUNT_VERSION);
  const section = toml.slice(toml.indexOf('\n[vars]'));
  const named = [...section.matchAll(/^([A-Z][A-Z0-9_]*) = /gm)].map((m) => m[1]);
  assert.deepEqual(Object.keys(vars).sort(), [...new Set(named)].sort(), 'every name the table sets');
  assert.ok(vars.SHOP_FEATURED.split('\n').length > 3 && !vars.SHOP_FEATURED.includes('"'), 'a string over many lines');
  assert.deepEqual(varsOf('[vars]\nA = "x \\"y\\"" # note\nB = \'{"k":1}\'\nC = 5\n[other]\nD = "no"\n'), { A: 'x "y"', B: '{"k":1}', C: '5' });
});

test('the service answers over the web on the file, and a second process on it knows the first one\'s session', async () => {
  const s = settingsOf({ ACCOUNT_DATA: tmp() });
  prepare(s);
  const vars = await testVars();
  const one = await listen(hostEnv(s, { vars }), { port: 0 });
  const two = await listen(hostEnv(s, { vars }), { port: 0 });
  const call = callerAt(one.port);
  const health = await call('/v1/health', { method: 'GET' });
  assert.deepEqual([health.status, health.json?.v], [200, 'test1']);
  const guest = await call('/v1/auth/guest', { body: { ...ACCEPTED } });
  assert.equal(guest.status, 200);
  const secret = guest.json.secret;
  assert.equal((await call('/v1/auth/register', { secret, body: { handle: 'Hosty', password: 'a good long one', ...ACCEPTED } })).status, 200);
  const session = await callerAt(two.port)('/v1/auth/session', { secret, body: {} });
  assert.equal(session.status, 200, 'the second process reads the session the first wrote');
  // a realm character's first save, sent as a body the service reads itself, lands as a file and is read back
  const made = await call('/v1/realm/create', { secret, body: { name: 'Hosty' } });
  assert.equal(made.status, 200);
  const { id, lease } = made.json;
  const save = JSON.stringify(freshSave({ name: 'Hosty', characterId: id }));
  const put = await call(`/v1/realm/${id}/data`, { method: 'PUT', secret, raw: true, body: save, headers: { 'x-realm-lease': lease, 'x-realm-seq': '1' } });
  assert.equal(put.status, 200);
  const raw = new DatabaseSync(s.database, { readOnly: true });
  const row = raw.prepare('SELECT obj, seq FROM realm_characters WHERE id = ?').get(id);
  raw.close();
  assert.equal(row.seq, 1);
  assert.equal(readFileSync(join(s.objects, ...String(row.obj).split('/')), 'utf8'), save, 'the save is a file under the key its row names');
  const back = await callerAt(two.port)(`/v1/realm/${id}/data`, { method: 'GET', secret });
  assert.equal(back.status, 200);
  assert.equal(back.bytes.toString('utf8'), save);
  assert.ok(one.metrics(false).rows.some((r) => r.route === '/v1/auth/guest' && r.n === 1), 'each request is counted by its route');
  await one.stop();
  await two.stop();
});

test("the judge named by ACCOUNT_JUDGE_URL is the service's JUDGE: a question reaches it on its path with the judge's key, and no address binds none (mutants: the setting unread; the binding left out)", async () => {
  /** @type {{ path: string, key: string | undefined, question: unknown }[]} */
  const heard = [];
  const judge = createServer((request, response) => {
    let body = '';
    request.on('data', (chunk) => (body += chunk));
    request.on('end', () => {
      heard.push({ path: String(request.url), key: request.headers[JUDGE_KEY_HEADER], question: JSON.parse(body) });
      response.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify({ ok: true, region: 17 }));
    });
  });
  await new Promise((resolve) => judge.listen(0, '127.0.0.1', () => resolve(undefined)));
  try {
    const judgeUrl = `http://127.0.0.1:${/** @type {import('node:net').AddressInfo} */ (judge.address()).port}`;
    const vars = { ...(await testVars()), GS_JUDGE_KEY: 'judge-key' };
    const bound = settingsOf({ ACCOUNT_DATA: tmp(), ACCOUNT_JUDGE_URL: judgeUrl });
    assert.equal(bound.judge, judgeUrl);
    prepare(bound);
    const host = hostEnv(bound, { vars });
    host.db.close();
    assert.deepEqual(await askJudge(host.env, { kind: 'ground', x: 242, y: 133 }, 2000), { ok: true, region: 17 });
    assert.deepEqual(heard, [{ path: JUDGE_PATH, key: 'judge-key', question: { kind: 'ground', x: 242, y: 133 } }]);
    const unbound = settingsOf({ ACCOUNT_DATA: tmp() });
    prepare(unbound);
    const judgeless = hostEnv(unbound, { vars });
    judgeless.db.close();
    assert.equal(judgeless.env.JUDGE, undefined);
    assert.equal(judgeBound(judgeless.env), false, 'with no address the service asks no judge');
  } finally {
    await new Promise((resolve) => judge.close(() => resolve(undefined)));
  }
});

test("the service's own addresses take the browser's scheme from Caddy's header: the Patreon return is https behind it (mutants: the header unread; any word taken)", async () => {
  const s = settingsOf({ ACCOUNT_DATA: tmp() });
  prepare(s);
  const vars = { ...(await testVars()), PATREON_CLIENT_ID: 'patreon-client', PATREON_CLIENT_SECRET: 'patreon-secret' };
  const host = await listen(hostEnv(s, { vars }), { port: 0 });
  try {
    const call = callerAt(host.port);
    const guest = await call('/v1/auth/guest', { body: { ...ACCEPTED } });
    const secret = guest.json.secret;
    assert.equal((await call('/v1/auth/register', { secret, body: { handle: 'Patron', password: 'a good long one', ...ACCEPTED } })).status, 200);
    const patreonReturnFor = async (/** @type {Record<string, string>} */ headers) => {
      const account = await call('/v1/account', { method: 'GET', secret, headers });
      assert.equal(account.status, 200);
      return new URL(account.json.patreon.link).searchParams.get('redirect_uri');
    };
    const callbackAt = `127.0.0.1:${host.port}/v1/patreon/callback`;
    assert.equal(await patreonReturnFor({ 'x-forwarded-proto': 'https' }), `https://${callbackAt}`, 'behind Caddy');
    assert.equal(await patreonReturnFor({}), `http://${callbackAt}`, 'asked directly');
    assert.equal(await patreonReturnFor({ 'x-forwarded-proto': 'ftp' }), `http://${callbackAt}`, 'any other word is http');
  } finally {
    await host.stop();
  }
});

test('the supervisor runs its processes on one file, with one sign-in line, and fires a schedule', async () => {
  const dir = tmp();
  const vars = await testVars();
  writeFileSync(join(dir, 'config.toml'), `name = "t"\n[vars]\nACCOUNT_VERSION = "test1"\nALLOWED_ORIGIN = "*"\nADMIT_BURST = "2"\nADMIT_RATE = "0.001"\n`);
  writeFileSync(join(dir, 'secrets.env'), `IDENTITY_PRIVATE_KEY=${vars.IDENTITY_PRIVATE_KEY}\nDFO_NOT_THE_SERVICES=1\n`);
  const base = 21_000 + Math.floor(Math.random() * 20_000);
  const s = settingsOf({ ACCOUNT_DATA: join(dir, 'data'), ACCOUNT_PROCS: '2', ACCOUNT_PORT_BASE: String(base), ACCOUNT_CTL_PORT: String(base + 9), ACCOUNT_CRONS: 'off', ACCOUNT_CONFIG: join(dir, 'config.toml'), ACCOUNT_ENV_FILE: join(dir, 'secrets.env') });
  const run = await serve(s);
  try {
    const asAddress = (/** @type {number} */ port, /** @type {string} */ ip) => fetch(`http://127.0.0.1:${port}/v1/auth/guest`, { method: 'POST', headers: { 'content-type': 'application/json', 'cf-connecting-ip': ip }, body: JSON.stringify({ ...ACCEPTED }) });
    for (const port of [base + 1, base + 2]) assert.equal((await fetch(`http://127.0.0.1:${port}/v1/health`)).status, 200);
    // the line lets two in at once: the third address waits, whichever process it asks
    assert.equal((await asAddress(base + 1, '203.0.113.1')).status, 200);
    assert.equal((await asAddress(base + 2, '203.0.113.2')).status, 200);
    const third = await asAddress(base + 1, '203.0.113.3');
    assert.equal(third.status, 503);
    assert.equal((await third.json()).error, 'queue');
    const fired = await run.fire(CRON_MINUTE);
    assert.equal(fired.ok, true, fired.error);
    assert.ok(Array.isArray(fired.jobs) && fired.jobs.length > 0, 'the minute\'s jobs ran on one process');
  } finally {
    await run.stop();
  }
  assert.ok(!existsSync(`${s.database}-wal`) || readFileSync(`${s.database}-wal`).byteLength === 0, 'stopped, the log is folded into the one file');
});

test('the old runtime\'s data is taken over: the database whole, each object a file under its key', async () => {
  const state = tmp();
  const src = openFile(join(state, 'accounts.sqlite'));
  applyMigrations(src, MIGRATIONS);
  src.exec('CREATE TABLE _cf_METADATA (key INTEGER PRIMARY KEY, value BLOB)');
  src.prepare('INSERT INTO rate_limits (key, window_start, count) VALUES (?, ?, ?)').run('k', 1, 7);
  src.close();
  mkdirSync(join(state, 'blobs'));
  writeFileSync(join(state, 'blobs', 'b1'), 'a save');
  const index = new DatabaseSync(join(state, 'objects.sqlite'));
  index.exec('CREATE TABLE _mf_objects (key TEXT PRIMARY KEY, blob_id TEXT, version TEXT NOT NULL, size INTEGER NOT NULL, etag TEXT NOT NULL, uploaded INTEGER NOT NULL, checksums TEXT NOT NULL, http_metadata TEXT NOT NULL, custom_metadata TEXT NOT NULL)');
  const row = index.prepare("INSERT INTO _mf_objects VALUES (?, ?, 'v', ?, 'e', 0, '{}', '{}', '{}')");
  row.run('realm/p1/r01/1-aa', 'b1', 6);
  row.run('realm/p1/r02/1-bb', 'gone', 9);
  index.close();
  const data = join(tmp(), 'data');
  const counts = takeOver({ state, data });
  assert.deepEqual([counts.objects, counts.objectBytes, counts.missing], [1, 6, 1]);
  assert.equal(counts.migrations, readdirSync(MIGRATIONS).filter((f) => f.endsWith('.sql')).length);
  assert.equal(await (await objectFolder(join(data, 'objects')).get('realm/p1/r01/1-aa')).text(), 'a save');
  const s = settingsOf({ ACCOUNT_DATA: data });
  assert.deepEqual(prepare(s), [], 'the ledger came with it: nothing to apply');
  const raw = new DatabaseSync(s.database, { readOnly: true });
  assert.equal(raw.prepare('SELECT count FROM rate_limits WHERE key = ?').get('k').count, 7);
  assert.equal(raw.prepare("SELECT COUNT(*) AS n FROM sqlite_master WHERE name = '_cf_METADATA'").get().n, 0);
  raw.close();
  assert.throws(() => takeOver({ state, data }), /already there/);
  assert.ok(existsSync(join(state, 'accounts.sqlite')), 'the source is as it was');
});
