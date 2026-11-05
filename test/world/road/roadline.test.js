// A road drawn by its own line, not its tiles (world/road/roadLine.js, render/roadEdgeGlsl.js) - on the painters' own
// tilemaps, the law in JS, its twin in GLSL through test/glsl.mjs, the renderer's texture and the wiring.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { glslFunctions } from '../../glsl.mjs';
import { ROAD_LINE, LINE_FAR, LINE_DIRT, LINE_PAVING, lineByte, paintedKind, roadLineBytes, roadLineField, roadLineAt, roadLineWander, emptyRoadLine, stampStreets, stampWays, WAY_HALF_LEAST, groundByteOf, grassOnRoad } from '../../../src/world/road/roadLine.js';
import { paintTownWays } from '../../../src/world/road/townWays.js';
import { roadEdgeGlsl } from '../../../src/render/roadEdgeGlsl.js';
import { EL_TERRAIN_FS } from '../../../src/render/enhancedLighting.js';
import { withLine, Renderer } from '../../../src/render/renderer.js';
import { paintRoads } from '../../../src/world/road/roadPainter.js';
import { assignTiles, marchTile } from '../../../src/world/terrain/terrainTiles.js';
import { convertTilemap, convertTile } from '../../../src/world/terrain/terrainSurface.js';
import { DIR } from '../../../src/world/road/roadNetwork.js';

const read = (p) => readFileSync(new URL(`../../../${p}`, import.meta.url), 'utf8');
const D = 128, TD = 129, GRASS = 2, DIRT = 1, WATER = 0;

/** A pixel the Bay's painter paints over grass (a dirt patch at its south-west): its converted bytes, the painters' mask,
 *  its corners as classified and as they stand. */
function painted({ road = 0, track = 0, curve = null, patch = [10, 30, 90, 110] } = {}) {
  const natural = new Uint8Array(TD * TD).fill(GRASS);
  for (let y = patch[2]; y < patch[3]; y++) for (let x = patch[0]; x < patch[1]; x++) natural[x + y * TD] = DIRT;
  const corners = natural.slice(), tilemap = new Uint8Array(D * D), paths = new Uint8Array(D * D);
  paintRoads(corners, tilemap, curve ? curve['0,0'] ?? 0 : road, track, null, TD, { paths, curve: curve ? { px: 0, py: 0, byteAt: (kind, x, y) => (kind === 'roads' ? curve[`${x},${y}`] ?? 0 : 0) } : null });
  assignTiles(corners, tilemap, true);
  return { tiles: convertTilemap(tilemap), paths, natural, corners };
}
/** Where a line's field crosses 0 walking from `from` along `dir` (tiles), to a hundredth of a tile; null if never. */
function crossing(line, ch, from, dir, reach = 4) {
  let last = roadLineField(line, from[0], from[1])[ch];
  for (let t = 0.01; t <= reach; t += 0.01) {
    const v = roadLineField(line, from[0] + dir[0] * t, from[1] + dir[1] * t)[ch];
    if ((last < 0) !== (v < 0)) return t;
    last = v;
  }
  return null;
}

test('ROAD-LINE nothing painted, no line; a painted pixel\'s tiles never move - the Bay\'s stay Basic Roads\' to the byte; a texture with none reads as no line near (mutants: the null, a write to the tiles)', () => {
  const bare = painted();
  assert.equal(roadLineBytes(bare), null);
  const p = painted({ road: DIR.N | DIR.S | DIR.E }), before = p.tiles.slice();
  const line = roadLineBytes(p);
  assert.ok(line instanceof Uint32Array && line.length === D * D * 3);
  assert.deepEqual(p.tiles, before, 'the bytes are the painter\'s');
  assert.ok(LINE_FAR === lineByte(ROAD_LINE.near) && lineByte(4) === 0 && lineByte(0) === 128 && lineByte(-4) === 255 && 1 <= LINE_FAR, 'a texture with no lines - its other words 0, 0, 1 - reads as none near');
});

test('ROAD-LINE a straight Basic Road is its tiles\' own band, its edges where its tiles\' are; past them no paving (mutants: the paving unraised, the band\'s sign, the distance\'s scale)', () => {
  const p = painted({ road: DIR.N | DIR.S }), line = /** @type {Uint32Array} */ (roadLineBytes(p));
  for (let y = 10; y < 118; y += 0.37) {
    assert.ok(roadLineAt(line, 64, y).paved > 0.99, `its middle paved at y ${y.toFixed(2)}`);
    assert.ok(roadLineAt(line, 61.5, y).paved < 0.01 && roadLineAt(line, 66.5, y).paved < 0.01, 'off it, the ground');
    const west = crossing(line, 'paved', [64, y], [-1, 0]), east = crossing(line, 'paved', [64, y], [1, 0]);
    assert.ok(Math.abs(64 - /** @type {number} */ (west) - 63) < 0.08 && Math.abs(64 + /** @type {number} */ (east) - 65) < 0.08, `its edges at its tiles' (63 and 65): ${64 - west}, ${64 + east}`);
  }
});

test('ROAD-LINE a diagonal is a straight band, not its tiles\' stairs: the edge\'s offset from the line holds within a few hundredths of a tile down its length, where its tiles step half a tile (mutants: the flank\'s half, the flank whole, the smoothing)', () => {
  const p = painted({ road: DIR.NE | DIR.SW }), line = /** @type {Uint32Array} */ (roadLineBytes(p));
  const across = [Math.SQRT1_2, -Math.SQRT1_2], offsets = [];
  for (let s = 30; s < 98; s += 0.29) offsets.push(/** @type {number} */ (crossing(line, 'paved', [s + 0.5, s + 0.5], across)));
  const lo = Math.min(...offsets), hi = Math.max(...offsets), mean = offsets.reduce((a, v) => a + v, 0) / offsets.length;
  assert.ok(offsets.every((v) => v !== null) && hi - lo < 0.12, `its edge ${lo.toFixed(3)}..${hi.toFixed(3)} tiles off its line`);
  assert.ok(Math.abs(mean - Math.SQRT1_2) < 0.1, `its half width a flank's half past the paving's diagonal (${mean.toFixed(3)} of ${Math.SQRT1_2.toFixed(3)})`);
  // its tiles: the paving's own cells step a whole tile down the same walk
  const stepped = [];
  for (let s = 30; s < 98; s += 0.29) {
    let t = 0;
    while (paintedKind(p.tiles[Math.floor(s + 0.5 - t * Math.SQRT1_2 * -1) * 0 + Math.floor(s + 0.5 - t * Math.SQRT1_2) * D + Math.floor(s + 0.5 + t * Math.SQRT1_2)], true) === 'paved') t += 0.01;
    stepped.push(t);
  }
  assert.ok(Math.max(...stepped) - Math.min(...stepped) > 0.5, 'its tiles stair-step');
});

test('ROAD-LINE a road its tiles lay in whole steps - a gate road\'s, a ring\'s, a town\'s - is smoothed to its line: two wide, one up for two across, its edge holds within a quarter tile of a straight line where its tiles step a whole one (mutants: the smoothing)', () => {
  const natural = new Uint8Array(TD * TD).fill(GRASS), tiles = new Uint8Array(D * D).fill(GRASS << 2);
  for (let x = 10; x < 118; x++) { const y = 30 + Math.floor((x - 10) / 2); for (const dy of [0, 1]) tiles[(y + dy) * D + x] = LINE_PAVING << 2; }
  const line = /** @type {Uint32Array} */ (roadLineBytes({ tiles, paths: null, natural, corners: natural })), len = Math.hypot(1, 2), nrm = [-2 / len, 1 / len];
  const offsets = [];
  for (let x = 20; x < 108; x += 0.23) offsets.push(/** @type {number} */ (crossing(line, 'paved', [x + 0.5, 30 + (x - 10) / 2 + 1.25], nrm)));
  const spread = Math.max(...offsets) - Math.min(...offsets);
  assert.ok(offsets.every((v) => v !== null) && spread < 0.25, `its edge within ${spread.toFixed(3)} tiles of a line`);
});

test('ROAD-LINE a one-tile track is drawn whole down its middle, a dirt strip about a tile wide, with no hole however the edge wanders (mutants: the track unread, its corners\' side, the dirt smoothed as the paving)', () => {
  const p = painted({ track: DIR.N | DIR.S }), line = /** @type {Uint32Array} */ (roadLineBytes(p));
  let least = 1, wide = 0, n = 0;
  for (let y = 4; y < 124; y += 0.07) {
    least = Math.min(least, roadLineAt(line, 64, y).dirt);
    const w = /** @type {number} */ (crossing(line, 'dirt', [64, y], [1, 0])) + /** @type {number} */ (crossing(line, 'dirt', [64, y], [-1, 0]));
    wide += w; n++;
    assert.ok(roadLineAt(line, 62, y).dirt < 0.01 && roadLineAt(line, 66, y).dirt < 0.01);
  }
  assert.ok(least > 0.97, `its middle dirt all the way (${least.toFixed(3)})`);
  assert.ok(Math.abs(wide / n - 1) < 0.15, `about a tile wide (${(wide / n).toFixed(2)})`);
  assert.equal(roadLineAt(line, 64, 60).paved, 0, 'a track is no paving');
});

test('ROAD-LINE a thin strip is one line: a diagonal track and a diagonal staircase of one-wide paving drawn continuous down their length, never beads at their corners; a lone paving tile a disc (mutants: no skeleton; the track\'s corners unjoined; a thick pair joined)', () => {
  // the most of a channel across a short window square to the line, at each step along it: a bead's gap shows as a dip
  const leastAlong = (line, ch, from, to, steps = 400) => {
    let least = 1;
    for (let k = 0; k <= steps; k++) {
      const t = k / steps, x = from[0] + (to[0] - from[0]) * t, y = from[1] + (to[1] - from[1]) * t;
      let most = 0;
      for (let s = -0.6; s <= 0.6; s += 0.05) most = Math.max(most, roadLineAt(line, x + s * 0.7071, y - s * 0.7071)[ch]);
      least = Math.min(least, most);
    }
    return least;
  };
  const track = painted({ track: DIR.NE | DIR.SW }), trackLine = /** @type {Uint32Array} */ (roadLineBytes(track));
  // the track's own line: its dirt's middle at the pixel's centre and out along the diagonal
  assert.ok(leastAlong(trackLine, 'dirt', [24, 24], [104, 104]) > 0.9, `the diagonal track whole (${leastAlong(trackLine, 'dirt', [24, 24], [104, 104]).toFixed(2)})`);
  const raw = new Uint8Array(D * D).fill(GRASS), corners = new Uint8Array(TD * TD).fill(GRASS);
  for (let k = 0; k < 20; k++) raw[(30 + k) * D + 30 + k] = LINE_PAVING;   // a staircase of single tiles, corner to corner
  raw[90 * D + 90] = LINE_PAVING;                                          // and a tile alone
  const stair = /** @type {Uint32Array} */ (roadLineBytes({ tiles: convertTilemap(raw), paths: null, natural: corners, corners }));
  assert.ok(leastAlong(stair, 'paved', [30.5, 30.5], [49.5, 49.5]) > 0.9, `the paving staircase whole (${leastAlong(stair, 'paved', [30.5, 30.5], [49.5, 49.5]).toFixed(2)})`);
  assert.ok(roadLineAt(stair, 90.5, 90.5).paved > 0.9 && roadLineAt(stair, 90.5, 91.2).paved < 0.1, 'a lone tile a disc at its middle');
  // a worn way of whole dirt tiles corner to corner (a track's way into a town): one line too
  const worn = new Uint8Array(D * D).fill(GRASS), wornPaths = new Uint8Array(D * D);
  for (let k = 0; k < 20; k++) { worn[(70 + k) * D + 20 + k] = LINE_DIRT; wornPaths[(70 + k) * D + 20 + k] = 1; }
  const way = /** @type {Uint32Array} */ (roadLineBytes({ tiles: convertTilemap(worn), paths: wornPaths, natural: corners, corners }));
  assert.ok(leastAlong(way, 'dirt', [20.5, 70.5], [39.5, 89.5]) > 0.9, `the worn way whole (${leastAlong(way, 'dirt', [20.5, 70.5], [39.5, 89.5]).toFixed(2)})`);
  // a wide area is the smoothing's: its edge where its tiles' are, no skeleton bulging past it
  const square = new Uint8Array(D * D).fill(GRASS);
  for (let y = 60; y < 70; y++) for (let x = 60; x < 70; x++) square[y * D + x] = LINE_PAVING;
  const plaza = /** @type {Uint32Array} */ (roadLineBytes({ tiles: convertTilemap(square), paths: null, natural: corners, corners }));
  assert.ok(roadLineAt(plaza, 65, 65).paved > 0.9 && roadLineAt(plaza, 65, 71).paved < 0.05, 'a square\'s middle paved, nothing a tile past its edge');
});

test('ROAD-LINE a strip\'s end is rounded, never lost: a one-wide lane of paving drawn to its last tile, a two-wide road\'s end a cap within half a tile of its tiles\' (mutant: the end kept unread)', () => {
  const lineOf = (tiles) => {
    const raw = new Uint8Array(D * D).fill(GRASS), paths = new Uint8Array(D * D), corners = new Uint8Array(TD * TD).fill(GRASS);
    for (const [x, y] of tiles) { raw[x + y * D] = LINE_PAVING; paths[x + y * D] = 1; }
    return /** @type {Uint32Array} */ (roadLineBytes({ tiles: convertTilemap(raw), paths, natural: corners, corners }));
  };
  const one = [], two = [];
  for (let x = 40; x < 60; x++) { one.push([x, 30]); two.push([x, 60], [x, 61]); }
  const lane = lineOf(one), road = lineOf(two);
  assert.ok(roadLineAt(lane, 40.5, 30.5).paved > 0.9 && roadLineAt(lane, 59.5, 30.5).paved > 0.9, 'a lane\'s end tiles drawn');
  assert.ok(roadLineAt(lane, 50.5, 30.5).paved > 0.9 && roadLineAt(lane, 39.5, 30.5).paved < 0.1, 'its middle, and nothing past it');
  assert.ok(roadLineAt(road, 40.3, 61).paved > 0.5 && roadLineAt(road, 40.6, 60.5).paved > 0.5 && roadLineAt(road, 40.6, 61.5).paved > 0.5, 'a road\'s end a round cap: down its middle to within a quarter tile of its tiles\' end');
});

test('ROAD-LINE the ground under a painted tile is the march of the corners the land had before any road wore them, its water as it stands; an unpainted tile is its own (mutants: the worn corners read, the water dropped, the plus one)', () => {
  const p = painted({ road: DIR.N | DIR.S, track: DIR.E | DIR.W });
  for (const k of [63 + 20 * TD, 64 + 20 * TD, 63 + 21 * TD, 64 + 21 * TD]) p.corners[k] = WATER;   // a tile's corners the waters took after the paint
  p.corners[64 + 30 * TD] = DIRT;   // a corner a road wore (a shoulder, a worn way): the land under it was grass
  const line = /** @type {Uint32Array} */ (roadLineBytes(p)), wetCorners = [63 + 20 * TD, 64 + 20 * TD, 63 + 21 * TD, 64 + 21 * TD], c = (k, wet) => (wet.includes(k) ? WATER : p.natural[k]);
  let paintedTiles = 0;
  for (let y = 0; y < D; y++) for (let x = 0; x < D; x++) {
    const i = y * D + x, k0 = y * TD + x, kind = paintedKind(p.tiles[i], !!p.paths[i]);
    if (!kind) { assert.equal(line[i * 3], 0, `${x},${y} its own ground`); continue; }
    paintedTiles++;
    const wet = wetCorners;
    assert.equal(line[i * 3], convertTile(marchTile(c(k0, wet), c(k0 + 1, wet), c(k0 + TD, wet), c(k0 + TD + 1, wet))) + 1, `${x},${y} the land under it`);
  }
  assert.ok(paintedTiles > 300);
  assert.equal(line[(20 * D + 63) * 3] - 1, convertTile(marchTile(WATER, WATER, WATER, WATER)), 'water under the paving kept');
  assert.notEqual(line[(20 * D + 63) * 3] - 1, convertTile(marchTile(GRASS, GRASS, GRASS, GRASS)));
  assert.equal(line[(30 * D + 64) * 3] - 1, convertTile(marchTile(GRASS, GRASS, GRASS, GRASS)), 'a worn corner the land\'s own');
  assert.equal(paintedKind((7 << 2), true), null, 'a river\'s bank is no track');
  assert.equal(paintedKind((LINE_DIRT << 2), false), null, 'the land\'s own dirt is no track');
});

/** GLSL's ROT and TRANS, read off the lane's program. */
const tables = (() => {
  const m = /const mat2 ROT\[4\] = mat2\[4\]\(([\s\S]*?)\);\nconst vec2 TRANS\[4\] = vec2\[4\]\(([\s\S]*?)\);/.exec(EL_TERRAIN_FS);
  const nums = (s) => [...s.matchAll(/-?\d+\.\d+/g)].map((x) => Number(x[0]));
  const r = nums(m[1]), t = nums(m[2]);
  return { src: m[0], ROT: [0, 1, 2, 3].map((k) => r.slice(4 * k, 4 * k + 4)), TRANS: [0, 1, 2, 3].map((k) => t.slice(2 * k, 2 * k + 2)) };
})();
const colourOf = (d, l) => { const R = tables.ROT[d & 3], T = tables.TRANS[d & 3]; return [R[0] * l[0] + R[2] * l[1] + T[0], R[1] * l[0] + R[3] * l[1] + T[1], (d >> 2) / 64]; };
const fract = (v) => v - Math.floor(v);
const mixv = (a, b, s) => a.map((v, k) => v + (b[k] - v) * s);

test('ROAD-LINE the GLSL is the JS: the field read off the texture\'s words, the wander, the shares, and the road drawn - the ground under a painted tile at its own turn, the dirt and the paving over it at their shares; a tile with no line near keeps ROAD-LOOK, a water tile its water; off, the tile alone (mutants: any term of either side; the sample\'s byte; the near test)', () => {
  const chunk = `uniform highp usampler2D uTilemap;\nuniform sampler2DArray uTileArr;\n${tables.src}\n${roadEdgeGlsl('')}`;
  for (const [name, p] of Object.entries({ road: painted({ road: DIR.N | DIR.S | DIR.NE }), track: painted({ track: DIR.E | DIR.W | DIR.SW }), curve: painted({ curve: { '0,0': DIR.NE | DIR.W, '1,-1': DIR.SW, '-1,0': DIR.E } }), patch: painted({ road: DIR.N | DIR.S, patch: [55, 64, 40, 90] }) })) {
    const line = /** @type {Uint32Array} */ (roadLineBytes(p)), texels = withLine(p.tiles, line);
    const fns = glslFunctions(chunk, {
      uRoadEdge: 1,
      texelFetch: (_s, c) => { const i = (Math.min(D - 1, Math.max(0, c[1])) * D + Math.min(D - 1, Math.max(0, c[0]))) * 4; return [texels[i], texels[i + 1], texels[i + 2], texels[i + 3]]; },
      textureGrad: (_s, q) => [q[0], q[1], q[2] / 64, 1],
    });
    let drawn = 0;
    for (let y = 2.13; y < 126; y += 1.37) for (let x = 40.07; x < 90; x += 0.31) {
      const f = roadLineField(line, x, y), g = fns.rlField([x, y]);
      assert.ok(Math.abs(g[0] - f.paved) < 1e-9 && Math.abs(g[1] - f.dirt) < 1e-9, `${name} field at ${x.toFixed(2)}, ${y.toFixed(2)}`);
      assert.ok(Math.abs(fns.rlWander([x, y]) - roadLineWander(x, y)) < 1e-12);
      const cx = Math.floor(x), cy = Math.floor(y), i = cy * D + cx, d = p.tiles[i], me = [texels[i * 4], texels[i * 4 + 1], texels[i * 4 + 2], texels[i * 4 + 3]];
      const bytes = [...[me[2], me[3]].flatMap((w) => [w & 255, (w >>> 8) & 255, (w >>> 16) & 255, w >>> 24])];
      const near = me[1] !== 0 || Math.max(...bytes) > LINE_FAR;
      assert.equal(fns.rlNear(me), near);
      if (!near) {
        assert.equal(fns.roadTrod(d, [x, y]), 0, 'no line: no snow shed');
        continue;
      }
      drawn++;
      const sh = roadLineAt(line, x, y), own = colourOf(d, [fract(x), fract(y)]);
      let want = me[1] ? colourOf(me[1] - 1, [fract(x), fract(y)]) : own;
      if (sh.dirt > 0) want = mixv(want, [fract(x), fract(y), LINE_DIRT / 64].map((v) => v * ROAD_LINE.packed), sh.dirt);   // packed earth
      if (sh.paved > 0) want = mixv(want, [fract(x), fract(y), LINE_PAVING / 64], sh.paved);
      const got = fns.roadEdge(own, d, [x, y], [0.01, 0], [0, 0.01], d & 3);
      assert.ok(Math.hypot(got[0] - want[0], got[1] - want[1], got[2] - want[2]) < 1e-9, `${name} drawn at ${x.toFixed(2)}, ${y.toFixed(2)}: ${got} against ${want}`);
      // in the snow the line is drawn again in the winter set, over the winter picture, at the same shares
      const WINTER = 56, white = [0.5, 0.5, 0.5];
      let wantW = me[1] ? colourOf(me[1] - 1, [fract(x), fract(y)]).map((v, k) => (k === 2 ? v + WINTER / 64 : v)) : white;
      if (sh.dirt > 0) wantW = mixv(wantW, [fract(x), fract(y), (LINE_DIRT + WINTER) / 64].map((v) => v * ROAD_LINE.packed), sh.dirt);
      if (sh.paved > 0) wantW = mixv(wantW, [fract(x), fract(y), (LINE_PAVING + WINTER) / 64], sh.paved);
      const gotW = fns.roadEdgeIn(white, d, [x, y], [0.01, 0], [0, 0.01], d & 3, WINTER);
      assert.ok(Math.hypot(gotW[0] - wantW[0], gotW[1] - wantW[1], gotW[2] - wantW[2]) < 1e-9, `${name} in the snow at ${x.toFixed(2)}, ${y.toFixed(2)}`);
      assert.ok(Math.abs(fns.roadTrod(d, [x, y]) - ROAD_LINE.trod * sh.dirt * (1 - sh.paved)) < 1e-9, 'a track\'s dirt sheds the snow, the paving keeps it');
      assert.ok(Math.abs(fns.roadAmt(d, [x, y]) - sh.paved) < 1e-9, 'the puddles\' paving the line\'s');
    }
    assert.ok(drawn > 200, `${name}: points drawn by the line (${drawn})`);
    // a water tile beside the road keeps its water, however near the line
    const wetAt = (y) => { const i = y * D + 65; return [texels[i * 4], texels[i * 4 + 1], texels[i * 4 + 2], texels[i * 4 + 3]]; };
    if (name === 'road') {
      const wet = (7 << 2) | 1;
      let at = null;
      for (let y = 20.5; y < 110 && !at; y += 0.5) for (let x = 65.01; x < 65.4 && !at; x += 0.02) if (roadLineAt(line, x, y).paved > 0.3) at = [x, y];
      const me = wetAt(Math.floor(at[1]));
      texels[(Math.floor(at[1]) * D + 65) * 4] = wet;
      assert.ok(fns.rlNear([wet, me[1], me[2], me[3]]) && me[1] === 0, 'a line near the water tile, and over it');
      assert.deepEqual(fns.roadEdge([0.2, 0.3, 0.4], wet, at, [0.01, 0], [0, 0.01], 1), [0.2, 0.3, 0.4], 'its water its own');
    }
    // a water tile beside a track sheds no snow, however near the line: the snow on it is its water's
    if (name === 'patch') assert.ok([...Array(D * D).keys()].some((i) => line[i * 3] && ((line[i * 3] - 1) & 3) !== 0), 'a turned ground under the paving');
    fns.globals.uRoadEdge = 0;
    assert.deepEqual(fns.roadEdge([0.2, 0.3, 0.4], p.tiles[60 * D + 64], [64.02, 60.5], [0.01, 0], [0, 0.01], 0), [0.2, 0.3, 0.4], 'off: the tile alone');
    assert.equal(fns.roadTrod(p.tiles[60 * D + 64], [64.02, 60.5]), 0, 'off: the snow as it lies');
  }
});

test('ROAD-LINE in the snow a stamped way\'s dirt sheds it, a water tile under the line none: the snow on it is its water\'s (mutants: the snow shed off the line)', () => {
  const chunk = `uniform highp usampler2D uTilemap;\nuniform sampler2DArray uTileArr;\n${tables.src}\n${roadEdgeGlsl('')}`;
  // a way stamped over unpainted tiles (no ground word), its dirt's distance well inside every sample about (64, 64)
  let byte = 2 << 2;
  const fns = glslFunctions(chunk, {
    uRoadEdge: 1,
    texelFetch: (_s, c) => (Math.abs(c[0] - 64) <= 2 && Math.abs(c[1] - 64) <= 2 ? [byte, 0, 0, 0xffffffff] : [2 << 2, 0, 0, 0]),
    textureGrad: (_s, q) => [q[0], q[1], q[2] / 64, 1],
  });
  assert.ok(Math.abs(fns.roadTrod(byte, [64.5, 64.5]) - ROAD_LINE.trod) < 1e-9, 'grass under the way: the trodden share');
  byte = (7 << 2) | 1;
  assert.equal(fns.roadTrod(byte, [64.5, 64.5]), 0, 'water under it: none');
});

test('ROAD-LINE the renderer\'s texture: with a pixel\'s lines four words a texel - its byte in red, the lines in the rest - written again in place beside them; without, the byte alone, as ever (mutants: the interleave, the format, the write)', () => {
  const bytes = Uint8Array.from({ length: 4 }, (_, i) => 40 + i), line = Uint32Array.from({ length: 12 }, (_, i) => 1000 + i);
  assert.deepEqual([...withLine(bytes, line)], [40, 1000, 1001, 1002, 41, 1003, 1004, 1005, 42, 1006, 1007, 1008, 43, 1009, 1010, 1011]);
  const calls = [];
  const gl = new Proxy({}, { get: (_, k) => (typeof k === 'string' && /^[A-Z0-9_]+$/.test(k) ? k : (...args) => { calls.push([k, ...args]); return k === 'createTexture' ? { tex: calls.length } : undefined; }) });
  const r = Object.create(Renderer.prototype);
  Object.assign(r, { gl, _lineOf: new WeakMap(), _activeTexture() {} });
  const tex = r.uploadTilemapTexture(bytes, 2, line);
  const image = calls.find((c) => c[0] === 'texImage2D');
  assert.deepEqual(image.slice(1, 9), ['TEXTURE_2D', 0, 'RGBA32UI', 2, 2, 0, 'RGBA_INTEGER', 'UNSIGNED_INT']);
  calls.length = 0;
  r.writeTilemapTexture(tex, Uint8Array.of(9, 8, 7, 6), 2);
  const sub = calls.find((c) => c[0] === 'texSubImage2D');
  assert.deepEqual([sub[7], sub[8], [...sub[9]].filter((_, i) => i % 4 === 0)], ['RGBA_INTEGER', 'UNSIGNED_INT', [9, 8, 7, 6]], 'its bytes written beside its lines');
  calls.length = 0;
  const plain = r.uploadTilemapTexture(bytes, 2);
  assert.deepEqual(calls.find((c) => c[0] === 'texImage2D').slice(3, 9), ['R8UI', 2, 2, 0, 'RED_INTEGER', 'UNSIGNED_BYTE']);
  calls.length = 0;
  r.writeTilemapTexture(plain, bytes, 2);
  assert.equal(calls.find((c) => c[0] === 'texSubImage2D')[7], 'RED_INTEGER');
});

test('ROAD-LINE the wiring (by source): the kernel keeps the corners as classified before any road paints, writes the lines after the march and hands them back; the worker transfers them; the build uploads them with its tilemap and keeps them on the pixel (mutants: each seam)', () => {
  const gen = read('src/world/terrain/terrainGen.js');
  // the corners as the land had them: its own, its town's edge marched into it (townEdge.js), before any road paints
  assert.match(gen, /const tileData = generateTileData\([^\n]*\n\s+if \(hasLocation && locationRect\?\.shape && locationRect\.wayBlocks\) takeUpLanes\(tilemap, tileData, locationRect\.mask \?\? null, locationRect\.wayBlocks\);[^\n]*\n\s+if \(hasLocation && locationRect\?\.shape\) townEdgeCorners\(tileData, tilemap, locationRect\.mask \?\? null\);[^\n]*\n\s+const natural = tileData\.slice\(\);/);
  assert.ok(gen.indexOf('const natural = tileData.slice()') < gen.indexOf('paintRoads(tileData'), 'kept before the paint');
  assert.match(gen, /assignTiles\(tileData, tilemap, true\);[\s\S]*const tilemapBytes = convertTilemap\(tilemap\);\n\s+const roadLine = roadLineBytes\(\{ tiles: tilemapBytes, paths, natural, corners: tileData, ways: wayCells \? flattenAt\.ways : null, wayCells \}\) \?\? \(settlement \? emptyRoadLine\(\) : null\);/, 'a settlement\'s pixel has lines to stamp its streets into');
  assert.match(gen, /const wayCells = hasLocation && flattenAt\?\.own && flattenAt\.ways \? new Uint8Array\(tilemap\.length\) : null;[^\n]*\n\s+if \(wayCells\) paintTownWays\(tileData, flattenAt\.ways, \(paths \?\?= new Uint8Array\(tilemap\.length\)\), 129, wayCells\);/, 'a World 2.0 town\'s ways tell the line the tiles they wore');
  assert.match(gen, /return \{ samples, tilemap, positions: grid\.positions, normals: grid\.normals, bed: grid\.bed, tilemapBytes, roadLine,/);
  assert.match(read('src/world/terrain/terrainGenWorker.js'), /if \(out\.roadLine\) transfer\.push\(out\.roadLine\.buffer\);/);
  const build = read('src/scenes/pixelBuild.js');
  assert.match(build, /bed: carved, tilemapBytes, roadLine, avg,/);
  assert.match(build, /renderer\.uploadTilemapTexture\(tilemapBytes, TERRAIN_TILE_DIM, roadLine \?\? null\)/);
  assert.match(build, /roadLine: roadLine \?\? null,/);
  const world = read('src/scenes/world.js');
  assert.match(world, /const byte = groundByteOf\(p, ti\);/, 'a blade reads the land under a painted tile');
  assert.match(world, /if \(grassOnRoad\(p, ti, lx \/ 6\.4, lz \/ 6\.4\)\) return null;/, 'and stands off the road\'s own line');
  assert.match(world, /const rec = groundByteOf\(p, tz \* TERRAIN_TILE_DIM \+ tx\) >> 2;/, 'its root the land\'s colour, not the paving\'s');
});

test('ROAD-LINE a settlement\'s streets stamped exact: a street the paving\'s at its width, a lane the dirt\'s no narrower than the samples carry, round at its bends, the nearer distance kept; stamped again it moves nothing (mutants: the width, the least, the kind, the nearer, the bend, the pad unread)', () => {
  const line = emptyRoadLine(), M = 6.4;
  const moved = stampStreets(line, [{ width: 5, path: [[300, 300], [500, 300], [500, 420]] }, { width: 2, path: [[320, 200], [320, 290]] }]);
  assert.ok(moved > 500);
  for (let e = 320; e < 480; e += 3.3) {
    assert.ok(roadLineAt(line, e / M, 300 / M).paved > 0.99, `the street paved at ${e}`);
    const half = crossing(line, 'paved', [e / M, 300 / M], [0, 1]) * M;
    assert.ok(Math.abs(half - 2.5) < 0.35, `its half width 2.5 m at ${e}: ${half.toFixed(2)}`);
  }
  const corner = crossing(line, 'paved', [500 / M, 300 / M], [Math.SQRT1_2, -Math.SQRT1_2]) * M;
  assert.ok(Math.abs(corner - 2.5) < 0.35, `its bend round, its half width every way (${corner.toFixed(2)})`);
  for (let n = 210; n < 280; n += 3.1) {
    assert.ok(roadLineAt(line, 320 / M, n / M).dirt > 0.99 && roadLineAt(line, 320 / M, n / M).paved === 0, `the lane worn dirt at ${n}`);
    const half = crossing(line, 'dirt', [320 / M, n / M], [1, 0]) * M;
    assert.ok(Math.abs(half - ROAD_LINE.least / 2) < 0.35, `the lane drawn at the least (${half.toFixed(2)})`);
  }
  assert.equal(stampStreets(line, [{ width: 5, path: [[300, 300], [500, 300], [500, 420]] }]), 0, 'stamped again, nothing moves');
  // within its pad: a street ends on the pad's rim, never on the ground past it
  const kept = emptyRoadLine(), pad = [[300, 280], [420, 280], [420, 320], [300, 320]];
  stampStreets(kept, [{ width: 5, path: [[280, 300], [440, 300]], within: pad }]);
  assert.ok(roadLineAt(kept, 360 / M, 300 / M).paved > 0.99, 'on its pad');
  assert.ok(roadLineAt(kept, 290 / M, 300 / M).paved < 0.01 && roadLineAt(kept, 430 / M, 300 / M).paved < 0.01, 'off its pad, none');
  const west = 360 - crossing(kept, 'paved', [360 / M, 300 / M], [-1, 0], 12) * M, east = 360 + crossing(kept, 'paved', [360 / M, 300 / M], [1, 0], 12) * M;
  assert.ok(Math.abs(west - 300) < 0.8 && Math.abs(east - 420) < 0.8, `its ends on the pad's rim (${west.toFixed(2)}, ${east.toFixed(2)})`);
  const far = emptyRoadLine();
  stampStreets(far, [{ width: 6, path: [[100, 100], [200, 100]] }]);
  assert.ok(roadLineAt(far, 150 / M, 160 / M).paved === 0 && roadLineField(far, 150 / M, 160 / M).paved >= 3.5, 'far off it, as far as a byte says');
  // a village's street (`earth`): the dirt's however wide, never the paving
  const village = emptyRoadLine();
  stampStreets(village, [{ width: 6, earth: true, path: [[100, 300], [300, 300]] }]);
  assert.ok(roadLineAt(village, 200 / M, 300 / M).dirt > 0.99 && roadLineAt(village, 200 / M, 300 / M).paved === 0, 'a village\'s street earth');
});

test('ROAD-LINE the grass to the line: a blade reads the land under a painted tile and stands to the road\'s own edge; a tile the line does not draw that a painter marked (a river\'s) stays bare, and a pixel with no lines keeps the painters\' mask (mutants: the ground byte, the share, the river kept, the old mask)', () => {
  const p = painted({ road: DIR.N | DIR.S });
  const line = /** @type {Uint32Array} */ (roadLineBytes(p)), pixel = { roadLine: line, tilemapBytes: p.tiles, paths: p.paths.slice() };
  const ti = 60 * D + 63;
  assert.equal(p.tiles[ti] >> 2, LINE_PAVING);
  assert.equal(groundByteOf(pixel, ti), line[ti * 3] - 1, 'the land under the paving');
  assert.equal(groundByteOf(pixel, 60 * D + 40), p.tiles[60 * D + 40], 'an unpainted tile its own');
  assert.equal(grassOnRoad(pixel, ti, 63.5, 60.5), true, 'on the paving none');
  assert.equal(grassOnRoad(pixel, 60 * D + 61, 61.2, 60.5), false, 'beside it, to its edge');
  assert.equal(grassOnRoad(pixel, 60 * D + 40, 40.5, 60.5), false, 'far off it');
  pixel.paths[60 * D + 30] = 1;
  assert.equal(grassOnRoad(pixel, 60 * D + 30, 30.5, 60.5), true, 'a tile a painter marked that no line draws stays bare');
  const old = { roadLine: null, tilemapBytes: p.tiles, paths: p.paths };
  assert.deepEqual([grassOnRoad(old, ti, 63.5, 60.5), grassOnRoad(old, 60 * D + 40, 40.5, 60.5), groundByteOf(old, ti)], [true, false, p.tiles[ti]], 'no lines: the mask and the tile');
});

test('ROAD-LINE a World 2.0 town\'s ways drawn by their own shapes: a street at its half width and a lane at the least, not as wide as the corners they wore; a field its quad; the plaza a disc of paving; the land under their tiles its own; a tile a painter held before keeps its raster; stamped again nothing moves (mutants: the stamp, the raster, the least, the plaza\'s kind, the field\'s sign, the touched mark, the painter\'s tile)', () => {
  const natural = new Uint8Array(TD * TD).fill(GRASS), corners = natural.slice(), paths = new Uint8Array(D * D), wayCells = new Uint8Array(D * D), tilemap = new Uint8Array(D * D);
  const ways = { streets: [[20, 20, 60, 44, 0.5]], lanes: [[60, 44, 60, 90, 0.1]], squares: [[60, 44, 4]], fields: [[80, 80, 100, 80, 100, 95, 80, 95]] };
  paths[30 * D + 37] = 1;   // a painter's tile under the street (a ford's, a road's)
  paintTownWays(corners, ways, paths, TD, wayCells);
  assignTiles(corners, tilemap, true);
  const tiles = convertTilemap(tilemap), worn = tiles.slice();
  assert.ok(wayCells[44 * D + 60] && wayCells[32 * D + 40] && wayCells[85 * D + 60] && wayCells[87 * D + 90], 'the plaza\'s, the street\'s, the lane\'s and the field\'s tiles told');
  assert.equal(wayCells[30 * D + 37], 0, 'a tile a painter held before is not');
  const line = /** @type {Uint32Array} */ (roadLineBytes({ tiles, paths, natural, corners, ways, wayCells }));
  assert.deepEqual(tiles, worn, 'the tiles never move');
  const grass = convertTile(marchTile(GRASS, GRASS, GRASS, GRASS));
  assert.equal(line[(32 * D + 40) * 3] - 1, grass, 'the land under a worn tile its own');
  // the street: from its middle, square to it, its edge at its half width - not the 0.9 its corners were worn to
  const len = Math.hypot(40, 24), across = [-24 / len, 40 / len], mid = [40, 32];
  for (const side of [1, -1]) {
    const edge = crossing(line, 'dirt', mid, [across[0] * side, across[1] * side], 3);
    assert.ok(edge !== null && Math.abs(edge - 0.5) < 0.08, `the street's edge at its half width (${edge})`);
  }
  assert.ok(roadLineAt(line, mid[0] + across[0] * 0.8, mid[1] + across[1] * 0.8).dirt < 0.01, 'its worn corners never widen it');
  // the lane: at the least the line carries, its middle well inside it
  const laneEdge = crossing(line, 'dirt', [60, 70], [1, 0], 3);
  assert.ok(laneEdge !== null && Math.abs(laneEdge - WAY_HALF_LEAST) < 0.08, `the lane drawn at the least (${laneEdge})`);
  assert.ok(roadLineAt(line, 60, 70).dirt > 0.99, 'its middle whole');
  // the field: dirt to its quad's edge
  assert.ok(roadLineAt(line, 90, 87).dirt > 0.99 && roadLineAt(line, 90, 96.5).dirt < 0.01, 'the field inside, none past it');
  const fieldEdge = crossing(line, 'dirt', [90, 87], [0, 1], 12);
  assert.ok(fieldEdge !== null && Math.abs(fieldEdge - 8) < 0.08, `the field's edge on its quad (${fieldEdge})`);
  // the plaza: paving, round, to its radius
  assert.ok(roadLineAt(line, 60, 44).paved > 0.99 && roadLineAt(line, 60, 44).dirt > 0.99, 'the plaza paved over the ways that meet it');
  for (const [dx, dy] of [[1, 0], [Math.SQRT1_2, Math.SQRT1_2], [0, -1]]) {
    const rim = crossing(line, 'paved', [60 + dx * 2, 44 + dy * 2], [dx, dy], 4);
    assert.ok(rim !== null && Math.abs(rim + 2 - 4) < 0.08, `the plaza's rim at its radius (${rim})`);
  }
  assert.equal(roadLineAt(line, 40, 32).paved, 0, 'a street no paving');
  assert.equal(stampWays(line, ways), 0, 'stamped again, nothing moves');
  // a village's plaza: a disc worn to earth, no paving
  const green = emptyRoadLine();
  stampWays(green, { squares: [[30, 30, 3, 0]] });
  assert.ok(roadLineAt(green, 30, 30).dirt > 0.99 && roadLineAt(green, 30, 30).paved === 0, 'a village\'s plaza earth, no cobbles');
});
