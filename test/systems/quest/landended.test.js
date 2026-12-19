// A quest whose site the land moved ends quietly (quest/machine.js endQuestsOnMovedGround): when a save from an older
// land loads, each unfinished quest with a Place on such ground goes the way an error ends one - its item out of the
// pack, its links gone, no journal entry and no reputation. A quest set aside goes too; the world's own quests and one
// already ending are left; a shared copy leaves the party's step without being filed as a finished share.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

import { loadQuestTables } from '../../../src/systems/quest/tables.js';
import { QuestMachine } from '../../../src/systems/quest/machine.js';
import { mapPixelToWorldCoord, mapPixelToLongitudeLatitude } from '../../../src/formats/mapsFile.js';

const VENDOR = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..', 'vendor', 'dfu-quests');
const read = (p) => readFileSync(p, 'utf8').replace(/^﻿/, '');
{
  const sources = {};
  for (const f of readdirSync(join(VENDOR, 'Tables'))) if (f.endsWith('.txt')) sources[f.replace('.txt', '')] = read(join(VENDOR, 'Tables', f));
  loadQuestTables(sources);
}

const HOME = { x: 100, y: 100 };
const lair = { position: 9000, rdbBlock: { objectRootList: [{ rdbObjects: [11, 18].map((record, i) => ({ type: 3, position: 100 + i * 8, xPos: 10, yPos: 4, zPos: 20, resources: { flatResource: { textureArchive: 199, textureRecord: record } } })) }] } };
/** A town and TWO dungeons - a remote dungeon Place has exactly two to choose from. */
function makeWorld() {
  const all = [{ kind: 'town', dx: 0 }, { kind: 'dungeon', dx: 3 }, { kind: 'dungeon', dx: 5 }];
  const locations = all.map((s, index) => {
    const pixel = { x: HOME.x + s.dx, y: HOME.y };
    const wc = mapPixelToWorldCoord(pixel.x, pixel.y);
    const ll = mapPixelToLongitudeLatitude(pixel.x, pixel.y);
    const dungeon = s.kind === 'dungeon';
    return {
      loaded: true, regionIndex: 0, regionName: 'Testshire', name: `${s.kind}${s.dx}`, locationIndex: index, hasDungeon: dungeon,
      mapTableData: { mapId: 5000 + index, locationType: dungeon ? 7 : 0, dungeonType: dungeon ? 0 : -1, longitude: ll.x, latitude: ll.y },
      exterior: { buildings: [], recordElement: { header: { x: wc.x, y: wc.y } }, exteriorData: { locationId: 0x500 + index, width: 0, height: 0, blockNames: [] } },
      dungeon: dungeon ? { blocks: [{ x: 0, z: 0, blockName: 'LAIRAA00.RDB' }] } : null,
    };
  });
  const region = { name: 'Testshire', locationCount: locations.length, mapTable: locations.map((l) => ({ ...l.mapTableData })) };
  return {
    maps: { regionCount: 1, getRegion: () => region, getLocation: (r, l) => locations[l] ?? null, getLocationByName: (rn, ln) => locations.find((l) => l.name === ln) ?? null, readLocationIdFast: (r, l) => locations[l].exterior.exteriorData.locationId, getClimateIndex: () => 231 },
    getBlock: (name) => (name === 'LAIRAA00.RDB' ? lair : null),
    currentLocation: () => locations[0], currentRegionIndex: () => 0, currentLocationIndex: () => 0, currentRegionName: () => 'Testshire',
    isPlayerInLocationRect: () => true, playerInside: () => null, isHouseOwned: () => false, playerPixel: () => ({ ...HOME }), buildingNameOpts: () => ({}),
    discoverLocation: () => {}, addNote: () => {},
  };
}
/** S0000018's crux: a remote crypt, a mummy holding the quest's item, placed there; a log step. */
const QR_LINES = ['Quest: __QR', 'QRC:', 'Message:  1011', ' x', '', 'QBN:', 'Item _dust_ letter', '', 'Place _crypt_ remote dungeon0', '',
  'Foe _mummy_ is Mummy', '', ' give item _dust_ to _mummy_', ' place foe _mummy_ at _crypt_', ' log 1011 step 0'];
const SOURCES = { __QR: QR_LINES };

/** A machine running the crypt quest, its mummy placed and holding the quest's dust. */
function rig() {
  const removed = [], ended = [];
  let topics = 0;
  const m = new QuestMachine({ nowSeconds: () => 0, world: makeWorld(), playerLevel: () => 1, getQuestSourceLines: (name) => SOURCES[name] ?? null,
    removeItemFromPlayer: (df) => removed.push(df), onQuestEnded: (q) => ended.push(q), forceTopicListsUpdate: () => topics++ });
  const q = m.scheduleQuest(QR_LINES, 0, { rolls: () => 0.5 });
  m.tick(); m.tick();
  return { m, q, removed, ended, topics: () => topics };
}
const cryptOf = (q) => q.getPlace({ name: 'crypt' }).siteDetails;
const onCrypt = (q) => (site) => site.mapId === cryptOf(q).mapId;

test('LAND-ENDED a quest whose crypt stood on moved ground ends as an error ends one: off the table, its dust out of the pack, its links gone, no success, told to the topics once (mutants: the site unasked; a set-aside quest left)', () => {
  const { m, q, removed, ended, topics } = rig();
  const dust = q.getResource({ name: 'dust' }).daggerfallUnityItem;
  assert.ok(m.siteLinks.some((l) => l.questUID === q.uid), 'its mummy placed in the crypt');
  const asked = [];
  const out = m.endQuestsOnMovedGround((site) => (asked.push(site), onCrypt(q)(site)));
  assert.deepEqual(out, [q]);
  assert.ok(asked.includes(cryptOf(q)), 'its sites asked');
  assert.equal(m.getQuest(q.uid), null, 'off the table');
  assert.ok(q.questTombstoned && !q.questSuccess, 'ended, not finished');
  assert.deepEqual(ended, [q], 'ended once');
  assert.ok(removed.includes(dust), 'its quest item out of the pack');
  assert.ok(!m.siteLinks.some((l) => l.questUID === q.uid), 'its links gone');
  assert.equal(topics(), 1, 'the talk told once');

  const shelved = rig();
  shelved.q.shelvedAt = 5;
  assert.deepEqual(shelved.m.endQuestsOnMovedGround(onCrypt(shelved.q)), [shelved.q], 'a quest set aside ends too');
});

test('LAND-ENDED left alone: a quest on ground the land kept, one already ending, the world\'s own, one finished; nothing ended tells nobody (mutants: each rung)', () => {
  const kept = rig();
  assert.deepEqual(kept.m.endQuestsOnMovedGround(() => false), []);
  assert.equal(kept.m.getQuest(kept.q.uid), kept.q);
  assert.equal(kept.topics(), 0, 'nothing ended: the talk untouched');
  const ending = rig();
  ending.q.ticksToEnd = 2;
  assert.deepEqual(ending.m.endQuestsOnMovedGround(() => true), [], 'one already ending runs to its own end');
  const own = rig();
  own.q.questName = 'S0000999';
  assert.deepEqual(own.m.endQuestsOnMovedGround(() => true), [], 'never the world\'s own');
  const done = rig();
  done.q.questComplete = true;
  assert.deepEqual(done.m.endQuestsOnMovedGround(() => true), [], 'nor one finished');
});

test('LAND-ENDED a shared copy leaves the party\'s step without being filed as a finished share (mutant: the step kept)', () => {
  const { m, q } = rig();
  m.sharedQuestNames.add('__QR');
  assert.deepEqual(m.endQuestsOnMovedGround(onCrypt(q)), [q]);
  assert.equal(m.sharedQuestNames.has('__QR'), false);
  assert.equal(m.finishedSharedQuestNames.has('__QR'), false, 'not finished - its ground moved');
});
