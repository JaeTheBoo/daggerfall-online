// The game server's /health (game-server/src/health.js), on a real game server in this process: this machine's ask
// is told how many room workers are up of how many, 503 until all are; the world's ask, which Caddy hands on from
// 127.0.0.1 with its sender named, is told nothing, as any unknown path.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { request } from 'node:http';
import { importPublicKeyB64 } from '../../src/net/identityToken.js';
import { Collider } from '../../src/player/collider.js';
import { createGameServer } from '../../game-server/src/gameServer.js';
import { createRoomPool } from '../../game-server/src/pool.js';
import { answerHealth } from '../../game-server/src/health.js';

const { subtle } = globalThis.crypto;

async function publicKey() {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  return importPublicKeyB64(Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url'), { subtle });
}

/** GET `path` on 127.0.0.1:`port` with `headers`: the status and the body. */
const get = (port, path, headers = {}) =>
  new Promise((resolve, reject) => {
    const req = request({ host: '127.0.0.1', port, path, headers }, (res) => {
      let body = '';
      res.on('data', (d) => (body += d));
      res.on('end', () => resolve({ status: res.statusCode, body }));
    });
    req.on('error', reject);
    req.end();
  });

test('health: a server with room workers says how many are up of how many once all are, and tells the world nothing', { timeout: 60_000 }, async (t) => {
  const gs = await createGameServer({ port: 0, host: '127.0.0.1', publicKey: await publicKey(), log: () => {}, workers: 2, reportMs: 60_000 });
  t.after(() => gs.close());
  let seen = null;
  for (const end = Date.now() + 30_000; Date.now() < end; await new Promise((r) => setTimeout(r, 50))) {
    seen = await get(gs.port, '/health');
    if (seen.status === 200) break;
  }
  assert.deepEqual([seen.status, JSON.parse(seen.body)], [200, { ok: true, up: 2, of: 2 }], 'both workers up');
  assert.equal((await get(gs.port, '/health', { 'x-forwarded-for': '203.0.113.7' })).status, 404, 'an ask Caddy handed on from the world');
  assert.equal((await get(gs.port, '/health', { forwarded: 'for=203.0.113.7' })).status, 404);
  assert.equal((await get(gs.port, '/nothing')).status, 404, 'any other path, as before');
  // a worker lost: down until it stands again and is heard from
  gs.pool.workers[0].terminate();
  let down = null;
  for (const end = Date.now() + 5000; Date.now() < end && !down; await new Promise((r) => setTimeout(r, 10))) {
    const r = await get(gs.port, '/health');
    if (r.status === 503) down = JSON.parse(r.body);
  }
  assert.deepEqual(down, { ok: false, up: 1, of: 2 }, 'one of two while the lost worker starts again');
});

test('health: a pool counts a worker up only once it has heard from it; a server holding its rooms on its own thread is up while it answers', async (t) => {
  /** A worker that says nothing until told to. */
  const made = [];
  const start = () => {
    const handlers = {};
    const w = { on: (e, f) => (handlers[e] = f), postMessage: () => {}, terminate: async () => handlers.exit?.(0), say: () => handlers.message?.({ q: [], logs: [] }) };
    made.push(w);
    return w;
  };
  const pool = createRoomPool({ count: 2, start, log: () => {}, reportMs: 60_000 });
  t.after(() => pool.close());
  assert.deepEqual(pool.health(), { up: 0, of: 2 }, 'made, but not heard from');
  made[0].say();
  assert.deepEqual(pool.health(), { up: 1, of: 2 });
  made[1].say();
  assert.deepEqual(pool.health(), { up: 2, of: 2 });
  const res = { status: 0, body: '', writeHead(s) { this.status = s; return this; }, end(b) { this.body = b; } };
  answerHealth({}, res);
  assert.deepEqual([res.status, JSON.parse(res.body)], [200, { ok: true, up: 0, of: 0 }]);
  const local = await createGameServer({ port: 0, host: '127.0.0.1', publicKey: await publicKey(), placeOf: () => ({ collider: new Collider(() => -Infinity) }), log: () => {}, reportMs: 60_000 });
  t.after(() => local.close());
  const r = await get(local.port, '/health');
  assert.deepEqual([r.status, JSON.parse(r.body)], [200, { ok: true, up: 0, of: 0 }]);
});

test('health: a server that seats one page build names it, so the deploy can check the page it serves is that build', async (t) => {
  const build = '92d3b4704e41' + '5bb0'.repeat(7);
  const gate = await createGameServer({ port: 0, host: '127.0.0.1', publicKey: await publicKey(), placeOf: () => ({ collider: new Collider(() => -Infinity) }), log: () => {}, reportMs: 60_000, build });
  t.after(() => gate.close());
  const r = await get(gate.port, '/health');
  assert.deepEqual([r.status, JSON.parse(r.body)], [200, { ok: true, up: 0, of: 0, build }], 'the whole commit the stack names');
});
