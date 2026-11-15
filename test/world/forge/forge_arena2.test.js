// The Forge on the game's own dungeons: six dungeons of five types laid in Forge blocks, read by the
// layout and the collider the host builds, every marker on a floor, the way in on its own floor with a way out beside it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';

const ARENA2 = process.env.ARENA2_PATH;
const needsData = !ARENA2 || !existsSync(ARENA2) ? { skip: 'ARENA2_PATH not set or the path does not exist' } : {};

test('Forge dungeons on ARENA2: laid by the host\'s own layout, every marker on its floor, the way in and a way out', needsData, async () => {
  const { loadData } = await import('../../../tools/climbDungeonProbe.mjs');
  const { hostModelReader, hostFireCollider } = await import('../../../tools/dungeonFireProbe.mjs');
  const { installWorldDataReplacement, bindWorldDataBlocks } = await import('../../../src/formats/worldData/worldDataReplacement.js');
  const { customModelFor } = await import('../../../src/world/customModels.js');
  const { layoutDungeon, isDungeonExitDoor } = await import('../../../src/world/dungeon/dungeonLayout.js');
  const { colliderFireProbe } = await import('../../../src/world/dungeon/dungeonFires.js');
  const { forgeLocation, isForgeName } = await import('../../../src/world/forge/forgeDungeon.js');
  const data = loadData(ARENA2);
  installWorldDataReplacement();
  bindWorldDataBlocks(data.blocks);
  const arch = hostModelReader(data.arch);
  const getModel = (id) => customModelFor(id) ?? arch(id);
  const trisOf = (blocks) => (blocks ?? []).map((b) => b.layout.placements.reduce((n, p) => n + (getModel(p.modelIdNum)?.indices.length ?? 0) / 3, 0));
  // the budget: the largest of Daggerfall's own N blocks, as the host draws it
  let budget = 0;
  for (let i = 0; i < data.blocks.count; i++) {
    const name = data.blocks.getBlockName(i);
    if (!/^N.*\.RDB$/i.test(name)) continue;
    const { layoutRdbBlock } = await import('../../../src/world/rdbLayout.js');
    budget = Math.max(budget, ...trisOf([{ layout: layoutRdbBlock(data.blocks.getBlock(i), i, false, arch) }]));
  }
  assert.ok(budget > 0);
  for (const [region, name] of [
    ['Daggerfall', 'Castle Necromoghan'],
    ['Daggerfall', 'Privateer\'s Hold'],
    ['Daggerfall', 'Alabywyr\'s Gaol'],
    ['Daggerfall', 'Chrystyna Cultus'],
    ['Daggerfall', 'Yagrugoth'],
    ['Wayrest', 'Woodborne Hall'],
  ]) {
    const loc = data.maps.getLocationByName(region, name);
    assert.ok(loc?.hasDungeon, `${region}/${name}: a dungeon`);
    const forged = forgeLocation(loc);
    const out = layoutDungeon(forged, data.blocks, getModel);
    assert.ok(out.blocks.length >= 1 && out.blocks.every((b) => isForgeName(b.name)), `${name}: Forge blocks`);
    const col = hostFireCollider(out.blocks, getModel);
    const floor = colliderFireProbe(col).floor;
    for (const b of out.blocks)
      for (const m of b.layout.markers) {
        const under = floor([m.x + b.originX, m.y, m.z + b.originZ]);
        assert.ok(under && m.y - under.y > 0.5 && m.y - under.y < 1, `${name}: marker ${m.record} at ${m.x.toFixed(1)},${m.y.toFixed(1)},${m.z.toFixed(1)} over its floor`);
      }
    const start = out.startMarker;
    assert.ok(start && floor([start.x, start.y, start.z]), `${name}: the way in on a floor`);
    const exits = out.blocks.flatMap((b) => b.layout.exitDoors.filter(isDungeonExitDoor).map((d) => [d, b]));
    assert.equal(exits.length, 1, `${name}: one way out`);
    for (const tris of trisOf(out.blocks)) assert.ok(tris < budget, `${name}: a block of ${tris} triangles, under Daggerfall's largest N block (${budget})`);
  }
});
