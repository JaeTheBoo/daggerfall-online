// @ts-check
// Where a new combat number stands (src/ui/combatNumbers/numberPlacement.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  LINE_GAP,
  NUMBER_GAP,
  findNumberPlace,
  nearestFreeMiddle,
} from '../../../src/ui/combatNumbers/numberPlacement.js';

const bounds = { left: -500, right: 500, top: 50, bottom: 600 };
const ask = (over = {}) => ({
  width: 40,
  height: 30,
  wanted: { x: 0, y: 300 },
  spread: /** @type {const} */ ('up'),
  bounds,
  taken: [],
  ...over,
});
const box = (/** @type {number} */ middle, /** @type {number} */ top, width = 40, height = 30) => ({
  left: middle - width / 2,
  right: middle + width / 2,
  top,
  bottom: top + height,
});

test('the nearest free middle is the wanted one, else the closest end of what is in its way', () => {
  assert.equal(nearestFreeMiddle(3, [], -10, 10), 3);
  assert.equal(nearestFreeMiddle(3, [[0, 8]], -10, 10), 0, 'the nearer end');
  assert.equal(nearestFreeMiddle(6, [[0, 8]], -10, 10), 8);
  assert.equal(
    nearestFreeMiddle(
      1,
      [
        [-2, 4],
        [3, 7],
        [-6, -1],
      ],
      -10,
      10,
    ),
    7,
    'stretches that run into each other are one',
  );
  assert.equal(nearestFreeMiddle(1, [[-2, 12]], -10, 10), -2, 'an end past the edge is no place');
  assert.equal(nearestFreeMiddle(50, [], -10, 10), 10, 'a middle past the edge is brought in');
  assert.equal(nearestFreeMiddle(0, [[-20, 20]], -10, 10), null, 'nothing free');
  assert.equal(nearestFreeMiddle(0, [], 5, -5), null, 'too wide for the screen');
});

test('a number with nothing in its way stands where it wants; one with a number there stands beside it, a gap apart', () => {
  assert.deepEqual(findNumberPlace(ask()), { x: 0, y: 300 });
  const beside = findNumberPlace(ask({ taken: [box(-5, 300)] }));
  assert.deepEqual(beside, { x: -5 + 40 + NUMBER_GAP, y: 300 }, 'the nearer side');
});

test('with its row taken from side to side, a number takes the next row the way its kind spreads', () => {
  const wall = box(0, 300, 900);
  const over = findNumberPlace(ask({ taken: [wall] }));
  assert.ok(over && over.y + 30 + LINE_GAP <= wall.top, 'over it, for what the player deals');
  const under = findNumberPlace(ask({ taken: [wall], spread: 'down' }));
  assert.ok(under && under.y >= wall.bottom + LINE_GAP, 'under it, for what the player takes');
});

test('a number starts inside the screen, and has no place at all where there is no room', () => {
  assert.deepEqual(findNumberPlace(ask({ wanted: { x: 900, y: 300 } })), { x: 480, y: 300 });
  assert.equal(findNumberPlace(ask({ taken: [box(0, 0, 1000, 700)] })), null);
  assert.equal(findNumberPlace(ask({ width: 1200 })), null);
});
