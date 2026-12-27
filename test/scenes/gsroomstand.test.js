// What the game server's full foes frames say of a dungeon (src/scenes/gsRoomStand.js, fed by gsFoesHost.js): the level
// its foes stand at, for the limit on their hits, and the group they stand for, told once on entering and as it grows.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createGsRoomStand, groupLine } from '../../src/scenes/gsRoomStand.js';
import { createGsFoesHost } from '../../src/scenes/gsFoesHost.js';
import { limitBlowsOf, limitedBlow, BLOW_LIMIT_FROM_LEVEL } from '../../src/combat/foeBlowLimit.js';

const dungeonOf = (...entities) => ({ foes: entities.map((entity) => ({ entity })) });
const limited = () => {
  const entity = {};
  limitBlowsOf(entity, 3);
  return entity;
};
/** A listener and what it said. */
function listening(heard = true) {
  const lines = [];
  const stand = createGsRoomStand((line) => (lines.push(line), heard));
  return { stand, lines };
}

test('each limited foe takes the level the room stands at, so a weak friend is held by a strong room', () => {
  const { stand } = listening();
  const [entity, plain] = [limited(), {}];
  const friend = { level: 5, maxHealth: 100 };
  assert.equal(limitedBlow(entity, friend, 90), 90);
  stand.hear(dungeonOf(entity, plain), { lv: BLOW_LIMIT_FROM_LEVEL });
  assert.equal(limitedBlow(entity, friend, 90), 40);
  assert.deepEqual(plain, {}, 'a foe with no limit is left alone');
});

test('a group is told once in a dungeon, again when it grows, and anew in the next', () => {
  const { stand, lines } = listening();
  const crypt = dungeonOf();
  for (const data of [{ lv: 9 }, { lv: 9, gz: 2 }, { lv: 9, gz: 2 }, {}, { lv: 9, gz: 4 }, { lv: 9, gz: 4 }]) stand.hear(crypt, data);
  assert.deepEqual(lines, [groupLine(2), groupLine(4)]);
  stand.hear(dungeonOf(), { lv: 9, gz: 2 });
  assert.deepEqual(lines.slice(2), [groupLine(2)]);
  assert.equal(groupLine(4), 'The enemies here are set for a group of 4 today.');
});

test('a line no HUD took is said again', () => {
  const { stand, lines } = listening(false);
  const crypt = dungeonOf();
  stand.hear(crypt, { lv: 9, gz: 2 });
  stand.hear(crypt, { lv: 9, gz: 2 });
  assert.equal(lines.length, 2);
});

test('only a frame the dungeon took is heard: one keyed to another dungeon says nothing of this one', () => {
  const entity = limited();
  const modes = { mode: 'dungeon', dungeonCtx: { ...dungeonOf(entity), _layoutFoes: 1 }, applyDungeonFoes: (_id, data) => data.k === 'dungeon:1' };
  const host = createGsFoesHost(() => null, modes, { send: () => true, log: () => {} });
  host.welcome(true);
  host.apply({ k: 'dungeon:2', n: 1, f: [], x: [], lc: 1, lv: 30 });
  assert.equal(entity.stoodLevel, 3);
  host.apply({ k: 'dungeon:1', n: 2, f: [], x: [], lc: 1, lv: 30 });
  assert.equal(entity.stoodLevel, 30);
});

test('the page rolls every list of its dungeon\'s foes by the seed the game server takes', () => {
  const source = (name) => readFileSync(new URL(`../../src/scenes/${name}`, import.meta.url), 'utf8');
  const context = source('dungeonContext.js');
  assert.match(context, /const _foesSeed = foeRosterSeed\(dfLocation, opts\.foesRoll\?\.\(\)\);/);
  assert.match(context, /\.\.\.dungeonPlace\(dfLocation, _foesSeed\),/, 'the kinds its tables roll');
  assert.match(context, /wildHallFoes\(_layoutEnemies, dfLocation\.wildRing, _foesSeed >>> 0\)/, 'a hall\'s swaps');
  assert.match(context, /const enemies = standLayoutFoes\(_stoodEnemies, \{[^\n]*seed: _foesSeed \}\)/, 'its groups and its far foes');
  assert.match(context, /markDungeonChampions\(enemies, _foesSeed, /);
  assert.match(context, /pickDungeonElites\(enemies, _foesSeed, /);
  assert.match(source('worldModes.js'), /foesRoll: \(\) => \(\{ owner: place\?\.instance\?\.owner \?\? null, day: host\.dungeonDay\?\.\(\) \?\? null \}\)/);
  assert.match(source('world.js'), /\n {4}dungeonDay: wdunDayNow,/, 'the day on the hub\'s clock');
});
