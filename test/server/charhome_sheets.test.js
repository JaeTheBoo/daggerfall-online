// Sheet music a kill drops, rolled by the character's home (server/src/homeSheets.js). The game server tells the home
// a kill; the home rolls the game's own chance, picks a tune the save neither plays nor holds a sheet of, lays the sheet in the
// save under an id of its own and tells the page a change that adds it, with its word. The page asks for the piece
// and is answered that the home has it. Before, the page rolled the drop itself and the home took the sheet back as a
// piece of no source. Over a real home; the page's side is test/systems/musicsheet_home.test.js.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { sheetsLaid, sheetsServed, SHEETS_A_BATCH } from '../../server/src/homeSheets.js';
import { MUSIC_SHEET_TEMPLATE, MUSIC_SHEET_CHANCE, MUSIC_TUNES, MUSIC_BOX_VENDOR, sheetTuneOf, mintSheet } from '../../src/systems/musicBox.js';
import { lawfulItem } from '../../src/systems/item/itemLaw.js';
import { standHome } from '../homeHarness.mjs';

const FEED = 'f'.repeat(16);
const seq = (/** @type {number[]} */ ...v) => {
  let i = 0;
  return () => v[Math.min(i++, v.length - 1)];
};

test('sheets, the roll: one roll a kill at the game\'s chance, a tune the save does not have, a lawful piece under an id', () => {
  const held = Object.fromEntries(MUSIC_TUNES.slice(1).map((x) => [x.key, 1]));
  const save = { items: [], modData: { [MUSIC_BOX_VENDOR]: { tunes: held, picks: {} } } };
  // a roll at the chance is no drop; one under it is, and the fresh share picks the one tune not held
  assert.deepEqual(sheetsLaid(save, 3, seq(MUSIC_SHEET_CHANCE, 0.9, 0.5)), []);
  const m = sheetsLaid(save, 1, seq(0, 0, 0));
  assert.equal(m.length, 1);
  assert.deepEqual([m[0].templateIndex, sheetTuneOf(m[0]), lawfulItem(m[0])], [MUSIC_SHEET_TEMPLATE, MUSIC_TUNES[0].key, true]);
  assert.match(m[0].uid, /^[0-9a-f]{16}$/);
  assert.deepEqual(save.items.map((it) => it.uid), [m[0].uid], 'laid in the save\'s pack');
  // every kill a drop: no more than a change carries, and no two of one tune
  const many = sheetsLaid({ items: [] }, 50, () => 0);
  assert.equal(many.length, SHEETS_A_BATCH);
  assert.equal(new Set(many.map((it) => it.uid)).size, SHEETS_A_BATCH);
  assert.equal(new Set(many.map((it) => sheetTuneOf(it))).size, SHEETS_A_BATCH);
});

test('sheets, none the character has: the one tune left is held as a sheet, so no kill lays one, whatever list holds it (mutants: the held sheets unread)', () => {
  const learned = Object.fromEntries(MUSIC_TUNES.slice(1).map((x) => [x.key, 1]));
  const lastTune = MUSIC_TUNES[0].key;
  const box = { [MUSIC_BOX_VENDOR]: { tunes: learned, picks: {} } };
  for (const held of [{ items: [mintSheet(lastTune)] }, { wagonItems: [mintSheet(lastTune)] }, { bagItems: [mintSheet(lastTune)] }]) {
    const save = { items: [], ...held, modData: box };
    assert.deepEqual(sheetsLaid(save, 20, () => 0), [], JSON.stringify(Object.keys(held)));
  }
  // every tune learned and none held: none either
  const all = Object.fromEntries(MUSIC_TUNES.map((x) => [x.key, 1]));
  assert.deepEqual(sheetsLaid({ items: [], modData: { [MUSIC_BOX_VENDOR]: { tunes: all, picks: {} } } }, 20, () => 0), []);
});

test('sheets, the home: a kill\'s sheet is laid in the save and told with its word, the page\'s ask is answered as held, and off lays none', async () => {
  const H = await standHome('on', { goldPieces: 100 });
  const h = H.home.held;
  const before = JSON.parse(h.save).items.length;
  await sheetsServed(H.home, h, 1, 'on', () => 0);
  const save = JSON.parse(H.home.held.save);
  const sheet = save.items.find((/** @type {any} */ it) => it.templateIndex === MUSIC_SHEET_TEMPLATE);
  assert.ok(sheet && save.items.length === before + 1, 'the save holds the sheet');
  const own = H.ws.last('own');
  assert.deepEqual([own.m?.length, own.m?.[0]?.uid, own.sp], [1, sheet.uid, 1], 'told as a change that adds it');
  assert.deepEqual(H.ws.last('served'), { t: 'served', w: 'sheet', u: sheet.uid });
  // the page lays the piece and its watch asks for it: the home has it, and takes nothing back
  await H.send({ t: 'pack', q: 1, as: [{ i: '00000000000000a1', k: 'find', it: sheet }] });
  const r = H.ws.last('packed').rs[0];
  assert.deepEqual([r.no ?? null, r.has === true || r.uid === sheet.uid], [null, true], JSON.stringify(r));
  assert.equal(H.home.held.flags ?? null, null);
  // no drop, a dead character and a home that holds no rules lay nothing
  const frames = H.ws.frames.length;
  await sheetsServed(H.home, H.home.held, 5, 'on', () => 0.99);
  await sheetsServed(H.home, H.home.held, 5, 'off', () => 0);
  assert.equal(H.ws.frames.length, frames);
});

test('sheets, the wiring: a kill the game server tells rolls on the home\'s dice (mutants: the kill not rolled)', async () => {
  const H = await standHome('on', { goldPieces: 100 });
  const was = globalThis.crypto.getRandomValues.bind(globalThis.crypto);
  let low = true;
  // the home's dice read one 32-bit word; everything else that draws keeps its own bytes
  globalThis.crypto.getRandomValues = (/** @type {any} */ a) => (low && a instanceof Uint32Array && a.length === 1 ? (a.fill(0), a) : was(a));
  try {
    await H.home._events(FEED, [{ s: 1, ci: H.a.character, k: 'kill', t: 16, l: 9 }]);
    low = false;
  } finally {
    globalThis.crypto.getRandomValues = was;
  }
  const sheets = JSON.parse(H.home.held.save).items.filter((/** @type {any} */ it) => it.templateIndex === MUSIC_SHEET_TEMPLATE);
  assert.equal(sheets.length, 1, 'one kill, one roll under the chance, one sheet');
  assert.equal(H.ws.all('served').filter((/** @type {any} */ f) => f.w === 'sheet').length, 1);
  // a kill the seat struck no blow of is no kill of its own
  const H2 = await standHome('on', { goldPieces: 100 });
  globalThis.crypto.getRandomValues = (/** @type {any} */ a) => (a instanceof Uint32Array && a.length === 1 ? (a.fill(0), a) : was(a));
  try {
    await H2.home._events(FEED, [{ s: 1, ci: H2.a.character, k: 'kill', t: 16, l: 9, nb: 1 }]);
  } finally {
    globalThis.crypto.getRandomValues = was;
  }
  assert.equal(JSON.parse(H2.home.held.save).items.filter((/** @type {any} */ it) => it.templateIndex === MUSIC_SHEET_TEMPLATE).length, 0);
});
