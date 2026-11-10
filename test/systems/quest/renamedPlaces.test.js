// A save made before a place or a named person was named again reads back under the name the game has now: the
// world finds the keep by its name (a reveal throws on a name it cannot find) and talk knows the lord by his.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { renamedSite } from '../../../src/systems/quest/renamedPlaces.js';
import { Place } from '../../../src/systems/quest/place.js';
import { Person } from '../../../src/systems/quest/person.js';
import { FACTION_TYPES } from '../../../src/formats/factionFile.js';
import { RR_KEEP_NAME } from '../../../src/systems/roleplayRealism/rrWorld.js';
import { RR_FACTION_IDS, RR_TEXT } from '../../../src/systems/roleplayRealism/rrQuestLine.js';

const KEEP = { siteType: 0, mapId: 51938, regionIndex: 16, regionName: 'Wrothgarian Mountains', locationName: 'Northrock Fort' };

test('RENAMED-PLACES: the keep a save names by its old name is the keep the game has now; nothing else is touched', () => {
  assert.deepEqual(renamedSite(KEEP), { ...KEEP, locationName: RR_KEEP_NAME });
  assert.equal(KEEP.locationName, 'Northrock Fort', 'the site handed in is read, not written');
  assert.equal(RR_KEEP_NAME, 'Grayhold');
  for (const sd of [
    { ...KEEP, locationName: RR_KEEP_NAME },
    { ...KEEP, locationName: 'Daggerfall' },
    { ...KEEP, regionIndex: 61 }, // the same name past the Bay is another place
    { ...KEEP, locationName: 'constructor' },
  ])
    assert.equal(renamedSite(sd), sd, `${sd.regionIndex}:${sd.locationName} is its own`);
  assert.equal(renamedSite(null), null);
  assert.deepEqual(renamedSite({ regionIndex: 16 }), { regionIndex: 16 });
});

test('RENAMED-PLACES: a Place restored from a save holds the keep\'s name now, and the save it came from is not changed', () => {
  const data = { scope: 2, name: '_fort_', p1: 1, p2: 0x73a1, p3: -1, siteDetails: KEEP };
  const place = new Place(null);
  place.restoreSaveData(data);
  assert.equal(place.siteDetails.locationName, RR_KEEP_NAME);
  assert.equal(place.siteDetails.mapId, 51938);
  assert.equal(data.siteDetails.locationName, 'Northrock Fort', 'the save is read, not written');
  const town = new Place(null);
  town.restoreSaveData({ ...data, siteDetails: { ...KEEP, regionIndex: 61 } });
  assert.equal(town.siteDetails.locationName, 'Northrock Fort', 'a place past the Bay keeps its name');
});

test('RENAMED-PLACES: a person named by a faction record takes the record\'s name now; a drawn name is kept', () => {
  const lord = { id: RR_FACTION_IDS.LordVerathon, type: FACTION_TYPES.Individual, name: RR_TEXT.lordVerathonName };
  const guild = { id: 40, type: FACTION_TYPES.Group, name: 'The Fighters Guild' };
  const records = new Map([
    [lord.id, lord],
    [guild.id, guild],
  ]);
  const quest = { hooks: { world: { getFactionData: (id) => records.get(id) ?? null } } };
  const saved = new Person(quest).getSaveData();
  const named = new Person(quest);
  named.restoreSaveData({ ...saved, factionID: lord.id, displayName: 'Lord Verathon' });
  assert.equal(named.displayName, 'Lord Edric Vane');
  const drawn = new Person(quest);
  drawn.restoreSaveData({ ...saved, factionID: guild.id, displayName: 'Hana Ebonheart' });
  assert.equal(drawn.displayName, 'Hana Ebonheart');
});
