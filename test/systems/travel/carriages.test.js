// The carriage drivers (src/systems/travel/carriages.js): the fare by distance, the same in the Bay and past it; the
// driver's popup toggles and his words for the two that never change; the ride billed as Daggerfall's fast travel by
// road; the drivers' faction and service; and the hosts' door - the driver's map pushed past the travel map's door
// with the enemies, the indoors and the sun still asked, and its ride let through the online floor.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import {
  CARRIAGE_TEXT, CARRIAGE_DRIVERS_FACTION_ID, CARRIAGE_DRIVERS_FACTION, CARRIAGE_DRIVER_FLATS, CARRIAGE_BOARDING_FARE,
  CARRIAGE_FARE_PER_PIXEL, CARRIAGE_RIDE_CALCULATORS, carriageFare, carriagePopUpDefaults, carriageTogglePress,
  carriageToggleRefusalText, carriageTrip, installCarriages, carriageService, _resetCarriages, carriageGoesTo,
  CARRIAGE_DESTINATION_TYPES,
} from '../../../src/systems/travel/carriages.js';
import { customFactions, _resetCustomFactions, SOCIAL_GROUPS } from '../../../src/formats/factionFile.js';
import { getCustomMerchantService, getCustomMerchantServiceLabel, hasCustomMerchantService, _resetMerchantServices } from '../../../src/systems/guild/guildServices.js';
import { staticNpcRoute } from '../../../src/systems/guild/guildServiceFlow.js';
import { calculateTravelTime } from '../../../src/systems/travel/travel.js';
import { guildFastTravel } from '../../../src/systems/guild/guildVariants.js';
import { TravelPopUpWindow } from '../../../src/ui/travel/travelPopUp.js';
import { CLIMATES, LOCATION_TYPES } from '../../../src/formats/mapsFile.js';

const read = (path) => readFileSync(new URL(`../../../${path}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');

test('carriage fare: a boarding fare and a share for every map pixel of the straight line, either way, in the Bay and past it', () => {
  assert.equal(carriageFare({ x: 300, y: 200 }, { x: 300, y: 200 }), CARRIAGE_BOARDING_FARE, 'a ride nowhere is the boarding fare');
  assert.equal(carriageFare({ x: 300, y: 200 }, { x: 400, y: 200 }), CARRIAGE_BOARDING_FARE + 100 * CARRIAGE_FARE_PER_PIXEL);
  assert.equal(carriageFare({ x: 300, y: 200 }, { x: 330, y: 240 }), Math.round(CARRIAGE_BOARDING_FARE + 50 * CARRIAGE_FARE_PER_PIXEL), 'the straight line, not the steps');
  assert.equal(carriageFare({ x: 330, y: 240 }, { x: 300, y: 200 }), carriageFare({ x: 300, y: 200 }, { x: 330, y: 240 }));
  // from a Bay city to a world pixel past it, far into the continent's frame
  const pastBay = carriageFare({ x: 300, y: 200 }, { x: 2300, y: 1700 });
  assert.equal(pastBay, Math.round(CARRIAGE_BOARDING_FARE + Math.hypot(2000, 1500) * CARRIAGE_FARE_PER_PIXEL));
  assert.ok(Number.isInteger(pastBay) && pastBay > carriageFare({ x: 300, y: 200 }, { x: 400, y: 200 }));
});

test('carriage popup toggles: cautious, by road, at inns; the transport and sleep presses are the driver\'s words, the speed the base\'s', () => {
  assert.deepEqual(carriagePopUpDefaults(), { speedCautious: true, travelShip: false, sleepModeInn: true });
  assert.notEqual(carriagePopUpDefaults(), carriagePopUpDefaults(), 'a new object each time');
  for (const press of ['transportClick', 'transportToggle']) assert.equal(carriageTogglePress(press), 'roadOnly');
  for (const press of ['sleepClick', 'sleepToggle']) assert.equal(carriageTogglePress(press), 'innsPaid');
  assert.equal(carriageTogglePress('speedToggle'), null);
  // the words both skins show, read from the one law
  assert.equal(carriageToggleRefusalText('transportClick'), CARRIAGE_TEXT.roadOnly);
  assert.equal(carriageToggleRefusalText('sleepToggle'), CARRIAGE_TEXT.innsPaid);
  assert.equal(carriageToggleRefusalText('speedToggle'), null);
  for (const key of ['roadOnly', 'innsPaid', 'serviceLabel']) assert.ok(CARRIAGE_TEXT[key].length > 0);
});

test('carriage trip: Daggerfall\'s time by road as on horseback, the guild\'s blessing folded in, and the fare by distance with no coin-only share', () => {
  const asked = [];
  const stubCalculators = {
    calculateTravelTime: (start, end, options, climate) => { asked.push({ options, climate: climate(0, 0) }); return { minutes: 600, oceanPixels: 2 }; },
    guildFastTravel: (entity, minutes) => (entity?.blessed ? minutes / 2 : minutes),
  };
  const ride = carriageTrip({ start: { x: 10, y: 10 }, end: { x: 40, y: 50 }, speedCautious: false, getClimateIndex: () => 231, playerEntity: { blessed: true }, calc: stubCalculators });
  assert.deepEqual(asked, [{ options: { speedCautious: false, sleepModeInn: true, travelShip: false, hasHorse: true, hasCart: false }, climate: 231 }]);
  assert.deepEqual(ride, { minutes: 300, oceanPixels: 2, piecesCost: 0, totalCost: carriageFare({ x: 10, y: 10 }, { x: 40, y: 50 }) });
  // with no calculators handed in, the game's own laws - the ones the page and the realm both bill by
  assert.deepEqual({ ...CARRIAGE_RIDE_CALCULATORS }, { calculateTravelTime, guildFastTravel });
  const real = carriageTrip({ start: { x: 100, y: 100 }, end: { x: 130, y: 110 }, speedCautious: true, getClimateIndex: () => CLIMATES.Mountain });
  const horse = calculateTravelTime({ x: 100, y: 100 }, { x: 130, y: 110 }, { speedCautious: true, sleepModeInn: true, hasHorse: true }, () => CLIMATES.Mountain);
  assert.equal(real.minutes, horse.minutes);
});

test('carriage drivers: one faction of merchants, so a click outdoors opens the merchant popup with the carriage as its service; installed once', () => {
  _resetCustomFactions(); _resetMerchantServices(); _resetCarriages();
  try {
    assert.equal(installCarriages(), true);
    assert.equal(installCarriages(), false, 'once');
    const faction = customFactions().get(CARRIAGE_DRIVERS_FACTION_ID);
    assert.equal(faction?.name, 'Carriage Drivers');
    // the Teachers of Dibella's two sprites, male and female, and no faction portrait: each driver shows his own
    const { man, lady } = CARRIAGE_DRIVER_FLATS;
    assert.deepEqual([faction.sgroup, faction.face, faction.flat1, faction.flat2], [SOCIAL_GROUPS.Merchants, -1, (man.archive << 7) + man.record, (lady.archive << 7) + lady.record]);
    assert.deepEqual([man.archive, man.record, lady.archive, lady.record], [182, 23, 182, 27]);
    assert.equal(CARRIAGE_DRIVERS_FACTION.id, CARRIAGE_DRIVERS_FACTION_ID);
    assert.ok(CARRIAGE_DRIVERS_FACTION_ID > 977, 'past FACTION.TXT\'s own');
    assert.equal(hasCustomMerchantService(CARRIAGE_DRIVERS_FACTION_ID), true);
    assert.equal(getCustomMerchantServiceLabel(CARRIAGE_DRIVERS_FACTION_ID), CARRIAGE_TEXT.serviceLabel);
    const route = staticNpcRoute({ npcFactionId: CARRIAGE_DRIVERS_FACTION_ID, npcFaction: faction, insideBuilding: false, hasCustomMerchantService });
    assert.deepEqual(route, { kind: 'merchant', service: 'sell' });
  } finally { _resetCustomFactions(); _resetMerchantServices(); _resetCarriages(); }
});

test('carriage drivers: a faction id already taken registers no service', (testContext) => {
  _resetCustomFactions(); _resetMerchantServices(); _resetCarriages();
  const warned = [];
  testContext.mock.method(console, 'warn', (line) => warned.push(line));
  try {
    customFactions().set(CARRIAGE_DRIVERS_FACTION_ID, { id: CARRIAGE_DRIVERS_FACTION_ID, name: 'Someone else' });
    assert.equal(installCarriages(), true);
    assert.equal(hasCustomMerchantService(CARRIAGE_DRIVERS_FACTION_ID), false);
    assert.equal(warned.length, 1);
  } finally { _resetCustomFactions(); _resetMerchantServices(); _resetCarriages(); }
});

test('carriage service: enemies near say the travel map\'s line and open nothing; else the driver\'s map; a host with no map answers none', () => {
  _resetCustomFactions(); _resetMerchantServices(); _resetCarriages();
  try {
    installCarriages();
    const said = [], opened = [];
    const door = (near) => ({ enemiesNearby: () => near, enemiesText: 'You cannot travel with enemies nearby.', messageBox: (text) => said.push(text), openCarriageMap: () => { opened.push('map'); return {}; } });
    assert.equal(getCustomMerchantService(CARRIAGE_DRIVERS_FACTION_ID)(door(true)), false);
    assert.deepEqual([said, opened], [['You cannot travel with enemies nearby.'], []]);
    assert.equal(carriageService(door(false)), true);
    assert.deepEqual(opened, ['map']);
    assert.equal(carriageService({ openCarriageMap: () => null }), false);
  } finally { _resetCustomFactions(); _resetMerchantServices(); _resetCarriages(); }
});

test('carriage popup (classic): the carriage\'s toggles and fare, never walked though Travel Options would walk it, the driver\'s box for the fixed toggles, and the ride told to the host', () => {
  const popUpDeps = (overrides = {}) => ({
    getPlayerPixel: () => ({ x: 100, y: 100 }), getClimateIndex: () => CLIMATES.Mountain, gold: () => 1000, goldPieces: () => 1000,
    travelOptions: () => ({ settings: { cautiousTravel: true, stopAtInnsTravel: true } }), ...overrides,
  });
  const popUp = new TravelPopUpWindow({ x: 120, y: 100 }, popUpDeps({ carriage: true }));
  assert.deepEqual([popUp.speedCautious, popUp.travelShip, popUp.sleepModeInn, popUp.walkedTrip], [true, false, true, false]);
  assert.deepEqual([popUp.trip.totalCost, popUp.trip.piecesCost], [carriageFare({ x: 100, y: 100 }, { x: 120, y: 100 }), 0]);
  popUp.input('KeyT');
  assert.deepEqual([popUp.top, popUp._carriageText], ['carriageBox', CARRIAGE_TEXT.roadOnly], 'T is the foot/horse button\'s toggle');
  popUp.input('Escape');
  assert.equal(popUp.top, 'carriageBox', 'nothing but OK closes it');
  popUp.input('KeyO');
  assert.equal(popUp.top, null);
  popUp.input('KeyN');
  assert.deepEqual([popUp.top, popUp._carriageText, popUp.sleepModeInn], ['carriageBox', CARRIAGE_TEXT.innsPaid, true]);
  popUp.input('Enter');
  let went = null;
  const riding = new TravelPopUpWindow({ x: 120, y: 100 }, popUpDeps({ carriage: true, onTravel: (position, tripOptions, computed) => { went = { tripOptions, computed }; } }));
  riding.begin();
  assert.equal(riding.doFastTravel, true, 'the gold check, then the countdown');
  for (let i = 0; i < 400 && !riding.done; i++) riding.tick(0.06);
  assert.equal(went?.tripOptions.carriage, true);
  assert.equal(went?.computed.totalCost, riding.trip.totalCost);
});

test('carriage door: the merchant popup names the driver\'s service by its own label; the driver\'s map asks indoors, the art and, online, the sun, and its ride passes the online floor', () => {
  assert.match(read('src/ui/merchant/merchantServiceDoor.js'), /\{\n\s*label: hooks\.label \?\? merchantServiceLabel\(hooks\.service\),\n\s*onClick: \(\) => \{\n\s*close\(\);\n\s*hooks\.onService\?\.\(\);\n\s*\},\n\s*\},/);
  const world = read('src/scenes/world.js');
  const open = world.slice(world.indexOf('function openCarriageMap() {'), world.indexOf('function openTeleportMap(opts = {}) {'));
  assert.match(open, /if \(\(modes\?\.mode \?\? 'exterior'\) !== 'exterior'\) \{ townTalk\.say\(localizedText\('cannotTravelIndoors', CANNOT_TRAVEL_INDOORS_TEXT\)\); return null; \}/);
  assert.match(open, /if \(!travelMapDoorReady\(\)\) \{ townTalk\.say\('\(the travel map art is unavailable\)'\); return null; \}/);
  assert.match(open, /if \(sharedClockOn\(\)\) \{\s*\n\s*const nowMin = Math\.floor\(skyMinutes\(\)\);\s*\n\s*const cfb = careerFastTravelBlock\(playerEntity, nowMin\);[^\n]*\n\s*if \(cfb\) \{ sayWithNightfall\(cfb\.text\); if \(cfb\.hint\) townTalk\.say\(cfb\.hint\); return null; \}\s*\n\s*const ftb = racialFastTravelBlock\(playerEntity, nowMin\);\s*\n\s*if \(ftb\) \{ sayWithNightfall\(ftb\.text\); if \(ftb\.hint\) townTalk\.say\(ftb\.hint\); return null; \}/);
  assert.match(open, /carriage: true,\n\s*travelOptions: \(\) => null,[^\n]*\n\s*onTravel: \(pick, tripOptions, computed\) => \{ fastTravelTo\(pick, \{ \.\.\.tripOptions, carriage: true \}, computed\); \},/, 'straight to fastTravelTo: never the online floor');
  assert.match(world, /if \(isOnlinePage\(\) && !opts\?\.travelShip\) \{ townTalk\.say\(ONLINE_LAND_TRAVEL_REFUSAL\); hudFade\.clearFade\(\); \} else fastTravelTo\(pick, opts, computed\);/, 'the floor the player\'s own map meets');
  assert.match(world, /openCarriageMap,\n\s+travelEnemiesNearby: \(\) => duelEnemyNear\(\) \|\| areEnemiesNearby\(\[\.\.\.cityGuards\.guards, \.\.\.exteriorFoes\.foes\]\) \|\| navalHostileNear\(\),/);
  assert.match(world, /travelViewAllowed: \(\) => !extra\.carriage && !!travelView && travelViewAllowed\(\)\.ok,/, 'a driver\'s map has no Overworld door');
  const modes = read('src/scenes/worldModes.js');
  assert.match(modes, /openCarriageMap: \(\) => host\.openCarriageMap\?\.\(\) \?\? null,/);
  assert.match(modes, /\(mode === 'interior' \? mountInterior : mountServiceWindow\)\(createMerchantServiceWindow\(\{/);
});

test('carriage destinations: a driver goes to a city, a hamlet, a village or a tavern, and to no other kind of place', () => {
  const towns = [LOCATION_TYPES.TownCity, LOCATION_TYPES.TownHamlet, LOCATION_TYPES.TownVillage, LOCATION_TYPES.Tavern];
  assert.deepEqual([...CARRIAGE_DESTINATION_TYPES].sort(), [...towns].sort());
  for (const [name, locationType] of Object.entries(LOCATION_TYPES)) {
    assert.equal(carriageGoesTo(locationType), towns.includes(locationType), name);
  }
  assert.equal(carriageGoesTo(null), false, 'a place of no known type is refused');
  assert.equal(carriageGoesTo(undefined), false);
  assert.match(CARRIAGE_TEXT.townsOnly, /towns, villages and taverns/);
});
