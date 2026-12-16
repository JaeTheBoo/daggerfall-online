// A save made on an older land past the Bay is carried onto today's as it loads (world/tamriel/landCarry.js): its
// player wakes in a town, the place it names or the town nearest its carried spot, and its records past the Bay let
// go. The server's leap book carries the same stamp, so the move is never counted as a warp.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { PICTURE_CITIES, carriedPixel, carryPastLand, placeIdKept, placeOfSave, saveStanding, pastBay } from '../../src/world/tamriel/landCarry.js';
import { LAND_LAW, landOfStamp } from '../../src/world/tamriel/landLaw.js';
import { landCarried, landCarriedText } from '../../src/scenes/landCarryHost.js';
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

test('land carry: a save from the traced map standing past the Bay wakes in the town nearest its carried spot; its records past the Bay let go, those in the Bay kept', () => {
  const snap = oldSave();
  const asked = [];
  const town = carryPastLand(snap, { placeAt: () => assert.fail('no place named'), townNear: (p) => (asked.push(p), { x: IC_NEW[0], y: IC_NEW[1], name: 'Imperial City' }) });
  assert.deepEqual(town, { x: IC_NEW[0], y: IC_NEW[1], name: 'Imperial City' });
  assert.ok(Math.hypot(asked[0].x - IC_NEW[0], asked[0].y - IC_NEW[1]) <= 2, 'asked near the city the save stood in, carried');
  assert.equal(snap.land, LAND_LAW);
  assert.equal(snap.anchorPosition, null);
  assert.equal(snap.boardShipPosition, null);
  assert.equal(snap.dragonKeep.where, DRAGON_WHERE.Away);
  assert.deepEqual(snap.dragonKeep.bags, [{ id: 1 }], 'its saddlebags kept');
  assert.deepEqual(snap.portalBook.map((s) => s.m), [2]);
  assert.deepEqual(snap.sceneCache.scenes.map((s) => s.sceneName), ['DaggerfallWorld [mapX=2001, mapY=601]', 'DaggerfallWorld [mapX=500, mapY=250]', 'DaggerfallInterior [MapID=12, BuildingKey=3]']);
  const cart = snap.modData[HCC_VENDOR];
  assert.deepEqual([cart.Mode, cart.WorldX, cart.WagonStabled, cart.HorseMode, cart.HorseStabled], [WAGON_MODE.WithPlayer, 0, true, HORSE_MODE.WithPlayer, true]);
  assert.deepEqual(snap.modData.other, { x: 1 });
  // carried once: the stamp stands, and a second load leaves the save as it is
  assert.equal(carryPastLand(snap, { placeAt: () => assert.fail(), townNear: () => assert.fail() }), null);
});

test('land carry: a save that names a place keeping its id wakes at that place; one in a dungeon made from its pixel at the nearest town', () => {
  const arena = arenaPlaceId({ provinceIndex: 5, id: 2 });
  const inside = oldSave({ locationKey: 'world', world: { pixel: { x: 1800, y: 900 } }, interior: { mapId: arena } });
  assert.deepEqual(carryPastLand(inside, { placeAt: (id) => (id === arena ? { x: 1300, y: 950, name: 'Skingrad' } : null), townNear: () => assert.fail('the place named') }), { x: 1300, y: 950, name: 'Skingrad' });
  const gone = oldSave({ locationKey: 'world', world: { pixel: { x: 1800, y: 900 }, place: arena } });
  assert.equal(carryPastLand(gone, { placeAt: () => null, townNear: () => ({ x: 5, y: 6, name: '' }) })?.x, 5, 'a place no longer found: the nearest town');
  const lair = countryPlaceId(countryOrdinal(2400, 600));
  const dungeon = oldSave({ locationKey: `dungeon:${lair}`, dungeon: { pixel: { x: 2400, y: 600 }, mapId: lair } });
  assert.deepEqual(carryPastLand(dungeon, { placeAt: () => assert.fail('its id is its old pixel'), townNear: () => ({ x: 7, y: 8, name: 'Bravil' }) }), { x: 7, y: 8, name: 'Bravil' });
});

test('land carry: a save in the Bay stays put, stamped, with only its records past the Bay let go; a save from today\'s land is never touched; a wagon in the Bay stays parked', () => {
  const bay = oldSave({ locationKey: 'world', world: { pixel: { x: 500, y: 250 } } });
  const { bx, bz } = bay._bay;
  bay.modData[HCC_VENDOR] = { ...newSaveData(), Mode: WAGON_MODE.Deployed, WorldX: bx, WorldZ: bz, HorseMode: HORSE_MODE.LooseStationary, HorseWorldX: native(2000, 600)[0], HorseWorldZ: native(2000, 600)[1] };
  assert.equal(carryPastLand(bay, { placeAt: () => assert.fail(), townNear: () => assert.fail() }), null);
  assert.equal(bay.land, LAND_LAW);
  assert.equal(bay.anchorPosition, null, 'the mark past the Bay let go');
  const cart = bay.modData[HCC_VENDOR];
  assert.deepEqual([cart.Mode, cart.WorldX, cart.WagonStabled, cart.HorseMode, cart.HorseStabled], [WAGON_MODE.Deployed, bx, false, HORSE_MODE.WithPlayer, true], 'the wagon in the Bay parked, the horse past it stabled');
  const today = { ...oldSave(), land: LAND_LAW };
  const before = JSON.stringify(today);
  assert.equal(carryPastLand(today, { placeAt: () => assert.fail(), townNear: () => assert.fail() }), null);
  assert.equal(JSON.stringify(today), before);
  assert.equal(carryPastLand(null, { placeAt: () => null, townNear: () => null }), null);
});

test('land carry: the host finds a place by id on the registry and the nearest town as /unstuck does, and says where the player woke', () => {
  const arena = arenaPlaceId({ provinceIndex: 1, id: 1 });
  const worldPlaces = { byMapId: (id) => (id === arena ? { px: 40, py: -300, name: 'Solitude' } : null) };
  const kinds = [];
  const nearestTownOf = (p, accept) => { kinds.push(accept({ kind: 'city' }), accept({ kind: 'temple' })); return { mapPixel: { x: 9, y: 10 }, place: { name: 'Bruma' } }; };
  assert.deepEqual(landCarried(oldSave({ locationKey: 'world', world: { pixel: { x: 1500, y: -480 }, place: arena } }), { worldPlaces, nearestTownOf }), { x: 40, y: -300, name: 'Solitude' });
  assert.deepEqual(landCarried(oldSave(), { worldPlaces, nearestTownOf }), { x: 9, y: 10, name: 'Bruma' });
  assert.deepEqual(kinds, [true, false], 'a town, never a temple alone');
  for (const text of [landCarriedText('Bruma'), landCarriedText('')]) for (const s of text.split(/(?<=\.)\s/)) assert.ok(s.split(/\s+/).length <= 25, s);
  assert.match(landCarriedText('Bruma'), /You wake in Bruma\.$/);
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

test('land carry: the wiring - every save stamps its land, the quick save names its place, the field is the client\'s, and the load carries before it lands', async () => {
  const save = readFileSync(new URL('../../src/systems/save/save.js', import.meta.url), 'utf8');
  assert.match(save, /groundFrame: GROUND_FRAME_LAW, land: LAND_LAW \};/);
  const quick = readFileSync(new URL('../../src/scenes/worldQuickSave.js', import.meta.url), 'utf8');
  assert.match(quick, /world: \{\n\s+place: placeOfSave\(host\._questLoc\?\.\(\)\),\n\s+pixel: playerTravelPixel\(\),/);
  const { CLIENT_FIELDS } = await import('../../src/net/realm/saveOwners.js');
  assert.ok(CLIENT_FIELDS.includes('land'));
  const world = readFileSync(new URL('../../src/scenes/world.js', import.meta.url), 'utf8');
  const at = world.indexOf('const carried = landCarried(extras, { worldPlaces, nearestTownOf });');
  assert.ok(at > 0 && at < world.indexOf("} else if (extras.locationKey === 'world' && extras.world?.pixel) {"), 'the carry before the world branch');
  assert.match(world.slice(at, at + 700), /reposition: REPOSITION\.RandomStartMarker[\s\S]*csaElsewhere = true/);
  assert.match(world, /get _questLoc\(\) \{ return _questLoc; \},/);
});
