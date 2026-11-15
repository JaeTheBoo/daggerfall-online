// The dungeon's navmesh: baked once the player's feet are known, and baked again when a door's lock changes what a foe
// may walk through - one bake at a time, a change during a bake baked once it lands, and every held route solved again.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { Collider } from '../../src/player/collider.js';
import { createDungeonNav, DOOR_CHECK_S } from '../../src/scenes/dungeonNav.js';
import { NavClient } from '../../src/ai/nav/navClient.js';
import { setPref } from '../../src/systems/uiPrefs.js';

const rd = (p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8');

/** A floor, two foes, a locked action door, a special door and a client that keeps every bake it is asked for. */
function dungeon() {
  const collider = new Collider(() => -100);
  collider.addMesh('dungeon', new Float32Array([-20, 0, -20, -20, 0, 20, 20, 0, 20, 20, 0, -20]), new Uint32Array([0, 1, 2, 0, 2, 3]), [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);
  const door = { key: 'act:0:7', kind: 'door', currentLockValue: 12 };
  const actions = { objects: new Map([[door.key, door], ['act:0:9', { key: 'act:0:9', kind: 'door', special: true }], ['act:0:3', { key: 'act:0:3', kind: 'lever' }]]) };
  const asked = [];
  const client = { bake: (o) => new Promise((resolve) => asked.push({ o, land: () => resolve({ chf: { n: asked.length }, stats: { polys: 1, cs: 0.25, ms: 1 } }) })) };
  const nav = { requested: false, client: null, chf: null, world: { navEpoch: 0 }, anchor: null, settled: false };
  const enemies = [{ x: 3, y: 0, z: 3 }, { x: -5, y: 0, z: 2 }];
  const keeper = createDungeonNav({ nav, collider, enemies, actions, key: 'dungeon:test', makeClient: () => client });
  return { keeper, nav, door, asked, client };
}
const tick = () => new Promise((r) => setImmediate(r));

test('the first bake: once the feet are known, anchored where the player came in and on every foe\'s floor, the doors a foe opens left out', async () => {
  setPref('enhancedAI', true);
  const d = dungeon();
  d.keeper.frame(0.1, null);
  assert.equal(d.asked.length, 0, 'no feet, no bake');
  d.keeper.frame(0.1, [1, 0, 1]);
  assert.equal(d.nav.requested, true);
  assert.deepEqual(d.nav.anchor, [1, 0, 1], 'the way in a lair\'s walk is measured from');
  assert.equal(d.asked.length, 1);
  const { o } = d.asked[0];
  assert.deepEqual(o.anchor, [1, 0, 1]);
  assert.equal(o.anchors.length, 2, 'each foe\'s floor');
  assert.ok(o.anchors.every((p) => Math.abs(p[1]) < 0.01), 'floor-landed');
  assert.deepEqual([...o.exclude], [], 'a locked door and a special door stay walls');
  assert.equal(o.key, 'dungeon:test');
  assert.equal(o.cache, true, 'the first bake is every visit\'s, and cached');
  d.asked[0].land();
  await tick();
  assert.deepEqual(d.nav.chf, { n: 1 });
  assert.equal(d.nav.settled, true);
  assert.equal(d.nav.world.navEpoch, 0, 'the first mesh moves no epoch');
  d.keeper.frame(DOOR_CHECK_S, [1, 0, 1]);
  assert.equal(d.asked.length, 1, 'nothing changed: no second bake');
});

test('a door unlocked bakes the mesh again with the player\'s feet among the anchors; one bake at a time; the routes solved again', async () => {
  setPref('enhancedAI', true);
  const d = dungeon();
  d.keeper.frame(0.1, [1, 0, 1]);
  d.door.currentLockValue = 0;
  d.keeper.frame(DOOR_CHECK_S, [6, 0, 6]);
  assert.equal(d.asked.length, 1, 'a bake in flight: the change waits for it');
  d.asked[0].land();
  await tick();
  assert.equal(d.asked.length, 2, 'once it lands, the latest doors');
  const { o } = d.asked[1];
  assert.deepEqual([...o.exclude], ['act:0:7'], 'the unlocked door is a way now');
  assert.deepEqual(o.anchors.at(-1), [6, 0, 6], 'and the mesh keeps where the player stands');
  assert.deepEqual(o.anchor, [1, 0, 1], 'the way in is still the way in');
  assert.equal(o.cache, false, 'this visit\'s feet and doors: never cached');
  d.asked[1].land();
  await tick();
  assert.deepEqual(d.nav.chf, { n: 2 });
  assert.equal(d.nav.world.navEpoch, 1, 'every held route is solved again on the new mesh');
  d.keeper.frame(DOOR_CHECK_S / 2, [6, 0, 6]);
  d.door.currentLockValue = 5;
  d.keeper.frame(DOOR_CHECK_S / 4, [6, 0, 6]);
  assert.equal(d.asked.length, 2, 'the doors are read twice a second, not every frame');
  d.keeper.frame(DOOR_CHECK_S, [6, 0, 6]);
  assert.equal(d.asked.length, 3, 'locked again: a wall again');
  assert.deepEqual([...d.asked[2].o.exclude], []);
});

test('no bake with the Enhanced AI off, and none once the dungeon is torn down', async () => {
  setPref('enhancedAI', false);
  const off = dungeon();
  off.keeper.frame(0.1, [1, 0, 1]);
  assert.equal(off.asked.length, 0);
  setPref('enhancedAI', true);
  const d = dungeon();
  d.keeper.frame(0.1, [1, 0, 1]);
  d.door.currentLockValue = 0;
  d.keeper.frame(DOOR_CHECK_S, [1, 0, 1]);
  d.nav.client = null;   // the host's teardown
  d.asked[0].land();
  await tick();
  assert.equal(d.asked.length, 1, 'the bake that waited is dropped with the dungeon');
});

test('the host hands the bake to the module, in the frame, before the lair is asked', () => {
  const dc = rd('src/scenes/dungeonContext.js');
  assert.match(dc, /const dungeonNav = createDungeonNav\(\{ nav: enhancedNav, collider, enemies, actions, key: _locationKey \}\);/);
  const at = dc.indexOf('    dungeonNav.frame(dt, playerFeet);'),
    ask = dc.indexOf('{ _lairAsked = true; standLairRevenant().catch(() => null); }');
  assert.ok(at > dc.indexOf('function drawFoes(') && ask > at, 'in the foes\' frame, before the lair');
  assert.ok(!/enhancedNav\.client\.bake\(/.test(dc), 'the host bakes nothing itself');
  assert.match(rd('src/scenes/interiorNav.js'), /if \(isActionDoorObject\(o\) && !\(o\.currentLockValue > 0\)\) out\.add\(o\.key\);/, 'the one rule for both');
});

test('a bake asked with no cache neither reads the store nor fills it; the first bake fills it', async () => {
  const collider = new Collider(() => -100);
  collider.addMesh('dungeon', new Float32Array([0, 0, 0, 0, 0, 12, 12, 0, 12, 12, 0, 0]), new Uint32Array([0, 1, 2, 0, 2, 3]), [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);
  const calls = [];
  const store = { get: async (k) => (calls.push(['get', k]), null), set: async (k) => void calls.push(['set', k]) };
  const client = new NavClient({ store, WorkerCtor: undefined });
  const again = await client.bake({ collider, anchor: [6, 0, 6], anchors: [[3, 0, 3]], key: 'dungeon:nocache', cache: false });
  assert.ok(again?.chf, 'it bakes');
  assert.deepEqual(calls, [], 'the store untouched');
  await client.bake({ collider, anchor: [6, 0, 6], key: 'dungeon:nocache' });
  assert.deepEqual(calls.map(([k]) => k), ['get', 'set']);
});
