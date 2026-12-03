// A dungeon's plain foe its page stood at a level of its own (a revenant's band two under its player, a diver at
// theirs): the page names the level in its ask (`lv`), and the server builds its copy at that level, held between
// NAMED_FOE_LEVELS_BELOW under its asker's and its asker's own, with no scaling, as the page's build takes none.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readGsStand } from '../../src/net/gsWire.js';
import { namedFoeLevelOf, NAMED_FOE_LEVELS_BELOW } from '../../src/systems/dungeon/foeMarks.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';

const ARENA2 = process.env.ARENA2_PATH;
const files = ARENA2 ? loadGameFiles(ARENA2) : null;
const WARRIOR = 144;
const seatAt = (pos, level) => ({ rid: 'rid-a', account: 'acct-a', name: 'a', level, sheet: null, shadow: { anchored: true, motor: { pos: [...pos] } }, send: () => {}, sent: [] });

test('named level: the wire reads a plain foe\'s level, and no level beside another mark or out of bounds', () => {
  const base = { t: 'stand', n: 1, m: WARRIOR, p: [1, 2, 3], ld: 1 };
  assert.equal(readGsStand({ ...base, lv: 8 }).level, 8);
  assert.equal(readGsStand({ ...base, lv: 8, q: 1 }).quest, true, 'a quest\'s may carry one');
  for (const bad of [{ lv: 0 }, { lv: 1.5 }, { lv: 9999 }, { lv: 8, z: 1 }, { lv: 8, cp: 1 }, { lv: 8, sb: 1, hp: 50 }]) assert.equal(readGsStand({ ...base, ...bad }), null, JSON.stringify(bad));
});

test('named level: the level is held between a band\'s two under its asker\'s and its asker\'s own', () => {
  assert.equal(NAMED_FOE_LEVELS_BELOW, 2);
  assert.deepEqual([namedFoeLevelOf(9, 10), namedFoeLevelOf(8, 10), namedFoeLevelOf(3, 10), namedFoeLevelOf(30, 10), namedFoeLevelOf(1, 1)], [9, 8, 8, 10, 1]);
});

test('named level: the server builds a dungeon\'s foe at the level its page named, held to its asker\'s, with no scaling', { skip: !files }, async () => {
  const foes = new RoomFoes({ level: dungeonLevel(files, 'dungeon:m131233'), log: () => {} });
  await foes.stand(5);
  const spot = [...foes.foes[0].ai.feet];
  const seat = seatAt(spot, 10);
  const at = async (n, lv) => (await foes.askStand(seat, readGsStand({ t: 'stand', n, m: WARRIOR, p: spot, ld: 1, ...(lv ? { lv } : {}) }), 1000).stood);
  const band = await at(4, 8);
  assert.equal(band.entity.level, 8, 'two under its asker, as a band stands');
  assert.equal(band.rec.street, undefined, 'and no scaling: none is on its page\'s build');
  assert.equal(band.builtLevel, 8, 'carried at it');
  assert.equal((await at(5, 40)).entity.level, 10, 'never over its asker\'s');
  assert.equal((await at(6, 1)).entity.level, 8, 'nor far under');
  const plain = await at(7, null);
  assert.equal(plain.entity.level, 10, 'a plain ask: its asker\'s');
  assert.ok(plain.rec.street?.dungeon, 'and the dungeon\'s scaling');
});
