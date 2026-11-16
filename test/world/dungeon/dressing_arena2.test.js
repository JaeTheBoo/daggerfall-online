// Dressing on the game's own blocks: the host's models and collider, as tools/dungeonDressingProbe.mjs builds them.
// Each spot it stands, asked again with its own rules, still stands; a dungeon's set is its own decorative records;
// and two builds of one dungeon stand the same dressing.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';

const ARENA2 = process.env.ARENA2_PATH;
const needsData = !ARENA2 || !existsSync(ARENA2) ? { skip: 'ARENA2_PATH not set or the path does not exist' } : {};

test('dressing on ARENA2: Castle Necromoghan stands its own scenery, every spot keeps every rule, and twice is the same', needsData, async () => {
  const { loadData } = await import('../../../tools/climbDungeonProbe.mjs');
  const { hostModelReader, hostFireCollider } = await import('../../../tools/dungeonFireProbe.mjs');
  const { probeDressing } = await import('../../../tools/dungeonDressingProbe.mjs');
  const { layoutDungeon } = await import('../../../src/world/dungeon/dungeonLayout.js');
  const { colliderDressProbe, dressSpot, DRESS, DRESS_ARCHIVES } = await import('../../../src/world/dungeon/dungeonDressing.js');
  const data = loadData(ARENA2);
  const getModel = hostModelReader(data.arch);
  const loc = data.maps.getLocationByName('Daggerfall', 'Castle Necromoghan');
  const { blocks } = layoutDungeon(loc, data.blocks, getModel);
  const out = probeDressing(loc, blocks, getModel);
  assert.ok(out.plan.length >= 3, `dressing stood (${out.plan.length})`);
  assert.ok(out.palette.every((entry) => DRESS_ARCHIVES.includes(entry.archive)), 'its set is scenery');
  const used = new Set(blocks.flatMap((block) => block.layout.flats.map((flat) => `${flat.archive}_${flat.record}`)));
  assert.ok(out.palette.every((entry) => used.has(`${entry.archive}_${entry.record}`)), 'and the dungeon\'s own');
  const perBlock = new Map();
  for (const spot of out.plan) perBlock.set(spot.block, (perBlock.get(spot.block) ?? 0) + 1);
  assert.ok([...perBlock.values()].every((n) => n <= DRESS.perBlock), 'a few to a block');
  // every spot, asked again on the collider with its own rules, still stands where it was planned
  const collider = hostFireCollider(blocks, getModel);
  const probe = colliderDressProbe(collider);
  for (const spot of out.plan) {
    const again = dressSpot([spot.at[0], spot.at[1] + 0.5, spot.at[2]], { probe });
    assert.ok(again && Math.abs(again[1] - spot.at[1]) < 0.01, `the spot at ${spot.at.map((v) => v.toFixed(2))} keeps its floor and its wall`);
  }
  assert.deepEqual(probeDressing(loc, blocks, getModel).plan, out.plan, 'the same dressing on every build');
});

test('dressing on ARENA2 in the Forge\'s blocks: a forged Castle Necromoghan stands more of its type\'s scenery, every spot keeping every rule', needsData, async () => {
  const { loadData } = await import('../../../tools/climbDungeonProbe.mjs');
  const { hostModelReader, hostFireCollider } = await import('../../../tools/dungeonFireProbe.mjs');
  const { probeDressing } = await import('../../../tools/dungeonDressingProbe.mjs');
  const { installWorldDataReplacement, bindWorldDataBlocks } = await import('../../../src/formats/worldData/worldDataReplacement.js');
  const { customModelFor } = await import('../../../src/world/customModels.js');
  const { layoutDungeon } = await import('../../../src/world/dungeon/dungeonLayout.js');
  const { colliderDressProbe, dressSpot, DRESS } = await import('../../../src/world/dungeon/dungeonDressing.js');
  const { forgeLocation } = await import('../../../src/world/forge/forgeDungeon.js');
  const { forgeSceneryOf } = await import('../../../src/world/forge/forgeScenery.js');
  const data = loadData(ARENA2);
  installWorldDataReplacement();
  bindWorldDataBlocks(data.blocks);
  const arch = hostModelReader(data.arch);
  const getModel = (id) => customModelFor(id) ?? arch(id);
  const loc = forgeLocation(data.maps.getLocationByName('Daggerfall', 'Castle Necromoghan'));
  const { blocks } = layoutDungeon(loc, data.blocks, getModel);
  const out = probeDressing(loc, blocks, getModel);
  const set = new Set(forgeSceneryOf(loc.mapTableData.dungeonType).map(([archive, record]) => `${archive}_${record}`));
  assert.ok(out.palette.length >= 3 && out.palette.every((entry) => set.has(`${entry.archive}_${entry.record}`)), `its set the type's scenery (${out.palette.length})`);
  assert.ok(out.plan.length >= 3, `dressing stood (${out.plan.length})`);
  const perBlock = new Map();
  for (const spot of out.plan) perBlock.set(spot.block, (perBlock.get(spot.block) ?? 0) + 1);
  assert.ok([...perBlock.values()].every((n) => n <= DRESS.perBlock), 'a few to a block');
  const probe = colliderDressProbe(hostFireCollider(blocks, getModel));
  for (const spot of out.plan) {
    const again = dressSpot([spot.at[0], spot.at[1] + 0.5, spot.at[2]], { probe });
    assert.ok(again && Math.abs(again[1] - spot.at[1]) < 0.01, `the spot at ${spot.at.map((v) => v.toFixed(2))} keeps its floor and its wall`);
  }
  assert.deepEqual(probeDressing(loc, blocks, getModel).plan, out.plan, 'the same dressing on every build');
});
