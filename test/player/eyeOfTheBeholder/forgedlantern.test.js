// The forged hip lantern (tools/sprite-forge/lanternpics.py): Daggerfall's Lantern made whole and drawn from each view
// the sprite shows it in, each at five swings of its foot toward or away from the eye, on one sheet. The sprite draws
// the sheet's cell for the view it is painted from and the swing's nearest tilt, and turns it in the view plane by the
// swing's sway; the cell's ring sits on the hip's hook. Daggerfall's own picture stands in where the studio has none.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import * as L from '../../../src/player/eyeOfTheBeholder/eotbLantern.js';
import { HIP_LANTERN_HEIGHT } from '../../../src/systems/lanternSwing.js';
import { createEotbBody } from '../../../src/player/eyeOfTheBeholder/eotbBody.js';
import {
  installStudioArt, studioUrl, forgeLanternFile, _resetStudioArt, STUDIO_INDEX,
} from '../../../src/systems/studioArt/studioArt.js';
import { studioListing } from '../../../scripts/studioArtIndex.mjs';
import { readPng } from '../../../tools/pngIO.mjs';
import { pngOffset } from '../../../src/formats/pngOffset.js';

const root = new URL('../../../', import.meta.url);
const FORGE = readFileSync(new URL('tools/sprite-forge/lanternpics.py', root), 'utf8');
const SHEET_PATH = 'forge/lantern/lantern.png';
const SHEET_BYTES = new Uint8Array(readFileSync(new URL(`public/art/studio/${SHEET_PATH}`, root)));
const SHEET = readPng(SHEET_BYTES);
/** A number or tuple the forge script states, read off its source: one home for them. */
const forged = (name) => {
  const m = new RegExp(`^${name} = (.+?)\\s*(?:#.*)?$`, 'm').exec(FORGE);
  assert.ok(m, `lanternpics.py names ${name}`);
  return JSON.parse(m[1].replace(/\(/g, '[').replace(/\)/g, ']'));
};
const [CELL_W, CELL_H] = forged('CELL');
const HOOK = forged('HOOK');
const opaque = (x, y) => SHEET.data[(y * SHEET.width + x) * 4 + 3] > 0;
const pixel = (x, y) => Array.from(SHEET.data.subarray((y * SHEET.width + x) * 4, (y * SHEET.width + x) * 4 + 4));
/** Cell (row, column)'s opaque rows and columns, inside it. */
function extent(row, col) {
  let top = Infinity, foot = -1, left = Infinity, right = -1;
  for (let y = 0; y < CELL_H; y++) {
    for (let x = 0; x < CELL_W; x++) {
      if (!opaque(col * CELL_W + x, row * CELL_H + y)) continue;
      top = Math.min(top, y); foot = Math.max(foot, y); left = Math.min(left, x); right = Math.max(right, x);
    }
  }
  return { top, foot, left, right };
}

test('FL1: the game reads the sheet as the forge draws it - its views, its tilts, its density, the lantern\'s height and the ring\'s pixel', () => {
  assert.equal(forged('VIEWS'), L.LANTERN_SHEET.views);
  assert.deepEqual(forged('TILTS'), [...L.LANTERN_SHEET.tilts]);
  assert.equal(forged('PX_M'), L.LANTERN_SHEET.pxPerMetre);
  assert.equal(forged('HEIGHT'), HIP_LANTERN_HEIGHT, 'the forge makes it as tall as both bodies hang it');
  assert.deepEqual([SHEET.width, SHEET.height], [CELL_W * L.LANTERN_SHEET.tilts.length, CELL_H * L.LANTERN_SHEET.views]);
  const at = pngOffset(SHEET_BYTES);
  assert.deepEqual([at.x, at.y], [-HOOK[0], -HOOK[1]], 'its oFFs: a cell\'s corner from the ring');
  assert.equal(HOOK[0], CELL_W / 2, 'the ring in the middle of the cell\'s width');
});

test('FL2: every cell holds the whole lantern, hung from the ring - its top on the hook\'s row, clear of every edge; a swing toward or away from the eye draws it shorter; it glows and its cage is iron', () => {
  const tall = [];
  for (let row = 0; row < L.LANTERN_SHEET.views; row++) {
    const heights = [];
    for (let col = 0; col < L.LANTERN_SHEET.tilts.length; col++) {
      const e = extent(row, col);
      assert.equal(e.top, HOOK[1], `view ${row} tilt ${col}: the ring's top on the hook's row`);
      assert.ok(e.left > 0 && e.right < CELL_W - 1 && e.foot < CELL_H - 1, `view ${row} tilt ${col}: clear of the cell's edges`);
      assert.ok(e.left < HOOK[0] && e.right >= HOOK[0], `view ${row} tilt ${col}: about the ring's column`);
      heights.push(e.foot - e.top + 1);
      let glow = 0, iron = 0;
      for (let y = 0; y < CELL_H; y++) {
        for (let x = 0; x < CELL_W; x++) {
          const [r, g, b, a] = pixel(col * CELL_W + x, row * CELL_H + y);
          if (!a) continue;
          if (r > 200 && g > 120 && b < r - 40) glow++;
          if (Math.max(r, g, b) < 110 && Math.max(r, g, b) - Math.min(r, g, b) < 24) iron++;
        }
      }
      assert.ok(glow > 40 && iron > 40, `view ${row} tilt ${col}: amber panes (${glow}) in an iron cage (${iron})`);
    }
    const plumb = heights[2];
    assert.ok(Math.abs(plumb - HIP_LANTERN_HEIGHT * L.LANTERN_SHEET.pxPerMetre) <= 2, `view ${row}: hanging plumb, ${plumb} px`);
    assert.ok(heights[0] < heights[1] && heights[1] <= plumb && heights[4] < heights[3] && heights[3] <= plumb, `view ${row}: ${heights}`);
    tall.push(plumb);
  }
  assert.equal(tall.length, 5);
});

/** A sheet of 5 x 5 cells of 2 x 3 pixels, each cell's red its record, row 0 green 0 and row 2 green 2. */
function syntheticSheet(place = [-1, 0]) {
  const width = 10, height = 15, data = new Uint8Array(width * height * 4);
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const i = (y * width + x) * 4;
      data.set([Math.floor(y / 3) * 5 + Math.floor(x / 2), y % 3, 0, 255], i);
    }
  }
  return { width, height, data, place };
}

test('FL3: the sheet is cut into a record a cell - a view\'s row by a tilt\'s column - each the right way up for the billboards (row 0 its foot), with the ring\'s pixel off the sheet\'s place; a sheet of another shape is none', () => {
  const got = L.lanternSheetCells(syntheticSheet());
  assert.equal(got.cells.length, 25);
  assert.deepEqual([got.width, got.height, ...got.hook], [2, 3, 1, 0]);
  got.cells.forEach((c, record) => {
    assert.deepEqual([c.width, c.height], [2, 3]);
    assert.equal(c.colors[0], record, `record ${record}: its own cell`);
    assert.deepEqual([c.colors[1], c.colors[(2 * 2) * 4 + 1]], [2, 0], 'its first row the cell\'s foot, its last the top');
  });
  assert.equal(L.lanternSheetCells({ ...syntheticSheet(), width: 11 }), null);
  assert.equal(L.lanternSheetCells({ ...syntheticSheet(), place: undefined }), null, 'no ring: no sheet');
  assert.equal(L.lanternSheetCells(null), null);
});

function recordingRenderer() {
  return {
    uploads: [], batches: [], draws: [],
    uploadTexture(archive, rec, img) { this.uploads.push({ archive, rec, img }); },
    createBillboardBatch(archive, rec, size) { const b = { archive, record: rec, size, origin: [0, 0, 0] }; this.batches.push(b); return b; },
    destroyBillboardBatch() {},
    drawBillboards(batches, right, up) { this.draws.push({ batch: batches[0], record: batches[0].record, up: [...up], size: { ...batches[0].size }, origin: [...batches[0].origin] }); },
  };
}
const settle = (ms = 5) => new Promise((res) => setTimeout(res, ms));

test('FL4: a forged sheet goes up a record a cell under the lantern\'s key, once; its store answers the cell\'s size and ring; Daggerfall\'s picture goes up alone, hung by its top (mutant: the cells not uploaded)', async () => {
  const r = recordingRenderer();
  const art = L.createLanternArt(() => r, async () => L.lanternSheetCells(syntheticSheet()));
  assert.equal(art.ensure(), null, 'asked');
  await settle();
  assert.deepEqual(art.ensure(), { w: 2, h: 3, hook: [1, 0], forged: true });
  assert.deepEqual(r.uploads.map((u) => [u.archive, u.rec]), Array.from({ length: 25 }, (_, i) => [L.LANTERN_ART_KEY, i]));
  const r2 = recordingRenderer();
  const old = L.createLanternArt(() => r2, async () => ({ width: 18, height: 38, colors: new Uint8ClampedArray(18 * 38 * 4) }));
  old.ensure(); await settle();
  assert.deepEqual(old.ensure(), { w: 18, h: 38, hook: [9, 0], forged: false });
  assert.deepEqual(r2.uploads.map((u) => u.rec), [0]);
});

/** A sprite facing +Z at the origin, 2 m tall, the eye 2 m behind it (view 4). */
const hang = (l, art, view = 4, eye = [0, 1.5, -2]) => L.hangSpriteLantern(l, [0, 0, 0], 2, 0, 1, eye, [0, 0, 0], 0, 1, art, view);
const FORGED = { w: CELL_W, h: CELL_H, hook: HOOK, forged: true };

test('FL5: the forged picture is the view\'s row and the swing\'s nearest tilt, drawn whole - the swing toward the eye is in the picture - its ring on the hook at the sheet\'s density; Daggerfall\'s is shortened as before (mutants: the tilt\'s sign; the view ignored; the forged picture shortened)', () => {
  const l = L.createSpriteLantern();
  hang(l, FORGED, 4);
  const mpp = 1 / L.LANTERN_SHEET.pxPerMetre;
  assert.equal(l.record, 4 * 5 + 2, 'plumb, from behind: row 4, the middle tilt');
  assert.ok(Math.abs(l.h - CELL_H * mpp) < 1e-12 && Math.abs(l.w - CELL_W * mpp) < 1e-12, 'the cell at the sheet\'s density');
  const top = l.origin.map((v, i) => v + l.up[i] * l.h);
  const ring = top.map((v, i) => v - l.up[i] * HOOK[1] * mpp);
  ring.forEach((v, i) => assert.ok(Math.abs(v - l.hook[i]) < 1e-12, 'the ring\'s pixel on the hook'));
  // the eye behind (-Z): the foot swung forward (+Z) swings away from it, swung back toward it
  l.swing.fore = 0.3; hang(l, FORGED, 4);
  assert.ok(l.tilt < -14 && l.tilt > -18, `away from the eye (${l.tilt})`);
  assert.equal(l.record, 4 * 5 + 1, 'the -15 column');
  assert.ok(Math.abs(l.h - CELL_H * mpp) < 1e-12, 'drawn whole: the picture holds the swing');
  l.swing.fore = -0.6; hang(l, FORGED, 4);
  assert.equal(l.record, 4 * 5 + 4, 'toward the eye, 34 degrees: the +30 column');
  hang(l, FORGED, 2);
  assert.equal(Math.floor(l.record / 5), 2, 'the view picks the row');
  hang(l, FORGED, -1);
  assert.equal(Math.floor(l.record / 5), 0, 'an unseen view still hangs, on a row of the sheet');
  // Daggerfall's picture: its record 0, the full height a 0.3 m lantern, shortened as it swings along the line of sight
  const d = L.createSpriteLantern();
  d.swing.fore = -0.6;
  hang(d, { w: 18, h: 38 }, 4);
  assert.equal(d.record, 0);
  assert.equal(d.fullH, L.HIP_LANTERN_SPRITE.height);
  assert.ok(d.h < d.fullH - 0.01, 'shortened');
});

test('FL6: your sprite draws the forged sheet\'s cell for the view it is painted from - 0, 2 and 4 their own rows - and none from its left', async () => {
  const r = recordingRenderer();
  const b = createEotbBody({
    count: () => 3035, urlFor: (k) => `/art/${k}.png`,
    decode: async () => ({ width: 53, height: 110, colors: new Uint32Array(53 * 110) }),
    loadLantern: async () => L.lanternSheetCells(syntheticSheet()),
  });
  b.attach(r, () => ({}));
  await settle();
  b.toggle(true, false);
  const camera = (o) => {
    const a = (o * Math.PI) / 4, tc = [Math.sin(a), 0, Math.cos(a)], yaw = Math.atan2(-tc[0], -tc[2]);
    return { eye: [2 * tc[0], 1.5, 2 * tc[2]], yaw };
  };
  const state = (cam, extra = {}, motion = {}) => ({ motion: { forward: 0, standing: true, speed: 0, grounded: true, height: 1.8, ...motion }, feet: [0, 0, 0], yaw: cam.yaw, cameraPos: cam.eye, ...extra });
  const ticks = (n, s) => { for (let i = 0; i < n; i++) b.tick(1 / 60, s); };
  const behind = camera(4);
  ticks(12, state(behind, {}, { forward: 1, standing: false, speed: 5 }));
  for (let i = 0; i < 4; i++) { ticks(12, state(behind, { hipLantern: true })); b.draw(null, { eye: behind.eye, feet: [0, 0, 0], yaw: behind.yaw }); await settle(2); }
  ticks(400, state(behind, { hipLantern: true }));
  for (const o of [4, 2, 0, 6]) {
    const cam = camera(o);
    ticks(12, state(cam, { hipLantern: true }));
    const before = r.draws.length;
    b.draw(null, { eye: cam.eye, feet: [0, 0, 0], yaw: cam.yaw });
    const mine = r.draws.slice(before).filter((d) => d.batch.archive === L.LANTERN_ART_KEY);
    if (o === 6) { assert.equal(mine.length, 0, 'from the left: none'); continue; }
    assert.equal(mine.length, 1, `view ${o}: drawn`);
    assert.equal(mine[0].record, o * 5 + 2, `view ${o}: its row, hanging plumb`);
    assert.equal(b.state().lantern.record, o * 5 + 2);
  }
});

test('FL7: the studio lists the sheet by its own name, and the default art door takes it over Daggerfall\'s picture (mutant: the listing refuses it)', async () => {
  assert.deepEqual(forgeLanternFile(SHEET_PATH), { path: SHEET_PATH, key: 'lantern' });
  assert.equal(forgeLanternFile('forge/lantern/other.png'), null);
  assert.ok(studioListing(new URL('.', root).pathname).files.includes(SHEET_PATH), 'the build serves it');
  _resetStudioArt();
  try {
    const fetch = async (url) => {
      if (url === studioUrl(STUDIO_INDEX)) return new Response(JSON.stringify({ studio: 1, files: [SHEET_PATH] }), { status: 200 });
      if (url === studioUrl(SHEET_PATH)) return new Response(SHEET_BYTES, { status: 200 });
      return new Response('not here', { status: 404 });
    };
    await installStudioArt({ fetch, decode: async (bytes) => readPng(bytes) });
    const art = await L.loadLanternArt();
    assert.equal(art?.cells?.length, 25, 'the forged sheet, cut');
    assert.deepEqual([art.width, art.height, ...art.hook], [CELL_W, CELL_H, ...HOOK]);
  } finally {
    _resetStudioArt();
  }
});

test('FLN-HIP: on a forge picture the lantern hangs from the hip the forge drew, whatever the canvas grew to; elsewhere from half the quad', async () => {
  const { POSE_POINTS } = await import('../../../src/render/armoryPose.js');
  assert.equal(POSE_POINTS.indexOf('hipR'), L.FORGE_HIP_POINT, 'the right hip, at its place among the points');
  const pts = new Float32Array(POSE_POINTS.length * 4);
  pts[L.FORGE_HIP_POINT * 4 + 1] = 80;   // 80 px down a 140 px picture: 60 px over its foot
  assert.ok(Math.abs(L.forgeHipUp({ src: { pts, h: 140, mpp: 0.01 } }) - 0.6) < 1e-9);
  assert.equal(L.forgeHipUp(null), null);
  assert.equal(L.forgeHipUp({ src: { pts, h: 140, mpp: 0 } }), null, 'no size, no hip');
  const art = { forged: true, w: 20, h: 40 };
  const hung = (hipUp) => {
    const l = L.createSpriteLantern();
    L.hangSpriteLantern(l, [0, 10, 0], 1.6, 0, 1, [0, 11, -5], [0, 10, 0], 0, 1, art, 0, hipUp);
    return l.hook[1];
  };
  assert.ok(Math.abs(hung(null) - (10 + 1.6 * L.HIP_LANTERN_SPRITE.heightFraction)) < 1e-9, 'half the quad');
  assert.ok(Math.abs(hung(0.6) - 10.6) < 1e-9, 'the forge\'s hip, the quad\'s height aside');
});
