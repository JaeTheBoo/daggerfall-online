// The Prop Forge on ARENA2: its table is the freeware's measure, and no piece is a copy of its classic model - they
// share at most the corners of the box both fill.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const ARENA2 = process.env.ARENA2_PATH;
const needsData = !ARENA2 || !existsSync(ARENA2) ? { skip: 'ARENA2_PATH not set or the path does not exist' } : {};

test('the Prop Forge on ARENA2: the table measured again is the table; each piece shares under a fifth of its points with its classic model', needsData, async () => {
  const { measurePropTable } = await import('../../../tools/propBoxes.mjs');
  const { PROP_TABLE } = await import('../../../src/world/props/propTable.js');
  const { PROP_ROLES, propModel } = await import('../../../src/world/props/propForge.js');
  const { Arch3dFile } = await import('../../../src/formats/arch3dFile.js');
  const { dfMeshToModel } = await import('../../../src/world/meshReader.js');
  assert.deepEqual(measurePropTable(ARENA2), JSON.parse(JSON.stringify(PROP_TABLE)), 'tools/propBoxes.mjs: the table, measured again');
  const arch = new Arch3dFile();
  arch.load(new Uint8Array(readFileSync(join(ARENA2, 'ARCH3D.BSA'))));
  const points = (model) => {
    const out = new Set();
    for (let k = 0; k < model.positions.length / 3; k++) out.add([0, 1, 2].map((i) => Math.round(model.positions[k * 3 + i] * 100)).join());
    return out;
  };
  for (const id of Object.keys(PROP_ROLES).map(Number)) {
    const classic = points(dfMeshToModel(arch.getMesh(arch.getRecordIndex(id)), () => ({ width: 1, height: 1 })));
    const own = points(propModel(id));
    const shared = [...own].filter((p) => classic.has(p)).length;
    assert.ok(shared / own.size < 0.2, `${id}: ${shared} of ${own.size} points the classic's`);
  }
});
