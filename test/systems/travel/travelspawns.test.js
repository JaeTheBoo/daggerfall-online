// The spawned dungeons near the traveller whose ground is not built yet (systems/travel/travelSpawns.js), worked out a
// few a call for the Overworld to mark.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createTravelSpawns, TV_SPAWN_READS } from '../../../src/systems/travel/travelSpawns.js';
import { TV_SPAWN_MARK_REACH } from '../../../src/systems/travel/travelDungeons.js';
import { LAND_VIEW_MAX } from '../../../src/world/landView.js';

/** A place on the Bay, one past it, and one whose reach crosses the world grid's corner. */
const BAY = Object.freeze({ x: 300, y: 200 });
const PAST_THE_BAY = Object.freeze({ x: 1744, y: -19 });
const WORLD_CORNER = Object.freeze({ x: -8191, y: 8191 });

/** Spawns over a world that rolls one on every pixel, and each pixel asked what stands there. */
function spawnsOver(world = {}) {
  const asked = [];
  const spawns = createTravelSpawns({
    rolls: () => true,
    listed: () => false,
    stand: (x, y) => {
      asked.push(`${x},${y}`);
      return { name: `Ruin ${x},${y}` };
    },
    ...world,
  });
  return { asked, ...spawns };
}
const pixels = (list) => list.map((spawn) => `${spawn.x},${spawn.y}`);

test('the reach is the longest land view, so every spawn the ground can show is marked', () => {
  assert.equal(TV_SPAWN_MARK_REACH, LAND_VIEW_MAX);
});

test('a call works out a few new pixels, nearest first, and says so until none is owed', () => {
  for (const at of [BAY, PAST_THE_BAY]) {
    const { asked, spawnsNear, generation } = spawnsOver();
    const first = spawnsNear(at, 2);
    assert.equal(first.length, TV_SPAWN_READS);
    assert.deepEqual([first[0].x, first[0].y, first[0].loc.name], [at.x, at.y, `Ruin ${at.x},${at.y}`]);
    assert.ok(first.slice(1).every((spawn) => Math.hypot(spawn.x - at.x, spawn.y - at.y) === 1), 'then the pixels beside it');
    assert.equal(generation(), 1);
    let list = first;
    for (let calls = 1; calls < 4; calls++) list = spawnsNear(at, 2);
    assert.equal(list.length, 13, 'a circle two pixels round holds thirteen');
    assert.equal(generation(), 3, 'the last call owed none');
    asked.length = 0;
    assert.equal(spawnsNear(at, 2).length, 13);
    assert.deepEqual([asked.length, generation()], [13, 3], 'asked afresh each time, for the roads and the clocks move');
  }
});

test('only a rolled pixel that is not listed already is worked out, and one where nothing stands is left out', () => {
  const at = BAY;
  const { asked, spawnsNear } = spawnsOver({
    rolls: (x) => x !== at.x - 1,
    listed: (x, y) => x === at.x && y === at.y,
  });
  assert.deepEqual(pixels(spawnsNear(at, 1)).sort(), [`${at.x},${at.y + 1}`, `${at.x},${at.y - 1}`, `${at.x + 1},${at.y}`].sort());
  assert.equal(asked.length, 3);
  assert.deepEqual(spawnsOver({ stand: () => null }).spawnsNear(at, 1), []);
});

test('no pixel off the world\'s grid is asked', () => {
  assert.deepEqual(pixels(spawnsOver().spawnsNear(WORLD_CORNER, 1)).sort(), ['-8190,8191', '-8191,8190', '-8191,8191']);
});
