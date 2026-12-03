// The page marks its own copy of each game file the server marks, says which differ, and tells the server
// (scenes/gsFileCheck.js). A page reads its player's stored copy of the game's files before the site's, so its
// dungeon can differ from the one the server judges; until this check nothing said so.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { createGsFileCheck, fileMark, _resetFileMarks } from '../../src/scenes/gsFileCheck.js';

const bytesOf = (text) => new TextEncoder().encode(text);
const markOf = (text) => createHash('sha256').update(bytesOf(text)).digest('hex').slice(0, 16);

test('gs file check: a file\'s mark is the server\'s own - the first sixteen hex digits of its SHA-256', async () => {
  assert.equal(await fileMark(bytesOf('the game\'s maps')), markOf('the game\'s maps'));
  assert.match(await fileMark(new Uint8Array(0)), /^[0-9a-f]{16}$/);
});

test('gs file check: the files whose copy here is not the server\'s are logged once a set and told to the server each time; a file read once is not read again', async () => {
  _resetFileMarks();
  const mine = { 'MAPS.BSA': 'maps', 'BLOCKS.BSA': 'blocks', 'MAGIC.DEF': 'steam magic' };
  const reads = [];
  const read = async (name) => {
    reads.push(name);
    if (!(name in mine)) throw new Error('no such file here');
    return markOf(mine[name]);
  };
  const lines = [];
  const sent = [];
  const check = createGsFileCheck({ send: (frame) => sent.push(frame) > 0, log: (line) => lines.push(line), read });
  const same = { t: 'files', gf: [['MAPS.BSA', markOf('maps')], ['BLOCKS.BSA', markOf('blocks')]] };
  assert.deepEqual(await check.check(same), [], 'the same files: nothing said');
  assert.deepEqual([lines, sent], [[], []]);
  const other = { t: 'files', gf: [['MAPS.BSA', markOf('maps')], ['MAGIC.DEF', markOf('the server\'s magic')], ['SPELLS.STD', markOf('spells')]] };
  assert.deepEqual(await check.check(other), ['MAGIC.DEF'], 'the one that differs; a file this page cannot read is not counted');
  assert.equal(lines.length, 1);
  assert.match(lines[0], /MAGIC\.DEF/);
  assert.deepEqual(sent, [{ t: 'gfx', f: ['MAGIC.DEF'] }]);
  assert.deepEqual(await check.check(other), ['MAGIC.DEF']);
  assert.deepEqual([lines.length, sent.length], [1, 2], 'logged once, told again at the next room');
  assert.deepEqual(reads, ['MAPS.BSA', 'BLOCKS.BSA', 'MAGIC.DEF', 'SPELLS.STD'], 'each file marked once a session');
  assert.deepEqual(await check.check({ t: 'files', gf: [['SAVE.DAT', markOf('x')]] }), [], 'a malformed frame checks nothing');
  assert.deepEqual(await check.check({ t: 'files' }), []);
});
