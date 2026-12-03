// Sheet music on the page where the character's home rolls it (src/systems/musicBox.js, sheetServed.js): the page
// rolls no drop of its own for a kill, since a sheet it made would be a piece of no source, and it says the found
// line when the home's word of a sheet arrives. With no home the kill's roll is the page's, as it was. The home's
// side is test/server/charhome_sheets.test.js.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { sheetForKill, sheetTold, mintSheet, sheetTuneOf, tuneName, MUSIC_TUNES, MUSIC_SHEET_TEXT, MUSIC_SHEET_TEMPLATE } from '../../src/systems/musicBox.js';
import { setSheetsServed, sheetsServed } from '../../src/systems/sheetServed.js';

test('sheet music under a home: the page rolls none for a kill and says the home\'s sheet; with no home the roll is its own (mutants: the page rolls under a home)', () => {
  /** @type {string[]} */
  const said = [];
  const me = { items: /** @type {any[]} */ ([]) };
  const door = { player: () => me, say: (/** @type {string} */ l) => said.push(l) };
  try {
    setSheetsServed(true);
    assert.equal(sheetsServed(), true);
    assert.equal(sheetForKill({ foe: 1 }, door, () => 0), null, 'the home rolls it');
    assert.deepEqual([me.items.length, said.length], [0, 0]);
    // the home's sheet, laid by its change, then its word
    const sheet = { ...mintSheet(MUSIC_TUNES[3].key), uid: '00000000000000b7' };
    me.items.push(sheet);
    assert.equal(sheetTold({ w: 'sheet', u: sheet.uid }, me, door), true);
    assert.deepEqual(said, [MUSIC_SHEET_TEXT.found(tuneName(/** @type {string} */ (sheetTuneOf(sheet))))]);
    assert.equal(sheetTold({ w: 'conj', u: sheet.uid }, me, door), false, 'another word is not a sheet\'s');
    assert.equal(sheetTold({ w: 'sheet', u: 'ffffffffffffffff' }, me, door), true, 'a sheet not in the pack says nothing');
    assert.equal(said.length, 1);
    // no home: the page's own roll, as it was
    setSheetsServed(false);
    const own = sheetForKill({ foe: 2 }, door, () => 0);
    assert.equal(own?.templateIndex, MUSIC_SHEET_TEMPLATE);
    assert.equal(me.items.includes(own), true);
  } finally {
    setSheetsServed(false);
  }
});
