// The innkeeper's greeting and the bed agree. A room whose town now stands in another layout is found at every inn of
// the town, but only the inns it was rented at hold a bed: the enhanced tavern panel welcomes the player back only
// where the rest law would let them sleep.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mountEnhancedTavern } from '../../../src/ui/enhanced/enhancedTavern.js';
import { rentRoom, findRentedRoom, bedHeldHere } from '../../../src/systems/tavern.js';
import { canRest, BUILDING_TAVERN } from '../../../src/systems/rest/restSession.js';
import { createSceneCache, containsPermanentScene, interiorSceneName } from '../../../src/systems/sceneCache.js';
import { configureLayoutPins, _resetLayoutPins } from '../../../src/systems/layoutPins.js';
import {
  registerWorldDataAsset,
  _resetWorldDataReplacement,
  installWorldDataReplacement,
} from '../../../src/formats/worldData/worldDataReplacement.js';
import { makeLocationKey } from '../../../src/systems/worldDataVariants.js';
import { MINUTES_PER_DAY } from '../../../src/systems/gameDate.js';
import { withDom } from '../../invdrag.mjs';

const VILLAGE_MAP_ID = 1001;
const VILLAGE_LOCATION_KEY = makeLocationKey(17, 958);
const RENTED_INN_KEY = 0x305;
const OTHER_INN_KEY = 0x777;
const NOW_MINUTES = 99 * MINUTES_PER_DAY + 600;

/** The village's layout: Beautiful Villages rebuilds it when `villagesOn`, else it stands as Daggerfall's own. */
function villageLayout({ villagesOn }) {
  _resetLayoutPins();
  _resetWorldDataReplacement();
  installWorldDataReplacement();
  registerWorldDataAsset('location-17-958.json', {}, null, { priority: 10, vendor: 'beautiful-villages' });
  configureLayoutPins({
    vendorOn: (vendor) => villagesOn && vendor === 'beautiful-villages',
    vendorVersion: () => '1.4.2',
    locationKeyOfMapId: (mapId) => (mapId === VILLAGE_MAP_ID ? VILLAGE_LOCATION_KEY : null),
  });
}

/** The greeting the panel shows at one inn of the village. */
function greetingAt(buildingKey, entity, sceneCache) {
  return withDom((dom) => {
    const host = dom.mk('div');
    dom.body.append(host);
    const view = mountEnhancedTavern(host, {
      entity,
      rows: () => [],
      now: () => NOW_MINUTES,
      mapId: () => VILLAGE_MAP_ID,
      buildingKey: () => buildingKey,
      buildingName: () => 'The Unfortunate Sword',
      sceneCache: () => sceneCache,
      onExit: () => {},
    });
    const greeting = dom.doc.querySelector('.tavern-greeting')?.textContent ?? '';
    view.unmount();
    return greeting;
  });
}

/** Whether the rest law lets the player sleep at one inn of the village, asked as the building host asks it. */
function restAllowedAt(buildingKey, entity, sceneCache) {
  return canRest({
    inTownLocation: true,
    insideBuilding: true,
    buildingType: BUILDING_TAVERN,
    nowMinutes: NOW_MINUTES,
    restMarkers: 4,
    permanentScene: containsPermanentScene(sceneCache, interiorSceneName(VILLAGE_MAP_ID, buildingKey)),
    room: findRentedRoom(entity.rentedRooms, VILLAGE_MAP_ID, buildingKey, true),
  }).allowed;
}

const welcomedBack = (greeting) => greeting.startsWith('Welcome back');

test('the innkeeper welcomes the player back only at the inn where they rented, even when their room is found at every inn of the town (mutants: the greeting by the room alone; the held bed unread)', () => {
  try {
    villageLayout({ villagesOn: true });
    const entity = { name: 'Rin', rentedRooms: [], items: [], goldPieces: 0, stats: { personality: 50 } };
    const sceneCache = createSceneCache();
    rentRoom(entity.rentedRooms, {
      days: 3,
      nowMinutes: NOW_MINUTES,
      mapId: VILLAGE_MAP_ID,
      buildingKey: RENTED_INN_KEY,
      name: 'The Unfortunate Sword',
      sceneCache,
      rolls: () => 0,
    });
    assert.ok(welcomedBack(greetingAt(RENTED_INN_KEY, entity, sceneCache)), 'the inn the room was rented at');
    assert.ok(!welcomedBack(greetingAt(OTHER_INN_KEY, entity, sceneCache)), 'another inn of the town');

    villageLayout({ villagesOn: false });
    const room = entity.rentedRooms[0];
    assert.equal(findRentedRoom(entity.rentedRooms, VILLAGE_MAP_ID, OTHER_INN_KEY), room, 'the room is found at every inn');
    assert.ok(!welcomedBack(greetingAt(OTHER_INN_KEY, entity, sceneCache)), 'but no bed was rented at the other inn');
    assert.ok(welcomedBack(greetingAt(RENTED_INN_KEY, entity, sceneCache)), 'and the bed it was rented with is still held');
    for (const innKey of [RENTED_INN_KEY, OTHER_INN_KEY]) {
      assert.equal(
        welcomedBack(greetingAt(innKey, entity, sceneCache)),
        restAllowedAt(innKey, entity, sceneCache),
        `inn ${innKey}: the greeting and the rest law agree`,
      );
    }
  } finally {
    _resetLayoutPins();
    _resetWorldDataReplacement();
  }
});

test('a bed is held at an inn only with a room and that inn\'s own interior held for it (mutants: the held bed unread)', () => {
  const sceneCache = createSceneCache();
  const room = { mapId: VILLAGE_MAP_ID, buildingKey: RENTED_INN_KEY, expiryMinutes: NOW_MINUTES + MINUTES_PER_DAY };
  assert.equal(bedHeldHere(room, sceneCache, VILLAGE_MAP_ID, RENTED_INN_KEY), false, 'a room whose inn holds nothing');
  sceneCache.permanent.add(interiorSceneName(VILLAGE_MAP_ID, RENTED_INN_KEY));
  assert.equal(bedHeldHere(room, sceneCache, VILLAGE_MAP_ID, RENTED_INN_KEY), true);
  assert.equal(bedHeldHere(room, sceneCache, VILLAGE_MAP_ID, OTHER_INN_KEY), false, 'another inn of the town');
  assert.equal(bedHeldHere(null, sceneCache, VILLAGE_MAP_ID, RENTED_INN_KEY), false, 'a held interior with no room');
  assert.equal(bedHeldHere(room, null, VILLAGE_MAP_ID, RENTED_INN_KEY), false, 'a host that keeps no interiors');
});
