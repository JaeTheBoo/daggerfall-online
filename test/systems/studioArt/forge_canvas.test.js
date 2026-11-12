// @ts-check
// THE FORGE'S CANVAS (forgeLayers.js recordCanvas, tools/forgeCanvas.mjs). A class record's canvas is Daggerfall's,
// grown so no layer the forge draws is cut: evenly at the sides, so its middle stays Daggerfall's, and over the head,
// the feet on its bottom. The picture says how much bigger than its record it is (`quad`); the texture door carries
// that to the upload, and the renderer draws the billboard that much bigger. The capsule, the anchor and every bound
// keep the record's own size (rmbFlats.js mobileBillboardSize is untouched).
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import LOOKS from '../../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import { recordCanvas, composeRecord, composeFrame, solesOf, groundLift, recordLift, PART } from '../../../src/systems/studioArt/forgeLayers.js';
import { measureGrowth, recordAnims, withGrow } from '../../../tools/forgeCanvas.mjs';
import {
  addVendorTextures, clearVendorTextures, preloadTextureRecord, decodedTexture, setTextureDeriveContext,
} from '../../../src/systems/textureReplacement.js';
import { Renderer } from '../../../src/render/renderer.js';
import { readPng } from '../../../tools/pngIO.mjs';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const STUDIO = join(root, 'public/art/studio');
const studioStrip = (/** @type {string} */ path) => {
  const file = join(STUDIO, path);
  return existsSync(file) ? readPng(readFileSync(file)) : null;
};

/** A strip one frame wide, its front view holding the opaque pixels named. */
const stripWith = (/** @type {number[][]} */ pixels, cw = 10, ch = 8) => {
  const data = new Uint8Array(cw * ch * 5 * 4);
  for (const [x, y] of pixels) data[(y * cw + x) * 4 + 3] = 255;
  return { width: cw, height: ch * 5, data };
};

test('FC1: the growth is how far any layer reaches past a record\'s canvas, at the side and over the head; an axe\'s swing holds the sword\'s too', () => {
  const anim = { frames: 1, cell: [10, 8], root: [5, 7] };
  const looks = {
    bodies: { male: { anims: { idle: anim, attack_axe: anim, attack_sword: anim },
      layers: { body: ['idle', 'attack_axe'], axe: ['idle', 'attack_axe'], sword: ['attack_sword'] } } },
    looks: { 488: { body: 'male', weapon: 'axe', records: [
      { anim: 'idle', view: 0, frames: 1, canvas: [6, 6], place: [3, 5] },
      { anim: 'attack_axe', view: 0, frames: 1, canvas: [6, 6], place: [3, 5] }] } },
  };
  // the canvas lies over the cell's x 2..7, y 2..7
  const strips = {
    'forge/layers/male/body_idle.png': stripWith([[4, 6]]), 'forge/layers/male/body_attack_axe.png': stripWith([[4, 6]]),
    'forge/layers/male/axe_idle.png': stripWith([[0, 3]]),   // two past the left
    'forge/layers/male/axe_attack_axe.png': stripWith([[3, 3]]),
    'forge/layers/male/sword_attack_sword.png': stripWith([[5, 0]]),   // two over the head
  };
  const { grow } = measureGrowth(looks, (path) => strips[/** @type {keyof typeof strips} */ (path)] ?? null);
  assert.deepEqual(grow, { 488: [[2, 0], [0, 2]] });
  assert.deepEqual(recordAnims(looks.looks[488], looks.looks[488].records[1]), ['attack_axe', 'attack_sword']);
  assert.deepEqual(recordAnims({ weapon: 'sword' }, { anim: 'attack_sword' }), ['attack_axe', 'attack_sword'], 'an axe swung in a sword\'s records');
  assert.deepEqual(recordAnims({ weapon: 'staff' }, { anim: 'attack_staff' }), ['attack_staff']);
});

test('FC2: a record\'s forge canvas grows evenly at the sides and over the head - its middle and its feet where Daggerfall\'s are - and its picture says how much bigger it is', () => {
  const looks = { grow: { 488: [[2, 3], [0, 0]] }, looks: { 488: { records: [{ canvas: [6, 6], place: [3, 5] }, { canvas: [6, 6], place: [3, 5] }] } } };
  const grown = recordCanvas(looks, 488, 0);
  assert.deepEqual(grown.canvas, [10, 9]);
  assert.deepEqual(grown.place, [5, 8]);
  assert.equal(grown.place[0] - grown.canvas[0] / 2, 3 - 6 / 2, 'the root as far from the middle');
  assert.equal(grown.canvas[1] - grown.place[1], 6 - 5, 'the root as far over the bottom');
  assert.deepEqual(grown.quad, [10 / 6, 9 / 6]);
  assert.deepEqual(recordCanvas(looks, 488, 1), { canvas: [6, 6], place: [3, 5], quad: null }, 'no growth: Daggerfall\'s own');
  assert.deepEqual(recordCanvas({ looks: looks.looks }, 488, 0).canvas, [6, 6], 'no table: Daggerfall\'s own');
});

test('FC3: the woman\'s side walk with her axe carried is whole on her forge canvas - her back foot and the axe head Daggerfall\'s canvas cut', async () => {
  const look = { body: 'female', gear: [], weapon: 'axe', dyes: {} };
  const record = 2, rec = LOOKS.looks[487].records[record];
  const opaque = (/** @type {any} */ pic) => { let n = 0; for (let i = 3; i < pic.data.length; i += 4) if (pic.data[i]) n++; return n; };
  const cut = await composeFrame(look, rec.anim, rec.view, rec.keys?.[0] ?? 0, rec.canvas, rec.place, async (p) => studioStrip(p), LOOKS);
  const whole = await composeRecord(look, 487, record, rec, rec.keys?.[0] ?? 0, async (p) => studioStrip(p), LOOKS);
  const grown = recordCanvas(LOOKS, 487, record);
  assert.deepEqual([whole.width, whole.height], grown.canvas);
  assert.deepEqual(whole.quad, grown.quad);
  assert.ok(opaque(whole) > opaque(cut) + 20, `the cut pixels drawn: ${opaque(cut)} -> ${opaque(whole)}`);
  for (let y = 0; y < whole.height; y++) {
    for (const x of [0, whole.width - 1]) assert.equal(whole.data[(y * whole.width + x) * 4 + 3], 0, `nothing on the canvas's edge (${x}, ${y})`);
  }
});

test('FC4: the texture door carries a built picture\'s quad to the picture it hands the upload', async () => {
  clearVendorTextures();
  setTextureDeriveContext({ classicRgba: async () => null });
  const archive = 70990;
  addVendorTextures([{ archive, record: 3, frame: 1, studio: true, standIn: true, fileName: 'test:quad',
    build: async () => ({ width: 2, height: 2, data: new Uint8Array(16).fill(255), quad: [1.5, 1.25] }) }]);
  await preloadTextureRecord(archive, 3, 1);
  assert.deepEqual(decodedTexture(archive, 3, 1)?.quad, [1.5, 1.25]);
  clearVendorTextures();
});

/** A renderer on a GL that answers everything (the audit39/glstate Proxy precedent). */
function stubRenderer() {
  const gl = new Proxy({}, {
    get: (o, k) => {
      if (k === 'getProgramParameter' || k === 'getShaderParameter') return () => true;
      if (k === 'getUniformLocation' || k === 'getAttribLocation') return () => ({});
      if (typeof k === 'string' && k.startsWith('create')) return () => ({});
      if (k === 'drawingBufferWidth' || k === 'drawingBufferHeight') return 320;
      if (typeof k === 'string' && k.toUpperCase() === k) return 1;   // GL enums
      return () => {};
    },
  });
  return new Renderer(/** @type {any} */ ({ getContext: () => gl, clientWidth: 320, clientHeight: 200, width: 320, height: 200 }));
}

test('FC5: the renderer keeps an uploaded picture\'s quad on its texture, for every pass that draws it; a picture of its record\'s size has none', () => {
  const r = stubRenderer();
  const pic = (/** @type {any} */ extra) => ({ width: 2, height: 2, colors: new Uint8Array(16), ...extra });
  r.uploadTexture(487, '2#0', pic({ quad: [1.7, 1.15] }));
  r.uploadTexture(487, '3#0', pic({}));
  assert.deepEqual(r.drawnQuad('487_2#0'), [1.7, 1.15]);
  assert.equal(r.drawnQuad('487_3#0'), null);
  assert.equal(r.drawnQuad('487_9#9'), null, 'nothing uploaded: none');
  const src = readFileSync(join(root, 'src/render/renderer.js'), 'utf8'), shadows = readFileSync(join(root, 'src/render/shadowPass.js'), 'utf8');
  assert.match(src, /const grow = this\._quadArt\?\.get\(tex\);[^\n]*\n\s*const w = grow \? b\.size\.w \* grow\[0\]/, 'the main pass draws it that big');
  assert.match(shadows, /const grow = f\.quadArt\?\.get\(tex\);[^\n]*\n\s*const w = grow \? b\.size\.w \* grow\[0\]/, 'and it casts that big');
  assert.match(src, /quadArt: this\._quadArt/, 'the shadow pass is handed the table');
});

test('FC6: the index\'s growth is current with the studio\'s strips - a strip rendered past its canvas fails here until tools/forgeCanvas.mjs is run', { timeout: 600_000 }, () => {
  for (const [num, look] of Object.entries(LOOKS.looks)) {
    assert.equal(/** @type {any} */ (LOOKS).grow?.[num]?.length, look.records.length, `${num}: a growth a record`);
  }
  const { grow } = measureGrowth(LOOKS, studioStrip);
  assert.deepEqual(grow, /** @type {any} */ (LOOKS).grow, 'stale: run node tools/forgeCanvas.mjs');
});

test('FC8: a record\'s frame stands its bare body\'s soles on the canvas\'s bottom row - the feet the depth names, under a tail - and the growth is measured so moved', async () => {
  // the soles: the lowest row the depth names a foot, else the lowest opaque one
  const colour = stripWith([[4, 5], [6, 7]]), depth = { ...colour, data: new Uint8Array(colour.data.length) };
  depth.data[(5 * 10 + 4) * 4 + 2] = PART.footL;   // the foot at row 5; the tail (no part) at row 7, under it
  assert.equal(solesOf(colour, depth, 10, 8)[0], 5);
  assert.equal(solesOf(colour, null, 10, 8)[0], 7, 'no depth: the lowest opaque row');
  assert.equal(solesOf(colour, depth, 10, 8)[1], -1, 'an empty cell');
  const rec = { anim: 'walk', canvas: [6, 6], place: [3, 5] };
  assert.equal(groundLift(rec, [5, 7], 6), 1, 'a row over the bottom: moved down one');
  assert.equal(groundLift(rec, [5, 7], 8), -1, 'a row under it: up one');
  assert.equal(groundLift({ ...rec, anim: 'death' }, [5, 7], 3), 0, 'a lying frame is laid by laidOnGround');
  assert.equal(groundLift(rec, [5, 7], -1), 0);
  // the growth: a frame moved up one row needs one more row over the head
  const anim = { frames: 1, cell: [10, 8], root: [5, 7] };
  const looks = { bodies: { male: { anims: { idle: anim }, layers: { body: ['idle'], helm: ['idle'] } } },
    looks: { 488: { body: 'male', weapon: 'axe', records: [{ anim: 'idle', view: 0, frames: 1, canvas: [6, 6], place: [3, 6] }] } } };
  // the soles a row under the canvas, the helm on its top row
  const strips = { 'forge/layers/male/body_idle.png': stripWith([[4, 7]]), 'forge/layers/male/helm_idle.png': stripWith([[4, 1]]) };
  assert.deepEqual(measureGrowth(looks, (path) => strips[/** @type {keyof typeof strips} */ (path)] ?? null).grow, { 488: [[0, 1]] });
  // the forge's own records: the mage walking away and the woman's walk, every frame on the ground
  for (const [base, record] of [[486, 4], [487, 0], [399, 14]]) {
    const cls = /** @type {any} */ (LOOKS.looks)[base], at = cls.records[record];
    const bare = { body: cls.body, gear: [], weapon: 'none', dyes: {}, records: cls.records };
    for (let frame = 0; frame < at.frames; frame++) {
      const key = at.keys?.[frame] ?? frame;
      const pic = await composeRecord(bare, base, record, at, key, async (p) => studioStrip(p), LOOKS);
      let low = -1;
      for (let y = pic.height - 1; y >= 0 && low < 0; y--) for (let x = 0; x < pic.width; x++) if (pic.data[(y * pic.width + x) * 4 + 3]) { low = y; break; }
      assert.equal(low, pic.height - 1, `${base} record ${record} frame ${frame}: the soles on the bottom row`);
      assert.equal(typeof recordLift(bare, at, key, LOOKS), 'number', 'its lift is known once composed');
    }
  }
});

test('FC7: the tool sets its key in the index as the forge\'s own sorted dump lays it out, the rest of the text untouched', () => {
  const raw = '{\n "dye": [\n  "a"\n ],\n "looks": {\n  "1": 1.0\n }\n}\n';
  const once = withGrow(raw, { 1: [[2, 0]] });
  assert.equal(once, '{\n "dye": [\n  "a"\n ],\n "grow": {\n  "1": [\n   [\n    2,\n    0\n   ]\n  ]\n },\n "looks": {\n  "1": 1.0\n }\n}\n');
  assert.equal(withGrow(once, { 1: [[3, 1]] }), withGrow(raw, { 1: [[3, 1]] }), 'set again in place');
});
