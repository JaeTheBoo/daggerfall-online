// Where a Brass Colossus fell, under the relay's setting `eventKills` (server/src/colossusKills.js): a Colossus stands
// only at the fissure its tag names, so its kill is proof only when the game server told it from that fissure's own
// cell. Under `server` a kill felled there signs its striker a Maul's proof; one told from another cell signs nothing,
// and neither does a plain foe carrying the tag. Under `log` nothing is signed wherever it fell, and under `page` no
// kill reaches the cell. On a real cell Room over fake state (test/fakeRoom.mjs).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fakeRooms } from '../fakeRoom.mjs';
import { tellEventKills } from '../../server/src/eventKills.js';
import { eventKillsForget } from '../../server/src/eventKillsMode.js';
import { colossusKillTag, colossusOfKillTag, MAUL_COLOSSUS_KIND } from '../../src/net/maulProof.js';
import { EVENT_ROLE_CHIEF, EVENT_ROLE_NAMED } from '../../src/net/eventKillLaw.js';
import { worldRoom } from '../../src/net/wire.js';

const { subtle } = globalThis.crypto;
const PX = 310;
const PY = 30;
const CELL = worldRoom(PX, PY);
const FAR = [PX + 200, PY + 100];
const CI = `r${'0d'.repeat(10)}`;
const kill = (s, more = {}) => ({ s, ci: CI, k: 'kill', t: MAUL_COLOSSUS_KIND, l: 30, e: colossusKillTag(PX, PY), r: EVENT_ROLE_CHIEF, q: CELL, a: 'acctA', h: 4000, w: [], ...more });

/** The cells of the fissure and of a far one, with a seat in each that struck, under `mode`. */
async function fissures(t, mode) {
  eventKillsForget();
  const warn = console.warn;
  const log = console.log;
  const lines = [];
  console.warn = () => {};
  console.log = (s) => lines.push(String(s));
  t.after(() => {
    console.warn = warn;
    console.log = log;
    eventKillsForget();
  });
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const world = fakeRooms({ vars: { EVENT_KILLS: mode } });
  const seatIn = async (px, py) => {
    const cell = world.room(worldRoom(px, py));
    cell.env.GATE_SIGNING_KEY = Buffer.from(await subtle.exportKey('pkcs8', kp.privateKey)).toString('base64');
    const ws = cell.connect();
    await cell.hello(ws, 'anna', { x: px * 32768 + 100, y: 0, z: (499 - py) * 32768 + 100, yaw: 0, pitch: 0 }, { tokenSub: 'acctA' });
    return ws;
  };
  const here = await seatIn(PX, PY);
  const away = await seatIn(...FAR);
  const proofs = (ws) => ws.sent.filter((m) => m.t === 'maul').length;
  const env = { ROOMS: world.ROOMS, EVENT_KILLS: mode };
  return { here, away, proofs, lines, tell: (kills) => tellEventKills(env, 'p1', kills) };
}

test('colossus place: a tag names its fissure’s pixel', () => {
  assert.deepEqual(colossusOfKillTag(colossusKillTag(PX, PY)), { px: PX, py: PY });
  assert.equal(colossusOfKillTag('rt.1.2.3'), null);
  assert.equal(colossusOfKillTag(7), null);
});

test('colossus place, server, honest: felled at its own fissure, its striker is signed a proof', async (t) => {
  const { here, proofs, tell } = await fissures(t, 'server');
  assert.equal(await tell([kill(1)]), 1);
  assert.equal(proofs(here), 1);
});

test('colossus place, server, cheating: a Colossus of a far fissure felled in this cell, this fissure’s Colossus told from the far cell, and a plain foe or a page-named chief carrying the tag sign nothing (mutant: the place not read)', async (t) => {
  const { here, away, proofs, tell, lines } = await fissures(t, 'server');
  await tell([kill(1, { e: colossusKillTag(...FAR) })]);
  await tell([kill(2, { q: worldRoom(...FAR) })]);
  await tell([kill(3, { t: 7 }), kill(4, { r: EVENT_ROLE_NAMED })]);
  assert.deepEqual([proofs(here), proofs(away)], [0, 0], 'no proof in either cell');
  assert.ok(lines.some((l) => l.includes('not its fissure') && l.includes(CELL)), lines.join('\n'));
});

for (const mode of ['log', 'page']) {
  test(`colossus place, ${mode}: nothing is signed, at the fissure or away, as before`, async (t) => {
    const { here, away, proofs, tell, lines } = await fissures(t, mode);
    await tell([kill(1), kill(2, { e: colossusKillTag(...FAR) })]);
    assert.deepEqual([proofs(here), proofs(away)], [0, 0]);
    if (mode === 'log') assert.ok(lines.some((l) => l.includes('fell to the game server, 1 struck')), 'the kill at its fissure logged as before');
  });
}
