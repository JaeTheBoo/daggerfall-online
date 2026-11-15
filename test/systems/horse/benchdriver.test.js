// The forge's driver on a bench wagon's bench and the world's reins (systems/horse/benchDriver.js, world/wagonModels.js
// FORGE_REINS and forgeReinHands, scenes/horseCartPool.js driverDrawn and benchTeamOf): while a driver is drawn in the
// forge's seated look - mine by my sprite, a peer's by the walkers - the reins end at the forge's fists; any other
// driver's at the Morrowind body's hands. And the pool tells my sprite whether my wagon rolls (its team walking).
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { makeWorld } from '../../hccWorld.mjs';
import { createHorseCartPool } from '../../../src/scenes/horseCartPool.js';
import { TRANSPORT } from '../../../src/systems/horse/horseCartLaw.js';
import { HCC_WIRE_KIND } from '../../../src/systems/horse/horseCartWire.js';
import { FORGE_REINS, forgeReinHands } from '../../../src/world/wagonModels.js';
import { seatRigInput } from '../../../src/player/seatPose.js';
import { benchTeam } from '../../../src/systems/horse/benchView.js';
import { forgeDriver, noteForgeDriver, noteForgePeerDrivers } from '../../../src/systems/horse/benchDriver.js';

const rd = (p) => readFileSync(new URL(`../../../${p}`, import.meta.url), 'utf8');
const bakeOf = (kind) => JSON.parse(rd(`src/assets/wagons/${kind}.json`));
const flush = async () => { for (let i = 0; i < 8; i++) await new Promise((r) => setTimeout(r, 0)); };
const close = (a, b, eps, msg) => assert.ok(Math.abs(a - b) < eps, `${msg}: ${a} vs ${b}`);
const near = (a, b, msg) => a.forEach((v, k) => close(v, b[k], 1e-9, `${msg} [${k}]`));
const QUIET = { warn() {}, error() {}, info() {} };
const ART = { ensureStationary: () => true, ensureWalk() {}, hasWalk: () => true };
function fakeRenderer() {
  const r = { draws: [], meshes: [], batches: [] };
  r.createMesh = (model) => { const m = { model }; r.meshes.push(m); return m; };
  r.updateMeshVertices = () => {};
  r.destroyMesh = () => {};
  r.drawMesh = (gpu, m, remap, o) => r.draws.push({ gpu, o });
  r.uploadTexture = () => {};
  r.createBillboardBatch = () => { const b = { origin: [0, 0, 0] }; r.batches.push(b); return b; };
  r.destroyBillboardBatch = (b) => { r.batches = r.batches.filter((x) => x !== b); };
  return r;
}
/** My open wagon on the fake flat world, driven by a real pool: `roll(n)` drives on `n` steps of 10 cm, the pool's
 *  frame each step; `stand(n)` stands as many frames. */
async function myWagon(kind = 'openWagon') {
  const renderer = fakeRenderer();
  const pool = createHorseCartPool({ renderer, meshes: null, collider: () => null, now: () => 0, wagonKind: () => kind, bakedWagon: async (k) => bakeOf(k), log: QUIET, horses: () => 2 });
  pool.partsOf(kind); await flush();
  const world = makeWorld({ presentation: { ...pool.presentation, horseArt: ART } });
  pool.attach(world.rt);
  world.step(2);
  world.rt.tryUseTransport(TRANSPORT.Cart);
  world.step(2);
  const roll = (n) => { for (let i = 0; i < n; i++) { world.w.pos[2] += 0.1; world.step(); pool.frame(1 / 30, [0, 2, -5], 0); } };
  const stand = (n) => { for (let i = 0; i < n; i++) { world.step(); pool.frame(1 / 30, [0, 2, -5], 0); } };
  return { ...world, pool, roll, stand };
}

test('BENCHDRIVER1: who sits a bench as the forge\'s driver - mine by my sprite\'s word, a peer\'s by the walkers\' set read as it stands - and none until told', () => {
  try {
    assert.equal(forgeDriver(''), false);
    noteForgeDriver(true);
    assert.equal(forgeDriver(''), true, 'mine');
    assert.equal(forgeDriver('ann'), false, 'not every driver');
    const set = new Set(['ann']);
    noteForgePeerDrivers(set);
    assert.deepEqual([forgeDriver('ann'), forgeDriver('bob'), forgeDriver('')], [true, false, true]);
    set.clear();
    assert.equal(forgeDriver('ann'), false, 'the walkers\' own set, cleared a frame');
    noteForgeDriver(false);
    assert.equal(forgeDriver(''), false);
  } finally {
    noteForgeDriver(false);
    noteForgePeerDrivers(new Set());
  }
});

test('BENCHDRIVER2: the forge\'s fists - ahead of the seated feet, either side of the body\'s middle, over the footboard, the right a little over the left; turned with the seat, scaled by a race\'s height; never the Morrowind body\'s hands', () => {
  assert.deepEqual({ ...FORGE_REINS }, { ahead: 0.42, side: 0.13, up: 0.82, rightLift: 0.012 });
  const [l, r] = forgeReinHands([1, 2, 3], 0);
  near(l, [1 - 0.13, 2 + 0.82, 3 + 0.42], 'the left fist');
  near(r, [1 + 0.13, 2 + 0.82 + 0.012, 3 + 0.42], 'the right fist, a little over');
  const [tl, tr] = forgeReinHands([0, 0, 0], Math.PI / 2);
  near(tl, [0.42, 0.82, 0.13], 'turned: ahead along +x, the left to +z');
  near(tr, [0.42, 0.832, -0.13], 'and the right to -z');
  const [hl] = forgeReinHands([0, 0, 0], 0, 1.1);
  near(hl, [-0.13 * 1.1, 0.82 * 1.1, 0.42 * 1.1], 'a taller race reaches further');
  const solved = seatRigInput([0, 0, 0], 0, 0.72).req.hands;
  assert.notDeepEqual(l, solved.L.at, 'not the solved body\'s');
});

test('BENCHDRIVER3: my driven bench wagon - the pool tells whether it rolls (its team walking); my reins end at the solved body\'s hands until my sprite says it is the forge\'s driver, then at the forge\'s fists, grown with the rig under the Overworld', async () => {
  try {
    const world = await myWagon();
    world.roll(30);
    assert.equal(benchTeam().moving, true, 'rolling');
    world.stand(4);
    assert.equal(benchTeam().moving, false, 'stopped');
    world.roll(10);
    assert.equal(benchTeam().moving, true, 'rolling again');
    const seat = world.pool.driverSeat();
    const solved = seatRigInput(seat.feet, seat.yaw, seat.top).req.hands;
    near(seat.hands[0], solved.L.at, 'the solved body\'s left hand');
    near(seat.hands[1], solved.R.at, 'and its right');
    noteForgeDriver(true);
    world.roll(1);
    const forged = world.pool.driverSeat();
    const fists = forgeReinHands(forged.feet, forged.yaw);
    near(forged.hands[0], fists[0], 'the forge\'s left fist');
    near(forged.hands[1], fists[1], 'and its right');
    const reins = world.pool.harnessEnds('').filter((e) => e.kind === 'rein');
    assert.equal(reins.length, 2);
    near(reins[0].a, forged.hands[0], 'the left rein in the left fist');
    near(reins[1].a, forged.hands[1], 'the right rein in the right');
    world.pool.draw(undefined, null, { selfGrow: 10, grow: () => 10 });
    const grown = world.pool.driverDrawn('', { selfGrow: 10, grow: () => 10 });
    assert.ok(grown.g > 1, 'grown');
    const small = forgeReinHands(grown.feet, grown.yaw);
    small.forEach((q, i) => near(grown.hands[i], q.map((v, k) => grown.feet[k] + (v - grown.feet[k]) * grown.g), `fist ${i} grown about the feet`));
    noteForgeDriver(false);
    near(world.pool.driverSeat().hands[0], seatRigInput(world.pool.driverSeat().feet, world.pool.driverSeat().yaw, seat.top).req.hands.L.at, 'the word withdrawn: the solved body\'s again');
  } finally {
    noteForgeDriver(false);
  }
});

test('BENCHDRIVER4: another player driving their bench wagon - their reins end at the forge\'s fists while the walkers draw them seated in the forge\'s dress, else at the solved body\'s hands', async () => {
  const anchor = [0, 0.9, 10];
  const pool = createHorseCartPool({ renderer: fakeRenderer(), meshes: null, collider: () => null, now: () => 0, wagonKind: () => 'cart', bakedWagon: async (k) => bakeOf(k), log: QUIET, peerAnchor: () => anchor });
  pool.partsOf('openWagon'); await flush();
  pool.applyOwner('ann', { w: [HCC_WIRE_KIND.Trailing, 0, 1, 10 - 7.1, 0, 0, 0, 1, 0, 0], wk: 1 }, (q) => q, 0);
  for (let i = 0; i < 3; i++) pool.frame(1 / 30, [0, 2, -5]);
  try {
    const seat = pool.driverDrawn('ann');
    const solved = seatRigInput(seat.feet, seat.yaw, seat.top).req.hands;
    near(seat.hands[0], solved.L.at, 'drawn by no walker: the solved body\'s');
    noteForgePeerDrivers(new Set(['ann']));
    pool.frame(1 / 30, [0, 2, -5]);
    const forged = pool.driverDrawn('ann');
    const fists = forgeReinHands(forged.feet, forged.yaw);
    near(forged.hands[0], fists[0], 'seated in the dress: the forge\'s left fist');
    near(forged.hands[1], fists[1], 'and its right');
    const reins = pool.harnessEnds('ann').filter((e) => e.kind === 'rein');
    assert.equal(reins.length, 2);
    near(reins[0].a, fists[0], 'their left rein');
    assert.equal(forgeDriver(''), false, 'mine untouched');
  } finally {
    noteForgePeerDrivers(new Set());
  }
});
