// @ts-check
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  VENDOR_PATH_M,
  vendorCompassXZ,
  vendorDoorSceneXZ,
  vendorHouseLocal,
  vendorHouseSceneXZ,
  vendorPathShouldShow,
} from '../../src/systems/vendorPath.js';

test('vendor path shows only inside 1000 m and outside 10 m', () => {
  assert.equal(VENDOR_PATH_M, 1000);
  assert.equal(vendorPathShouldShow([0, 0, 0], [500, 0]), true);
  assert.equal(vendorPathShouldShow([0, 0, 0], [1000, 0]), true);
  assert.equal(vendorPathShouldShow([0, 0, 0], [1000.1, 0]), false);
  assert.equal(vendorPathShouldShow([0, 0, 0], [10, 0]), false);
  assert.equal(vendorPathShouldShow([0, 0, 0], [10.1, 0]), true);
  assert.equal(vendorPathShouldShow(null, [10, 10]), false);
  assert.equal(vendorPathShouldShow([0, 0, 0], null), false);
});

test('vendor house scene XZ matches town quest sum', () => {
  assert.deepEqual(vendorHouseSceneXZ([10, 20], [1, 0, 2], [100, 0, 200]), [111, 222]);
  assert.equal(vendorHouseSceneXZ(null, [0, 0, 0], [0, 0, 0]), null);
  const local = vendorHouseLocal(
    { map: 1, buildingKey: 7 },
    [{ buildingKey: 7, blockX: 1, blockY: 2, position: [3, 0, 4] }],
    64,
  );
  assert.deepEqual(local, [64 + 3, 128 + 4]);
  assert.equal(vendorHouseLocal({ map: 1, buildingKey: 9 }, [{ buildingKey: 7, position: [0, 0, 0] }], 64), null);
});

test('vendor compass prefers the house over the town centre', () => {
  const centre = () => /** @type {[number, number]} */ ([9, 9]);
  assert.deepEqual(vendorCompassXZ([3, 4], { px: 1, py: 2 }, { x: 0, y: 0 }, centre), [3, 4]);
  assert.deepEqual(vendorCompassXZ([3, 4], { px: 1, py: 2 }, { x: 1, y: 2 }, centre), [3, 4]);
  assert.deepEqual(vendorCompassXZ(null, { px: 1, py: 2 }, { x: 0, y: 0 }, centre), [9, 9]);
  assert.equal(vendorCompassXZ(null, { px: 1, py: 2 }, { x: 1, y: 2 }, centre), null);
});

test('vendorDoorSceneXZ is null without doors and does not throw', () => {
  assert.equal(vendorDoorSceneXZ(7, null, null, null, null, () => ({})), null);
  assert.equal(vendorDoorSceneXZ(7, { exterior: { buildings: [] } }, {}, [0, 0, 0], [], () => ({})), null);
});
