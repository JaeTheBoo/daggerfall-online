// The new items' own pictures: every new item that would draw a borrowed Daggerfall
// record has a picture of its own, painted in code, each one different, the same pixels every time; its template's row
// points at it and drops the borrowed picture's dye; the texture door answers it; a placed piece's flat and the pack's
// icon both draw it, and an item's own picture (a spoiled food's) still wins.
import '../../modsOff.js';
import '../../../src/systems/item/knownItemsOnly.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  ITEM_ART,
  ITEM_ART_ARCHIVE,
  ITEM_ART_SPAN,
  itemArtAddress,
  hasItemArt,
} from '../../../src/systems/itemArt/itemArtTable.js';
import { paintItemArt, PAINTERS } from '../../../src/systems/itemArt/itemArtPaint.js';
import { registerItemArt, _resetItemArt } from '../../../src/systems/itemArt/itemArtInstall.js';
import { canvas, ellipse, rect, OUTLINE } from '../../../src/systems/itemArt/itemArtKit.js';
import { ITEM_RAMPS } from '../../../src/systems/itemArt/itemArtRamps.js';
import {
  customTemplateRows,
  templateByIndex,
  inventoryItemImage,
  registerCustomTemplates,
} from '../../../src/systems/item/itemTemplates.js';
import { pseudoArchiveOwner, PSEUDO_ARCHIVE_FLOOR } from '../../../src/world/eliteGates/pseudoArchives.js';
import { preloadTextureRecord, setTextureDeriveContext } from '../../../src/systems/textureReplacement.js';
import { itemDyeColor } from '../../../src/systems/item/itemDye.js';
import { DYE_COLORS } from '../../../src/characters/dyes.js';
import { decorItemFlat } from '../../../src/systems/decor/decorItems.js';
import { DECOR_RECORD_MAX } from '../../../src/net/decorLaw.js';
import { TROPHY_TEMPLATE } from '../../../src/net/trophyLaw.js';

/** New items whose picture is the item's own, set when it is made: a trophy is pictured by its beast. */
const PICTURED_PER_ITEM = new Set([TROPHY_TEMPLATE]);
const borrows = (t) =>
  Number.isFinite(t.worldTextureArchive) &&
  t.worldTextureArchive <= PSEUDO_ARCHIVE_FLOOR &&
  !(t.worldTextureArchive === 0 && t.playerTextureArchive > PSEUDO_ARCHIVE_FLOOR);

test('every new item draws a picture of its own: none is left on a Daggerfall record but a trophy, pictured by its beast (mutants: a row taken out of the table; a new template on a borrowed record)', () => {
  const rows = customTemplateRows();
  assert.ok(rows.length >= 180, `only ${rows.length} new items registered - the item modules did not load`);
  assert.deepEqual(
    rows.filter((t) => borrows(t) && !PICTURED_PER_ITEM.has(t.index)).map((t) => `${t.index} ${t.name}`),
    [],
    'a new item on a borrowed picture: give it a row in systems/itemArt/itemArtTable.js',
  );
  assert.deepEqual(
    Object.keys(ITEM_ART).filter((k) => !templateByIndex(Number(k))?.custom),
    [],
    'a row for a template that is not a new item',
  );
  for (const t of PICTURED_PER_ITEM) assert.equal(hasItemArt(t), false, `${t} keeps its per-item picture`);
});

test('each picture is its own and the same every time: painted from its row, no two alike, at most 40 texels a side, its ground clear (mutants: two rows with one spec; a painter that reads the clock)', () => {
  const seen = new Map();
  for (const key of Object.keys(ITEM_ART)) {
    const i = Number(key);
    const pic = paintItemArt(i);
    assert.ok(pic && pic.width > 4 && pic.height > 4, `${i} paints`);
    assert.ok(pic.width <= 40 && pic.height <= 40, `${i} fits an item cell (${pic.width}x${pic.height})`);
    let shown = 0;
    for (let o = 0; o < pic.colors.length; o += 4) {
      if (pic.colors[o + 3]) shown++;
      else assert.deepEqual([...pic.colors.subarray(o, o + 3)], [0, 0, 0], `${i}: a clear texel is black`);
    }
    assert.ok(shown >= 30, `${i} shows something (${shown} texels)`);
    const sig = `${pic.width}x${pic.height}:${Buffer.from(pic.colors).toString('base64')}`;
    assert.equal(seen.get(sig), undefined, `${i} draws the same picture as ${seen.get(sig)}`);
    seen.set(sig, i);
    assert.deepEqual(paintItemArt(i).colors, pic.colors, `${i}: the same pixels again`);
  }
  assert.equal(seen.size, Object.keys(ITEM_ART).length);
  assert.equal(paintItemArt(1), null, 'a template with no row paints nothing');
  for (const [name] of Object.values(ITEM_ART)) assert.equal(typeof PAINTERS[name], 'function', `painter ${name}`);
});

test('the addresses: one archive a 512 indices, inside the registered block, every record within a placed flat\'s 0..511 (mutants: the record unmasked; an archive past the block)', () => {
  assert.equal(pseudoArchiveOwner(ITEM_ART_ARCHIVE)?.name, 'ITEM_ART_ARCHIVE');
  assert.equal(pseudoArchiveOwner(ITEM_ART_ARCHIVE)?.to, ITEM_ART_ARCHIVE + ITEM_ART_SPAN - 1);
  assert.deepEqual(itemArtAddress(610), { archive: ITEM_ART_ARCHIVE + 1, record: 98 });
  assert.deepEqual(itemArtAddress(1931), { archive: ITEM_ART_ARCHIVE + 3, record: 395 });
  const used = new Set();
  for (const key of Object.keys(ITEM_ART)) {
    const { archive, record } = itemArtAddress(Number(key));
    assert.ok(archive >= ITEM_ART_ARCHIVE && archive < ITEM_ART_ARCHIVE + ITEM_ART_SPAN, `${key}: in the block`);
    assert.ok(record >= 0 && record <= DECOR_RECORD_MAX, `${key}: a flat's record`);
    assert.equal(used.has(`${archive}_${record}`), false, `${key}: its own address`);
    used.add(`${archive}_${record}`);
  }
});

test('a template\'s row points at its picture and drops the dye that told borrowed pictures apart; the pack draws it undyed; an item\'s own picture still wins (mutants: the dye kept; the item\'s own fields read second)', () => {
  for (const i of [610, 627, 692, 1903, 600]) {
    const t = templateByIndex(i);
    const { archive, record } = itemArtAddress(i);
    assert.deepEqual([t.worldTextureArchive, t.worldTextureRecord, t.worldTexArchive, t.worldTexRecord], [archive, record, archive, record], `${i} ${t.name}`);
    assert.equal(Number.isFinite(t.iconDye), false, `${i}: no dye`);
    assert.equal(Boolean(t.kitDye), false, `${i}: no kit dye`);
    const item = { templateIndex: i, group: 'UselessItems2', kitMetal: 7 };
    const img = inventoryItemImage(item);
    assert.deepEqual([img.archive, img.record, img.dye], [archive, record, itemDyeColor(item)], `${i}: the pack's picture, its own dye`);
    assert.notEqual(img.dye, DYE_COLORS.Ebony, `${i}: no metal's dye laid on it`);
  }
  const stale = inventoryItemImage({ templateIndex: 535, group: 'UselessItems2', worldTextureArchive: 535, worldTextureRecord: 0 });
  assert.deepEqual([stale.archive, stale.record], [535, 0], 'a spoiled food keeps its own picture');
  registerCustomTemplates([{ index: 99990, name: 'Probe', baseWeight: 1, worldTextureArchive: 254, worldTextureRecord: 3 }]);
  assert.deepEqual([templateByIndex(99990).worldTextureArchive, templateByIndex(99990).worldTextureRecord], [254, 3], 'a row with no picture of its own keeps the one it names');
});

test('a placed piece\'s flat is the new item\'s own picture (decorItemFlat)', () => {
  const { archive, record } = itemArtAddress(1700);
  assert.deepEqual(decorItemFlat({ templateIndex: 1700 }), [archive, record]);
});

test('the texture door answers each picture, painted when first asked, at its size (mutants: the stand-in at the wrong record; the install registering twice)', async () => {
  _resetItemArt();
  const seen = [];
  assert.equal(registerItemArt((entries) => (seen.push(...entries), entries.length)), Object.keys(ITEM_ART).length);
  assert.equal(registerItemArt(() => 99), 0, 'once');
  const e = seen.find((x) => x.fileName === 'item-art-659');
  assert.deepEqual([e.archive, e.record, e.frame, e.standIn], [itemArtAddress(659).archive, itemArtAddress(659).record, 0, true]);
  setTextureDeriveContext({});
  try {
    for (const i of [530, 659, 1342, 1931]) {
      const { archive, record } = itemArtAddress(i);
      const got = await preloadTextureRecord(archive, record);
      const pic = paintItemArt(i);
      assert.ok(got, `${i}: answered`);
      assert.deepEqual([got.width, got.height], [pic.width, pic.height], `${i}: its own size`);
    }
  } finally {
    setTextureDeriveContext(null);
  }
});

test('the paint engine: a layer lit on its top-left rim, dark on its lower right; an outline round what it holds; cut to it; every texel a ramp step or the outline', () => {
  const k = canvas(16, 16);
  k.fill(rect(4, 4, 12, 12), ITEM_RAMPS.iron, 0.5);
  k.fill(ellipse(8, 8, 2, 2), ITEM_RAMPS.ruby, 0.5, { seam: true });
  const pic = k.picture();
  assert.deepEqual([pic.width, pic.height], [10, 10], 'cut to the block and its outline');
  const at = (x, y) => [...pic.colors.subarray((y * pic.width + x) * 4, (y * pic.width + x) * 4 + 4)];
  assert.deepEqual(at(0, 5), [...OUTLINE, 255], 'the outline');
  assert.deepEqual(at(0, 0), [0, 0, 0, 0], 'a corner clear');
  const lum = (c) => c[0] + c[1] + c[2];
  assert.ok(lum(at(1, 5)) > lum(at(8, 5)), 'the left rim lit, the right shaded');
  const palette = new Set([...Object.values(ITEM_RAMPS).flat(), OUTLINE].map((c) => c.join()));
  for (let o = 0; o < pic.colors.length; o += 4)
    if (pic.colors[o + 3]) assert.ok(palette.has([...pic.colors.subarray(o, o + 3)].join()), 'a ramp step');
});
