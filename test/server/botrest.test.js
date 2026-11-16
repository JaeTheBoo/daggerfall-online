import { test } from 'node:test';
import assert from 'node:assert/strict';

import { WAIT_MAX_MS, createRest, logPath, reasonHeader, routeKey } from '../../server-bot/src/botRest.js';

/** A clock that only moves when the rest door sleeps. */
function clock() {
  const c = { t: 1_000_000, slept: [] };
  c.now = () => c.t;
  c.sleep = async (ms) => {
    c.slept.push(ms);
    c.t += ms;
  };
  return c;
}

const res = (status, body, headers = {}) =>
  new Response(body === undefined ? '' : JSON.stringify(body), { status, headers: { 'content-type': 'application/json', ...headers } });

test('rest: route keys keep the channel, guild and webhook ids and fold every other', () => {
  assert.equal(routeKey('GET', '/channels/111111111111111111/messages/222222222222222222'), 'GET /channels/111111111111111111/messages/:id');
  assert.equal(routeKey('PUT', '/guilds/333333333333333333/members/444444444444444444/roles/555555555555555555'), 'PUT /guilds/333333333333333333/members/:id/roles/:id');
  assert.equal(routeKey('POST', '/webhooks/666666666666666666/secret-token-here'), 'POST /webhooks/666666666666666666/:token');
});

test('rest: a log line carries no id and no webhook token', () => {
  assert.equal(logPath('/webhooks/666666666666666666/secret-token-here/messages/@original'), '/webhooks/#/:token/messages/@original');
  assert.equal(logPath('/guilds/333333333333333333/bans/444444444444444444?x=1'), '/guilds/#/bans/#');
});

test('rest: every call carries the bot token, the User-Agent and a JSON body; the reason goes in the audit header', async () => {
  const seen = [];
  const rest = createRest({
    token: 'tok',
    fetchFn: async (url, init) => {
      seen.push({ url, init });
      return res(200, { ok: 1 });
    },
  });
  const r = await rest.put('/guilds/333333333333333333/bans/444444444444444444', { delete_message_seconds: 0 }, { reason: 'spam & scam' });
  assert.equal(r.ok, true);
  assert.equal(seen[0].init.headers.authorization, 'Bot tok');
  assert.match(seen[0].init.headers['user-agent'], /^DiscordBot \(https:\/\/[^,]+, \d+\)$/);
  assert.equal(seen[0].init.headers['x-audit-log-reason'], 'spam%20%26%20scam');
  assert.equal(seen[0].init.body, '{"delete_message_seconds":0}');
  assert.equal(reasonHeader('x'.repeat(600)).length, 512);
});

test('rest: no token answers down without calling Discord', async () => {
  let called = false;
  const rest = createRest({ token: '', fetchFn: async () => ((called = true), res(200, {})) });
  const r = await rest.get('/users/@me');
  assert.equal(r.ok, false);
  assert.equal(r.down, true);
  assert.equal(called, false);
});

test('rest: a short 429 is waited out once and retried', async () => {
  const c = clock();
  let n = 0;
  const rest = createRest({
    token: 'tok',
    now: c.now,
    sleep: c.sleep,
    fetchFn: async () => (++n === 1 ? res(429, { retry_after: 1.5, global: false }) : res(200, { ok: 1 })),
  });
  const r = await rest.get('/channels/111111111111111111');
  assert.equal(r.ok, true);
  assert.equal(n, 2);
  assert.deepEqual(c.slept, [1500]);
});

test('rest: a long 429 comes back as down with the wait, and the route waits before its next call', async () => {
  const c = clock();
  let n = 0;
  const rest = createRest({
    token: 'tok',
    now: c.now,
    sleep: c.sleep,
    fetchFn: async () => (++n, res(429, { retry_after: 30 })),
  });
  const r = await rest.get('/channels/111111111111111111');
  assert.equal(r.ok, false);
  assert.equal(r.down, true);
  assert.equal(r.retryAfterMs, 30_000);
  const again = await rest.get('/channels/111111111111111111');
  assert.equal(again.ok, false);
  assert.equal(n, 1, 'the route is not asked again while it is limited');
});

test('rest: a global 429 holds every route', async () => {
  const c = clock();
  let n = 0;
  const rest = createRest({
    token: 'tok',
    now: c.now,
    sleep: c.sleep,
    fetchFn: async () => (++n, res(429, { retry_after: WAIT_MAX_MS / 1000 + 10, global: true })),
  });
  await rest.get('/channels/1111111111111111111');
  const other = await rest.get('/guilds/2222222222222222222');
  assert.equal(other.ok, false);
  assert.equal(n, 1);
});

test('rest: an empty bucket waits for its reset before calling', async () => {
  const c = clock();
  let n = 0;
  const rest = createRest({
    token: 'tok',
    now: c.now,
    sleep: c.sleep,
    fetchFn: async () => (++n, res(200, {}, { 'x-ratelimit-bucket': 'abc', 'x-ratelimit-remaining': '0', 'x-ratelimit-reset-after': '2' })),
  });
  await rest.get('/channels/111111111111111111/messages');
  await rest.get('/channels/111111111111111111/messages');
  assert.equal(n, 2);
  assert.deepEqual(c.slept, [2000]);
});

test('rest: one bucket id over two channels is counted for each apart - an empty one holds only its own channel', async () => {
  const c = clock();
  const rest = createRest({
    token: 'tok',
    now: c.now,
    sleep: c.sleep,
    fetchFn: async (url) => res(200, {}, { 'x-ratelimit-bucket': 'shared', 'x-ratelimit-remaining': url.includes('111111111111111111') ? '0' : '4', 'x-ratelimit-reset-after': '2' }),
  });
  await rest.get('/channels/111111111111111111/messages');
  await rest.get('/channels/222222222222222222/messages');
  assert.deepEqual(c.slept, [], 'the other channel does not wait for the empty one');
  await rest.get('/channels/111111111111111111/messages');
  assert.deepEqual(c.slept, [2000], 'the empty one waits');
});

test('rest: a refusal says Discord\'s code; an unreachable Discord is down; neither throws or logs the token', async () => {
  const lines = [];
  const refused = createRest({ token: 'secret-tok', log: (l) => lines.push(l), fetchFn: async () => res(403, { code: 50013, message: 'Missing Permissions' }) });
  const r = await refused.del('/guilds/333333333333333333/members/444444444444444444');
  assert.deepEqual([r.ok, r.status, r.code, r.down], [false, 403, 50013, false]);
  const gone = createRest({ token: 'secret-tok', log: (l) => lines.push(l), fetchFn: async () => { throw new Error('ECONNRESET secret-tok'); } });
  const g = await gone.get('/users/@me');
  assert.deepEqual([g.ok, g.down], [false, true]);
  assert.ok(lines.length >= 2);
  for (const l of lines) assert.doesNotMatch(l, /secret-tok/);
});
