// The continent's relief (world/tamriel/tamrielRelief.js): the land past the Bay standing at its heights
// (world/tamriel/tamrielGround.js authoredHeightByte) and the peaks zones on its high ground
// (world/tamriel/tamrielBiomes.js biomeAtPicture) - the coast the trace's, the authored law with no trace.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  reliefStands, reliefAt, peaksLine, namedSummit, RELIEF_SCALE, RELIEF_COAST_REACH, RELIEF_FLOOR, PEAKS_SHARE,
  PEAKS_FLOOR, NAMED_SEEK, NAMED_REACH,
} from '../../src/world/tamriel/tamrielRelief.js';
import { setTamrielTrace, coastDistanceAt, coastDepthAt } from '../../src/world/tamriel/tamrielLand.js';
import { setTamrielFit } from '../../src/world/tamriel/tamrielFrame.js';
import { authoredHeightByte, SHORE_BYTE, straitAt, STRAIT_PX } from '../../src/world/tamriel/tamrielGround.js';
import { biomeAtPicture, PEAKS_SEEK } from '../../src/world/tamriel/tamrielBiomes.js';
import { WATER_BYTE } from '../../src/world/roadsProducer.js';
import { bayPictureRect } from '../../src/world/tamriel/tamrielFrame.js';
import { MOUNTAIN_RANGES } from '../../src/world/tamriel/tamrielGeography.js';

const ROOT = fileURLToPath(new URL('../..', import.meta.url));
const read = (p) => readFileSync(join(ROOT, p), 'utf8');

/** A 320 x 200 trace of Morrowind in a box (picture units 168..258 x 78..148), with relief: a plain at 20, Vvardenfell's
 *  cone (120 at 203, 102), the Valus' ridge (128 at 187, 136) and a lone height far from every range (100 at 248, 138) - or
 *  none. AUDIT TESA II G7: and a strip of Skyrim north of it (208..228 x 68..78) higher than the cone (150), within
 *  NAMED_SEEK of Red Mountain's spine - a summit of another province, which Red Mountain's is never. */
function morrowindTrace({ relief = true } = {}) {
  const w = 320, h = 200, land = new Uint8Array(w * h), province = new Uint8Array(w * h);
  for (let y = 78; y < 148; y++) for (let x = 168; x < 258; x++) { land[y * w + x] = 1; province[y * w + x] = 4; }
  for (let y = 68; y < 78; y++) for (let x = 208; x < 228; x++) { land[y * w + x] = 1; province[y * w + x] = 3; }
  if (!relief) return { w, h, land, province };
  const s = RELIEF_SCALE, cells = new Uint8Array(w * s * h * s);
  for (let j = 0; j < h * s; j++) for (let i = 0; i < w * s; i++) {
    const px = (i + 0.5) / s, py = (j + 0.5) / s, k = Math.floor(py) * w + Math.floor(px);
    if (!land[k]) continue;
    if (province[k] === 3) { cells[j * w * s + i] = 150; continue; }
    const cone = 120 - 8 * Math.hypot(px - 203, py - 102), ridge = 128 - 8 * Math.hypot(px - 187, py - 136), lone = 100 - 8 * Math.hypot(px - 248, py - 138);
    const spine = 100 - 16 * Math.hypot(px - 221, py - 91);   // on Red Mountain's authored spine, past NAMED_REACH of the cone
    cells[j * w * s + i] = Math.max(20, Math.round(cone), Math.round(ridge), Math.round(lone), Math.round(spine));
  }
  return { w, h, land, province, relief: cells };
}

test('TAMRIEL-RELIEF the height: where the trace carries the relief the land stands at it - eased up from SHORE_BYTE over RELIEF_COAST_REACH from the trace\'s coast, the lattice hash on it, never under SHORE_BYTE, 0 at sea; a trace without it stands the authored law (mutants: the relief unread; the coast\'s ease gone; the floor gone)', () => {
  try {
    setTamrielTrace(morrowindTrace({ relief: false }));
    assert.equal(reliefStands(), false, 'a trace without cells');
    const authored = authoredHeightByte(203.2, 102.2);
    setTamrielTrace(morrowindTrace());
    assert.equal(reliefStands(), true);
    assert.equal(authoredHeightByte(150, 150), 0, 'the sea');
    // AUDIT TESA II G7: a cell's height stands at its centre, and half-way between two cells their mean (the grid's half cell)
    const cells = morrowindTrace().relief, ci = 412, cj = 204, c0 = cells[cj * 640 + ci], c1 = cells[cj * 640 + ci + 1];
    assert.ok(c0 !== c1, 'a slope of the cone');
    assert.equal(reliefAt((ci + 0.5) / RELIEF_SCALE, (cj + 0.5) / RELIEF_SCALE), c0, 'at its centre, the cell');
    assert.equal(reliefAt((ci + 1) / RELIEF_SCALE, (cj + 0.5) / RELIEF_SCALE), (c0 + c1) / 2, 'between two centres, their mean');
    const peak = authoredHeightByte(203.2, 102.2);
    assert.ok(Math.abs(peak - Math.round(reliefAt(203.2, 102.2))) <= 0, `Vvardenfell's cone (${peak})`);
    assert.ok(peak > 100 && peak !== authored, 'the heightmap, not the authored law');
    assert.ok(Math.abs(authoredHeightByte(228.2, 118.2, 1.6) - authoredHeightByte(228.2, 118.2) - 2) <= 0, 'the noise added');
    // AUDIT TESA II G4: the coast's ease is the WATERLINE's - a land point a fraction of RELIEF_COAST_REACH in from the
    // waterline stands that fraction up from the shore, and the waterline the shore itself. PIN MOVED (SMOOTH-LAND,
    // test/world/smoothland.test.js): the waterline the land's own smooth one, its distance the law's (coastDepthAt: 0
    // at it), where the trace's sea field read 0.5 at the picture pixel's edge
    assert.deepEqual([RELIEF_COAST_REACH, RELIEF_FLOOR, SHORE_BYTE, WATER_BYTE], [1, 8, 6, 5]);
    assert.ok(Math.abs(coastDistanceAt(168.001, 118.5) - 0.5) < 0.01 && Math.abs(coastDepthAt(168.001, 118.5)) < 0.01, 'the waterline on a straight run the pixel\'s edge, the law\'s 0');
    assert.equal(authoredHeightByte(168.001, 118.5), SHORE_BYTE, 'the shore at the waterline');
    for (const px of [168.3, 168.7]) {
      const py = 118.2, ease = Math.min(1, coastDepthAt(px, py) / RELIEF_COAST_REACH);
      assert.ok(ease > 0 && ease < 1, `${px} inside the ease`);
      assert.equal(authoredHeightByte(px, py), Math.max(Math.round(SHORE_BYTE + (RELIEF_FLOOR - SHORE_BYTE) * ease), Math.round(SHORE_BYTE + (reliefAt(px, py) - SHORE_BYTE) * ease)), `${px}: eased from the waterline`);
    }
    // AUDIT TESA II G12/R1: inland never under RELIEF_FLOOR, at the waterline never under SHORE_BYTE - one over the beach line
    // every reader calls water at or under (roadsProducer.js WATER_BYTE)
    assert.equal(authoredHeightByte(228.2, 118.2, -40), RELIEF_FLOOR, 'never under the floor inland');
    assert.equal(authoredHeightByte(168.001, 118.5, -40), SHORE_BYTE, 'never under the shore');
    assert.ok(SHORE_BYTE > WATER_BYTE, 'the shore over the beach line');
    setTamrielTrace(null);
    assert.equal(reliefStands(), false, 'no trace: the authored law');
    assert.ok(authoredHeightByte(203.2, 102.2, -40) > WATER_BYTE, 'the authored law\'s land over the beach line too');
  } finally { setTamrielTrace(null); }
});

test('TESA x AUDIT TESA II a strait at a corner: where two of the trace\'s sea pixels meet on the diagonal (the other two land), the land within STRAIT_PX Bay pixels of their corner is the sea\'s - a boat\'s step through it, never through a corner of the land; a corner of three seas or of none, or a point past the reach, stays the land it was (mutants: the straits closed; a strait every corner)', () => {
  const w = 4, h = 4, land = new Uint8Array(w * h).fill(1), province = new Uint8Array(w * h).fill(4);
  land[1 * w + 1] = 0; land[2 * w + 2] = 0;   // sea at (1, 1) and (2, 2): they meet at the corner (2, 2)
  try {
    setTamrielTrace({ w, h, land, province });
    setTamrielFit({ ox: 0, oy: 0, ppu: 15.5 });
    const u = 1 / 15.5;
    assert.equal(STRAIT_PX, 1.5);
    assert.equal(straitAt(2 + 1.4 * u, 2 - 1.4 * u), true, 'within the reach of the corner');
    assert.equal(straitAt(2 + 1.6 * u, 2), false, 'past it');
    assert.equal(authoredHeightByte(2 + u, 2 - u), 0, 'its land the sea\'s');
    // PIN MOVED (SMOOTH-LAND, test/world/smoothland.test.js): the land's smooth law opens the strait itself, wider than its
    // own reach - its corners cut a third of a picture pixel along the diagonal - and the shore past that the land's
    assert.equal(authoredHeightByte(2 + 2 * u, 2 - 2 * u), 0, 'the smooth law\'s channel');
    assert.ok(authoredHeightByte(2 + 8 * u, 2 - 8 * u) > WATER_BYTE, 'the shore past it the land\'s');
    assert.equal(straitAt(1, 2), false, 'a corner of one sea pixel stays land');
    land[1 * w + 2] = 0;   // a third sea at the corner: no strait to open, the sea already round it
    setTamrielTrace({ w, h, land, province });
    assert.equal(straitAt(2 + u, 2 - u), false);
  } finally { setTamrielTrace(null); setTamrielFit(null); }
});

test('TAMRIEL-RELIEF the peaks: a province\'s peaks zone is its highest PEAKS_SHARE of land past the Bay by the relief (AUDIT TESA II G11), never under PEAKS_FLOOR, and near its ranges (G5: within PEAKS_SEEK of a peaks range it names none of); a named range (Red Mountain) at the highest cell of its province within NAMED_SEEK of its authored spine (G7: never another province\'s), within NAMED_REACH of it - Vvardenfell\'s cone Red Mountain, the Valus\' ridge the Velothi, a lone height and the plain neither (mutants: the share; the floor; the summit\'s seek; the summit any province\'s; the named reach; the peaks unread; the peaks far from their ranges; the Bay\'s cells counted)', () => {
  assert.deepEqual([PEAKS_SHARE, PEAKS_FLOOR, NAMED_SEEK, NAMED_REACH, PEAKS_SEEK], [0.08, 40, 30, 10, 12]);
  try {
    const t = morrowindTrace();
    setTamrielTrace(t);
    const vals = [...t.relief].filter((v, i) => v && t.province[Math.floor(i / 1280) * 320 + Math.floor((i % 640) / 2)] === 4).sort((a, b) => b - a);
    const share = vals[Math.floor(vals.length * PEAKS_SHARE)];
    assert.ok(share > PEAKS_FLOOR, 'the fixture\'s highest share over the floor');
    assert.equal(peaksLine('Morrowind'), share, 'the relief its highest share stands at');
    assert.equal(peaksLine('Elsweyr'), 256, 'a province with no land holds no peaks');
    const red = MOUNTAIN_RANGES.find((m) => m.name === 'Red Mountain');
    const s = namedSummit('Morrowind', 'Red Mountain', red.pts);
    assert.ok(s && Math.hypot(s[0] - 203, s[1] - 102) < 1, `Red Mountain's summit Vvardenfell's cone, never Skyrim's higher strip within NAMED_SEEK (${s})`);
    assert.equal(biomeAtPicture('Morrowind', 203.2, 102.2)?.key, 'morrowindRedMountain');
    assert.equal(biomeAtPicture('Morrowind', 187.2, 136.2)?.key, 'morrowindVelothi', 'the ridge past NAMED_REACH: the province\'s peaks');
    assert.ok(t.relief[Math.floor(138.2 * 2) * 640 + Math.floor(248.2 * 2)] >= peaksLine('Morrowind'), 'the lone height over the line');
    const lone = biomeAtPicture('Morrowind', 248.2, 138.2);
    assert.ok(lone && !lone.peaks, `a lone height ${PEAKS_SEEK} and more from every range is no range's peaks (${lone?.key})`);
    const low = biomeAtPicture('Morrowind', 238.2, 83.2);
    assert.ok(low && !low.peaks, `the plain a seeded zone (${low?.key})`);
    // AUDIT TESA II G5: a range a zone names is sought by that zone alone - high land on Red Mountain's authored spine, past
    // NAMED_REACH of the cone, is no peaks zone's; nor is a range whose gain the law calls hills (the Colovian Highlands, 0.6)
    assert.ok(t.relief[182 * 640 + 442] >= peaksLine('Morrowind'), 'the spine\'s height over the line');
    const onSpine = biomeAtPicture('Morrowind', 221.2, 91.2);
    assert.ok(onSpine && !onSpine.peaks, `Red Mountain's spine past its reach no other zone's peaks (${onSpine?.key})`);
    // AUDIT TESA II G11: the line is of the land past the Bay - a province's cells inside the Bay's rectangle (WOODS' ground,
    // where no zone stands) are not counted
    const bay = bayPictureRect(), inside = morrowindTrace();
    for (let y = Math.ceil(bay.y0); y < Math.floor(bay.y1); y++) for (let x = Math.ceil(bay.x0); x < Math.floor(bay.x1); x++) { inside.land[y * 320 + x] = 1; inside.province[y * 320 + x] = 4; }
    inside.relief = Uint8Array.from(inside.relief, (v, i) => { const x = (i % 640) / 2, y = Math.floor(i / 640) / 2; return x >= bay.x0 && x < bay.x1 && y >= bay.y0 && y < bay.y1 ? 250 : v; });
    setTamrielTrace(inside);
    assert.equal(peaksLine('Morrowind'), share, 'the Bay\'s own cells move no line');
    // AUDIT TESA II G11: the lines are the land's AND the fit's - the Bay's rectangle moves with the fit, and its cells with it
    setTamrielFit({ ox: 0, oy: 0, ppu: 15.5 });
    assert.ok(peaksLine('Morrowind') > share, `the Bay's rectangle moved off them, its 250s are Morrowind's (${peaksLine('Morrowind')})`);
    setTamrielFit(null);
    assert.equal(peaksLine('Morrowind'), share, 'and back');
    const colovia = (bump) => {
      const w = 320, h = 200, land = new Uint8Array(w * h), province = new Uint8Array(w * h);
      for (let y = 106; y < 138; y++) for (let x = 130; x < 170; x++) { land[y * w + x] = 1; province[y * w + x] = 9; }
      const relief = new Uint8Array(w * 2 * h * 2);
      for (let j = 0; j < h * 2; j++) for (let i = 0; i < w * 2; i++) {
        const px = (i + 0.5) / 2, py = (j + 0.5) / 2;
        if (land[Math.floor(py) * w + Math.floor(px)]) relief[j * w * 2 + i] = bump ? Math.max(20, Math.round(120 - 8 * Math.hypot(px - 145, py - 128))) : 20;
      }
      return { w, h, land, province, relief };
    };
    setTamrielTrace(colovia(false));
    const plain = biomeAtPicture('Imperial', 145.2, 128.2)?.key;
    setTamrielTrace(colovia(true));
    assert.ok(reliefAt(145.2, 128.2) >= peaksLine('Imperial'), 'the Colovian Highlands\' height over the line');
    assert.equal(biomeAtPicture('Imperial', 145.2, 128.2)?.key, plain, `the Colovian Highlands' height its country's (${plain}), never the Jerall's snow`);
    // the floor: a province whose highest share stands under PEAKS_FLOOR holds no peaks
    const flat = morrowindTrace();
    flat.relief = flat.relief.map((v) => (v ? 30 : 0));
    setTamrielTrace(flat);
    assert.equal(peaksLine('Morrowind'), PEAKS_FLOOR);
    assert.ok(!biomeAtPicture('Morrowind', 203.2, 102.2)?.peaks, 'flat land: no peaks');
  } finally { setTamrielTrace(null); }
});

test('TAMRIEL-RELIEF the wiring, by source: the relief carried by every copy of the trace - its install, the terrain worker\'s message (transferred), the roads worker\'s - and in the roads\' cache print; the zones\' version moved (mutants: the trace\'s copy dropping it; the worker\'s message dropping it; the print blind to it)', () => {
  assert.match(read('src/world/tamriel/tamrielLand.js'), /relief: trace\.relief \?\? null \};/);
  const client = read('src/world/terrain/terrainGenClient.js');
  assert.ok(client.includes('relief: trace.relief ? trace.relief.slice() : null, cellsPerUnit: trace.cellsPerUnit, labels: trace.labels ? trace.labels.slice() : null }'), "the relief and a lore trace's labels");
  assert.match(client, /\.\.\.\(t\.relief \? \[t\.relief\.buffer\] : \[\]\)/);
  assert.match(read('src/scenes/tamrielRoadsHost.js'), /const trace = tamrielTrace\(\), fit = tamrielFit\(\);/, 'the roads worker takes the installed trace whole');
  assert.match(read('src/world/tamrielRoads.js'), /if \(trace\?\.relief\) for \(let i = 0; i < trace\.relief\.length; i\+\+\) mix\(trace\.relief\[i\] \+ 256\);/);   // PIN MOVED (AUDIT TESA II R6): every cell
  assert.match(read('src/world/tamriel/tamrielGround.js'), /if \(reliefStands\(\)\) \{\n\s+const ease = Math\.min\(1, Math\.max\(0, \/\*\* @type \{number\} \*\/ \(coastDepthAt\(px, py\)\)\) \/ reliefCoastReach\(\)\);/);   // AUDIT TESA II G4 (PIN MOVED, and again SMOOTH-LAND): the waterline's ease, the smooth law's own distance
  assert.match(read('src/world/tamriel/tamrielBiomes.js'), /export const BIOMES_VERSION = 7;/);
});
