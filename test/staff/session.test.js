// The staff page reads the session and the service's address, and signs a read, exactly as the game's page does:
// each of its three small reads is held here to the game's own function.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { SESSION_KEY, SERVICE_KEY, DEFAULT_ACCOUNT_SERVICE, sessionOf, serviceOf, localServiceOf, isLocalHost, ask } from '../../staff/app/session.js';
import * as game from '../../src/net/accountClient.js';

const store = (held) => ({ getItem: (k) => held[k] ?? null });
const broken = { getItem() { throw new Error('no storage here'); } };

test('the keys and the default are the game\'s own', () => {
  assert.equal(SESSION_KEY, game.SESSION_KEY);
  assert.equal(SERVICE_KEY, game.SERVICE_KEY);
  assert.equal(DEFAULT_ACCOUNT_SERVICE, game.DEFAULT_ACCOUNT_SERVICE);
});

test('the session is read as the game reads it, whatever the storage holds', () => {
  const cases = [
    {},
    { [SESSION_KEY]: '' },
    { [SESSION_KEY]: 'not json' },
    { [SESSION_KEY]: JSON.stringify({ id: 'a1', name: 'Mac' }) },
    { [SESSION_KEY]: JSON.stringify({ id: 'a1', secret: '' }) },
    { [SESSION_KEY]: JSON.stringify({ id: 'a1', secret: 42 }) },
    { [SESSION_KEY]: JSON.stringify({ id: 'a1', name: 'Mac', kind: 'account', sessionId: 's1', secret: 'sek', glyphs: ['dev'] }) },
    { [SESSION_KEY]: 'null' },
  ];
  for (const held of cases) assert.deepEqual(sessionOf(store(held)), game.storedSession(store(held)), JSON.stringify(held));
  assert.equal(sessionOf(broken), null);
  assert.equal(sessionOf(null), null);
  assert.equal(sessionOf(store(cases[6])).secret, 'sek');
});

test('the service\'s address is found as the game finds it', () => {
  const cases = [{}, { [SERVICE_KEY]: 'https://beta-accounts.daggerfalljs.dev' }, { [SERVICE_KEY]: 'http://plain.example' }, { [SERVICE_KEY]: 'https://two words' }, { [SERVICE_KEY]: '' }];
  for (const held of cases) assert.equal(serviceOf(store(held)), game.serviceBase(store(held)), JSON.stringify(held));
  assert.equal(serviceOf(store(cases[1])), 'https://beta-accounts.daggerfalljs.dev');
  assert.equal(serviceOf(broken), game.serviceBase(broken));
});

test('a read is signed as the game signs one: a GET with the secret in the Authorization header and nowhere else', async () => {
  const seen = [];
  const fake = (label) => async (url, init) => {
    seen.push({ label, url, method: init.method, headers: { ...init.headers }, body: init.body });
    return { ok: true, status: 200, headers: { get: () => null }, json: async () => ({ ok: true, on: true }) };
  };
  const path = '/v1/metrics/events?from=1&to=2&limit=500';
  const mine = await ask({ fetch: fake('page'), base: 'https://svc.example', secret: 'sek' }, path);
  const theirs = await game.call({ fetch: fake('game'), base: 'https://svc.example', secret: 'sek' }, path);
  assert.equal(seen.length, 2);
  const [a, b] = seen;
  assert.equal(a.url, b.url);
  assert.equal(a.url, `https://svc.example${path}`);
  assert.equal(a.method, 'GET');
  assert.equal(a.method, b.method);
  assert.equal(a.headers.authorization, 'Bearer sek');
  assert.equal(a.headers.authorization, b.headers.authorization);
  assert.equal(a.headers.accept, b.headers.accept);
  assert.equal(a.body, undefined);
  assert.ok(!a.url.includes('sek'), 'the secret is never in the address');
  assert.deepEqual(mine.data, theirs.data);
  assert.equal(mine.ok, true);
  const bare = [];
  await ask({ fetch: async (url, init) => { bare.push(init.headers); return { ok: false, status: 401, json: async () => ({ error: 'auth' }) }; }, base: 'https://svc.example' }, '/v1/metrics/now');
  assert.ok(!('authorization' in bare[0]), 'no session, no header');
});

test('a refusal, a body that is no JSON and a request that could not be made each answer in one shape', async () => {
  const answer = (status, body) => async () => ({ ok: status < 400, status, json: async () => { if (body === undefined) throw new Error('no json'); return body; } });
  const io = (fetch) => ({ fetch, base: 'https://svc.example', secret: 's' });
  assert.deepEqual(await ask(io(answer(403, { error: 'staff-admin' })), '/v1/metrics/now'), { ok: false, error: 'staff-admin', status: 403 });
  assert.deepEqual(await ask(io(answer(401, { error: 'auth' })), '/v1/metrics/now'), { ok: false, error: 'auth', status: 401 });
  assert.deepEqual(await ask(io(answer(502, undefined)), '/v1/metrics/now'), { ok: false, error: 'server', status: 502 });
  assert.deepEqual(await ask(io(answer(200, undefined)), '/v1/metrics/now'), { ok: false, error: 'offline', status: 200 });
  assert.deepEqual(await ask(io(async () => { throw new TypeError('failed to fetch'); }), '/v1/metrics/now'), { ok: false, error: 'offline' });
});

test('a service named in the address is honoured only on a local page, and only when it is local too', () => {
  const at = (hostname, search) => ({ hostname, search });
  assert.ok(isLocalHost('localhost') && isLocalHost('127.0.0.1') && isLocalHost('[::1]'));
  assert.ok(!isLocalHost('www.daggerfallonline.com') && !isLocalHost('localhost.evil.example'));
  assert.equal(localServiceOf(at('localhost', '?service=http://127.0.0.1:8787')), 'http://127.0.0.1:8787');
  assert.equal(localServiceOf(at('localhost', '?service=http://localhost:8787/v1/')), 'http://localhost:8787');
  assert.equal(localServiceOf(at('localhost', '?service=https://evil.example')), null);
  assert.equal(localServiceOf(at('localhost', '?mock=1')), null);
  assert.equal(localServiceOf(at('www.daggerfallonline.com', '?service=http://127.0.0.1:8787')), null);
  assert.equal(localServiceOf(at('beta.daggerfalljs.dev', '?service=https://evil.example')), null);
});
