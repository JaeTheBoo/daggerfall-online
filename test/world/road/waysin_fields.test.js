// A road's way into a farming town keeps to the lanes between its fields (world/townGates.js townWayBlocks: a field's
// crops at a model's cost). No block of the game's own sows a registered field, so the farm here is made up: two of the
// crop prefabs' fields on one block, as the farm blocks that carried them laid them.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { townWayBlocks } from '../../../src/world/townGates.js';
import { GATE_BLOCK } from '../../../src/world/road/gateRoads.js';
import { townFieldTiles, registerFlatField } from '../../../src/world/townShape.js';
import { TOWN_CROP_FIELDS } from '../../../src/world/townStandIns.js';
import { getLocationTerrainTileOrigin } from '../../../src/world/terrain/terrainTiles.js';

const D = 128;
const bare = () => ({
  groundData: { groundScenery: Array.from({ length: 16 }, () => Array.from({ length: 16 }, () => ({ textureRecord: 0 }))) },
  autoMapData: new Uint8Array(64 * 64),
});
/** A one-block town of `misc3d` records, with the archives townWayBlocks reads it through. */
function farm(misc3d) {
  const rmbBlock = { misc3dObjectRecords: misc3d, miscFlatObjectRecords: [], subRecords: [], fldHeader: bare() };
  const loc = { name: 'a farm', exterior: { exteriorData: { width: 1, height: 1, blockNames: ['FARMAA01.RMB'] } }, mapTableData: {} };
  const maps = { getRmbBlockName: () => 'FARMAA01.RMB' };
  const blocks = { checkName: (n) => n, getBlockIndex: () => 0, getBlock: () => ({ rmbBlock }) };
  return { loc, maps, blocks, rmbBlock };
}

test('WAYS-IN a farm\'s fields: every tile its two fields sow costs a way as a model does, and the bare lanes beside them cost none - the ways in run its lanes (mutant: the fields uncosted)', () => {
  for (const [id, spec] of Object.entries(TOWN_CROP_FIELDS)) registerFlatField(Number(id), spec);   // as the game's stand-ins register them
  const fields = [[1024, -2048], [3072, -2048]].map(([xPos, zPos]) => ({ modelIdNum: 53212, xPos, yPos: 0, zPos, yRotation: 0 }));
  const { loc, maps, blocks, rmbBlock } = farm(fields);
  const sownAt = townFieldTiles(1, 1, () => rmbBlock);
  assert.ok(sownAt, 'the farm sows fields');
  const o = getLocationTerrainTileOrigin(loc), side = sownAt.length ** 0.5;
  const sown = [];
  for (let i = 0; i < sownAt.length; i++) if (sownAt[i]) sown.push(o.x + (i % side) + (o.y + Math.floor(i / side)) * D);
  assert.ok(sown.length > 100, `its fields many tiles (${sown.length})`);
  const blocked = townWayBlocks(loc, maps, blocks);
  for (const t of sown) assert.ok(blocked[t] === GATE_BLOCK.soft || blocked[t] === GATE_BLOCK.hard, `a field's tile costs a way (${t % D}, ${Math.floor(t / D)})`);
  // the lane between the two fields and the block's other ground: bare, so no way is turned off them
  const lanes = [];
  for (let y = o.y; y < o.y + side; y++) for (let x = o.x; x < o.x + side; x++) if (!sownAt[(x - o.x) + (y - o.y) * side]) lanes.push(x + y * D);
  assert.ok(lanes.length > 0, 'the farm has ground its fields leave bare');
  assert.deepEqual(lanes.filter((t) => blocked[t]), [], 'a bare tile costs no way');
  // the same block with no fields: its tiles cost nothing
  const empty = farm([]);
  assert.deepEqual(sown.filter((t) => townWayBlocks(empty.loc, empty.maps, empty.blocks)[t]), [], 'no field, no cost');
});
