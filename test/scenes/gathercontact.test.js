// Where a tool meets its work: the look against a trunk, a rock's face and a patch's ground, as the gathering acts score
// it (src/scenes/gatherContact.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { trunkContact, faceContact, groundPoint, nearestOnGround, turnBetween } from '../../src/scenes/gatherContact.js';

const near = (a, b, eps = 1e-9) => Math.abs(a - b) <= eps;

test('GATHER-CONTACT the trunk: a look at the wood meets its near side at the height it was aimed and the bearing round it; a look past it, above it or out of reach is a miss with the trunk\'s point nearest it', () => {
  const root = [0, 0, 5];
  const o = { radius: 0.3, low: 0, high: 2.5, reach: 6 };
  const hit = trunkContact([0, 1, 0], [0, 0, 1], root, o);
  assert.equal(hit.on, true);
  assert.ok(near(hit.point[2], 4.7) && near(hit.h, 1), 'its near side, a metre up');
  assert.ok(near(Math.abs(hit.a), Math.PI), 'the side facing the eye');
  const side = trunkContact([0, 1, 0], [0.05, 0, 1], root, o);
  assert.equal(side.on, true);
  assert.ok(side.a > -Math.PI && Math.abs(side.a) < Math.PI && side.point[0] > 0, 'a little round to the right');
  const past = trunkContact([0, 1, 0], [1, 0, 1], root, o);
  assert.equal(past.on, false, 'a look past it');
  assert.ok(near(Math.hypot(past.point[0] - root[0], past.point[2] - root[2]), 0.3, 1e-9), 'the trunk\'s point said for it, on the bark');
  const high = trunkContact([0, 1, 0], [0, 1, 1.4], root, o);
  assert.equal(high.on, false, 'over the top of the wood');
  assert.ok(high.h <= o.high, 'its height held to the wood');
  const far = trunkContact([0, 1, -10], [0, 0, 1], root, o);
  assert.equal(far.on, false, 'out of reach');
  const down = trunkContact([0, 3, 4], [0, -1, 0], root, o);
  assert.equal(down.on, false, 'straight down misses a trunk it is not over');
  assert.ok(Number.isFinite(down.point[0]) && Number.isFinite(down.a));
});

test('GATHER-CONTACT the rock\'s face: on it within its half-size as the eye sees it at its distance, how far from its heart; no aim, no contact', () => {
  const size = { w: 2, h: 1 };
  const at3 = faceContact({ yaw: 0, pitch: 0 }, size, 3);
  assert.deepEqual(at3, { on: true, off: 0 });
  const halfW = (Math.atan2(1, 3) * 180) / Math.PI;
  assert.equal(faceContact({ yaw: halfW - 0.01, pitch: 0 }, size, 3).on, true);
  assert.equal(faceContact({ yaw: halfW + 0.01, pitch: 0 }, size, 3).on, false, 'past its edge');
  assert.equal(faceContact({ yaw: halfW - 0.01, pitch: 0 }, size, 6).on, false, 'the same angle farther off is off it');
  assert.ok(near(faceContact({ yaw: 3, pitch: 4 }, size, 1).off, 5));
  assert.deepEqual(faceContact(null, size, 3), { on: false, off: Infinity });
  assert.deepEqual(faceContact({ yaw: NaN, pitch: 0 }, size, 3), { on: false, off: Infinity });
});

test('GATHER-CONTACT the ground: where the look meets it, below the eye or above it up a slope, never behind the eye; a look that never meets it ahead is held at the reach', () => {
  const below = groundPoint([0, 1.7, 0], [0, -0.5, 1], 0.2, 6);
  assert.ok(near(below[2], 3) && near(below[1], 0.2), 'three metres ahead');
  const above = groundPoint([0, 1, 0], [0, 0.25, 1], 2, 6);
  assert.ok(near(above[2], 4), 'a patch up the slope: met four metres ahead');
  const upAway = groundPoint([0, 1, 0], [0, -0.1, 1], 2, 6);
  assert.ok(near(upAway[2], 6), 'looking down at ground above the eye: never behind it, held at the reach');
  const level = groundPoint([0, 1, 0], [1, 0, 0], 0, 4);
  assert.ok(near(level[0], 4) && near(level[2], 0), 'level: the reach, straight ahead');
  const close = groundPoint([0, 1.7, 0], [0, -1, 0.001], 0, 6);
  assert.ok(close[2] >= 0 && close[2] < 0.01, 'straight down: at the feet');
  const sky = groundPoint([0, 1.7, 0], [0, 1, 1], 0, 5);
  assert.ok(near(sky[2], 5), 'the sky: the reach');
});

test('GATHER-CONTACT the nearest on the ground and the turn round a trunk', () => {
  assert.equal(nearestOnGround([0, 9, 0], [[3, 0, 0], null, [1, 5, 1], [2, 0, 2]]), 2, 'by the ground alone, a gone one skipped');
  assert.equal(nearestOnGround([0, 0, 0], [null, null]), -1);
  assert.ok(near(turnBetween(Math.PI - 0.1, -Math.PI + 0.1), 0.2), 'the short way round');
  assert.ok(near(turnBetween(0.3, -0.2), 0.5));
  assert.ok(near(turnBetween(5 * Math.PI, Math.PI), 0));
});
