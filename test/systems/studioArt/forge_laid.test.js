// A laid frame (a death's, a body fallen) is moved down its canvas until the body lies on its bottom row
// (forgeLayers.js laidOnGround). Everything drawn of the frame moves with it: its weapon, its spark, its depth, and the
// points the forge wrote of its cell (forgePoints.js), so a cape or an aura piece lies on the body, not over it.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import LOOKS from '../../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import MALE from '../../../src/systems/studioArt/forgePoints-male.json' with { type: 'json' };
import { laidOnGround, buildKeptHeld } from '../../../src/systems/studioArt/forgeLayers.js';
import { keepDepth, depthKept, clearDepth } from '../../../src/systems/studioArt/forgeDepth.js';
import { clearHeld, heldKept } from '../../../src/systems/studioArt/forgeHeld.js';
import { forgeFramePoints, forgePointsTable } from '../../../src/systems/studioArt/forgePoints.js';
import { forgeMovesArchive, FORGE_MOVES } from '../../../src/systems/studioArt/forgeMoves.js';

/** A 2 x 4 frame: its body on rows 0 and 1, nothing under it; each mask marks row 1. */
function frame() {
  const width = 2, height = 4, data = new Uint8Array(width * height * 4);
  for (let i = 0; i < width * 2; i++) data[i * 4 + 3] = 255;
  const row1 = () => Uint8Array.from([0, 0, 1, 1, 0, 0, 0, 0]);
  return { width, height, data, held: row1(), light: row1(), depth: Uint8Array.from([0, 0, 140, 140, 0, 0, 0, 0]) };
}

test('FL1: a laid frame moves its weapon, its spark and its depth down with its picture, and says by how much; any other frame is as it was', () => {
  const pic = laidOnGround('death', frame());
  assert.equal(pic.gap, 2, 'two rows under the body');
  assert.deepEqual([...pic.held], [0, 0, 0, 0, 0, 0, 1, 1], 'the weapon on the body\'s new last row');
  assert.deepEqual([...pic.light], [0, 0, 0, 0, 0, 0, 1, 1], 'the spark too');
  assert.deepEqual([...pic.depth], [0, 0, 0, 0, 0, 0, 140, 140], 'and the depth');
  assert.equal(pic.data[(3 * 2) * 4 + 3], 255, 'the picture itself');
  const walking = laidOnGround('walk', frame());
  assert.equal(walking.gap, undefined);
  assert.deepEqual([...walking.depth], [0, 0, 140, 140, 0, 0, 0, 0], 'a standing frame stays');
  assert.equal(laidOnGround('fallen', { ...frame(), data: new Uint8Array(32) }).gap, undefined, 'nothing drawn: nothing moved');
});

test('FL2: the texture door\'s build keeps a laid frame\'s depth with its gap, and the frame\'s points move down by it - once, however often asked', async () => {
  clearDepth();
  clearHeld();
  await buildKeptHeld(5, 1, 2, Promise.resolve(laidOnGround('death', frame())));
  assert.equal(depthKept(5, 1, 2).gap, 2);
  assert.deepEqual([...heldKept(5, 1, 2).held], [0, 0, 0, 0, 0, 0, 1, 1]);
  forgePointsTable('male', () => MALE);
  await new Promise((r) => setTimeout(r, 0));
  const base = Number(Object.entries(LOOKS.looks).find(([, look]) => look.body === 'male' && look.own?.[FORGE_MOVES.death])[0]);
  const own = /** @type {number} */ (forgeMovesArchive(base)), record = FORGE_MOVES.death;
  const before = forgeFramePoints(own, record, 0, 0.8);
  assert.ok(before, 'the death\'s first frame has points');
  const ys = Array.from({ length: before.pts.length / 4 }, (_, i) => before.pts[i * 4 + 1]), rootY = before.rootY;
  const { w, h } = before;
  keepDepth(own, record, 0, new Uint8Array(w * h), w, h, 3);
  for (let ask = 0; ask < 2; ask++) {
    const laid = forgeFramePoints(own, record, 0, 0.8);
    assert.deepEqual(Array.from({ length: laid.pts.length / 4 }, (_, i) => laid.pts[i * 4 + 1]), ys.map((y) => y + 3), 'each point three rows down');
    assert.equal(laid.rootY, rootY + 3, 'the painted feet with them');
  }
  keepDepth(own, record, 0, new Uint8Array(w * h), w, h, 0);
  assert.equal(forgeFramePoints(own, record, 0, 0.8).rootY, rootY, 'built again where it lies: back');
  clearDepth();
  clearHeld();
});
