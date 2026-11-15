// The dungeon engine: its print, its doors and the guards a save and the room's memory pass under.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createDungeonEngine, movedForSizeText, movedForLayoutText } from '../../../src/scenes/dungeon/dungeonEngine.js';
import { dungeonPlanOf, dungeonPrint } from '../../../src/world/dungeon/plan/dungeonPlan.js';
import { DUNGEON_ENGINE_PARTS } from '../../../src/scenes/dungeon/dungeonParts.js';

const rd = (p) => readFileSync(new URL(`../../../${p}`, import.meta.url), 'utf8');

/** A location as MapsFile's reader gives a dungeon, and its laid blocks as layoutDungeon gives them. */
const location = (extra = {}) => ({
  name: 'Test Barrow',
  hasDungeon: true,
  mapTableData: { mapId: 1234567, dungeonType: 0 },
  dungeon: { recordElement: { header: { locationId: 4321 } }, blocks: [{ blockName: 'N0000071.RDB', x: 0, z: 0, isStartingBlock: true }] },
  ...extra,
});
const blocks = (marker = 15) => [{
  name: 'N0000071.RDB', originX: 0, originZ: 0,
  layout: { waterLevel: 10000, placements: [], actionDoors: [], flats: [], markers: [{ record: marker, position: 1, x: 0, y: 0, z: 0 }] },
}];

/** A part that records every door it is asked through. */
const recorder = (name, calls, extra = {}) => () => ({
  name,
  frame: (...a) => calls.push([name, 'frame', ...a]),
  drawPass: (...a) => calls.push([name, 'drawPass', ...a]),
  snapshot: () => ({ saved: name }),
  restore: (r) => calls.push([name, 'restore', r]),
  memory: () => ({ shared: name }),
  applyMemory: (m) => calls.push([name, 'applyMemory', m]),
  destroy: () => calls.push([name, 'destroy']),
  ...extra,
});

test('the engine names its dungeon: the plan the size and curated laws built, and the print of what was laid', () => {
  const e = createDungeonEngine({ location: location(), blocks: blocks() });
  assert.deepEqual(e.plan, dungeonPlanOf(location()));
  assert.equal(e.print, dungeonPrint(dungeonPlanOf(location()), blocks()));
  assert.notEqual(createDungeonEngine({ location: location(), blocks: blocks(16) }).print, e.print, 'another laid thing, another print');
  assert.equal(e.agrees(undefined), true, 'a record from before prints: the stamps judge it');
  assert.equal(e.agrees(e.print), true);
  assert.equal(e.agrees('f'.repeat(64)), false);
  assert.equal(e.movedText(true), movedForSizeText());
  assert.equal(e.movedText(false), movedForLayoutText());
});

test('the engine asks each part at each door, in order, and tears them down last-first once', () => {
  const calls = [];
  const e = createDungeonEngine({ location: location(), blocks: blocks() }, [recorder('a', calls), recorder('b', calls), () => null]);
  assert.equal(e.parts.length, 2, 'a factory that answers nothing stands no part');
  e.frame(0.1, [1, 2, 3], [1, 3, 3]);
  e.drawPass('P', 'V', [1, 3, 3]);
  assert.deepEqual(calls.splice(0), [
    ['a', 'frame', 0.1, [1, 2, 3], [1, 3, 3]], ['b', 'frame', 0.1, [1, 2, 3], [1, 3, 3]],
    ['a', 'drawPass', 'P', 'V', [1, 3, 3]], ['b', 'drawPass', 'P', 'V', [1, 3, 3]],
  ]);
  assert.deepEqual(e.snapshot(), { print: e.print, parts: { a: { saved: 'a' }, b: { saved: 'b' } } });
  assert.deepEqual(e.memory(), { print: e.print, parts: { a: { shared: 'a' }, b: { shared: 'b' } } });
  e.destroy();
  e.destroy();
  assert.deepEqual(calls.splice(0), [['b', 'destroy'], ['a', 'destroy']]);
  e.frame(0.1, null, null);
  assert.deepEqual(calls, [], 'a destroyed engine runs nothing');
});

test('a save\'s record and the room\'s memory land only under their own print; a save with none for this dungeon clears each part', () => {
  const calls = [];
  const e = createDungeonEngine({ location: location(), blocks: blocks() }, [recorder('a', calls)]);
  assert.equal(e.restore({ print: 'f'.repeat(64), parts: { a: 1 } }), false, 'another layout\'s save');
  assert.equal(e.applyMemory({ print: 'f'.repeat(64), parts: { a: 1 } }), false, 'another layout\'s memory');
  assert.equal(e.restore(null), false);
  assert.deepEqual(calls.splice(0), [['a', 'restore', null], ['a', 'restore', null]], 'each part told the save has nothing of its own');
  assert.equal(e.restore(e.snapshot()), true);
  assert.equal(e.applyMemory(e.memory()), true);
  assert.deepEqual(calls, [['a', 'restore', { saved: 'a' }], ['a', 'applyMemory', { shared: 'a' }]]);
});

test('the dungeon host wires the engine at its doors: built after the api, framed, drawn, saved, remembered and torn down', () => {
  const dc = rd('src/scenes/dungeonContext.js');
  assert.match(dc, /const dungeonEngine = createDungeonEngine\(\{ api, deps, location: dfLocation, blocks: dungeon\.blocks,[^\n]*\}, DUNGEON_ENGINE_PARTS\);/);
  assert.ok(dc.indexOf('const dungeonEngine = createDungeonEngine(') > dc.indexOf('const api = {'), 'built after the api it reads');
  assert.match(dc, /delve\.frame\(dt, playerFeet, _fpYaw, playerWeapon\);[^\n]*\n\s+dungeonEngine\.frame\(dt, playerFeet, eye\);/);
  assert.match(dc, /delve\.drawPass\(proj, view, eye\);[^\n]*\n\s+dungeonEngine\.drawPass\(proj, view, eye\);/);
  assert.match(dc, /delve: delve\.snapshot\(\), engine: dungeonEngine\.snapshot\(\) \}/);
  assert.match(dc, /const otherLayout = extras\.locationKey === _locationKey && \(needsStartWarp\(extras\.smallerDungeonsState, dfLocation\) \|\| !dungeonEngine\.agrees\(extras\.world\?\.engine\?\.print\)\);/);
  assert.match(dc, /if \(extras\.locationKey === _locationKey && !otherLayout\) dungeonEngine\.restore\(extras\.world\?\.engine\);/);
  assert.match(dc, /hudText\.add\(dungeonEngine\.movedText\(sizeWarp\(extras\.smallerDungeonsState, dfLocation\)\)\);/, 'the size\'s words for a size\'s warp alone');
  assert.match(dc, /w\.engine = dungeonEngine\.memory\(\);/);
  assert.match(dc, /typeof shared\.world !== 'object' \|\| !dungeonEngine\.agrees\(shared\.world\.engine\?\.print\)\) return false;/);
  assert.match(dc, /dungeonEngine\.applyMemory\(shared\.world\.engine\);\n\s+applyCampMemory\(/);
  assert.match(dc, /delve\.destroy\(\);[^\n]*\n\s+dungeonEngine\.destroy\(\);/);
  assert.match(dc, /if \(kind === 'engine'\) return dungeonEngine\.press\(key, mode\);/, 'a press on the engine\'s own key');
  assert.match(dc, /if \(kind === 'engine'\) return dungeonEngine\.contents\(key\);/, 'and the list it holds');
  assert.match(rd('src/scenes/worldModes.js'), /key\.startsWith\('aurum:'\) \|\| key\.startsWith\('engine:'\)\) \{/, 'the mode machine routes the engine\'s keys');
  assert.match(rd('src/scenes/dungeon.js'), /key\.startsWith\('aurum:'\) \|\| key\.startsWith\('engine:'\)\)\) \{/, 'and so does the standalone scene');
  assert.ok(Array.isArray(DUNGEON_ENGINE_PARTS));
});
