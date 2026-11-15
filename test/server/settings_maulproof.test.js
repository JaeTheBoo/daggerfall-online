// The Resonant Maul under `eventKills=server` (net/maulProof.js): the game server's kill of a Brass Colossus, told to
// the fissure's cell (server/src/colossusKills.js), signs each account the server saw strike it a proof sent to its
// sockets; the account service under its own EVENT_KILLS=server pays a Maul only with one, its ask's id the proof's
// (server-account/src/seasonClaim.js maulUnproved); the page tags its Colossus and asks with a proof it hears
// (scenes/seasonHost.js). On a real cell Room (test/fakeRoom.mjs), the real Worker on node:sqlite (test/accountDb.mjs)
// and the real season host (test/scenes/seasonRig.mjs).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fakeRooms } from '../fakeRoom.mjs';
import { standService, sessionStorageOf } from '../accountDb.mjs';
import { accountSeasonMaul, SESSION_KEY } from '../../src/net/accountClient.js';
import { tellEventKills } from '../../server/src/eventKills.js';
import { eventKillsForget } from '../../server/src/eventKillsMode.js';
import { mintMaulProof, verifyMaulProof, readMaulProof, hearMaulProof, colossusKillTag, MAUL_COLOSSUS_KIND } from '../../src/net/maulProof.js';
import { EVENT_ROLE_CHIEF, EVENT_ROLE_PACK } from '../../src/net/eventKillLaw.js';
import { worldRoom } from '../../src/net/wire.js';
import { passSeasonById } from '../../src/net/battlePassLaw.js';
import { COLOSSUS_MOBILE } from '../../src/systems/pass/seasonWorld.js';
import { client, settle, HEART_T } from '../scenes/seasonRig.mjs';

const { subtle } = globalThis.crypto;
const PX = 310;
const PY = 30;
const CELL = worldRoom(PX, PY);
const CI = `r${'0d'.repeat(10)}`;
const IN_HEART = passSeasonById('s1').stages[2].fromMs + 3_600_000;
const rid = (n) => n.toString(16).padStart(16, '0');
const kill = (s, more = {}) => ({ s, ci: CI, k: 'kill', t: MAUL_COLOSSUS_KIND, l: 30, e: colossusKillTag(PX, PY), r: EVENT_ROLE_CHIEF, q: CELL, a: 'acctA', h: 4000, w: ['acctB'], ...more });

async function fissure(t, mode) {
  eventKillsForget();
  const warn = console.warn;
  console.warn = () => {};
  t.after(() => {
    console.warn = warn;
  });
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const world = fakeRooms({ vars: { EVENT_KILLS: mode } });
  const cell = world.room(CELL);
  cell.env.GATE_SIGNING_KEY = Buffer.from(await subtle.exportKey('pkcs8', kp.privateKey)).toString('base64');
  const on = { x: PX * 32768 + 100, y: 0, z: (499 - PY) * 32768 + 100, yaw: 0, pitch: 0 };
  const seat = async (id, sub) => {
    const ws = cell.connect();
    await cell.hello(ws, id, on, { tokenSub: sub });
    return ws;
  };
  const A = await seat('anna', 'acctA');
  const C = await seat('cato', 'acctC');
  const env = { ROOMS: world.ROOMS, EVENT_KILLS: mode };
  const proofs = (ws) => ws.sent.filter((m) => m.t === 'maul').map((m) => m.p);
  return { A, C, proofs, pub: kp.publicKey, tell: (kills) => tellEventKills(env, 'p1', kills) };
}

test('settings, Maul proof: the Colossus’s kind is the season’s', () => {
  assert.equal(MAUL_COLOSSUS_KIND, COLOSSUS_MOBILE);
});

test('settings, Maul proof: under server the Colossus’s kill on the game server signs each striker a proof, sent to its own sockets, once', async (t) => {
  const { A, C, proofs, pub, tell } = await fissure(t, 'server');
  assert.equal(await tell([kill(1)]), 1, 'the fissure’s cell took it');
  assert.equal(proofs(A).length, 1, 'the striker whose blow killed it is proved');
  assert.equal(proofs(C).length, 0, 'one who never struck is not');
  const v = await verifyMaulProof(proofs(A)[0], pub, { subtle, nowS: Math.floor(Date.now() / 1000) });
  assert.equal(v.ok, true, JSON.stringify(v));
  assert.equal(v.claims.s, 'acctA', 'the proof is its account’s');
  await tell([kill(1), kill(2, { r: EVENT_ROLE_PACK }), kill(3, { t: 7 })]);
  assert.equal(proofs(A).length, 1, 'a kill told again, a foe of the pack and another kind sign nothing');
});

test('settings, Maul proof: under log the kill is logged and nothing is signed', async (t) => {
  const { A, proofs, tell } = await fissure(t, 'log');
  const log = console.log;
  const lines = [];
  console.log = (s) => lines.push(String(s));
  try {
    await tell([kill(1)]);
  } finally {
    console.log = log;
  }
  assert.equal(proofs(A).length, 0);
  assert.ok(lines.some((l) => l.includes('colossus') && l.includes('2 struck')), 'the kill and its strikers logged');
});

test('settings, Maul proof: under the service’s EVENT_KILLS=server a Maul is paid only with the relay’s proof for this account and this ask', async (t) => {
  t.mock.timers.enable({ apis: ['Date'], now: IN_HEART });
  const s = await standService({ EVENT_KILLS: 'server' });
  const me = await s.seated('Hammer');
  const other = await s.seated('Anvil');
  const nowS = Math.floor(IN_HEART / 1000);
  const proof = (who, n) => mintMaulProof({ s: who.id, n }, s.gatePriv, { subtle, nowS });
  const ask = (who, body) => s.call('/v1/season/maul', body, who.secret);
  assert.deepEqual(await ask(me, { rid: rid(1) }), { status: 403, body: { error: 'proof' } }, 'no proof, no Maul');
  assert.deepEqual(await ask(me, { rid: rid(1), proof: await proof(other, rid(1)) }), { status: 403, body: { error: 'proof' } }, 'another account’s proof');
  assert.deepEqual(await ask(me, { rid: rid(2), proof: await proof(me, rid(1)) }), { status: 403, body: { error: 'proof' } }, 'a proof of another ask');
  const day = Math.floor(IN_HEART / 86_400_000);
  assert.deepEqual(await ask(me, { rid: rid(1), proof: await proof(me, rid(1)) }), { status: 200, body: { ok: true, day } }, 'its own proof pays');
  assert.deepEqual(await ask(me, { rid: rid(1) }), { status: 200, body: { ok: true, day } }, 'its answer lost: asked again by its id, a yes again');
  const chisel = await s.seated('Chisel');
  const door = accountSeasonMaul({ fetch: (u, i) => s.fetch(String(u).replace(/^.*?\/v1\//, 'https://accounts.invalid/v1/'), i), storage: sessionStorageOf(SESSION_KEY, chisel) });
  assert.equal((await door.claim(rid(4), await proof(chisel, rid(4)))).ok, true, 'the page’s door carries the proof');
  const plain = await standService();
  const her = await plain.seated('Tongs');
  assert.equal((await plain.call('/v1/season/maul', { rid: rid(3) }, her.secret)).status, 200, 'unset, the service pays as it always did');
});

test('settings, Maul proof: the page asks the game server to hold its Colossus with its fissure’s tag, and asks the Maul with a proof it hears', async (t) => {
  const realNow = Date.now;
  const clock = { t: HEART_T };
  Date.now = () => clock.t;
  t.after(() => {
    Date.now = realNow;
  });
  const c = client('aaaa-0001', { clock });
  c.at(30);
  await c.beat();
  assert.equal(c.colossus()?.eventTag, colossusKillTag(c.f.px, c.f.py), 'the Colossus, tagged');
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const p = await mintMaulProof({ s: 'acct-aaaa', n: rid(7) }, kp.privateKey, { subtle, nowS: Math.floor(c.clock.t / 1000) });
  assert.ok(readMaulProof(p));
  hearMaulProof({ t: 'maul', p });
  await settle();
  assert.deepEqual(c.service.asks, [rid(7)], 'asked once, by the proof’s own id');
  assert.equal(c.taken.length, 1, 'and the Maul taken');
});
