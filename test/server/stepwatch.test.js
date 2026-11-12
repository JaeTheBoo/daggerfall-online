// The relay's step watch (server/src/stepWatch.js) against a real home: a room's poses judged, what they came to told
// to the character's home, and the home keeping it as flags. Nothing is refused or pulled back.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { watchStep, _stepsWaiting, STEP_TELL_MS } from '../../server/src/stepWatch.js';
import { worldRoom, PIXEL_UNITS } from '../../src/net/wire.js';
import { VAULT_KEY_HEADER } from '../../src/net/realm/vaultWire.js';
import { standHome } from '../homeHarness.mjs';

const settle = async () => {
  for (let n = 0; n < 20; n++) await new Promise((r) => setImmediate(r));
};
const pose = (x, more = {}) => ({ x, y: 0, z: 0, ...more });

test('step watch: a town\'s poses are judged, the counts are told to the home at most once a while, and the home keeps them as flags', async () => {
  const H = await standHome('log');
  H.env.MOVES = 'log';
  const room = { env: H.env };
  const a = { key: 'town:5:7', ci: H.a.character };
  const ws = {};
  watchStep(room, ws, a, pose(0), 1000);
  watchStep(room, ws, a, pose(10), 2000);
  await settle();
  assert.deepEqual([_stepsWaiting(ws).f, H.home.held.flags ?? null], [0, null], 'an honest run tells nothing');
  // ten times a run: counted and told at once, with nothing pulled back (the state stands where the pose says)
  watchStep(room, ws, a, pose(170), 3000);
  await settle();
  assert.deepEqual([H.home.held.flags, _stepsWaiting(ws).state.x], [{ 'log-step-jump': 1 }, 170]);
  // inside the wait the counts gather; the first pose after it tells them
  watchStep(room, ws, a, pose(210), 4000);
  watchStep(room, ws, a, pose(9000, { jp: 2 }), 5000);
  await settle();
  assert.deepEqual([H.home.held.flags, _stepsWaiting(ws).f, _stepsWaiting(ws).d], [{ 'log-step-jump': 1 }, 1, 1]);
  watchStep(room, ws, a, pose(9001), 3000 + STEP_TELL_MS);
  await settle();
  assert.deepEqual(H.home.held.flags, { 'log-step-jump': 1, 'log-step-fast': 1, 'log-step-told': 1 });
  assert.deepEqual([_stepsWaiting(ws).f, _stepsWaiting(ws).d], [0, 0]);
});

test('step watch: off unless the setting says log, and only a realm character\'s place room or the cell that covers its pose', async () => {
  const H = await standHome('log');
  const a = { key: 'town:5:7', ci: H.a.character };
  const far = (room, ws, at = a) => {
    watchStep(room, ws, at, pose(0), 1000);
    watchStep(room, ws, at, pose(9000), 2000);
    return _stepsWaiting(ws);
  };
  assert.equal(far({ env: H.env }, {}), null, 'the setting unset');
  H.env.MOVES = 'on';
  assert.equal(far({ env: H.env }, {}), null, 'a value the watch does not know');
  H.env.MOVES = 'log';
  assert.equal(far({ env: H.env }, {}, { ...a, key: 'chat:general' }), null, 'no place');
  assert.equal(far({ env: H.env }, {}, { key: a.key, ci: 'someone' }), null, 'no realm character');
  assert.equal(far({ env: H.env, _relayCfg: { moves: 'off' } }, {}), null, 'the hub\'s word stands over the var');
  // a world cell: its x and z are the map's units, and a halo's socket (the pose stands outside its cover) is not watched
  const cell = worldRoom(200, 200);
  const at = (px) => ({ x: px * PIXEL_UNITS + 100, y: 0, z: (499 - 200) * PIXEL_UNITS + 100 });
  const mine = {};
  watchStep({ env: H.env }, mine, { key: cell, ci: H.a.character }, at(200), 1000);
  watchStep({ env: H.env }, mine, { key: cell, ci: H.a.character }, { ...at(200), x: at(200).x + 400 }, 2000);
  assert.deepEqual([_stepsWaiting(mine).f, _stepsWaiting(mine).j], [0, 0], 'ten metres in a second, in units');
  const halo = {};
  watchStep({ env: H.env }, halo, { key: cell, ci: H.a.character }, at(900), 1000);
  assert.equal(_stepsWaiting(halo), null);
  await settle();
  assert.equal(H.home.held.flags ?? null, null);
});

test('step watch: the home keeps a tell only where the setting says log, and holds it to its shape', async () => {
  const H = await standHome('log');
  const ask = async (m) => (await H.env.CHARACTERS.get(H.a.character).fetch(new Request(`https://home/char/${H.a.character}`, { method: 'POST', headers: { 'content-type': 'application/json', [VAULT_KEY_HEADER]: H.env.VAULT_KEY }, body: JSON.stringify(m) }))).json();
  const tell = { t: 'steps', room: 'town:5:7', f: 2, j: 0, d: 1, o: 40, v: 31 };
  assert.deepEqual([await ask(tell), H.home.held.flags ?? null], [{ ok: false }, null], 'the setting unset');
  H.env.MOVES = 'log';
  assert.deepEqual([await ask(tell), H.home.held.flags], [{ ok: true }, { 'log-step-fast': 2, 'log-step-told': 1 }]);
  for (const bad of [{ ...tell, f: -1 }, { ...tell, room: 'nowhere' }, { ...tell, f: 0, d: 0 }, { ...tell, v: 1.5 }])
    assert.deepEqual(await ask(bad), { error: 'body' }, JSON.stringify(bad));
});
