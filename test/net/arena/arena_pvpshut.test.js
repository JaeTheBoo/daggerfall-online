// The arena's bouts between players under the relay's setting `arenaPvp` (server/src/arenaPvp.js), over fake sockets
// (test/fakeRoom.mjs). Open, the hall queues and pairs and a private session is hosted, as before. Under `queue` the
// hall takes and pairs nobody; under `closed` no private session is opened or joined either. The ladder against the
// relay's own fighters runs under every value. A page that keeps asking while they are shut is refused each time.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fakeRooms } from '../../fakeRoom.mjs';
import { ARENA_HALL, arenaBoutRoom, arenaPrivateRoom, ARENA_FLOOR_CENTRE, ARENA_NO_TEXT, validArenaOut } from '../../../src/net/arena/arenaLaw.js';
import { arenaQueueShut, arenaSessionsShut, ARENA_PVP_MODES } from '../../../server/src/arenaPvp.js';
import { RELAY_CFG_VARS, RELAY_CFG_KEY_MIN } from '../../../src/net/relayCfg.js';
import { importReceiptKey } from '../../../src/net/gate/gateReceipt.js';

const { subtle } = globalThis.crypto;
const C = ARENA_FLOOR_CENTRE;
const arena = (ws) => ws.sent.filter((m) => m.t === 'arena');
const last = (ws, k) => arena(ws).filter((m) => m.k === k).at(-1) ?? null;
const word = (r, ws, w) => r.raw(ws, JSON.stringify({ t: 'arena', ...w }));
const SHUT = { t: 'arena', k: 'qx', m: 'pvp shut' };

/** A world on a fake clock. */
async function onClock(fn) {
  const realNow = Date.now;
  let clock = 1_800_000_000_000;
  Date.now = () => clock;
  try { return await fn({ step: (ms) => { clock += ms; } }); } finally { Date.now = realNow; }
}
/** The hall with the setting at `mode` (undefined leaves it unset) and two registered fighters in it. */
async function hallOf(W, mode) {
  const H = W.room(ARENA_HALL);
  if (mode !== undefined) H.env.ARENA_PVP = mode;
  const A = H.connect(), B = H.connect();
  await H.hello(A, 'peer-alva', null, { name: 'Alva', kind: 'linked', tokenSub: 'acct-alva', ar: 1000 });
  await H.hello(B, 'peer-brann', null, { name: 'Brann', kind: 'linked', tokenSub: 'acct-brann', ar: 1040 });
  return { H, A, B };
}
/** A private session's room with the setting at `mode`, and a registered host's socket in it. */
async function sessionRoom(W, mode) {
  const R = W.room(arenaPrivateRoom('K7PX2M'));
  if (mode !== undefined) R.env.ARENA_PVP = mode;
  const host = R.connect();
  await R.hello(host, 'peer-hela', { x: C[0], y: 7, z: C[2] - 21.8, yaw: 0, pitch: 0, mv: 0 }, { name: 'Hela', kind: 'linked', tokenSub: 'acct-hela' });
  return { R, host };
}

test('arena pvp, the setting: `queue` shuts the hall alone, `closed` the sessions too, and any other word shuts nothing (mutants: an unknown word shuts; `queue` shuts sessions)', () => {
  const room = (v) => ({ env: v === undefined ? {} : { ARENA_PVP: v } });
  assert.deepEqual(ARENA_PVP_MODES, ['queue', 'closed']);
  assert.deepEqual([undefined, '', 'open', 'on', 'queue', 'closed'].map((v) => [arenaQueueShut(room(v)), arenaSessionsShut(room(v))]),
    [[false, false], [false, false], [false, false], [false, false], [true, false], [true, true]]);
  assert.equal(arenaQueueShut({ env: { ARENA_PVP: 'closed' }, _relayCfg: { arenaPvp: 'open' } }), false, 'the hub\'s word is over the var');
  assert.equal(RELAY_CFG_VARS.arenaPvp, 'ARENA_PVP');
  assert.equal(RELAY_CFG_KEY_MIN.arenaPvp, 337);
  assert.ok(validArenaOut({ k: 'qx', m: 'pvp shut' }), 'the refusal crosses the wire');
  assert.match(ARENA_NO_TEXT['pvp shut'], /closed/);
});

test('arena pvp, honest play with the setting unset: two fighters queue and are offered a bout, and a host opens a private session, as before', async () => {
  await onClock(async ({ step }) => {
    const W = fakeRooms();
    const { H, A, B } = await hallOf(W);
    await word(H, A, { k: 'q', lv: 9 });
    await word(H, B, { k: 'q', lv: 7 });
    assert.ok(last(A, 'qd'), 'queued');
    step(1000); await H.fire();
    assert.ok(last(A, 'of') && last(B, 'of'), 'and offered each other');
    assert.equal(last(A, 'qx'), null, 'nothing refused');
    const { R, host } = await sessionRoom(W);
    await word(R, host, { k: 'ps', a: 'open' });
    assert.ok(last(host, 'pss'), 'the session opened');
    assert.equal(last(host, 'no'), null);
  });
});

test('arena pvp shut: the hall queues nobody, rated or casual, however often a page asks, and pairs nobody (mutants: the queue not shut; the pairing not shut)', async () => {
  for (const mode of ARENA_PVP_MODES) {
    await onClock(async ({ step }) => {
      const W = fakeRooms();
      const { H, A, B } = await hallOf(W, mode);
      // the cheat's: a page that ignores the refusal and asks again and again, rated and casual
      for (let i = 0; i < 5; i++) { await word(H, A, { k: 'q', lv: 9 }); await word(H, B, { k: 'q', lv: 7, u: 1 }); }
      assert.deepEqual([last(A, 'qx'), last(B, 'qx')], [SHUT, SHUT], `${mode}: each told why`);
      assert.equal(last(A, 'qd'), null, 'never queued');
      step(1000); await H.fire();
      step(60_000); await H.fire();
      assert.deepEqual([last(A, 'of'), last(B, 'of')], [null, null], 'and never offered a bout');
    });
  }
});

test('arena pvp shut: a queue kept from before the setting is let go at the next pairing, each fighter told why, and no offer is made (mutant: the kept queue paired)', async () => {
  await onClock(async ({ step }) => {
    const W = fakeRooms();
    const { H, A, B } = await hallOf(W);
    await word(H, A, { k: 'q', lv: 9 });
    await word(H, B, { k: 'q', lv: 7 });
    assert.ok(last(A, 'qd') && last(B, 'qd'), 'queued while it was open');
    H.env.ARENA_PVP = 'queue';
    step(1000); await H.fire();
    assert.deepEqual([last(A, 'of'), last(B, 'of')], [null, null], 'no bout offered');
    assert.deepEqual([last(A, 'qx'), last(B, 'qx')], [SHUT, SHUT]);
  });
});

test('arena pvp, private sessions: `queue` leaves them open; `closed` opens and joins none, whoever asks and however often (mutant: the sessions not shut)', async () => {
  await onClock(async () => {
    const open = await sessionRoom(fakeRooms(), 'queue');
    await word(open.R, open.host, { k: 'ps', a: 'open' });
    assert.ok(last(open.host, 'pss'), 'under `queue` a session still opens');
    const { R, host } = await sessionRoom(fakeRooms(), 'closed');
    for (let i = 0; i < 3; i++) await word(R, host, { k: 'ps', a: 'open' });
    assert.deepEqual(last(host, 'no'), { t: 'arena', k: 'no', m: 'pvp shut' });
    assert.equal(last(host, 'pss'), null, 'no session stands');
    const guest = R.connect();
    await R.hello(guest, 'peer-ivar', { x: C[0] + 1, y: 7, z: C[2] - 21.8, yaw: 0, pitch: 0, mv: 0 }, { name: 'Ivar', kind: 'linked', tokenSub: 'acct-ivar' });
    await word(R, guest, { k: 'ps', a: 'join' });
    assert.deepEqual(last(guest, 'no'), { t: 'arena', k: 'no', m: 'pvp shut' });
  });
});

test('arena pvp shut: the ladder against the relay\'s own fighters still opens (the content that is no bout between players stays)', async () => {
  await onClock(async () => {
    const W = fakeRooms();
    const R = W.room(arenaBoutRoom('00000000000000aa'));
    R.env.ARENA_PVP = 'closed';
    const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
    const pkcs8 = Buffer.from(new Uint8Array(await subtle.exportKey('pkcs8', kp.privateKey))).toString('base64');
    await importReceiptKey(pkcs8, { subtle });
    R.env.GATE_SIGNING_KEY = pkcs8;
    const p = R.connect();
    await R.hello(p, 'fight-ceryn', { x: C[0] - 6, y: 0.3, z: C[2], yaw: 0, pitch: 0, mv: 0 }, { name: 'Ceryn', kind: 'linked', tokenSub: 'acct-ceryn' });
    await word(R, p, { k: 'in', r: 'f', tier: 0, bout: 1, lv: 6, mh: 90, z: 'feedc0de00000001' });
    const st = last(p, 'st');
    assert.equal(st?.kind, 'pve', 'a ladder bout stands');
    assert.equal(last(p, 'no'), null);
  });
});
