// A capital's own ground holds no building (src/world/tamrielCapitals.js isCapitalGround): its lake, gardens, approaches
// and landmarks' squares. Reading one builds the capital's landmarks, so a walk of the city's buildings passes it by.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  CAPITALS, capitalBuildings, capitalDims, capitalPortBlocks, isCapitalGround, synthesizeCapitalLocation,
} from '../../src/world/tamrielCapitals.js';
import { imperialBlockOf } from '../../src/world/imperialBlocks.js';
import { LOCATION_TYPES } from '../../src/formats/mapsFile.js';

/** Every kind a plan may ask for, one classic block each. */
const KINDS = new Map(
  [...new Set(CAPITALS.flatMap((cap) => cap.plan?.flat() ?? []).concat('RESI', 'GENR'))].map((kind) => [kind, [`${kind}AA00.RMB`]]),
);
const BASE = {
  name: 'Base',
  regionIndex: 1,
  mapTableData: { mapId: 9, locationType: LOCATION_TYPES.TownCity },
  exterior: { exteriorData: { width: 8, height: 8 }, buildings: [] },
};
/** A block of one tavern. */
const TAVERN = { rmbBlock: { fldHeader: { numBlockDataRecords: 1, buildingDataList: [{ buildingType: 15, factionId: 0, quality: 9 }] } } };

test("a capital's ground is every block laid for the capitals here and no classic one, and holds no building", () => {
  const laid = capitalPortBlocks();
  assert.ok(laid.length > 200);
  for (const block of laid) {
    assert.ok(isCapitalGround(block.name), block.name);
    assert.deepEqual(block.json.RmbBlock.FldHeader.BuildingDataList, [], block.name);
  }
  for (const [name] of KINDS.values()) assert.equal(isCapitalGround(name), false, name);
});

test("a capital's building list reads its classic blocks alone, each building still at its own cell", () => {
  const read = [];
  const [ground] = capitalPortBlocks();
  const list = capitalBuildings([ground.name, 'TVRNAA00.RMB', ground.name, 'TVRNAA00.RMB'], (name) => (read.push(name), TAVERN), 1, 777);
  assert.deepEqual(read, ['TVRNAA00.RMB', 'TVRNAA00.RMB']);
  assert.deepEqual(list.map(({ sector }) => sector), [1, 3]);
});

test('no slice of any capital reads its own ground to stand', () => {
  let slices = 0, grounds = 0;
  for (const [k, cap] of CAPITALS.entries()) {
    const dims = capitalDims(cap);
    // the Imperial City's 625 slices are of one law: its centre stands for them
    const wanted = cap.family ? [undefined] : Array.from({ length: dims.w * dims.h }, (_, s) => s);
    for (const s of wanted) {
      const read = new Set();
      const location = synthesizeCapitalLocation(
        { cap, k, s },
        { base: BASE, names: KINDS, blockOf: (name) => (read.add(name), TAVERN), px: 1500, py: 900 },
      );
      assert.ok(location, `${cap.name} ${s}`);
      for (const name of read) assert.ok(!isCapitalGround(name) && !imperialBlockOf(name), `${cap.name}: ${name} read`);
      grounds += location.exterior.exteriorData.blockNames.filter(isCapitalGround).length;
      slices++;
    }
  }
  assert.ok(slices >= CAPITALS.length && grounds > 0, `${slices} slices, ${grounds} squares of ground`);
});
