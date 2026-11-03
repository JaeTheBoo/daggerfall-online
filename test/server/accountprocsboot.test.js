// The account service booted as the box runs it (infra/accounts/run.mjs): a store and two worker processes under
// production workerd, on a fresh state. It needs server/'s own install of wrangler and workerd, and skips without it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { settingsOf, serve, ctl } from '../../infra/accounts/run.mjs';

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
