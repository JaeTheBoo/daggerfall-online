// WINDFALL's SOUNDS AND PICTURES. Windfall 1.0.0 (demifiend000) keeps its
// names, rates, frame counts and sizes; the clips are public-domain recordings (systems/windfall/windfallClips.js, read
// in test/audio/recordedclips.test.js) and the pictures our painter's (systems/windfall/windfallPictures.js), each from
// a seed. vendor/windfall left the tree.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { paintWindfallPicture, WINDFALL_PICTURE_SIZE, WINDFALL_SHEET } from '../../src/systems/windfall/windfallPictures.js';
import { WINDFALL_CLIP_TABLE, WINDFALL_CLIPS, windfallAudio, windfallClipKey } from '../../src/systems/windfallEffects.js';
import { WINDFALL_PICTURES } from '../../src/render/windfallParticles.js';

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

test('OWN-WORK4 the pictures are ours: the three the particles wear, under their names and at their sizes - two 64 x 64 sheets of 8 x 8 leaves and a 16 x 16 flake - every pixel whole or empty, the same every time; a leaf in every tile, the same shapes on both sheets, green in spring and summer, red and gold in the fall; the flake round its centre (mutants: a sheet\'s colours swapped; the leaf\'s shape by the sheet; a tile left empty)', () => {
  assert.deepEqual(WINDFALL_PICTURE_SIZE, { spring_summer_leaves: 64, fall_leaves: 64, snowflake: 16 });
  assert.deepEqual(WINDFALL_SHEET, { tiles: 8, tile: 8 });
  for (const name of Object.values(WINDFALL_PICTURES)) {
    const p = paintWindfallPicture(name);
    assert.deepEqual([p.width, p.height, p.data.length], [WINDFALL_PICTURE_SIZE[name], WINDFALL_PICTURE_SIZE[name], WINDFALL_PICTURE_SIZE[name] ** 2 * 4], name);
    for (let i = 3; i < p.data.length; i += 4) assert.ok(p.data[i] === 0 || p.data[i] === 255, `${name}: whole or empty`);
    assert.deepEqual(paintWindfallPicture(name), p, `${name}: the same every time`);
  }
  assert.equal(paintWindfallPicture('no_such_picture'), null);
  const spring = paintWindfallPicture('spring_summer_leaves'), fall = paintWindfallPicture('fall_leaves');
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
    assert.ok(count >= 8 && count <= 40, `tile ${tile}: one leaf of ${count} pixels`);
  }
  assert.ok(green === opaque && warm === opaque, `spring green ${green}/${opaque}, fall red and gold ${warm}/${opaque}`);
  const flake = paintWindfallPicture('snowflake');
  const alpha = (row, col) => flake.data[(row * 16 + col) * 4 + 3];
  let filled = 0;
  for (let row = 0; row < 16; row++) for (let col = 0; col < 16; col++) {
    if (alpha(row, col)) filled++;
    assert.equal(alpha(row, col), alpha(15 - row, 15 - col), 'the flake turned half round is itself');
  }
  assert.ok(alpha(8, 8) === 255 && alpha(0, 0) === 0 && filled > 40 && filled < 140, `a flake of ${filled} pixels`);
});
