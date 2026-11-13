// WINDFALL's SOUNDS AND PICTURES. Windfall 1.0.0 (demifiend000) keeps its
// names, rates, frame counts and sizes; the clips are public-domain recordings (systems/windfall/windfallClips.js, read
// in test/audio/recordedclips.test.js) and the pictures the sprite forge's renders (tools/sprite-forge/items/particles.py),
// fetched by systems/windfall/windfallPictures.js. vendor/windfall left the tree.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import {
  loadWindfallPicture,
  windfallPicturePath,
  WINDFALL_PICTURE_SIZE,
  WINDFALL_SHEET,
} from '../../src/systems/windfall/windfallPictures.js';
import { WINDFALL_CLIP_TABLE, WINDFALL_CLIPS, windfallAudio, windfallClipKey } from '../../src/systems/windfallEffects.js';
import { WINDFALL_PICTURES } from '../../src/render/windfallParticles.js';
import { setDfLookPalette } from '../../src/world/dfLook.js';
import { readPng } from '../../tools/pngIO.mjs';

const STUDIO = new URL('../../public/art/studio/', import.meta.url).pathname;
/** The renders as the tree serves them, and the paths asked for. */
const asked = [];
const fetchBytes = async (path) => {
  asked.push(path);
  return new Uint8Array(readFileSync(join(STUDIO, path)));
};
const decode = (bytes) => {
  const { width, height, data } = readPng(bytes);
  return { width, height, data: new Uint8Array(data) };
};
const load = (name) => loadWindfallPicture(name, { fetchBytes, decode });

test('OWN-WORK4 the retired directory: no file of the mod stands in the tree', () => {
  assert.equal(existsSync(new URL('../../vendor/windfall', import.meta.url)), false);
});

test('OWN-WORK4 the clips\' one load: each clip made once and registered under its key at its row\'s rate; a host built again over the same engine makes none twice; an engine that takes none (no context) stops the load at the first; one with no door for made sounds makes none (mutants: the held set ignored; the stop on a refusal dropped)', async () => {
  const sources = () => ({ volume: 1, pitch: 1, isPlaying: false, playOneShot: () => {}, stop() {}, dispose() {} });
  const taken = new Map();
  const engine = { source: sources, registerSamples(key, samples, rate) { taken.set(key, { n: samples.length, rate }); return true; } };
  let made = 0;
  const make = async (c) => { made++; return new Float32Array(c.samples > 50000 ? 3 : 2); };
  const first = windfallAudio(engine, { make });
  const loading = first.load();
  assert.equal(first.load(), loading, 'one load');
  await loading;
  assert.equal(made, 27);
  assert.deepEqual([...taken.keys()], WINDFALL_CLIP_TABLE.map((c) => windfallClipKey(c.name)));
  assert.deepEqual(taken.get('windfall:open_wind_02_ultrasoft'), { n: 3, rate: 44100 });
  assert.deepEqual(taken.get('windfall:leaf_ruffle_01'), { n: 2, rate: 22050 });
  await windfallAudio(engine, { make }).load();
  assert.equal(made, 27, 'a host built again makes none twice');
  let refused = 0;
  const cold = { source: sources, registerSamples() { refused++; return false; } };
  let coldMade = 0;
  await windfallAudio(cold, { make: async () => { coldMade++; return new Float32Array(1); } }).load();
  assert.deepEqual([coldMade, refused], [1, 1], 'an engine with no context: the first refused, the rest not made');
  let none = 0;
  await windfallAudio({ source: sources }, { make: async () => { none++; return new Float32Array(1); } }).load();
  assert.equal(none, 0);
  assert.deepEqual(Object.values(WINDFALL_CLIPS).flat().length, 27);
});

test('the pictures are the forge\'s renders: the three the particles wear, under their names and at their sizes - two 64 x 64 sheets of 8 x 8 leaves and a 16 x 16 flake - each its own file, every pixel whole or empty; a leaf in every tile, the same shapes on both sheets, green in spring and summer, red and gold in the fall; the flake round its centre (mutant: the path)', async () => {
  assert.deepEqual(WINDFALL_PICTURE_SIZE, { spring_summer_leaves: 64, fall_leaves: 64, snowflake: 16 });
  assert.deepEqual(WINDFALL_SHEET, { tiles: 8, tile: 8 });
  for (const name of Object.values(WINDFALL_PICTURES)) {
    asked.length = 0;
    const p = await load(name);
    assert.deepEqual(asked, [`forge/particles/${name}.png`], `${name}: its own render fetched`);
    assert.equal(windfallPicturePath(name), asked[0]);
    assert.deepEqual([p.width, p.height], [WINDFALL_PICTURE_SIZE[name], WINDFALL_PICTURE_SIZE[name]], name);
    for (let i = 3; i < p.data.length; i += 4) assert.ok(p.data[i] === 0 || p.data[i] === 255, `${name}: whole or empty`);
  }
  assert.equal(await load('no_such_picture'), null);
  assert.equal(windfallPicturePath('toString'), null, 'a name the mod has none of');
  const spring = await load('spring_summer_leaves'), fall = await load('fall_leaves');
  let green = 0, warm = 0, opaque = 0;
  for (let tile = 0; tile < 64; tile++) {
    let count = 0;
    for (let row = 0; row < 8; row++) for (let col = 0; col < 8; col++) {
      const at = (((tile >> 3) * 8 + row) * 64 + (tile % 8) * 8 + col) * 4;
      assert.equal(spring.data[at + 3], fall.data[at + 3], 'one shape on both sheets');
      if (spring.data[at + 3] !== 255) continue;
      count++; opaque++;
      if (spring.data[at + 1] > spring.data[at] && spring.data[at + 1] > spring.data[at + 2]) green++;
      if (fall.data[at] > fall.data[at + 1] && fall.data[at] > fall.data[at + 2]) warm++;
    }
    assert.ok(count >= 10 && count <= 56, `tile ${tile}: one leaf of ${count} pixels`);
  }
  assert.ok(green === opaque && warm === opaque, `spring green ${green}/${opaque}, fall red and gold ${warm}/${opaque}`);
  assert.notDeepEqual(spring.data, fall.data, 'the colours turn');
  const flake = await load('snowflake');
  const alpha = (row, col) => flake.data[(row * 16 + col) * 4 + 3];
  let filled = 0, turned = 0;
  for (let row = 0; row < 16; row++) for (let col = 0; col < 16; col++) {
    if (!alpha(row, col)) continue;
    filled++;
    if (alpha(15 - row, 15 - col)) turned++;
  }
  assert.ok(turned >= filled * 0.9, `the flake turned half round is itself (${turned}/${filled})`);
  assert.ok(alpha(8, 8) === 255 && alpha(0, 0) === 0 && filled > 40 && filled < 140, `a flake of ${filled} pixels`);
});

test('the renders wear the player\'s palette as they load, with no grain: every drawn texel a palette colour, every clear one left clear (mutant: the look dropped)', async () => {
  const rgb = [[255, 0, 255]];
  for (let k = 0; k < 255; k++) rgb.push([(k * 37) % 256, (k * 91) % 256, (k * 53) % 256]);
  setDfLookPalette({ getRed: (i) => rgb[i][0], getGreen: (i) => rgb[i][1], getBlue: (i) => rgb[i][2] });
  try {
    const colours = new Set(rgb.slice(1).map((c) => c.join()));
    for (const name of Object.values(WINDFALL_PICTURES)) {
      const raw = decode(readFileSync(join(STUDIO, windfallPicturePath(name))));
      const p = await load(name);
      const snapped = new Map();   // with no grain, one colour drawn snaps to one colour wherever it stands
      for (let i = 0; i < p.data.length; i += 4) {
        assert.equal(p.data[i + 3], raw.data[i + 3], `${name}: its cut kept`);
        if (!p.data[i + 3]) continue;
        const out = [p.data[i], p.data[i + 1], p.data[i + 2]].join();
        assert.ok(colours.has(out), `${name}: a palette colour`);
        const from = [raw.data[i], raw.data[i + 1], raw.data[i + 2]].join();
        assert.equal(snapped.get(from) ?? out, out, `${name}: ${from} snapped alike everywhere`);
        snapped.set(from, out);
      }
    }
  } finally {
    setDfLookPalette(null);
  }
});
