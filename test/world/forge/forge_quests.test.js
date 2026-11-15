// A quest set up on Daggerfall's layout, before the Forge laid its dungeon: at the mount (quest/questRepair.js
// relayBuiltDungeon) its Place is laid again on the forged build and its foe stands on a Forge block's marker.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { QuestMachine } from '../../../src/systems/quest/machine.js';
import { Place, SITE_TYPES } from '../../../src/systems/quest/place.js';
import { relayBuiltDungeon } from '../../../src/systems/quest/questRepair.js';
import { RDB_RESOURCE_TYPES } from '../../../src/formats/blocksFile.js';
import { loadQuestTables } from '../../../src/systems/quest/tables.js';
import { dungeonLocationFor } from '../../../src/world/smallerDungeons.js';
import { isForgeName } from '../../../src/world/forge/forgeDungeon.js';
import { getDFBlockReplacementData, getNewDFBlockIndex } from '../../../src/formats/worldData/worldDataReplacement.js';
{
  const dir = new URL('../../../vendor/dfu-quests/Tables/', import.meta.url);
  const sources = {};
  for (const f of readdirSync(dir)) if (f.endsWith('.txt')) sources[f.replace('.txt', '')] = readFileSync(new URL(f, dir), 'utf8').replace(/^﻿/, '');
  loadQuestTables(sources);
}

const sym = (name) => ({ name, original: `_${name}_`, clone() { return sym(name); } });
const flat = (record, x) => ({ type: RDB_RESOURCE_TYPES.Flat, position: 500 + x, xPos: x, yPos: 0, zPos: 0, resources: { flatResource: { textureArchive: 199, textureRecord: record } } });
const NAMES = ['N0000001.RDB', 'N0000002.RDB', 'B0000001.RDB', 'B0000002.RDB'];
const RUINS = {
  name: 'Ruins', regionIndex: 3, hasDungeon: true, mapTableData: { mapId: 4242, dungeonType: 0 },
  dungeon: { recordElement: { header: { locationId: 4242 } }, blocks: [
    { blockName: 'N0000001.RDB', x: 0, z: 0, isStartingBlock: true }, { blockName: 'N0000002.RDB', x: 1, z: 0, isStartingBlock: false },
    { blockName: 'B0000001.RDB', x: -1, z: 0, isStartingBlock: false }, { blockName: 'B0000002.RDB', x: 2, z: 0, isStartingBlock: false },
  ] },
};
const ids = (list) => (list ?? []).map((k) => [k.dungeonX, k.dungeonZ, k.markerID]);

test('a quest set up on Daggerfall\'s layout is laid again on the forged build at the mount: its foe on a Forge block\'s marker, and again nothing', () => {
  const m = new QuestMachine();
  const q = m.parseQuestForLists(['Quest: __QFG', 'QRC:', 'Message:  1011', ' x', '', 'QBN:', 'variable _done_'], 0, { rolls: () => 0 });
  m.startQuestImmediate(q);
  const classic = Object.fromEntries(NAMES.map((name, i) => [name, { position: 1000 * (i + 1), rdbBlock: { objectRootList: [{ rdbObjects: [flat(11, i + 1)] }] } }]));
  // the quests' read, as BlocksFile.getBlockByName answers it: Daggerfall's blocks, and a Forge block through the door
  const world = { getBlock: (n) => classic[n] ?? getDFBlockReplacementData(getNewDFBlockIndex(n), n) };
  q.hooks = { ...(q.hooks ?? {}), world };
  const crypt = new Place(q);
  crypt.symbol = sym('crypt');
  const old = crypt._enumerateDungeonQuestMarkers(world, dungeonLocationFor(RUINS, { forge: false, setting: false, medium: false, world: false }));
  const spawn = old.questSpawnMarkers.map((k) => ({ ...k, flatPosition: { ...k.flatPosition }, targetResources: null }));
  crypt.siteDetails = { siteType: SITE_TYPES.Dungeon, mapId: 4242, regionIndex: 3, locationName: 'Ruins', buildingKey: 0, magicNumberIndex: 0,
    selectedMarker: { ...spawn[1], targetResources: [sym('mummy')] }, questSpawnMarkers: spawn, questItemMarkers: null };
  crypt._range = () => 0;
  q.resources.set('crypt', crypt);
  q.resources.set('mummy', { symbol: sym('mummy'), isFoe: true, spawnCount: 1, killCount: 0, parentQuest: q, questResourceBehaviour: null });
  q.tasks.set('_go_', { actions: [{ typeName: 'PlaceFoe', foeSymbol: sym('mummy'), placeSymbol: sym('crypt'), marker: -1, isComplete: true }] });
  m.createSiteLink(q, crypt.symbol);

  const forged = dungeonLocationFor(RUINS, { setting: false, medium: false, world: false });
  assert.ok(forged.dungeon.blocks.every((b) => isForgeName(b.blockName)), 'the build is forged');
  assert.equal(relayBuiltDungeon(m, forged), 1, 'the Place laid again');
  const built = ids(crypt._enumerateDungeonQuestMarkers(world, forged).questSpawnMarkers);
  assert.ok(built.length >= 4, 'two quest spawn places a Forge block');
  assert.deepEqual(ids(crypt.siteDetails.questSpawnMarkers), built, 'the forged build\'s own markers');
  const sel = crypt.siteDetails.selectedMarker;
  assert.deepEqual(sel.targetResources.map((t) => t.name), ['mummy'], 'the mummy put back');
  assert.ok(built.some(([x, z, id]) => x === sel.dungeonX && z === sel.dungeonZ && id === sel.markerID), 'on a Forge marker');
  assert.equal(relayBuiltDungeon(m, forged), 0, 'again: nothing');
});
