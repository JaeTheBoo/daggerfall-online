// The Profession and Mastery Scrolls as law, items and pictures: their wares in the shop, their rows in the item law,
// bound and pack-only, the lines their card shows, and their pictures: Ravenmore's scroll, snapped to the palette.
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
import { readFileSync } from 'node:fs';
import {
  SCROLL_ARCHIVE,
  SCROLL_ART,
  scrollPictureUrl,
  registerScrollArt,
  _resetScrollArt,
} from '../../../src/world/scrollArt.js';
import { setDfLookPalette, dfLookPaletteRgb } from '../../../src/world/dfLook.js';
import { ICON_BOX, CORD_HUES, painted, scrollPictures, toHsl } from '../../../tools/ravenmoreScrolls.mjs';
import { readPng } from '../../../tools/pngIO.mjs';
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

/** A palette of 255 colours: a coarse cube. */
function fakePalette() {
  const colours = Array.from({ length: 256 }, (_, index) => {
    const cell = Math.max(0, index - 1) % 216;
    return [Math.floor(cell / 36) * 51, (Math.floor(cell / 6) % 6) * 51, (cell % 6) * 51];
  });
  return { getRed: (i) => colours[i][0], getGreen: (i) => colours[i][1], getBlue: (i) => colours[i][2] };
}
/** A picture of three texels: two painted colours and a clear one. */
const painting = () => ({ width: 3, height: 1, data: new Uint8Array([120, 200, 90, 255, 210, 60, 40, 255, 9, 9, 9, 0]) });

test('SCROLLS the art: registered once, two stand-ins, each its own vendored picture fetched, decoded and snapped to the player\'s palette with its clear texel untouched; with no palette, the picture as painted (mutants: the palette never asked; grain added; one picture for both)', async () => {
  const palette = fakePalette();
  setDfLookPalette(palette);
  try {
    const paletteRgb = /** @type {Uint8Array} */ (dfLookPaletteRgb());
    const inPalette = (rgb) => Array.from({ length: 256 }, (_, i) => i).some((i) => paletteRgb[i * 3] === rgb[0] && paletteRgb[i * 3 + 1] === rgb[1] && paletteRgb[i * 3 + 2] === rgb[2]);
    _resetScrollArt();
    assert.equal(registerScrollArt(() => 99), 0, 'no decoder, nothing registered');
    const entries = [];
    const asked = [];
    const fetchBytes = async (url) => (asked.push(url), new Uint8Array([1]));
    let decoded = painting();
    const decode = async () => decoded;
    assert.equal(registerScrollArt((list) => (entries.push(...list), list.length), decode, fetchBytes), 2);
    assert.equal(registerScrollArt(() => 99, decode, fetchBytes), 0, 'once');
    assert.deepEqual(entries.map((entry) => [entry.archive, entry.record, entry.standIn]), [[SCROLL_ARCHIVE, 0, true], [SCROLL_ARCHIVE, 1, true]]);
    const built = await entries[1].build();
    assert.ok(asked[0].endsWith('vendor/ravenmore-icons/scroll-mastery.png'), `the Mastery Scroll's own picture: ${asked[0]}`);
    assert.equal(scrollPictureUrl('profession').endsWith('vendor/ravenmore-icons/scroll-profession.png'), true);
    for (let i = 0; i < 8; i += 4) assert.ok(inPalette([...built.data.slice(i, i + 3)]), `snapped to the palette: ${[...built.data.slice(i, i + 3)]}`);
    assert.deepEqual([...built.data.slice(0, 3)], [102, 204, 102], 'the nearest colour, no grain added');
    assert.deepEqual([...built.data.slice(8, 12)], [9, 9, 9, 0], 'a clear texel untouched');
    decoded = { width: 16, height: 1, data: new Uint8Array(Array.from({ length: 16 }, () => [128, 128, 128, 255]).flat()) };
    const flat = (await entries[0].build()).data;
    assert.ok([...flat].every((value, i) => value === flat[i % 4]), 'a flat colour stays flat: no grain added');
    decoded = painting();
    setDfLookPalette(null);
    assert.deepEqual([...(await entries[0].build()).data], [...painting().data], 'no palette: as painted');
  } finally {
    setDfLookPalette(null);
    _resetScrollArt();
  }
});

/** The vendored picture of one scroll, as RGBA. @param {'profession' | 'mastery'} kind */
const vendored = (kind) => readPng(readFileSync(new URL(`../../../vendor/ravenmore-icons/scroll-${kind}.png`, import.meta.url)));

test('SCROLLS the vendored pictures: both the size of Daggerfall\'s scroll icon or less, hard-edged, the same scroll, its cord green on the Profession Scroll and red on the Mastery Scroll', () => {
  const [profession, mastery] = [vendored('profession'), vendored('mastery')];
  for (const picture of [profession, mastery]) {
    assert.ok(picture.width <= ICON_BOX.width && picture.height <= ICON_BOX.height, `${picture.width} x ${picture.height}`);
    for (let i = 3; i < picture.data.length; i += 4) assert.ok(picture.data[i] === 0 || picture.data[i] === 255, 'no soft edge');
  }
  assert.deepEqual([profession.width, profession.height], [mastery.width, mastery.height]);
  const cordHues = (picture, other) => {
    const hues = [];
    for (let i = 0; i < picture.data.length; i += 4) {
      const differs = [0, 1, 2].some((channel) => picture.data[i + channel] !== other.data[i + channel]);
      if (picture.data[i + 3] && differs) hues.push(toHsl([...picture.data.slice(i, i + 3)])[0]);
    }
    return hues;
  };
  const green = cordHues(profession, mastery);
  const red = cordHues(mastery, profession);
  assert.ok(green.length > 20 && green.length === red.length, `the cord's texels: ${green.length}`);
  assert.ok(green.every((hue) => hue > 60 && hue < 160), 'the Profession Scroll\'s cord is green');
  assert.ok(red.every((hue) => hue < 30 || hue > 330), 'the Mastery Scroll\'s cord is red');
});

test('SCROLLS the tool: Ravenmore\'s scroll turned, shrunk into the icon box with hard edges, its orange-red cord painted green or red and its tan paper and brown spiral kept (mutants: the cord rule takes the spiral; the box ignored)', () => {
  const size = 64;
  const data = new Uint8Array(size * size * 4);
  for (let y = 16; y < 48; y++) {
    for (let x = 8; x < 56; x++) {
      const colour = x < 20 ? [90, 50, 25] : x >= 30 && x < 34 ? [200, 70, 30] : [210, 170, 120];
      data.set([...colour, 255], (y * size + x) * 4);
    }
  }
  const { profession, mastery } = scrollPictures({ width: size, height: size, data });
  assert.ok(profession.width <= ICON_BOX.width && profession.height <= ICON_BOX.height);
  const huesOf = (picture) => {
    const hues = new Set();
    for (let i = 0; i < picture.data.length; i += 4) {
      assert.ok(picture.data[i + 3] === 0 || picture.data[i + 3] === 255, 'hard edges');
      if (picture.data[i + 3]) hues.add(Math.round(toHsl([...picture.data.slice(i, i + 3)])[0] / 10) * 10);
    }
    return hues;
  };
  assert.ok([...huesOf(profession)].some((hue) => hue >= 90 && hue <= 110), 'a green cord');
  assert.ok(![...huesOf(mastery)].some((hue) => hue >= 60 && hue <= 160), 'no green on the red one');
  const texels = { width: 3, height: 1, data: new Uint8Array([200, 70, 30, 255, 210, 170, 120, 255, 120, 66, 34, 255]) };
  const [cord, paper, spiral] = [0, 4, 8].map((at) => toHsl([...painted(texels, CORD_HUES.profession).data.slice(at, at + 3)]));
  assert.ok(Math.abs(cord[0] - CORD_HUES.profession) < 2, `the cord takes the paint: ${cord}`);
  assert.ok(Math.abs(paper[0] - toHsl([210, 170, 120])[0]) < 2, `the paper keeps its hue: ${paper}`);
  assert.ok(Math.abs(spiral[0] - toHsl([120, 66, 34])[0]) < 2, `the spiral keeps its hue: ${spiral}`);
});

test('SCROLLS the archive: registered in the pseudo-archives at its own number and owner', () => {
  const row = PSEUDO_ARCHIVES.find((entry) => entry.from === SCROLL_ARCHIVE);
  assert.deepEqual([row?.owner, row?.name, row?.kind], ['world/scrollArt.js', 'SCROLL_ARCHIVE', 'port']);
});
