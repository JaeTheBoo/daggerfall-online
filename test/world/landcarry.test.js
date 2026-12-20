// A save made on an older land past the Bay is carried onto today's as it loads (world/tamriel/landCarry.js), before
// the character reads it: its records past the Bay let go, and its player wakes in a town, the place it names or the
// town nearest its carried spot. The server's leap book carries the same stamp, so the move is never counted as a warp.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { PICTURE_CITIES, carriedPixel, carryPastLand, carriedTown, madeOnOlderLand, placeIdKept, placeOfSave, saveStanding, pastBay, CSA_RECORD, siteOnMovedGround } from '../../src/world/tamriel/landCarry.js';
import { snapshotPlayer, restorePlayer } from '../../src/systems/save/save.js';
import { lairPlaceId } from '../../src/world/tamrielDungeons.js';
import { COME_SAIL_AWAY_VENDOR } from '../../src/systems/comeSailAway/comeSailAway.js';
import { FLEET_SAVE_VENDOR, FLEET_MAX, restoreFleetSaveData, titleOf, fleetShip, _resetFleetForTests } from '../../src/systems/fleet.js';
import { LAND_LAW, landOfStamp } from '../../src/world/tamriel/landLaw.js';
import { landCarried, landCarriedText, landQuestsEndedText } from '../../src/scenes/landCarryHost.js';
import { arenaPlaceId } from '../../src/world/arenaLocations.js';
import { capitalPlaceId } from '../../src/world/tamrielCapitals.js';
import { countryPlaceId, countryOrdinal } from '../../src/world/tamrielCountry.js';
import { DRAGON_WHERE } from '../../src/systems/dragon/dragonKeep.js';
import { HCC_VENDOR, WAGON_MODE, HORSE_MODE, newSaveData } from '../../src/systems/horse/horseCartLaw.js';
import { leapBookOf, landingJudged, leapStood } from '../../src/net/realm/leapLaw.js';

const native = (x, y) => [(x + 0.5) * 32768, (499 - y + 0.5) * 32768];
const IC_OLD = [2062, 651], IC_NEW = [1482, 926];

test('land carry: the Bay stands still, a city of the old map lands beside itself on the lore land, and a spot beside the Bay barely moves', () => {
  assert.equal(LAND_LAW, 1);
  assert.deepEqual([landOfStamp(undefined), landOfStamp(0), landOfStamp(1), landOfStamp('1'), landOfStamp(-2)], [0, 0, 1, 0, 0]);
  for (const [x, y] of [[0, 0], [999, 499], [500, 250]]) assert.deepEqual(carriedPixel(x, y), { x, y });
  for (const [ox, oy, nx, ny] of PICTURE_CITIES) {
    const c = carriedPixel(ox, oy);
    assert.ok(Math.hypot(c.x - nx, c.y - ny) <= 2, `${ox},${oy} carried to ${c.x},${c.y}, not beside ${nx},${ny}`);
  }
  const near = carriedPixel(1003, 250);
  assert.ok(Math.hypot(near.x - 1003, near.y - 250) < 12, `beside the Bay: ${near.x},${near.y}`);
  assert.deepEqual([pastBay(500, 250), pastBay(1003, 250), pastBay(100, -3000)], [false, true, false], 'an isle past the Veil is no land past the Bay');
});

test('land carry: a place keeps its id where it is an Arena or lore place or a capital, never where its id is made from its pixel', () => {
  const arena = arenaPlaceId({ provinceIndex: 3, id: 7 }), cap = capitalPlaceId(2), country = countryPlaceId(countryOrdinal(1500, 300));
  assert.deepEqual([placeIdKept(arena), placeIdKept(cap), placeIdKept(country), placeIdKept(1234), placeIdKept('x')], [true, true, false, false, false]);
  assert.equal(placeOfSave({ mapTableData: { mapId: arena } }), arena);
  assert.equal(placeOfSave({ mapTableData: { mapId: country } }), undefined);
  assert.equal(placeOfSave(null), undefined);
  assert.deepEqual(saveStanding({ locationKey: 'world', world: { pixel: { x: 1, y: 2 }, place: 9 } }), { x: 1, y: 2, mapId: 9 });
  assert.deepEqual(saveStanding({ locationKey: 'dungeon:77', dungeon: { pixel: { x: 3, y: 4 } } }), { x: 3, y: 4, mapId: 77 });
  assert.equal(saveStanding({ locationKey: 'elsewhere' }), null);
});

/** A save from the traced map: standing where `at` says, with a record of each kind past the Bay and in it. */
function oldSave(at = { locationKey: 'world', world: { pixel: { x: IC_OLD[0], y: IC_OLD[1] }, nativeX: 1, nativeZ: 2, y: 3 } }) {
  const [wx, wz] = native(2000, 600), [bx, bz] = native(500, 250);
  return {
    v: 1,
    ...at,
    anchorPosition: { pixel: { x: 2000, y: 600 } },
    boardShipPosition: { mapPixel: { x: 2100, y: 700 } },
    dragonKeep: { where: DRAGON_WHERE.Waiting, nx: wx, nz: wz, bags: [{ id: 1 }] },
    portalBook: [{ m: 1, d: [2000, 600] }, { m: 2, d: [500, 250] }],
    sceneCache: {
      permanentScenes: ['DaggerfallWorld [mapX=2001, mapY=601]'],
      scenes: [
        { sceneName: 'DaggerfallWorld [mapX=2000, mapY=600]' },
        { sceneName: 'DaggerfallWorld [mapX=2001, mapY=601]' },
        { sceneName: 'DaggerfallWorld [mapX=500, mapY=250]' },
        { sceneName: 'DaggerfallInterior [MapID=12, BuildingKey=3]' },
      ],
    },
    modData: { [HCC_VENDOR]: { ...newSaveData(), Mode: WAGON_MODE.Deployed, WorldX: wx, WorldZ: wz, HorseMode: HORSE_MODE.HitchedToWagon }, other: { x: 1 } },
    _bay: { bx, bz },
  };
}

test('land carry: a save from the traced map standing past the Bay wakes in the town nearest its carried spot; its records past the Bay let go, those in the Bay kept, and the Portal Book left to its own law', () => {
  const snap = oldSave();
  const asked = [];
  const town = carriedTown(carryPastLand(snap), { placeAt: () => assert.fail('no place named'), townNear: (p) => (asked.push(p), { x: IC_NEW[0], y: IC_NEW[1], name: 'Imperial City' }) });
  assert.deepEqual(town, { x: IC_NEW[0], y: IC_NEW[1], name: 'Imperial City' });
  assert.ok(Math.hypot(asked[0].x - IC_NEW[0], asked[0].y - IC_NEW[1]) <= 2, 'asked near the city the save stood in, carried');
  assert.equal(snap.land, LAND_LAW);
  assert.equal(snap.anchorPosition, null);
  assert.equal(snap.boardShipPosition, null);
  assert.equal(snap.dragonKeep.where, DRAGON_WHERE.Away);
  assert.deepEqual(snap.dragonKeep.bags, [{ id: 1 }], 'its saddlebags kept');
  assert.deepEqual(snap.portalBook.map((s) => s.m), [1, 2], 'each spot follows its town when the book opens (portalBookOnLand)');
  assert.deepEqual(snap.sceneCache.scenes.map((s) => s.sceneName), ['DaggerfallWorld [mapX=2001, mapY=601]', 'DaggerfallWorld [mapX=500, mapY=250]', 'DaggerfallInterior [MapID=12, BuildingKey=3]']);
  const cart = snap.modData[HCC_VENDOR];
  assert.deepEqual([cart.Mode, cart.WorldX, cart.WagonStabled, cart.HorseMode, cart.HorseStabled], [WAGON_MODE.WithPlayer, 0, true, HORSE_MODE.WithPlayer, true]);
  assert.deepEqual(snap.modData.other, { x: 1 });
  // carried once: the stamp stands, and a second load leaves the save as it is
  assert.equal(carryPastLand(snap), null);
});

test('land carry: a save that names a place keeping its id wakes at that place; one in a dungeon made from its pixel at the nearest town', () => {
  const arena = arenaPlaceId({ provinceIndex: 5, id: 2 });
  const inside = oldSave({ locationKey: 'world', world: { pixel: { x: 1800, y: 900 } }, interior: { mapId: arena } });
  assert.deepEqual(carriedTown(carryPastLand(inside), { placeAt: (id) => (id === arena ? { x: 1300, y: 950, name: 'Skingrad' } : null), townNear: () => assert.fail('the place named') }), { x: 1300, y: 950, name: 'Skingrad' });
  const gone = oldSave({ locationKey: 'world', world: { pixel: { x: 1800, y: 900 }, place: arena } });
  assert.equal(carriedTown(carryPastLand(gone), { placeAt: () => null, townNear: () => ({ x: 5, y: 6, name: '' }) })?.x, 5, 'a place no longer found: the nearest town');
  const lair = countryPlaceId(countryOrdinal(2400, 600));
  const dungeon = oldSave({ locationKey: `dungeon:${lair}`, dungeon: { pixel: { x: 2400, y: 600 }, mapId: lair } });
  assert.deepEqual(carriedTown(carryPastLand(dungeon), { placeAt: () => assert.fail('its id is its old pixel'), townNear: () => ({ x: 7, y: 8, name: 'Bravil' }) }), { x: 7, y: 8, name: 'Bravil' });
});

test('land carry: a save in the Bay stays put, stamped, with only its records past the Bay let go; a save from today\'s land is never touched; a wagon in the Bay stays parked', () => {
  const bay = oldSave({ locationKey: 'world', world: { pixel: { x: 500, y: 250 } } });
  const { bx, bz } = bay._bay;
  bay.modData[HCC_VENDOR] = { ...newSaveData(), Mode: WAGON_MODE.Deployed, WorldX: bx, WorldZ: bz, HorseMode: HORSE_MODE.LooseStationary, HorseWorldX: native(2000, 600)[0], HorseWorldZ: native(2000, 600)[1] };
  assert.deepEqual(carryPastLand(bay), { stood: null }, 'carried, standing in the Bay');
  assert.equal(carriedTown(carryPastLand(bay), { placeAt: () => assert.fail(), townNear: () => assert.fail() }), null, 'carried once, and the player stays put');
  assert.equal(bay.land, LAND_LAW);
  assert.equal(bay.anchorPosition, null, 'the mark past the Bay let go');
  const cart = bay.modData[HCC_VENDOR];
  assert.deepEqual([cart.Mode, cart.WorldX, cart.WagonStabled, cart.HorseMode, cart.HorseStabled], [WAGON_MODE.Deployed, bx, false, HORSE_MODE.WithPlayer, true], 'the wagon in the Bay parked, the horse past it stabled');
  const today = { ...oldSave(), land: LAND_LAW };
  const before = JSON.stringify(today);
  assert.equal(madeOnOlderLand(today), false);
  assert.equal(carryPastLand(today), null);
  assert.equal(JSON.stringify(today), before);
  assert.equal(carryPastLand(null), null);
  assert.equal(carriedTown(null, { placeAt: () => null, townNear: () => null }), null);
});

test('land carry: a boat past the Bay is laid up as the Fleet sends one away - her hold kept under her number, her title in the book, no port named - while a passage ship, a boat with no number, a hull or a ledger the Fleet cannot keep, and the Bay\'s and the isles\' boats stay; the helm follows its boat', () => {
  assert.equal(CSA_RECORD, COME_SAIL_AWAY_VENDOR);
  const PAST = { X: 2000, Y: 600 }, BAY = { X: 500, Y: 250 }, ISLE = { X: 100, Y: -3000 };
  const boat = (UID, MapPixel, more = {}) => ({ UID, Hull: 1, Variant: 2, MapPixel, Position: { x: 1, y: 2, z: 3 }, Direction: { x: 0, y: 0, z: 1 }, Items: [], lights: false, inside: false, ...more });
  const inBaySave = () => oldSave({ locationKey: 'world', world: { pixel: { x: 500, y: 250 } } });
  const carry = (snap) => carriedTown(carryPastLand(snap), { placeAt: () => assert.fail(), townNear: () => assert.fail() });
  try {
    const snap = inBaySave();
    snap.modData[CSA_RECORD] = {
      placedBoats: [
        boat(11, PAST, { Items: [{ id: 'rope' }], Value: 9000 }),
        boat(22, PAST, { Hull: 4, Variant: 0, Items: [{ id: 'sail' }] }),
        boat(33, BAY),
        boat(44, PAST, { Charter: { to: { name: 'Sentinel', px: 1, py: 2 } } }),
        boat(0, PAST),
        boat(88, PAST, { Variant: 5 }),
        boat(55, ISLE),
        boat(66, PAST, { Hull: 9 }),
        boat(77, null),
      ],
      currentBoat: 2,
      packedCargoes: { 22: [{ id: 'old' }] },
    };
    snap.modData[FLEET_SAVE_VENDOR] = { v: 1, ships: [{ uid: 22, hull: 4, variant: 0, value: 150000, name: 'Wave', upgrades: { hull: 2 }, credit: null, port: { name: 'Daggerfall' }, title: true }, { uid: 88, hull: 1, variant: 0, title: false }], crossed: [] };
    assert.equal(carry(snap), null);
    const csa = snap.modData[CSA_RECORD];
    assert.deepEqual(csa.placedBoats.map((b) => b.UID), [33, 44, 0, 55, 66, 77]);
    assert.equal(csa.currentBoat, 0, 'the helm on the Bay\'s boat, at her new place in the list');
    assert.deepEqual(csa.packedCargoes, { 11: [{ id: 'rope' }], 22: [{ id: 'old' }, { id: 'sail' }] }, 'each hold under her number, after what was kept there');
    const ships = snap.modData[FLEET_SAVE_VENDOR].ships;
    assert.deepEqual(ships.map((s) => [s.uid, s.hull, s.variant, s.port, s.title]), [[22, 4, 0, null, true], [88, 1, 5, null, true], [11, 1, 2, null, true]], 'the record of a Large Boat takes her rig as she was laid up');
    assert.deepEqual([ships[0].name, ships[0].upgrades], ['Wave', { hull: 2 }], 'her name and refits kept');
    // the Fleet's own restore keeps both, each with her title in the book and her worth
    restoreFleetSaveData(snap.modData[FLEET_SAVE_VENDOR]);
    assert.deepEqual([titleOf(11)?.UID, titleOf(22)?.UID, fleetShip(11)?.value, fleetShip(11)?.variant], [11, 22, 9000, 2]);
    assert.equal(titleOf(44), null, 'no title for a booked passage\'s ship');

    const full = inBaySave();
    full.modData[CSA_RECORD] = { placedBoats: [boat(11, PAST), boat(22, PAST)], currentBoat: 1, packedCargoes: {} };
    const ledger = Array.from({ length: FLEET_MAX }, (_, i) => ({ uid: i === 0 ? 22 : 1000 + i, hull: 0, variant: 0, title: true }));
    full.modData[FLEET_SAVE_VENDOR] = { v: 1, ships: ledger, crossed: [] };
    carry(full);
    assert.deepEqual(full.modData[CSA_RECORD].placedBoats.map((b) => b.UID), [11], 'no room in the ledger for a new record: she stands');
    assert.equal(full.modData[CSA_RECORD].currentBoat, -1, 'the helm let go with the boat laid up');
    assert.equal(full.modData[FLEET_SAVE_VENDOR].ships.length, FLEET_MAX);
    const late = inBaySave();
    late.modData[CSA_RECORD] = { placedBoats: [boat(99, PAST)], currentBoat: -1 };
    late.modData[FLEET_SAVE_VENDOR] = { v: 1, ships: [...ledger.slice(1), { uid: 1, hull: 0 }, { uid: 99, hull: 1 }], crossed: [] };
    carry(late);
    assert.deepEqual(late.modData[CSA_RECORD].placedBoats.map((b) => b.UID), [99], 'her record past the restore\'s reach: she stands');

    const fresh = inBaySave();
    fresh.modData[CSA_RECORD] = { placedBoats: [boat(11, PAST)], currentBoat: -1 };
    carry(fresh);
    assert.deepEqual(fresh.modData[FLEET_SAVE_VENDOR]?.ships.map((s) => [s.uid, s.title]), [[11, true]], 'a ledger made for a save that had none');
    assert.deepEqual(fresh.modData[CSA_RECORD].placedBoats, []);

    const bayOnly = inBaySave();
    bayOnly.modData[CSA_RECORD] = { placedBoats: [boat(33, BAY)], currentBoat: -1 };
    carry(bayOnly);
    assert.deepEqual(bayOnly.modData[CSA_RECORD].placedBoats.map((b) => b.UID), [33]);
    assert.equal(bayOnly.modData[FLEET_SAVE_VENDOR], undefined, 'no ledger made where nothing was laid up');
  } finally {
    _resetFleetForTests();
  }
});

test('land carry: the host finds a place by id on the registry and the nearest town as /unstuck does, and says where the player woke', () => {
  const arena = arenaPlaceId({ provinceIndex: 1, id: 1 });
  const worldPlaces = { byMapId: (id) => (id === arena ? { px: 40, py: -300, name: 'Solitude' } : null) };
  const kinds = [];
  const nearestTownOf = (p, accept) => { kinds.push(accept({ kind: 'city' }), accept({ kind: 'temple' })); return { mapPixel: { x: 9, y: 10 }, place: { name: 'Bruma' } }; };
  assert.deepEqual(landCarried(carryPastLand(oldSave({ locationKey: 'world', world: { pixel: { x: 1500, y: -480 }, place: arena } })), { worldPlaces, nearestTownOf }), { x: 40, y: -300, name: 'Solitude' });
  assert.deepEqual(landCarried(carryPastLand(oldSave()), { worldPlaces, nearestTownOf }), { x: 9, y: 10, name: 'Bruma' });
  assert.deepEqual(kinds, [true, false], 'a town, never a temple alone');
  for (const text of [landCarriedText('Bruma'), landCarriedText('')]) for (const s of text.split(/(?<=\.)\s/)) assert.ok(s.split(/\s+/).length <= 25, s);
  assert.match(landCarriedText('Bruma'), /You wake in Bruma\.$/);
});

test('land carry: a quest whose site stood on a countryside place or a lair past the Bay ends quietly when an older save loads, told once; a capital\'s, an Arena place\'s and the Bay\'s sites stand, and a save on today\'s land ends none', () => {
  const country = countryPlaceId(countryOrdinal(2400, 600));
  assert.deepEqual([country, lairPlaceId(77), capitalPlaceId(0, 0), arenaPlaceId({ provinceIndex: 5, id: 2 }), 1234, null].map((mapId) => siteOnMovedGround({ mapId })), [true, true, false, false, false, false]);
  assert.equal(siteOnMovedGround(null), false);
  const world = { worldPlaces: { byMapId: () => null }, nearestTownOf: () => ({ mapPixel: { x: 9, y: 10 }, place: { name: 'Bruma' } }) };
  const run = (snap, ends) => {
    const asked = [], said = [];
    const quests = { endQuestsOnMovedGround: (moved) => (asked.push(moved), ends) };
    const town = landCarried(carryPastLand(snap), { ...world, quests, say: (line) => said.push(line) });
    return { town, asked, said };
  };
  const bay = run(oldSave({ locationKey: 'world', world: { pixel: { x: 500, y: 250 } } }), [{ uid: 1 }, { uid: 2 }]);
  assert.equal(bay.town, null, 'a Bay save stays put');
  assert.deepEqual(bay.asked, [siteOnMovedGround], 'its quests asked once, by the moved-ground law');
  assert.deepEqual(bay.said, [landQuestsEndedText()], 'told once, however many ended');
  const none = run(oldSave(), []);
  assert.deepEqual([none.town?.name, none.asked.length, none.said], ['Bruma', 1, []], 'nothing ended: nothing said');
  const today = run({ ...oldSave(), land: LAND_LAW }, [{ uid: 3 }]);
  assert.deepEqual([today.town, today.asked, today.said], [null, [], []], 'a save of today\'s land: no quest asked');
  assert.equal(landCarried(carryPastLand(oldSave()), world)?.name, 'Bruma', 'no machine handed: the carry alone');
  const text = landQuestsEndedText();
  assert.ok(text.split(/\s+/).length <= 40, text);
  for (const s of text.split(/(?<=\.)\s/)) assert.ok(s.split(/\s+/).length <= 25, s);
});

test('land carry: the server\'s leap book from an older land explains and accuses nothing, and a book kept today carries its land', () => {
  const old = leapBookOf({ s: [200, 200] });
  assert.equal(landingJudged(old, { at: [900, 900], k: 'first' }, { now: 1, heard: null }).v, 'start', 'no warp for a carried save');
  const kept = leapStood(old, [900, 900]);
  assert.equal(kept.w, LAND_LAW);
  assert.equal(leapBookOf(kept).w, LAND_LAW);
  assert.equal(landingJudged(leapBookOf(kept), { at: [100, 100], k: 'first' }, { now: 1, heard: null }).v, 'warp', 'today\'s book judges as it did');
  assert.equal(leapBookOf({ s: [1, 1], w: 'x' }).w, undefined);
});

test('land carry: on the load\'s own path the save is carried before the character reads it, so no record the land moved reaches the character; a save of today\'s land is never carried again', () => {
  const character = () => ({ name: 'T', level: 3, health: 20, maxHealth: 30, fatigue: 100, magicka: 10, maxMagicka: 40,
    stats: { strength: 50 }, skills: new Array(35).fill(20), items: [], spells: [] });
  const standing = { locationKey: 'world', world: { pixel: { x: IC_NEW[0], y: IC_NEW[1] }, nativeX: 1, nativeZ: 2, y: 3 } };
  const written = JSON.parse(JSON.stringify(snapshotPlayer(character(), standing)));
  written.anchorPosition = { worldContext: 'Exterior', pixel: { x: 2000, y: 600 } };
  written.boardShipPosition = { mapPixel: { x: 2100, y: 700 } };
  const world = { worldPlaces: { byMapId: () => null }, nearestTownOf: () => ({ mapPixel: { x: 9, y: 10 }, place: { name: 'Bruma' } }) };

  const old = { ...JSON.parse(JSON.stringify(written)), land: undefined };
  const oldCarry = carryPastLand(old);
  const carried = character();
  restorePlayer(carried, old, null);
  assert.equal(carried.anchorPosition, null, 'the Recall mark past the Bay never reached the character');
  assert.equal(carried.boardShipPosition, null);
  assert.equal(landCarried(oldCarry, world)?.name, 'Bruma', 'and the player wakes in a town');

  assert.equal(written.land, LAND_LAW, 'every save stamps its land');
  const todayCarry = carryPastLand(written);
  const loaded = character();
  restorePlayer(loaded, written, null);
  assert.equal(todayCarry, null);
  assert.equal(landCarried(todayCarry, world), null, 'today\'s save stays where it stood');
  assert.deepEqual(loaded.anchorPosition?.pixel, { x: 2000, y: 600 }, 'a mark made on today\'s land kept');
});

test('land carry: the wiring - every save stamps its land, the quick save names its place, the field is the client\'s, and the load carries before it lands', async () => {
  const save = readFileSync(new URL('../../src/systems/save/save.js', import.meta.url), 'utf8');
  assert.match(save, /groundFrame: GROUND_FRAME_LAW, land: LAND_LAW \};/);
  const quick = readFileSync(new URL('../../src/scenes/worldQuickSave.js', import.meta.url), 'utf8');
  assert.match(quick, /world: \{\n\s+place: placeOfSave\(host\._questLoc\?\.\(\)\),\n\s+pixel: playerTravelPixel\(\),/);
  const { CLIENT_FIELDS } = await import('../../src/net/realm/saveOwners.js');
  assert.ok(CLIENT_FIELDS.includes('land'));
  const world = readFileSync(new URL('../../src/scenes/world.js', import.meta.url), 'utf8');
  const begun = world.indexOf('const landCarry = carryPastLand(snap);');
  const restored = world.indexOf('const extras = restorePlayer(playerEntity, snap, spellsByIndex);');
  assert.equal(restored, world.lastIndexOf('const extras = restorePlayer(playerEntity, snap, spellsByIndex);'), 'one load reads a save');
  assert.ok(begun > 0 && begun < restored && restored - begun < 200, 'the save carried just before the character reads it');
  const at = world.indexOf('const carried = landCarried(landCarry, { worldPlaces, nearestTownOf, quests: questBridge?.machine ?? null, say: (line) => townTalk.say(line) });');
  assert.ok(at > restored && at < world.indexOf("} else if (extras.locationKey === 'world' && extras.world?.pixel) {"), 'the carry finished before the world branch');
  const dungeon = readFileSync(new URL('../../src/scenes/dungeonContext.js', import.meta.url), 'utf8');
  assert.ok(dungeon.includes('|| opts.loadRebuilds?.(snap) || madeOnOlderLand(snap))) {'), 'a dungeon hands a save from an older land to the world\'s load, which carries it');
  assert.ok(world.lastIndexOf('if (restoreSessionState(extras, { questBridge,', at) > 0, 'the quests restored before the carry, so it ends them on the live machine');
  assert.ok(world.indexOf('restoreModSaveRecords(extras.modData, csaModLoadFailed);', at) > at, 'the mod records restored after it, so the boats it laid up stand laid up');
  assert.match(world.slice(at, at + 700), /reposition: REPOSITION\.RandomStartMarker[\s\S]*csaElsewhere = true/);
  assert.match(world, /get _questLoc\(\) \{ return _questLoc; \},/);
});
