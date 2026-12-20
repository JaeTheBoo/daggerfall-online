// The Profession and Mastery Scrolls as law, items and pictures: their wares in the shop, their rows in the item law,
// bound and pack-only, the lines their card shows, and their pictures repainted from the player's parchment.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import {
  SCROLLS,
  SCROLL_KINDS,
  SCROLL_LAW_ROWS,
  SCROLL_BUY_ID_RE,
  scrollOfWare,
  scrollOfItem,
  scrollsHeld,
  scrollRecord,
  scrollPostBatch,
  scrollLedgerRef,
} from '../../../src/net/scrollLaw.js';
import {
  SHOP_CATEGORIES,
  SHOP_WARE_NAME,
  shopWareById,
  shopConsumable,
  shopRepeatable,
  shopOwns,
  shopPriceFor,
  shopVocabularyOk,
  SHOP_HELD_ID_RE,
} from '../../../src/net/shopLaw.js';
import { POST_BATCH_RE, postItemHead } from '../../../src/net/postLaw.js';
import { boundRecord } from '../../../src/net/realm/realmTradeLaw.js';
import { LAW_ONLY, leafRowStacks } from '../../../src/systems/item/lawLeafRows.js';
import { itemFindings, lawTemplate } from '../../../src/systems/item/itemLaw.js';
import { templateByIndex, setItemFields } from '../../../src/systems/item/itemTemplates.js';
import { isBound, isPackOnly } from '../../../src/systems/item/itemBound.js';
import { SCROLL_ROWS, isScroll, scrollCardLines } from '../../../src/systems/scrolls/scrolls.js';
import {
  SCROLL_ARCHIVE,
  SCROLL_ART,
  SCROLL_PAPER_INDICES,
  SCROLL_BAND_INDICES,
  paintScroll,
  registerScrollArt,
  _resetScrollArt,
} from '../../../src/world/scrollArt.js';
import { setDfLookPalette, dfLookPaletteRgb } from '../../../src/world/dfLook.js';
import { PSEUDO_ARCHIVES } from '../../../src/world/eliteGates/pseudoArchives.js';

const BUY_ID = '0123456789abcdef';

test('SCROLLS the law: two scrolls, each its template, its ware and its name; a ware, an item and a pack read back to their scroll; a count sums stacks', () => {
  assert.deepEqual(
    SCROLL_KINDS.map((kind) => [SCROLLS[kind].template, SCROLLS[kind].ware, SCROLLS[kind].name]),
    [
      [2100, 'scroll:profession', 'Profession Scroll'],
      [2101, 'scroll:mastery', 'Mastery Scroll'],
    ],
  );
  assert.equal(scrollOfWare('scroll:mastery')?.kind, 'mastery');
  assert.equal(scrollOfWare('title:genesis'), null);
  assert.equal(scrollOfItem(scrollRecord('profession'))?.kind, 'profession');
  assert.equal(scrollOfItem({ ...scrollRecord('profession'), group: 'Gems' }), null, 'the group is part of what a scroll is');
  const pack = [scrollRecord('mastery'), { ...scrollRecord('mastery'), stackCount: 3 }, scrollRecord('profession'), { templateIndex: 1 }];
  assert.equal(scrollsHeld(pack, 'mastery'), 4);
  assert.equal(scrollsHeld(pack, 'profession'), 1);
  assert.equal(scrollsHeld(null, 'profession'), 0);
  assert.ok(SCROLL_BUY_ID_RE.test(BUY_ID) && !SCROLL_BUY_ID_RE.test('0123456789ABCDEF') && !SCROLL_BUY_ID_RE.test('0123'));
  assert.equal(scrollLedgerRef('scroll:profession', BUY_ID), `scroll:profession:${BUY_ID}`);
  for (const kind of SCROLL_KINDS) assert.match(scrollPostBatch(kind, BUY_ID), POST_BATCH_RE, 'a mailbox batch the box takes');
});

test('SCROLLS the shop: each a ware in its own section at 1,000 and 1,500 Aurum, bought again and again and never held; its name the item\'s', () => {
  assert.ok(SHOP_CATEGORIES.includes('scrolls'));
  assert.ok(shopVocabularyOk());
  for (const [kind, price] of [['profession', 1000], ['mastery', 1500]]) {
    const ware = /** @type {any} */ (shopWareById(SCROLLS[kind].ware));
    assert.equal(ware.category, 'scrolls');
    assert.equal(ware.price, price);
    assert.equal(ware.alone, true);
    assert.equal(ware.bit, 0, 'no bit: nothing is held');
    assert.equal(shopConsumable(ware), true);
    assert.equal(shopRepeatable(ware), false, 'not an Aurum pack: never sold for money');
    assert.equal(SHOP_WARE_NAME[/** @type {keyof typeof SHOP_WARE_NAME} */ (ware.id)], SCROLLS[kind].name);
    const row = { shop_wares: 0, shop_held: ware.id };
    assert.ok(SHOP_HELD_ID_RE.test(ware.id));
    assert.equal(shopOwns(row, ware.id), false, 'even a row naming it does not hold it');
    assert.equal(shopPriceFor(row, ware.id), price);
  }
});

test('SCROLLS the item: a law row for each, read headless, bound, pack-only and stacked; its record lawful, its head the mailbox\'s, its card two lines', () => {
  for (const kind of SCROLL_KINDS) {
    const template = SCROLLS[kind].template;
    assert.ok(LAW_ONLY.has(template), 'the account service knows it without the game');
    assert.equal(leafRowStacks(template), true);
    assert.ok(lawTemplate(template) && templateByIndex(template), 'registered for the page');
    assert.equal(templateByIndex(template)?.name, SCROLLS[kind].name);
    const record = scrollRecord(kind);
    assert.equal(boundRecord(record), true, 'never traded');
    const piece = setItemFields(record);
    assert.equal(isBound(piece) && isPackOnly(piece), true, 'never dropped, stored or sold');
    assert.deepEqual(itemFindings(record), [], 'as the service posts it');
    assert.deepEqual(itemFindings(piece), [], 'as the pack holds it');
    assert.deepEqual(postItemHead(record), { name: SCROLLS[kind].name, rarity: null });
    assert.equal(isScroll(piece), true);
    assert.equal(scrollCardLines(piece).length, 2);
  }
  assert.deepEqual(scrollCardLines({ templateIndex: 1 }), []);
  assert.deepEqual(
    SCROLL_ROWS.map((row) => [row.index, row.worldTextureArchive, row.worldTextureRecord]),
    [
      [2100, SCROLL_ARCHIVE, SCROLL_ART.profession],
      [2101, SCROLL_ARCHIVE, SCROLL_ART.mastery],
    ],
  );
  assert.ok(SCROLL_LAW_ROWS.every((row) => row.bound && row.packOnly && row.baseWeight === 0 && row.basePrice === 0));
});

/** A palette of 255 colours: a coarse cube, with the parchment's own paper browns and band reds where TEXTURE.209 has them. */
function fakePalette() {
  const colours = Array.from({ length: 256 }, (_, index) => {
    const cell = Math.max(0, index - 1) % 216;
    return [Math.floor(cell / 36) * 51, (Math.floor(cell / 6) % 6) * 51, (cell % 6) * 51];
  });
  SCROLL_PAPER_INDICES.forEach((index, step) => (colours[index] = [120 + step * 3, 88 + step * 2, 56 + step]));
  colours[70] = [160, 118, 74];
  colours[247] = [70, 22, 0];
  colours[248] = [86, 28, 0];
  colours[249] = [102, 33, 1];
  return { getRed: (i) => colours[i][0], getGreen: (i) => colours[i][1], getBlue: (i) => colours[i][2] };
}
/** A picture of four texels: paper, band, a colour of neither, and a clear one. */
const parchment = (palette) => {
  const texel = (index) => [palette.getRed(index), palette.getGreen(index), palette.getBlue(index), 255];
  return { width: 4, height: 1, data: new Uint8Array([...texel(70), ...texel(249), ...texel(30), 9, 9, 9, 0]) };
};

test('SCROLLS the art: the paper painted green or red, the band gold, every other texel and the clear one left as they were, each colour the palette\'s own; registered once, two stand-ins built from the player\'s record', async () => {
  const palette = fakePalette();
  setDfLookPalette(palette);
  try {
    const source = parchment(palette);
    const paletteRgb = /** @type {Uint8Array} */ (dfLookPaletteRgb());
    const inPalette = (rgb) => Array.from({ length: 256 }, (_, i) => i).some((i) => paletteRgb[i * 3] === rgb[0] && paletteRgb[i * 3 + 1] === rgb[1] && paletteRgb[i * 3 + 2] === rgb[2]);
    const green = paintScroll(source, 'profession', paletteRgb).data;
    const red = paintScroll(source, 'mastery', paletteRgb).data;
    assert.ok(green[1] > green[0] && green[1] > green[2], `profession paper green: ${[...green.slice(0, 3)]}`);
    assert.ok(red[0] > red[1] && red[0] > red[2], `mastery paper red: ${[...red.slice(0, 3)]}`);
    for (const out of [green, red]) {
      assert.ok(out[4] > out[5] && out[5] > out[6], `band gold: ${[...out.slice(4, 7)]}`);
      assert.deepEqual([...out.slice(8, 12)], [...source.data.slice(8, 12)], 'a texel of neither family stands');
      assert.deepEqual([...out.slice(12, 16)], [9, 9, 9, 0], 'a clear texel untouched');
      for (let i = 0; i < 12; i += 4) assert.ok(inPalette([...out.slice(i, i + 3)]), 'snapped to the palette');
    }
    assert.deepEqual([...source.data.slice(0, 4)], [160, 118, 74, 255], 'the source untouched');

    _resetScrollArt();
    const entries = [];
    assert.equal(registerScrollArt((list) => (entries.push(...list), list.length)), 2);
    assert.equal(registerScrollArt(() => 99), 0, 'once');
    assert.deepEqual(entries.map((entry) => [entry.archive, entry.record, entry.standIn]), [[SCROLL_ARCHIVE, 0, true], [SCROLL_ARCHIVE, 1, true]]);
    const asked = [];
    const built = await entries[1].build({ classicRgba: async (archive, record) => (asked.push([archive, record]), source) });
    assert.deepEqual(asked, [[209, 5]], "the player's parchment");
    assert.deepEqual([...built.data], [...red]);
    assert.equal(await entries[0].build({ classicRgba: async () => null }), null, 'no record, no picture');
  } finally {
    setDfLookPalette(null);
    _resetScrollArt();
  }
});

test('SCROLLS the archive: registered in the pseudo-archives at its own number and owner', () => {
  const row = PSEUDO_ARCHIVES.find((entry) => entry.from === SCROLL_ARCHIVE);
  assert.deepEqual([row?.owner, row?.name, row?.kind], ['world/scrollArt.js', 'SCROLL_ARCHIVE', 'port']);
});
