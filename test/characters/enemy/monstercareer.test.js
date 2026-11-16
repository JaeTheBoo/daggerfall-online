// E4a: monster careers - ENEMY{nnn}.CFG's rules, off the career table (characters/enemy/careerTable.js), no file read.
import '../../modsOff.js';   // MO1: this suite pins Daggerfall Unity's own numbers - the game without its mods
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { loadMonsterCareer, loadClassCareer, tableCareer, makeEnemyEntity } from '../../../src/characters/enemy/enemyEntity.js';
import { CAREER_TABLE } from '../../../src/characters/enemy/careerTable.js';
import { ENEMY_BASICS } from '../../../src/characters/enemy/enemyBasics.js';

test('monster career: ENEMY{nnn}.CFG\'s rules off the career table, no file read, entity fields real', async () => {
  const career = await loadMonsterCareer(15);
  assert.deepEqual(career, CAREER_TABLE.monsters[15]);
  assert.notEqual(career, CAREER_TABLE.monsters[15], 'a copy: the table is never handed out');
  assert.equal(await loadMonsterCareer(15), career, 'cached: one career an index');
  assert.equal(await loadMonsterCareer(200), null, 'no such index -> null (GetRecordIndex\'s -1)');
  assert.equal(Object.keys(CAREER_TABLE.monsters).length, 43);
  assert.equal(CAREER_TABLE.monsters[0].name, 'Rat');
  // a class career, the same door
  assert.deepEqual(await loadClassCareer(18), CAREER_TABLE.classes[18]);
  assert.equal(loadMonsterCareer.length + loadClassCareer.length, 2, 'an index alone: no data seam, no file read');
  assert.equal(tableCareer('classes', 99), null);
  assert.notEqual(tableCareer('classes', 18), tableCareer('classes', 18), 'each call a fresh copy');
  // the entity consumes it: rat basics + a career
  const e = makeEnemyEntity(0, ENEMY_BASICS['0'], { ...career, speed: 90, agility: 85, attackModifierFlags: 0x08 }, 1, () => 0);
  assert.equal(e.liveSpeed, 90);
  assert.equal(e.stats.agility, 85);
  assert.equal(e.attackModifierFlags, 0x08);
  assert.equal(e.maxHealth, 9);                          // monster HP stays the basics range
  assert.equal(e.armor, 30);                             // armorValue * 5 unchanged
});
