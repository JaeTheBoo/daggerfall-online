// The account service held for maintenance (service.js maintaining): with MAINTENANCE = "1" it answers its health,
// saying so, and its public key, and refuses every other call, so nothing is written while its database is restored.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import worker from '../../server-account/src/index.js';
import { accountRefusalText } from '../../src/net/accountClient.js';
import { ACCEPTED } from '../../src/net/legalLaw.js';
import { d1 } from '../accountDb.mjs';

const src = (p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8');

test('MAINTENANCE: held, the service answers its health (saying so) and its public key, and refuses every other call 503 `maintenance`, a word the client can say, writing nothing; unheld, nothing of it shows; and no config the repository deploys ever throws it (mutants: the switch lets all through; health never says held; the switch never thrown)', async () => {
  const ask = async (env, path, init = {}) => {
    const res = await worker.fetch(new Request(`https://accounts.invalid${path}`, init), env);
    return { status: res.status, body: await res.json().catch(() => null) };
  };
  const db = d1();
  const rows = () => db._raw.prepare('SELECT (SELECT COUNT(*) FROM players) + (SELECT COUNT(*) FROM sessions) + (SELECT COUNT(*) FROM rate_limits) AS n').get().n;
  const held = { DB: db, ACCOUNT_VERSION: 'test1', IDENTITY_PUBLIC_KEY: 'a-public-key', MAINTENANCE: '1' };
  assert.deepEqual(await ask(held, '/v1/health'), { status: 200, body: { ok: true, v: 'test1', maintenance: true } });
  assert.equal((await ask(held, '/v1/pubkey')).status, 200);
  const before = rows();
  for (const [path, init] of [['/v1/auth/guest', { method: 'POST', body: JSON.stringify(ACCEPTED) }], ['/v1/realm', { headers: { authorization: 'Bearer x'.padEnd(40, 'x') } }], ['/v1/realm/customs', { method: 'POST', headers: { 'content-type': 'application/json' }, body: '{}' }], ['/v1/nowhere', {}]]) {
    assert.deepEqual(await ask(held, path, init), { status: 503, body: { error: 'maintenance' } }, path);
  }
  assert.equal(rows(), before, 'a held service wrote a row');
  const open = { ...held, MAINTENANCE: undefined };
  assert.deepEqual(await ask(open, '/v1/health'), { status: 200, body: { ok: true, v: 'test1' } });
  assert.equal((await ask(open, '/v1/auth/guest', { method: 'POST', body: JSON.stringify(ACCEPTED) })).status, 200);
  assert.equal(accountRefusalText('maintenance'), 'The account service is under maintenance for a minute. Try again shortly.');
  assert.doesNotMatch(src('server-account/wrangler.toml'), /MAINTENANCE/, 'the switch is a deploy\'s alone, never the config\'s');
});
