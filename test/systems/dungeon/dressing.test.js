// Dressing: the dungeon's own standing scenery, a few more to a block, at bare spots against a wall - never on a door,
// marker, flat, mover, fire or water, never in a palace, the same on every visit, and other in another dungeon.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { Collider } from '../../../src/player/collider.js';
import {
  DRESS,
  DRESS_ARCHIVES,
  isDressFlat,
  dressPalette,
  colliderDressProbe,
  dressingPlan,
  dressSpot,
} from '../../../src/world/dungeon/dungeonDressing.js';
import { dressingPart, clearOfSites, DRESS_PREF } from '../../../src/scenes/dungeon/dressingPart.js';
import { setPref } from '../../../src/systems/uiPrefs.js';
import { FEATURES } from '../../../src/systems/features.js';

const rd = (p) => readFileSync(new URL(`../../../${p}`, import.meta.url), 'utf8');
const I4 = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];

/** A walled room, x and z from `a` to `b`, floor at 0 and ceiling at `h`, in the dungeon's bucket. */
function room(a = 2, b = 14, h = 4) {
  const c = new Collider(() => -100);
  const quad = (p) => c.addMesh('dungeon', new Float32Array(p.flat()), new Uint32Array([0, 1, 2, 0, 2, 3]), I4);
  quad([[a, 0, a], [a, 0, b], [b, 0, b], [b, 0, a]]); // floor, facing up
  quad([[a, h, a], [b, h, a], [b, h, b], [a, h, b]]); // ceiling
  quad([[a, 0, a], [b, 0, a], [b, h, a], [a, h, a]]);
  quad([[a, 0, b], [a, h, b], [b, h, b], [b, 0, b]]);
  quad([[a, 0, a], [a, h, a], [a, h, b], [a, 0, b]]);
  quad([[b, 0, a], [b, 0, b], [b, h, b], [b, h, a]]);
  return c;
}
const FLATS = [
  { archive: 206, record: 3, x: 3, y: 0.4, z: 3 }, // a skull on the floor
  { archive: 206, record: 3, x: 13, y: 0.4, z: 13 },
  { archive: 211, record: 6, x: 8, y: 3.4, z: 3 }, // a chain from the ceiling
  { archive: 210, record: 16, x: 3, y: 2, z: 8 }, // a torch: a light, never dressing
  { archive: 206, record: 5, x: 13, y: 0.5, z: 3, action: { flags: 1 } }, // a flat that acts
  { archive: 182, record: 1, x: 8, y: 1, z: 13, npc: true }, // a person
  { archive: 205, record: 2, x: 6, y: 0.5, z: 13 }, // a barrel: a thing to take
];
const block = (extra = {}) => ({
  name: 'N0000001.RDB',
  originX: 0,
  originZ: 0,
  layout: { flats: FLATS, markers: [{ x: 8, y: 0, z: 8, record: 15 }], startMarkers: [], actionDoors: [], exitDoors: [], ...extra },
});
const PLAN = { id: { mapId: 123456, locationId: 789 }, type: 0 };

test('the dressing set: the dungeon\'s own standing scenery - no light, person, acting flat, container or hanging thing', () => {
  assert.ok(DRESS_ARCHIVES.includes(206) && DRESS_ARCHIVES.includes(300) && !DRESS_ARCHIVES.includes(210) && !DRESS_ARCHIVES.includes(216));
  assert.equal(isDressFlat(FLATS[0]), true);
  assert.equal(isDressFlat(FLATS[3]), false, 'a light');
  assert.equal(isDressFlat(FLATS[4]), false, 'a flat that acts');
  assert.equal(isDressFlat(FLATS[5]), false, 'a person');
  assert.equal(isDressFlat(FLATS[6]), false, 'a container');
  const probe = colliderDressProbe(room());
  const palette = dressPalette([block()], probe.gap);
  assert.deepEqual(palette, [{ archive: 206, record: 3, n: 2 }], 'the chain hangs, so it stays where it hung');
});

test('a spot: on a flat dry floor, against a wall with the way past it open, clear of doors, markers, flats, movers and fires', () => {
  const c = room();
  const probe = colliderDressProbe(c);
  const at = (x, z) => [x, 0, z];
  assert.deepEqual(dressSpot(at(3, 8), { probe }), [3, 0, 8], 'a metre from the west wall');
  assert.equal(dressSpot(at(8, 8), { probe }), null, 'the middle of the room: no wall near');
  assert.equal(dressSpot(at(2.3, 8), { probe }), null, 'too near: its width would sink into the rock');
  assert.equal(dressSpot(at(30, 8), { probe }), null, 'no floor');
  assert.equal(dressSpot(at(3, 8), { probe, water: 0.1 }), null, 'under the water');
  assert.equal(dressSpot(at(3, 8), { probe, doors: [[3, 1, 9.5]] }), null, 'beside a door');
  assert.equal(dressSpot(at(3, 8), { probe, markers: [[3.5, 0, 9]] }), null, 'on a marker');
  assert.equal(dressSpot(at(3, 8), { probe, markers: [[3.5, 10, 9]] }) != null, true, 'a marker a storey up is not this one');
  assert.equal(dressSpot(at(3, 8), { probe, fires: [[4, 0, 9]] }), null, 'beside a fire');
  assert.equal(dressSpot(at(3, 8), { probe, start: [6, 0, 8] }), null, 'the way in');
  assert.equal(dressSpot(at(3, 8), { probe, flats: [[3, 0.4, 7]] }), null, 'on a flat the layout stands');
  assert.equal(dressSpot(at(3, 8), { probe, taken: [[3, 0, 11]] }), null, 'too near another dressing');
  assert.equal(dressSpot(at(3, 8), { probe: { ...probe, pieces: [{ min: [3, 0, 8.5], max: [4, 2, 9] }] } }), null, 'a mover');
  const narrow = room(2, 5);
  const p2 = colliderDressProbe(narrow);
  assert.equal(dressSpot(at(3, 3.5), { probe: p2 }), null, 'a passage too narrow to keep its way');
});

test('the plan: at most a few a block, each the set\'s, the same on every visit and other in another dungeon; none in a palace', () => {
  const c = room(0, 25.6);
  const probe = colliderDressProbe(c);
  const palette = [
    { archive: 206, record: 3, n: 2 },
    { archive: 300, record: 7, n: 6 },
  ];
  const plan = dressingPlan({ plan: PLAN, blocks: [block()], palette, probe });
  assert.ok(plan.length >= 1 && plan.length <= DRESS.perBlock, `${plan.length}`);
  for (const d of plan) {
    assert.ok(palette.some((p) => p.archive === d.archive && p.record === d.record));
    assert.equal(d.block, 0);
    assert.ok(Math.hypot(d.at[0] - 8, d.at[2] - 8) >= DRESS.markerM, 'off the marker');
  }
  for (let i = 0; i < plan.length; i++)
    for (let j = i + 1; j < plan.length; j++) assert.ok(Math.hypot(plan[i].at[0] - plan[j].at[0], plan[i].at[2] - plan[j].at[2]) >= DRESS.spacingM);
  assert.deepEqual(dressingPlan({ plan: PLAN, blocks: [block()], palette, probe }), plan, 'every visit the same');
  const other = dressingPlan({ plan: { ...PLAN, id: { mapId: 999, locationId: 1 } }, blocks: [block()], palette, probe });
  assert.notDeepEqual(other, plan, 'another dungeon sharing the block, other dressing');
  assert.deepEqual(dressingPlan({ plan: PLAN, blocks: [block(), { ...block({ castleBlock: true }), originX: 51.2 }], palette, probe }), [], 'a palace: its halls too');
  assert.deepEqual(dressingPlan({ plan: PLAN, blocks: [{ ...block(), name: 'B0000001.RDB' }], palette, probe }), [], 'a border block');
  assert.deepEqual(dressingPlan({ plan: PLAN, blocks: [block()], palette: [], probe }), [], 'a dungeon with no scenery of its own');
  assert.deepEqual(clearOfSites(plan, [{ x: plan[0].at[0], y: 0, z: plan[0].at[2], r: 3 }]).length, plan.length - 1, 'an encounter\'s site keeps its room');
});

/** The api and deps a part reads: the room's collider, and a renderer that keeps what it is asked to mint. */
function part() {
  const collider = room(0, 25.6);
  const minted = [];
  const tex = { recordCount: 20, getSize: () => ({ width: 20, height: 30 }), getScale: () => ({ width: 0, height: 0 }), getFrameCount: () => 1 };
  const api = { collider, billboardBatches: [], flatAnims: null };
  const deps = {
    getTexture: async () => tex,
    uploadRecord: () => {},
    renderer: { createBillboardBatch: (archive, record, size, feet) => (minted.push({ archive, record, feet }), { archive, record }), destroyBillboardBatch: () => {} },
  };
  const blocks = [block({ flats: [...FLATS, { archive: 213, record: 10, x: 25, y: 0.3, z: 25 }] })];
  const p = dressingPart({ plan: PLAN, ctx: { api, deps, blocks, hearths: [], fires: [], delveSites: () => [] } });
  return { p, api, minted };
}

test('the dressing part mints a batch for each record it stands, shows it while the row is on, and frees it', async () => {
  setPref(DRESS_PREF, true);
  const { p, api, minted } = part();
  assert.equal(p.name, 'dressing');
  p.frame();
  await p.state().minted;
  assert.ok(minted.length >= 1);
  assert.equal(minted.reduce((s, m) => s + m.feet.length, 0), p.state().plan.length, 'every dressing in a batch');
  assert.ok(minted.every((m) => m.feet.every((f) => Math.abs(f[1]) < 1e-6)), 'stood on the floor, by its foot');
  assert.equal(api.billboardBatches.length, minted.length);
  setPref(DRESS_PREF, false);
  p.frame();
  assert.equal(api.billboardBatches.length, 0, 'switched off: gone at once');
  setPref(DRESS_PREF, true);
  p.frame();
  assert.equal(api.billboardBatches.length, minted.length);
  p.destroy();
  assert.equal(api.billboardBatches.length, 0, 'torn down');
});

test('the plan waits for the row, and is the same plan whenever it is made: a mover moved after the build changes nothing', async () => {
  setPref(DRESS_PREF, false);
  const a = part();
  a.p.frame();
  assert.equal(a.p.state().plan, null, 'off: nothing planned');
  assert.equal(a.minted.length, 0);
  // a lift that rises after the build, over the floor the plan reads
  a.api.collider.addMesh('mover', new Float32Array([0, 0.5, 0, 0, 0.5, 25.6, 25.6, 0.5, 25.6, 25.6, 0.5, 0]), new Uint32Array([0, 1, 2, 0, 2, 3]), [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);
  setPref(DRESS_PREF, true);
  a.p.frame();
  await a.p.state().minted;
  const fresh = part();
  fresh.p.frame();
  await fresh.p.state().minted;
  assert.ok(fresh.p.state().plan.length >= 1);
  assert.deepEqual(a.p.state().plan, fresh.p.state().plan, 'planned late, planned the same');
  a.p.destroy();
  fresh.p.destroy();
});

test('dressing: no part with nothing to draw with; the Features row, the registry and the host\'s door to the Delve\'s sites', () => {
  assert.equal(dressingPart({ plan: PLAN, ctx: { api: {}, deps: {}, blocks: [] } }), null);
  const f = FEATURES.find((x) => x.id === 'dungeon-dressing');
  assert.deepEqual({ ...f.control }, { store: 'prefs', key: DRESS_PREF, initial: true, online: 'player' });
  assert.match(rd('src/scenes/dungeon/dungeonParts.js'), /\bdressingPart\b/);
  assert.match(rd('src/scenes/dungeonContext.js'), /fires: dungeonFires, delveSites: \(\) => delve\.sites, player: \(\) => playerEntity,/);
});
