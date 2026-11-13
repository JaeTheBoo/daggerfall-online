// THE CART'S HORSE (src/systems/horse/horseArt.js): the sprite forge's Courser in its saddle, unridden
// (tools/sprite-forge/carthorse.py), on Horse Cart and Cargo's 45 names, sizes, views and frames. These pins hold the
// names, every render in the tree (its size, its hard edge, its ground, its tack), the door that fetches one by its
// name and snaps it with no grain, and the dye that spares its tack.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';

import {
  HORSE_ART_FILES, HORSE_ART_WIDTH, HORSE_ART_STILL_HEIGHT, HORSE_ART_WALK_HEIGHT, HORSE_ART_GROUND_GAP,
  HORSE_ART_FOLDER, HORSE_TACK_CHUNK, horseArtOf, horseArtPath, tackOf, ownHorsePicture, horseColor32, horseDyeOptions,
} from '../../../src/systems/horse/horseArt.js';
import { recolorHorse, horseLookCode, isCoatPixel } from '../../../src/systems/horse/horseCoats.js';
import { setDfLookPalette, dfLook, DF_GRAIN } from '../../../src/world/dfLook.js';
import { horsePictures, treeBytes } from '../../../tools/lib/horsePictures.mjs';
import { readPng } from '../../../tools/pngIO.mjs';

const rd = (p) => readFileSync(new URL(`../../../${p}`, import.meta.url), 'utf8');
const heightOf = (file) => (horseArtOf(file).still ? HORSE_ART_STILL_HEIGHT : HORSE_ART_WALK_HEIGHT);
const drawnRows = (pic) => {
  const rows = [];
  for (let y = 0; y < pic.height; y++) for (let x = 0; x < pic.width; x++) if (pic.data[(y * pic.width + x) * 4 + 3]) { rows.push(y); break; }
  return rows;
};
/** A PNG's bytes with one chunk of `type` before its image data. */
function withChunk(type, body) {
  const out = Buffer.alloc(8 + 12 + body.length + 12);
  Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]).copy(out, 0);
  out.writeUInt32BE(body.length, 8);
  out.write(type, 12, 'latin1');
  Buffer.from(body).copy(out, 16);
  out.writeUInt32BE(0, 16 + body.length + 4);
  out.write('IEND', 16 + body.length + 8, 'latin1');
  return new Uint8Array(out);
}

test('the names are the mod\'s: five standing views and a five-view, eight-frame walk, at its sizes, under the forge\'s folder', () => {
  assert.equal(HORSE_ART_FILES.length, 45);
  assert.deepEqual(HORSE_ART_FILES.slice(0, 6), ['horse1.png', 'horse2.png', 'horse3.png', 'horse4.png', 'horse5.png', 'Walk.0-1.png']);
  assert.equal(HORSE_ART_FILES.at(-1), 'Walk.4-8.png');
  assert.deepEqual(horseArtOf('horse1.png'), { view: 0, frame: 0, still: true });
  assert.deepEqual(horseArtOf('horse5.png'), { view: 4, frame: 0, still: true });
  assert.deepEqual(horseArtOf('Walk.2-1.png'), { view: 2, frame: 0, still: false });
  assert.deepEqual(horseArtOf('Walk.4-8.png'), { view: 4, frame: 7, still: false });
  for (const bad of ['horse0.png', 'horse6.png', 'Walk.5-1.png', 'Walk.0-9.png', 'Walk.0-0.png', 'saddle.png']) assert.equal(horseArtOf(bad), null, bad);
  assert.deepEqual([HORSE_ART_WIDTH, HORSE_ART_STILL_HEIGHT, HORSE_ART_WALK_HEIGHT], [121, 94, 95], 'horse1..5 are 121x94, the walk 121x95');
  assert.equal(horseArtPath('Walk.2-4.png'), 'forge/horse/Walk.2-4.png');
  assert.equal(HORSE_ART_FOLDER, 'forge/horse');
});

test('every render is in the tree: a hard-edged PNG at its name\'s size, a horse drawn, its tack on drawn pixels, and the picture\'s middle column the horse\'s middle', async () => {
  for (const file of HORSE_ART_FILES) {
    const bytes = await treeBytes(horseArtPath(file));
    const pic = readPng(bytes);
    assert.deepEqual([pic.width, pic.height], [121, heightOf(file)], file);
    let drawn = 0, left = 0, right = 0, black = 0, light = 0;
    for (let i = 0; i < pic.width * pic.height; i++) {
      const a = pic.data[i * 4 + 3];
      assert.ok(a === 0 || a === 255, `${file}: a hard edge (${a})`);
      if (!a) continue;
      drawn++;
      const sum = pic.data[i * 4] + pic.data[i * 4 + 1] + pic.data[i * 4 + 2];
      light += sum / 3;
      if (sum < 20) black++;
      if (i % pic.width < 60) left++; else if (i % pic.width > 60) right++;
    }
    assert.ok(drawn > 1000, `${file}: a horse is drawn (${drawn} pixels)`);
    // a frame rendered while another wrote the scene came out dark all over, or with its blanket black
    assert.ok(black <= 12, `${file}: no black blot (${black} pixels)`);
    assert.ok(light / drawn > 52, `${file}: lit as its neighbours are (${(light / drawn).toFixed(1)})`);
    assert.ok(left > drawn * 0.25 && right > drawn * 0.25, `${file}: it stands on the middle column (${left} left, ${right} right)`);
    const tack = tackOf(bytes, pic.width * pic.height);
    assert.ok(tack, `${file}: it carries its tack`);
    let worn = 0;
    for (let i = 0; i < tack.length; i++) if (tack[i]) { worn++; assert.equal(pic.data[i * 4 + 3], 255, `${file}: tack at ${i} is drawn`); }
    assert.ok(worn > 150 && worn < drawn * 0.4, `${file}: its saddle, blanket, bags and bridle (${worn} pixels)`);
  }
});

test('the ground: in every view the lowest hoof of its frames stands HORSE_ART_GROUND_GAP rows over the picture\'s foot, and no frame reaches into the gap', async () => {
  assert.equal(HORSE_ART_GROUND_GAP, 2);
  for (let view = 0; view < 5; view++) {
    const files = HORSE_ART_FILES.filter((f) => horseArtOf(f).view === view);
    const lows = [];
    for (const file of files) {
      const pic = readPng(await treeBytes(horseArtPath(file)));
      const low = Math.max(...drawnRows(pic)) + 1 + HORSE_ART_GROUND_GAP - pic.height;   // 0 on the ground line
      assert.ok(low <= 0, `${file}: a hoof in the gap`);
      lows.push(low);
    }
    assert.equal(Math.max(...lows), 0, `view ${view}: a hoof on the ground line`);
  }
});

test('the door: a picture fetched by its studio path, decoded, at its size, with its tack; an unknown name or a wrong size rejects; nothing of the player\'s data is read', async () => {
  const asked = [];
  const fetchBytes = async (path) => { asked.push(path); return treeBytes(path); };
  const pic = await ownHorsePicture('Walk.2-4.png', { fetchBytes, decode: readPng });
  assert.deepEqual(asked, ['forge/horse/Walk.2-4.png']);
  assert.deepEqual([pic.width, pic.height], [121, 95]);
  const raw = readPng(await treeBytes('forge/horse/Walk.2-4.png'));
  assert.deepEqual([...pic.data], [...raw.data], 'no palette laid on: the render as it stands');
  assert.deepEqual([...pic.spare], [...tackOf(await treeBytes('forge/horse/Walk.2-4.png'), 121 * 95)]);
  assert.deepEqual(await horsePictures().picture('Walk.2-4.png'), pic, 'the tools read the same');
  await assert.rejects(ownHorsePicture('saddle.png', { fetchBytes, decode: readPng }), /no horse picture/);
  await assert.rejects(ownHorsePicture('horse1.png', { fetchBytes: async () => treeBytes('forge/horse/Walk.0-1.png'), decode: readPng }), /121x95, not 121x94/);
  const src = rd('src/systems/horse/horseArt.js');
  assert.doesNotMatch(src, /classicArt|TEXTURE\.495|ART_PAL|eotbRiderMasks|ownPainter/, 'no ARENA2 read, no painting');
});

test('the door snaps a render to the player\'s palette with no grain, as every forge render is', async () => {
  const grey = { getRed: (i) => i, getGreen: (i) => i, getBlue: (i) => i };   // a palette of greys
  setDfLookPalette(grey);
  try {
    const raw = readPng(await treeBytes('forge/horse/horse3.png'));
    const pic = await ownHorsePicture('horse3.png', { fetchBytes: treeBytes, decode: readPng });
    const snapped = dfLook({ width: raw.width, height: raw.height, data: new Uint8Array(raw.data) }, 0, 0).data;
    assert.deepEqual([...pic.data], [...snapped], 'snapped alone');
    const grained = dfLook({ width: raw.width, height: raw.height, data: new Uint8Array(raw.data) }, 0, DF_GRAIN).data;
    assert.notDeepEqual([...pic.data], [...grained], 'never grained');
    for (let i = 0; i < pic.data.length; i += 4) if (pic.data[i + 3]) assert.ok(pic.data[i] === pic.data[i + 1] && pic.data[i + 1] === pic.data[i + 2], 'in the palette');
  } finally {
    setDfLookPalette(null);
  }
});

test('the tack\'s chunk: runs of pixels, alternately not the tack\'s and the tack\'s, each a varint; none where the bytes carry no chunk', () => {
  assert.equal(HORSE_TACK_CHUNK, 'taCk');
  // 3 not, 200 tack (two bytes: 0xc8 0x01), 5 not, 2 tack
  const mask = tackOf(withChunk('taCk', [3, 0xc8, 0x01, 5, 2]), 220);
  const want = new Uint8Array(220);
  want.fill(1, 3, 203);
  want.fill(1, 208, 210);
  assert.deepEqual([...mask], [...want]);
  assert.equal(tackOf(withChunk('tEXt', [1, 2, 3]), 10), null);
});

test('the world\'s rows: a picture turned bottom first, its tack turned with it', () => {
  const pic = { width: 2, height: 3, data: new Uint8Array(24).map((_, i) => i), spare: new Uint8Array([1, 0, 0, 0, 0, 1]) };
  const c = horseColor32(pic);
  assert.deepEqual([...c.colors.subarray(0, 8)], [16, 17, 18, 19, 20, 21, 22, 23], 'the bottom row first');
  assert.deepEqual([...c.spare], [0, 1, 0, 0, 1, 0]);
  assert.equal(horseColor32({ ...pic, spare: null }).spare, null);
});

test('the dye moves the hide and spares the tack: a grey coat greys the flank, every pixel of the saddle, blanket, bags and bridle kept', async () => {
  const raw = await horsePictures().picture('horse3.png');
  const img = { width: raw.width, height: raw.height, colors: new Uint8Array(raw.data) };
  assert.deepEqual(horseDyeOptions(raw, 2, false), { bottomFirst: false, view: 2, tack: false, spare: raw.spare });
  const grey = recolorHorse(img, horseLookCode({ coat: 3, pattern: 0, legs: 0, seed: 7 }), horseDyeOptions(raw, 2, false)).colors;
  let hide = 0, greyed = 0, tack = 0, kept = 0;
  for (let i = 0; i < raw.width * raw.height; i++) {
    const o = i * 4;
    if (!raw.data[o + 3]) continue;
    const same = grey[o] === raw.data[o] && grey[o + 1] === raw.data[o + 1] && grey[o + 2] === raw.data[o + 2];
    if (raw.spare[i]) { tack++; if (same) kept++; continue; }
    if (!isCoatPixel(raw.data[o], raw.data[o + 1], raw.data[o + 2], false)) continue;
    hide++;
    if (Math.max(grey[o], grey[o + 1], grey[o + 2]) - Math.min(grey[o], grey[o + 1], grey[o + 2]) <= 12) greyed++;
  }
  assert.ok(tack > 300 && kept === tack, `the tack kept (${kept}/${tack})`);
  assert.ok(hide > 1500 && greyed / hide > 0.95, `the hide greyed (${greyed}/${hide})`);
});

test('all 45 renders, and their print: a change to the forge\'s horse is a change here', async () => {
  const hash = createHash('sha256');
  for (const file of HORSE_ART_FILES) hash.update(`${file}:`).update(await treeBytes(horseArtPath(file)));
  assert.equal(hash.digest('hex').slice(0, 16), PRINT, 'python -I tools/sprite-forge/carthorse.py --out public/art/studio/forge/horse');
});
const PRINT = '43b77262d9766d61';
