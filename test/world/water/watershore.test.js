// A SHORE IS A LINE, NOT A TILE'S EDGE (world/water/waterLevel.js shoreMap, render/waterSurface.js, render/groundEdgeGlsl.js
// shoreGlsl). The sea Deep Waters carved is the terrain's sheet's open sea, so a coast has one water and one edge; the
// cut field is smoothed and a bank's rise fades the water short of the ground's triangles, so that edge - and the silt
// and a shore's two kinds under it - is a curve. Mutants: tools/mutants/watershore.json.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { waterVotes, shoreMap, fanCut, seaLevelAt, SEA_LEVEL_Y, SHORE_SIGMA, SHORE_HOLD, OPEN_SIGMA, RISE_SIGMA, RISE_MAX, NO_BED_DEPTH, COAST_EDGE, COAST_RAMP, COAST_NEAR } from '../../../src/world/water/waterLevel.js';
import { waterBedOf, flatGrid } from '../../../src/world/water/waterBed.js';
import { streamLevelAt } from '../../../src/world/water/streamLevels.js';
import { inBay } from '../../../src/world/tamriel/tamrielFrame.js';
import { WATER_DRAW_MASK_TABLE, packWaterMask } from '../../../src/world/water/waterCorners.js';
import { CLIP_SENTINEL, convertTile } from '../../../src/world/terrain/terrainSurface.js';
import { BlocksFile } from '../../../src/formats/blocksFile.js';
import { DW_OCEAN_LOCAL_Y } from '../../../src/world/deepWater/deepWatersPixel.js';
import { WATER_SURFACE_VS, waterSurfaceFs, WATER_SHORE_UNIT, OPEN_PATH, WATER_LIFT, RISE_FADE, SHORE_SOFTNESS, WATER_ABSORB, SHORE_MEET, FOAM_DEPTH, swellAmplitude } from '../../../src/render/waterSurface.js';
import { shoreGlsl, groundWanderGlsl, groundKindsGlsl, groundEdgeGlsl } from '../../../src/render/groundEdgeGlsl.js';
import { WATER_BED_GLSL } from '../../../src/render/waterBedGlsl.js';
import { EDGE_NOISE_GLSL, roadEdgeGlsl } from '../../../src/render/roadEdgeGlsl.js';
import { EL_TERRAIN_FS } from '../../../src/render/enhancedLighting.js';
import { groundEdgeWander, GROUND_EDGE, groundKindsOf, coastCutAt, COAST_CUT } from '../../../src/world/terrain/groundEdge.js';
import { Renderer } from '../../../src/render/renderer.js';
import { glslFunctions } from '../../glsl.mjs';
import { hostText } from '../../hostText.mjs';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const read = (p) => readFileSync(join(ROOT, p), 'utf8');
const DRY = 2 << 2;
/** The draw's byte for a tile whose water corners are `bits` (bit 0 (0,0), 1 (1,0), 2 (0,1), 3 (1,1)). */
const BYTE = new Map();
for (let b = 0; b < 256; b++) if (!BYTE.has(WATER_DRAW_MASK_TABLE[b]) && [0, 5, 6, 7, 48, 2].includes(b >> 2)) BYTE.set(WATER_DRAW_MASK_TABLE[b], b);
/** A T x T map marched from a corner's water (a coast the kernel lays), or whole tiles. */
const marched = (T, wet) => { const b = new Uint8Array(T * T); for (let z = 0; z < T; z++) for (let x = 0; x < T; x++) b[z * T + x] = BYTE.get((wet(x, z) ? 1 : 0) | (wet(x + 1, z) ? 2 : 0) | (wet(x, z + 1) ? 4 : 0) | (wet(x + 1, z + 1) ? 8 : 0)); return b; };
const tiles = (T, wet) => { const b = new Uint8Array(T * T).fill(DRY); for (let z = 0; z < T; z++) for (let x = 0; x < T; x++) if (wet(x, z)) b[z * T + x] = 0; return b; };
/** A sheet's smoothed cut (r) at a tile coordinate, bilinear as the GPU reads it, -1 wet .. 1 dry. */
const field = (sheet, u, v) => {
  const { w, h, data } = sheet.shore, x = Math.min(w - 1.001, Math.max(0, 2 * u)), z = Math.min(h - 1.001, Math.max(0, 2 * v)), i = Math.floor(x), j = Math.floor(z), fx = x - i, fz = z - j;
  const at = (a, b) => data[(b * w + a) * 4] / 127.5 - 1;
  return (at(i, j) * (1 - fx) + at(i + 1, j) * fx) * (1 - fz) + (at(i, j + 1) * (1 - fx) + at(i + 1, j + 1) * fx) * fz;
};
/** A sheet's clip share (b) at a tile coordinate, bilinear as the GPU reads it, 0..1. */
const shareOf = (sheet, u, v) => {
  const { w, h, data } = sheet.shore, x = Math.min(w - 1.001, Math.max(0, 2 * u)), z = Math.min(h - 1.001, Math.max(0, 2 * v)), i = Math.floor(x), j = Math.floor(z), fx = x - i, fz = z - j;
  const at = (a, b) => data[(b * w + a) * 4 + 2] / 255;
  return (at(i, j) * (1 - fx) + at(i + 1, j) * fx) * (1 - fz) + (at(i, j + 1) * (1 - fx) + at(i + 1, j + 1) * fx) * fz;
};
/** A sheet's bank's rise (a) at a tile coordinate, bilinear as the GPU reads it, units. */
const riseOf = (sheet, u, v) => {
  const { w, h, data } = sheet.shore, x = Math.min(w - 1.001, Math.max(0, 2 * u)), z = Math.min(h - 1.001, Math.max(0, 2 * v)), i = Math.floor(x), j = Math.floor(z), fx = x - i, fz = z - j;
  const at = (a, b) => (data[(b * w + a) * 4 + 3] / 255) * RISE_MAX;
  return (at(i, j) * (1 - fx) + at(i + 1, j) * fx) * (1 - fz) + (at(i, j + 1) * (1 - fx) + at(i + 1, j + 1) * fx) * fz;
};
/** The fan's own cut at a tile coordinate (the vertices' and the centres', as waterSheet lays them). */
const fan = (sheet, T, u, v) => {
  const g = T + 1, x = Math.min(T - 1, Math.floor(u)), z = Math.min(T - 1, Math.floor(v)), i0 = z * g + x;
  let c = null;
  for (let t = 0; t < sheet.indices.length; t += 12) if (sheet.indices[t + 1] === i0) { c = sheet.indices[t]; break; }
  const k = (i) => (sheet.positions[i * 3 + 1] === 0 && sheet.cut[i] === 0 ? 1 : sheet.cut[i]);
  return c == null ? 1 : fanCut(k(i0), k(i0 + 1), k(i0 + g), k(i0 + g + 1), sheet.cut[c], u - x, v - z);
};
/** Where a row's water ends: the first point along z = v, walking +x, that the field calls dry. */
const shoreX = (f, v, T) => { for (let u = 0; u < T; u += 1 / 64) if (f(u, v) >= 0) return u; return T; };

test('WATER-SHORE the sea Deep Waters carved is the sheet\'s: a clip votes water at every corner and its quad is drawn - one water to the coast, never a sheet that stops at the clip\'s tiles; each vertex carries the clip\'s share about it and whether it stands at the sea\'s level (mutants: the clip voting dry; the clip\'s quad skipped; the share\'s tiles; the sea unmarked)', () => {
  const T = 8, b = tiles(T, (x) => x < 6);
  for (let z = 0; z < T; z++) for (let x = 0; x < 4; x++) b[z * T + x] = CLIP_SENTINEL;   // the carved sea west of x 4, the shallows to 6
  const s = waterBedOf(flatGrid(T, T, SEA_LEVEL_Y), b, { tileDim: T, levelAt: (vx, vz, y) => seaLevelAt(y) }).sheet, g = T + 1;
  assert.equal(waterVotes(b, { tileDim: T })[3 * g + 2], 1, 'a vertex among clips: wholly water');
  const quads = new Set(); for (let t = 1; t < s.indices.length; t += 12) quads.add(s.indices[t]);
  for (let x = 0; x < 6; x++) assert.ok(quads.has(3 * g + x), `the quad over tile (${x}, 3) - clip or shallows - stands`);
  const centre = (x, z) => { for (let t = 0; t < s.indices.length; t += 12) if (s.indices[t + 1] === z * g + x) return s.indices[t]; return -1; };
  assert.equal(s.sea[centre(1, 3) * 2], 1, 'a clip\'s middle: the clip whole');
  assert.equal(s.sea[centre(5, 3) * 2], 0, 'the shallows\' middle: none');
  assert.equal(s.sea[(3 * g + 4) * 2], 0.5, 'the clip\'s edge: half the tiles about it');
  assert.equal(s.sea[(3 * g + 2) * 2], 1);
  assert.equal(s.sea[0], 1, 'the map\'s corner: its one tile, a clip');
  for (const i of [3 * g + 1, 3 * g + 5, centre(2, 2)]) assert.equal(s.sea[i * 2 + 1], 1, 'every vertex at the sea\'s level is the sea\'s');
  const lake = waterBedOf(flatGrid(T, T, 50), tiles(T, (x) => x < 6), { tileDim: T }).sheet;
  assert.ok([...lake.sea].every((v) => v === 0), 'a lake above the sea: neither');
});

test('WATER-SHORE the shore is a line, not a tile\'s edge: the fan\'s field on a lattice of half tiles, blurred by SHORE_SIGMA and held within SHORE_HOLD of itself - a marched coast\'s staircase straightened, a straight shore where it was; a stream a tile wide keeps its heart and a lone pool its middle (mutants: the blur\'s spread; the hold dropped; the edge\'s middle; the centre\'s place)', () => {
  assert.equal(SHORE_SIGMA, 0.6); assert.equal(SHORE_HOLD, 0.7); assert.equal(OPEN_SIGMA, 1);
  const T = 40;
  // a coast at 2 in 1 across the tiles, marched as the kernel lays one: the fan's line steps, the smoothed one runs on
  const coast = waterBedOf(flatGrid(T, T, 10), marched(T, (x, z) => x + 2.13 * z < 40), { tileDim: T }).sheet;
  // the wobble: the shore's distance from its own straight line, across it (a tile's width the unit), its root mean square
  const line = (f) => { const xs = []; for (let v = 4; v < 14; v += 1 / 8) xs.push((shoreX(f, v, T) + 2.13 * v) / Math.hypot(1, 2.13)); const m = xs.reduce((a, b) => a + b) / xs.length; return Math.sqrt(xs.reduce((a, b) => a + (b - m) ** 2, 0) / xs.length); };
  const rough = line((u, v) => fan(coast, T, u, v)), smooth = line((u, v) => field(coast, u, v));
  assert.ok(smooth < rough * 0.65 && smooth < 0.13, `the staircase straightened: its wobble ${smooth.toFixed(3)} of a tile against the fan's ${rough.toFixed(3)}`);
  // a straight shore: where it was
  const straight = waterBedOf(flatGrid(T, T, 10), tiles(T, (x) => x < 20), { tileDim: T }).sheet;
  for (const v of [5.5, 20.25, 33.7]) assert.ok(Math.abs(shoreX((u, w) => field(straight, u, w), v, T) - 20) < 0.1, `a straight shore stays at its tiles' edge, within a tenth of a tile (z ${v})`);
  // a stream a tile wide and a pool a tile square: their hearts kept
  const thin = waterBedOf(flatGrid(T, T, 10), tiles(T, (x, z) => (x === 10 && z > 3 && z < 36) || (x === 30 && z === 30)), { tileDim: T }).sheet;
  for (let z = 5; z < 35; z++) assert.ok(field(thin, 10.5, z + 0.5) < 0, `the stream's heart, tile ${z}`);
  assert.ok(field(thin, 30.5, 30.5) < 0, 'the pool\'s middle');
  // the hold: never farther from the fan than SHORE_HOLD
  for (let u = 0.25; u < T; u += 0.5) for (let v = 0.25; v < T; v += 0.5) assert.ok(Math.abs(field(thin, u, v) - fan(thin, T, u, v)) <= SHORE_HOLD + 0.02, `held at (${u}, ${v})`);
  // shoreMap itself: a lattice point a half tile, a vertex's value, an edge's middle the mean of its ends, a centre its own
  const corner = Float32Array.from([1, -1, 1, -1]), mid = Float32Array.from([0.25]);
  const flat = shoreMap(2, 2, corner, mid, 1e-6, Infinity);
  assert.deepEqual([flat.w, flat.h], [3, 3]);
  assert.deepEqual([...flat.field].map((v) => +v.toFixed(6)), [1, 0, -1, 1, 0.25, -1, 1, 0, -1], 'unblurred: the fan sampled at half tiles');
});

test('WATER-SHORE THE CAP\'S COAST rides the clip\'s smoothed share: by the clip, at the sea\'s level, the cut is the share\'s own line - water past COAST_EDGE, dry short of it - a tile\'s centre too, and the ground under it keeps its art; the tile the cap kept in its notch is the line\'s, the coast rounding over it; a river at its own level two tiles off keeps the votes\' line (mutants: the coast unweighted; the line\'s sign; the silt kept; the sea unmarked; the dry centre held by the coast)', () => {
  const T = 16, g = T + 1;
  // the carved sea west of x 6, a tile the cap kept at (5, 7); land at the sea's height to x 8; a river at 36 east of it
  const b = tiles(T, (x, z) => x >= 8 && z >= 11 && z <= 12);
  const grid = flatGrid(T, T, SEA_LEVEL_Y);
  for (let z = 0; z < g; z++) for (let x = 8; x < g; x++) grid.positions[(z * g + x) * 3 + 1] = 36;
  const water = new Uint8Array(b);
  for (let z = 0; z < T; z++) for (let x = 0; x < 6; x++) if (!(x === 5 && z === 7)) { b[z * T + x] = CLIP_SENTINEL; water[z * T + x] = 0; }
  const levelAt = (vx, vz, y) => seaLevelAt(y);
  const s = waterBedOf(grid, b, { tileDim: T, levelAt }).sheet, plain = waterBedOf(grid, water, { tileDim: T, levelAt }).sheet;
  const { w, data } = s.shore, texel = (i, j, c) => data[(j * w + i) * 4 + c];
  let checked = 0;
  for (let j = 0; j < 2 * T + 1; j++) for (let i = 0; i <= 12; i++) {
    const share = texel(i, j, 2) / 255;
    if (COAST_NEAR * share < 1) continue;
    const line = Math.max(-1, Math.min(1, (COAST_EDGE - share) * COAST_RAMP));
    assert.ok(Math.abs(texel(i, j, 0) / 127.5 - 1 - line) < 0.03, `(${i / 2}, ${j / 2}): the cut the share's line (${(texel(i, j, 0) / 127.5 - 1).toFixed(3)} against ${line.toFixed(3)})`);
    assert.equal(texel(i, j, 1), 255, `(${i / 2}, ${j / 2}): the ground under it keeps its art`);
    checked++;
  }
  assert.ok(checked > 150, `the coast's points (${checked})`);
  const notch = Math.max(-1, Math.min(1, (COAST_EDGE - shareOf(s, 5.5, 7.5)) * COAST_RAMP));
  assert.ok(Math.abs(field(s, 5.5, 7.5) - notch) < 0.03 && notch < 0 && field(s, 2, 7.5) < -0.9, `the tile the cap kept in its notch is the line's, under its water (${field(s, 5.5, 7.5).toFixed(3)} against ${notch.toFixed(3)})`);
  assert.ok(field(s, 6.6, 3) > 0.5, 'short of the share\'s line: dry');
  for (let j = 21; j <= 25; j++) for (let i = 16; i <= 20; i++) {
    if (i & j & 1) continue;
    const d = Math.abs(texel(i, j, 0) - plain.shore.data[(j * w + i) * 4]) / 127.5;
    assert.ok(d < 0.04, `the river at (${i / 2}, ${j / 2}): the votes' line (${d.toFixed(3)} off it)`);
  }
});

test('WATER-SHORE A TILE\'S CENTRE IS ITS OWN where the blur would take it: a dry causeway a tile wide across water keeps its spine dry - and its silt off it - and a sea strait the cap clipped a tile wide keeps its water down its whole spine, its ground kept under it (a shallow channel, no hole), however the blur pulls; Daggerfall\'s own causeways in BLOCKS.BSA none under water (mutants: the dry heart unheld; the wet heart unheld; the spine\'s edges unheld; the silt\'s heart)', () => {
  const T = 32, alpha = (c) => { const t = Math.min(1, Math.max(0, (0.5 - 0.5 * c - (0.5 - SHORE_SOFTNESS)) / (2 * SHORE_SOFTNESS))); return t * t * (3 - 2 * t); };
  for (const wide of [1, 2]) {
    const b = new Uint8Array(T * T);   // water everywhere, a dry causeway `wide` tiles across it
    for (let z = 15; z < 15 + wide; z++) for (let x = 0; x < T; x++) b[z * T + x] = DRY;
    const s = waterBedOf(flatGrid(T, T, 10), b, { tileDim: T }).sheet;
    for (let x = 2; x < T - 2; x++) for (let z = 15; z < 15 + wide; z++) {
      assert.equal(alpha(field(s, x + 0.5, z + 0.5)), 0, `causeway ${wide} wide, tile (${x}, ${z}): its centre dry`);
      if (wide === 1) assert.equal(s.shore.data[((2 * z + 1) * s.shore.w + 2 * x + 1) * 4 + 1], 255, 'and no silt on its spine');
    }
  }
  for (const wide of [1, 2]) {
    const b = new Uint8Array(T * T).fill(DRY), grid = flatGrid(T, T, SEA_LEVEL_Y);
    for (let z = 0; z < T; z++) for (let x = 15; x < 15 + wide; x++) b[z * T + x] = CLIP_SENTINEL;
    const g = T + 1;
    for (let z = 0; z < g; z++) for (let x = 0; x < g; x++) if (x < 14 || x > 16 + wide) grid.positions[(z * g + x) * 3 + 1] = SEA_LEVEL_Y + 1;
    const s = waterBedOf(grid, b, { tileDim: T, levelAt: (vx, vz, y) => seaLevelAt(y) }).sheet;
    const cutAt = (cx, cy) => cx >= 0 && cy >= 0 && cx < T && cy < T && b[cy * T + cx] === CLIP_SENTINEL;
    for (let v = 2; v < T - 2; v += 1 / 8) {
      const mid = 15 + wide / 2, c = field(s, mid, v);
      assert.equal(alpha(c), 1, `strait ${wide} wide, at ${v}: water down its spine (${c.toFixed(3)})`);
      const cut = coastCutAt(cutAt, mid, v, (x, y) => [field(s, x, y), riseOf(s, x, y), shareOf(s, x, y)]).cut;
      if (wide === 1) assert.ok(!cut, `strait 1 wide, at ${v}: its ground kept under the water`);
    }
  }
  // a law's bank, the ground rising through the plane: there the ground ends the water, and a dry tile's centre is
  // the field's own, not held
  {
    const LV = 50, grid = flatGrid(T, T, 0), g = T + 1, ground = (x, z) => LV + 0.25 * (z - 15.3 - 2 * Math.sin(x * 0.3));
    for (let z = 0; z < g; z++) for (let x = 0; x < g; x++) grid.positions[(z * g + x) * 3 + 1] = ground(x, z);
    const b = tiles(T, (x, z) => ground(x + 0.5, z + 0.5) < LV), s = waterBedOf(grid, b, { tileDim: T, levelAt: () => LV }).sheet;
    let free = 0;
    for (let z = 1; z < T - 1; z++) for (let x = 1; x < T - 1; x++) {
      if (b[z * T + x] !== DRY || b[(z - 1) * T + x] === DRY) continue;   // a dry tile with water to its north
      if (s.shore.data[((2 * z + 1) * s.shore.w + 2 * x + 1) * 4] < 250) free++;
    }
    assert.ok(free > 10, `the bank's dry tiles beside the water: their centres the field's own (${free})`);
  }
  // Daggerfall's own: a dry tile in a block's water never under the water at its centre
  const ARENA2 = process.env.ARENA2_PATH;
  if (!ARENA2 || !existsSync(join(ARENA2, 'BLOCKS.BSA'))) return;
  const blocks = new BlocksFile(); blocks.load(new Uint8Array(readFileSync(join(ARENA2, 'BLOCKS.BSA'))));
  let seen = 0, wet = [];
  for (let k = 0; k < blocks.count; k++) {
    let block;
    try { block = blocks.getBlock(k); } catch { continue; }
    const gt = block?.rmbBlock?.fldHeader?.groundData?.groundTiles, bytes = new Uint8Array(256);
    if (!gt) continue;
    for (let y = 0; y < 16; y++) for (let x = 0; x < 16; x++) bytes[y * 16 + x] = convertTile(gt[x][y].tileBitfield);
    const s = waterBedOf(flatGrid(16, 16, 10), bytes, { tileDim: 16 })?.sheet;
    if (!s?.shore) continue;
    for (let z = 0; z < 16; z++) for (let x = 0; x < 16; x++) {
      if (WATER_DRAW_MASK_TABLE[bytes[z * 16 + x]] !== 0) continue;
      seen++;
      if (alpha(field(s, x + 0.5, z + 0.5)) > 0) wet.push(`${block.name ?? k} (${x}, ${z})`);
    }
  }
  assert.ok(seen > 1000, `the blocks' dry tiles beside water (${seen})`);
  assert.deepEqual(wet.slice(0, 8), [], `dry tiles under water at their centre: ${wet.length}`);
});

test('WATER-SHORE the sheet\'s fields as texels: r the water\'s cut, g the bed\'s own water (the votes alone - a bank the ground rises through is dry to the silt though the plane runs on to it), b the clip\'s share spread by OPEN_SIGMA; a near grid\'s alone (mutants: the bed\'s field the cut\'s; the share unspread)', () => {
  const T = 12, b = tiles(T, (x) => x < 6), grid = flatGrid(T, T, 10);
  for (let z = 0; z < T; z++) for (let x = 6; x < T; x++) grid.positions[(z * (T + 1) + x) * 3 + 1] = 10 + (x - 5) * 2;   // the bank climbs from x 6
  for (let z = 0; z < T; z++) for (let x = 0; x < 3; x++) b[z * T + x] = CLIP_SENTINEL;
  const s = waterBedOf(grid, b, { tileDim: T }).sheet, w = 2 * T + 1, px = (u, v, c) => s.shore.data[(Math.round(2 * v) * w + Math.round(2 * u)) * 4 + c];
  assert.deepEqual([s.shore.w, s.shore.h, s.shore.data.length], [w, w, w * w * 4]);
  assert.ok(px(7, 6, 0) < 128, 'r: the plane runs on to the climbing bank - the ground, not the field, ends it there');
  assert.ok(px(7, 6, 1) > 200, 'g: to the silt that bank is dry');
  assert.ok(px(1, 6, 2) > 240 && px(5, 6, 2) < 64, 'b: the clip\'s share, whole inside it');
  const b3 = px(3, 6, 2), b4 = px(4, 6, 2);
  assert.ok(b3 > 64 && b3 < 192 && b4 > 0 && b4 < b3, `b: a band across the clip's edge, not a step (${b3}, ${b4})`);
  const far = waterBedOf(flatGrid(T, T, 10), b, { tileDim: T, stride: 4 }).sheet;
  assert.equal(far.shore, null, 'a strided grid keeps its vertices\' cut');
});

test('WATER-SHORE the bank\'s rise: where the ground rises through a law\'s plane the water fades on the rise\'s smoothed field and ends short of the ground\'s own line (WATER_LIFT over the plane) - a rounder curve inside the triangles\' polyline; a shelf at the level keeps its water; a vertex with no level is the most (mutants: the rise unclamped; the no-level vertex none; the rise unspread; the fade unread)', () => {
  assert.equal(RISE_SIGMA, 0.35); assert.equal(RISE_MAX, 0.5); assert.deepEqual(RISE_FADE, [0.025, 0.065]);
  assert.ok(RISE_FADE[1] < WATER_LIFT, 'the fade done before the plane meets the ground');
  // a bowl lake at a law's level (34 + its metres in World 2.0, a river's level in Cyrodiil), the ground a little uneven
  const T = 32, g = T + 1, LV = 10, at = (x, z) => LV - 0.6 + 0.12 * Math.hypot(x - 15.3, (z - 16.1) * 1.3) * (1 + 0.15 * Math.sin(x * 0.9) * Math.cos(z * 0.7));
  const grid = flatGrid(T, T, 0);
  for (let z = 0; z < g; z++) for (let x = 0; x < g; x++) grid.positions[(z * g + x) * 3 + 1] = at(x, z);
  const bytes = tiles(T, (x, z) => at(x + 0.5, z + 0.5) < LV);
  const bed = waterBedOf(grid, bytes, { tileDim: T, levelAt: () => LV }), s = bed.sheet, G = bed.ground.positions, w = s.shore.w;
  /** the drawn ground, its two triangles a quad on the (0,0)-(1,1) diagonal */
  const pl = (u, v) => { const x = Math.min(T - 1, Math.floor(u)), z = Math.min(T - 1, Math.floor(v)), fx = u - x, fz = v - z, i0 = z * g + x, h = (i) => G[i * 3 + 1];
    return fz >= fx ? h(i0) + fz * (h(i0 + g) - h(i0)) + fx * (h(i0 + g + 1) - h(i0 + g)) : h(i0) + fx * (h(i0 + 1) - h(i0)) + fz * (h(i0 + g + 1) - h(i0 + 1)); };
  const rise = (u, v) => { const X = 2 * u, Z = 2 * v, i = Math.floor(X), j = Math.floor(Z), fx = X - i, fz = Z - j, a = (p, q) => s.shore.data[(q * w + p) * 4 + 3] / 255 * RISE_MAX;
    return (a(i, j) * (1 - fx) + a(i + 1, j) * fx) * (1 - fz) + (a(i, j + 1) * (1 - fx) + a(i + 1, j + 1) * fx) * fz; };
  const smooth = (a, b, x) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };
  const alpha = (u, v) => 1 - smooth(RISE_FADE[0], RISE_FADE[1], rise(u, v));
  let onLine = 0;
  for (let v = 2; v < 30; v += 1 / 32) for (let u = 2; u < 30; u += 1 / 32) if (Math.abs(pl(u, v) - LV - WATER_LIFT) < 0.004) onLine = Math.max(onLine, alpha(u, v));
  assert.ok(onLine < 0.05, `the water gone where the ground meets the plane (${onLine.toFixed(3)})`);
  const ray = (f) => { const rs = []; for (let k = 0; k < 240; k++) { const t = (k / 240) * 2 * Math.PI; let r = 0; while (r < 14 && f(15.3 + r * Math.cos(t), 16.1 + r * Math.sin(t))) r += 1 / 1024; rs.push(r); } return rs; };
  const rough = (rs) => Math.sqrt(rs.reduce((a, r, k) => a + (rs[(k + 1) % rs.length] - 2 * r + rs[(k + rs.length - 1) % rs.length]) ** 2, 0) / rs.length);
  const line = ray((u, v) => pl(u, v) < LV + WATER_LIFT), edge = ray((u, v) => pl(u, v) < LV + WATER_LIFT && alpha(u, v) > 0.5);
  const inset = line.reduce((a, r, k) => a + r - edge[k], 0) / line.length;
  assert.ok(inset > 0.1 && inset < 0.8, `inside the ground's line by a fraction of a tile (${inset.toFixed(3)})`);
  assert.ok(rough(edge) < rough(line) * 0.85, `rounder than the triangles' polyline (${rough(edge).toFixed(4)} against ${rough(line).toFixed(4)})`);
  assert.ok(alpha(15.3, 16.1) === 1, 'the lake\'s heart whole');
  // a pond on flat ground at its level: no rise, the cut field its shore
  const flat = waterBedOf(flatGrid(T, T, 10), tiles(T, (x, z) => x > 8 && x < 24 && z > 8 && z < 24), { tileDim: T }).sheet;
  for (let k = 3; k < flat.shore.data.length; k += 4) { const p = (k - 3) / 4, i = p % flat.shore.w, j = (p - i) / flat.shore.w; if (i > 18 && i < 46 && j > 18 && j < 46) assert.ok(flat.shore.data[k] <= 3, `a shelf at the level keeps its water (${i}, ${j})`); }
  assert.ok(flat.shore.data[3] > 200, 'a vertex with no level: the most');
});

/** The water's share of the eye at a tile coordinate, as the sheet's program takes it from a sheet's fields (no wander,
 *  no swell, seen from above): the depth test, the cut's edge, the rise's fade and - `look` - Beer-Lambert's blue over the
 *  path (a shallow stream's own look is its silt and its glints, so its edge is the sheet's edge alone). */
function seenOf(bed, T, look = true) {
  const sh = bed.sheet.shore, w = sh.w, g = T + 1, G = bed.ground.positions, level = bed.sheet.positions;
  const at = (u, v, c) => { const X = Math.min(w - 1.001, 2 * u), Y = Math.min(w - 1.001, 2 * v), i = Math.floor(X), j = Math.floor(Y), fx = X - i, fz = Y - j, q = (p, r) => sh.data[(r * w + p) * 4 + c] / 255;
    return (q(i, j) * (1 - fx) + q(i + 1, j) * fx) * (1 - fz) + (q(i, j + 1) * (1 - fx) + q(i + 1, j + 1) * fx) * fz; };
  const sm = (a, b, x) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };
  const pl = (u, v) => { const x = Math.min(T - 1, Math.floor(u)), z = Math.min(T - 1, Math.floor(v)), fx = u - x, fz = v - z, i0 = z * g + x, h = (i) => G[i * 3 + 1];
    return fz >= fx ? h(i0) + fz * (h(i0 + g) - h(i0)) + fx * (h(i0 + g + 1) - h(i0 + g)) : h(i0) + fx * (h(i0 + 1) - h(i0)) + fz * (h(i0 + g + 1) - h(i0 + 1)); };
  let lv = -Infinity;   // these bodies stand flat: the plane's one level
  for (let i = 0; i < g * g; i++) lv = Math.max(lv, level[i * 3 + 1]);
  return (u, v) => {
    if (pl(u, v) > lv + WATER_LIFT) return 0;
    const edge = sm(0.5 - SHORE_SOFTNESS, 0.5 + SHORE_SOFTNESS, 1 - at(u, v, 0)) * (1 - sm(RISE_FADE[0], RISE_FADE[1], at(u, v, 3) * RISE_MAX));
    const open = at(u, v, 2), path = (lv + WATER_LIFT - pl(u, v)) * (1 - open) + OPEN_PATH * open + 0.02;
    return look ? edge * (1 - Math.exp(-WATER_ABSORB[2] * path)) : edge;
  };
}
/** Of a seen edge's points (where it crosses a half), the share within a sixteenth of a tile's line: a quarter for a
 *  line that knows no tiles, all of them for a staircase. */
function onTileLines(f, T) {
  let on = 0, all = 0;
  for (let v = 1; v < T - 1; v += 1 / 64) for (let u = 1; u < T - 1; u += 1 / 64) {
    const a = f(u, v) >= 0.5;
    if (a === (f(u + 1 / 64, v) >= 0.5) && a === (f(u, v + 1 / 64) >= 0.5)) continue;
    all++;
    if (Math.abs(u - Math.round(u)) < 1 / 16 || Math.abs(v - Math.round(v)) < 1 / 16) on++;
  }
  return { all, share: on / all };
}

test('WATER-SHORE THE COAST AS THE EYE READS IT: a coast Deep Waters\' cap clipped, with a notch of land the cap kept, on the Bay and past it, and a stream marched across a slope - the sea\'s edge, the land\'s where the cap cuts it and the stream\'s, as the programs draw them from the sheet\'s fields, run on lines that know no tiles, and the sea stands full wherever the ground is cut; the clip\'s own edge, the old shore, is all tile lines (mutants: the coast off the share; the cut unsmoothed)', () => {
  const T = 32, g = T + 1, SEA = SEA_LEVEL_Y;
  const landAt = (x, z) => z - (16 + 2.2 * Math.sin(x * 0.21) + (x >= 10 && x <= 12 ? -2 : 0));   // > 0 land
  const grid = flatGrid(T, T, 0);
  for (let z = 0; z < g; z++) for (let x = 0; x < g; x++) grid.positions[(z * g + x) * 3 + 1] = landAt(x, z) > 0 ? SEA + 0.15 * landAt(x, z) : SEA;
  const bytes = new Uint8Array(T * T).fill(DRY);
  for (let z = 0; z < T; z++) for (let x = 0; x < T; x++) if ([[0, 0], [1, 0], [0, 1], [1, 1]].every(([a, b]) => landAt(x + a, z + b) <= 0)) bytes[z * T + x] = CLIP_SENTINEL;
  // TAMRIEL-WIDE: the Bay's harbour (Sentinel's coast) and Topal Bay past it (by Leyawiin) - one sea, one law
  for (const [px, py] of [[398, 341], [2371, 1148]]) {
    assert.equal(inBay(px, py), px < 1000, `${px},${py}: ${px < 1000 ? 'the Bay' : 'past it'}`);
    const bed = waterBedOf(grid, bytes, { tileDim: T, levelAt: streamLevelAt(px, py) }), seen = seenOf(bed, T, false), coast = onTileLines(seen, T);
    assert.ok(coast.all > 500 && coast.share < 0.35, `${px},${py}: the sea's seen edge knows no tiles (${coast.share.toFixed(3)} of ${coast.all})`);
    // THE LAND'S EDGE: the ground the cap cuts, on the clip's smoothed share (COAST-LOOK under the water's fields) - a
    // line that knows no tiles, and the sea full over every point of it
    const cutAt = (cx, cy) => cx >= 0 && cy >= 0 && cx < T && cy < T && bytes[cy * T + cx] === CLIP_SENTINEL;
    const cut = (u, v) => coastCutAt(cutAt, u, v, (x, y) => [field(bed.sheet, x, y), riseOf(bed.sheet, x, y), shareOf(bed.sheet, x, y)]).cut;
    let full = 1, cuts = 0;
    for (let v = 1; v < T - 1; v += 1 / 16) for (let u = 1; u < T - 1; u += 1 / 16) if (cut(u, v)) { cuts++; full = Math.min(full, seen(u, v)); }
    assert.ok(cuts > 1000 && full > 0.98, `${px},${py}: the sea full wherever the ground is cut (${full.toFixed(3)} over ${cuts} points)`);
    const land = onTileLines((u, v) => (cut(u, v) ? 1 : 0), T);
    assert.ok(land.all > 300 && land.share < 0.35, `${px},${py}: the land's edge where the cap cuts it knows no tiles (${land.share.toFixed(3)} of ${land.all})`);
  }
  const clip = onTileLines((u, v) => (bytes[Math.floor(v) * T + Math.floor(u)] === CLIP_SENTINEL ? 1 : 0), T);
  assert.ok(clip.share > 0.95, `the clip's edge, the old shore: tile lines (${clip.share.toFixed(3)})`);
  // a stream two tiles wide marched across the grid at 1 in 2.4, the kernel's own corners
  const S = 40, wet = (x, z) => Math.abs(z - 8 - x / 2.4) < 1.3;
  const sb = new Uint8Array(S * S);
  for (let z = 0; z < S; z++) for (let x = 0; x < S; x++) sb[z * S + x] = BYTE.get((wet(x, z) ? 1 : 0) | (wet(x + 1, z) ? 2 : 0) | (wet(x, z + 1) ? 4 : 0) | (wet(x + 1, z + 1) ? 8 : 0));
  const stream = onTileLines(seenOf(waterBedOf(flatGrid(S, S, 10), sb, { tileDim: S }), S, false), S);
  assert.ok(stream.all > 500 && stream.share < 0.35, `the stream's banks know no tiles (${stream.share.toFixed(3)} of ${stream.all})`);
});

/** A cap's coast as the programs draw it from above with the frame's copy: the terrain's sheet's share of the eye (its
 *  cut, the bank's rise, the depth test, its meet with the scene's ground - the mod's floor where the ground is cut),
 *  whether the ground is cut, and the water's depth over kept ground; with `simple`, the program's ramp of the open
 *  sea's depth over the clip's share, the depth as it reads it without a copy. */
function capLook(bed, T, bytes, simple = null) {
  const g = T + 1, G = bed.ground.positions, top = SEA_LEVEL_Y + WATER_LIFT;
  const sm = (a, b, x) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };
  const pl = (u, v) => { const x = Math.min(T - 1, Math.floor(u)), z = Math.min(T - 1, Math.floor(v)), fx = u - x, fz = v - z, i0 = z * g + x, h = (i) => G[i * 3 + 1];
    return fz >= fx ? h(i0) + fz * (h(i0 + g) - h(i0)) + fx * (h(i0 + g + 1) - h(i0 + g)) : h(i0) + fx * (h(i0 + 1) - h(i0)) + fz * (h(i0 + g + 1) - h(i0 + 1)); };
  const cutAt = (cx, cy) => cx >= 0 && cy >= 0 && cx < T && cy < T && bytes[cy * T + cx] === CLIP_SENTINEL;
  const fields = (x, y) => [field(bed.sheet, x, y), riseOf(bed.sheet, x, y), shareOf(bed.sheet, x, y)];
  return (u, v) => {
    const cut = coastCutAt(cutAt, u, v, fields).cut, gy = pl(u, v);
    const offshore = simple && sm(simple[0], simple[1], shareOf(bed.sheet, u, v) + simple[2] * groundEdgeWander(u, v));
    const deep = simple ? top - gy + (OPEN_PATH - (top - gy)) * offshore : cut ? Infinity : top - gy;
    if (!cut && gy > top) return { a: 0, cut, deep };
    const a = sm(0.5 - SHORE_SOFTNESS, 0.5 + SHORE_SOFTNESS, 0.5 - 0.5 * field(bed.sheet, u, v)) * (1 - sm(RISE_FADE[0], RISE_FADE[1], riseOf(bed.sheet, u, v))) * sm(0, SHORE_MEET, deep);
    return { a, cut, deep };
  };
}
/** A coast seen at `Z` points a tile over [lo, hi)^2: the sea's edge's length (tiles), the cut ground's edge's share on
 *  tile lines, the shallow band's width over that edge (kept ground under the sea's water, shallower than FOAM_DEPTH:
 *  the foam's), the cut ground no cut on the window's edge reaches (tiles^2) and the least water over the cut. */
function coastShape(look, lo, hi, Z = 16) {
  const N = (hi - lo) * Z, A = new Uint8Array(N * N), C = new Uint8Array(N * N);
  let band = 0, full = 1;
  for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) {
    const l = look(lo + (x + 0.5) / Z, lo + (y + 0.5) / Z), k = y * N + x;
    A[k] = l.a >= 0.5 ? 1 : 0;
    C[k] = l.cut ? 1 : 0;
    if (l.cut) full = Math.min(full, l.a);
    else if (l.a >= 0.5 && l.deep < FOAM_DEPTH) band++;
  }
  const edge = (img) => {
    let on = 0, all = 0;
    for (let y = 0; y < N - 1; y++) for (let x = 0; x < N - 1; x++) {
      const k = y * N + x;
      if (img[k] === img[k + 1] && img[k] === img[k + N]) continue;
      all++;
      const u = (x + 1) / Z, v = (y + 1) / Z;
      if (Math.abs(u - Math.round(u)) < 1 / 16 || Math.abs(v - Math.round(v)) < 1 / 16) on++;
    }
    return { all, share: on / all };
  };
  const sea = edge(A), cut = edge(C), reached = new Uint8Array(N * N), stack = [];
  for (let k = 0; k < N * N; k++) {
    const x = k % N, y = (k - x) / N;
    if (C[k] && (x === 0 || y === 0 || x === N - 1 || y === N - 1)) { reached[k] = 1; stack.push(k); }
  }
  while (stack.length) {
    const k = stack.pop(), x = k % N;
    for (const q of [x > 0 ? k - 1 : -1, x < N - 1 ? k + 1 : -1, k - N, k + N]) if (q >= 0 && q < N * N && C[q] && !reached[q]) { reached[q] = 1; stack.push(q); }
  }
  let holes = 0;
  for (let k = 0; k < N * N; k++) if (C[k] && !reached[k]) holes++;
  return { edge: sea.all / Z, cutOnLines: cut.share, band: band / (Z * sea.all), holes: holes / (Z * Z), full };
}

test('WATER-SHORE THE CAP\'S COAST\'S SHAPE from above: on a coast like Sentinel\'s - a diagonal staircase clipped, a beach the cap kept at the sea\'s height, two tiles it kept in the sea, a lone water tile it clipped in the beach - the cut ground\'s edge knows no tiles, a shallow band about a tile wide lies between the sea\'s edge and the cut (the foam\'s), and no hole: every cut point joins the open sea, under the whole sea; the kept tiles the coast\'s line\'s, under its water; the lone clip neither cut nor held - on the Bay and past it, and on Sentinel\'s own coast with ARENA2; and without the frame\'s copy (Simple) the band keeps its shallows and its foam, the open sea\'s depth faded in across it (mutants: the cut on the water\'s line; the share unread; the dry centre held by the coast; the lone clip held; Simple\'s depth on the share whole)', { timeout: 600_000 }, async () => {
  const T = 40, g = T + 1, away = (x, z) => x + z - 44 + 1.5 * Math.sin(0.4 * x);   // under 0 the sea
  const grid = flatGrid(T, T, 0);
  for (let z = 0; z < g; z++) for (let x = 0; x < g; x++) grid.positions[(z * g + x) * 3 + 1] = away(x, z) < 5 ? SEA_LEVEL_Y : SEA_LEVEL_Y + 0.2 * (away(x, z) - 5);
  const bytes = new Uint8Array(T * T).fill(DRY);
  for (let z = 0; z < T; z++) for (let x = 0; x < T; x++) if (away(x + 0.5, z + 0.5) < 0) bytes[z * T + x] = CLIP_SENTINEL;
  const kept = [[12, 14], [20, 8]];
  for (const [x, z] of kept) bytes[z * T + x] = DRY;
  bytes[19 * T + 27] = CLIP_SENTINEL;
  // Simple: the open sea's depth over the clip as the program ramps it without a copy
  const ramp = /float offshore = uOpen == 0 && uShoreOn == 1 && uGroundEdge > 0\.0 \? smoothstep\(([0-9.]+), ([0-9.]+), open \+ ([0-9.]+) \* geWander\(vLocalXZ \/ uTileSize\)\) : open;/.exec(waterSurfaceFs('', ''));
  assert.ok(ramp, 'without a copy the open sea\'s depth ramps over the clip\'s share with the cut\'s wander');
  const simple = [+ramp[1], +ramp[2], +ramp[3]];
  assert.ok(simple[1] <= COAST_CUT.share + 1e-9, 'the open sea\'s depth whole wherever the ground is cut');
  // TAMRIEL-WIDE: the Bay's harbour and Topal Bay past it
  for (const [px, py] of [[398, 341], [2371, 1148]]) {
    assert.equal(inBay(px, py), px < 1000);
    const bed = waterBedOf(grid, bytes, { tileDim: T, levelAt: streamLevelAt(px, py) }), look = capLook(bed, T, bytes), shape = coastShape(look, 2, T - 2);
    assert.ok(shape.edge > 30 && shape.cutOnLines < 0.32, `${px},${py}: the cut ground's edge knows no tiles (${shape.cutOnLines.toFixed(3)} on their lines)`);
    assert.ok(shape.band > 0.6, `${px},${py}: a shallow band between the sea's edge and the cut (${shape.band.toFixed(3)} tile wide)`);
    assert.ok(shape.holes === 0 && shape.full > 0.98, `${px},${py}: no hole - every cut point joins the open sea (${shape.holes.toFixed(3)} tiles^2 apart), under the whole sea (${shape.full.toFixed(3)})`);
    for (const [x, z] of kept) assert.ok(look(x + 0.5, z + 0.5).a > 0.98, `${px},${py}: the tile the cap kept at (${x}, ${z}) the coast's, under its water`);
    const lone = look(27.5, 19.5);
    assert.ok(!lone.cut && lone.a === 0, `${px},${py}: the lone clip in the beach neither cut nor held - the coast rounds over it`);
    const plain = coastShape(capLook(bed, T, bytes, simple), 2, T - 2);
    assert.ok(plain.band > 0.5, `${px},${py}: without a copy the band keeps its shallows and its foam (${plain.band.toFixed(3)} tile wide)`);
  }
  // Sentinel's own coast north of the town, the cap made from the player's archive
  const ARENA2 = process.env.ARENA2_PATH;
  if (!ARENA2 || !existsSync(join(ARENA2, 'WOODS.WLD'))) return;
  const file = (n) => new Uint8Array(readFileSync(join(ARENA2, n)));
  const { MapsFile, getWorldClimateSettings } = await import('../../../src/formats/mapsFile.js');
  const { WoodsFile } = await import('../../../src/formats/woodsFile.js');
  const { generatePixelTerrain, gridBed } = await import('../../../src/world/terrain/terrainGen.js');
  const { landformClimates } = await import('../../../src/world/landforms.js');
  const { buildGlobal, DeepWatersBake } = await import('../../../src/world/deepWater/deepWatersBake.js');
  const { buildDeepWatersPixel } = await import('../../../src/world/deepWater/deepWatersPixel.js');
  const maps = new MapsFile();
  maps.load(file('MAPS.BSA'), file('CLIMATE.PAK'), file('POLITIC.PAK'));
  const woods = new WoodsFile();
  woods.load(file('WOODS.WLD'));
  const [px, py] = [397, 341], climates = [];
  for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) climates.push(maps.getClimateIndex(px + dx, py + dy));
  const out = generatePixelTerrain({ woods, px, py, tilemap: new Uint8Array(128 * 128), climateType: getWorldClimateSettings(climates[4]).climateType, climates: landformClimates((x, y) => maps.getClimateIndex(x, y)), landform: true });
  const dw = buildDeepWatersPixel({ px, py, samples: out.samples, tilemap: out.tilemap, tilemapBytes: out.tilemapBytes, climates, waterDepth: null, spawnSurfaces: true }, new DeepWatersBake({ woods, global: buildGlobal(woods) }));
  const real = dw.cap.tilemap;
  assert.ok(real && real.filter((b) => b === CLIP_SENTINEL).length > 4000, 'the cap clipped Sentinel\'s sea');
  const carved = gridBed({ positions: out.positions, normals: out.normals }, real, 1, null, { px, py });
  const shape = coastShape(capLook({ sheet: carved.sheet, ground: { positions: carved.positions } }, 128, real), 0, 128, 12);
  assert.ok(shape.edge > 200 && shape.cutOnLines < 0.2, `Sentinel: the cut ground's edge knows no tiles (${shape.cutOnLines.toFixed(3)} on their lines)`);
  assert.ok(shape.band > 0.5, `Sentinel: the shallow band (${shape.band.toFixed(3)} tile wide)`);
  assert.ok(shape.holes === 0 && shape.full > 0.98, `Sentinel: no hole (${shape.holes.toFixed(3)} tiles^2), the whole sea over the cut (${shape.full.toFixed(3)})`);
  const plain = coastShape(capLook({ sheet: carved.sheet, ground: { positions: carved.positions } }, 128, real, simple), 0, 128, 12);
  assert.ok(plain.band > 0.35, `Sentinel without a copy: the band keeps its shallows and its foam (${plain.band.toFixed(3)} tile wide)`);
});

/** The water's vertex program, run for one vertex: its height, its meet with the ground (vDepth.x, Simple's) and the
 *  slope's growth, at `time` in the swell `swell`. */
const vertexOf = (() => {
  const one = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
  const vs = glslFunctions(WATER_SURFACE_VS, { uProj: one, uView: one, uModel: one, uLift: WATER_LIFT, uTime: 0, uWindDir: [0.6, 0.8], uSwell: 0, uOpen: 0, uCamPos: [0, 0, 0], aPos: [0, 0, 0], aDepth: [0, 0], aCut: 0, aSea: [0, 0] });
  return ({ pos, depth = [0, 0], sea = [0, 0], open = 0, lift = WATER_LIFT, swell, time }) => {
    Object.assign(vs.globals, { aPos: pos, aDepth: depth, aSea: sea, uOpen: open, uLift: lift, uSwell: swell, uTime: time });
    vs.main();
    return { y: vs.globals.vWorldPos[1], meet: vs.globals.vDepth[0], grow: vs.globals.vGrow };
  };
})();

test('WATER-SHORE THE SWELL\'S HEAVE grows with the depth over the ground alone: over Deep Waters\' clip, where the ground is uncarved at the sea and the cap keeps some of it, the sheet takes the swell as slope only - never under that ground, and without a copy its meet never fades the water, calm or gale, in the open clip or in a channel two tiles wide; a deep bed heaves; the mod\'s open sea takes no heave and stands at the terrain\'s sheets\' height, so their seams meet (mutants: the heave over the clip; the open sea heaved; the open sea\'s height)', () => {
  const T = 48, g = T + 1, levelAt = (vx, vz, y) => seaLevelAt(y);
  const coasts = [
    ['the open clip', (x) => x < 30, (x) => (x < 32 ? SEA_LEVEL_Y : SEA_LEVEL_Y + (x - 32) * 0.3)],
    ['a channel two tiles wide', (x) => x === 20 || x === 21, (x) => (x >= 20 && x <= 22 ? SEA_LEVEL_Y : SEA_LEVEL_Y + 1)],
  ];
  for (const [name, clipped, ground] of coasts) {
    const grid = flatGrid(T, T, 0), b = new Uint8Array(T * T).fill(DRY);
    for (let z = 0; z < g; z++) for (let x = 0; x < g; x++) grid.positions[(z * g + x) * 3 + 1] = ground(x);
    for (let z = 0; z < T; z++) for (let x = 0; x < T; x++) if (clipped(x)) b[z * T + x] = CLIP_SENTINEL;
    const bed = waterBedOf(grid, b, { tileDim: T, levelAt }), s = bed.sheet;
    let seen = 0;
    for (let i = 0; i < s.positions.length / 3; i += 3) {
      if (!(s.sea[i * 2] > 0)) continue;
      const pos = [s.positions[i * 3], s.positions[i * 3 + 1], s.positions[i * 3 + 2]], depth = [s.depths[i * 2], s.depths[i * 2 + 1]], sea = [s.sea[i * 2], s.sea[i * 2 + 1]];
      const under = i < g * g ? bed.ground.positions[i * 3 + 1] : SEA_LEVEL_Y;
      assert.notEqual(depth[1], Math.fround(NO_BED_DEPTH), `${name}, vertex ${i}: the sea by the clip is no film`);
      for (const wind of [0, 0.5, 1]) for (let time = 0; time < 9; time += 0.61) {
        const v = vertexOf({ pos, depth, sea, swell: swellAmplitude(wind), time });
        assert.ok(v.y >= under + WATER_LIFT - 1e-6, `${name}, vertex ${i}, wind ${wind}: no trough under the ground (${v.y.toFixed(3)} over ${under})`);
        assert.ok(v.meet >= SHORE_MEET, `${name}, vertex ${i}, wind ${wind}: Simple's meet never fades it (${v.meet.toFixed(3)})`);
      }
      seen++;
    }
    assert.ok(seen > 50, `${name}: its clipped vertices (${seen})`);
  }
  let most = 0;
  for (let time = 0; time < 9; time += 0.61) most = Math.max(most, Math.abs(vertexOf({ pos: [30, 10, 40], depth: [3, 3], swell: swellAmplitude(1), time }).y - 10 - WATER_LIFT));
  assert.ok(most > swellAmplitude(1) * 0.5, `a deep bed heaves (${most.toFixed(3)})`);
  for (let time = 0; time < 9; time += 0.61) {
    const open = vertexOf({ pos: [30, 0, 40], open: 1, lift: DW_OCEAN_LOCAL_Y + WATER_LIFT, swell: swellAmplitude(1), time });
    const near = vertexOf({ pos: [30, SEA_LEVEL_Y, 40], sea: [1, 1], swell: swellAmplitude(1), time });
    assert.ok(open.y === near.y && open.grow === 1 && near.grow === 1, `the mod's open sea and the sheet over the clip: one height, the slope whole (${open.y}, ${near.y})`);
  }
  assert.equal(DW_OCEAN_LOCAL_Y, SEA_LEVEL_Y);
  assert.match(hostText('src/scenes/world.js'), /renderer\.drawSeaSurfaces\(_dwSurfaceList, deepWaters\.oceanLocalY \+ WATER_LIFT, /, 'from above the mod\'s top at the sheets\' lift');
});

test('WATER-SHORE the water program reads its shore off the field: the cut, over the clip the mod\'s floor with a copy and the open sea\'s depth without, its swell, its underside left to the mod; the sea under the mod\'s tint (mutants: the field\'s half-tile lattice; the open look\'s channel; the copy\'s path; the clip\'s swell; the tint unread)', () => {
  const fs = waterSurfaceFs('');
  assert.match(fs, /vec4 shoreAt\(\) \{ return textureLod\(uShore, \(2\.0 \* vLocalXZ \/ uTileSize \+ 0\.5\) \/ vec2\(textureSize\(uShore, 0\)\), 0\.0\); \}/);
  assert.match(fs, /vec4 sh = uShoreOn == 1 \? shoreAt\(\) : vec4\(0\.0\);\n\s+float cut = uShoreOn == 1 \? sh\.r \* 2\.0 - 1\.0 : vCut;/);
  assert.match(fs, /edge \*= 1\.0 - smoothstep\(0\.025, 0\.065, sh\.a \* 0\.500\);/, 'the bank\'s rise ends the water short of the ground\'s own line');
  assert.match(fs, /float open = uOpen == 1 \? 1\.0 : \(uShoreOn == 1 \? shoreAt\(\)\.b : vSea\.x\);/);
  assert.equal(OPEN_PATH, 60);
  assert.match(fs, /float bedPath = uOpen == 1 \? 0\.0 : \(mix\(vDepth\.y, 60\.0, uSceneOn == 1 \? 0\.0 : offshore\) \+ 0\.02\) \/ slant;/, 'the bed\'s path: without a copy the open sea\'s over the clip, with one the mod\'s floor as its own sheet reads it');
  assert.match(fs, /float path = uOpen == 1 \? 60\.0 : bedPath;/);
  assert.match(fs, /path = max\(bedD - here, bedPath\);/, 'with a copy, the scene\'s measure');
  assert.match(fs, /float vdepth = uSceneOn == 1 \? path \* slant : mix\(vDepth\.y, 60\.0, offshore\);/);
  assert.match(fs, /body = textureLod\(uTileArr, vec3\(0\.5, 0\.5, 0\.0\), 8\.0\)\.rgb \* uTint \* mix\(vec3\(1\.0\), uOpenColor, vSea\.y\);/);
  assert.match(fs, /if \(\(uOpen == 1 \|\| vSea\.x > 0\.5\) && uCamPos\.y - vWorldPos\.y \+ 0\.02 < 0\.0\) discard;/);
  assert.match(WATER_SURFACE_VS, /layout\(location=3\) in vec2 aSea;/);
  assert.match(WATER_SURFACE_VS, /vec2 sea = uOpen == 1 \? vec2\(0\.0\) : aSea;/, 'the open sea\'s sheets bind their uvs on 2 and nothing on 3');
  assert.match(WATER_SURFACE_VS, /float heave = uOpen == 1 \? 0\.0 : smoothstep\(0\.0, 2\.500, aDepth\.x\);\n\s*float grow = uOpen == 1 \? 1\.0 : max\(heave, sea\.x\);/);
  // the lattice: a texel a half tile, its centre on the point - run on the evaluator
  const seen = [];
  const f = glslFunctions(`in vec2 vLocalXZ;\nuniform float uTileSize;\nuniform sampler2D uShore;\n${fs.slice(fs.indexOf('vec4 shoreAt()'), fs.indexOf('// the eye\'s distance'))}`, {
    vLocalXZ: [6.4 * 3.5, 6.4 * 2], uTileSize: 6.4, textureSize: () => [9, 9], textureLod: (n, uv) => { seen.push(uv); return [0, 0, 0, 1]; },
  });
  f.shoreAt();
  assert.deepEqual(seen[0].map((v) => +(v * 9).toFixed(6)), [7.5, 4.5], 'tile (3.5, 2): lattice point (7, 4), its texel\'s centre');
});

test('WATER-SHORE the ground under the water takes the same field: a shore\'s two kinds meet on it, the silt follows it - a whole water tile\'s art silt whole as before, a dry tile silted where the field says wet; off, the tiles\' own lines (mutants: the kinds\' field unread; the silt\'s field unread; the silt on a whole water tile\'s field)', () => {
  const wet = { v: 0.8 };
  const src = `uniform sampler2DArray uTileArr;\n${EDGE_NOISE_GLSL}\n${groundWanderGlsl()}\n${groundKindsGlsl()}\n${shoreGlsl()}\n${WATER_BED_GLSL}`;
  const bind = { uGroundEdge: 1, uWaterBed: 1, uShoreOn: 1, uSnowArr: [0, 0, 0, 0], textureSize: () => [257, 257], textureLod: () => [0, 1 - wet.v, 0, 1], textureGrad: () => [0, 0, 0, 0] };
  const words = packWaterMask(WATER_DRAW_MASK_TABLE);
  bind.uBedMask = [0, 1, 2, 3, 4, 5, 6, 7].map((i) => [...words.slice(4 * i, 4 * i + 4)]);
  const bed = glslFunctions(src, bind);
  const smooth = (a, b, x) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };
  assert.equal(bed.shoreWet([3.2, 4.7]), 0.8, 'the field\'s g read as the bed\'s water');
  const edge = BYTE.get(1 | 2), p = [70.3, 20.6];   // a shore, water at its south corners
  assert.ok(groundKindsOf(edge));
  const k = bed.bedCover(edge, [0.3, 0.6], p, [0.3, 0.6, edge >> 2], [0.01, 0], [0, 0.01], 0, true)[0];
  assert.ok(Math.abs(k - smooth(0.3, 0.7, 0.8 - groundEdgeWander(...p))) < 1e-9, 'a blended shore: the silt on the field, less the wander');
  wet.v = 0.2;
  assert.equal(bed.bedCover(0, [0.5, 0.5], p, [0.5, 0.5, 0], [0.01, 0], [0, 0.01], 0, false)[0], 1, 'a whole water tile\'s art: silt whole, wherever the field draws the line');
  wet.v = 0.8;
  assert.ok(bed.bedCover(DRY, [0.5, 0.5], p, [0.5, 0.5, 2], [0.01, 0], [0, 0.01], 0, false)[0] > 0.9, 'a dry tile the field calls wet: silted under the water');
  bed.globals.uShoreOn = 0;
  assert.deepEqual(bed.bedCover(DRY, [0.5, 0.5], p, [0.5, 0.5, 2], [0.01, 0], [0, 0.01], 0, false), [0, 0], 'off: a dry tile is no bed');
  // the kinds
  const tables = /const mat2 ROT\[4\] = mat2\[4\]\([\s\S]*?\);\nconst vec2 TRANS\[4\] = vec2\[4\]\([\s\S]*?\);/.exec(EL_TERRAIN_FS)[0];
  const ge = glslFunctions(`uniform highp usampler2D uTilemap;\nuniform sampler2DArray uTileArr;\n${tables}\n${roadEdgeGlsl('')}\n${groundEdgeGlsl('')}`, { ...bind, uRoadEdge: 1 });
  const A = { value: 0 }, B = { value: 0 }, S = { value: 0 };
  assert.equal(ge.groundMix(edge, [0.3, 0.6], p, A, B, S), true);
  assert.ok(Math.abs(S.value - smooth(0.5 - GROUND_EDGE.soft, 0.5 + GROUND_EDGE.soft, 0.2 + groundEdgeWander(...p))) < 1e-9, 'a shore\'s land on the field\'s dry share');
  ge.globals.uShoreOn = 0;
  ge.groundMix(edge, [0.3, 0.6], p, A, B, S);
  assert.ok(Math.abs(S.value - smooth(0.5 - GROUND_EDGE.soft, 0.5 + GROUND_EDGE.soft, 0.6 + groundEdgeWander(...p))) < 1e-9, 'off: the tile\'s own corners');
});

test('WATER-SHORE the renderer: a sheet\'s fields an RGBA8 texture on their own unit, read bilinear, known by the tilemap its ground draws with and freed with the sheet; the terrain\'s sheets take the sea\'s tint as the open sea does; the ground binds its water\'s fields under the enhanced water alone (mutants: the fields unregistered; the ground blind to them; the tint unsent)', () => {
  const calls = [], texs = [];
  const gl = new Proxy({}, { get: (_, k) => (k === 'createTexture' ? () => { const t = { id: texs.length }; texs.push(t); return t; } : typeof k === 'string' && /^[A-Z_0-9]+$/.test(k) ? k : (...a) => { calls.push([k, ...a]); return {}; }) });
  const r = Object.create(Renderer.prototype);
  Object.assign(r, { gl, _shoreOf: new WeakMap(), _bindVao() {}, _activeTexture(u) { calls.push(['active', u]); } });
  const ground = { tilemap: 1 }, shore = { w: 3, h: 3, data: new Uint8Array(36) };
  const sheet = r.createWaterSheet({ positions: new Float32Array(3), depths: new Float32Array(2), cut: new Float32Array(1), sea: new Float32Array(2), shore, indices: new Uint32Array(3) }, ground);
  assert.equal(r._shoreOf.get(ground), sheet.shore, 'known by its ground\'s tilemap');
  assert.ok(calls.some((c) => c[0] === 'texImage2D' && c[3] === 'RGBA8' && c[4] === 3 && c[5] === 3 && c[7] === 'RGBA' && c[8] === 'UNSIGNED_BYTE'));
  assert.ok(calls.some((c) => c[0] === 'texParameteri' && c[2] === 'TEXTURE_MAG_FILTER' && c[3] === 'LINEAR'));
  assert.ok(calls.some((c) => c[0] === 'active' && c[1] === 'TEXTURE0' + WATER_SHORE_UNIT), 'made on its own unit');
  assert.ok(calls.some((c) => c[0] === 'vertexAttribPointer' && c[1] === 3 && c[2] === 2), 'attribute 3: the sea\'s two marks');
  r.destroyWaterSurface(sheet);
  assert.equal(r._shoreOf.get(ground), undefined, 'freed with the sheet');
  assert.ok(calls.some((c) => c[0] === 'deleteTexture' && c[1] === sheet.shore));
  const src = read('src/render/renderer.js');
  assert.match(src, /this\._bindShore\(this\.waterBed \? this\._shoreOf\.get\(tilemapTex\) \?\? null : null, this\.tUShoreOn, null\);/, 'the ground: its water\'s fields under the enhanced water');
  assert.match(src, /this\._bindShore\(surface\.shore \?\? null, L\.shoreSwitch, L\);/, 'each sheet its own; the open sea\'s none');
  assert.match(src, /gl\.uniform3f\(L\.openColor, sea \? sea\[0\] : 1, sea \? sea\[1\] : 1, sea \? sea\[2\] : 1\);/, 'the terrain\'s sheets: the sea\'s tint, white with none');
  assert.equal(WATER_SHORE_UNIT, 26);
  const fixed = [...src.matchAll(/([A-Z_]+_UNIT) = (\d+)/g)].concat([...read('src/render/waterSurface.js').matchAll(/([A-Z_]+_UNIT) = (\d+)/g)]);
  assert.ok(!fixed.some(([, n, u]) => n !== 'WATER_SHORE_UNIT' && Number(u) === WATER_SHORE_UNIT), 'its unit no other\'s');
});

test('WATER-SHORE the hosts: from above, a coastal pixel\'s sea is its own sheet\'s - Deep Waters\' top drawn where no sheet stands (a hidden pixel\'s, the classic water, under the sea); the terrain\'s sheets in the mod\'s tint; every sheet made with its ground\'s tilemap (mutants: the top over the sheet; the tint unpassed)', () => {
  const w = hostText('src/scenes/world.js');
  assert.match(w, /if \(\(cells \|\| p\._visible\) && h\?\.surface && !\(waterOn && !f\.underwater && p\.water && !p\.deepWaters\.hide\)\) _dwSurfaceList\.push\(\{ h, model: p\._pixelMatrix \}\);/);
  assert.equal((w.match(/drawWaterSurfaces\(_waterRows, n, 6\.4, (?:wu|_waterU), TERRAIN_TILE_DIM, _dwFrame\?\.look\.topColor\);/g) ?? []).length, 2, 'the frame\'s water and the street frame\'s');
  assert.equal((w.match(/createWaterSheet\([^)]*\)/g) ?? []).filter((c) => !/, (?:p\.)?tilemapTex\)$/.test(c)).length, 0, 'every sheet with its ground\'s tilemap');
  assert.match(read('src/scenes/exterior.js'), /renderer\.createWaterSheet\(townBed\.sheet, tilemapTex\)/);
});

test('WATER-SHORE the page: the arc says how a shore is drawn now - the smoothed line, the rounded bank, the open sea over the clip, the cap\'s coast on its share - and names the departure from Iliac Puddle No More', () => {
  const arc = read('bible/07-Rendering/Water-Arc.md').replace(/\s+/g, ' ');
  const how = arc.slice(arc.indexOf('## How it works'), arc.indexOf('## Rules'));
  for (const said of ['**The shore is a curve, never a tile\'s edge.**', '`shoreMap`', '`SHORE_SIGMA`', '**A bank is rounded.**', '`RISE_FADE`', '`OPEN_PATH`', '**The cap\'s coast is a curve** (`COAST_EDGE`)', '`COAST_CUT.share`', '`COAST_CUT.deep`', '`OFFSHORE_RAMP`', '`NO_BED_DEPTH`', 'the swell is slope only'])
    assert.ok(how.includes(said), said);
  assert.ok(arc.slice(arc.indexOf('## Daggerfall Unity')).includes('its Top Color tints the near sheet\'s sea'));
  assert.ok(arc.includes('`test/world/water/watershore.test.js`'));
});
