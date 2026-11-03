// The relay's processes on a box, run for real: three workerd processes from infra/relay/relayRun.mjs,
// a cell's two sockets entering by two processes and meeting in a third, the hub's shard and bus in
// different processes, and the bus's storage read back after every process restarts. It needs
// server/'s toolchain (`npm ci` in server/) and skips without it; CI installs none.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHash, createHmac } from 'node:crypto';
import { createRequire } from 'node:module';
import { mkdtempSync, rmSync, readdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

import { startRelay, getJson } from '../../infra/relay/relayRun.mjs';
import { ownerOf, KEY_HEADER, HEALTH_PATH } from '../../infra/relay/relayRooms.js';
import { mintToken } from '../../src/net/identityToken.js';
import { hubOfSubject } from '../../src/net/hubShards.js';
import { CHAT_WORLD_ROOM as HUB_BUS } from '../../src/net/wire.js';
import { CELL_HELLO_LAW } from '../../src/net/wire.js';

const fromServer = createRequire(new URL('../../server/package.json', import.meta.url));
const toolchain = (() => {
  try {
    fromServer.resolve('esbuild');
    return Boolean(fromServer('workerd').default);
  } catch {
    return false;
  }
})();
const needs = toolchain ? {} : { skip: 'no workerd in server/node_modules (npm ci in server/)' };
const { subtle } = globalThis.crypto;
const PROCS = 3;
const PUBLIC = 18800;
const DOOR = 18900;

/** A room's id as workerd derives it for the relay's namespace: its owner, without a process. */
const idOf = (name) => {
  const key = createHash('sha256').update('daggerfall-online-Room').digest();
  const first = createHmac('sha256', key).update(name).digest().subarray(0, 16);
  return Buffer.concat([first, createHmac('sha256', key).update(first).digest().subarray(0, 16)]).toString('hex');
};
const ownerOfName = (name) => ownerOf(idOf(name), PROCS);

/** A socket that keeps every frame and waits for one that matches. */
function socket(port, room) {
  const ws = new WebSocket(`ws://127.0.0.1:${port}/room/${room}`);
  const frames = [];
  const waits = new Set();
  ws.addEventListener('message', (e) => {
    let m = null;
    try {
      m = JSON.parse(String(e.data));
    } catch {
      return;
    }
    frames.push(m);
    for (const w of waits) if (w.match(m)) w.done(m);
  });
  const opened = new Promise((resolve, reject) => {
    ws.addEventListener('open', resolve, { once: true });
    ws.addEventListener('error', () => reject(new Error(`no socket to ${room} on ${port}`)), { once: true });
  });
  return {
    ws,
    opened,
    frames,
    send: (m) => ws.send(JSON.stringify(m)),
    until(match, ms = 10_000) {
      const seen = frames.find(match);
      if (seen) return Promise.resolve(seen);
      return new Promise((resolve, reject) => {
        const w = {
          match,
          done: (m) => {
            waits.delete(w);
            clearTimeout(timer);
            resolve(m);
          },
        };
        const timer = setTimeout(() => {
          waits.delete(w);
          reject(new Error(`no such frame on ${room} in ${ms} ms; heard ${JSON.stringify(frames).slice(0, 400)}`));
        }, ms);
        waits.add(w);
      });
    },
    close: () => ws.close(),
  };
}

const look = { race: 'Breton', gender: 'male', faceIndex: 0, items: [] };

test('RELAY-PROCS three workerd processes: a cell met across processes, the hub shard and bus apart, the bus storage after a restart', needs, async () => {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const pub = Buffer.from(await subtle.exportKey('raw', kp.publicKey)).toString('base64url');
  // Ed25519 signs the same claims the same way, and a room spends a token once: each mint lives a second less
  let mints = 0;
  const tokenOf = (s, n) => mintToken({ s, n, k: 'linked' }, kp.privateKey, { subtle, nowS: Math.floor(Date.now() / 1000), ttlS: 300 - ++mints });
  // a short path: Windows refuses a room's file past 260 characters
  const state = mkdtempSync(join(tmpdir(), 'rbx-'));
  const relay = await startRelay({ procs: PROCS, state, publicPort: PUBLIC, doorPort: DOOR, env: { IDENTITY_PUBLIC_KEY: pub } });
  try {
    // The door answers a peer's key on its own port; the public port strips the key, so it never opens there.
    const key = { [KEY_HEADER]: relay.key };
    assert.equal((await getJson(DOOR + 1, HEALTH_PATH, key))?.body?.proc, 1);
    assert.equal((await getJson(DOOR + 1, HEALTH_PATH))?.status, 404);
    assert.equal((await getJson(PUBLIC + 1, HEALTH_PATH, key))?.status, 404);

    // A cell owned by process 2, entered through processes 0 and 1.
    let cell = null;
    for (let x = 0; !cell; x++) if (ownerOfName(`world:${x},7`) === 2) cell = `world:${x},7`;
    const a = socket(PUBLIC + 0, cell);
    const b = socket(PUBLIC + 1, cell);
    await Promise.all([a.opened, b.opened]);
    a.send({ t: 'hello', id: 'peerA1', secret: 'a'.repeat(16), name: 'Ada', look, pose: null, tok: await tokenOf('acct-ada', 'Ada'), cv: CELL_HELLO_LAW });
    await a.until((m) => m.t === 'welcome');
    b.send({ t: 'hello', id: 'peerB1', secret: 'b'.repeat(16), name: 'Bo', look, pose: null, tok: await tokenOf('acct-bo', 'Bo'), cv: CELL_HELLO_LAW });
    const welcome = await b.until((m) => m.t === 'welcome');
    assert.ok(JSON.stringify(welcome.peers).includes('peerA1'), 'the second socket meets the first in the one room');
    await a.until((m) => m.t === 'join' && m.id === 'peerB1');
    a.close();
    b.close();
    const files = (n) => readdirSync(join(state, `p${n}`, 'daggerfall-online-Room'));
    assert.ok(files(2).includes(`${idOf(cell)}.sqlite`), "the cell's file is in its owner's directory");
    assert.ok(!files(0).includes(`${idOf(cell)}.sqlite`) && !files(1).includes(`${idOf(cell)}.sqlite`), 'and in no other');

    // The hub: a subject whose shard is owned by neither the bus's process nor the one it enters by.
    const bus = ownerOfName(HUB_BUS);
    let sub = null;
    for (let i = 0; !sub; i++) if (ownerOfName(hubOfSubject(`acct-${i}`)) !== bus) sub = `acct-${i}`;
    const shard = hubOfSubject(sub);
    const door = [0, 1, 2].find((n) => n !== bus && n !== ownerOfName(shard));
    const hubHello = async (asecret) => {
      const s = socket(PUBLIC + door, shard);
      await s.opened;
      s.send({ t: 'hello', id: `hub${asecret}`, secret: 'h'.repeat(16), name: 'Hal', look, pose: null, tok: await tokenOf(sub, 'Hal'), acct: sub, asecret, ps: 1, hs: 1 });
      return s;
    };
    const first = await hubHello('first-secret-0001');
    await first.until((m) => m.t === 'social' && m.k === 'state' && m.acct === sub);
    first.close();

    await relay.restart();
    const thief = await hubHello('other-secret-0002');
    const refused = await thief.until((m) => m.t === 'social' && m.k === 'error');
    assert.equal(refused.m, 'account taken', "the bus read the account's secret back from its storage");
    thief.close();
    const again = await hubHello('first-secret-0001');
    await again.until((m) => m.t === 'social' && m.k === 'state' && m.acct === sub);
    again.close();
  } finally {
    await relay.stop();
    relay.clean();
    rmSync(state, { recursive: true, force: true });
  }
});
