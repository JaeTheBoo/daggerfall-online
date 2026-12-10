// A room worker seats a player with the level its token signs, as the main thread does, so a room with no record
// stands its class foes at the judged level and not at the first. The level is the token's `cl` only beside its
// `wa`, and never its `lv`, which is Renown.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { WebSocket } from 'ws';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { encodeFrame } from '../../src/net/gsWire.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { armsTop } from '../../src/net/siege/siegeRef.js';
import { createGameServer } from '../../game-server/src/gameServer.js';

const { subtle } = globalThis.crypto;
const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
/** A dungeon whose roster stands class foes at every level, on the online client's tables. */
const CLASS_ROOM = 'dungeon:m187853213';
const STILL = { forward: 0, strafe: 0, run: false, autoRun: false, back: false, sneak: false, jump: false, up: false, down: false, crouch: false };
/** The arms a judge signs for a character whose best blade is an Elven Longsword. */
const ARMS = /** @type {[number, 0|1]} */ ([armsTop(WEAPONS.Longsword, 3), 0]);
/** A realm character the token names. */
const REALM = { rc: 1, ci: 'r0123456789abcdef0123' };

async function keys() {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  return { privateKey: kp.privateKey, publicKey: await importPublicKeyB64(raw, { subtle }) };
}

const until = async (ok, ms = 15_000) => {
  for (const end = Date.now() + ms; Date.now() < end; await new Promise((r) => setTimeout(r, 50))) if (ok()) return true;
  return ok();
};

/** The class foes' levels in the first full foes frame a seat whose token carries `claims` gets on a worker. */
async function classLevels(claims) {
  const { privateKey, publicKey } = await keys();
  const gs = await createGameServer({ port: 0, publicKey, log: () => {}, foes: true, workers: 1, setup: { arena2: ARENA2 } });
  try {
    const tok = await mintToken({ s: 'acct-one', n: 'Tester', k: 'linked', ad: 'gs', ...claims }, privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });
    const ws = new WebSocket(`ws://localhost:${gs.port}/play`);
    const frames = [];
    const opened = new Promise((resolve, reject) => {
      ws.on('open', resolve);
      ws.on('error', reject);
    });
    ws.on('message', (d) => frames.push(JSON.parse(String(d))));
    await opened;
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

test('game server: a room worker stands a seat with no record at the level its token signs', { skip }, async () => {
  const high = await classLevels({ ...REALM, cl: 20, wa: ARMS });
  const low = await classLevels({ ...REALM, cl: 1, wa: ARMS });
  assert.ok(high.length > 0 && low.length > 0, 'the room stands class foes');
  assert.ok(Math.min(...high) >= 20, `a signed level 20 stands class foes at 20: ${high}`);
  assert.ok(Math.min(...high) > Math.max(...low), `level 20 class foes ${high} stand above level 1 ones ${low}`);
});

test('game server: a level the judge has not signed, or Renown alone, stands the roster at level 1', { skip }, async () => {
  const high = await classLevels({ ...REALM, cl: 20, wa: ARMS });
  const unjudged = await classLevels({ ...REALM, cl: 20 });
  const renown = await classLevels({ lv: 40 });
  assert.ok(unjudged.length > 0 && renown.length > 0, 'the room stands class foes');
  assert.ok(Math.max(...unjudged) < Math.min(...high), `cl with no wa stands level 1 foes ${unjudged}, not level 20 ones ${high}`);
  assert.ok(Math.max(...renown) < Math.min(...high), `a high lv alone stands level 1 foes ${renown}, not level 20 ones ${high}`);
});
