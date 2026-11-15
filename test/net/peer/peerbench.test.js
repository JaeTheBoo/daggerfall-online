// Another player driving their bench wagon, as the walkers draw them (net/peer/peerRiders.js createPeerWalkers, the cart
// pool's glue: `bench` 2 on their seat, faced down it): in the forge's dress they sit in its seated look - stopped, or
// rolling while their move bit says they drive on - and the world's reins end at its fists (systems/horse/benchDriver.js).
// With no seated look they stand on the footboard as before. The pictures here are the tests' own.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createPeerWalkers, createEotbArt } from '../../../src/net/peer/peerRiders.js';
import { createPeerDressings, peerPerson } from '../../../src/net/peer/peerDress.js';
import { dressedLookOf, _resetDressed } from '../../../src/systems/studioArt/forgeDressed.js';
import { forgeDriver, noteForgePeerDrivers } from '../../../src/systems/horse/benchDriver.js';
import { MOBILE_TYPES } from '../../../src/characters/mobile/mobileTypes.js';
import { EQUIP_SLOTS } from '../../../src/systems/equip.js';
import { benchArchives } from '../../benchLanded.mjs';

const kit = Object.assign([], { [EQUIP_SLOTS.RightHand]: { templateIndex: 120, material: 0 } });
const settle = () => new Promise((done) => setTimeout(done, 5));
const look = { gender: 'male', items: [] };
/** A walker glued onto their bench by the cart pool (horseCartPool.js driverGlue): seated, no mount, their pace still. */
const glued = { bench: 2, st: 14, rd: 0, deck: [0, 0, -1], deckKey: 'wagon:p:driver' };

/** The walkers over a fake art store: standing in `standing`'s dress, seated in `seated`'s (null: no seated look). */
function walkersOf(standing, seated) {
  const got = (/** @type {number | null} */ archive) => (archive == null ? null : { archive, base: 488, mobileType: MOBILE_TYPES.Warrior, gender: 'male' });
  const dressings = createPeerDressings({ lane: 'walker', compose: async () => 1, archiveOf: () => got(standing) });
  const benchDressings = createPeerDressings({ lane: 'bench', compose: async () => 1, archiveOf: (/** @type {any} */ p) => (p?.seated ? got(seated) : null) });
  const art = createEotbArt({ renderer: { uploadTexture() {}, createBillboardBatch: (archive, record, size) => ({ archive, record, size, origin: [0, 0, 0] }), destroyBillboardBatch() {} },
    urlFor: (key) => `u:${key}`, decode: async () => ({ width: 50, height: 110, colors: new Uint32Array(50 * 110) }) });
  const walkers = createPeerWalkers({ art, layeredAll: () => true, dressings, benchDressings });
  const peer = (o) => ({ id: 'p', look, shown: { x: 4, y: 3, z: 9, yaw: 1.2, pitch: 0, mv: 0, wd: 0, an: 0, sr: 0, cn: 0, ar: 0, ...o } });
  /** `n` frames of `dt` with the walker's pose `o`; the frames its sprite drew on the way. */
  const sync = async (o, n = 4, dt = 0.01) => {
    const drawn = [];
    for (let i = 0; i < n; i++) {
      walkers.sync([peer(o)], (p) => [p.x, p.y, p.z], { eye: [4, 1, 20], dt });
      await settle();
      const r = walkers.walkers.get('p');
      if (r?.sprite) drawn.push({ ...r.sprite });
    }
    return { r: walkers.walkers.get('p'), drawn };
  };
  return { sync, destroy: () => walkers.destroy() };
}

test('PEERBENCH1: a walker\'s person on the bench is seated, both fists on the reins, its way of holding its kit its own', () => {
  const seated = peerPerson(look, { seated: true });
  assert.deepEqual([seated.seated, seated.lead, seated.paired], [true, 'R', false]);
  assert.notEqual(seated.kit, peerPerson(look, {}).kit, 'keyed apart from the standing');
  assert.notEqual(seated, peerPerson(look, { mounted: true }), 'and from the saddle');
});

test('PEERBENCH2: glued onto their bench in the forge\'s dress, they sit in the seated look - still, then rolling round its frames while their move bit says they drive on - faced down the seat as the glue turned them, at the seat\'s feet, their fists holding the world\'s reins; stood up, the standing look', async () => {
  _resetDressed();
  const views = [];
  let ws = null;
  try {
    const { standing, seated } = benchArchives(kit);
    ws = walkersOf(standing, seated);
    const still = await ws.sync(glued);
    const animOf = (/** @type {any} */ s) => dressedLookOf(s.archive - 1)?.own?.[s.record]?.anim;
    assert.equal(still.r.sprite.archive, seated + 1, 'the seated look\'s own moves');
    assert.equal(animOf(still.r.sprite), 'benchidle', 'stopped');
    assert.equal(still.r.batch.origin[1], 3, 'at the seat\'s feet');
    assert.equal(forgeDriver('p'), true, 'their fists hold the reins');
    views.push(still.r.sprite.view);
    const rolling = await ws.sync({ ...glued, mv: 1 }, 10, 0.1);
    const after = rolling.drawn.slice(1);
    assert.ok(after.every((s) => animOf(s) === 'benchdrive'), `rolling: ${after.map(animOf)}`);
    assert.ok(new Set(after.map((s) => s.frame)).size >= 3, `round its frames: ${after.map((s) => s.frame)}`);
    const afoot = await ws.sync({});
    assert.equal(afoot.r.sprite.archive, standing + 1, 'stood up: the standing look');
    assert.equal(animOf(afoot.r.sprite), 'idle');
    assert.equal(afoot.r.sprite.view, views[0], 'the same heading, the same view: the glue\'s yaw is the facing');
    assert.equal(forgeDriver('p'), false, 'and no driver\'s fists');
  } finally {
    ws?.destroy();
    noteForgePeerDrivers(new Set());
    _resetDressed();
  }
});

test('PEERBENCH3: with no seated look (the strips not landed, the art off) a glued driver stands on the footboard in the standing look as before, and their reins are the solved body\'s', async () => {
  _resetDressed();
  let ws = null;
  try {
    const { standing } = benchArchives(kit);
    ws = walkersOf(standing, null);
    const onBench = await ws.sync({ ...glued, mv: 1 });
    const animOf = (/** @type {any} */ s) => dressedLookOf(s.archive - 1)?.own?.[s.record]?.anim;
    assert.equal(onBench.r.sprite.archive, standing + 1);
    assert.equal(animOf(onBench.r.sprite), 'idle', 'standing still on it');
    assert.equal(forgeDriver('p'), false);
    const off = await ws.sync({ mv: 0 });
    assert.deepEqual([off.r.sprite.record, off.r.sprite.frame, off.r.sprite.view], [onBench.r.sprite.record, onBench.r.sprite.frame, onBench.r.sprite.view], 'the frame it stands in off the bench');
  } finally {
    ws?.destroy();
    noteForgePeerDrivers(new Set());
    _resetDressed();
  }
});
