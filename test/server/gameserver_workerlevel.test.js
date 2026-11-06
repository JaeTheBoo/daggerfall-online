// A room worker seats a player with the token's level, as the main thread does, so a room with no record stands
// its class foes at the player's level and not at the first.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { WebSocket } from 'ws';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { encodeFrame } from '../../src/net/gsWire.js';
import { createGameServer } from '../../game-server/src/gameServer.js';

const { subtle } = globalThis.crypto;
const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
/** A dungeon whose roster stands class foes at every level, on the online client's tables. */
const CLASS_ROOM = 'dungeon:m187853213';
const STILL = { forward: 0, strafe: 0, run: false, autoRun: false, back: false, sneak: false, jump: false, up: false, down: false, crouch: false };

async function keys() {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  return { privateKey: kp.privateKey, publicKey: await importPublicKeyB64(raw, { subtle }) };
}

const until = async (ok, ms = 15_000) => {
  for (const end = Date.now() + ms; Date.now() < end; await new Promise((r) => setTimeout(r, 50))) if (ok()) return true;
  return ok();
};

/** The class foes' levels in the first full foes frame a seat of level `lv` gets on a worker. */
async function classLevels(lv) {
  const { privateKey, publicKey } = await keys();
  const gs = await createGameServer({ port: 0, publicKey, log: () => {}, foes: true, workers: 1, setup: { arena2: ARENA2 } });
  try {
    const tok = await mintToken({ s: 'acct-one', n: 'Tester', k: 'linked', lv }, privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });
    const ws = new WebSocket(`ws://localhost:${gs.port}/play`);
    const frames = [];
    ws.on('message', (d) => frames.push(JSON.parse(String(d))));
    await new Promise((resolve) => ws.on('open', resolve));
    ws.send(JSON.stringify({ t: 'hello', tok, room: CLASS_ROOM, id: 'relay0001' }));
    assert.ok(await until(() => frames.some((m) => m.t === 'welcome')), 'welcomed');
    ws.send(JSON.stringify({ t: 'in', f: [encodeFrame(1 / 60, STILL, 0, 0)], j: [], p: [0, 0, 0], w: null, anchor: true, free: true, a: 0 }));
    const full = () => frames.find((m) => m.t === 'foes' && Number.isInteger(m.data?.lc))?.data;
    assert.ok(await until(full), 'a full foes frame came');
    ws.close();
    return full().f.filter((r) => Number.isInteger(r.l)).map((r) => r.l);
  } finally {
    await gs.close();
  }
}

test('game server: a room worker stands a seat with no record at the token level', { skip }, async () => {
  const high = await classLevels(20);
  const low = await classLevels(1);
  assert.ok(high.length > 0 && low.length > 0, 'the room stands class foes');
  assert.ok(Math.min(...high) > Math.max(...low), `level 20 class foes ${high} stand above level 1 ones ${low}`);
});
