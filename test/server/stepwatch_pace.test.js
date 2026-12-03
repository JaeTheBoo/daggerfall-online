// The relay's step watch and a journey's pace (server/src/stepWatch.js, src/net/realm/paceLaw.js) against real homes:
// the pace a pose says counts for no more than its room allows, a body aboard a boat is judged, and a body another
// carries is explained by that one and by no word of its own page.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { watchStep, _stepsWaiting, STEP_TELL_MS } from '../../server/src/stepWatch.js';
import { leapBookHeld } from '../../server/src/homeLeap.js';
import { STEP_GRACE_MS, STEP_PACE_MAX } from '../../src/net/realm/stepLaw.js';
import { TOWN_PACE } from '../../src/net/realm/paceLaw.js';
import { worldRoom, PIXEL_UNITS } from '../../src/net/wire.js';
import { standHome } from '../homeHarness.mjs';

const settle = async () => {
  for (let n = 0; n < 60; n++) await new Promise((r) => setImmediate(r));
};
const CELL = worldRoom(200, 200);
/** A pose in that cell, `m` metres east of pixel 200's corner (and `off` metres north of the line). */
const road = (m, more = {}, off = 0) => ({ x: 200 * PIXEL_UNITS + m * 40, y: 0, z: (499 - 200) * PIXEL_UNITS + 100 + off * 40, ...more });
const street = (m, more = {}) => ({ x: m, y: 0, z: 0, ...more });
const flags = (H) => H.home.held.flags ?? null;
/** A run of `n` poses `ms` apart from `t0`, each `step` metres on, through `say`; then one a grace later, to count. */
const run = (say, { n = 12, ms = 100, step, t0 = 1000 }) => {
  for (let i = 0; i <= n; i++) say(i * step, t0 + i * ms);
  say(n * step + 1, t0 + n * ms + STEP_GRACE_MS + STEP_TELL_MS);
};

test('step watch: a journey\'s pace counts for no more than its room allows', async () => {
  const H = await standHome('log');
  H.env.MOVES = 'log';
  const room = { env: H.env };
  const a = (key) => ({ key, ci: H.a.character });
  // on the road: four hundred metres a second at the pace of a journey is a journey
  const cell = {};
  run((m, t) => watchStep(room, cell, a(CELL), road(m, { tv: 100 }), t), { step: 40 });
  await settle();
  assert.deepEqual([_stepsWaiting(cell).cap, _stepsWaiting(cell).j + _stepsWaiting(cell).f, flags(H)], [STEP_PACE_MAX, 0, null]);
  // in a town: its streets' pace and no more
  const town = {};
  run((m, t) => watchStep(room, town, a('town:5:7'), street(m, { tv: 100 }), t), { step: 6 });
  await settle();
  assert.deepEqual([_stepsWaiting(town).cap, flags(H)], [TOWN_PACE, null], 'sixty metres a second on its streets');
  const raced = {};
  run((m, t) => watchStep(room, raced, a('town:5:7'), street(m, { tv: 100 }), t), { step: 40 });
  await settle();
  assert.ok(flags(H)?.['log-step-fast'] || flags(H)?.['log-step-jump'], `a road\'s pace in a town is not its own: ${JSON.stringify(flags(H))}`);
  // in a dungeon no journey runs: the word counts for nothing
  const before = JSON.stringify(flags(H));
  const deep = {};
  run((m, t) => watchStep(room, deep, a('dungeon:m187'), street(m, { tv: 100 }), t), { step: 1.2 });
  await settle();
  assert.deepEqual([_stepsWaiting(deep).cap, JSON.stringify(flags(H))], [1, before], 'a walk, whatever the page says');
  const dash = {};
  run((m, t) => watchStep(room, dash, a('dungeon:m187'), street(m, { tv: 100 }), t), { step: 6 });
  await settle();
  assert.notEqual(JSON.stringify(flags(H)), before, 'sixty metres a second in a dungeon');
});

test('step watch: a body aboard a boat is judged, as one that flies', async () => {
  const H = await standHome('log');
  H.env.MOVES = 'log';
  const room = { env: H.env };
  const a = { key: CELL, ci: H.a.character };
  const deck = { ab: ['x', 0, [0, 0, 0]] };
  const sail = {};
  run((m, t) => watchStep(room, sail, a, road(m, deck), t), { step: 5 });
  await settle();
  assert.equal(flags(H), null, 'fifty metres a second under sail');
  const skim = {};
  run((m, t) => watchStep(room, skim, a, road(m, deck), t), { step: 40 });
  await settle();
  assert.ok(flags(H)?.['log-step-fast'] || flags(H)?.['log-step-jump'], 'four hundred, with only the word that it is aboard');
});

test('step watch: a wagon\'s rider is carried by its driver - and two bodies never explain each other', async () => {
  const H = await standHome('log');
  H.env.MOVES = 'log';
  const B = await standHome('log', {}, { beside: H, name: 'Brenna' });
  const socks = [];
  const room = { env: H.env, state: { getWebSockets: () => socks } };
  const driver = {}, rider = {};
  socks.push(driver, rider);
  const drive = (m, t, more = { tv: 100 }) => watchStep(room, driver, { key: CELL, ci: H.a.character }, road(m, more), t);
  const ride = (m, t) => watchStep(room, rider, { key: CELL, ci: B.a.character }, road(m, {}, 5), t);
  // the driver's journey runs at its pace; the rider's page runs no journey and says none, half a beat behind
  for (let i = 0; i <= 12; i++) {
    drive(i * 40, 1000 + i * 100);
    ride(i * 40, 1050 + i * 100);
  }
  drive(12 * 40 + 1, 2200 + STEP_GRACE_MS + STEP_TELL_MS);
  ride(12 * 40 + 1, 2250 + STEP_GRACE_MS + STEP_TELL_MS);
  await settle();
  const w = _stepsWaiting(rider);
  assert.deepEqual([w.f, w.j, w.held.length, w.ridePace, flags(H), flags(B)], [0, 0, 0, 100, null, null]);
  assert.ok(w.rode > 0, 'carried');
  // what the rider's home hears of its place carries the driver's pace, so the ground it covered is explained
  assert.equal(leapBookHeld(B.home.held).s[0], 200);
  // the driver halts and the rider runs on alone at that speed: nobody carries it
  for (let i = 1; i <= 12; i++) {
    drive(481, 30_000 + i * 100, {});
    ride(481 + i * 40, 30_050 + i * 100);
  }
  ride(481 + 12 * 40 + 1, 31_250 + STEP_GRACE_MS + STEP_TELL_MS);
  await settle();
  assert.ok(flags(B)?.['log-step-fast'] || flags(B)?.['log-step-jump'], `alone: ${JSON.stringify(flags(B))}`);
  assert.equal(flags(H), null);
});

test('step watch: two bodies that both run past their pace do not carry each other', async () => {
  const H = await standHome('log');
  H.env.MOVES = 'log';
  const B = await standHome('log', {}, { beside: H, name: 'Brenna' });
  const socks = [];
  const room = { env: H.env, state: { getWebSockets: () => socks } };
  const one = {}, two = {};
  socks.push(one, two);
  for (let i = 0; i <= 12; i++) {
    watchStep(room, one, { key: CELL, ci: H.a.character }, road(i * 40), 1000 + i * 100);
    watchStep(room, two, { key: CELL, ci: B.a.character }, road(i * 40, {}, 5), 1050 + i * 100);
  }
  watchStep(room, one, { key: CELL, ci: H.a.character }, road(481), 2200 + STEP_GRACE_MS + STEP_TELL_MS);
  watchStep(room, two, { key: CELL, ci: B.a.character }, road(481, {}, 5), 2250 + STEP_GRACE_MS + STEP_TELL_MS);
  await settle();
  for (const X of [H, B]) assert.ok(flags(X)?.['log-step-fast'] || flags(X)?.['log-step-jump'], JSON.stringify(flags(X)));
  // and a character's second socket carries nothing of its own
  const again = [], mine = {}, also = {};
  again.push(mine, also);
  const lone = { env: H.env, state: { getWebSockets: () => again } };
  const C = await standHome('log', {}, { beside: H, name: 'Corwin' });
  for (let i = 0; i <= 12; i++) {
    watchStep(lone, mine, { key: CELL, ci: C.a.character }, road(i * 40, { tv: 100 }), 1000 + i * 100);
    watchStep(lone, also, { key: CELL, ci: C.a.character }, road(i * 40, {}, 5), 1050 + i * 100);
  }
  assert.equal(_stepsWaiting(also).rode, -Infinity);
});
