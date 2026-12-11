// @ts-check
// BlocksFile finds a block's index and an unresolved name's alternate in one table of the archive's record names, read
// once: the same answers as DFU's walks over the records (BlocksFile.cs:278-286, :477-489), without a walk for each name.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { BlocksFile } from '../../src/formats/blocksFile.js';
import { setWorldDataDoor } from '../../src/formats/worldData/worldDataDoor.js';
import { buildNameBsa } from '../bsaFakes.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const skipReal = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set or missing - real-data validation skipped' : false;

/** DFU's GetBlockIndex walk: the first record GetBlockName gives `name`, or -1. @param {BlocksFile} blocks @param {string} name */
function walkedIndex(blocks, name) {
  for (let record = 0; record < blocks.count; record++) if (blocks.getBlockName(record) === name) return record;
  return -1;
}

/** DFU's SearchAlternateRMBName: the last record sharing the name's first 4 and last 6 characters, or ''.
 *  @param {BlocksFile} blocks @param {string} name */
function walkedAlternate(blocks, name) {
  let found = '';
  for (let record = 0; record < blocks.count; record++) {
    const test = blocks.getBlockName(record);
    if (test.startsWith(name.slice(0, 4)) && test.endsWith(name.slice(-6))) found = test;
  }
  return found;
}

/** A BlocksFile over an archive of empty records with these names. @param {string[]} names */
function blocksNamed(names) {
  const blocks = new BlocksFile();
  assert.equal(blocks.load(buildNameBsa(names.map((name) => ({ name, bytes: new Uint8Array(0) })))), true);
  return blocks;
}

/** A world-data door that adds `added` past the archive's end and counts every name it is asked for.
 *  @param {number} archiveCount @param {string[]} added */
function countingDoor(archiveCount, added = []) {
  const door = {
    nameAsks: 0,
    getNewDFBlockIndex: (/** @type {string} */ name) => (added.includes(name) ? archiveCount + added.indexOf(name) : -1),
    getNewDFBlockName: (/** @type {number} */ index) => {
      door.nameAsks++;
      return added[index - archiveCount] ?? null;
    },
  };
  return door;
}

test('block records: a name answers its first record, as the walk did, and a name the archive lacks answers -1', () => {
  const blocks = blocksNamed(['AAAA0000.RMB', 'BBBB0000.RMB', 'AAAA0000.RMB', 'N0000001.RDB']);
  for (const name of ['AAAA0000.RMB', 'BBBB0000.RMB', 'N0000001.RDB', 'NONE0000.RMB'])
    assert.equal(blocks.getBlockIndex(name), walkedIndex(blocks, name), name);
  assert.equal(blocks.getBlockIndex('AAAA0000.RMB'), 0, 'the first of two records with one name');
  assert.equal(blocks.getBlockIndex('NONE0000.RMB'), -1);
});

test('block records: an unresolved name takes the last record with its prefix and suffix, as the search did', () => {
  const blocks = blocksNamed(['TEMPAA00.RMB', 'TEMPBB00.RMB', 'OTHRAA00.RMB', 'TEMPCC01.RMB']);
  assert.equal(blocks.checkName('TEMPZZ00.RMB'), 'TEMPBB00.RMB');
  assert.equal(blocks.checkName('TEMPZZ00.RMB'), walkedAlternate(blocks, 'TEMPZZ00.RMB'));
  assert.equal(blocks.checkName('NOPEZZ00.RMB'), '', 'no record shares both ends');
  assert.equal(blocks.checkName('OTHRAA00.RMB'), 'OTHRAA00.RMB', 'a name that resolves is its own');
});

test('block records: a block the door adds answers past the archive, and no name is asked of the door per record', () => {
  const names = ['AAAA0000.RMB', 'BBBB0000.RMB', 'CCCC0000.RMB'];
  const blocks = blocksNamed(names);
  const door = countingDoor(names.length, ['MODB0000.RMB']);
  setWorldDataDoor(door);
  try {
    assert.equal(blocks.getBlockIndex('MODB0000.RMB'), names.length);
    assert.equal(blocks.getBlockName(names.length), 'MODB0000.RMB');
    door.nameAsks = 0;
    for (let ask = 0; ask < 20; ask++) {
      blocks.getBlockIndex(`MISS${ask}000.RMB`);
      blocks.checkName(`MISS${ask}000.RMB`);
    }
    assert.equal(blocks.getBlockIndex('CCCC0000.RMB'), 2);
    assert.equal(door.nameAsks, 0, 'the walks asked the door for every record of every name they missed');
  } finally {
    setWorldDataDoor(null);
  }
});

test('block records: an archive loaded after another is read afresh', () => {
  const blocks = blocksNamed(['AAAA0000.RMB']);
  assert.equal(blocks.getBlockIndex('AAAA0000.RMB'), 0);
  assert.equal(blocks.load(buildNameBsa([{ name: 'CCCC0000.RMB', bytes: new Uint8Array(0) }, { name: 'DDDD0000.RMB', bytes: new Uint8Array(0) }])), true);
  assert.equal(blocks.getBlockIndex('DDDD0000.RMB'), 1);
  assert.equal(blocks.checkName('DDDDZZ00.RMB'), 'DDDD0000.RMB');
});

test('block records: every name in BLOCKS.BSA, and every alternate search, answers as the walks did', { skip: skipReal }, () => {
  const blocks = new BlocksFile();
  assert.equal(blocks.load(new Uint8Array(readFileSync(join(/** @type {string} */ (ARENA2), 'BLOCKS.BSA')))), true);
  const names = Array.from({ length: blocks.count }, (_, record) => blocks.getBlockName(record));
  for (const name of names) assert.equal(blocks.getBlockIndex(name), walkedIndex(blocks, name), name);
  for (const name of ['MAGEZZ00.RMB', 'TVRNZZ01.RMB', 'GENRZZ12.RMB', 'NOPEZZ99.RMB', ...names.slice(0, 40).map((name) => `${name.slice(0, 4)}QQ${name.slice(-6)}`)])
    assert.equal(blocks.checkName(name), blocks.getBlockIndex(name) === -1 ? walkedAlternate(blocks, name) : name, name);
});
