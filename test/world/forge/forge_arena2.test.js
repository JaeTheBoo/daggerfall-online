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
  const { FORGE_SCENERY } = await import('../../../src/world/forge/forgeScenery.js');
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
    // the type's scenery stands on its floor at its lift
    const lifts = new Map(FORGE_SCENERY.map(([archive, record, lift]) => [`${archive}.${record}`, lift]));
    const scenery = out.blocks.flatMap((b) => b.layout.flats.filter((f) => lifts.has(`${f.archive}.${f.record}`)).map((f) => [f, b]));
    assert.ok(scenery.length >= out.blocks.length, `${name}: scenery stood (${scenery.length})`);
    for (const [f, b] of scenery) {
      const under = floor([f.x + b.originX, f.y, f.z + b.originZ]);
      assert.ok(under && Math.abs(f.y - under.y - lifts.get(`${f.archive}.${f.record}`)) < 0.05, `${name}: ${f.archive}.${f.record} on its floor`);
    }
    for (const tris of trisOf(out.blocks)) assert.ok(tris < budget, `${name}: a block of ${tris} triangles, under Daggerfall's largest N block (${budget})`);
  }
});

test('the Forge\'s cast on ARENA2: the tables are the block file\'s; the palaces\' courts and guards, Medora, Gortwog, Nulfaga and Scourg Barrow\'s court stand on their floors, castles flagged, found by the quests\' own read', needsData, async () => {
  const { loadData } = await import('../../../tools/climbDungeonProbe.mjs');
  const { measureForgePeople } = await import('../../../tools/forgePeople.mjs');
  const { hostModelReader, hostFireCollider } = await import('../../../tools/dungeonFireProbe.mjs');
  const { customModelFor } = await import('../../../src/world/customModels.js');
  const { layoutDungeon } = await import('../../../src/world/dungeon/dungeonLayout.js');
  const { colliderFireProbe } = await import('../../../src/world/dungeon/dungeonFires.js');
  const { forgeLocation, isForgeName, FORGE_GATE_MODEL, FORGE_STONE_MODEL } = await import('../../../src/world/forge/forgeDungeon.js');
  const { FORGE_PEOPLE, FORGE_FOES, FORGE_RIDDLES, FORGE_CASTLES, FORGE_SEAT_LIFTS, forgeCastOf } = await import('../../../src/world/forge/forgePeople.js');
  const { dungeonItemMarkerCount } = await import('../../../src/systems/quest/place.js');
  const plain = (value) => JSON.parse(JSON.stringify(value));
  assert.deepEqual(measureForgePeople(ARENA2), plain({ people: FORGE_PEOPLE, foes: FORGE_FOES, riddles: FORGE_RIDDLES, castles: FORGE_CASTLES, seatLifts: FORGE_SEAT_LIFTS }), 'tools/forgePeople.mjs: the tables, measured again');
  const data = loadData(ARENA2);
  const arch = hostModelReader(data.arch);
  const getModel = (id) => customModelFor(id) ?? arch(id);
  const lift = new Map(Object.values(FORGE_PEOPLE).flat().map((p) => [p.seed, p.lift]));
  for (const [region, name] of [
    ['Isle of Balfiera', 'Direnni Tower'],
    ['Orsinium Area', 'Orsinium'],
    ['Wrothgarian Mountains', 'Shedungent'],
    ['Dragontail Mountains', 'Scourg Barrow'],
    ['Daggerfall', 'Daggerfall'],
    ['Sentinel', 'Sentinel'],
    ['Wayrest', 'Wayrest'],
    ['High Rock sea coast', 'Mantellan Crux'],
  ]) {
    const source = data.maps.getLocationByName(region, name);
    const forged = forgeLocation(source);
    const casts = source.dungeon.blocks.filter((b) => !/^B/.test(b.blockName)).map((b) => forgeCastOf(b.blockName));
    const out = layoutDungeon(forged, data.blocks, getModel);
    const floor = colliderFireProbe(hostFireCollider(out.blocks, getModel)).floor;
    const people = out.blocks.flatMap((b) => b.layout.flats.filter((f) => f.npc && f.action?.actionFlag !== 12).map((f) => [f, b])); // a riddle's asker is the vault's
    assert.deepEqual(people.map(([f]) => f.factionID).sort(), casts.flatMap((c) => c.people.map((p) => p.faction)).sort(), `${name}: its people`);
    for (const [f, b] of people) {
      const under = floor([f.x + b.originX, f.y, f.z + b.originZ]);
      assert.ok(under && Math.abs(f.y - under.y - lift.get(f.flatPosition)) < 0.05, `${name}: faction ${f.factionID} stands on its floor`);
    }
    const fixed = out.blocks.flatMap((b) => b.layout.markers.filter((m) => m.archive === undefined && m.record === 16));
    assert.deepEqual(fixed.map((m) => m.factionOrMobileId).sort(), casts.flatMap((c) => c.foes.map((x) => x[0])).sort(), `${name}: its fixed foes`);
    assert.deepEqual(out.blocks.map((b) => b.layout.castleBlock), casts.map((c) => c.castle), `${name}: its castle blocks`);
    // each riddle its vault: a portcullis a doorway, and the riddle - its figure, or the Forge's stone - asking
    out.blocks.forEach((b, k) => {
      if (!casts[k].riddles.length) return;
      const gates = b.layout.placements.filter((p) => p.modelIdNum === FORGE_GATE_MODEL).length;
      const askers = b.layout.flats.filter((f) => f.action?.actionFlag === 12).length + b.layout.placements.filter((p) => p.modelIdNum === FORGE_STONE_MODEL).length;
      assert.ok(gates >= 1 && askers === 1, `${name}: block ${k}'s riddle vault (${gates} portcullis, ${askers} asking)`);
    });
    const read = (n) => data.blocks.getBlockByName(n);
    assert.ok(forged.dungeon.blocks.every((b) => isForgeName(b.blockName) && read(b.blockName)?.name === b.blockName), `${name}: the quests' read finds each Forge block`);
    assert.equal(dungeonItemMarkerCount(read, forged), 2 * forged.dungeon.blocks.length, `${name}: two quest items a block`);
  }
});

test('fair on ARENA2: in every dungeon the Forge lays, no fixed foe stands in the way-in room while another room stands', needsData, async () => {
  const { loadData } = await import('../../../tools/climbDungeonProbe.mjs');
  const { everyDungeon } = await import('../../../tools/delveSiteProbe.mjs');
  const { forgeDungeonSpec, forgeTakes } = await import('../../../src/world/forge/forgeDungeon.js');
  const { forgeBlockRecord, exitSpot, FORGE_MARK } = await import('../../../src/world/forge/forgeBlock.js');
  const { FORGE } = await import('../../../src/world/forge/forgeGrid.js');
  const { GLOBAL_SCALE } = await import('../../../src/world/meshReader.js');
  const data = loadData(ARENA2);
  const opts = { models: (s) => 100 + s, exitModel: 199, doorModelId: 900, gateModelId: 901, stoneModelId: 902 };
  let blocks = 0, fixed = 0;
  for (const [r, l] of everyDungeon(data.maps)) {
    const loc = data.maps.getLocation(r, l);
    if (!forgeTakes(loc)) continue;
    for (const spec of forgeDungeonSpec(loc).blocks) {
      if (!spec.start || !spec.foes.length) continue;
      const rec = forgeBlockRecord(spec, opts), L = rec.layout, exit = exitSpot(L);
      blocks++;
      for (const o of rec.rdbBlock.objectRootList[0].rdbObjects) {
        const f = o.resources.flatResource;
        if (f?.textureArchive !== 199 || f.textureRecord !== FORGE_MARK.fixed) continue;
        fixed++;
        const x = Math.floor((o.xPos * GLOBAL_SCALE) / FORGE.cellM), z = Math.floor((o.zPos * GLOBAL_SCALE) / FORGE.cellM);
        const inExit = Math.round((o.yPos * GLOBAL_SCALE) / FORGE.storeyM) === 0 && L.room[0][z * FORGE.grid + x] === exit.room;
        assert.ok(L.rooms.length === 1 || !inExit, `${loc.name}: fixed foe ${f.factionOrMobileId} out of the way-in room`);
      }
    }
  }
  assert.ok(blocks > 300 && fixed > 600, `way-in blocks with fixed foes read (${blocks}, ${fixed} foes)`);
});

test('the Forge\'s scenery on ARENA2: each record\'s lift half its classic height, no wider than a cell; a sample of the world\'s dungeons forged stands scenery in every one and traps the traps law knows', needsData, async () => {
  const { loadData } = await import('../../../tools/climbDungeonProbe.mjs');
  const { everyDungeon } = await import('../../../tools/delveSiteProbe.mjs');
  const { hostModelReader, hostFlatSize } = await import('../../../tools/dungeonFireProbe.mjs');
  const { installWorldDataReplacement, bindWorldDataBlocks } = await import('../../../src/formats/worldData/worldDataReplacement.js');
  const { customModelFor } = await import('../../../src/world/customModels.js');
  const { layoutDungeon } = await import('../../../src/world/dungeon/dungeonLayout.js');
  const { ActionSystem, classifyPlacementAction } = await import('../../../src/world/actionSystem.js');
  const { trapsOf } = await import('../../../src/systems/dungeon/trapLaw.js');
  const { forgeLocation, forgeTakes } = await import('../../../src/world/forge/forgeDungeon.js');
  const { FORGE_SCENERY } = await import('../../../src/world/forge/forgeScenery.js');
  const { FORGE } = await import('../../../src/world/forge/forgeGrid.js');
  const sizeOf = hostFlatSize(ARENA2);
  for (const [archive, record, lift] of FORGE_SCENERY) {
    const size = sizeOf(archive, record);
    assert.ok(size, `${archive}.${record}: a record the game has`);
    assert.equal(lift, Math.round(size.h * 50) / 100, `${archive}.${record}: its lift is half its height`);
    assert.ok(size.w < FORGE.cellM, `${archive}.${record}: no wider than a cell`);
  }
  const data = loadData(ARENA2);
  installWorldDataReplacement();
  bindWorldDataBlocks(data.blocks);
  const arch = hostModelReader(data.arch);
  const getModel = (id) => customModelFor(id) ?? arch(id);
  const lifts = new Set(FORGE_SCENERY.map(([archive, record]) => `${archive}.${record}`));
  let dungeons = 0, traps = 0, k = 0;
  for (const [r, l] of everyDungeon(data.maps)) {
    if (k++ % 40) continue;
    const loc = data.maps.getLocation(r, l);
    if (!forgeTakes(loc)) continue;
    const { blocks } = layoutDungeon(forgeLocation(loc), data.blocks, getModel);
    dungeons++;
    assert.ok(blocks.some((b) => b.layout.flats.some((f) => lifts.has(`${f.archive}.${f.record}`))), `${loc.name}: scenery`);
    const actions = new ActionSystem({ addMesh: () => {}, removeBucket: () => {}, removeMesh: () => {}, raycast: () => Infinity });
    blocks.forEach((b, bi) => {
      for (const p of b.layout.placements) if (p.action && classifyPlacementAction(p.action.actionFlag, false) === 'effect') actions.addEffect(bi, p.position, p.action, null, p.modelIdNum);
    });
    traps += trapsOf(actions.objects.values()).length;
  }
  assert.ok(dungeons > 100 && traps > dungeons / 2, `${traps} traps in ${dungeons} dungeons`);
});
