// A law's water (Cyrodiil's rivers and lakes, World 2.0's) is drawn to its own edge, not its tiles': the sheet's cut and
// the bed's own water are the distance from that edge (world/water/streamLevels.js streamShoreAt, world/water/waterLevel.js
// lawShore). Its banks stand flat at the level, so the tiles' votes drew a staircase; the ground is not moved. Mutants:
// tools/mutants/lawshore.json.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { waterBedOf, flatGrid } from '../../../src/world/water/waterBed.js';
import { streamShoreAt, streamLevelAt } from '../../../src/world/water/streamLevels.js';
import { WATER_DRAW_MASK_TABLE } from '../../../src/world/water/waterCorners.js';
import { SHORE_SOFTNESS, WATER_LIFT } from '../../../src/render/waterSurface.js';
import { readBake, BAKE_DIR } from '../../../tools/wg2Bake.mjs';
import { gen2Install, gen2Regions, gen2ShoreAt } from '../../../src/world/gen2/gen2Ground.js';
import { decodeBake } from '../../../src/world/gen2/bakeCodec.js';
import { worldManifest } from '../../../src/world/gen2/manifest.js';
import { setTamrielFit } from '../../../src/world/tamriel/tamrielFrame.js';

const DRY = 2 << 2;
/** The draw's byte for a tile whose water corners are `bits`. */
const BYTE = new Map();
for (let b = 0; b < 256; b++) if (!BYTE.has(WATER_DRAW_MASK_TABLE[b]) && [0, 5, 6, 7, 48, 2].includes(b >> 2)) BYTE.set(WATER_DRAW_MASK_TABLE[b], b);
/** A T x T map marched from a corner's water, as the kernel paints a law's corners. */
const marched = (T, wet) => {
  const b = new Uint8Array(T * T);
  for (let z = 0; z < T; z++) for (let x = 0; x < T; x++) b[z * T + x] = BYTE.get((wet(x, z) ? 1 : 0) | (wet(x + 1, z) ? 2 : 0) | (wet(x, z + 1) ? 4 : 0) | (wet(x + 1, z + 1) ? 8 : 0));
  return b;
};
/** A sheet's cut (r) at a tile coordinate, bilinear as the GPU reads it, -1 wet .. 1 dry. */
const field = (sheet, u, v) => {
  const { w, h, data } = sheet.shore, x = Math.min(w - 1.001, Math.max(0, 2 * u)), z = Math.min(h - 1.001, Math.max(0, 2 * v)), i = Math.floor(x), j = Math.floor(z), fx = x - i, fz = z - j;
  const at = (a, b) => data[(b * w + a) * 4] / 127.5 - 1;
  return (at(i, j) * (1 - fx) + at(i + 1, j) * fx) * (1 - fz) + (at(i, j + 1) * (1 - fx) + at(i + 1, j + 1) * fx) * fz;
};
/** Where the drawn water ends along 240 rays from (cx, cz): the first point the cut calls dry. */
const rays = (sheet, cx, cz, reach) => {
  const out = [];
  for (let k = 0; k < 240; k++) {
    const t = (k / 240) * 2 * Math.PI;
    let r = 0;
    while (r < reach && field(sheet, cx + r * Math.cos(t), cz + r * Math.sin(t)) < 0) r += 1 / 256;
    out.push(r);
  }
  return out;
};
const rms = (a) => Math.sqrt(a.reduce((s, d) => s + d * d, 0) / a.length);

test('LAW-SHORE a lake on a bank flat at its level is drawn to its own ring: the cut the distance from its edge, its line on the ring where the tiles\' votes drew a staircase; a tile the paint left dry inside it (a ford\'s road) keeps its votes; with no law the votes (mutants: the law unread; the ford unguarded)', () => {
  const T = 32, LV = 10, cx = 15.3, cz = 16.1, R = 9.4, away = (vx, vz) => Math.hypot(vx - cx, vz - cz) - R;
  const b = marched(T, (x, z) => away(x, z) < 0);
  const law = waterBedOf(flatGrid(T, T, LV), b, { tileDim: T, levelAt: () => LV, shoreAt: away }).sheet;
  const votes = waterBedOf(flatGrid(T, T, LV), b, { tileDim: T, levelAt: () => LV }).sheet;
  const onLaw = rms(rays(law, cx, cz, 14).map((r) => r - R)), onVotes = rms(rays(votes, cx, cz, 14).map((r) => r - R));
  assert.ok(onLaw < 0.05, `the drawn shore on the law's ring (${onLaw.toFixed(3)} tile off it)`);
  assert.ok(onVotes > 0.08, `the tiles' votes alone off it (${onVotes.toFixed(3)})`);
  // the cut near the shore runs with the distance, its sign the law's
  let near = 0;
  for (let j = 0; j <= 2 * T; j++) for (let i = 0; i <= 2 * T; i++) {
    const d = away(i / 2, j / 2), c = field(law, i / 2, j / 2);
    if (Math.abs(d) < 0.1 || Math.abs(d) > 0.6) continue;
    assert.ok(Math.sign(c) === Math.sign(d) && Math.abs(c) > 0.5 * Math.abs(d), `(${i / 2}, ${j / 2}): the cut ${c.toFixed(3)} at ${d.toFixed(3)} tile`);
    near++;
  }
  assert.ok(near > 40, `the shore's lattice points (${near})`);
  // a ford: a block of tiles inside the ring the paint left to the road, the law's water at its corners - its votes kept
  const ford = new Uint8Array(b);
  for (let z = 14; z <= 18; z++) for (let x = 13; x <= 17; x++) ford[z * T + x] = DRY;
  const fs = waterBedOf(flatGrid(T, T, LV), ford, { tileDim: T, levelAt: () => LV, shoreAt: away }).sheet;
  for (let z = 15; z <= 17; z++) for (let x = 14; x <= 16; x++) assert.ok(field(fs, x + 0.5, z + 0.5) > 2 * SHORE_SOFTNESS, `the ford's tile (${x}, ${z}) dry (${field(fs, x + 0.5, z + 0.5).toFixed(3)})`);
});

test('LAW-SHORE World 2.0: a region\'s shore distance - a river\'s from its channel\'s edge, a lake\'s over its ground\'s slope, the nearer where both are - is under 0 exactly where its water is, a river\'s mouth into a lake too, and a metre inside a lake\'s shore reads a metre or so (the ground\'s own curve); the stream\'s source reads it where the region holds the ground, and none on the Bay (mutants: the channel\'s half; the slope unread)', () => {
  const fit = worldManifest().fit;
  setTamrielFit(fit);
  let river = 0, agree = 0, seen = 0, shoreChecked = 0, hold = null, mouths = 0;
  try {
    for (const id of ['blackmarsh-test', 'hammerfell-test']) {
      const bytes = readBake(`${BAKE_DIR}/${id}.wg2.gz`), R = decodeBake(bytes).header.rect;
      gen2Install([bytes], fit);
      const r = gen2Regions()[0];
      for (let py = R.y + 12; py < R.y + R.h - 12; py += 3)
        for (let px = R.x + 12; px < R.x + R.w - 12; px += 3)
          for (let vz = 2; vz < 128; vz += 9)
            for (let vx = 2; vx < 128; vx += 9) {
              const x = px + vx / 128, y = py + 1 - vz / 128;
              if (r.weight(x, y) < 1) continue;
              const d = r.shoreDistance(x, y);
              if (!Number.isFinite(d)) continue;
              seen++;
              const w = r.waterAt(x, y);
              if ((d < 0) === !!w) agree++;
              const c = r.channel(x, y);
              if (c) {
                assert.ok(d <= c.d - c.half, 'a river\'s: no further than its channel\'s edge');
                if (w?.kind === 'lake') { assert.ok(d < 0, `${id}: the lake a river runs into is water (${d.toFixed(2)} m)`); mouths++; }
                river++;
                continue;
              }
              if (w?.kind !== 'lake' || shoreChecked >= 20 || !(r.slopeAt(x, y) > 0.03)) continue;
              // walk up the slope to the shore: a metre back inside it reads about a metre
              const e = 0.5 / 819.2, gx = r.heightAt(x + e, y) - r.heightAt(x - e, y), gy = r.heightAt(x, y + e) - r.heightAt(x, y - e), gl = Math.hypot(gx, gy);
              if (!(gl > 0)) continue;
              const ux = gx / gl, uy = gy / gl, lv = w.surface;
              let lo = 0, hi = 0.1;
              if (r.heightAt(x + ux * hi, y + uy * hi) < lv) continue;
              for (let k = 0; k < 40; k++) { const m = (lo + hi) / 2; if (r.heightAt(x + ux * m, y + uy * m) < lv) lo = m; else hi = m; }
              const back = lo - 1 / 819.2, bx = x + ux * back, by = y + uy * back;
              if (!(r.slopeAt(bx, by) > 0.03)) continue;
              const at = r.shoreDistance(bx, by);
              assert.ok(at < -0.3 && at > -3, `${id}: a metre inside a lake's shore reads ${at.toFixed(3)} m`);
              shoreChecked++;
            }
      if (!hold) for (let py = R.y + 12; py < R.y + R.h - 12 && !hold; py += 3) for (let px = R.x + 12; px < R.x + R.w - 12 && !hold; px += 3) if (Number.isFinite(gen2ShoreAt(px + 0.5, py + 0.5))) hold = [px, py, id];
      if (hold?.[2] === id) {
        // the stream's source: tiles of the region's metres where it holds the ground
        const src = streamShoreAt(hold[0], hold[1]);
        assert.ok(src && Math.abs(src(64, 64) - gen2ShoreAt(hold[0] + 0.5, hold[1] + 0.5) / 6.4) < 1e-9, 'tiles of the region\'s metres');
      }
    }
  } finally { gen2Install([], fit); }
  assert.ok(seen > 200 && river > 20, `the regions' waters read (${seen}, rivers ${river})`);
  assert.equal(agree, seen, `under 0 exactly where its water is (${agree} of ${seen})`);
  assert.ok(mouths > 0, 'a river\'s mouth into a lake read');
  assert.ok(shoreChecked > 3, `lake shores read (${shoreChecked})`);
  assert.ok(hold, 'a pixel of a region with water near');
  assert.equal(streamShoreAt(207, 213), null, 'the Bay\'s own water is its tiles\'');
});

const ARENA2 = process.env.ARENA2_PATH;
const HAVE = !!ARENA2 && ['TMAP00I0.IMG', 'TAMRIEL2.IMG', 'ART_PAL.COL', 'WOODS.WLD', 'MAPS.BSA', 'CLIMATE.PAK', 'POLITIC.PAK'].every((f) => existsSync(join(ARENA2, f)));

test('LAW-SHORE with ARENA2, Cyrodiil: the distance from a river\'s channel and a lake\'s ring, under 0 exactly in the water and in metres; a real bank, flat at its level, drawn to the law\'s line where the tiles drew a staircase - and the ground the feet read is the drawn ground, unmoved (mutants: a lake\'s metres; the river\'s half; the Bay read; the build unwired)', { skip: HAVE ? false : 'ARENA2_PATH not set' }, async () => {
  const bytes = (n) => new Uint8Array(readFileSync(join(ARENA2, n)));
  const { DFPalette } = await import('../../../src/formats/dfPalette.js');
  const { preloadTamrielTrace } = await import('../../../src/ui/tamrielTrace.js');
  const { MapsFile, getWorldClimateSettings } = await import('../../../src/formats/mapsFile.js');
  const { WoodsFile } = await import('../../../src/formats/woodsFile.js');
  const { setTamrielTrace } = await import('../../../src/world/tamriel/tamrielLand.js');
  const { groundWoods, groundMaps, dropGroundCache } = await import('../../../src/world/tamriel/tamrielGround.js');
  const { generatePixelTerrain } = await import('../../../src/world/terrain/terrainGen.js');
  const { landformClimates } = await import('../../../src/world/landforms.js');
  const W = await import('../../../src/world/tamriel/tamrielWaters.js');
  const pal = new DFPalette(); pal.load(bytes('ART_PAL.COL'), 'ART_PAL.COL');
  const trace = await preloadTamrielTrace({ fetchBytes: async (n) => bytes(n), palette: pal });
  const maps = new MapsFile(); maps.load(bytes('MAPS.BSA'), bytes('CLIMATE.PAK'), bytes('POLITIC.PAK'));
  const bay = new WoodsFile(); bay.load(bytes('WOODS.WLD'));
  setTamrielFit({ ox: 38 * 15.5, oy: 57 * 15.5, ppu: 15.5 });
  setTamrielTrace(trace);
  dropGroundCache();
  groundMaps(maps);
  try {
    const law = W.tamrielWaters();
    // a river's middle and a lake's ring, a known way out of the water
    const rv = law.rivers[0], i = rv.n >> 1, ax = rv.pts[2 * i], ay = rv.pts[2 * i + 1], tx = rv.pts[2 * i + 2] - ax, ty = rv.pts[2 * i + 3] - ay, tl = Math.hypot(tx, ty);
    const half = W.riverAt(ax, ay).half, nx = -ty / tl, ny = tx / tl;
    for (const out of [-0.4 * half, 10, 25]) {
      const m = (half + out) / 819.2, d = W.shoreDistanceAt(ax + nx * m, ay + ny * m);
      assert.ok(Math.abs(d - out) < 0.15 * Math.abs(out) + 1, `${out} m from the channel's edge reads ${d.toFixed(2)}`);
    }
    const lk = law.lakes[0], lcx = lk.ring.reduce((s, v, k) => s + (k % 2 ? 0 : v), 0) / (lk.ring.length / 2), lcy = lk.ring.reduce((s, v, k) => s + (k % 2 ? v : 0), 0) / (lk.ring.length / 2);
    const rx = lk.ring[0], ry = lk.ring[1], ox = rx - lcx, oy = ry - lcy, ol = Math.hypot(ox, oy);
    const lout = W.shoreDistanceAt(rx + (ox / ol) * (20 / 819.2), ry + (oy / ol) * (20 / 819.2));
    assert.ok(Math.abs(lout - 20) < 4, `20 m out of a lake's ring reads ${lout.toFixed(2)}`);
    assert.ok(W.shoreDistanceAt(lcx, lcy) < -100, 'its middle well inside');
    // the real bank: the probe's river (2678, 929), its water's end against the law's line
    const [px, py] = [2678, 929], cl = getWorldClimateSettings(maps.getClimateIndex(px, py));
    const out = generatePixelTerrain({ woods: groundWoods(bay), px, py, tilemap: new Uint8Array(128 * 128), climateType: cl.climateType, climates: landformClimates((x, y) => maps.getClimateIndex(x, y)), landform: true, bed: true });
    const shoreAt = streamShoreAt(px, py), grid = { positions: out.positions, normals: out.normals };
    assert.ok(shoreAt, 'a pixel Cyrodiil\'s water reaches');
    const stray = (sheet) => {
      const off = [];
      for (let u = 2; u < 126; u += 1 / 4) {
        let was = field(sheet, u, 2) < 0;
        for (let v = 2 + 1 / 32; v < 126; v += 1 / 32) {
          const is = field(sheet, u, v) < 0;
          if (is !== was) { const d = shoreAt(u, v); if (Number.isFinite(d)) off.push(d); }
          was = is;
        }
      }
      return { n: off.length, rms: rms(off) };
    };
    const lawBed = waterBedOf(grid, out.tilemapBytes, { levelAt: streamLevelAt(px, py), shoreAt }).sheet;
    const tiles = waterBedOf(grid, out.tilemapBytes, { levelAt: streamLevelAt(px, py) }).sheet;
    const after = stray(lawBed), before = stray(tiles), built = stray(out.bed.sheet);
    assert.ok(built.rms < 0.06, `the build's own bed drawn so (${built.rms.toFixed(3)})`);
    assert.equal(streamShoreAt(207, 213), null, 'the Bay\'s own water is its tiles\', the law set or not');
    assert.ok(after.n > 40 && after.rms < 0.06, `drawn to the law's line (${after.rms.toFixed(3)} tile off it over ${after.n})`);
    assert.ok(before.rms > 0.25, `the tiles' staircase (${before.rms.toFixed(3)} tile off it)`);
    // its bank flat at the level: the plane would run on, so the cut, not the ground, is the shore
    let flat = 0, near = 0;
    for (let z = 0; z <= 128; z++) for (let x = 0; x <= 128; x++) {
      const d = shoreAt(x, z);
      if (!(Math.abs(d) < 1)) continue;
      near++;
      if (Math.abs(out.positions[(z * 129 + x) * 3 + 1] - lawBed.positions[(z * 129 + x) * 3 + 1]) < WATER_LIFT) flat++;
    }
    assert.ok(near > 50 && flat / near > 0.8, `the bank at the level within a tile of the edge (${flat} of ${near})`);
    assert.deepEqual([...out.positions], [...generatePixelTerrain({ woods: groundWoods(bay), px, py, tilemap: new Uint8Array(128 * 128), climateType: cl.climateType, climates: landformClimates((x, y) => maps.getClimateIndex(x, y)), landform: true, bed: true }).positions], 'the ground the same each build');
  } finally { setTamrielTrace(null); setTamrielFit(null); dropGroundCache(); }
});
