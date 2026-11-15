// A fallen star's kills under the relay's setting `eventKills` (server/src/starKills.js): a star's foe carries its
// star and the wave it was stood for (starfallLaw.js starKillTag), its master the page's naming, and the game server
// tells each kill to the star's cell. Under `server` the kills count the wave's deaths and hold the star at the
// master's fall, and the owner's word counts neither; under `log` they are counted beside the word. On a real cell
// Room over fake state (test/fakeRoom.mjs), the star made by a defender's word at it, the kills through the Worker's
// half of the door (eventKills.js tellEventKills).
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fakeRooms } from '../fakeRoom.mjs';
import { tellEventKills } from '../../server/src/eventKills.js';
import { eventKillsForget } from '../../server/src/eventKillsMode.js';
import { STAR_HOUR_MS, STAR_UNITS_PER_M, STAR_MASTER_MIN_MS, P_WAVE, P_MASTER, P_HELD, starTimes, starNativeOf, starLedgerId, starKillTag } from '../../src/net/starfall/starfallLaw.js';
import { EVENT_ROLE_PACK, EVENT_ROLE_NAMED } from '../../src/net/eventKillLaw.js';
import { worldRoom } from '../../src/net/wire.js';
import { FESTIVALS } from '../../src/net/festivalLaw.js';
import { eventAsk } from '../../src/scenes/gsEventTag.js';
import { readGsStand } from '../../src/net/gsWire.js';

const N = Math.ceil(FESTIVALS[0].fromMs / STAR_HOUR_MS) + 5;
const K = 0;
const PX = 100;
const PY = 200;
const CELL = worldRoom(PX, PY);
const SITE = { n: N, k: K, px: PX, py: PY };
const CI = `r${'0a'.repeat(10)}`;
const T = starTimes(N, K);
const [SX, SZ] = starNativeOf(N, K, PX, PY);
const ON = { x: SX + 2 * STAR_UNITS_PER_M, y: 0, z: SZ, yaw: 0, pitch: 0 };
const word = (o = {}) => ({ t: 'star', n: N, k: K, px: PX, py: PY, lv: 12, s: 1, o: 1, kw: 0, kn: 0, wc: 0, hb: 0, mf: 0, ...o });
const kill = (s, w, more = {}) => ({ s, ci: CI, k: 'kill', t: 7, l: 3, e: starKillTag(SITE, w), r: EVENT_ROLE_PACK, q: CELL, a: 'acct-peer-0001', h: 40, w: [], ...more });

/** A star made by its owner's word at it, under `mode`, and its ledger brought to its first wave of three. */
async function star(t, mode) {
  const realNow = Date.now;
  const clock = T.fallAt + 1000;
  Date.now = () => clock;
  t.after(() => {
    Date.now = realNow;
  });
  eventKillsForget();
  const kp = await globalThis.crypto.subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const world = fakeRooms({ now: () => Date.now(), vars: { EVENT_KILLS: mode } });
  const r = world.room(CELL);
  r.env.GATE_SIGNING_KEY = Buffer.from(await globalThis.crypto.subtle.exportKey('pkcs8', kp.privateKey)).toString('base64');
  const ws = r.connect();
  await r.hello(ws, 'peer-0001', ON);
  const say = (o) => r.raw(ws, JSON.stringify(word(o)));
  await say();
  const led = await r.room._starLedgerOf(starLedgerId(SITE));
  assert.ok(led, 'the star’s ledger, made by its owner’s word at it');
  Object.assign(led, { p: P_WAVE, w: 1, wz: 3, kn: 0, ws: led.ec });
  const env = { ROOMS: world.ROOMS, EVENT_KILLS: mode };
  return { r, ws, say, led, tell: (kills) => tellEventKills(env, 'p1', kills) };
}

test('settings, star kills: a star’s foe is asked with its star and wave, and its master named as its chief', () => {
  const ask = (f) => readGsStand({ t: 'stand', n: 1, m: 7, p: [0, 0, 0], ld: 1, ...eventAsk(f) })?.event;
  assert.deepEqual(ask({ eventTag: starKillTag(SITE, 2) }), { k: `st.${N}.0.${PX}.${PY}.2`, r: EVENT_ROLE_PACK });
  assert.deepEqual(ask({ eventTag: starKillTag(SITE, 0), eventChief: true }), { k: `st.${N}.0.${PX}.${PY}.0`, r: EVENT_ROLE_NAMED });
});

test('settings, star kills: under server the wave’s deaths are the server’s kills of that wave, and the master’s fall holds the star; the owner’s word says neither', async (t) => {
  const { say, led, tell } = await star(t, 'server');
  assert.equal(await tell([kill(1, 1), kill(2, 2), kill(3, 1)]), 3, 'the star’s cell took them');
  assert.equal(led.kn, 2, 'two of wave 1; one stood for wave 2 counts nothing yet');
  await say({ kw: 1, kn: 3 });
  assert.equal(led.kn, 2, 'the owner’s word of three deaths moves nothing');
  await tell([kill(3, 1), kill(4, 1), kill(5, 1)]);
  assert.equal(led.kn, 3, 'one kill sent again counts nothing, and the wave stops at its size');
  Object.assign(led, { p: P_MASTER, ma: led.ec - STAR_MASTER_MIN_MS - 1000 });
  await say({ mf: 1 });
  assert.equal(led.p, P_MASTER, 'the owner’s word of the master’s fall holds nothing');
  await tell([kill(6, 0)]);
  assert.equal(led.p, P_MASTER, 'nor a foe of no wave that is not its master');
  await tell([kill(7, 0, { r: EVENT_ROLE_NAMED })]);
  assert.equal(led.p, P_HELD, 'the master’s kill on the server holds the star');
  assert.ok(led.said && led.rc['acct-peer-0001'], 'and its receipts are minted, its striker’s among them');
});

test('settings, star kills: a master the server saw fall before it stood its floor holds the star at the owner’s next word past it', async (t) => {
  const { say, led, tell } = await star(t, 'server');
  Object.assign(led, { p: P_MASTER, ma: led.ec });
  await tell([kill(1, 0, { r: EVENT_ROLE_NAMED })]);
  assert.deepEqual([led.p, led.sm], [P_MASTER, 1], 'too soon to hold: its fall is kept');
  led.ma = led.ec - STAR_MASTER_MIN_MS - 1000;
  await say({ mf: 0 });
  assert.equal(led.p, P_HELD, 'the next word past the floor holds it, whatever it says of the master');
});

test('settings, star kills: under log the owner’s word counts and the server’s kills are counted beside it', async (t) => {
  const { say, led, tell } = await star(t, 'log');
  await tell([kill(1, 1), kill(2, 1)]);
  assert.deepEqual([led.kn, led.sk?.kn], [0, 2], 'the word’s count, and the server’s two beside it');
  await say({ kw: 1, kn: 2 });
  assert.equal(led.kn, 2, 'the owner’s word counts');
  Object.assign(led, { p: P_MASTER, ma: led.ec - STAR_MASTER_MIN_MS - 1000 });
  await tell([kill(3, 0, { r: EVENT_ROLE_NAMED })]);
  assert.equal(led.p, P_MASTER, 'the master’s kill holds nothing under log');
});
