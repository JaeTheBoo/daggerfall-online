// A home's leap ledger (server/src/homeLeap.js, src/net/realm/leapLaw.js) against real rooms, a real home and the
// real judge: where a character stands is kept, a landing nothing explains is counted as a warp, and a journey, a
// portal a stone opened, an anchor and a death each explain one. Nothing is refused or pulled back.
import { test } from 'node:test';
import { existsSync } from 'node:fs';
import assert from 'node:assert/strict';
import { watchStep } from '../../server/src/stepWatch.js';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { judgePlaceFiles } from '../../game-server/src/judgePlaces.js';
import { longitudeLatitudeToMapPixel } from '../../src/formats/mapsFile.js';
import { portalHubInternal, PORTAL_OPENED_PATH, PORTAL_THROUGH_PATH } from '../../server/src/portalRing.js';
import { askPlace, _placesForgotten } from '../../server/src/homePace.js';
import { leapBookHeld } from '../../server/src/homeLeap.js';
import { PLACE_KIND, LEAP_STONE_TEMPLATE, LEAP_PORTAL_MS, LEAP_NEAR_PX } from '../../src/net/realm/leapLaw.js';
import { STEP_PACE_MS } from '../../src/net/realm/stepLaw.js';
import { heldOf } from '../../src/net/realm/heldClock.js';
import { JUDGE_KEY_HEADER } from '../../src/net/realm/actKinds.js';
import { worldRoom, PIXEL_UNITS } from '../../src/net/wire.js';
import { VAULT_KEY_HEADER } from '../../src/net/realm/vaultWire.js';
import { standHome, skew } from '../homeHarness.mjs';

const settle = async () => {
  for (let n = 0; n < 60; n++) await new Promise((r) => setImmediate(r));
};
// A place room stands at the pixel MAPS.BSA gives, so the test of that reads the game's files and waits for them.
const ARENA2 = process.env.ARENA2_PATH;
const skipWithoutFiles = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const judgeCtx = await judgeSetup({ arena2: ARENA2 });
const judged = (/** @type {any} */ body) => judgeBody(new TextEncoder().encode(JSON.stringify(body)), judgeCtx).body;
/** The real judge behind a home's environment, as the relay reaches the game server's. */
const withJudge = (/** @type {any} */ env) =>
  Object.assign(env, {
    GS_JUDGE_KEY: 'k'.repeat(40),
    JUDGE: { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), judgeCtx).body) },
  });
/** A hub that keeps the open portals, as the relay's social room does. */
const withHub = (/** @type {any} */ env) => {
  const hub = {};
  env.ROOMS = { idFromName: (/** @type {string} */ n) => n, get: () => ({ fetch: (/** @type {Request} */ req) => portalHubInternal(hub, new URL(req.url).pathname, req) }) };
  return hub;
};
/** One internal ask of a character's home, as a room makes it. */
const ask = async (/** @type {any} */ H, /** @type {any} */ m) =>
  (await H.env.CHARACTERS.get(H.a.character).fetch(new Request(`https://home/char/${H.a.character}`, { method: 'POST', headers: { 'content-type': 'application/json', [VAULT_KEY_HEADER]: H.env.VAULT_KEY }, body: JSON.stringify(m) }))).json();
/** A pose in the world cell that holds map pixel (px, py), `m` metres east of the pixel's corner. */
const cellPose = (px, py, m = 2, more = {}) => ({ x: px * PIXEL_UNITS + m * 40, y: 0, z: (499 - py) * PIXEL_UNITS + 100, ...more });
/** A socket of `H`'s character in the cell of pixel (px, py), with its first pose said there. */
const stands = async (H, px, py, t = 1000) => {
  const ws = {};
  const a = { key: worldRoom(px, py), ci: H.a.character };
  watchStep({ env: H.env }, ws, a, cellPose(px, py), t);
  await settle();
  return { ws, a };
};
const spot = (H) => leapBookHeld(H.home.held)?.s ?? null;
const warps = (H) => H.home.held.flags?.['log-step-warp'] ?? 0;
const stone = (n) => ({ templateIndex: LEAP_STONE_TEMPLATE, group: 'UselessItems2', name: 'Portal Stone', stackCount: n });

test('leap ledger: a room\'s first pose, a body\'s place as it moves and a declared jump reach the home, and what nothing explains is a warp', async () => {
  const H = await standHome('log');
  H.env.MOVES = 'log';
  const room = { env: H.env };
  // the first place the home hears is where the character stands
  const one = await stands(H, 200, 200);
  assert.deepEqual([spot(H), warps(H)], [[200, 200], 0]);
  // it walks: its place is said again each while, and a pixel on is near
  watchStep(room, one.ws, one.a, cellPose(200, 200, 12), 2000);
  watchStep(room, one.ws, one.a, cellPose(201, 200, 5), 1000 + STEP_PACE_MS);
  await settle();
  assert.deepEqual([spot(H), warps(H)], [[201, 200], 0]);
  // a socket's first pose across the map, with nothing to explain it
  const two = await stands(H, 520, 340);
  assert.deepEqual([spot(H), warps(H)], [[520, 340], 1]);
  // a declared jump of a few metres is a door or a ladder: the home is not asked
  watchStep(room, two.ws, two.a, cellPose(520, 340, 40, { jp: 1 }), 2000);
  await settle();
  assert.equal(warps(H), 1);
  // a declared jump of five kilometres inside the one cell: the page's word alone
  watchStep(room, two.ws, two.a, cellPose(520, 340, 5000, { jp: 2 }), 3000);
  await settle();
  assert.deepEqual([spot(H), warps(H)], [[526, 340], 2]);
  // a death the pose said, and the wake at a haven some pixels off
  watchStep(room, two.ws, two.a, cellPose(520, 340, 5001, { dd: 1 }), 4000);
  await settle();
  assert.deepEqual(leapBookHeld(H.home.held).d.slice(0, 2), [526, 340]);
  await stands(H, 560, 350);
  assert.deepEqual([spot(H), warps(H)], [[560, 350], 2], 'explained by the death');
  // the setting off: the home keeps nothing
  H.env.MOVES = 'off';
  await ask(H, { t: 'pace', room: worldRoom(10, 10), k: 'first', at: [10, 10] });
  await settle();
  assert.deepEqual([spot(H), warps(H)], [[560, 350], 2]);
  // the spot rides the save, so the next sitting starts from it
  H.env.MOVES = 'log';
  const page = await H.checkpoint(H.kept());
  assert.deepEqual(page.held.lp.s, [560, 350]);
});

test('leap ledger: a place room stands at the pixel the game\'s files give it, asked of the judge once', { skip: skipWithoutFiles }, async () => {
  _placesForgotten();
  const { maps } = judgePlaceFiles(String(ARENA2));
  const place = (region, index) => {
    const row = maps.getRegion(region).mapTable[index];
    const p = longitudeLatitudeToMapPixel(row.longitude, row.latitude);
    return { room: `town:m${row.mapId >>> 0}`, at: [p.x, p.y] };
  };
  const here = place(17, 0);
  const there = place(20, 0);
  assert.ok(Math.hypot(here.at[0] - there.at[0], here.at[1] - there.at[1]) > 40, 'two places far apart');
  assert.deepEqual(judged({ k: PLACE_KIND, room: here.room }), { ok: true, at: here.at });
  assert.deepEqual(judged({ k: PLACE_KIND, room: 'town:m4294967295' }), { ok: false, why: 'place' });
  assert.deepEqual(judged({ k: PLACE_KIND, room: 'town:5:7' }), { ok: false, why: 'place' });
  assert.deepEqual(judged({ k: PLACE_KIND }), { ok: false, why: 'place' });
  const H = await standHome('log');
  H.env.MOVES = 'log';
  withJudge(H.env);
  let asks = 0;
  const real = H.env.JUDGE.fetch;
  H.env.JUDGE.fetch = (req) => (asks++, real(req));
  assert.deepEqual(await askPlace(H.env, here.room), here.at);
  assert.deepEqual(await askPlace(H.env, here.room), here.at);
  assert.equal(await askPlace(H.env, 'town:5:7'), null);
  assert.equal(await askPlace(H.env, 'town:5:7'), null);
  assert.equal(asks, 2, 'each room once');
  // on the road by the town, then in its room: near. Then in a town far off: a warp
  await stands(H, here.at[0] + 1, here.at[1]);
  const town = (room) => watchStep({ env: H.env }, {}, { key: room, ci: H.a.character }, { x: 10, y: 0, z: 10 }, 1000);
  town(here.room);
  await settle();
  assert.deepEqual([spot(H), warps(H)], [here.at, 0]);
  town(there.room);
  await settle();
  assert.deepEqual([spot(H), warps(H)], [there.at, 1]);
  // a room the files do not place is not judged, and the character stands where it stood
  town('town:5:7');
  await settle();
  assert.deepEqual([spot(H), warps(H)], [there.at, 1]);
});

test('leap ledger: a portal is opened with a stone the home holds, and its far end explains the landing of whoever steps through', async () => {
  const H = await standHome('log', { items: [stone(2)] });
  H.env.MOVES = 'log';
  const hub = withHub(H.env);
  await stands(H, 200, 200);
  await H.send({ t: 'portal', q: 1, n: 1, to: [640, 90] });
  assert.deepEqual(H.ws.last('portaled'), { t: 'portaled', q: 1, ok: true });
  assert.equal(H.kept().items.find((it) => it.templateIndex === LEAP_STONE_TEMPLATE).stackCount, 1, 'spent on the home\'s copy');
  assert.deepEqual(leapBookHeld(H.home.held).p.slice(0, 2), [640, 90]);
  // the save the page took before it spent the stone still holds two: the stone leaves it, and nothing is counted
  const stale = await H.checkpoint({ ...H.kept(), items: [stone(2)] });
  assert.equal(stale.items.find((it) => it.templateIndex === LEAP_STONE_TEMPLATE).stackCount, 1);
  const next = await H.checkpoint({ ...H.kept(), items: [stone(1)] });
  assert.equal(next.items.find((it) => it.templateIndex === LEAP_STONE_TEMPLATE).stackCount, 1);
  assert.equal(H.home.held.flags ?? null, null, 'no rule of the pack spoke');
  // the opener lands at the far end
  await stands(H, 641, 91);
  assert.deepEqual([spot(H), warps(H)], [[641, 91], 0]);
  // another traveller, standing by the portal, steps through it: the hub holds it open from there to there
  const B = await standHome('log', {}, { beside: H, name: 'Brenna' });
  await stands(B, 201, 199);
  await stands(B, 640, 90);
  assert.deepEqual([spot(B), warps(B)], [[640, 90], 0]);
  // one that stood nowhere near it does not
  const C = await standHome('log', {}, { beside: H, name: 'Corwin' });
  await stands(C, 300, 300);
  await stands(C, 640, 90);
  assert.equal(warps(C), 1);
  // the hub's own doors: near both ends, and for its while
  const door = async (path, body, now) => (await portalHubInternal(hub, path, new Request('https://relay.internal/', { method: 'POST', body: JSON.stringify(body) }), now)).json();
  const t = Date.now();
  assert.deepEqual(await door(PORTAL_THROUGH_PATH, { o: [200 + LEAP_NEAR_PX, 200], to: [640, 90 - LEAP_NEAR_PX] }, t), { ok: true, through: true });
  assert.deepEqual(await door(PORTAL_THROUGH_PATH, { o: [200 + LEAP_NEAR_PX + 1, 200], to: [640, 90] }, t), { ok: true, through: false });
  assert.deepEqual(await door(PORTAL_THROUGH_PATH, { o: [640, 90], to: [200, 200] }, t), { ok: true, through: false }, 'a portal leads one way');
  assert.deepEqual(await door(PORTAL_THROUGH_PATH, { o: [200, 200], to: [640, 90] }, t + LEAP_PORTAL_MS + 1), { ok: true, through: false });
  assert.equal((await portalHubInternal(hub, PORTAL_OPENED_PATH, new Request('https://relay.internal/', { method: 'POST', body: '{"o":[1],"to":[2,3]}' }))).status, 400);
  // the opener's own word lapses too
  skew.ms += LEAP_PORTAL_MS + 1000;
  await stands(H, 200, 200);
  await stands(H, 640, 90);
  assert.equal(warps(H), 2, 'back, and there again with no portal');
});

test('leap ledger: no stone opens no portal, and a word the home cannot read is refused', async () => {
  const H = await standHome('log');
  H.env.MOVES = 'log';
  withHub(H.env);
  await stands(H, 200, 200);
  await H.send({ t: 'portal', q: 1, n: 0, to: [640, 90] });
  assert.deepEqual(H.ws.last('portaled'), { t: 'portaled', q: 1, ok: false, why: 'stone' });
  assert.deepEqual(H.home.held.flags, { 'log-step-stone': 1 });
  await stands(H, 640, 90);
  assert.equal(warps(H), 1, 'the landing has nothing to explain it');
  for (const bad of [{ t: 'portal', q: 2, n: 0, to: [640] }, { t: 'portal', q: 2, to: [640, 90] }, { t: 'portal', q: 2, n: 0, to: [640.5, 90] }]) {
    await H.send(bad);
    assert.deepEqual(H.ws.last('portaled'), { t: 'portaled', q: 2, ok: false, why: 'shape' }, JSON.stringify(bad));
  }
  H.env.MOVES = 'off';
  await H.send({ t: 'portal', q: 3, n: 0, to: [640, 90] });
  assert.deepEqual(H.ws.last('portaled'), { t: 'portaled', q: 3, ok: false, why: 'off' });
});

test('leap ledger: the anchor a save holds is the book\'s only where the character stood as it laid it', async () => {
  const H = await standHome('log');
  H.env.MOVES = 'log';
  await stands(H, 200, 200);
  const anchor = (x, y) => ({ worldContext: 0, mode: 'world-exterior', pixel: { x, y }, nativeX: 0, nativeZ: 0, y: 0 });
  const flags = () => H.home.held.flags?.['log-step-anchor'] ?? 0;
  // the one it held before the home kept any is taken as it stands
  await H.checkpoint({ ...H.kept(), anchorPosition: anchor(640, 90) });
  assert.deepEqual([leapBookHeld(H.home.held).a, flags()], [[640, 90], 0]);
  // a new one laid far from where it stands is the page's word: counted once, and the book keeps the last it saw
  await H.checkpoint({ ...H.kept(), anchorPosition: anchor(900, 900) });
  await H.checkpoint({ ...H.kept(), anchorPosition: anchor(900, 900) });
  assert.deepEqual([leapBookHeld(H.home.held).a, flags()], [[640, 90], 1]);
  await stands(H, 900, 900);
  assert.equal(warps(H), 1, 'a recall to it is a warp');
  // a recall to the anchor the book holds is explained
  await stands(H, 640, 91);
  assert.equal(warps(H), 1);
  // one laid where it stands is taken
  await H.checkpoint({ ...H.kept(), anchorPosition: anchor(641, 91) });
  assert.deepEqual([leapBookHeld(H.home.held).a, flags()], [[641, 91], 1]);
});

test('leap ledger: a journey the home keeps explains the landing where it ends', async () => {
  const H = await standHome('log');
  H.env.MOVES = 'log';
  Object.assign(H.env, {
    GS_JUDGE_KEY: 'jk',
    JUDGE: {
      fetch: async (/** @type {Request} */ req) => {
        if (req.headers.get(JUDGE_KEY_HEADER) !== 'jk') return new Response('{}', { status: 404 });
        const body = await req.json();
        return Response.json(body.k === 'journey' ? { ok: true, set: {}, own: { c: -13 }, hm: 600 } : { ok: false, why: 'judge' });
      },
    },
  });
  await ask(H, { t: 'seat', room: worldRoom(50, 70), on: true });
  await stands(H, 50, 70);
  await H.send({ t: 'do', n: 1, k: 'journey', a: { to: [420, 160], o: [50, 70], sp: 0, inn: 0, ship: 0, w: 0, i: '0000000000000011' } });
  assert.equal(H.ws.last('did')?.ok, true, JSON.stringify(H.ws.last('did')));
  assert.deepEqual(heldOf(H.home.held.heldClock)?.lp?.j?.slice(0, 2), [420, 160]);
  assert.deepEqual(H.kept().held.lp.j.slice(0, 2), [420, 160], 'kept with the save');
  await stands(H, 421, 159);
  assert.deepEqual([spot(H), warps(H)], [[421, 159], 0]);
  // a landing anywhere else is not the journey's
  await stands(H, 100, 400);
  assert.equal(warps(H), 1);
});
