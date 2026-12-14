// The account service across processes (infra/accounts): the configs a store and its worker processes run, the
// supervisor's cron clock and settings, and the hop that asks a lost read again. Each config is checked as data;
// test/server/accountprocsboot.test.js boots the real thing where server/'s workerd is installed.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  planOf, storePorts, storeConfig, workerConfig, soloConfig, hostPort, cronFires, parseEnvFile,
  CTL_KEY_VAR, STORE_CAPNP_HOST, D1_OBJECT, R2_OBJECT, FORWARDED_PROTO_HEADER,
} from '../../infra/accounts/layout.mjs';
import { settingsOf, envsOf, mergeMetrics, quantileMs, jobsLine, withSettingsDoor, SETTINGS_DOOR_SERVICE, withJudge, JUDGE_SERVICE } from '../../infra/accounts/run.mjs';
import hop, { readsOnly } from '../../infra/accounts/storeHop.js';

const SECRET_VALUE = 'never-in-a-config-0123456789';
const SRC = { entry: '//entry', bundle: '//bundle', storeHop: '//hop', d1: '//d1', r2: '//r2', shared: '//shared', zod: '//zod' };

/** What wrangler reads from a config shaped like server-account/wrangler.toml. */
function plan(secrets = ['IDENTITY_PRIVATE_KEY']) {
  const options = {
    compatibilityDate: '2026-09-01',
    compatibilityFlags: ['nodejs_compat'],
    bindings: { ACCOUNT_VERSION: 'acct1', LIMITS: { a: 1 }, IDENTITY_PRIVATE_KEY: 'a var a secret also sets' },
    d1Databases: { DB: { id: 'db-id' } },
    r2Buckets: { SAVES: { id: 'daggerfall-saves' } },
    durableObjects: { ADMIT: { className: 'AdmitGate' } },
    serviceBindings: { RELAY: 'daggerfall-online' },
    analyticsEngineDatasets: { METRICS: { dataset: 'x' } },
  };
  const config = { name: 'daggerfall-accounts', triggers: { crons: ['* * * * *', '41 * * * *'] }, migrations: [{ new_sqlite_classes: ['AdmitGate'] }] };
  return planOf(options, config, secrets);
}

const byName = (/** @type {any[]} */ list, /** @type {string} */ name) => list.find((x) => x.name === name);

test('the plan carries what wrangler binds: storage, objects, services, crons, and the secrets by name alone', () => {
  const p = plan();
  assert.deepEqual(p.d1, { DB: 'db-id' });
  assert.deepEqual(p.r2, { SAVES: 'daggerfall-saves' });
  assert.deepEqual(p.objects, { ADMIT: { className: 'AdmitGate', sql: true } });
  assert.deepEqual(p.services, { RELAY: 'daggerfall-online' });
  assert.deepEqual(p.crons, ['* * * * *', '41 * * * *']);
  assert.deepEqual(p.secrets, ['IDENTITY_PRIVATE_KEY']);
  assert.deepEqual(storePorts(p, 9000), { d1: { DB: 9000 }, r2: { SAVES: 9001 }, objects: 9002 });
});

test('the store owns the files at miniflare\'s own paths, on 127.0.0.1, and is handed no secret', () => {
  const cfg = storeConfig(plan(), { state: 'C:\\beta\\state\\', storePort: 9000 }, SRC);
  assert.deepEqual(cfg.sockets.map((s) => [s.name, s.address, s.http.capnpConnectHost]), [
    ['d1-DB', '127.0.0.1:9000', STORE_CAPNP_HOST],
    ['r2-SAVES', '127.0.0.1:9001', STORE_CAPNP_HOST],
    ['objects', '127.0.0.1:9002', STORE_CAPNP_HOST],
  ]);
  assert.equal(byName(cfg.services, 'd1-disk').disk.path, 'C:/beta/state/v3/d1');
  assert.equal(byName(cfg.services, 'r2-disk').disk.path, 'C:/beta/state/v3/r2');
  assert.equal(byName(cfg.services, 'do-disk').disk.path, 'C:/beta/state/v3/do');
  assert.deepEqual(byName(cfg.services, 'd1-object').worker.durableObjectNamespaces, [{ className: D1_OBJECT.className, uniqueKey: D1_OBJECT.uniqueKey }]);
  assert.deepEqual(byName(cfg.services, 'r2-object').worker.durableObjectNamespaces, [{ className: R2_OBJECT.className, uniqueKey: R2_OBJECT.uniqueKey }]);
  const entry = byName(cfg.services, 'd1-entry-DB').worker.bindings;
  assert.equal(byName(entry, 'MINIFLARE_NAMESPACE').text, 'db-id');
  assert.equal(byName(entry, 'DFO_HOP').text, 'object');
  const objects = byName(cfg.services, 'objects').worker;
  assert.deepEqual(objects.durableObjectNamespaces, [{ className: 'AdmitGate', uniqueKey: 'daggerfall-accounts-AdmitGate', enableSql: true }]);
  assert.equal(byName(objects.bindings, 'DFO_ROLE').text, 'objects');
  const text = JSON.stringify(cfg);
  assert.ok(!text.includes('fromEnvironment'), 'the store reads nothing from its environment');
  assert.ok(!text.includes('IDENTITY_PRIVATE_KEY'), 'a var a secret also sets is left out where the secret is absent');
});

test('a worker reads each secret from its environment, reaches the store through its hop, and the relay where told', () => {
  const cfg = workerConfig(plan(), { storePort: 9000, services: { 'daggerfall-online': 'http://127.0.0.1:9499' } }, SRC);
  const worker = byName(cfg.services, 'accounts').worker;
  const b = worker.bindings;
  assert.deepEqual(byName(b, 'IDENTITY_PRIVATE_KEY'), { name: 'IDENTITY_PRIVATE_KEY', fromEnvironment: 'IDENTITY_PRIVATE_KEY' });
  assert.equal(b.filter((x) => x.name === 'IDENTITY_PRIVATE_KEY').length, 1, 'the secret wins over the var of its name');
  assert.deepEqual(byName(b, CTL_KEY_VAR), { name: CTL_KEY_VAR, fromEnvironment: CTL_KEY_VAR });
  assert.equal(byName(b, 'LIMITS').json, '{"a":1}');
  assert.equal(byName(b, 'DB').wrapped.innerBindings[0].service.name, 'd1-hop-DB');
  assert.equal(byName(b, 'SAVES').r2Bucket.name, 'r2-SAVES');
  assert.equal(byName(b, 'DFO_OBJECTS').service.name, 'objects');
  assert.equal(byName(b, 'RELAY').service.name, 'svc-daggerfall-online');
  assert.equal(byName(b, 'DFO_ROLE').text, 'worker');
  const hopBindings = byName(cfg.services, 'd1-hop-DB').worker.bindings;
  assert.equal(byName(hopBindings, 'DFO_HOP').text, 'store');
  assert.equal(byName(hopBindings, 'STORE').service.name, 'd1-DB');
  assert.deepEqual(byName(cfg.services, 'd1-DB').external, { address: '127.0.0.1:9000', http: { capnpConnectHost: STORE_CAPNP_HOST } });
  assert.deepEqual(byName(cfg.services, 'objects').external.address, '127.0.0.1:9002');
  assert.deepEqual(byName(cfg.services, 'svc-daggerfall-online').external.address, '127.0.0.1:9499');
  assert.deepEqual(cfg.sockets.map((s) => s.name), ['http', 'ctl']);
  assert.ok(cfg.sockets.every((s) => s.address.startsWith('127.0.0.1:')));
  assert.equal(cfg.sockets[0].service.props, undefined, 'the public socket carries no control props');
  assert.deepEqual(JSON.parse(cfg.sockets[1].service.props.json), { ctl: true });
  assert.throws(() => workerConfig(plan(), { services: {} }, SRC), /no address/);
});

test('one process binds the store\'s services directly, as wrangler dev does', () => {
  const cfg = soloConfig(plan(), { state: '/s', services: { 'daggerfall-online': 'http://127.0.0.1:8788' } }, SRC);
  const worker = byName(cfg.services, 'accounts').worker;
  assert.equal(byName(worker.bindings, 'DB').wrapped.innerBindings[0].service.name, 'd1-entry-DB');
  assert.deepEqual(byName(worker.bindings, 'ADMIT').durableObjectNamespace, { className: 'AdmitGate' });
  assert.deepEqual(worker.durableObjectStorage, { localDisk: 'do-disk' });
  assert.equal(byName(cfg.services, 'do-disk').disk.path, '/s/v3/do');
  assert.equal(byName(cfg.services, 'objects'), undefined);
});

test("the public socket takes the browser's scheme from the header Caddy sets, in every layout (mutant: the header dropped)", () => {
  const services = { 'daggerfall-online': 'http://127.0.0.1:8788' };
  const layouts = { workers: workerConfig(plan(), { services }, SRC), solo: soloConfig(plan(), { state: '/s', services }, SRC) };
  for (const [layout, config] of Object.entries(layouts)) {
    const publicSocket = byName(config.sockets, 'http');
    assert.equal(publicSocket.http.forwardedProtoHeader, FORWARDED_PROTO_HEADER, `${layout}: the public socket`);
  }
  assert.equal(FORWARDED_PROTO_HEADER.toLowerCase(), 'x-forwarded-proto', "the header Caddy's reverse_proxy sets");
});

test("the box's settings door is bound as SETTINGS_DOOR only where the box names it, and reached at its own address", () => {
  assert.deepEqual(withSettingsDoor(plan(), null).services, { RELAY: 'daggerfall-online' }, 'none unless named');
  const door = withSettingsDoor(plan(), 'http://127.0.0.1:8792');
  assert.deepEqual(door.services, { RELAY: 'daggerfall-online', SETTINGS_DOOR: SETTINGS_DOOR_SERVICE });
  const cfg = workerConfig(door, { storePort: 9000, services: { 'daggerfall-online': 'http://127.0.0.1:8400', [SETTINGS_DOOR_SERVICE]: 'http://127.0.0.1:8792' } }, SRC);
  assert.equal(byName(byName(cfg.services, 'accounts').worker.bindings, 'SETTINGS_DOOR').service.name, `svc-${SETTINGS_DOOR_SERVICE}`);
  assert.equal(byName(cfg.services, `svc-${SETTINGS_DOOR_SERVICE}`).external.address, '127.0.0.1:8792');
  assert.equal(settingsOf({ ACCOUNT_SETTINGS_DOOR_URL: 'http://127.0.0.1:8792' }).settingsDoor, 'http://127.0.0.1:8792');
  assert.equal(settingsOf({}).settingsDoor, null);
  assert.throws(() => withSettingsDoor(plan(), 'https://door.example'), /only http/);
});

test("the game server's judge is bound as JUDGE only where the box names it, beside the settings door, at its own address", () => {
  assert.deepEqual(withJudge(plan(), null).services, { RELAY: 'daggerfall-online' }, 'none unless named');
  const bound = withJudge(withSettingsDoor(plan(), 'http://127.0.0.1:8792'), 'http://127.0.0.1:8791');
  assert.deepEqual(bound.services, { RELAY: 'daggerfall-online', SETTINGS_DOOR: SETTINGS_DOOR_SERVICE, JUDGE: JUDGE_SERVICE });
  const addresses = { 'daggerfall-online': 'http://127.0.0.1:8400', [SETTINGS_DOOR_SERVICE]: 'http://127.0.0.1:8792', [JUDGE_SERVICE]: 'http://127.0.0.1:8791' };
  const cfg = workerConfig(bound, { storePort: 9000, services: addresses }, SRC);
  assert.equal(byName(byName(cfg.services, 'accounts').worker.bindings, 'JUDGE').service.name, `svc-${JUDGE_SERVICE}`);
  assert.equal(byName(cfg.services, `svc-${JUDGE_SERVICE}`).external.address, '127.0.0.1:8791');
  assert.equal(settingsOf({ ACCOUNT_JUDGE_URL: 'http://127.0.0.1:8791' }).judge, 'http://127.0.0.1:8791');
  assert.equal(settingsOf({}).judge, null);
  assert.throws(() => withJudge(plan(), 'https://judge.example'), /only http/);
});

test('a service binding is reached over plain http on the box', () => {
  assert.equal(hostPort('http://127.0.0.1:8788'), '127.0.0.1:8788');
  assert.equal(hostPort('http://localhost'), 'localhost:80');
  assert.throws(() => hostPort('https://beta-relay.example'), /only http/);
});

test('the cron clock fires as Cloudflare\'s triggers do, in UTC', () => {
  const at = (/** @type {string} */ iso) => new Date(iso);
  assert.ok(cronFires('* * * * *', at('2026-11-03T10:17:00Z')));
  assert.ok(cronFires('41 * * * *', at('2026-11-03T10:41:00Z')));
  assert.ok(!cronFires('41 * * * *', at('2026-11-03T10:40:00Z')));
  assert.ok(cronFires('*/15 * * * *', at('2026-11-03T10:45:00Z')));
  assert.ok(!cronFires('*/15 * * * *', at('2026-11-03T10:50:00Z')));
  assert.ok(cronFires('0 9-17/4 * * *', at('2026-11-03T13:00:00Z')));
  assert.ok(!cronFires('0 9-17/4 * * *', at('2026-11-03T15:00:00Z')));
  assert.ok(cronFires('0 0 * * 7', at('2026-11-01T00:00:00Z')), 'Sunday is 0 or 7');
  assert.ok(cronFires('0 0 * * 1,3', at('2026-11-04T00:00:00Z')));
  assert.ok(cronFires('0 0 1 * 1', at('2026-11-02T00:00:00Z')), 'both day fields set: either may match');
  assert.ok(!cronFires('0 0 1 * *', at('2026-11-02T00:00:00Z')));
  assert.throws(() => cronFires('* * * *', new Date()), /five fields/);
  assert.throws(() => cronFires('0 0 * * MON', new Date()), /not one this box runs/);
  assert.throws(() => cronFires('61 * * * *', new Date()), /out of range/);
});

test('the env file gives names and values; comments, blanks and one pair of quotes are dropped', () => {
  const env = parseEnvFile('# keys\r\nA=1\r\n\r\nexport B = "two words"\nC=\'x=y\'\nnot a line\n');
  assert.deepEqual(env, { A: '1', B: 'two words', C: 'x=y' });
});

test('the settings refuse a count or layout the box cannot run', () => {
  const s = settingsOf({ ACCOUNT_PROCS: '4', ACCOUNT_MIGRATE: 'on', ACCOUNT_CRONS: 'off' });
  assert.equal(s.procs, 4);
  assert.equal(s.layout, 'store');
  assert.equal(s.migrate, true);
  assert.equal(s.crons, false);
  assert.equal(s.relay, 'http://127.0.0.1:8788');
  assert.equal(settingsOf({}).migrate, false);
  assert.throws(() => settingsOf({ ACCOUNT_PROCS: '0' }), /1 to 256/);
  assert.throws(() => settingsOf({ ACCOUNT_LAYOUT: 'solo', ACCOUNT_PROCS: '2' }), /one process/);
  assert.throws(() => settingsOf({ ACCOUNT_LAYOUT: 'many' }), /store or solo/);
});

test('the secrets and the control key reach the worker processes alone', () => {
  const envs = envsOf({ PATH: '/bin', HOME: '/h', IDENTITY_PRIVATE_KEY: 'from-the-shell', OTHER: 'x' }, { IDENTITY_PRIVATE_KEY: SECRET_VALUE }, 'k'.repeat(64));
  assert.deepEqual(envs.store, { PATH: '/bin', HOME: '/h' });
  assert.deepEqual(envs.worker, { PATH: '/bin', HOME: '/h', IDENTITY_PRIVATE_KEY: SECRET_VALUE, [CTL_KEY_VAR]: 'k'.repeat(64) });
});

test('the workers\' metrics sum by route, and a quantile is the top of its bucket', () => {
  const row = (/** @type {number} */ n, /** @type {number[]} */ hist) => ({ route: '/v1/heartbeat', status: '200', n, wallMs: n * 2, wallMax: n, d1Ms: n, statements: n * 5, rowsRead: 0, rowsWritten: 0, hist });
  const [m] = mergeMetrics([{ rows: [row(10, [0, 5, 5, 0])] }, { rows: [row(10, [0, 0, 9, 1])] }, null]);
  assert.equal(m.n, 20);
  assert.equal(m.statements, 100);
  assert.deepEqual(m.hist, [0, 5, 14, 1]);
  assert.equal(quantileMs(m, 0.5), 4);
  assert.equal(quantileMs(m, 1), 8);
  assert.equal(jobsLine([{ name: 'a', ok: true }, { name: 'b', ok: false }]), ' (2 jobs, failed: b)');
  assert.equal(jobsLine(undefined), '');
});

test('a D1 request is asked twice only when every statement in it reads', () => {
  const body = (/** @type {any} */ q) => new TextEncoder().encode(JSON.stringify(q)).buffer;
  assert.ok(readsOnly(body({ sql: 'SELECT 1', params: [] })));
  assert.ok(readsOnly(body([{ sql: '  select * from players' }, { sql: 'WITH x AS (SELECT 1) SELECT * FROM x' }])));
  assert.ok(!readsOnly(body({ sql: 'INSERT INTO t VALUES (1)' })));
  assert.ok(!readsOnly(body({ sql: 'WITH x AS (SELECT 1) INSERT INTO t SELECT * FROM x' })));
  assert.ok(!readsOnly(body([{ sql: 'SELECT 1' }, { sql: 'UPDATE t SET a = 1' }])));
  assert.ok(!readsOnly(body([])));
  assert.ok(!readsOnly(new TextEncoder().encode('not json').buffer));
  assert.ok(!readsOnly(null));
});

test('the hop asks a lost read once more and never a lost write', async () => {
  const store = (/** @type {number} */ fails) => {
    const seen = [];
    return {
      seen,
      fetch: async (/** @type {string} */ url, /** @type {any} */ init) => {
        seen.push(new TextDecoder().decode(init.body));
        if (seen.length <= fails) throw new Error('Network connection lost.');
        return new Response('ok');
      },
    };
  };
  const ask = (/** @type {any} */ STORE, /** @type {string} */ sql) =>
    hop.fetch(new Request('http://d1/query', { method: 'POST', body: JSON.stringify({ sql, params: [] }) }), { DFO_HOP: 'store', STORE });
  const warn = console.warn;
  console.warn = () => {};
  try {
    const read = store(1);
    assert.equal(await (await ask(read, 'SELECT 1')).text(), 'ok');
    assert.equal(read.seen.length, 2);
    const twice = store(2);
    await assert.rejects(ask(twice, 'SELECT 1'), /connection lost/);
    assert.equal(twice.seen.length, 2, 'asked again once, not more');
    const write = store(1);
    await assert.rejects(ask(write, 'INSERT INTO t VALUES (1)'), /connection lost/);
    assert.equal(write.seen.length, 1);
  } finally {
    console.warn = warn;
  }
});

test('in the store, the hop sends every request to the one object its binding names', async () => {
  let got = null;
  const ns = {
    idFromName: (/** @type {string} */ name) => ({ name }),
    get: (/** @type {any} */ id) => ({ fetch: async (/** @type {Request} */ req, /** @type {any} */ init) => ((got = { id, path: new URL(req.url).pathname, init }), new Response('ok')) }),
  };
  await hop.fetch(new Request('http://d1/query'), { DFO_HOP: 'object', MINIFLARE_NAMESPACE: 'db-id', MINIFLARE_OBJECT: ns });
  assert.deepEqual(got, { id: { name: 'db-id' }, path: '/query', init: { cf: { miniflare: { name: 'db-id' } } } });
});
