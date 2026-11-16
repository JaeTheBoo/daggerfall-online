// The career table: every creature's and class's career as a code table (tools/careerTable.mjs), so no career read
// needs a file - every enemy id DFU knows has its career with no data.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { loadEnemyCareer } from '../../../src/characters/enemy/enemyEntity.js';
import { CAREER_TABLE } from '../../../src/characters/enemy/careerTable.js';
import { REQUIRED_ARENA2 } from '../../../src/scenes/dataSource.js';

const ARENA2 = process.env.ARENA2_PATH;
const needsData = !ARENA2 || !existsSync(ARENA2) ? { skip: 'ARENA2_PATH not set or the path does not exist' } : {};

test('every enemy DFU knows has its career with no file: monsters 0-42, classes 128-146', async () => {
  const noFile = async (name) => { throw new Error(`no ${name}: no file is read`); };
  for (let id = 0; id <= 42; id++) assert.ok((await loadEnemyCareer(id, noFile))?.name, `monster ${id}`);
  for (let id = 128; id <= 146; id++) assert.ok((await loadEnemyCareer(id, noFile))?.name, `class ${id}`);
  assert.equal(Object.keys(CAREER_TABLE.classes).length, 19);
  assert.ok(!REQUIRED_ARENA2.includes('MONSTER.BSA'), 'the creatures\' archive is no longer asked for');
});

test('the career table on ARENA2: measured again, it is the table', needsData, async () => {
  const { measureCareerTable } = await import('../../../tools/careerTable.mjs');
  assert.deepEqual(measureCareerTable(ARENA2), JSON.parse(JSON.stringify(CAREER_TABLE)), 'tools/careerTable.mjs: the table, measured again');
});
