// The crossbow's own words and the Rourken books. Pinned:
//   - THE CROSSBOW AND ITS BOLTS SAY WHAT THEY ARE: each registers its own words (systems/crossbow.js CROSSBOW_LORE),
//     read by templateLore for every item of the template - a Common or a Gilded - and said in the Info box under the
//     item's name; nothing of DFU's says any.
//   - THE BOOKS: Rourken Strings (418) and The Ketch That Never Lands (419) - port books above every classic id, their
//     low bytes no classic book's, in the BOK format's own bytes, eight pages each, by the line's antiquarian. Neither
//     names a gun.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createCrossbow, createBolts, CROSSBOW_LORE, CROSSBOW_TEMPLATE, BOLT_TEMPLATE } from '../../src/systems/crossbow.js';
import { templateLore, templateByIndex } from '../../src/systems/item/itemTemplates.js';
import { mintGilded, VOLENDRUNGS_ECHO, KETCHMASTERS_WORD } from '../../src/systems/gilded.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { ROURKEN_STRINGS_ID, KETCH_BOOK_ID, PORT_BOOKS, openPortBook, portBookBytes, isPortBook } from '../../src/systems/portBooks.js';
import { BOOK_ID_TITLES } from '../../src/systems/booksData.js';
import { RSC } from '../../src/formats/textRsc.js';
import { itemInfoBoxes } from '../../src/ui/enhanced/enhancedInventory.js';

test('THE CROSSBOW SAYS WHAT IT IS: the crossbow and its bolts each their own words, for every item of the template whatever its tier; a DFU weapon none (mutants: the bolts unregistered; the bolts given the crossbow\'s words; every template the crossbow\'s)', () => {
  assert.deepEqual(Object.keys(CROSSBOW_LORE), ['crossbow', 'bolt']);
  assert.equal(templateLore(createCrossbow()), CROSSBOW_LORE.crossbow);
  assert.equal(templateLore(createBolts(5)), CROSSBOW_LORE.bolt);
  assert.equal(templateLore(mintGilded(VOLENDRUNGS_ECHO)), CROSSBOW_LORE.crossbow, 'a Gilded crossbow is a crossbow still');
  assert.equal(templateLore(mintGilded(KETCHMASTERS_WORD)), CROSSBOW_LORE.crossbow);
  assert.equal(templateLore(createWeapon(120, 1)), null, 'DFU\'s weapons carry no words of the port\'s');
  assert.equal(templateLore(null), null);
  assert.notEqual(CROSSBOW_LORE.crossbow, CROSSBOW_LORE.bolt, 'two things, two sayings');
  for (const [t, k] of [[CROSSBOW_TEMPLATE, 'crossbow'], [BOLT_TEMPLATE, 'bolt']]) {
    assert.ok(templateByIndex(t), `${k}: its template stands`);
    assert.ok(CROSSBOW_LORE[k].length < 320, `${k}: a box's worth, not a book's`);
    assert.ok(/^[\x20-\x7e]+$/.test(CROSSBOW_LORE[k]), `${k}: plain text`);
  }
});

test('THE INFO BOX: the template\'s words a box of their own under the item\'s name, for a crossbow and its bolts; none for a DFU weapon (mutants: the box never pushed)', () => {
  const rows = () => [{ text: '%it' }]; // every TEXT.RSC record the item's name - a box the classic Info popup would draw
  const d = { rows };
  const flat = (boxes) => boxes.flat().map((r) => String(r?.text ?? r));
  for (const it of [createCrossbow(), createBolts(3)]) {
    const boxes = itemInfoBoxes(it, d);
    assert.ok(flat(boxes).includes(templateLore(it)), `${it.templateIndex}: its words said`);
    assert.ok(boxes.findIndex((b) => b.some((r) => r?.text === templateLore(it))) >= 1, 'under the name\'s box');
  }
  assert.ok(!flat(itemInfoBoxes(createWeapon(120, 1), d)).some((t) => Object.values(CROSSBOW_LORE).includes(t)));
});

test('THE BOOKS: Rourken Strings (418) and The Ketch That Never Lands (419) - above every classic id, their low bytes no classic book\'s; by Imrah Bel-Tavir; eight pages each in the BOK format\'s own bytes, every page closed; the string, the bolt and the eight-place lift said; no gun named (mutants: an id a classic book\'s; a page left open; the note unsaid)', () => {
  assert.deepEqual([ROURKEN_STRINGS_ID, KETCH_BOOK_ID], [418, 419]);
  const classic = [...BOOK_ID_TITLES.keys()];
  for (const id of [ROURKEN_STRINGS_ID, KETCH_BOOK_ID]) {
    assert.ok(isPortBook(id));
    assert.ok(classic.every((c) => c < id && (c & 0xff) !== (id & 0xff)), `${id}: its filename no classic book's`);
    const f = openPortBook(id);
    assert.equal(f.author, 'Imrah Bel-Tavir');
    assert.equal(f.pageCount, 8);
    const bytes = portBookBytes(id);
    for (let p = 0; p < f.pageCount; p++) {
      const end = f.pageOffsets[p + 1] ?? bytes.length;
      assert.equal(bytes[end - 1], RSC.EndOfPage, `${id} page ${p} closed`);
    }
  }
  assert.equal(openPortBook(ROURKEN_STRINGS_ID).title, 'Rourken Strings');
  assert.equal(openPortBook(KETCH_BOOK_ID).title, 'The Ketch That Never Lands');
  const text = (id) => PORT_BOOKS.get(id).pages.flat().map((r) => (typeof r === 'string' ? r : r.text)).join(' ');
  const strings = text(ROURKEN_STRINGS_ID),
    ship = text(KETCH_BOOK_ID);
  for (const w of ['Volendrung', 'Volenfell', 'tonal architecture', 'string', 'bolt', 'The sound you hear is the note', 'wound the other']) assert.ok(strings.includes(w), `Rourken Strings says ${w}`);
  assert.ok(!ship.includes('Loredas'), 'The Ketch That Never Lands names no day of the calendar');
  for (const w of ['Mzunthar', 'every fifth day', 'Daggerfall', 'holds eight and will not rise for nine', 'Gallery of Hammers', 'cells', 'Tonal Warden', 'resonators', 'tuning-forks', 'turns west', 'crossbows and bolts']) assert.ok(ship.includes(w), `The Ketch That Never Lands says ${w}`);
  for (const [name, t] of [['Rourken Strings', strings], ['The Ketch That Never Lands', ship]]) assert.doesNotMatch(t, /\bguns?\b|pistolet|thunderlock|pellet|\bbeads?\b|powder/i, `${name} names no gun`);
});
