// The live move's hub copy into a box's relay, run for real: three workerd processes from infra/relay/relayRun.mjs,
// the copy sent through the door of a process that does not hold the hub, and a player's hello to the hub then given
// the friend list and the relay's settings the copy carried. It needs server/'s toolchain (`npm ci` in server/) and
// skips without it, as relayboxrun.test.js does.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHash, createHmac } from 'node:crypto';
import { createRequire } from 'node:module';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { startRelay } from '../../infra/relay/relayRun.mjs';
import { ownerOf, KEY_HEADER } from '../../infra/relay/relayRooms.js';
import { HUB_IMPORT_PATH, encodeStored } from '../../infra/relay/hubCopy.js';
import { importHub } from '../../infra/live-move/hubImport.mjs';
import { mintToken } from '../../src/net/identityToken.js';
import { hubOfSubject } from '../../src/net/hubShards.js';
import { CHAT_WORLD_ROOM as HUB_BUS } from '../../src/net/wire.js';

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
const PUBLIC = 18600;
const DOOR = 18650;
/** A room's id as workerd derives it for the relay's namespace (relayboxrun.test.js). @param {string} name */
const idOf = (name) => {
  const key = createHash('sha256').update('daggerfall-online-Room').digest();
  const first = createHmac('sha256', key).update(name).digest().subarray(0, 16);
  return Buffer.concat([first, createHmac('sha256', key).update(first).digest().subarray(0, 16)]).toString('hex');
};
const ownerOfName = (/** @type {string} */ name) => ownerOf(idOf(name), PROCS);
const look = { race: 'Breton', gender: 'male', faceIndex: 0, items: [] };

/** A socket that keeps every frame and waits for one that matches. @param {number} port @param {string} room */
function socket(port, room) {
  const ws = new WebSocket(`ws://127.0.0.1:${port}/room/${room}`);
  /** @type {any[]} */
  const frames = [];
  ws.addEventListener('message', (e) => {
    try {
      frames.push(JSON.parse(String(e.data)));
    } catch {
      /* not a frame */
    }
  });
  const opened = new Promise((resolve, reject) => {
    ws.addEventListener('open', resolve, { once: true });
    ws.addEventListener('error', () => reject(new Error(`no socket to ${room} on ${port}`)), { once: true });
  });
  return {
    opened,
    send: (/** @type {unknown} */ m) => ws.send(JSON.stringify(m)),
    /** @param {(m: any) => boolean} match */
    async until(match, ms = 10_000) {
      const end = Date.now() + ms;
      while (Date.now() < end) {
        const seen = frames.find(match);
        if (seen) return seen;
        await new Promise((resolve) => setTimeout(resolve, 20));
      }
      throw new Error(`no such frame on ${room}; heard ${JSON.stringify(frames).slice(0, 400)}`);
    },
    close: () => ws.close(),
  };
}

test("HUB-COPY a box's relay takes live's hub through its door: the player's friends and the relay's settings are the hub's at the hello", needs, async () => {
  const pair = /** @type {CryptoKeyPair} */ (await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']));
  const pub = Buffer.from(await subtle.exportKey('raw', pair.publicKey)).toString('base64url');
  const state = mkdtempSync(join(tmpdir(), 'hcp-'));
  const relay = await startRelay({ procs: PROCS, state, publicPort: PUBLIC, doorPort: DOOR, env: { IDENTITY_PUBLIC_KEY: pub } });
  try {
    const bus = ownerOfName(HUB_BUS);
    let player = null;
    for (let i = 0; !player; i++) if (ownerOfName(hubOfSubject(`acct-${i}`)) !== bus) player = `acct-${i}`;
    const shard = hubOfSubject(player);
    const doorProcess = [0, 1, 2].find((n) => n !== bus) ?? 0;
    const record = (/** @type {string} */ name, /** @type {string[]} */ friends) => encodeStored({ name, seen: Date.now(), friends, in: [], out: [], invites: [], party: null });
    const entries = /** @type {Array<[string, unknown]>} */ ([
      [`acct:${player}`, record('Hal', ['acct-fay'])],
      ['acct:acct-fay', record('Fay', [player])],
      ['relaycfg', encodeStored({ leaseDoor: 'on' })],
    ]);

    // the route is the door's alone: the public port clears the key, and the door wants it
    const post = (/** @type {number} */ port, /** @type {Record<string, string>} */ headers) =>
      fetch(`http://127.0.0.1:${port}${HUB_IMPORT_PATH}`, { method: 'POST', headers: { 'content-type': 'application/json', ...headers }, body: JSON.stringify({ check: true }) });
    assert.equal((await post(PUBLIC + doorProcess, { [KEY_HEADER]: relay.key })).status, 404);
    assert.equal((await post(DOOR + doorProcess, {})).status, 404);

    // through a process that does not hold the hub
    assert.equal(await importHub({ entries, key: relay.key, door: `http://127.0.0.1:${DOOR + doorProcess}` }), 3);
    await assert.rejects(importHub({ entries, key: relay.key, door: `http://127.0.0.1:${DOOR + doorProcess}` }), /serves accounts already/);

    const s = socket(PUBLIC + doorProcess, shard);
    await s.opened;
    const tok = await mintToken({ s: player, n: 'Hal', k: 'linked' }, pair.privateKey, { subtle, nowS: Math.floor(Date.now() / 1000), ttlS: 300 });
    s.send({ t: 'hello', id: 'hubHal1', secret: 'h'.repeat(16), name: 'Hal', look, pose: null, tok, acct: player, asecret: 'first-secret-0001', ps: 1, hs: 1 });
    const mine = await s.until((m) => m.t === 'social' && m.k === 'state' && m.acct === player);
    assert.deepEqual(mine.friends.map((/** @type {any} */ f) => [f.acct, f.name]), [['acct-fay', 'Fay']], "the friend the copy carried, by the name it kept");
    const door = await s.until((m) => m.t === 'ldo' || (m.t === 'welcome' && 'ldo' in m));
    assert.equal(door.t === 'ldo' ? door.on : door.ldo, 1, "the lease door the copy's settings named");
    s.close();
  } finally {
    await relay.stop();
    rmSync(state, { recursive: true, force: true });
  }
});
