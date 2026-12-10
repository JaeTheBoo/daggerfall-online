// A stop of the game server (gameServer.js close, pool.js close): its sockets close, and each room worker reads the
// leaves they post and hands back what they owe before it is ended, so a deploy loses no seat's last leave, uses or
// grants. A worker that does not answer is ended after DRAIN_WAIT_MS all the same.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, writeFileSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { WebSocket } from 'ws';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { placeFileName } from '../../src/net/gsWire.js';
import { createGameServer } from '../../game-server/src/gameServer.js';
import { createRoomPool, DRAIN, DRAIN_WAIT_MS } from '../../game-server/src/pool.js';

const { subtle } = globalThis.crypto;
const DUNGEON = 'dungeon:m123';

async function keys() {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  return { privateKey: kp.privateKey, publicKey: await importPublicKeyB64(raw, { subtle }) };
}

/** A socket welcomed into `room` as `name`. */
async function seated(port, privateKey, name, room = DUNGEON) {
  const tok = await mintToken({ s: `acct-${name}`, n: name, k: 'linked', ad: 'gs' }, privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });
  const ws = new WebSocket(`ws://localhost:${port}/play`);
  const welcome = new Promise((resolve) => {
    ws.on('message', (d) => JSON.parse(String(d)).t === 'welcome' && resolve(true));
    ws.on('close', () => resolve(false));
  });
  ws.on('open', () => ws.send(JSON.stringify({ t: 'hello', tok, room })));
  assert.equal(await welcome, true, `${name} welcomed`);
  return ws;
}

test('stop: every seat on a room worker leaves, and its leave line is written, before the worker is ended', { timeout: 60_000 }, async (t) => {
  const dir = mkdtempSync(join(tmpdir(), 'gs-stop-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const floor = [-20, 0, -20, 20, 0, -20, 20, 0, 20, -20, 0, -20, 20, 0, 20, -20, 0, 20];
  for (const room of [DUNGEON, 'dungeon:m124']) writeFileSync(join(dir, placeFileName(room)), JSON.stringify({ v: 1, room, buckets: [{ key: 'floor', tris: floor }] }));
  const { privateKey, publicKey } = await keys();
  const lines = [];
  const gs = await createGameServer({ port: 0, publicKey, log: (l) => lines.push(String(l)), workers: 2, setup: { places: dir }, reportMs: 60_000 });
  const names = ['Stopper', 'Lingerer', 'Laggard'];
  await seated(gs.port, privateKey, names[0]);
  await seated(gs.port, privateKey, names[1], 'dungeon:m124');
  await seated(gs.port, privateKey, names[2]);
  const at = Date.now();
  await gs.close();
  const took = Date.now() - at;
  const left = names.filter((n) => lines.some((l) => l.startsWith(`left: ${n} from `)));
  assert.deepEqual(left, names, `each seat's leave was read and logged before its worker ended\n${lines.join('\n')}`);
  assert.ok(took < DRAIN_WAIT_MS - 500, `each worker said it was drained, so the stop did not wait out the drain (${took} ms)`);
});

test('stop: a worker that never answers its drain is ended after the wait', { timeout: 5000 }, async () => {
  const posted = [];
  let ended = 0;
  const start = () => ({ on: () => {}, postMessage: (q) => posted.push(...q), terminate: async () => void ended++ });
  const pool = createRoomPool({ count: 1, start, log: () => {}, reportMs: 60_000, drainMs: 50 });
  const at = Date.now();
  await pool.close();
  assert.ok(Date.now() - at >= 45, 'it waited for the drain');
  assert.deepEqual([posted.includes(DRAIN), ended], [true, 1], 'asked, then ended');
});
