// The account service booted as the box runs it (infra/accounts/run.mjs): a store and two worker processes under
// production workerd, on a fresh state. It needs server/'s own install of wrangler and workerd, and skips without it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { settingsOf, serve, ctl } from '../../infra/accounts/run.mjs';
import { ACCEPTED } from '../../src/net/legalLaw.js';

const SERVER = new URL('../../server/node_modules/', import.meta.url);
const installed = existsSync(new URL('workerd/', SERVER)) && existsSync(new URL('wrangler/', SERVER));

test('a store and two workers answer, keep the control socket apart, and a crashed worker runs again', { skip: !installed && 'server/ has no workerd installed', timeout: 120_000 }, async () => {
  const dir = mkdtempSync(join(tmpdir(), 'dfo-acct-'));
  const base = Number(process.env.ACCOUNT_PORT_BASE) || 21_000 + (process.pid % 900) * 10;
  const s = settingsOf({ ACCOUNT_PROCS: '2', ACCOUNT_STATE: join(dir, 's'), ACCOUNT_RUN_DIR: join(dir, 'r'), ACCOUNT_PORT_BASE: String(base), ACCOUNT_CTL_BASE: String(base + 3), ACCOUNT_STORE_PORT: String(base + 6), ACCOUNT_CRONS: 'off' });
  const run = await serve(s);
  try {
    for (const w of run.workers) {
      const res = await fetch(`http://127.0.0.1:${w.port}/v1/health`);
      assert.equal(res.status, 200);
      assert.equal((await res.json()).ok, true);
    }
    const [w1, w2] = run.workers;
    assert.deepEqual((await ctl(w1.ctlPort, run.key, '/ping')).body, { ok: true, role: 'worker' });
    assert.equal((await ctl(w1.ctlPort, 'a key that is not the one', '/ping')).status, 403);
    const pub = await fetch(`http://127.0.0.1:${w1.port}/ping`, { headers: { 'x-dfo-ctl': run.key } });
    assert.equal(pub.status, 404, 'the public socket never serves a control route');
    const sql = await fetch(`http://127.0.0.1:${base + 6}/query?resultsFormat=ROWS_AND_COLUMNS`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ sql: 'SELECT 1 + 1', params: [] }) });
    assert.deepEqual((await sql.json())[0].results.rows, [[2]]);

    const pid = w2.child.pid;
    w2.child.kill('SIGKILL');
    const until = Date.now() + 30_000;
    while (!(w2.up && w2.child && w2.child.pid !== pid) && Date.now() < until) await new Promise((r) => setTimeout(r, 100));
    assert.ok(w2.up && w2.child.pid !== pid, 'the supervisor ran the worker again');
    assert.equal((await fetch(`http://127.0.0.1:${w2.port}/v1/health`)).status, 200);
  } finally {
    await run.stop();
    rmSync(dir, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
  }
});

test("under workerd, the Patreon return takes the browser's scheme from Caddy's header", { skip: !installed && 'server/ has no workerd installed', timeout: 180_000 }, async () => {
  const dir = mkdtempSync(join(tmpdir(), 'dfo-acct-'));
  const base = Number(process.env.ACCOUNT_PORT_BASE) || 31_000 + (process.pid % 900) * 10;
  const keyPair = await globalThis.crypto.subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const signingKey = Buffer.from(new Uint8Array(await globalThis.crypto.subtle.exportKey('pkcs8', keyPair.privateKey))).toString('base64');
  const envFile = join(dir, 'account.env');
  writeFileSync(envFile, `IDENTITY_PRIVATE_KEY=${signingKey}\nPATREON_CLIENT_SECRET=patreon-secret\n`);
  const s = settingsOf({ ACCOUNT_PROCS: '1', ACCOUNT_STATE: join(dir, 's'), ACCOUNT_RUN_DIR: join(dir, 'r'), ACCOUNT_ENV_FILE: envFile, ACCOUNT_MIGRATE: 'on', ACCOUNT_PORT_BASE: String(base), ACCOUNT_CTL_BASE: String(base + 3), ACCOUNT_STORE_PORT: String(base + 6), ACCOUNT_CRONS: 'off' });
  const run = await serve(s);
  try {
    const port = run.workers[0].port;
    const call = async (/** @type {string} */ path, /** @type {{ method?: string, secret?: string, body?: any, headers?: Record<string, string> }} */ options = {}) => {
      const response = await fetch(`http://127.0.0.1:${port}${path}`, {
        method: options.method ?? 'POST',
        headers: { 'cf-connecting-ip': '203.0.113.9', 'content-type': 'application/json', ...(options.secret ? { authorization: `Bearer ${options.secret}` } : {}), ...(options.headers ?? {}) },
        body: options.body === undefined ? undefined : JSON.stringify(options.body),
      });
      return { status: response.status, json: await response.json().catch(() => null) };
    };
    const guest = await call('/v1/auth/guest', { body: { ...ACCEPTED } });
    assert.equal(guest.status, 200);
    const secret = guest.json.secret;
    assert.equal((await call('/v1/auth/register', { secret, body: { handle: 'Patron', password: 'a good long one', ...ACCEPTED } })).status, 200);
    const patreonReturnFor = async (/** @type {Record<string, string>} */ headers) => {
      const account = await call('/v1/account', { method: 'GET', secret, headers });
      assert.equal(account.status, 200);
      return new URL(account.json.patreon.link).searchParams.get('redirect_uri');
    };
    assert.equal(await patreonReturnFor({ 'x-forwarded-proto': 'https' }), `https://127.0.0.1:${port}/v1/patreon/callback`, 'behind Caddy');
    assert.equal(await patreonReturnFor({}), `http://127.0.0.1:${port}/v1/patreon/callback`, 'asked directly');
  } finally {
    await run.stop();
    rmSync(dir, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
  }
});
