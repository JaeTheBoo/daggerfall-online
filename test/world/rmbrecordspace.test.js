// The block record law every hand-placed record goes through (world/rmbRecordSpace.js): a record's place in its block's
// metres and back, a gate's frame and back, the rotation that faces a model a way, and the heading a placed sprite
// carries in its Position.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  recordToBlockMetres,
  blockMetresToRecord,
  rightOfTraveller,
  frameToPlane,
  planeToFrame,
  rotationFacing,
  rotationBetweenNormals,
  ROTATION_UNITS_PER_TURN,
  PLACED_HEADING_BASE,
  placedHeadingPosition,
  placedHeadingUnits,
  placedHeadingYaw,
  turnPlacedHeading,
} from '../../src/world/rmbRecordSpace.js';

const assertClose = (actual, expected, label, tolerance = 1e-9) =>
  actual.forEach((value, index) => assert.ok(Math.abs(value - expected[index]) <= tolerance, `${label}: ${actual} vs ${expected}`));

/** The way a model turned by `rotationUnits` (YRotation's units) faces, as DFU turns a record: by -YRotation. */
const facingOfRotation = (rotationUnits) => {
  const radians = (-rotationUnits * 2 * Math.PI) / ROTATION_UNITS_PER_TURN;
  return [Math.sin(radians), Math.cos(radians)];
};

test('RMB-RECORD-SPACE a record\'s place: (XPos, ZPos + 4096) x 0.025 in the block\'s metres, and the record back from them', () => {
  assert.deepEqual(recordToBlockMetres({ XPos: 0, ZPos: -4096 }), [0, 0], 'the block\'s own corner');
  assertClose(recordToBlockMetres({ XPos: 40, ZPos: 0 }), [1, 102.4], 'a metre east, the block\'s far edge north');
  for (const record of [{ XPos: 123, ZPos: -2000 }, { XPos: -7, ZPos: 512 }, { XPos: 4000, ZPos: -4096 }]) {
    assert.deepEqual(blockMetresToRecord(...recordToBlockMetres(record)), record, `round trip ${JSON.stringify(record)}`);
  }
  assert.deepEqual(blockMetresToRecord(1.012, 0.013), { XPos: 40, ZPos: -4095 }, 'rounded to the nearest record unit');
});

test('RMB-RECORD-SPACE a gate\'s frame: along the wall to a traveller\'s right as they walk out, out away from the town, and back', () => {
  const northGate = { at: [10, 20], out: [0, 1] };
  assert.deepEqual(rightOfTraveller(northGate), [1, -0], 'walking out north, the right is east');
  assertClose(frameToPlane(northGate, 2, 3), [12, 23], 'two along and three out of a north gate');
  const skewedGate = { at: [-4, 7.5], out: [0.6, 0.8] };
  for (const [along, out] of [[0, 0], [2.5, -1], [-6.85, 14.5]]) {
    assertClose(planeToFrame(skewedGate, ...frameToPlane(skewedGate, along, out)), [along, out], `round trip ${along}, ${out}`, 1e-12);
  }
});

test('RMB-RECORD-SPACE the rotation that faces a model a way, and the turn that keeps its bearing to a gate that faces another', () => {
  assert.ok(rotationFacing([0, 1]) === 0, 'a model\'s own front is +z');
  assert.equal(rotationFacing([1, 0]), -ROTATION_UNITS_PER_TURN / 4, 'east is a quarter turn by -YRotation');
  for (const direction of [[0, -1], [-1, 0], [0.6, 0.8], [-0.28, -0.96]]) {
    assertClose(facingOfRotation(rotationFacing(direction)), direction, `faces ${direction}`, 2e-3);
  }
  const fromNormal = [0, 1], toNormal = [1, 0];
  assert.equal(rotationBetweenNormals(fromNormal, toNormal), rotationFacing(toNormal) - rotationFacing(fromNormal));
  assert.equal(rotationBetweenNormals(toNormal, toNormal), 0);
});

test('RMB-RECORD-SPACE a placed heading: carried past the base in YRotation\'s units, read back, as a yaw in [0, 2pi), turned with its gate', () => {
  assert.equal(placedHeadingPosition(0), PLACED_HEADING_BASE);
  assert.equal(placedHeadingPosition(-512), PLACED_HEADING_BASE + 1536, 'a heading below zero is the same heading a turn on');
  assert.equal(placedHeadingPosition(ROTATION_UNITS_PER_TURN + 5), PLACED_HEADING_BASE + 5);
  for (const units of [0, 1, 512, 1024, 2047]) assert.equal(placedHeadingUnits(placedHeadingPosition(units)), units);
  // a classic record's Position is its offset in BLOCKS.BSA and carries no heading
  for (const position of [0, 123456, PLACED_HEADING_BASE - 1, PLACED_HEADING_BASE + ROTATION_UNITS_PER_TURN, 1.5, undefined, null, '7']) {
    assert.equal(placedHeadingUnits(position), null, `${position}`);
    assert.equal(placedHeadingYaw(position), null, `${position}`);
  }
  for (const direction of [[0, 1], [1, 0], [0, -1], [-1, 0], [0.6, -0.8]]) {
    const yaw = placedHeadingYaw(placedHeadingPosition(rotationFacing(direction)));
    assert.ok(yaw >= 0 && yaw < 2 * Math.PI, `${direction}: ${yaw} in range`);
    assertClose([Math.sin(yaw), Math.cos(yaw)], direction, `a sprite placed facing ${direction} faces it`, 2e-3);
  }
  assert.equal(turnPlacedHeading(placedHeadingPosition(2000), 100), placedHeadingPosition(52), 'turned past a full turn');
  assert.equal(turnPlacedHeading(777, 512), 777, 'a classic Position as it was');
});
