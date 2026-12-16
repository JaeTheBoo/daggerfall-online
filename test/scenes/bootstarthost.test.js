// The boot's start for an online load: the world stands first on the save's own pixel, so the boot builds the place
// the player returns to. Every other boot keeps its own start: offline, a save underground or past the Bay.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createBootStart, savedStartPixelOf } from '../../src/scenes/bootStartHost.js';
import { hostText } from '../hostText.mjs';

const ONLINE_LOAD = '?world=1&classic=1&online=1&load=1&realm=r1&charhome=1';
const OFFLINE_LOAD = '?world=1&classic=1&load=1';
const worldSave = (x, y) => ({ locationKey: 'world', world: { pixel: { x, y } } });
/** Privateer's Hold, the classic start cell (109, 158), with the map table its pixel is read from. */
const PRIVATEERS_HOLD = { name: "Privateer's Hold", mapTableData: { longitude: 109 * 128, latitude: (499 - 158) * 128 } };
const WAYREST = { name: 'Wayrest', mapTableData: { longitude: 820 * 128, latitude: (499 - 165) * 128 } };

/** The start as world.js constructs it, over a location index holding the classic start cell and Wayrest. */
function bootStart(search, save) {
  const locationIndex = new Map([
    ['109,158', PRIVATEERS_HOLD],
    ['820,165', WAYREST],
  ]);
  return createBootStart({
    params: new URLSearchParams(search),
    locationIndex,
    maps: { getLocationByName: () => null },
    regionName: 'Daggerfall',
    locationName: 'Daggerfall',
    bootSnap: () => save,
    _teleportToPixel: async () => assert.fail('a load never moves at the start'),
    _worldReady: () => true,
  });
}

test('an online load of a save in the open world on the Bay starts on the save\'s pixel', () => {
  assert.deepEqual(savedStartPixelOf(new URLSearchParams(ONLINE_LOAD), worldSave(820, 165)), { x: 820, y: 165 });
  assert.deepEqual(savedStartPixelOf(new URLSearchParams(ONLINE_LOAD), worldSave(500, 300)), { x: 500, y: 300 });
});

test('every other boot keeps its own start: offline, no load, no save, a save underground or with no pixel', () => {
  const online = new URLSearchParams(ONLINE_LOAD);
  assert.equal(savedStartPixelOf(new URLSearchParams(OFFLINE_LOAD), worldSave(820, 165)), null, 'offline the load sets its own clock');
  assert.equal(savedStartPixelOf(new URLSearchParams('?world=1&online=1'), worldSave(820, 165)), null, 'no load');
  assert.equal(savedStartPixelOf(online, null), null, 'no save');
  assert.equal(savedStartPixelOf(online, { locationKey: 'dungeon', world: { pixel: { x: 820, y: 165 } } }), null);
  assert.equal(savedStartPixelOf(online, { locationKey: 'world', world: {} }), null);
  assert.equal(savedStartPixelOf(online, worldSave(820.5, 165)), null);
});

test('a save past the Bay keeps the boot\'s own start, and the Bay\'s own edge pixels are the save\'s', () => {
  const online = new URLSearchParams(ONLINE_LOAD);
  assert.equal(savedStartPixelOf(online, worldSave(1569, -430)), null, 'Solitude, past the Bay: its land waits for the trace');
  assert.equal(savedStartPixelOf(online, worldSave(1000, 100)), null, 'one pixel past the Bay to the east');
  assert.equal(savedStartPixelOf(online, worldSave(-1, 100)), null, 'one pixel past the Bay to the west');
  assert.deepEqual(savedStartPixelOf(online, worldSave(0, 0)), { x: 0, y: 0 });
  assert.deepEqual(savedStartPixelOf(online, worldSave(999, 499)), { x: 999, y: 499 });
});

test('the boot stands on a saved town with its place, and on a wild pixel with none', async () => {
  const town = bootStart(ONLINE_LOAD, worldSave(820, 165));
  assert.equal(town.startLoc, WAYREST);
  assert.deepEqual(town.startPixel, { x: 820, y: 165 });
  assert.equal(await town.farStart, null);
  const wild = bootStart(ONLINE_LOAD, worldSave(500, 300));
  assert.equal(wild.startLoc, null);
  assert.deepEqual(wild.startPixel, { x: 500, y: 300 });
});

test('an offline load and an online load past the Bay start at the classic start cell, with its pixel', async () => {
  for (const [search, save] of [
    [OFFLINE_LOAD, worldSave(820, 165)],
    [ONLINE_LOAD, worldSave(1569, -430)],
    [ONLINE_LOAD, null],
  ]) {
    const start = bootStart(search, save);
    assert.equal(start.startLoc, PRIVATEERS_HOLD);
    assert.deepEqual(start.startPixel, { x: 109, y: 158 });
    assert.equal(await start.farStart, null);
  }
});

test('world.js stands its world on the start\'s pixel and frames a place only when the start has one', () => {
  const world = hostText('src/scenes/world.js');
  assert.match(world, /const \{ startLoc, startPixel, farStart \} = createBootStart\(\{[^}]*\bbootSnap,/);
  assert.match(world, /const queue = state\.init\(startPixel\.x, startPixel\.y\);/);
  assert.match(world, /if \(playerPixel\.location && startLoc\) \{\n\s+const tilePos = getLocationTerrainTileOrigin\(startLoc\);/);
});
